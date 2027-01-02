<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/header-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/header-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/header-ipad.svg?v=2" />
  <img src="docs/readme/header.svg?v=2" width="100%" alt="ShadeSync" />
</picture>

ShadeSync inspects your game's Windows executable (`.exe`) or ReShade preset (`.ini`), installs the matching official ReShade Add-on DLL (`dxgi.dll`, `d3d9.dll`, `d3d8.dll`, `opengl32.dll`, or `ReShade64.dll`/`ReShade32.dll` for Vulkan) alongside `d3dcompiler_47.dll`, resolves and syncs only the exact shaders (`.fx`), headers (`.fxh`), and textures required across all `.ini` presets in the game directory, and outputs the ready-to-copy Steam or Lutris launch option.

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/screenshots-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/screenshots-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/screenshots-ipad.svg?v=2" />
  <img src="docs/readme/banners/screenshots.svg?v=2" width="100%" alt="Screenshots" />
</picture>

<div align="center">
  <div>
    <img src="docs/readme/screenshots/ShadeSync_01.png" width="48%" alt="ShadeSync Screenshot 1" />
    <img src="docs/readme/screenshots/ShadeSync_02.png" width="48%" alt="ShadeSync Screenshot 2" />
  </div>
  <div>
    <img src="docs/readme/screenshots/ShadeSync_03.png" width="48%" alt="ShadeSync Screenshot 3" />
    <img src="docs/readme/screenshots/ShadeSync_04.png" width="48%" alt="ShadeSync Screenshot 4" />
  </div>
</div>
<br />

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/features-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/features-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/features-ipad.svg?v=2" />
  <img src="docs/readme/banners/features.svg?v=2" width="100%" alt="Features" />
</picture>

- <img src="https://img.shields.io/badge/BIN-0ea5e9?style=flat-square" alt="BIN" /> Automatic game executable detection: Inspects the PE binary (`32-bit` vs `64-bit`, `Direct3D 8/9/10/11/12`, `OpenGL`, `Vulkan`, and Unreal Engine `*-Shipping.exe` subfolders), extracts `ReShade32.dll` or `ReShade64.dll` from the latest official ReShade Add-on release, renames it to the required hook DLL, bundles `d3dcompiler_47.dll`, generates `ReShade.ini`, and prints the ready-to-copy `WINEDLLOVERRIDES` or `ENABLE_VK_LAYER_reshade=1` launch command.
- <img src="https://img.shields.io/badge/INI-0284c7?style=flat-square" alt="INI" /> Multi-preset directory sync and clean removal: Scans every `.ini` preset in the game binary's directory and populates a clean `reshade-shaders/` folder with only the required shaders and textures, or cleanly removes ReShade DLLs, `ReShade.ini`, logs, and `reshade-shaders/` while keeping original `.ini` presets intact.
- <img src="https://img.shields.io/badge/UI-10b981?style=flat-square" alt="UI" /> Pure-Rust native desktop interface (`egui` / `eframe`): GPU-accelerated window with live Auto, Light, and Dark themes, embedded `Inter` and `JetBrains Mono` typography, native Wayland and X11 drag-and-drop, and zero GTK, Qt, or WebView dependencies.
- <img src="https://img.shields.io/badge/IDX-0ea5e9?style=flat-square" alt="IDX" /> Parallel repository indexing: Uses `rayon` to index 34 ReShade shader repositories concurrently in under a second, cached locally for 24 hours.
- <img src="https://img.shields.io/badge/FIND-d97706?style=flat-square" alt="FIND" /> Legacy alias migration, commit history fallback, and GitHub search: Maps renamed shaders (such as `qUINT_mxao.fx` to `iMMERSE_MXAO.fx`) into `<Preset>_migrated.ini`, restores compatible historical commits when INI sliders mismatch, and searches GitHub for unlisted or renamed shaders.

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/installation-and-quick-start-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/installation-and-quick-start-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/installation-and-quick-start-ipad.svg?v=2" />
  <img src="docs/readme/banners/installation-and-quick-start.svg?v=2" width="100%" alt="Installation and Quick Start" />
</picture>

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/sub-1-run-or-install-the-binary-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/sub-1-run-or-install-the-binary-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/sub-1-run-or-install-the-binary-ipad.svg?v=2" />
  <img src="docs/readme/banners/sub-1-run-or-install-the-binary.svg?v=2" width="100%" alt="1. Run or Install the Binary" />
</picture>

    sha256sum -c shadesync-linux-x86_64.sha256
    chmod +x shadesync-linux-x86_64

    # Launch the GUI
    ./shadesync-linux-x86_64

    # Optional: Install to ~/.local/bin/shadesync and add to your Linux Application Menu
    ./shadesync-linux-x86_64 --install

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/sub-2-sync-or-remove-reshade-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/sub-2-sync-or-remove-reshade-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/sub-2-sync-or-remove-reshade-ipad.svg?v=2" />
  <img src="docs/readme/banners/sub-2-sync-or-remove-reshade.svg?v=2" width="100%" alt="2. Sync or Remove ReShade" />
</picture>

1. Open ShadeSync from your application menu or terminal.
2. Drag and drop your game's `.exe` (or a preset `.ini`) anywhere in the window.
3. Click Sync (or Remove ReShade to uninstall ReShade DLLs and synced shaders while keeping your presets).
4. Copy the displayed `WINEDLLOVERRIDES="..." %command%` (or `ENABLE_VK_LAYER_reshade=1 ...` for Vulkan) string into Steam (Game Properties -> Launch Options) or Lutris.

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/cli-usage-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/cli-usage-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/cli-usage-ipad.svg?v=2" />
  <img src="docs/readme/banners/cli-usage.svg?v=2" width="100%" alt="CLI Usage" />
</picture>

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

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/building-from-source-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/building-from-source-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/building-from-source-ipad.svg?v=2" />
  <img src="docs/readme/banners/building-from-source.svg?v=2" width="100%" alt="Building from Source" />
</picture>

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/sub-prerequisites-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/sub-prerequisites-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/sub-prerequisites-ipad.svg?v=2" />
  <img src="docs/readme/banners/sub-prerequisites.svg?v=2" width="100%" alt="Prerequisites" />
</picture>

- Rust toolchain (`rustc` and `cargo` 1.75+)
- Standard Linux C linker and OpenGL/Wayland/X11 development headers (`libxkbcommon`, `libwayland`, `libGL`)

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/sub-build-commands-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/sub-build-commands-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/sub-build-commands-ipad.svg?v=2" />
  <img src="docs/readme/banners/sub-build-commands.svg?v=2" width="100%" alt="Build Commands" />
</picture>

    chmod +x build.sh

    # Build release binary (dist/shadesync-linux-x86_64) + .sha256
    ./build.sh --release

    # Build and install to ~/.local/bin/shadesync & Application Menu
    ./build.sh --install

    # Clean target/ and dist/
    ./build.sh --clean

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/project-structure-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/project-structure-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/project-structure-ipad.svg?v=2" />
  <img src="docs/readme/banners/project-structure.svg?v=2" width="100%" alt="Project Structure" />
</picture>

    shadesync/
    ├── Cargo.toml               # Rust dependencies & size-optimized LTO release profile
    ├── build.sh                 # Release build, SHA-256 checksum & install script
    ├── generate_readme.sh       # Generates README.md and docs/readme/*.svg from readme.json
    ├── .gitignore               # Git ignore rules for target/, dist/ and local logs
    ├── README.md                # Generated project documentation
    ├── docs/
    │   └── readme/              # readme.json, header card, SVG section banners & screenshots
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

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/credits-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/credits-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/credits-ipad.svg?v=2" />
  <img src="docs/readme/banners/credits.svg?v=2" width="100%" alt="Credits" />
</picture>

ShadeSync fetches upstream shaders directly from their official GitHub repositories and official ReShade Add-on binaries from [reshade.me](https://reshade.me). Full credit goes to crosire and all shader authors:

- <img src="https://img.shields.io/badge/REPO-0d9488?style=flat-square" alt="REPO" /> Core and Legacy: [crosire/reshade-shaders](https://github.com/crosire/reshade-shaders) (`slim` and `legacy`), [CeeJayDK/SweetFX](https://github.com/CeeJayDK/SweetFX)
- <img src="https://img.shields.io/badge/REPO-0d9488?style=flat-square" alt="REPO" /> Marty McFly: [martymcmodding/qUINT](https://github.com/martymcmodding/qUINT), [martymcmodding/iMMERSE](https://github.com/martymcmodding/iMMERSE), [martymcmodding/METEOR](https://github.com/martymcmodding/METEOR)
- <img src="https://img.shields.io/badge/REPO-0d9488?style=flat-square" alt="REPO" /> Post-Processing and Color Grading: [prod80/prod80-ReShade-Repository](https://github.com/prod80/prod80-ReShade-Repository), [FransBouma/OtisFX](https://github.com/FransBouma/OtisFX), [BlueSkyDefender/AstrayFX](https://github.com/BlueSkyDefender/AstrayFX), [BlueSkyDefender/Depth3D](https://github.com/BlueSkyDefender/Depth3D), [Fubaxiusz/fubax-shaders](https://github.com/Fubaxiusz/fubax-shaders), [luluco250/FXShaders](https://github.com/luluco250/FXShaders), [Daodan317081/reshade-shaders](https://github.com/Daodan317081/reshade-shaders), [brussell1/Shaders](https://github.com/brussell1/Shaders), [originalnicodr/CorgiFX](https://github.com/originalnicodr/CorgiFX), [LordKobra/CobraFX](https://github.com/LordKobra/CobraFX), [LordOfLunacy/Insane-Shaders](https://github.com/LordOfLunacy/Insane-Shaders), [AlucardDH/dh-reshade-shaders](https://github.com/AlucardDH/dh-reshade-shaders), [vortigern11/vort_Shaders](https://github.com/vortigern11/vort_Shaders), [mj-ehsan/NiceGuy-Shaders](https://github.com/mj-ehsan/NiceGuy-Shaders), [rj200/Glamarye_Fast_Effects_for_ReShade](https://github.com/rj200/Glamarye_Fast_Effects_for_ReShade), [Heathen/Pirate-Shaders](https://github.com/Heathen/Pirate-Shaders), [IAmTreyM/SHADERDECK](https://github.com/IAmTreyM/SHADERDECK), [Zenteon/ZN_FX](https://github.com/Zenteon/ZN_FX), [Zenteon/QuarkFX](https://github.com/Zenteon/QuarkFX), [papadanku/CShade](https://github.com/papadanku/CShade), [smolbbsoop/smolbbsoopshaders](https://github.com/smolbbsoop/smolbbsoopshaders), [AlexTuduran/FGFX](https://github.com/AlexTuduran/FGFX), [BarbatosAWLS/Reshade-Shaders](https://github.com/BarbatosAWLS/Reshade-Shaders)
- <img src="https://img.shields.io/badge/REPO-0d9488?style=flat-square" alt="REPO" /> HDR, Retro, and Community Packs: [EndlesslyFlowering/ReShade_HDR_shaders](https://github.com/EndlesslyFlowering/ReShade_HDR_shaders), [Filoppi/PumboAutoHDR](https://github.com/Filoppi/PumboAutoHDR), [Matsilagi/RSRetroArch](https://github.com/Matsilagi/RSRetroArch), [akgunter/crt-royale-reshade](https://github.com/akgunter/crt-royale-reshade), [Mortalitas/GShade-Shaders](https://github.com/Mortalitas/GShade-Shaders)

Typography uses Inter by Rasmus Andersson and JetBrains Mono by JetBrains under the SIL Open Font License 1.1.

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/license-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/license-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/license-ipad.svg?v=2" />
  <img src="docs/readme/banners/license.svg?v=2" width="100%" alt="License" />
</picture>

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

<picture>
  <source media="(max-width: 480px)" srcset="docs/readme/banners/disclaimer-mobile.svg?v=2" />
  <source media="(max-width: 768px)" srcset="docs/readme/banners/disclaimer-tablet.svg?v=2" />
  <source media="(max-width: 1366px), (hover: none) and (pointer: coarse)" srcset="docs/readme/banners/disclaimer-ipad.svg?v=2" />
  <img src="docs/readme/banners/disclaimer.svg?v=2" width="100%" alt="Disclaimer" />
</picture>

> AI-Generated Code Notice: This project—including its Rust backend, `egui` / `eframe` desktop user interface, CLI implementation, build script, vector SVG icon, and documentation—was created with the assistance of Artificial Intelligence. While tested for functionality and safety, users should review the source code before running it in critical environments. This is an independent community tool and is not affiliated with, endorsed by, or maintained by crosire or the official ReShade project.
