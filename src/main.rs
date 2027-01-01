#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod downloader;
mod github;
mod installer;
mod parser;
mod reshade_dll;
mod ui;

use config::{load_settings, save_settings};
use downloader::sync_target;
use eframe::egui::{IconData, Vec2, ViewportBuilder};
use installer::{ensure_runtime_desktop_icon, install_app, uninstall_app, ICON_SVG};
use reshade_dll::{remove_reshade_from_target, resolve_game_binary_and_dir};
use std::path::PathBuf;
use std::process::ExitCode;
use ui::{ShadeSyncApp, SplashApp};

fn load_window_icon() -> Option<IconData> {
    let (rgba, w, h) = ui::theme::render_best_icon_rgba(ICON_SVG, 64);
    Some(IconData { rgba, width: w, height: h })
}

fn print_help() {
    println!(
        "\
ShadeSync - ReShade & shader sync tool for Linux

USAGE:
shadesync [OPTIONS] [TARGET_EXE_OR_INI]

ARGS:
<TARGET_EXE_OR_INI>    Path to game .exe or ReShade preset .ini (launches GUI if omitted)

    OPTIONS:
    --no-dll               Skip ReShade Add-on DLL & d3dcompiler_47.dll installation
    --update               Overwrite existing local shaders with latest upstream versions
    --refresh              Force refresh cached repository index and ReShade release
    --remove               Remove ReShade DLLs, ReShade.ini, and reshade-shaders/ from target
    -t, --token <TOKEN>    GitHub personal access token (raises rate limit to 5,000 req/hr)
    --save-token           Save the provided GitHub token to local config
    --install              Install binary to ~/.local/bin/shadesync and add to Application Menu
    --uninstall            Remove binary and desktop integration
    -h, --help             Print this help message"
    );
}

fn run_cli(args: &[String]) -> ExitCode {
    let mut target: Option<PathBuf> = None;
    let mut install_dll = true;
    let mut update_shaders = false;
    let mut force_refresh = false;
    let mut token = String::new();
    let mut save_token_flag = false;
    let mut do_install = false;
    let mut do_uninstall = false;
    let mut do_remove = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            "--install" => do_install = true,
            "--uninstall" => do_uninstall = true,
            "--remove" => do_remove = true,
            "--no-dll" => install_dll = false,
            "--update" => update_shaders = true,
            "--refresh" => force_refresh = true,
            "--save-token" => save_token_flag = true,
            "-t" | "--token" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("[ERROR] Missing value for {}", args[i - 1]);
                    return ExitCode::FAILURE;
                }
                token = args[i].clone();
            }
            arg if arg.starts_with("--token=") => {
                token = arg["--token=".len()..].to_string();
            }
            arg if arg.starts_with('-') => {
                eprintln!("[ERROR] Unknown option: {arg}\nRun with --help for usage.");
                return ExitCode::FAILURE;
            }
            path_arg => {
                target = Some(PathBuf::from(path_arg));
            }
        }
        i += 1;
    }

    if do_install {
        return match install_app() {
            Ok(()) => {
                println!("ShadeSync installed to ~/.local/bin/shadesync and added to Application Menu.");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("[ERROR] Install failed: {e}");
                ExitCode::FAILURE
            }
        };
    }

    if do_uninstall {
        return match uninstall_app() {
            Ok(()) => {
                println!("ShadeSync uninstalled.");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("[ERROR] Uninstall failed: {e}");
                ExitCode::FAILURE
            }
        };
    }

    if save_token_flag {
        if token.is_empty() {
            eprintln!("[ERROR] --save-token requires -t <TOKEN>.");
            return ExitCode::FAILURE;
        }
        let mut settings = load_settings();
        settings.github_token = token.clone();
        save_settings(&settings);
        println!("GitHub token saved.");
        if target.is_none() {
            return ExitCode::SUCCESS;
        }
    }

    let Some(target_path) = target else {
        print_help();
        return ExitCode::FAILURE;
    };

    if do_remove {
        return match remove_reshade_from_target(&target_path, &|msg| println!("{msg}")) {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("[ERROR] {e}");
                ExitCode::FAILURE
            }
        };
    }

    let (_, target_dir) = resolve_game_binary_and_dir(&target_path);
    let output_dir = target_dir.join("reshade-shaders");

    match sync_target(
        &target_path,
        &output_dir,
        force_refresh,
            &token,
            update_shaders,
            install_dll,
            &|msg| println!("{msg}"),
    ) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("[ERROR] {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        return run_cli(&args);
    }

    ensure_runtime_desktop_icon();
    let win_icon = load_window_icon();

    let mut splash_vp = ViewportBuilder::default()
    .with_inner_size(Vec2::new(340.0, 210.0))
    .with_decorations(false)
    .with_transparent(true)
    .with_always_on_top()
    .with_resizable(false)
    .with_app_id("shadesync");
    if let Some(ref ic) = win_icon {
        splash_vp = splash_vp.with_icon(ic.clone());
    }

    let _ = eframe::run_native(
        "ShadeSync",
        eframe::NativeOptions {
            viewport: splash_vp,
            centered: true,
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(SplashApp::new(cc)))),
    );

    let mut main_vp = ViewportBuilder::default()
    .with_inner_size(Vec2::new(880.0, 650.0))
    .with_min_inner_size(Vec2::new(760.0, 560.0))
    .with_decorations(false)
    .with_transparent(true)
    .with_app_id("shadesync");
    if let Some(ic) = win_icon {
        main_vp = main_vp.with_icon(ic);
    }

    match eframe::run_native(
        "ShadeSync",
        eframe::NativeOptions {
            viewport: main_vp,
            centered: true,
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(ShadeSyncApp::new(cc)))),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("[ERROR] UI error: {e}");
            ExitCode::FAILURE
        }
    }
}
