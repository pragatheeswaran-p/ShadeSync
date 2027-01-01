use crate::config::{is_asset_file, is_code_file, is_texture_file, resolve_alias};
use crate::github::IndexEntry;
use regex::Regex;
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    fs,
    path::{Component, Path, PathBuf},
    sync::OnceLock,
};

pub fn strip_hlsl_comments(code: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r#"("(?:\\.|[^"\\])*")|//[^\r\n]*|/\*[\s\S]*?\*/"#).unwrap()
    });
    re.replace_all(code, |caps: &regex::Captures| {
        caps.get(1).map_or(" ", |m| m.as_str()).to_string()
    })
    .into_owned()
}

pub fn basename(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

pub fn parse_preset_ini(ini_path: &Path) -> Result<(Vec<String>, HashMap<String, Vec<String>>), String> {
    let raw = fs::read_to_string(ini_path)
        .map_err(|e| format!("Failed to read preset {}: {e}", ini_path.display()))?;
    let text = raw.strip_prefix('\u{feff}').unwrap_or(&raw);

    let mut needed = BTreeSet::new();
    let mut shader_params: HashMap<String, Vec<String>> = HashMap::new();
    let mut current_section = String::new();

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            current_section = trimmed[1..trimmed.len() - 1].trim().to_string();
            continue;
        }
        let Some((key, val)) = trimmed.split_once('=') else { continue };
        let key = key.trim();
        let val = val.trim();

        if current_section.to_ascii_lowercase().ends_with(".fx") {
            shader_params
                .entry(current_section.to_ascii_lowercase())
                .or_default()
                .push(key.to_string());
        }

        if key.eq_ignore_ascii_case("techniques") {
            for item in val.split(',') {
                if let Some((_, fx)) = item.trim().split_once('@') {
                    let fx = fx.trim();
                    if !fx.is_empty() {
                        needed.insert(basename(fx).to_string());
                    }
                }
            }
        }

        for token in val.split(',') {
            let cleaned = token.trim().trim_matches('"').trim_matches('\'');
            if is_texture_file(cleaned) {
                needed.insert(basename(cleaned).to_string());
            }
        }
    }

    Ok((needed.into_iter().collect(), shader_params))
}

fn normalize_rel_path(base_dir: &str, rel: &str) -> Option<String> {
    let mut stack: Vec<&str> = base_dir.split('/').filter(|s| !s.is_empty()).collect();
    for comp in Path::new(rel).components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => { stack.pop()?; }
            Component::Normal(os) => stack.push(os.to_str()?),
            _ => return None,
        }
    }
    Some(stack.join("/"))
}

pub fn extract_dependencies(code: &str, current_repo_path: &str) -> Vec<String> {
    let clean = strip_hlsl_comments(code);
    let mut deps = BTreeSet::new();
    let current_dir = current_repo_path
        .rsplit_once('/')
        .map(|(d, _)| d)
        .unwrap_or("");

    let mut add = |raw: &str| {
        let p = raw.replace('\\', "/").trim().to_string();
        if p.is_empty() || p.contains("://") {
            return;
        }
        if !current_dir.is_empty() && (p.starts_with("./") || p.starts_with("../")) {
            if let Some(resolved) = normalize_rel_path(current_dir, &p) {
                deps.insert(resolved);
            }
        }
        deps.insert(p.trim_start_matches("./").to_string());
        deps.insert(basename(&p).to_string());
    };

    static RE_INC: OnceLock<Regex> = OnceLock::new();
    static RE_DEF: OnceLock<Regex> = OnceLock::new();
    static RE_SRC: OnceLock<Regex> = OnceLock::new();
    static RE_LIT: OnceLock<Regex> = OnceLock::new();

    let re_inc = RE_INC.get_or_init(|| Regex::new(r#"(?m)^\s*#\s*include\s*[<"]([^>"]+)[>"]"#).unwrap());
    let re_def = RE_DEF.get_or_init(|| Regex::new(r#"(?m)^\s*#\s*define\s+([A-Za-z_]\w*)\s+"([^"]+)""#).unwrap());
    let re_src = RE_SRC.get_or_init(|| Regex::new(r#"(?i)\bsource\s*=\s*([^;>]+)"#).unwrap());
    let re_lit = RE_LIT.get_or_init(|| Regex::new(r#""([^"\r\n]+)""#).unwrap());

    for cap in re_inc.captures_iter(&clean) {
        let inc = &cap[1];
        if is_code_file(inc) {
            add(inc);
        }
    }

    let mut macros = HashMap::new();
    for cap in re_def.captures_iter(&clean) {
        let name = cap[1].to_string();
        let val = cap[2].to_string();
        if is_asset_file(&val) {
            add(&val);
        }
        macros.insert(name, val);
    }

    for cap in re_src.captures_iter(&clean) {
        let expr = cap[1].trim();
        if expr.starts_with('"') && expr.ends_with('"') && expr.len() >= 2 {
            let val = &expr[1..expr.len() - 1];
            if is_texture_file(val) {
                add(val);
            }
        } else if let Some(val) = macros.get(expr) {
            if is_texture_file(val) {
                add(val);
            }
        }
    }

    for cap in re_lit.captures_iter(&clean) {
        let lit = &cap[1];
        if is_asset_file(lit) {
            add(lit);
        }
    }

    deps.into_iter().collect()
}

pub fn check_shader_compatibility(ini_keys: &[String], fx_code: &str) -> (f32, Vec<String>) {
    if ini_keys.is_empty() {
        return (1.0, Vec::new());
    }
    let clean = strip_hlsl_comments(fx_code);
    static RE_UNI: OnceLock<Regex> = OnceLock::new();
    let re_uni = RE_UNI.get_or_init(|| Regex::new(r"\buniform\s+\w+\s+([A-Za-z_]\w*)").unwrap());
    let uniforms: HashSet<String> = re_uni.captures_iter(&clean).map(|c| c[1].to_string()).collect();

    let missing: Vec<String> = ini_keys
        .iter()
        .filter(|k| !uniforms.contains(*k))
        .cloned()
        .collect();
    let matched = ini_keys.len() - missing.len();
    (matched as f32 / ini_keys.len() as f32, missing)
}

pub fn relative_save_path(repo_path: &str, filename: &str) -> PathBuf {
    if filename.to_ascii_lowercase().ends_with(".fx") {
        return PathBuf::from("Shaders").join(filename);
    }
    let parts: Vec<&str> = repo_path.split('/').collect();
    for (idx, part) in parts.iter().enumerate() {
        if part.eq_ignore_ascii_case("shaders") {
            let mut p = PathBuf::from("Shaders");
            for seg in &parts[idx + 1..] {
                p.push(seg);
            }
            return p;
        }
        if part.eq_ignore_ascii_case("textures") {
            let mut p = PathBuf::from("Textures");
            for seg in &parts[idx + 1..] {
                p.push(seg);
            }
            return p;
        }
    }
    let dir = if is_texture_file(filename) { "Textures" } else { "Shaders" };
    PathBuf::from(dir).join(filename)
}

pub fn find_candidates(index: &HashMap<String, Vec<IndexEntry>>, target: &str) -> Vec<IndexEntry> {
    let norm = target.replace('\\', "/").trim_start_matches("./").to_ascii_lowercase();
    let base = basename(&norm);
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    let mut push_all = |entries: Option<&Vec<IndexEntry>>| {
        if let Some(list) = entries {
            for e in list {
                if seen.insert(e.raw_url.clone()) {
                    out.push(e.clone());
                }
            }
        }
    };

    push_all(index.get(&norm));
    let suffix = format!("/{norm}");
    for (k, v) in index {
        if k.ends_with(&suffix) {
            push_all(Some(v));
        }
    }
    push_all(index.get(base));
    if let Some(alias) = resolve_alias(base) {
        push_all(index.get(alias));
    }
    out
}
