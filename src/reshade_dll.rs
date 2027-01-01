use crate::config::{cache_file, CACHE_TTL_SECS};
use crate::github::http_get_bytes;
use regex::Regex;
use std::{
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    X86,
    X64,
}

impl Arch {
    pub fn label(&self) -> &'static str {
        match self {
            Self::X86 => "32-bit (x86)",
            Self::X64 => "64-bit (x64)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicsApi {
    D3D8,
    D3D9,
    D3D10_11_12,
    OpenGL,
    Vulkan,
}

impl GraphicsApi {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::D3D8 => "Direct3D 8",
            Self::D3D9 => "Direct3D 9",
            Self::D3D10_11_12 => "Direct3D 10 / 11 / 12 (DXGI)",
            Self::OpenGL => "OpenGL",
            Self::Vulkan => "Vulkan",
        }
    }

    pub fn target_dll_name(&self, arch: Arch) -> &'static str {
        match self {
            Self::D3D8 => "d3d8.dll",
            Self::D3D9 => "d3d9.dll",
            Self::D3D10_11_12 => "dxgi.dll",
            Self::OpenGL => "opengl32.dll",
            Self::Vulkan => match arch {
                Arch::X64 => "ReShade64.dll",
                Arch::X86 => "ReShade32.dll",
            },
        }
    }

    pub fn wine_dll_override(&self) -> &'static str {
        match self {
            Self::D3D8 => r#"WINEDLLOVERRIDES="d3d8,d3dcompiler_47=n,b" %command%"#,
            Self::D3D9 => r#"WINEDLLOVERRIDES="d3d9,d3dcompiler_47=n,b" %command%"#,
            Self::D3D10_11_12 => r#"WINEDLLOVERRIDES="dxgi,d3dcompiler_47=n,b" %command%"#,
            Self::OpenGL => r#"WINEDLLOVERRIDES="opengl32,d3dcompiler_47=n,b" %command%"#,
            Self::Vulkan => r#"ENABLE_VK_LAYER_reshade=1 WINEDLLOVERRIDES="d3dcompiler_47=n,b" %command%"#,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExeAnalysis {
    pub target_dir: PathBuf,
    pub analyzed_exe: PathBuf,
    pub arch: Arch,
    pub api: GraphicsApi,
    pub ini_files: Vec<PathBuf>,
}

pub fn resolve_game_binary_and_dir(selected_path: &Path) -> (PathBuf, PathBuf) {
    let dir = if selected_path.is_dir() {
        selected_path.to_path_buf()
    } else {
        selected_path.parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
    };

    let has_preset_inis = fs::read_dir(&dir)
        .ok()
        .map(|rd| {
            rd.flatten().any(|e| {
                let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                e.path().is_file()
                    && name.ends_with(".ini")
                    && name != "reshade.ini"
                    && !name.ends_with("_migrated.ini")
            })
        })
        .unwrap_or(false);

    if has_preset_inis {
        return (selected_path.to_path_buf(), dir);
    }

    if let Some((ship_exe, ship_dir)) = find_shipping_exe(&dir, 0) {
        return (ship_exe, ship_dir);
    }

    (selected_path.to_path_buf(), dir)
}

fn find_shipping_exe(dir: &Path, depth: usize) -> Option<(PathBuf, PathBuf)> {
    if depth > 3 {
        return None;
    }
    let entries: Vec<_> = fs::read_dir(dir).ok()?.flatten().collect();
    for e in &entries {
        let p = e.path();
        if p.is_file() {
            let name = e.file_name().to_string_lossy().to_ascii_lowercase();
            if name.ends_with("-shipping.exe") {
                return Some((p, dir.to_path_buf()));
            }
        }
    }
    for e in entries {
        let p = e.path();
        if p.is_dir() {
            if let Some(found) = find_shipping_exe(&p, depth + 1) {
                return Some(found);
            }
        }
    }
    None
}

pub fn analyze_game_exe(selected_path: &Path) -> Result<ExeAnalysis, String> {
    if !selected_path.exists() {
        return Err(format!("Selected file does not exist: {}", selected_path.display()));
    }

    let (exe_path, target_dir) = resolve_game_binary_and_dir(selected_path);
    let (arch, api) = inspect_pe_binary(&exe_path).unwrap_or((Arch::X64, GraphicsApi::D3D10_11_12));

    let mut ini_files = Vec::new();
    if let Ok(rd) = fs::read_dir(&target_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_file() {
                let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                if name.ends_with(".ini")
                    && name != "reshade.ini"
                    && !name.ends_with("_migrated.ini")
                {
                    ini_files.push(p);
                }
            }
        }
    }
    ini_files.sort();

    Ok(ExeAnalysis {
        target_dir,
        analyzed_exe: exe_path,
        arch,
        api,
        ini_files,
    })
}

fn inspect_pe_binary(exe_path: &Path) -> Option<(Arch, GraphicsApi)> {
    let bytes = fs::read(exe_path).ok()?;
    if bytes.len() < 0x40 || &bytes[0..2] != b"MZ" {
        return None;
    }
    let pe_off = u32::from_le_bytes(bytes[0x3C..0x40].try_into().ok()?) as usize;
    if bytes.len() < pe_off + 24 || &bytes[pe_off..pe_off + 4] != b"PE\0\0" {
        return None;
    }
    let machine = u16::from_le_bytes(bytes[pe_off + 4..pe_off + 6].try_into().ok()?);
    let arch = match machine {
        0x8664 | 0xAA64 => Arch::X64,
        0x014c => Arch::X86,
        _ => Arch::X64,
    };

    let upper = String::from_utf8_lossy(&bytes).to_ascii_uppercase();
    let api = if upper.contains("D3D12.DLL")
        || upper.contains("D3D11.DLL")
        || upper.contains("D3D10.DLL")
        || upper.contains("DXGI.DLL")
    {
        GraphicsApi::D3D10_11_12
    } else if upper.contains("VULKAN-1.DLL") {
        GraphicsApi::Vulkan
    } else if upper.contains("D3D9.DLL") {
        GraphicsApi::D3D9
    } else if upper.contains("D3D8.DLL") {
        GraphicsApi::D3D8
    } else if upper.contains("OPENGL32.DLL") {
        GraphicsApi::OpenGL
    } else {
        GraphicsApi::D3D10_11_12
    };

    Some((arch, api))
}

fn reshade_addon_cache_dir() -> PathBuf {
    cache_file()
        .parent()
        .unwrap_or_else(|| Path::new("/tmp"))
        .join("shadesync_reshade_addon_dlls")
}

fn is_valid_pe_dll(path: &Path, min_bytes: u64) -> bool {
    let Ok(meta) = fs::metadata(path) else { return false };
    if meta.len() < min_bytes {
        return false;
    }
    let Ok(mut f) = fs::File::open(path) else { return false };
    let mut magic = [0u8; 2];
    f.read_exact(&mut magic).is_ok() && &magic == b"MZ"
}

pub fn ensure_reshade_addon_dlls<F: Fn(&str)>(force_refresh: bool, log: &F) -> Result<(PathBuf, PathBuf), String> {
    let dir = reshade_addon_cache_dir();
    let dll32 = dir.join("ReShade32.dll");
    let dll64 = dir.join("ReShade64.dll");
    let ver_file = dir.join("version.txt");

    let have_cached = is_valid_pe_dll(&dll32, 100_000) && is_valid_pe_dll(&dll64, 100_000);
    let cached_ver = fs::read_to_string(&ver_file).unwrap_or_default().trim().to_string();

    if have_cached && !force_refresh && !cached_ver.is_empty() {
        if let Ok(modified) = fs::metadata(&ver_file).and_then(|m| m.modified()) {
            let age = SystemTime::now().duration_since(modified).unwrap_or_default().as_secs();
            if age < CACHE_TTL_SECS {
                log(&format!("[RESHADE CACHE] Using cached ReShade Add-on {} ({})", cached_ver, dir.display()));
                return Ok((dll32, dll64));
            }
        }
    }

    log("Checking reshade.me for latest ReShade Add-on release...");
    let html_bytes = match http_get_bytes("https://reshade.me", "") {
        Ok(b) => b,
        Err(e) if have_cached => {
            log(&format!("[WARNING] Could not reach reshade.me ({e}); using cached {cached_ver}."));
            return Ok((dll32, dll64));
        }
        Err(e) => return Err(e),
    };

    let html = String::from_utf8_lossy(&html_bytes);
    let re = Regex::new(r#"href="([^"]*ReShade_Setup_([0-9.]+)_Addon\.exe)""#).map_err(|e| e.to_string())?;
    let caps = match re.captures(&html) {
        Some(c) => c,
        None if have_cached => {
            log(&format!("[WARNING] Could not parse reshade.me; using cached {cached_ver}."));
            return Ok((dll32, dll64));
        }
        None => return Err("Could not find ReShade_Setup_*_Addon.exe download link on reshade.me".into()),
    };

    let rel_url = caps.get(1).unwrap().as_str();
    let remote_ver = format!("v{}", caps.get(2).unwrap().as_str());

    if have_cached && cached_ver == remote_ver && !force_refresh {
        let _ = fs::write(&ver_file, &remote_ver);
        log(&format!("[RESHADE CACHE] Already on latest ReShade Add-on {remote_ver}."));
        return Ok((dll32, dll64));
    }

    let setup_url = if rel_url.starts_with("http") {
        rel_url.to_string()
    } else {
        ["https://reshade.me", rel_url.trim_start_matches('/')].join("/")
    };

    log(&format!("Downloading official ReShade Add-on {remote_ver}: {setup_url}"));
    let exe_bytes = http_get_bytes(&setup_url, "")?;

    let zip_start = exe_bytes
        .windows(4)
        .position(|w| w == b"PK\x03\x04")
        .ok_or_else(|| "Downloaded ReShade Add-on installer did not contain embedded ZIP archive".to_string())?;

    let cursor = Cursor::new(&exe_bytes[zip_start..]);
    let mut archive = zip::ZipArchive::new(cursor).map_err(|e| format!("Failed to parse ReShade archive: {e}"))?;

    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    for idx in 0..archive.len() {
        let mut file = archive.by_index(idx).map_err(|e| e.to_string())?;
        let raw_name = file.name().to_string();
        let base_name = raw_name.rsplit(['/', '\\']).next().unwrap_or(&raw_name);
        if base_name.eq_ignore_ascii_case("ReShade32.dll") || base_name.eq_ignore_ascii_case("ReShade64.dll") {
            let mut out_bytes = Vec::new();
            file.read_to_end(&mut out_bytes).map_err(|e| e.to_string())?;
            let target_name = if base_name.eq_ignore_ascii_case("ReShade64.dll") {
                "ReShade64.dll"
            } else {
                "ReShade32.dll"
            };
            fs::write(dir.join(target_name), out_bytes).map_err(|e| e.to_string())?;
        }
    }

    if !is_valid_pe_dll(&dll32, 100_000) || !is_valid_pe_dll(&dll64, 100_000) {
        return Err("Failed to extract valid ReShade32.dll and ReShade64.dll from Add-on installer".into());
    }

    let _ = fs::write(&ver_file, &remote_ver);
    log(&format!("[RESHADE ADD-ON] Cached official ReShade {remote_ver} (ReShade32.dll & ReShade64.dll)."));
    Ok((dll32, dll64))
}

pub fn ensure_d3dcompiler_47<F: Fn(&str)>(arch: Arch, log: &F) -> Result<PathBuf, String> {
    let dir = reshade_addon_cache_dir();
    let (cache_name, proton_subpaths, sys_paths, lutris_path, moz_platform): (
        &str,
        &[&str],
        &[&str],
        &str,
        &str,
    ) = match arch {
        Arch::X64 => (
            "d3dcompiler_47_64.dll",
            &[
                "files/lib64/wine/x86_64-windows/d3dcompiler_47.dll",
                "files/lib/wine/x86_64-windows/d3dcompiler_47.dll",
            ],
            &[
                "/usr/lib/wine/x86_64-windows/d3dcompiler_47.dll",
                "/usr/lib64/wine/x86_64-windows/d3dcompiler_47.dll",
            ],
            "files/tools/dll/d3dcompiler_47.dll",
            "win64",
        ),
        Arch::X86 => (
            "d3dcompiler_47_32.dll",
            &["files/lib/wine/i386-windows/d3dcompiler_47.dll"],
            &[
                "/usr/lib32/wine/i386-windows/d3dcompiler_47.dll",
                "/usr/lib/wine/i386-windows/d3dcompiler_47.dll",
            ],
            "files/tools/dll/d3dcompiler_47_32.dll",
            "win32",
        ),
    };

    let cached_path = dir.join(cache_name);
    if is_valid_pe_dll(&cached_path, 200_000) {
        return Ok(cached_path);
    }

    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    if let Some(home) = dirs::home_dir() {
        for root in [
            home.join(".local/share/Steam/steamapps/common"),
            home.join(".steam/steam/steamapps/common"),
            home.join(".local/share/Steam/compatibilitytools.d"),
            home.join(".steam/root/compatibilitytools.d"),
        ] {
            if let Ok(entries) = fs::read_dir(&root) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.contains("Proton") {
                        for sub in proton_subpaths {
                            let candidate = entry.path().join(sub);
                            if is_valid_pe_dll(&candidate, 200_000) && fs::copy(&candidate, &cached_path).is_ok() {
                                log(&format!("[D3DCOMPILER] Sourced from local {} -> {}", name, cached_path.display()));
                                return Ok(cached_path);
                            }
                        }
                    }
                }
            }
        }
    }

    for sys in sys_paths {
        let candidate = Path::new(sys);
        if is_valid_pe_dll(candidate, 200_000) && fs::copy(candidate, &cached_path).is_ok() {
            log(&format!("[D3DCOMPILER] Sourced from system Wine ({sys})"));
            return Ok(cached_path);
        }
    }

    let lutris_url = ["https://lutris.net", lutris_path].join("/");
    log(&format!("Downloading {} ({}) from Lutris CDN...", cache_name, arch.label()));
    if let Ok(bytes) = http_get_bytes(&lutris_url, "") {
        if bytes.len() > 200_000 && &bytes[0..2] == b"MZ" {
            fs::write(&cached_path, &bytes).map_err(|e| e.to_string())?;
            log(&format!("[D3DCOMPILER] Cached from Lutris CDN -> {}", cached_path.display()));
            return Ok(cached_path);
        }
    }

    let moz_url = format!(
        "https://mozilla.org{}&lang=en-US",
        moz_platform
    );
    log(&format!("Trying Mozilla Firefox official archive fallback ({})...", arch.label()));
    if let Ok(archive_bytes) = http_get_bytes(&moz_url, "") {
        if let Some(zip_start) = archive_bytes.windows(4).position(|w| w == b"PK\x03\x04") {
            if let Ok(mut archive) = zip::ZipArchive::new(Cursor::new(&archive_bytes[zip_start..])) {
                for idx in 0..archive.len() {
                    if let Ok(mut file) = archive.by_index(idx) {
                        let base = file.name().rsplit(['/', '\\']).next().unwrap_or("");
                        if base.eq_ignore_ascii_case("d3dcompiler_47.dll") {
                            let mut dll_bytes = Vec::new();
                            if file.read_to_end(&mut dll_bytes).is_ok()
                                && dll_bytes.len() > 200_000
                                && &dll_bytes[0..2] == b"MZ"
                            {
                                fs::write(&cached_path, &dll_bytes).map_err(|e| e.to_string())?;
                                log(&format!("[D3DCOMPILER] Extracted from official Mozilla package -> {}", cached_path.display()));
                                return Ok(cached_path);
                            }
                        }
                    }
                }
            }
        }
    }

    Err("Could not locate or download d3dcompiler_47.dll from Proton, Wine, Lutris, or Mozilla".into())
}

pub fn install_reshade_dll_for_exe<F: Fn(&str)>(
    analysis: &ExeAnalysis,
    force_refresh: bool,
    log: &F,
) -> Result<(PathBuf, &'static str, Vec<String>), String> {
    let mut missing_dlls = Vec::new();
    let (dll32, dll64) = ensure_reshade_addon_dlls(force_refresh, log)?;
    let src_dll = match analysis.arch {
        Arch::X64 => dll64,
        Arch::X86 => dll32,
    };

    let target_name = analysis.api.target_dll_name(analysis.arch);
    let dest_dll = analysis.target_dir.join(target_name);
    fs::copy(&src_dll, &dest_dll).map_err(|e| format!("Failed to write {target_name}: {e}"))?;

    match ensure_d3dcompiler_47(analysis.arch, log) {
        Ok(compiler_src) => {
            let dest_compiler = analysis.target_dir.join("d3dcompiler_47.dll");
            if fs::copy(&compiler_src, &dest_compiler).is_ok() {
                log(&format!(
                    "[D3DCOMPILER] Installed d3dcompiler_47.dll ({}) -> {}",
                    analysis.arch.label(),
                    dest_compiler.display()
                ));
            } else {
                missing_dlls.push(format!("d3dcompiler_47.dll ({})", analysis.arch.label()));
            }
        }
        Err(e) => {
            log(&format!("[MISSING] d3dcompiler_47.dll ({}) — {e}", analysis.arch.label()));
            missing_dlls.push(format!("d3dcompiler_47.dll ({})", analysis.arch.label()));
        }
    }

    let reshade_ini = analysis.target_dir.join("ReShade.ini");
    if !reshade_ini.is_file() {
        let first_preset = analysis
            .ini_files
            .first()
            .and_then(|p| p.file_name())
            .map(|n| format!(".\\{}", n.to_string_lossy()))
            .unwrap_or_else(|| ".\\ReShadePreset.ini".into());

        let ini_body = format!(
            "[GENERAL]\nEffectSearchPaths=.\\reshade-shaders\\Shaders\n\
             TextureSearchPaths=.\\reshade-shaders\\Textures\n\
             PresetPath={first_preset}\n"
        );
        let _ = fs::write(reshade_ini, ini_body);
    }

    let override_cmd = analysis.api.wine_dll_override();
    log(&format!(
        "[RESHADE ADD-ON DLL] Installed {} ({}, {}) -> {}",
        target_name,
        analysis.arch.label(),
        analysis.api.display_name(),
        dest_dll.display()
    ));

    Ok((dest_dll, override_cmd, missing_dlls))
}

fn is_reshade_dll(path: &Path) -> bool {
    let Ok(bytes) = fs::read(path) else { return false };
    let upper = String::from_utf8_lossy(&bytes).to_ascii_uppercase();
    upper.contains("RESHADE") || upper.contains("CROSIRE")
}

pub fn remove_reshade_from_target<F: Fn(&str)>(selected_path: &Path, log: &F) -> Result<usize, String> {
    if !selected_path.exists() {
        return Err(format!("Selected path does not exist: {}", selected_path.display()));
    }

    let (_, target_dir) = resolve_game_binary_and_dir(selected_path);
    let mut removed_count = 0usize;

    for dll_name in ["dxgi.dll", "d3d9.dll", "d3d8.dll", "opengl32.dll", "ReShade64.dll", "ReShade32.dll"] {
        let p = target_dir.join(dll_name);
        if p.is_file() {
            if is_reshade_dll(&p) {
                fs::remove_file(&p).map_err(|e| format!("Failed to remove {dll_name}: {e}"))?;
                log(&format!("[REMOVED] {}", p.display()));
                removed_count += 1;
            } else {
                log(&format!("[SKIPPED] {} (not a ReShade DLL)", p.display()));
            }
        }
    }

    for extra in ["d3dcompiler_47.dll", "ReShade.ini", "ReShade.log"] {
        let p = target_dir.join(extra);
        if p.is_file() {
            fs::remove_file(&p).map_err(|e| format!("Failed to remove {extra}: {e}"))?;
            log(&format!("[REMOVED] {}", p.display()));
            removed_count += 1;
        }
    }

    let shaders_dir = target_dir.join("reshade-shaders");
    if shaders_dir.is_dir() {
        fs::remove_dir_all(&shaders_dir)
            .map_err(|e| format!("Failed to remove reshade-shaders/: {e}"))?;
        log(&format!("[REMOVED DIR] {}", shaders_dir.display()));
        removed_count += 1;
    }

    if let Ok(entries) = fs::read_dir(&target_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                if name.ends_with("_shadesync.log") || name.ends_with("_migrated.ini") {
                    if fs::remove_file(&p).is_ok() {
                        log(&format!("[REMOVED] {}", p.display()));
                        removed_count += 1;
                    }
                }
            }
        }
    }

    if removed_count == 0 {
        log("Nothing to remove: no ReShade or ShadeSync files found in target directory.");
    } else {
        log(&format!(
            "\nDone! Removed {removed_count} ReShade/ShadeSync item(s) (original .ini presets preserved)."
        ));
    }

    Ok(removed_count)
}

pub fn has_reshade_files(selected_path: &Path) -> bool {
    if !selected_path.exists() {
        return false;
    }
    let (_, target_dir) = resolve_game_binary_and_dir(selected_path);
    if target_dir.join("reshade-shaders").is_dir() {
        return true;
    }
    for extra in ["d3dcompiler_47.dll", "ReShade.ini", "ReShade.log"] {
        if target_dir.join(extra).is_file() {
            return true;
        }
    }
    for dll_name in ["dxgi.dll", "d3d9.dll", "d3d8.dll", "opengl32.dll", "ReShade64.dll", "ReShade32.dll"] {
        let p = target_dir.join(dll_name);
        if p.is_file() && is_reshade_dll(&p) {
            return true;
        }
    }
    false
}

