use crate::config::{cache_file, is_asset_file, load_settings, RepoSpec, CACHE_TTL_SECS};
use crate::parser::{basename, check_shader_compatibility};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Read,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const API_HOST: &str = concat!("api.", "github.com");
const RAW_HOST: &str = concat!("raw.", "githubusercontent.com");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexEntry {
    pub raw_url: String,
    pub repo_path: String,
    pub owner: String,
    pub repo: String,
    pub reference: String,
}

#[derive(Serialize, Deserialize)]
struct RepoCache {
    timestamp: u64,
    repos: Vec<String>,
    index: HashMap<String, Vec<IndexEntry>>,
}

pub fn format_bytes(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    const KB: f64 = 1024.0;
    if bytes as f64 >= MB {
        format!("{:.2} MB", bytes as f64 / MB)
    } else if bytes as f64 >= KB {
        format!("{:.1} KB", bytes as f64 / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn make_raw_url(owner: &str, repo: &str, reference: &str, repo_path: &str) -> String {
    let encoded: Vec<String> = repo_path.split('/').map(url_encode_segment).collect();
    format!("https://{}/{}/{}/{}/{}", RAW_HOST, owner, repo, reference, encoded.join("/"))
}

fn url_encode_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub fn http_get_bytes(url: &str, token: &str) -> Result<Vec<u8>, String> {
    let mut req = ureq::get(url)
        .set("User-Agent", "ShadeSync/2.0")
        .timeout(Duration::from_secs(20));
    if !token.is_empty() {
        req = req.set("Authorization", &format!("Bearer {token}"));
    }
    let resp = req.call().map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    resp.into_reader().read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

pub fn http_get_bytes_with_progress<F: Fn(&str)>(
    url: &str,
    token: &str,
    label: &str,
    timeout_secs: u64,
    log: &F,
) -> Result<Vec<u8>, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(timeout_secs))
        .build();
    let mut req = agent.get(url).set("User-Agent", "ShadeSync/2.0");
    if !token.is_empty() {
        req = req.set("Authorization", &format!("Bearer {token}"));
    }
    let resp = req.call().map_err(|e| format!("HTTP error: {e}"))?;

    let total_bytes: Option<u64> = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&n| n > 0);

    let mut reader = resp.into_reader();
    let mut bytes = Vec::with_capacity(total_bytes.unwrap_or(0) as usize);
    let mut buf = [0u8; 65_536];
    let mut downloaded: u64 = 0;
    let mut last_tick = Instant::now();
    let mut last_logged: u64 = 0;

    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Stream read error: {e}"))?;
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&buf[..n]);
        downloaded += n as u64;

        let is_large = total_bytes.unwrap_or(downloaded) >= 256 * 1024;
        if is_large
            && (downloaded.saturating_sub(last_logged) >= 2 * 1024 * 1024
                || last_tick.elapsed() >= Duration::from_secs(1))
        {
            match total_bytes {
                Some(total) => {
                    let pct = ((downloaded as f64 / total as f64) * 100.0).min(100.0) as u32;
                    log(&format!(
                        "[DOWNLOADING] {label}: {} / {} ({pct}%)",
                        format_bytes(downloaded),
                        format_bytes(total)
                    ));
                }
                None => {
                    log(&format!("[DOWNLOADING] {label}: {}", format_bytes(downloaded)));
                }
            }
            last_tick = Instant::now();
            last_logged = downloaded;
        }
    }

    let final_size = format_bytes(downloaded);
    log(&format!("[DOWNLOADING] {label} ({final_size})"));
    Ok(bytes)
}

pub fn build_file_index<F: Fn(&str) + Sync>(
    force_refresh: bool,
    token: &str,
    log: &F,
) -> Result<HashMap<String, Vec<IndexEntry>>, String> {
    let settings = load_settings();
    let repos = settings.repos;
    let sig: Vec<String> = repos.iter().map(RepoSpec::label).collect();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();

    if !force_refresh {
        if let Ok(raw) = fs::read_to_string(cache_file()) {
            if let Ok(cached) = serde_json::from_str::<RepoCache>(&raw) {
                if cached.repos == sig && now.saturating_sub(cached.timestamp) < CACHE_TTL_SECS {
                    log(&format!("[INDEX] Using cached repository index ({} entries indexed).", cached.index.len()));
                    return Ok(cached.index);
                }
            }
        }
    }

    log(&format!("[INDEX] Indexing {} shader repositories in parallel via GitHub Trees API...", repos.len()));

    #[derive(Deserialize)]
    struct TreeNode { path: String, #[serde(rename = "type")] kind: String }
    #[derive(Deserialize)]
    struct TreeResp { tree: Vec<TreeNode> }

    let results: Vec<(RepoSpec, Result<Vec<TreeNode>, String>)> = repos
        .par_iter()
        .map(|spec| {
            let url = format!("https://{}/repos/{}/{}/git/trees/{}?recursive=1", API_HOST, spec.owner, spec.repo, spec.branch);
            let res = http_get_bytes(&url, token)
                .and_then(|b| serde_json::from_slice::<TreeResp>(&b).map_err(|e| e.to_string()))
                .map(|t| t.tree);
            (spec.clone(), res)
        })
        .collect();

    let mut index: HashMap<String, Vec<IndexEntry>> = HashMap::new();
    let mut ok_repos = 0usize;

    for (spec, res) in results {
        match res {
            Ok(nodes) => {
                ok_repos += 1;
                for node in nodes {
                    if node.kind != "blob" { continue; }
                    let lower_name = basename(&node.path).to_ascii_lowercase();
                    if is_asset_file(&lower_name) {
                        let entry = IndexEntry {
                            raw_url: make_raw_url(&spec.owner, &spec.repo, &spec.branch, &node.path),
                            repo_path: node.path.clone(),
                            owner: spec.owner.clone(),
                            repo: spec.repo.clone(),
                            reference: spec.branch.clone(),
                        };
                        index.entry(lower_name.clone()).or_default().push(entry.clone());
                        let norm = node.path.replace('\\', "/").to_ascii_lowercase();
                        if norm != lower_name {
                            index.entry(norm).or_default().push(entry);
                        }
                    }
                }
            }
            Err(err) => log(&format!("[SKIP] {} ({})", spec.label(), err)),
        }
    }

    if ok_repos == 0 {
        return Err("Could not build repository index. Check internet connection or GitHub token.".into());
    }

    if let Some(parent) = cache_file().parent() { let _ = fs::create_dir_all(parent); }
    if let Ok(json) = serde_json::to_string(&RepoCache { timestamp: now, repos: sig, index: index.clone() }) {
        let _ = fs::write(cache_file(), json);
    }

    log(&format!("[INDEX] Indexed {} shader/texture paths across {} repositories.", index.len(), ok_repos));
    Ok(index)
}

pub fn fetch_historical_version<F: Fn(&str)>(
    entry: &IndexEntry,
    ini_keys: &[String],
    token: &str,
    log: &F,
) -> Option<(Vec<u8>, String)> {
    #[derive(Deserialize)]
    struct CommitItem { sha: String }

    let url = format!(
        "https://{}/repos/{}/{}/commits?path={}&per_page=15",
        API_HOST,
        entry.owner,
        entry.repo,
        url_encode_segment(&entry.repo_path)
    );
    let raw = http_get_bytes(&url, token).ok()?;
    let commits: Vec<CommitItem> = serde_json::from_slice(&raw).ok()?;

    for c in commits.iter().skip(1) {
        let raw_url = make_raw_url(&entry.owner, &entry.repo, &c.sha, &entry.repo_path);
        let label = format!("{}@{}", basename(&entry.repo_path), &c.sha[..7.min(c.sha.len())]);
        if let Ok(bytes) = http_get_bytes_with_progress(&raw_url, token, &label, 30, log) {
            let text = String::from_utf8_lossy(&bytes);
            let (score, _) = check_shader_compatibility(ini_keys, &text);
            if score >= 0.7 {
                log(&format!(
                    "[HISTORY MATCH] Restored commit {} for {}",
                    &c.sha[..7.min(c.sha.len())],
                    basename(&entry.repo_path)
                ));
                return Some((bytes, c.sha.clone()));
            }
        }
    }
    None
}

pub fn search_github_fallback<F: Fn(&str)>(filename: &str, token: &str, log: &F) -> Vec<IndexEntry> {
    let lower_target = filename.to_ascii_lowercase();
    let mut results = Vec::new();
    let mut seen = HashSet::new();

    if !token.is_empty() {
        #[derive(Deserialize)]
        struct RepoInfo { full_name: String, default_branch: Option<String> }
        #[derive(Deserialize)]
        struct SearchItem { path: String, repository: RepoInfo }
        #[derive(Deserialize)]
        struct SearchResp { items: Vec<SearchItem> }

        let q = url_encode_segment(&format!("filename:{filename}"));
        let url = format!("https://{}/search/code?q={}&per_page=10", API_HOST, q);
        if let Ok(raw) = http_get_bytes(&url, token) {
            if let Ok(resp) = serde_json::from_slice::<SearchResp>(&raw) {
                for it in resp.items {
                    if basename(&it.path).eq_ignore_ascii_case(&lower_target) {
                        if let Some((owner, repo)) = it.repository.full_name.split_once('/') {
                            let branch = it.repository.default_branch.unwrap_or_else(|| "main".into());
                            let raw_url = make_raw_url(owner, repo, &branch, &it.path);
                            if seen.insert(raw_url.clone()) {
                                results.push(IndexEntry {
                                    raw_url,
                                    repo_path: it.path,
                                    owner: owner.into(),
                                    repo: repo.into(),
                                    reference: branch,
                                });
                            }
                        }
                    }
                }
            }
        }
        if let Some(first) = results.first() {
            log(&format!("[GITHUB SEARCH] Found {} in {}/{}", filename, first.owner, first.repo));
            return results;
        }
    }

    if lower_target.ends_with(".fx") {
        #[derive(Deserialize)]
        struct CommitItem { sha: String }
        #[derive(Deserialize)]
        struct TreeNode { path: String, #[serde(rename = "type")] kind: String }
        #[derive(Deserialize)]
        struct TreeResp { tree: Vec<TreeNode> }

        for spec in load_settings().repos {
            let commits_url = format!("https://{}/repos/{}/{}/commits?per_page=10", API_HOST, spec.owner, spec.repo);
            let Ok(raw) = http_get_bytes(&commits_url, token) else { continue };
            let Ok(commits) = serde_json::from_slice::<Vec<CommitItem>>(&raw) else { continue };
            for c in commits.iter().take(8) {
                let tree_url = format!("https://{}/repos/{}/{}/git/trees/{}?recursive=1", API_HOST, spec.owner, spec.repo, c.sha);
                let Ok(traw) = http_get_bytes(&tree_url, token) else { continue };
                let Ok(tresp) = serde_json::from_slice::<TreeResp>(&traw) else { continue };
                for node in tresp.tree {
                    if node.kind == "blob" && basename(&node.path).eq_ignore_ascii_case(&lower_target) {
                        let raw_url = make_raw_url(&spec.owner, &spec.repo, &c.sha, &node.path);
                        log(&format!(
                            "[HISTORY SEARCH] Found {} in {}/{}@{}",
                            basename(&node.path),
                            spec.owner,
                            spec.repo,
                            &c.sha[..7.min(c.sha.len())]
                        ));
                        return vec![IndexEntry {
                            raw_url,
                            repo_path: node.path,
                            owner: spec.owner,
                            repo: spec.repo,
                            reference: c.sha.clone(),
                        }];
                    }
                }
            }
        }
    }

    results
}

