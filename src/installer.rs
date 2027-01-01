use std::{fs, path::PathBuf, process::Command};

pub const ICON_SVG: &str = include_str!("../assets/icon.svg");

fn icon_hash_name() -> String {
    let mut h: u32 = 0x811c_9dc5;
    for &b in ICON_SVG.as_bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    format!("shadesync-{h:08x}")
}

fn bin_path() -> PathBuf {
    dirs::home_dir().unwrap_or_default().join(".local/bin/shadesync")
}

fn hicolor_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".local/share"))
        .join("icons/hicolor")
}

fn apps_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".local/share"))
        .join("applications")
}

fn desktop_path() -> PathBuf {
    apps_dir().join("shadesync.desktop")
}

fn desktop_alias_path() -> PathBuf {
    apps_dir().join("ShadeSync.desktop")
}

pub fn is_app_installed() -> bool {
    bin_path().is_file() && desktop_path().is_file()
}

fn cleanup_stale_icons(keep_name: &str) {
    let subdirs = ["scalable/apps", "32x32/apps", "48x48/apps", "64x64/apps", "128x128/apps", "256x256/apps"];
    for sub in subdirs {
        let dir = hicolor_dir().join(sub);
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let fname = entry.file_name().to_string_lossy().to_string();
                if fname.starts_with("shadesync") && !fname.starts_with(keep_name) {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
    }
}

fn refresh_desktop_caches() {
    let icons = hicolor_dir();
    let _ = Command::new("touch").arg(&icons).status();
    let _ = Command::new("update-desktop-database").arg(apps_dir()).status();
    let _ = Command::new("gtk-update-icon-cache").args(["-f", "-t"]).arg(&icons).status();
    if let Some(cache_dir) = dirs::cache_dir() {
        let _ = fs::remove_file(cache_dir.join("icon-cache.kcache"));
    }
    let _ = Command::new("kbuildsycoca6").status();
}

fn sync_all_icon_sizes(icon_name: &str, normalized_svg: &str) -> bool {
    let mut updated = false;
    let svg_p = hicolor_dir().join(format!("scalable/apps/{icon_name}.svg"));
    if fs::read_to_string(&svg_p).unwrap_or_default() != normalized_svg {
        if let Some(parent) = svg_p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if fs::write(&svg_p, normalized_svg).is_ok() {
            updated = true;
        }
    }

    for sz in [32u32, 48, 64, 128, 256] {
        let png_p = hicolor_dir().join(format!("{sz}x{sz}/apps/{icon_name}.png"));
        if let Some(png_bytes) = crate::ui::theme::render_best_icon_png(normalized_svg, sz) {
            if fs::read(&png_p).unwrap_or_default() != png_bytes {
                if let Some(parent) = png_p.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                if fs::write(&png_p, png_bytes).is_ok() {
                    updated = true;
                }
            }
        }
    }

    cleanup_stale_icons(icon_name);
    updated
}

pub fn ensure_runtime_desktop_icon() {
    let dsk_p = desktop_path();
    let alias_p = desktop_alias_path();
    let icon_name = icon_hash_name();
    let normalized_svg = crate::ui::theme::normalize_svg(ICON_SVG);
    let mut updated = sync_all_icon_sizes(&icon_name, &normalized_svg);

    let exec_target = if bin_path().is_file() {
        bin_path().display().to_string()
    } else {
        std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "shadesync".into())
    };
    let desired_dsk = format!(
        "[Desktop Entry]\nType=Application\nName=ShadeSync\n\
         Comment=ReShade & shader sync tool for Linux
         Exec=\"{exec_target}\"\nIcon={icon_name}\nTerminal=false\nCategories=Game;Utility;\n\
         StartupWMClass=shadesync\n"
    );
    let desired_alias = format!(
        "[Desktop Entry]\nType=Application\nName=ShadeSync\n\
         Exec=\"{exec_target}\"\nIcon={icon_name}\nNoDisplay=true\n\
         StartupWMClass=ShadeSync\n"
    );

    if fs::read_to_string(&dsk_p).unwrap_or_default() != desired_dsk {
        let _ = fs::create_dir_all(apps_dir());
        if fs::write(&dsk_p, desired_dsk).is_ok() {
            updated = true;
        }
    }
    if fs::read_to_string(&alias_p).unwrap_or_default() != desired_alias {
        let _ = fs::create_dir_all(apps_dir());
        if fs::write(&alias_p, desired_alias).is_ok() {
            updated = true;
        }
    }

    if updated {
        refresh_desktop_caches();
    }
}

pub fn install_app() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let bin = bin_path();
    if let Some(parent) = bin.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::copy(&exe, &bin).map_err(|e| format!("Failed to copy binary: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o755));
    }
    ensure_runtime_desktop_icon();
    refresh_desktop_caches();
    Ok(())
}

pub fn uninstall_app() -> Result<(), String> {
    let _ = fs::remove_file(bin_path());
    cleanup_stale_icons("__none__");
    let _ = fs::remove_file(desktop_path());
    let _ = fs::remove_file(desktop_alias_path());
    refresh_desktop_caches();
    Ok(())
}
