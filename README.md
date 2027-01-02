<p>
  <img src="docs/readme/header.svg" width="100%" alt="ShadeSync" />
</p>

ShadeSync inspects your game's Windows executable (`.exe`) or ReShade preset (`.ini`), installs the matching official ReShade Add-on DLL (`dxgi.dll`, `d3d9.dll`, `d3d8.dll`, `opengl32.dll`, or `ReShade64.dll`/`ReShade32.dll` for Vulkan) alongside `d3dcompiler_47.dll`, resolves and syncs only the exact shaders (`.fx`), headers (`.fxh`), and textures required across all `.ini` presets in the game directory, and outputs the ready-to-copy Steam or Lutris launch option.

<p><img src="docs/readme/banners/screenshots.svg" width="100%" alt="Screenshots" /></p>

<div style="background-color: rgba(128, 128, 128, 0.08); border: 1px solid rgba(128, 128, 128, 0.25); border-radius: 12px; padding: 14px; margin-bottom: 18px; text-align: center;">
  <div style="margin-bottom: 10px;">
    <img src="docs/readme/screenshots/ShadeSync_01.png" width="48%" alt="ShadeSync Screenshot 1" style="border-radius: 8px; margin-right: 1%;" />
    <img src="docs/readme/screenshots/ShadeSync_02.png" width="48%" alt="ShadeSync Screenshot 2" style="border-radius: 8px; margin-left: 1%;" />
  </div>
  <div>
    <img src="docs/readme/screenshots/ShadeSync_03.png" width="48%" alt="ShadeSync Screenshot 3" style="border-radius: 8px; margin-right: 1%;" />
    <img src="docs/readme/screenshots/ShadeSync_04.png" width="48%" alt="ShadeSync Screenshot 4" style="border-radius: 8px; margin-left: 1%;" />
  </div>
</div>
<br />

<p><img src="docs/readme/banners/features.svg" width="100%" alt="Features" /></p>

- <img src="https://img.shields.io/badge/BIN-0ea5e9?style=flat-square" alt="BIN" /> Automatic game executable detection: Inspects the PE binary (<code>32-bit</code> vs <code>64-bit</code>, <code>Direct3D 8/9/10/11/12</code>, <code>OpenGL</code>, <code>Vulkan</code>, and Unreal Engine <code>*-Shipping.exe</code> subfolders), extracts <code>ReShade32.dll</code> or <code>ReShade64.dll</code> from the latest official ReShade Add-on release, renames it to the required hook DLL, bundles <code>d3dcompiler_47.dll</code>, generates <code>ReShade.ini</code>, and prints the ready-to-copy <code>WINEDLLOVERRIDES</code> or <code>ENABLE_VK_LAYER_reshade=1</code> launch command.
- <img src="https://img.shields.io/badge/INI-0284c7?style=flat-square" alt="INI" /> Multi-preset directory sync and clean removal: Scans every <code>.ini</code> preset in the game binary's directory and populates a clean <code>reshade-shaders/</code> folder with only the required shaders and textures, or cleanly removes ReShade DLLs, <code>ReShade.ini</code>, logs, and <code>reshade-shaders/</code> while keeping original <code>.ini</code> presets intact.
- <img src="https://img.shields.io/badge/UI-10b981?style=flat-square" alt="UI" /> Pure-Rust native desktop interface (<code>egui</code> / <code>eframe</code>): GPU-accelerated window with live Auto, Light, and Dark themes, embedded <code>Inter</code> and <code>JetBrains Mono</code> typography, native Wayland and X11 drag-and-drop, and zero GTK, Qt, or WebView dependencies.
- <img src="https://img.shields.io/badge/IDX-0ea5e9?style=flat-square" alt="IDX" /> Parallel repository indexing: Uses <code>rayon</code> to index 34 ReShade shader repositories concurrently in under a second, cached locally for 24 hours.
- <img src="https://img.shields.io/badge/FIND-d97706?style=flat-square" alt="FIND" /> Legacy alias migration, commit history fallback, and GitHub search: Maps renamed shaders (such as <code>qUINT_mxao.fx</code> to <code>iMMERSE_MXAO.fx</code>) into <code>&lt;Preset&gt;_migrated.ini</code>, restores compatible historical commits when INI sliders mismatch, and searches GitHub for unlisted or renamed shaders.

<p><img src="docs/readme/banners/installation-and-quick-start.svg" width="100%" alt="Installation and Quick Start" /></p>

<p><img src="docs/readme/banners/sub-1-run-or-install-the-binary.svg" width="100%" alt="1. Run or Install the Binary" /></p>

    sha256sum -c shadesync-linux-x86_64.sha256
    chmod +x shadesync-linux-x86_64

    # Launch the GUI
    ./shadesync-linux-x86_64

    # Optional: Install to ~/.local/bin/shadesync and add to your Linux Application Menu
    ./shadesync-linux-x86_64 --install

<p><img src="docs/readme/banners/sub-2-sync-or-remove-reshade.svg" width="100%" alt="2. Sync or Remove ReShade" /></p>

1. Open ShadeSync from your application menu or terminal.
2. Drag and drop your game's <code>.exe</code> (or a preset <code>.ini</code>) anywhere in the window.
3. Click Sync (or Remove ReShade to uninstall ReShade DLLs and synced shaders while keeping your presets).
4. Copy the displayed <code>WINEDLLOVERRIDES="..." %command%</code> (or <code>ENABLE_VK_LAYER_reshade=1 ...</code> for Vulkan) string into Steam (Game Properties -> Launch Options) or Lutris.

<p><img src="docs/readme/banners/cli-usage.svg" width="100%" alt="CLI Usage" /></p>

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

<p><img src="docs/readme/banners/building-from-source.svg" width="100%" alt="Building from Source" /></p>

<p><img src="docs/readme/banners/sub-prerequisites.svg" width="100%" alt="Prerequisites" /></p>

- Rust toolchain (<code>rustc</code> and <code>cargo</code> 1.75+)
- Standard Linux C linker and OpenGL/Wayland/X11 development headers (<code>libxkbcommon</code>, <code>libwayland</code>, <code>libGL</code>)

<p><img src="docs/readme/banners/sub-build-commands.svg" width="100%" alt="Build Commands" /></p>

    chmod +x build.sh

    # Build release binary (dist/shadesync-linux-x86_64) + .sha256
    ./build.sh --release

    # Build and install to ~/.local/bin/shadesync & Application Menu
    ./build.sh --install

    # Clean target/ and dist/
    ./build.sh --clean

<p><img src="docs/readme/banners/project-structure.svg" width="100%" alt="Project Structure" /></p>

    shadesync/
    ├── Cargo.toml               # Rust dependencies & size-optimized LTO release profile
    ├── build.sh                 # Release build, SHA-256 checksum & install script
    ├── .gitignore               # Git ignore rules for target/, dist/ and local logs
    ├── README.md                # Project documentation
    ├── docs/
    │   └── readme/              # README header card, SVG section banners & UI screenshots
    ├── assets/
    │   ├── icon.svg             # Embedded vector SVG application icon
    │   └── fonts/               # Embedded Inter & JetBrains Mono static TTF fonts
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
            ├── theme.rs         # Dark/Light palette, semantic buttons, embedded fonts & app icon
            ├── fetcher_tab.rs   # Drag-and-drop card, EXE/INI picker, colored log & action bar
            └── settings_tab.rs  # Auto/Light/Dark pills, menu installer, GitHub token & repo list

<p><img src="docs/readme/banners/credits.svg" width="100%" alt="Credits" /></p>

ShadeSync fetches upstream shaders directly from their official GitHub repositories and official ReShade Add-on binaries from [reshade.me](https://reshade.me). Full credit goes to crosire and all shader authors:

- <img src="https://img.shields.io/badge/REPO-0d9488?style=flat-square" alt="REPO" /> Core and Legacy: [crosire/reshade-shaders](https://github.com) (<code>slim</code> and <code>legacy</code>), [CeeJayDK/SweetFX](https://github.com)
- <img src="https://img.shields.io/badge/REPO-0d9488?style=flat-square" alt="REPO" /> Marty McFly: [martymcmodding/qUINT](https://github.com), [martymcmodding/iMMERSE](https://github.com), [martymcmodding/METEOR](https://github.com)
- <img src="https://img.shields.io/badge/REPO-0d9488?style=flat-square" alt="REPO" /> Post-Processing and Color Grading: [prod80/prod80-ReShade-Repository](https://github.com), [FransBouma/OtisFX](https://github.com), [BlueSkyDefender/AstrayFX](https://github.com), [BlueSkyDefender/Depth3D](https://github.com), [Fubaxiusz/fubax-shaders](https://github.com), [luluco250/FXShaders](https://github.com), [Daodan317081/reshade-shaders](https://github.com), [brussell1/Shaders](https://github.com), [originalnicodr/CorgiFX](https://github.com), [LordKobra/CobraFX](https://github.com), [LordOfLunacy/Insane-Shaders](https://github.com), [AlucardDH/dh-reshade-shaders](https://github.com), [vortigern11/vort_Shaders](https://github.com), [mj-ehsan/NiceGuy-Shaders](https://github.com), [rj200/Glamarye_Fast_Effects_for_ReShade](https://github.com), [Heathen/Pirate-Shaders](https://github.com), [IAmTreyM/SHADERDECK](https://github.com), [Zenteon/ZN_FX](https://github.com), [Zenteon/QuarkFX](https://github.com), [papadanku/CShade](https://github.com), [smolbbsoop/smolbbsoopshaders](https://github.com), [AlexTuduran/FGFX](https://github.com), [BarbatosAWLS/Reshade-Shaders](https://github.com)
- <img src="https://img.shields.io/badge/REPO-0d9488?style=flat-square" alt="REPO" /> HDR, Retro, and Community Packs: [EndlesslyFlowering/ReShade_HDR_shaders](https://github.com), [Filoppi/PumboAutoHDR](https://github.com), [Matsilagi/RSRetroArch](https://github.com), [akgunter/crt-royale-reshade](https://github.com), [Mortalitas/GShade-Shaders](https://github.com)

Typography uses Inter by Rasmus Andersson and JetBrains Mono by JetBrains under the SIL Open Font License 1.1.

<p><img src="docs/readme/banners/license.svg" width="100%" alt="License" /></p>

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

<p><img src="docs/readme/banners/disclaimer.svg" width="100%" alt="Disclaimer" /></p>

> AI-Generated Code Notice: This project—including its Rust backend, `egui` / `eframe` desktop user interface, CLI implementation, build script, vector SVG icon, and documentation—was created with the assistance of Artificial Intelligence. While tested for functionality and safety, users should review the source code before running it in critical environments. This is an independent community tool and is not affiliated with, endorsed by, or maintained by crosire or the official ReShade project.
