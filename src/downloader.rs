use crate::config::{is_code_file, load_settings};
use crate::github::{
    build_file_index, fetch_historical_version, format_bytes, http_get_bytes_with_progress,
    make_raw_url, search_github_fallback, IndexEntry,
};
use crate::parser::{
    basename, check_shader_compatibility, extract_dependencies, find_candidates,
    parse_preset_ini, relative_save_path, strip_hlsl_comments,
};
use crate::reshade_dll::{analyze_game_exe, install_reshade_dll_for_exe};
use chrono::Local;
use regex::Regex;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

fn prioritize_candidates(candidates: Vec<IndexEntry>, pref: Option<&(String, String, String)>) -> Vec<IndexEntry> {
    let Some((p_owner, p_repo, p_ref)) = pref else { return candidates };
    let mut pinned = Vec::new();
    let mut same_repo = Vec::new();
    let mut others = Vec::new();

    for c in candidates {
        if &c.owner == p_owner && &c.repo == p_repo {
            if &c.reference != p_ref {
                pinned.push(IndexEntry {
                    raw_url: make_raw_url(p_owner, p_repo, p_ref, &c.repo_path),
                    repo_path: c.repo_path.clone(),
                    owner: p_owner.clone(),
                    repo: p_repo.clone(),
                    reference: p_ref.clone(),
                });
            }
            same_repo.push(c);
        } else {
            others.push(c);
        }
    }
    pinned.extend(same_repo);
    pinned.extend(others);
    pinned
}

fn migrate_preset_ini(ini_path: &Path, output_dir: &Path, resolved_map: &BTreeMap<String, PathBuf>) -> Option<PathBuf> {
    if resolved_map.is_empty() {
        return None;
    }
    let ini_text = fs::read_to_string(ini_path).ok()?;
    let re_tech = Regex::new(r"(?m)^\s*technique\s+([A-Za-z0-9_]+)").ok()?;
    let mut meta: HashMap<String, (String, Option<String>)> = HashMap::new();

    for (old_fx, rel_path) in resolved_map {
        let full = output_dir.join(rel_path);
        let Ok(code) = fs::read_to_string(&full) else { continue };
        let clean = strip_hlsl_comments(&code);
        let new_tech = re_tech.captures(&clean).map(|c| c[1].to_string());
        let new_fx = rel_path.file_name()?.to_string_lossy().to_string();
        meta.insert(old_fx.to_ascii_lowercase(), (new_fx, new_tech));
    }

    let mut out_lines = Vec::new();
    for line in ini_text.lines() {
        let trimmed = line.trim();
        if trimmed.to_ascii_lowercase().starts_with("techniques") {
            if let Some((prefix, val)) = line.split_once('=') {
                let items: Vec<String> = val
                    .split(',')
                    .map(|item| {
                        let item = item.trim();
                        if let Some((tech, fx)) = item.split_once('@') {
                            if let Some((new_fx, new_tech)) = meta.get(&fx.trim().to_ascii_lowercase()) {
                                return format!("{}@{}", new_tech.as_deref().unwrap_or(tech.trim()), new_fx);
                            }
                        }
                        item.to_string()
                    })
                    .collect();
                out_lines.push(format!("{}={}", prefix, items.join(",")));
                continue;
            }
        } else if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let sec = &trimmed[1..trimmed.len() - 1];
            if let Some((new_fx, _)) = meta.get(&sec.to_ascii_lowercase()) {
                out_lines.push(format!("[{new_fx}]"));
                continue;
            }
        }
        out_lines.push(line.to_string());
    }

    let stem = ini_path.file_stem()?.to_string_lossy();
    let out_ini = ini_path.with_file_name(format!("{stem}_migrated.ini"));
    fs::write(&out_ini, out_lines.join("\n") + "\n").ok()?;
    Some(out_ini)
}

pub fn sync_target<F: Fn(&str) + Sync>(
    target_path: &Path,
    output_dir: &Path,
    force_refresh: bool,
    cli_token: &str,
    update_shaders: bool,
    install_dll: bool,
    outer_log: &F,
) -> Result<PathBuf, String> {
    let session_lines: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let log = |msg: &str| {
        outer_log(msg);
        if msg.trim_start().starts_with("[PROGRESS]") {
            return;
        }
        if let Ok(mut guard) = session_lines.lock() {
            for line in msg.lines() {
                if !line.trim().is_empty() {
                    guard.push(line.to_string());
                }
            }
        }
    };

    let is_exe = target_path
        .extension()
        .map(|e| e.eq_ignore_ascii_case("exe"))
        .unwrap_or(false);

    let (ini_list, dll_summary, missing_dlls, report_dir, report_stem) = if is_exe {
        let analysis = analyze_game_exe(target_path)?;
        log(&format!(
            "[DETECT] Detected Binary: {} [{}, {}]",
            analysis.analyzed_exe.file_name().unwrap_or_default().to_string_lossy(),
            analysis.arch.label(),
            analysis.api.display_name()
        ));

        let (dll_info, miss) = if install_dll {
            let (dll_path, override_cmd, missing_list) = install_reshade_dll_for_exe(&analysis, force_refresh, &log)?;
            (Some((dll_path, analysis.arch.label(), analysis.api.display_name(), override_cmd)), missing_list)
        } else {
            (None, Vec::new())
        };

        let stem = analysis
            .analyzed_exe
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        (analysis.ini_files, dll_info, miss, analysis.target_dir, stem)
    } else {
        let dir = target_path.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
        let stem = target_path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        (vec![target_path.to_path_buf()], None, Vec::new(), dir, stem)
    };

    let token = if cli_token.is_empty() { load_settings().github_token } else { cli_token.to_string() };
    let mut initial_queue = Vec::new();
    let mut shader_params: HashMap<String, Vec<String>> = HashMap::new();

    if ini_list.is_empty() {
        log("[WARNING] No ReShade preset .ini files found in game directory (ReShade Add-on DLL still installed).");
    } else {
        log(&format!("[SCAN] Scanning {} preset .ini file(s)...", ini_list.len()));
        for ini in &ini_list {
            log(&format!("[PRESET] {}", ini.file_name().unwrap_or_default().to_string_lossy()));
            let (q, params) = parse_preset_ini(ini)?;
            initial_queue.extend(q);
            for (k, v) in params {
                shader_params.entry(k).or_default().extend(v);
            }
        }
    }

    let mut downloaded = HashSet::new();
    let mut saved_list = BTreeSet::new();
    let mut skipped_list = BTreeSet::new();
    let mut missing = BTreeSet::new();
    let mut renames: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut history_restored = Vec::new();
    let mut warnings = Vec::new();
    let mut total_downloaded_bytes: u64 = 0;

    if !initial_queue.is_empty() {
        let file_index = build_file_index(force_refresh, &token, &log)?;
        let mut queue: VecDeque<(String, Option<(String, String, String)>)> =
            initial_queue.into_iter().map(|t| (t, None)).collect();
        let mut checked = HashSet::new();

        while let Some((target, pref_source)) = queue.pop_front() {
            let key = target.to_ascii_lowercase();
            if !checked.insert(key) {
                continue;
            }

            let requested_base = basename(&target).to_string();
            let done_count = checked.len();
            let total_est = (done_count + queue.len()).max(done_count);
            let bytes_lbl = format_bytes(total_downloaded_bytes);
            log(&format!("[PROGRESS] {done_count}/{total_est} — {bytes_lbl}"));

            let mut candidates = prioritize_candidates(find_candidates(&file_index, &target), pref_source.as_ref());
            if candidates.is_empty() {
                candidates = search_github_fallback(&requested_base, &token, &log);
            }
            if candidates.is_empty() {
                if !downloaded.contains(&requested_base.to_ascii_lowercase()) {
                    missing.insert(requested_base);
                }
                continue;
            }

            let empty_keys = Vec::new();
            let ini_keys = shader_params.get(&requested_base.to_ascii_lowercase()).unwrap_or(&empty_keys);

            if !update_shaders {
                let mut local_match: Option<(PathBuf, IndexEntry)> = None;
                for entry in &candidates {
                    let actual = basename(&entry.repo_path);
                    let rel = relative_save_path(&entry.repo_path, actual);
                    let full = output_dir.join(&rel);
                    if full.is_file() && fs::metadata(&full).map(|m| m.len() > 0).unwrap_or(false) {
                        if actual.to_ascii_lowercase().ends_with(".fx") && !ini_keys.is_empty() {
                            if let Ok(code) = fs::read_to_string(&full) {
                                let (score, _) = check_shader_compatibility(ini_keys, &code);
                                if score >= 0.7 {
                                    local_match = Some((full, entry.clone()));
                                    break;
                                }
                            }
                        } else {
                            local_match = Some((full, entry.clone()));
                            break;
                        }
                    }
                }

                if let Some((full, entry)) = local_match {
                    let actual = basename(&entry.repo_path).to_string();
                    let rel = relative_save_path(&entry.repo_path, &actual);
                    let rel_str = rel.to_string_lossy().to_string();
                    if !requested_base.eq_ignore_ascii_case(&actual) && requested_base.to_ascii_lowercase().ends_with(".fx") {
                        renames.insert(requested_base, rel.clone());
                    }
                    downloaded.insert(actual.to_ascii_lowercase());
                    if downloaded.insert(rel_str.to_ascii_lowercase()) {
                        skipped_list.insert(rel_str.clone());
                        log(&format!("[SKIP EXISTING] {rel_str} (already present & valid)"));
                    }
                    if is_code_file(&actual) {
                        if let Ok(code) = fs::read_to_string(&full) {
                            for dep in extract_dependencies(&code, &entry.repo_path) {
                                if !checked.contains(&dep.to_ascii_lowercase()) {
                                    queue.push_back((dep, Some((entry.owner.clone(), entry.repo.clone(), entry.reference.clone()))));
                                }
                            }
                        }
                    }
                    continue;
                }
            }

            let mut best: Option<(Vec<u8>, IndexEntry, f32, Vec<String>)> = None;
            for entry in &candidates {
                let actual_lbl = basename(&entry.repo_path);
                let Ok(bytes) = http_get_bytes_with_progress(&entry.raw_url, &token, actual_lbl, 30, &log) else {
                    continue;
                };
                if requested_base.to_ascii_lowercase().ends_with(".fx") && !ini_keys.is_empty() {
                    let (score, miss_keys) = check_shader_compatibility(ini_keys, &String::from_utf8_lossy(&bytes));
                    if best.as_ref().map(|b| score > b.2).unwrap_or(true) {
                        best = Some((bytes, entry.clone(), score, miss_keys));
                    }
                    if score >= 0.7 {
                        break;
                    }
                } else {
                    best = Some((bytes, entry.clone(), 1.0, Vec::new()));
                    break;
                }
            }

            let Some((mut bytes, entry, score, missing_keys)) = best else {
                missing.insert(requested_base);
                continue;
            };

            let actual = basename(&entry.repo_path).to_string();
            let mut resolved_ref = entry.reference.clone();

            if requested_base.to_ascii_lowercase().ends_with(".fx") && !ini_keys.is_empty() && score < 0.7 {
                if let Some((hist_bytes, hist_sha)) = fetch_historical_version(&entry, ini_keys, &token, &log) {
                    bytes = hist_bytes;
                    resolved_ref = hist_sha.clone();
                    history_restored.push(format!(
                        "{} ({}/{}@{})",
                        requested_base,
                        entry.owner,
                        entry.repo,
                        &hist_sha[..7.min(hist_sha.len())]
                    ));
                } else {
                    warnings.push((requested_base.clone(), actual.clone(), score, missing_keys));
                }
            }

            let rel = relative_save_path(&entry.repo_path, &actual);
            let rel_str = rel.to_string_lossy().to_string();
            if !requested_base.eq_ignore_ascii_case(&actual) && requested_base.to_ascii_lowercase().ends_with(".fx") {
                renames.insert(requested_base, rel.clone());
            }

            downloaded.insert(actual.to_ascii_lowercase());
            if !downloaded.insert(rel_str.to_ascii_lowercase()) {
                continue;
            }
            total_downloaded_bytes += bytes.len() as u64;
            let done_now = checked.len();
            let total_now = (done_now + queue.len()).max(done_now);
            let bytes_lbl = format_bytes(total_downloaded_bytes);
            log(&format!("[PROGRESS] {done_now}/{total_now} — {bytes_lbl}"));
            saved_list.insert(format!("{rel_str} ({})", format_bytes(bytes.len() as u64)));

            let save_path = output_dir.join(&rel);
            if let Some(parent) = save_path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::write(&save_path, &bytes).map_err(|e| e.to_string())?;

            if is_code_file(&actual) {
                for dep in extract_dependencies(&String::from_utf8_lossy(&bytes), &entry.repo_path) {
                    if !checked.contains(&dep.to_ascii_lowercase()) {
                        queue.push_back((dep, Some((entry.owner.clone(), entry.repo.clone(), resolved_ref.clone()))));
                    }
                }
            }
        }
    }

    for ini in &ini_list {
        if let Some(ref p) = migrate_preset_ini(ini, output_dir, &renames) {
            log(&format!("[MIGRATED] Updated preset saved to: {}", p.display()));
        }
    }

    for dll in missing_dlls {
        missing.insert(dll);
    }

    let final_missing: Vec<String> = missing
        .into_iter()
        .filter(|m| !downloaded.contains(&m.to_ascii_lowercase()))
        .collect();
    let log_path = report_dir.join(format!("{report_stem}_shadesync.log"));
    let mut report = vec![
        format!("ShadeSync Report - {}", Local::now().format("%Y-%m-%d %H:%M:%S")),
        format!("Target Path : {}", target_path.display()),
        format!("Output Dir  : {}", output_dir.display()),
        "=".repeat(64),
    ];

    if let Some((ref dll_p, arch_lbl, api_lbl, override_cmd)) = dll_summary {
        report.push("DLL & LAUNCH CONFIGURATION".into());
        report.push("-".repeat(64));
        report.push(format!(
            "  ReShade Add-on DLL : {} ({}, {})",
            dll_p.file_name().unwrap_or_default().to_string_lossy(),
            arch_lbl,
            api_lbl
        ));
        report.push(format!("  Installed Location : {}", dll_p.display()));
        report.push(format!("  Launch Option      : {override_cmd}"));
        report.push(String::new());
    }

    if !final_missing.is_empty() {
        report.push(format!("ACTION REQUIRED — MISSING FILES ({}):", final_missing.len()));
        report.push("-".repeat(64));
        report.extend(final_missing.iter().map(|m| format!("  [MISSING] {m}")));
        report.push(String::new());
    }

    report.push(format!("NEWLY DOWNLOADED FILES ({}):", saved_list.len()));
    report.push("-".repeat(64));
    if saved_list.is_empty() {
        report.push("  (None)".into());
    } else {
        report.extend(saved_list.iter().map(|p| format!("  [OK] {p}")));
    }

    if !skipped_list.is_empty() {
        report.push(format!("\nVERIFIED & SKIPPED EXISTING FILES ({}):", skipped_list.len()));
        report.push("-".repeat(64));
        report.extend(skipped_list.iter().map(|p| format!("  [SKIP] {p}")));
    }
    if !history_restored.is_empty() {
        report.push("\nRESTORED HISTORICAL COMMIT VERSIONS:".into());
        report.push("-".repeat(64));
        report.extend(history_restored.iter().map(|h| format!("  [HISTORY] {h}")));
    }
    if !renames.is_empty() {
        report.push("\nRENAMED / MIGRATED SHADERS:".into());
        report.push("-".repeat(64));
        for (old, new_p) in &renames {
            report.push(format!("  [MIGRATED] {old} -> {}", new_p.display()));
        }
    }
    if !warnings.is_empty() {
        report.push("\nCOMPATIBILITY WARNINGS (MAJOR SHADER REWRITES):".into());
        report.push("-".repeat(64));
        for (old_n, new_n, sc, keys) in warnings {
            report.push(format!(
                "  - {old_n} -> {new_n} ({}% match) | Unmapped: {}",
                (sc * 100.0) as i32,
                keys.join(", ")
            ));
        }
    }

    report.push("\n================================================================".into());
    report.push("DETAILED SESSION LOG".into());
    report.push("================================================================".into());
    if let Ok(guard) = session_lines.lock() {
        report.extend(guard.iter().map(|l| format!("  {l}")));
    }

    let _ = fs::write(&log_path, report.join("\n") + "\n");

    log(&format!(
        "[DONE] Downloaded {} new file(s), verified {} existing file(s).",
        saved_list.len(),
        skipped_list.len()
    ));
    log(&format!("[REPORT] Report saved to: {}", log_path.display()));

    Ok(log_path)
}
