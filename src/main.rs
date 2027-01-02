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

fn create_app_icon() -> Option<IconData> {
    let (rgba, width, height) = ui::theme::render_best_icon_rgba(ICON_SVG, 128);
    Some(IconData { rgba, width, height })
}

fn show_usage() {
    println!(
        "ShadeSync - ReShade & shader sync tool for Linux\n\n\
         USAGE: shadesync [OPTIONS] [TARGET_EXE_OR_INI]\n\n\
         OPTIONS:\n\
         --no-dll               Skip ReShade Add-on DLL & d3dcompiler_47.dll\n\
         --update               Overwrite existing shaders\n\
         --refresh              Force refresh repo index\n\
         --remove               Remove ReShade files from target\n\
         -t, --token <TOKEN>    GitHub token\n\
         --save-token           Save token to config\n\
         --install              Install binary & desktop launcher\n\
         --uninstall            Remove binary & desktop launcher\n\
         -h, --help             Show help"
    );
}

fn parse_and_run_cli(args: &[String]) -> ExitCode {
    let mut target_file: Option<PathBuf> = None;
    let mut install_dll = true;
    let mut overwrite = false;
    let mut refresh = false;
    let mut gh_token = String::new();
    let mut persist_token = false;
    let mut install_flag = false;
    let mut uninstall_flag = false;
    let mut remove_flag = false;

    let mut idx = 0;
    while idx < args.len() {
        match args[idx].as_str() {
            "-h" | "--help" => {
                show_usage();
                return ExitCode::SUCCESS;
            }
            "--install" => install_flag = true,
            "--uninstall" => uninstall_flag = true,
            "--remove" => remove_flag = true,
            "--no-dll" => install_dll = false,
            "--update" => overwrite = true,
            "--refresh" => refresh = true,
            "--save-token" => persist_token = true,
            "-t" | "--token" => {
                idx += 1;
                if idx >= args.len() {
                    eprintln!("[ERROR] Missing value for {}", args[idx - 1]);
                    return ExitCode::FAILURE;
                }
                gh_token = args[idx].clone();
            }
            arg if arg.starts_with("--token=") => {
                gh_token = arg["--token=".len()..].to_string();
            }
            arg if arg.starts_with('-') => {
                eprintln!("[ERROR] Unknown option: {arg}");
                return ExitCode::FAILURE;
            }
            path_val => target_file = Some(PathBuf::from(path_val)),
        }
        idx += 1;
    }

    if install_flag {
        return match install_app() {
            Ok(()) => {
                println!("ShadeSync installed.");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("[ERROR] {err}");
                ExitCode::FAILURE
            }
        };
    }

    if uninstall_flag {
        return match uninstall_app() {
            Ok(()) => {
                println!("ShadeSync uninstalled.");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("[ERROR] {err}");
                ExitCode::FAILURE
            }
        };
    }

    if persist_token {
        if gh_token.is_empty() {
            eprintln!("[ERROR] --save-token requires -t <TOKEN>.");
            return ExitCode::FAILURE;
        }
        let mut cfg = load_settings();
        cfg.github_token = gh_token.clone();
        save_settings(&cfg);
        println!("GitHub token saved.");
        if target_file.is_none() {
            return ExitCode::SUCCESS;
        }
    }

    let Some(target_path) = target_file else {
        show_usage();
        return ExitCode::FAILURE;
    };

    if remove_flag {
        return match remove_reshade_from_target(&target_path, &|line| println!("{line}")) {
            Ok(_) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("[ERROR] {err}");
                ExitCode::FAILURE
            }
        };
    }

    let (_, game_dir) = resolve_game_binary_and_dir(&target_path);
    let shaders_out = game_dir.join("reshade-shaders");

    match sync_target(
        &target_path,
        &shaders_out,
        refresh,
        &gh_token,
        overwrite,
        install_dll,
        &|line| println!("{line}"),
    ) {
        Ok(_) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("[ERROR] {err}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let cli_args: Vec<String> = std::env::args().skip(1).collect();
    if !cli_args.is_empty() {
        return parse_and_run_cli(&cli_args);
    }

    ensure_runtime_desktop_icon();
    let app_icon = create_app_icon();

    let mut splash_vp = ViewportBuilder::default()
        .with_inner_size(Vec2::new(340.0, 210.0))
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top()
        .with_app_id("shadesync");
    if let Some(ref icon) = app_icon {
        splash_vp = splash_vp.with_icon(icon.clone());
    }

    let splash_opts = eframe::NativeOptions {
        viewport: splash_vp,
        centered: true,
        depth_buffer: 0,
        stencil_buffer: 0,
        ..Default::default()
    };

    let _ = eframe::run_native(
        "ShadeSync",
        splash_opts,
        Box::new(|cc| Ok(Box::new(SplashApp::new(cc)))),
    );

    let mut viewport = ViewportBuilder::default()
        .with_inner_size(Vec2::new(880.0, 650.0))
        .with_min_inner_size(Vec2::new(760.0, 560.0))
        .with_decorations(false)
        .with_transparent(true)
        .with_app_id("shadesync");
    if let Some(icon) = app_icon {
        viewport = viewport.with_icon(icon);
    }

    let native_opts = eframe::NativeOptions {
        viewport,
        centered: true,
        depth_buffer: 0,
        stencil_buffer: 0,
        ..Default::default()
    };

    match eframe::run_native(
        "ShadeSync",
        native_opts,
        Box::new(|cc| Ok(Box::new(ShadeSyncApp::new(cc)))),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("[ERROR] {err}");
            ExitCode::FAILURE
        }
    }
}
