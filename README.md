<div style="background-color: rgba(128, 128, 128, 0.08); border: 1px solid rgba(128, 128, 128, 0.25); border-radius: 12px; padding: 18px 20px; margin-bottom: 18px;">
  <img src="assets/icon.svg" width="148" height="148" align="left" hspace="20" alt="ShadeSync Logo" />
  <div style="font-size: 2.2em; font-weight: 600; line-height: 1.2; padding-top: 4px;">ShadeSync</div>
  <p style="margin: 6px 0 12px 0; font-size: 0.95em; opacity: 0.78;">A fast, pure-Rust ReShade and shader sync tool for Linux (desktop GUI and CLI).</p>
  <div style="line-height: 1.5;">
    <span style="display: inline-block; white-space: nowrap; background-color: rgba(14, 165, 233, 0.14); color: #0ea5e9; border: 1px solid rgba(14, 165, 233, 0.35); border-radius: 6px; padding: 2px 9px; margin: 0 6px 6px 0; font-size: 11.5px; font-weight: 600;">Rust</span>
    <span style="display: inline-block; white-space: nowrap; background-color: rgba(148, 163, 184, 0.14); color: inherit; border: 1px solid rgba(148, 163, 184, 0.35); border-radius: 6px; padding: 2px 9px; margin: 0 6px 6px 0; font-size: 11.5px; font-weight: 600;">Linux</span>
    <span style="display: inline-block; white-space: nowrap; background-color: rgba(148, 163, 184, 0.14); color: inherit; border: 1px solid rgba(148, 163, 184, 0.35); border-radius: 6px; padding: 2px 9px; margin: 0 6px 6px 0; font-size: 11.5px; font-weight: 600;">Wayland</span>
    <span style="display: inline-block; white-space: nowrap; background-color: rgba(148, 163, 184, 0.14); color: inherit; border: 1px solid rgba(148, 163, 184, 0.35); border-radius: 6px; padding: 2px 9px; margin: 0 6px 6px 0; font-size: 11.5px; font-weight: 600;">X11</span>
    <span style="display: inline-block; white-space: nowrap; background-color: rgba(13, 148, 136, 0.14); color: #0d9488; border: 1px solid rgba(13, 148, 136, 0.35); border-radius: 6px; padding: 2px 9px; margin: 0 6px 6px 0; font-size: 11.5px; font-weight: 600;">ReShade</span>
    <span style="display: inline-block; white-space: nowrap; background-color: rgba(13, 148, 136, 0.14); color: #0d9488; border: 1px solid rgba(13, 148, 136, 0.35); border-radius: 6px; padding: 2px 9px; margin: 0 6px 6px 0; font-size: 11.5px; font-weight: 600;">Shaders</span>
    <span style="display: inline-block; white-space: nowrap; background-color: rgba(13, 148, 136, 0.14); color: #0d9488; border: 1px solid rgba(13, 148, 136, 0.35); border-radius: 6px; padding: 2px 9px; margin: 0 6px 6px 0; font-size: 11.5px; font-weight: 600;">Textures</span>
    <span style="display: inline-block; white-space: nowrap; background-color: rgba(13, 148, 136, 0.14); color: #0d9488; border: 1px solid rgba(13, 148, 136, 0.35); border-radius: 6px; padding: 2px 9px; margin: 0 6px 6px 0; font-size: 11.5px; font-weight: 600;">DLL</span>
    <span style="display: inline-block; white-space: nowrap; background-color: rgba(14, 165, 233, 0.14); color: #0ea5e9; border: 1px solid rgba(14, 165, 233, 0.35); border-radius: 6px; padding: 2px 9px; margin: 0 6px 6px 0; font-size: 11.5px; font-weight: 600;">GUI</span>
    <span style="display: inline-block; white-space: nowrap; background-color: rgba(14, 165, 233, 0.14); color: #0ea5e9; border: 1px solid rgba(14, 165, 233, 0.35); border-radius: 6px; padding: 2px 9px; margin: 0 6px 6px 0; font-size: 11.5px; font-weight: 600;">CLI</span>
    <span style="display: inline-block; white-space: nowrap; background-color: rgba(148, 163, 184, 0.14); color: inherit; border: 1px solid rgba(148, 163, 184, 0.35); border-radius: 6px; padding: 2px 9px; margin: 0 6px 6px 0; font-size: 11.5px; font-weight: 600;">MIT License</span>
  </div>
  <div style="clear: both;"></div>
</div>

ShadeSync inspects your game's Windows executable (`.exe`) or ReShade preset (`.ini`), installs the matching official ReShade Add-on DLL (`dxgi.dll`, `d3d9.dll`, `d3d8.dll`, `opengl32.dll`, or `ReShade64.dll`/`ReShade32.dll` for Vulkan) alongside `d3dcompiler_47.dll`, resolves and syncs only the exact shaders (`.fx`), headers (`.fxh`), and textures required across all `.ini` presets in the game directory, and outputs the ready-to-copy Steam or Lutris launch option.

<div style="display: flex; align-items: center; gap: 14px; margin: 28px 0 16px 0; font-family: monospace;"><span style="background-color: rgba(56, 189, 248, 0.14); color: #0ea5e9; border: 1px solid rgba(56, 189, 248, 0.35); border-radius: 6px; padding: 5px 24px; font-size: 14px; font-weight: 600; letter-spacing: 0.05em; white-space: nowrap;">SCREENSHOTS</span><span style="flex: 1; height: 1px; background-color: rgba(128, 128, 128, 0.25);"></span></div>

<div style="background-color: rgba(128, 128, 128, 0.08); border: 1px solid rgba(128, 128, 128, 0.25); border-radius: 12px; padding: 14px; margin-bottom: 18px; text-align: center;">
  <div style="margin-bottom: 10px;">
    <img src="screenshots/ShadeSync_01.png" width="48%" alt="ShadeSync Screenshot 1" style="border-radius: 8px; margin-right: 1%;" />
    <img src="screenshots/ShadeSync_02.png" width="48%" alt="ShadeSync Screenshot 2" style="border-radius: 8px; margin-left: 1%;" />
  </div>
  <div>
    <img src="screenshots/ShadeSync_03.png" width="48%" alt="ShadeSync Screenshot 3" style="border-radius: 8px; margin-right: 1%;" />
    <img src="screenshots/ShadeSync_04.png" width="48%" alt="ShadeSync Screenshot 4" style="border-radius: 8px; margin-left: 1%;" />
  </div>
</div>

<div style="display: flex; align-items: center; gap: 14px; margin: 28px 0 16px 0; font-family: monospace;"><span style="background-color: rgba(56, 189, 248, 0.14); color: #0ea5e9; border: 1px solid rgba(56, 189, 248, 0.35); border-radius: 6px; padding: 5px 24px; font-size: 14px; font-weight: 600; letter-spacing: 0.05em; white-space: nowrap;">FEATURES</span><span style="flex: 1; height: 1px; background-color: rgba(128, 128, 128, 0.25);"></span></div>

- <span style="background-color: #1c2638; color: #38bdf8; border-radius: 4px; padding: 1px 6px; font-family: monospace; font-size: 11px; font-weight: 600;">BIN</span> Automatic game executable detection: Inspects the PE binary (<code>32-bit</code> vs <code>64-bit</code>, <code>Direct3D 8/9/10/11/12</code>, <code>OpenGL</code>, <code>Vulkan</code>, and Unreal Engine <code>*-Shipping.exe</code> subfolders), extracts <code>ReShade32.dll</code> or <code>ReShade64.dll</code> from the latest official ReShade Add-on release, renames it to the required hook DLL, bundles <code>d3dcompiler_47.dll</code>, generates <code>ReShade.ini</code>, and prints the ready-to-copy <code>WINEDLLOVERRIDES</code> or <code>ENABLE_VK_LAYER_reshade=1</code> launch command.
- <span style="background-color: #18263e; color: #38bdf8; border-radius: 4px; padding: 1px 6px; font-family: monospace; font-size: 11px; font-weight: 600;">INI</span> Multi-preset directory sync and clean removal: Scans every <code>.ini</code> preset in the game binary's directory and populates a clean <code>reshade-shaders/</code> folder with only the required shaders and textures, or cleanly removes ReShade DLLs, <code>ReShade.ini</code>, logs, and <code>reshade-shaders/</code> while keeping original <code>.ini</code> presets intact.
- <span style="background-color: #1c2638; color: #34d399; border-radius: 4px; padding: 1px 6px; font-family: monospace; font-size: 11px; font-weight: 600;">UI</span> Pure-Rust native desktop interface (<code>egui</code> / <code>eframe</code>): GPU-accelerated window with live Auto, Light, and Dark themes, embedded <code>Inter</code> and <code>JetBrains Mono</code> typography, native Wayland and X11 drag-and-drop, and zero GTK, Qt, or WebView dependencies.
- <span style="background-color: #1c2638; color: #38bdf8; border-radius: 4px; padding: 1px 6px; font-family: monospace; font-size: 11px; font-weight: 600;">IDX</span> Parallel repository indexing: Uses <code>rayon</code> to index 34 ReShade shader repositories concurrently in under a second, cached locally for 24 hours.
- <span style="background-color: #1c2638; color: #fbbf24; border-radius: 4px; padding: 1px 6px; font-family: monospace; font-size: 11px; font-weight: 600;">FIND</span> Legacy alias migration, commit history fallback, and GitHub search: Maps renamed shaders (such as <code>qUINT_mxao.fx</code> to <code>iMMERSE_MXAO.fx</code>) into <code>&lt;Preset&gt;_migrated.ini</code>, restores compatible historical commits when INI sliders mismatch, and searches GitHub for unlisted or renamed shaders.

<div style="display: flex; align-items: center; gap: 14px; margin: 28px 0 16px 0; font-family: monospace;"><span style="background-color: rgba(56, 189, 248, 0.14); color: #0ea5e9; border: 1px solid rgba(56, 189, 248, 0.35); border-radius: 6px; padding: 5px 24px; font-size: 14px; font-weight: 600; letter-spacing: 0.05em; white-space: nowrap;">INSTALLATION AND QUICK START</span><span style="flex: 1; height: 1px; background-color: rgba(128, 128, 128, 0.25);"></span></div>

<div style="margin: 18px 0 8px 0; font-family: monospace; font-size: 13.5px; font-weight: 600; color: #0d9488;">▸ 1. Run or Install the Binary</div>

    sha256sum -c shadesync-linux-x86_64.sha256
    chmod +x shadesync-linux-x86_64

    # Launch the GUI
    ./shadesync-linux-x86_64

    # Optional: Install to ~/.local/bin/shadesync and add to your Linux Application Menu
    ./shadesync-linux-x86_64 --install

<div style="margin: 18px 0 8px 0; font-family: monospace; font-size: 13.5px; font-weight: 600; color: #0d9488;">▸ 2. Sync or Remove ReShade</div>

1. Open ShadeSync from your application menu or terminal.
2. Drag and drop your game's <code>.exe</code> (or a preset <code>.ini</code>) anywhere in the window.
3. Click Sync (or Remove ReShade to uninstall ReShade DLLs and synced shaders while keeping your presets).
4. Copy the displayed <code>WINEDLLOVERRIDES="..." %command%</code> (or <code>ENABLE_VK_LAYER_reshade=1 ...</code> for Vulkan) string into Steam (Game Properties -> Launch Options) or Lutris.

<div style="display: flex; align-items: center; gap: 14px; margin: 28px 0 16px 0; font-family: monospace;"><span style="background-color: rgba(56, 189, 248, 0.14); color: #0ea5e9; border: 1px solid rgba(56, 189, 248, 0.35); border-radius: 6px; padding: 5px 24px; font-size: 14px; font-weight: 600; letter-spacing: 0.05em; white-space: nowrap;">CLI USAGE</span><span style="flex: 1; height: 1px; background-color: rgba(128, 128, 128, 0.25);"></span></div>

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

<div style="display: flex; align-items: center; gap: 14px; margin: 28px 0 16px 0; font-family: monospace;"><span style="background-color: rgba(56, 189, 248, 0.14); color: #0ea5e9; border: 1px solid rgba(56, 189, 248, 0.35); border-radius: 6px; padding: 5px 24px; font-size: 14px; font-weight: 600; letter-spacing: 0.05em; white-space: nowrap;">BUILDING FROM SOURCE</span><span style="flex: 1; height: 1px; background-color: rgba(128, 128, 128, 0.25);"></span></div>

<div style="margin: 18px 0 8px 0; font-family: monospace; font-size: 13.5px; font-weight: 600; color: #0d9488;">▸ Prerequisites</div>

- Rust toolchain (<code>rustc</code> and <code>cargo</code> 1.75+)
- Standard Linux C linker and OpenGL/Wayland/X11 development headers (<code>libxkbcommon</code>, <code>libwayland</code>, <code>libGL</code>)

<div style="margin: 18px 0 8px 0; font-family: monospace; font-size: 13.5px; font-weight: 600; color: #0d9488;">▸ Build Commands</div>

    chmod +x build.sh

    # Build release binary (dist/shadesync-linux-x86_64) + .sha256
    ./build.sh --release

    # Build and install to ~/.local/bin/shadesync & Application Menu
    ./build.sh --install

    # Clean target/ and dist/
    ./build.sh --clean

<div style="display: flex; align-items: center; gap: 14px; margin: 28px 0 16px 0; font-family: monospace;"><span style="background-color: rgba(56, 189, 248, 0.14); color: #0ea5e9; border: 1px solid rgba(56, 189, 248, 0.35); border-radius: 6px; padding: 5px 24px; font-size: 14px; font-weight: 600; letter-spacing: 0.05em; white-space: nowrap;">PROJECT STRUCTURE</span><span style="flex: 1; height: 1px; background-color: rgba(128, 128, 128, 0.25);"></span></div>

    shadesync/
    ├── Cargo.toml               # Rust dependencies & size-optimized LTO release profile
    ├── build.sh                 # Release build, SHA-256 checksum & install script
    ├── .gitignore               # Git ignore rules for target/, dist/ and local logs
    ├── README.md                # Project documentation
    ├── screenshots/             # UI screenshots
    ├── assets/
    │   ├── icon.svg             # Vector SVG application icon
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

<div style="display: flex; align-items: center; gap: 14px; margin: 28px 0 16px 0; font-family: monospace;"><span style="background-color: rgba(56, 189, 248, 0.14); color: #0ea5e9; border: 1px solid rgba(56, 189, 248, 0.35); border-radius: 6px; padding: 5px 24px; font-size: 14px; font-weight: 600; letter-spacing: 0.05em; white-space: nowrap;">CREDITS</span><span style="flex: 1; height: 1px; background-color: rgba(128, 128, 128, 0.25);"></span></div>

ShadeSync fetches upstream shaders directly from their official GitHub repositories and official ReShade Add-on binaries from [reshade.me](https://reshade.me). Full credit goes to crosire and all shader authors:

- <span style="background-color: #18263e; color: #38bdf8; border-radius: 4px; padding: 1px 6px; font-family: monospace; font-size: 11px; font-weight: 600;">REPO</span> Core and Legacy: [crosire/reshade-shaders](https://github.com) (<code>slim</code> and <code>legacy</code>), [CeeJayDK/SweetFX](https://github.com)
- <span style="background-color: #18263e; color: #38bdf8; border-radius: 4px; padding: 1px 6px; font-family: monospace; font-size: 11px; font-weight: 600;">REPO</span> Marty McFly: [martymcmodding/qUINT](https://github.com), [martymcmodding/iMMERSE](https://github.com), [martymcmodding/METEOR](https://github.com)
- <span style="background-color: #18263e; color: #38bdf8; border-radius: 4px; padding: 1px 6px; font-family: monospace; font-size: 11px; font-weight: 600;">REPO</span> Post-Processing and Color Grading: [prod80/prod80-ReShade-Repository](https://github.com), [FransBouma/OtisFX](https://github.com), [BlueSkyDefender/AstrayFX](https://github.com), [BlueSkyDefender/Depth3D](https://github.com), [Fubaxiusz/fubax-shaders](https://github.com), [luluco250/FXShaders](https://github.com), [Daodan317081/reshade-shaders](https://github.com), [brussell1/Shaders](https://github.com), [originalnicodr/CorgiFX](https://github.com), [LordKobra/CobraFX](https://github.com), [LordOfLunacy/Insane-Shaders](https://github.com), [AlucardDH/dh-reshade-shaders](https://github.com), [vortigern11/vort_Shaders](https://github.com), [mj-ehsan/NiceGuy-Shaders](https://github.com), [rj200/Glamarye_Fast_Effects_for_ReShade](https://github.com), [Heathen/Pirate-Shaders](https://github.com), [IAmTreyM/SHADERDECK](https://github.com), [Zenteon/ZN_FX](https://github.com), [Zenteon/QuarkFX](https://github.com), [papadanku/CShade](https://github.com), [smolbbsoop/smolbbsoopshaders](https://github.com), [AlexTuduran/FGFX](https://github.com), [BarbatosAWLS/Reshade-Shaders](https://github.com)
- <span style="background-color: #18263e; color: #38bdf8; border-radius: 4px; padding: 1px 6px; font-family: monospace; font-size: 11px; font-weight: 600;">REPO</span> HDR, Retro, and Community Packs: [EndlesslyFlowering/ReShade_HDR_shaders](https://github.com), [Filoppi/PumboAutoHDR](https://github.com), [Matsilagi/RSRetroArch](https://github.com), [akgunter/crt-royale-reshade](https://github.com), [Mortalitas/GShade-Shaders](https://github.com)

Typography uses Inter by Rasmus Andersson and JetBrains Mono by JetBrains under the SIL Open Font License 1.1.

<div style="display: flex; align-items: center; gap: 14px; margin: 28px 0 16px 0; font-family: monospace;"><span style="background-color: rgba(56, 189, 248, 0.14); color: #0ea5e9; border: 1px solid rgba(56, 189, 248, 0.35); border-radius: 6px; padding: 5px 24px; font-size: 14px; font-weight: 600; letter-spacing: 0.05em; white-space: nowrap;">LICENSE</span><span style="flex: 1; height: 1px; background-color: rgba(128, 128, 128, 0.25);"></span></div>

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

<div style="display: flex; align-items: center; gap: 14px; margin: 28px 0 16px 0; font-family: monospace;"><span style="background-color: rgba(56, 189, 248, 0.14); color: #0ea5e9; border: 1px solid rgba(56, 189, 248, 0.35); border-radius: 6px; padding: 5px 24px; font-size: 14px; font-weight: 600; letter-spacing: 0.05em; white-space: nowrap;">DISCLAIMER</span><span style="flex: 1; height: 1px; background-color: rgba(128, 128, 128, 0.25);"></span></div>

> AI-Generated Code Notice: This project—including its Rust backend, `egui` / `eframe` desktop user interface, CLI implementation, build script, vector SVG icon, and documentation—was created with the assistance of Artificial Intelligence. While tested for functionality and safety, users should review the source code before running it in critical environments. This is an independent community tool and is not affiliated with, endorsed by, or maintained by crosire or the official ReShade project.
