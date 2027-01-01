pub mod fetcher_tab;
pub mod settings_tab;
pub mod theme;

use crate::config::{load_settings, Settings};
use crate::downloader::sync_target;
use crate::installer::{is_app_installed, ICON_SVG};
use crate::parser::parse_preset_ini;
use crate::reshade_dll::analyze_game_exe;
use eframe::egui::{self, Color32, Margin, RichText, Rounding, Sense, Stroke, Vec2, ViewportCommand};
use fetcher_tab::{render_fetcher_tab, FetcherAction, FetcherViewState};
use settings_tab::{render_settings_tab, SettingsViewState};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use theme::{apply_visuals, configure_fonts_and_style, load_best_icon_texture, Palette};

#[derive(Clone, Copy)]
enum WinBtnKind {
    Minimize,
    Maximize,
    Close,
}

fn draw_window_button(ui: &mut egui::Ui, pal: &Palette, kind: WinBtnKind, is_maximized: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    let is_close = matches!(kind, WinBtnKind::Close);
    let bg = if resp.hovered() {
        if is_close {
            Color32::from_rgb(220, 38, 38)
        } else {
            pal.hover
        }
    } else {
        Color32::TRANSPARENT
    };
    let fg = if resp.hovered() && is_close {
        Color32::WHITE
    } else if resp.hovered() {
        pal.text
    } else {
        pal.muted
    };

    ui.painter().rect_filled(rect, Rounding::same(6.0), bg);
    let c = rect.center();
    let st = Stroke::new(1.5_f32, fg);

    match kind {
        WinBtnKind::Minimize => {
            ui.painter().line_segment([c + Vec2::new(-4.5, 0.0), c + Vec2::new(4.5, 0.0)], st);
        }
        WinBtnKind::Maximize => {
            let r = egui::Rect::from_center_size(c, Vec2::splat(8.5));
            ui.painter().rect_stroke(r, Rounding::same(1.5), st);
            if is_maximized {
                let back = egui::Rect::from_center_size(c + Vec2::new(2.0, -2.0), Vec2::splat(7.0));
                ui.painter().rect_stroke(back, Rounding::same(1.0), st);
            }
        }
        WinBtnKind::Close => {
            ui.painter().line_segment([c + Vec2::new(-4.0, -4.0), c + Vec2::new(4.0, 4.0)], st);
            ui.painter().line_segment([c + Vec2::new(4.0, -4.0), c + Vec2::new(-4.0, 4.0)], st);
        }
    }

    resp.clicked()
}

pub struct SplashApp {
    until: Instant,
    icon_texture: egui::TextureHandle,
}

impl SplashApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = load_settings();
        configure_fonts_and_style(&cc.egui_ctx);
        apply_visuals(&cc.egui_ctx, settings.theme);
        let icon_texture = load_best_icon_texture(&cc.egui_ctx, ICON_SVG, 96);
        Self {
            until: Instant::now() + Duration::from_millis(650),
            icon_texture,
        }
    }
}

impl eframe::App for SplashApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if Instant::now() >= self.until {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        ctx.request_repaint();
        let pal = Palette::from_dark(ctx.style().visuals.dark_mode);
        let screen = ctx.screen_rect().shrink(1.0);

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT).inner_margin(Margin::same(18.0)))
            .show(ctx, |ui| {
                ui.painter().rect(
                    screen,
                    Rounding::same(14.0),
                    pal.surface,
                    Stroke::new(1.0_f32, pal.border),
                );
                ui.vertical_centered(|ui| {
                    ui.add_space(10.0);
                    ui.image((self.icon_texture.id(), Vec2::splat(92.0)));
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("ShadeSync")
                            .size(18.0)
                            .family(theme::bold_family())
                            .color(pal.text),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("Initializing ReShade & shader resolver...")
                            .size(12.5)
                            .color(pal.muted),
                    );
                });
            });
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Tab {
    Sync,
    Settings,
}

type AnalysisResult = (PathBuf, Vec<String>, String, Option<String>, String);

pub struct ShadeSyncApp {
    tab: Tab,
    settings: Settings,
    fetcher: FetcherViewState,
    settings_view: SettingsViewState,
    status_text: String,
    analysis_done: Arc<Mutex<Option<AnalysisResult>>>,
    progress_done: Arc<Mutex<Option<(String, Option<PathBuf>)>>>,
    icon_texture: egui::TextureHandle,
}

impl ShadeSyncApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = load_settings();
        configure_fonts_and_style(&cc.egui_ctx);
        apply_visuals(&cc.egui_ctx, settings.theme);
        let icon_texture = load_best_icon_texture(&cc.egui_ctx, ICON_SVG, 96);

        let default_out = std::env::current_dir()
            .unwrap_or_default()
            .join("reshade-shaders")
            .to_string_lossy()
            .into();

        Self {
            tab: Tab::Sync,
            settings,
            fetcher: FetcherViewState {
                target_path: String::new(),
                output_dir: default_out,
                summary_text: "No game executable (.exe) or ReShade preset (.ini) loaded yet.".into(),
                detected_badges: Vec::new(),
                detected_override: None,
                last_report_path: None,
                install_reshade_dll: true,
                update_existing: false,
                force_refresh: false,
                is_analyzing: false,
                is_running: false,
                logs: Arc::new(Mutex::new(Vec::new())),
            },
            settings_view: SettingsViewState {
                repo_input: String::new(),
                repo_filter: String::new(),
                selected_repo: None,
                show_token: false,
                installed: is_app_installed(),
            },
            status_text: "Ready — select or drop a game .exe or ReShade .ini preset to begin.".into(),
            analysis_done: Arc::new(Mutex::new(None)),
            progress_done: Arc::new(Mutex::new(None)),
            icon_texture,
        }
    }

    fn load_target(&mut self, path: PathBuf, ctx: egui::Context) {
        if self.fetcher.is_analyzing || self.fetcher.is_running {
            return;
        }
        self.fetcher.target_path = path.to_string_lossy().into();
        let is_exe = path
            .extension()
            .map(|e| e.eq_ignore_ascii_case("exe"))
            .unwrap_or(false);

        if is_exe {
            let fname = path.file_name().unwrap_or_default().to_string_lossy().to_string();
            self.fetcher.is_analyzing = true;
            self.fetcher.detected_badges.clear();
            self.fetcher.detected_override = None;
            self.fetcher.summary_text = format!("Analyzing {fname}...");
            self.status_text = format!("Analyzing {fname}...");

            let done_slot = Arc::clone(&self.analysis_done);
            thread::spawn(move || {
                let res = match analyze_game_exe(&path) {
                    Ok(info) => {
                        let out_dir = info.target_dir.join("reshade-shaders");
                        let dll_name = info.api.target_dll_name(info.arch);
                        let ov = Some(info.api.wine_dll_override().to_string());
                        let badges = vec![
                            info.arch.label().to_string(),
                            info.api.display_name().to_string(),
                            format!("{dll_name} + d3dcompiler_47.dll"),
                        ];
                        let summary = format!("{} preset .ini file(s) found", info.ini_files.len());
                        let status = format!("Loaded {fname} — ready to install {dll_name} & sync presets.");
                        (out_dir, badges, summary, ov, status)
                    }
                    Err(e) => (
                        path.parent()
                            .unwrap_or_else(|| std::path::Path::new("."))
                            .join("reshade-shaders"),
                        Vec::new(),
                        e,
                        None,
                        "Failed to analyze game executable.".into(),
                    ),
                };
                *done_slot.lock().unwrap() = Some(res);
                ctx.request_repaint();
            });
        } else {
            self.fetcher.detected_badges.clear();
            self.fetcher.detected_override = None;
            if let Some(parent) = path.parent() {
                self.fetcher.output_dir = parent.join("reshade-shaders").to_string_lossy().into();
            }
            self.status_text = format!(
                "Loaded preset: {}",
                path.file_name().unwrap_or_default().to_string_lossy()
            );
            match parse_preset_ini(&path) {
                Ok((needed, _)) if !needed.is_empty() => {
                    let preview: String = needed.iter().take(6).cloned().collect::<Vec<_>>().join(", ");
                    let extra = if needed.len() > 6 {
                        format!(" (+{} more)", needed.len() - 6)
                    } else {
                        String::new()
                    };
                    self.fetcher.summary_text =
                        format!("Detected {} required asset(s): {}{}", needed.len(), preview, extra);
                }
                Ok(_) => {
                    self.fetcher.summary_text =
                        "Warning: No active shaders found in the 'Techniques' line of this INI.".into();
                }
                Err(e) => self.fetcher.summary_text = e,
            }
        }
    }

    fn start_sync(&mut self, ctx: egui::Context) {
        if self.fetcher.is_running || self.fetcher.is_analyzing {
            return;
        }
        let target = PathBuf::from(self.fetcher.target_path.trim());
        let out = PathBuf::from(self.fetcher.output_dir.trim());
        if !target.is_file() {
            self.status_text = "Please select a valid game .exe or ReShade .ini preset file.".into();
            return;
        }
        self.fetcher.is_running = true;
        self.status_text = "Resolving dependencies, installing ReShade Add-on DLL & syncing shaders...".into();
        let logs = Arc::clone(&self.fetcher.logs);
        let done = Arc::clone(&self.progress_done);
        let refresh = self.fetcher.force_refresh;
        let update = self.fetcher.update_existing;
        let install_dll = self.fetcher.install_reshade_dll;

        logs.lock().unwrap().push(format!(
            "=== Processing: {} ===",
            target.file_name().unwrap_or_default().to_string_lossy()
        ));

        thread::spawn(move || {
            let log_fn = |line: &str| {
                logs.lock().unwrap().push(line.to_string());
                ctx.request_repaint();
            };
            let res = match sync_target(&target, &out, refresh, "", update, install_dll, &log_fn) {
                Ok(log_path) => (
                    "Completed — shaders, textures, DLL & report log are ready.".into(),
                    Some(log_path),
                ),
                Err(e) => {
                    log_fn(&format!("[ERROR] {e}"));
                    ("Failed with errors.".into(), None)
                }
            };
            *done.lock().unwrap() = Some(res);
            ctx.request_repaint();
        });
    }
}

impl eframe::App for ShadeSyncApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let pal = Palette::from_dark(ctx.style().visuals.dark_mode);
        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));

        if let Some((out_dir, badges, summary, ov, status)) = self.analysis_done.lock().unwrap().take() {
            self.fetcher.is_analyzing = false;
            self.fetcher.output_dir = out_dir.to_string_lossy().into();
            self.fetcher.detected_badges = badges;
            self.fetcher.summary_text = summary;
            self.fetcher.detected_override = ov;
            self.status_text = status;
        }

        if let Some((msg, report_p)) = self.progress_done.lock().unwrap().take() {
            self.fetcher.is_running = false;
            self.fetcher.force_refresh = false;
            if report_p.is_some() {
                self.fetcher.last_report_path = report_p;
            }
            self.status_text = msg;
        }

        if !self.fetcher.is_analyzing && !self.fetcher.is_running {
            for f in ctx.input(|i| i.raw.dropped_files.clone()) {
                if let Some(p) = f.path {
                    let is_valid = p
                        .extension()
                        .map(|e| e.eq_ignore_ascii_case("exe") || e.eq_ignore_ascii_case("ini"))
                        .unwrap_or(false);
                    if is_valid {
                        self.load_target(p, ctx.clone());
                    }
                }
            }
        }

        let win_rounding = if is_maximized { Rounding::ZERO } else { Rounding::same(14.0) };
        let screen = if is_maximized {
            ctx.screen_rect()
        } else {
            ctx.screen_rect().shrink(1.0)
        };

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT).inner_margin(Margin {
                left: 20.0,
                right: 20.0,
                top: 16.0,
                bottom: 12.0,
            }))
            .show(ctx, |ui| {
                ui.painter().rect(
                    screen,
                    win_rounding,
                    pal.bg,
                    if is_maximized { Stroke::NONE } else { Stroke::new(1.0_f32, pal.border) },
                );
                ui.spacing_mut().item_spacing = Vec2::new(14.0, 14.0);

                let header_resp = ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::splat(44.0),
                        egui::Image::new((self.icon_texture.id(), Vec2::splat(44.0))),
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(RichText::new("ShadeSync").size(19.5).family(theme::bold_family()));
                        ui.label(
                            RichText::new("ReShade & shader sync tool for Linux")
                                .color(pal.muted)
                                .size(12.0),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if draw_window_button(ui, &pal, WinBtnKind::Close, is_maximized) {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                        if draw_window_button(ui, &pal, WinBtnKind::Maximize, is_maximized) {
                            ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                        }
                        if draw_window_button(ui, &pal, WinBtnKind::Minimize, is_maximized) {
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                        }

                        ui.add_space(8.0);

                        egui::Frame::none()
                            .fill(pal.surface)
                            .stroke(Stroke::new(1.0_f32, pal.border))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(Margin::same(3.0))
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                for (t, label, tab_col) in vec![
                                    (Tab::Settings, "Settings", pal.tab_settings),
                                    (Tab::Sync, "Sync", pal.tab_sync),
                                ] {
                                    let active = self.tab == t;
                                    let btn = egui::Button::new(
                                        RichText::new(label)
                                            .color(if active { Color32::WHITE } else { pal.muted })
                                            .family(theme::bold_family()),
                                    )
                                    .fill(if active { tab_col } else { Color32::TRANSPARENT })
                                    .stroke(Stroke::NONE)
                                    .rounding(Rounding::same(6.0));
                                    if ui.add_sized(Vec2::new(84.0, 28.0), btn).clicked() {
                                        self.tab = t;
                                        self.settings_view.installed = is_app_installed();
                                    }
                                }
                            });
                    });
                });

                let drag_rect = header_resp.response.rect.shrink2(Vec2::new(280.0, 0.0));
                if drag_rect.width() > 20.0 {
                    let drag_sense = ui.interact(drag_rect, ui.id().with("csd_drag"), Sense::drag());
                    if drag_sense.drag_started() {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }
                    if drag_sense.double_clicked() {
                        ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                    }
                }

                match self.tab {
                    Tab::Sync => match render_fetcher_tab(
                        ui,
                        ctx,
                        &pal,
                        &mut self.fetcher,
                        self.settings.repos.len(),
                    ) {
                        FetcherAction::LoadTarget(p) => self.load_target(p, ctx.clone()),
                        FetcherAction::StartSync => self.start_sync(ctx.clone()),
                        FetcherAction::None => {}
                    },
                    Tab::Settings => render_settings_tab(
                        ui,
                        ctx,
                        &pal,
                        &mut self.settings,
                        &mut self.settings_view,
                        &mut self.status_text,
                    ),
                }

                let status_rect = egui::Rect::from_min_max(
                    egui::Pos2::new(screen.left() + 20.0, screen.bottom() - 28.0),
                    egui::Pos2::new(screen.right() - 20.0, screen.bottom() - 10.0),
                );
                ui.put(
                    status_rect,
                    egui::Label::new(RichText::new(&self.status_text).size(12.5).color(pal.muted))
                        .truncate(),
                );
            });
    }
}
