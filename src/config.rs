use serde::{Deserialize, Serialize};
use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf};

pub const CACHE_TTL_SECS: u64 = 86_400;
pub const CODE_EXTS: &[&str] = &[".fx", ".fxh"];
pub const TEXTURE_EXTS: &[&str] = &[".png", ".jpg", ".jpeg", ".dds", ".bmp", ".tga"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RepoSpec {
    pub owner: String,
    pub repo: String,
    pub branch: String,
}

impl RepoSpec {
    pub fn new(owner: &str, repo: &str, branch: &str) -> Self {
        Self { owner: owner.into(), repo: repo.into(), branch: branch.into() }
    }
    pub fn label(&self) -> String {
        format!("{}/{}@{}", self.owner, self.repo, self.branch)
    }
    pub fn parse(raw: &str) -> Option<Self> {
        let (path, branch) = raw.trim().split_once('@')?;
        let (owner, repo) = path.split_once('/')?;
        if owner.is_empty() || repo.is_empty() || branch.is_empty() {
            return None;
        }
        Some(Self::new(owner, repo, branch))
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Auto,
    Light,
    Dark,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub github_token: String,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default = "default_true")]
    pub glassy: bool,
    #[serde(default = "default_repos")]
    pub repos: Vec<RepoSpec>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            github_token: String::new(),
            theme: ThemeMode::Auto,
            glassy: true,
            repos: default_repos(),
        }
    }
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")).join("shadesync")
}
pub fn config_file() -> PathBuf {
    config_dir().join("config.json")
}
pub fn cache_file() -> PathBuf {
    dirs::cache_dir().unwrap_or_else(|| PathBuf::from("/tmp")).join("shadesync_repo_cache.json")
}

pub fn load_settings() -> Settings {
    let mut s: Settings = fs::read_to_string(config_file())
        .ok()
        .and_then(|txt| serde_json::from_str(&txt).ok())
        .unwrap_or_default();
    if s.repos.is_empty() {
        s.repos = default_repos();
    }
    if let Ok(env_tok) = std::env::var("GITHUB_TOKEN") {
        if !env_tok.trim().is_empty() {
            s.github_token = env_tok.trim().to_string();
        }
    }
    s
}

pub fn save_settings(settings: &Settings) {
    let _ = fs::create_dir_all(config_dir());
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let path = config_file();
        if fs::write(&path, json).is_ok() {
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
        }
    }
}

pub fn resolve_alias(lower_base: &str) -> Option<&'static str> {
    match lower_base {
        "quint_mxao.fx" => Some("immerse_mxao.fx"),
        "quint_rtgi.fx" => Some("immerse_rtgi.fx"),
        "quint_ssr.fx" => Some("immerse_ssr.fx"),
        "quint_dof.fx" => Some("immerse_dof.fx"),
        "quint_bloom.fx" => Some("meteor_bloom.fx"),
        "quint_sharp.fx" => Some("immerse_sharpen.fx"),
        "shared.fxh" | "sweet.fxh" => Some("reshade.fxh"),
        "cineshader.fx" => Some("cinematicdof.fx"),
        "depthoffield.fx" => Some("dof.fx"),
        "ambientocclusion.fx" => Some("mxao.fx"),
        "gaussian.fx" => Some("gaussianblur.fx"),
        "hdr.fx" => Some("fakehdr.fx"),
        "lensflare.fx" => Some("magicbloom.fx"),
        _ => None,
    }
}

pub fn has_ext(name: &str, exts: &[&str]) -> bool {
    let lower = name.to_ascii_lowercase();
    exts.iter().any(|e| lower.ends_with(e))
}
pub fn is_code_file(name: &str) -> bool { has_ext(name, CODE_EXTS) }
pub fn is_texture_file(name: &str) -> bool { has_ext(name, TEXTURE_EXTS) }
pub fn is_asset_file(name: &str) -> bool { is_code_file(name) || is_texture_file(name) }

pub fn default_repos() -> Vec<RepoSpec> {
    [
        ("crosire", "reshade-shaders", "slim"),
        ("crosire", "reshade-shaders", "legacy"),
        ("CeeJayDK", "SweetFX", "master"),
        ("martymcmodding", "qUINT", "master"),
        ("martymcmodding", "iMMERSE", "main"),
        ("martymcmodding", "METEOR", "main"),
        ("prod80", "prod80-ReShade-Repository", "master"),
        ("FransBouma", "OtisFX", "master"),
        ("BlueSkyDefender", "AstrayFX", "master"),
        ("BlueSkyDefender", "Depth3D", "master"),
        ("Fubaxiusz", "fubax-shaders", "master"),
        ("luluco250", "FXShaders", "master"),
        ("Daodan317081", "reshade-shaders", "master"),
        ("brussell1", "Shaders", "master"),
        ("originalnicodr", "CorgiFX", "master"),
        ("LordKobra", "CobraFX", "master"),
        ("LordOfLunacy", "Insane-Shaders", "master"),
        ("AlucardDH", "dh-reshade-shaders", "master"),
        ("vortigern11", "vort_Shaders", "main"),
        ("mj-ehsan", "NiceGuy-Shaders", "main"),
        ("rj200", "Glamarye_Fast_Effects_for_ReShade", "main"),
        ("Heathen", "Pirate-Shaders", "master"),
        ("IAmTreyM", "SHADERDECK", "main"),
        ("Zenteon", "ZN_FX", "main"),
        ("Zenteon", "QuarkFX", "main"),
        ("papadanku", "CShade", "main"),
        ("smolbbsoop", "smolbbsoopshaders", "main"),
        ("AlexTuduran", "FGFX", "main"),
        ("EndlesslyFlowering", "ReShade_HDR_shaders", "master"),
        ("Filoppi", "PumboAutoHDR", "master"),
        ("Matsilagi", "RSRetroArch", "main"),
        ("akgunter", "crt-royale-reshade", "master"),
        ("Mortalitas", "GShade-Shaders", "master"),
        ("BarbatosAWLS", "Reshade-Shaders", "main"),
    ]
    .into_iter()
    .map(|(o, r, b)| RepoSpec::new(o, r, b))
    .collect()
}
