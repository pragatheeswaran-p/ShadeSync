# ShadeSync

**ShadeSync** is a fast, pure-Rust **ReShade & shader sync tool for Linux** (desktop GUI & CLI) that inspects your game's Windows executable (`.exe`) or ReShade preset (`.ini`), installs the matching official **ReShade Add-on** DLL (`dxgi.dll`, `d3d9.dll`, `d3d8.dll`, `opengl32.dll`, or `ReShade64.dll`/`ReShade32.dll` for Vulkan) alongside `d3dcompiler_47.dll`, resolves and syncs **only** the exact shaders (`.fx`), headers (`.fxh`), and textures required across all `.ini` presets in the game directory, and outputs the ready-to-copy Steam/Lutris launch option.

## Screenshots

<table>
  <tr>
    <td width="50%"><img src="screenshots/ShadeSync_01.png" alt="ShadeSync Screenshot 1" /></td>
    <td width="50%"><img src="screenshots/ShadeSync_02.png" alt="ShadeSync Screenshot 2" /></td>
  </tr>
  <tr>
    <td width="50%"><img src="screenshots/ShadeSync_03.png" alt="ShadeSync Screenshot 3" /></td>
    <td width="50%"><img src="screenshots/ShadeSync_04.png" alt="ShadeSync Screenshot 4" /></td>
  </tr>
</table>

---

## Features

* **Automatic Game `.exe` API & Architecture Detection:** Inspects the PE binary (`32-bit` vs `64-bit`, `Direct3D 8/9/10/11/12`, `OpenGL`, `Vulkan`, and Unreal Engine `*-Shipping.exe` subfolders), extracts `ReShade32.dll` / `ReShade64.dll` from the latest official **ReShade Add-on** release, renames it to the required hook DLL (`dxgi.dll`, `d3d9.dll`, `d3d8.dll`, `opengl32.dll`, or `ReShade64.dll`/`ReShade32.dll` for Vulkan), bundles `d3dcompiler_47.dll`, generates `ReShade.ini`, and prints the ready-to-copy `WINEDLLOVERRIDES` / `ENABLE_VK_LAYER_reshade=1` launch command.
* **Multi-Preset Directory Sync & Clean Removal:** Scans every `.ini` preset in the game binary's directory and populates a clean `reshade-shaders/` folder with only the required shaders and textures—or cleanly removes ReShade DLLs, `ReShade.ini`, logs, and `reshade-shaders/` while keeping original `.ini` presets intact.
* **Pure-Rust Native Desktop UI (`egui` / `eframe`):** GPU-accelerated interface with live **Auto / Light / Dark** themes, native Wayland & X11 drag-and-drop, and zero GTK, Qt, or WebView dependencies.
* **Parallel Repository Indexing:** Uses `rayon` to index 34 ReShade shader repositories concurrently in under a second (cached locally for 24 hours).
* **Legacy Alias Migration, Commit Time-Machine & GitHub Fallback:** Maps renamed shaders (e.g., `qUINT_mxao.fx` → `iMMERSE_MXAO.fx`) into `<Preset>_migrated.ini`, restores compatible historical commits when INI sliders mismatch, and searches GitHub for unlisted or renamed shaders.

---

## Installation & Quick Start

### 1. Run or Install the Binary
```bash
sha256sum -c shadesync-linux-x86_64.sha256
chmod +x shadesync-linux-x86_64

# Launch the GUI
./shadesync-linux-x86_64

# Optional: Install to ~/.local/bin/shadesync and add to your Linux Application Menu
./shadesync-linux-x86_64 --install
```

### 2. Sync or Remove ReShade
1. Open **ShadeSync** from your application menu or terminal.
2. **Drag and drop** your game's `.exe` (or a ReShade `.ini`) into the window.
3. Click **Sync** (or **Remove ReShade** to uninstall ReShade DLLs and synced shaders while keeping your presets).
4. Copy the displayed **`WINEDLLOVERRIDES="..." %command%`** (or **`ENABLE_VK_LAYER_reshade=1 ...`** for Vulkan) string into Steam (Game Properties → Launch Options) or Lutris.

---

## CLI Usage

```bash
# Analyze Game.exe, install ReShade Add-on DLL + d3dcompiler_47.dll, and sync all .ini presets
shadesync /path/to/Game.exe

# Sync shaders only (skip ReShade DLL installation)
shadesync /path/to/Game.exe --no-dll

# Force overwrite existing local shaders and refresh cached repository index
shadesync /path/to/Game.exe --update --refresh

# Cleanly remove ReShade DLLs, ReShade.ini, logs, and reshade-shaders/ (keeps .ini presets)
shadesync /path/to/Game.exe --remove

# Sync a single preset .ini directly
shadesync /path/to/ReShadePreset.ini

# Save a GitHub token (raises rate limit from 60 to 5,000 req/hr + enables global code search)
shadesync -t YOUR_TOKEN --save-token

# Install or uninstall desktop integration
shadesync --install
shadesync --uninstall
```

---

## Building from Source

### Prerequisites
* Rust toolchain (`rustc` & `cargo` 1.75+)
* Standard Linux C linker & OpenGL/Wayland/X11 development headers (`libxkbcommon`, `libwayland`, `libGL`)

### Build Commands
```bash
chmod +x build.sh

# Build release binary (dist/shadesync-linux-x86_64) + .sha256
./build.sh --release

# Build and install to ~/.local/bin/shadesync & Application Menu
./build.sh --install

# Clean target/ and dist/
./build.sh --clean
```

---

## Project Structure

```text
shadesync/
├── Cargo.toml               # Rust dependencies & size-optimized LTO release profile
├── build.sh                 # Release build, SHA-256 checksum & install script
├── .gitignore               # Git ignore rules for target/, dist/ and local logs
├── README.md                # Project documentation
├── screenshots/             # UI screenshots
├── assets/
│   └── icon.svg             # Embedded vector SVG application icon
└── src/
    ├── main.rs              # CLI argument parser, splash screen & eframe viewport launcher
    ├── config.rs            # 34 default repos, aliases, theme settings & XDG paths
    ├── reshade_dll.rs       # PE architecture/API analyzer, ReShade DLL installer & remover
    ├── parser.rs            # Preset INI parser, HLSL comment stripper & dependency extractor
    ├── github.rs            # Parallel rayon Trees indexer, commit time-machine & GitHub fallback
    ├── downloader.rs        # Multi-INI + DLL sync engine, INI migrator & audit report writer
    ├── installer.rs         # ~/.local/bin/shadesync, SVG icon & Wayland/X11 .desktop integration
    └── ui/
        ├── mod.rs           # Main ShadeSyncApp state, background worker & header navigation
        ├── theme.rs         # Dark/Light palette, semantic buttons, fontconfig loader & SVG icon
        ├── fetcher_tab.rs   # Drag-and-drop card, EXE/INI picker, colored log & action bar
        └── settings_tab.rs  # Auto/Light/Dark pills, menu installer, GitHub token & repo list
```

---

## Credits & Indexed Shader Repositories

ShadeSync fetches upstream shaders directly from their official GitHub repositories and official ReShade Add-on binaries from [reshade.me](https://reshade.me). Full credit goes to **crosire** and all shader authors:

* **Core & Legacy:** [crosire/reshade-shaders](https://github.com) (`slim` & `legacy`), [CeeJayDK/SweetFX](https://github.com)
* **Marty McFly:** [martymcmodding/qUINT](https://github.com), [martymcmodding/iMMERSE](https://github.com), [martymcmodding/METEOR](https://github.com)
* **Post-Processing & Color Grading:** [prod80/prod80-ReShade-Repository](https://github.com), [FransBouma/OtisFX](https://github.com), [BlueSkyDefender/AstrayFX](https://github.com), [BlueSkyDefender/Depth3D](https://github.com), [Fubaxiusz/fubax-shaders](https://github.com), [luluco250/FXShaders](https://github.com), [Daodan317081/reshade-shaders](https://github.com), [brussell1/Shaders](https://github.com), [originalnicodr/CorgiFX](https://github.com), [LordKobra/CobraFX](https://github.com), [LordOfLunacy/Insane-Shaders](https://github.com), [AlucardDH/dh-reshade-shaders](https://github.com), [vortigern11/vort_Shaders](https://github.com), [mj-ehsan/NiceGuy-Shaders](https://github.com), [rj200/Glamarye_Fast_Effects_for_ReShade](https://github.com), [Heathen/Pirate-Shaders](https://github.com), [IAmTreyM/SHADERDECK](https://github.com), [Zenteon/ZN_FX](https://github.com), [Zenteon/QuarkFX](https://github.com), [papadanku/CShade](https://github.com), [smolbbsoop/smolbbsoopshaders](https://github.com), [AlexTuduran/FGFX](https://github.com), [BarbatosAWLS/Reshade-Shaders](https://github.com)
* **HDR, Retro & Community Packs:** [EndlesslyFlowering/ReShade_HDR_shaders](https://github.com), [Filoppi/PumboAutoHDR](https://github.com), [Matsilagi/RSRetroArch](https://github.com), [akgunter/crt-royale-reshade](https://github.com), [Mortalitas/GShade-Shaders](https://github.com)

---

## License

This project is licensed under the **MIT License** — see the [LICENSE](LICENSE) file for details.

## Disclaimer

> **AI-Generated Code Notice:** This project—including its Rust backend, `egui` / `eframe` desktop user interface, CLI implementation, build script, vector SVG icon, and documentation—was created with the assistance of Artificial Intelligence. While tested for functionality and safety, users should review the source code before running it in critical environments. This is an independent community tool and is not affiliated with, endorsed by, or maintained by **crosire** or the official ReShade project.

