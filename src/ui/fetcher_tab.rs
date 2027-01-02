use crate::config::{cache_file, CACHE_TTL_SECS};
use crate::reshade_dll::has_reshade_files;
use crate::ui::theme::{
    bold_family, card_frame, icon_button, paint_dashed_pill, sleek_checkbox, BtnIcon, BtnVariant,
    Palette,
};
use eframe::egui::{self, Color32, Margin, Pos2, RichText, Rounding, Stroke, Vec2};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

#[derive(Debug, Clone, Default)]
pub struct DownloadProgress {
    pub fraction: Option<f32>,
    pub detail: String,
}

pub struct FetcherViewState {
    pub target_path: String,
    pub output_dir: String,
    pub summary_text: String,
    pub detected_badges: Vec<String>,
    pub detected_override: Option<String>,
    pub last_report_path: Option<PathBuf>,
    pub last_action_time: Option<f64>,
    pub last_action_is_remove: bool,
    pub can_remove_reshade: bool,
    pub last_target_edit: Option<f64>,
    pub install_reshade_dll: bool,
    pub update_existing: bool,
    pub force_refresh: bool,
    pub is_analyzing: bool,
    pub is_running: bool,
    pub logs: Arc<Mutex<Vec<String>>>,
    pub active_progress: Arc<Mutex<Option<DownloadProgress>>>,
}

pub enum FetcherAction {
    None,
    LoadTarget(PathBuf),
    StartSync,
    RemoveReShade,
}

fn parse_log_badge<'a>(
    line: &'a str,
    pal: &Palette,
) -> Option<(&'static str, Color32, Color32, Color32, &'a str)> {
    let trimmed = line.trim();
    if !trimmed.starts_with('[') {
        return None;
    }
    let end = trimmed.find(']')?;
    let tag = &trimmed[1..end];
    let rest = trimmed[end + 1..].trim_start();

    let (short_tag, fg, bg, text_col) = match tag {
        "DETECT" => ("BIN", pal.log_dl, pal.badge_bg, pal.muted),
        "SCAN" => ("SCAN", pal.log_dl, pal.badge_bg, pal.muted),
        "PRESET" => ("INI", pal.log_dl, pal.badge_bg, pal.muted),
        "INDEX" => ("IDX", pal.log_dl, pal.badge_bg, pal.muted),
        "DOWNLOADING" | "DOWNLOADED" => ("DL", pal.log_dl, pal.info_bg, pal.muted),
        "D3DCOMPILER" | "RESHADE ADD-ON" | "RESHADE ADD-ON DLL" => ("DLL", pal.log_dl, pal.info_bg, pal.muted),
        "RESHADE CACHE" => ("CACHE", pal.log_ok, pal.badge_bg, pal.log_ok),
        "SKIP EXISTING" => ("SKIP", pal.log_ok, pal.badge_bg, pal.log_ok),
        "HISTORY MATCH" | "HISTORY SEARCH" | "GITHUB SEARCH" => ("FIND", pal.log_dl, pal.badge_bg, pal.muted),
        "MIGRATED" | "DLL OVERRIDE" | "LAUNCH OPTION" => ("OK", pal.log_ok, pal.badge_bg, pal.log_ok),
        "DONE" => ("DONE", pal.log_ok, pal.badge_bg, pal.log_ok),
        "REPORT" => ("LOG", pal.muted, pal.badge_bg, pal.muted),
        "WARNING" | "SKIP" | "SKIPPED" | "REMOVED" | "REMOVED DIR" => ("WARN", pal.log_warn, pal.badge_bg, pal.log_warn),
        "ERROR" | "MISSING" => ("ERR", pal.log_err, pal.danger_bg, pal.log_err),
        "DEBUG" => ("DBG", pal.muted, pal.badge_bg, pal.muted),
        _ => ("INFO", pal.muted, pal.badge_bg, pal.muted),
    };

    Some((short_tag, fg, bg, text_col, rest))
}

pub fn render_fetcher_tab(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    pal: &Palette,
    state: &mut FetcherViewState,
    repo_count: usize,
) -> FetcherAction {
    let mut action = FetcherAction::None;
    let busy = state.is_running || state.is_analyzing;
    let now = ctx.input(|i| i.time);

    if let Some(edited_at) = state.last_target_edit {
        let elapsed = now - edited_at;
        if elapsed >= 0.8 {
            state.last_target_edit = None;
            let p = PathBuf::from(state.target_path.trim());
            state.can_remove_reshade = has_reshade_files(&p);
        } else {
            ctx.request_repaint_after(Duration::from_millis(((0.8 - elapsed) * 1000.0).max(50.0) as u64));
        }
    }

    card_frame(pal).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);

        let drop_w = ui.available_width();
        let (drop_rect, _) = ui.allocate_exact_size(Vec2::new(drop_w, 36.0), egui::Sense::hover());
        ui.painter().rect_filled(drop_rect, Rounding::same(18.0), pal.drop_bg);
        paint_dashed_pill(ui.painter(), drop_rect, pal.drop_border);
        ui.painter().text(
            drop_rect.center(),
            egui::Align2::CENTER_CENTER,
            "Drag & drop your Game .exe or ReShade preset .ini file anywhere in this window, or browse below",
            egui::FontId::proportional(13.0),
            pal.muted,
        );

        ui.horizontal(|ui| {
            ui.add_sized(
                Vec2::new(72.0, 32.0),
                egui::Label::new(RichText::new("TARGET").color(pal.muted).size(11.5).family(bold_family())),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, pal, Vec2::new(124.0, 32.0), BtnIcon::File, "Select File...", BtnVariant::Info, !busy) {
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter("Game Executable or Preset", &["exe", "EXE", "ini", "INI"])
                        .pick_file()
                    {
                        state.last_target_edit = None;
                        action = FetcherAction::LoadTarget(p);
                    }
                }
                let hint = RichText::new("/path/to/Game.exe or ReShadePreset.ini").color(pal.placeholder);
                let target_resp = ui.add_sized(
                    Vec2::new(ui.available_width(), 32.0),
                    egui::TextEdit::singleline(&mut state.target_path)
                        .hint_text(hint)
                        .margin(Margin::symmetric(12.0, 7.0)),
                );
                if target_resp.changed() {
                    state.last_target_edit = Some(now);
                    state.can_remove_reshade = false;
                }
            });
        });

        ui.horizontal(|ui| {
            ui.add_sized(
                Vec2::new(72.0, 32.0),
                egui::Label::new(RichText::new("OUTPUT").color(pal.muted).size(11.5).family(bold_family())),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, pal, Vec2::new(124.0, 32.0), BtnIcon::Folder, "Browse...", BtnVariant::Info, !busy) {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        state.output_dir = p.to_string_lossy().into();
                    }
                }
                let hint = RichText::new("/path/to/game/reshade-shaders").color(pal.placeholder);
                ui.add_sized(
                    Vec2::new(ui.available_width(), 32.0),
                    egui::TextEdit::singleline(&mut state.output_dir)
                        .hint_text(hint)
                        .margin(Margin::symmetric(12.0, 7.0)),
                );
            });
        });

        ui.horizontal(|ui| {
            if state.is_analyzing {
                ui.spinner();
                ui.label(RichText::new(&state.summary_text).color(pal.log_dl).size(12.5).family(bold_family()));
            } else {
                for badge in &state.detected_badges {
                    egui::Frame::none()
                        .fill(pal.badge_bg)
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(Margin::symmetric(8.0, 3.0))
                        .show(ui, |ui| {
                            ui.label(RichText::new(badge).size(11.5).color(pal.log_dl).family(bold_family()));
                        });
                }
                ui.label(RichText::new(&state.summary_text).color(pal.muted).size(12.5));
            }
        });

        if let Some(ref ov) = state.detected_override {
            ui.horizontal(|ui| {
                ui.add_sized(
                    Vec2::new(0.0, 26.0),
                    egui::Label::new(
                        RichText::new(format!("Launch Option: {ov}"))
                            .color(pal.log_ok)
                            .size(12.5)
                            .family(bold_family()),
                    ),
                );
                if icon_button(ui, pal, Vec2::new(72.0, 26.0), BtnIcon::File, "Copy", BtnVariant::Info, true) {
                    ctx.copy_text(ov.clone());
                }
            });
        }

        ui.horizontal(|ui| {
            let cache_msg = match fs::metadata(cache_file()).and_then(|m| m.modified()) {
                Ok(t) if SystemTime::now().duration_since(t).unwrap_or_default().as_secs() < CACHE_TTL_SECS => {
                    let left = (CACHE_TTL_SECS - SystemTime::now().duration_since(t).unwrap_or_default().as_secs()) / 3600;
                    format!("Index: Cached ({repo_count} repos, ~{}h left)", left.max(1))
                }
                _ => format!("Index: Ready ({repo_count} repos)"),
            };
            ui.label(RichText::new(cache_msg).color(pal.muted).size(12.5));

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                sleek_checkbox(ui, pal, &mut state.force_refresh, "Refresh Index");
                sleek_checkbox(ui, pal, &mut state.update_existing, "Overwrite Shaders");
                sleek_checkbox(ui, pal, &mut state.install_reshade_dll, "Install ReShade DLL");
            });
        });
    });

    let log_card_height = (ui.available_height() - 96.0).max(150.0);
    card_frame(pal).show(ui, |ui| {
        ui.set_min_height(log_card_height - 32.0);
        let line_count = state.logs.lock().unwrap().len();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Activity Log").size(14.5).family(bold_family()));
            if line_count > 0 {
                egui::Frame::none()
                    .fill(pal.badge_bg)
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::symmetric(8.0, 2.0))
                    .show(ui, |ui| {
                        ui.label(RichText::new(format!("{line_count}")).size(11.0).color(pal.muted).family(bold_family()));
                    });
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if icon_button(ui, pal, Vec2::new(76.0, 28.0), BtnIcon::Clear, "Clear", BtnVariant::Danger, line_count > 0) {
                    state.logs.lock().unwrap().clear();
                    *state.active_progress.lock().unwrap() = None;
                }
                if icon_button(ui, pal, Vec2::new(76.0, 28.0), BtnIcon::File, "Copy", BtnVariant::Info, line_count > 0) {
                    let joined = state.logs.lock().unwrap().join("\n");
                    ctx.copy_text(joined);
                }
            });
        });

        let inner_log_h = (log_card_height - 74.0).max(100.0);
        egui::Frame::none()
            .fill(pal.input)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .rounding(Rounding::same(8.0))
            .inner_margin(Margin::symmetric(12.0, 10.0))
            .show(ui, |ui| {
                ui.set_min_size(Vec2::new(ui.available_width(), inner_log_h));
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .max_height(inner_log_h)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 5.0;
                        let lines = state.logs.lock().unwrap();
                        if lines.is_empty() {
                            ui.label(
                                RichText::new("DLL installation details, live download progress, and resolved shader paths will appear here...")
                                    .monospace()
                                    .size(12.0)
                                    .color(pal.placeholder),
                            );
                        } else {
                            for (idx, line) in lines.iter().enumerate() {
                                let trimmed = line.trim_start_matches('\n');
                                if trimmed.is_empty() {
                                    ui.add_space(4.0);
                                    continue;
                                }
                                if trimmed.starts_with("===") {
                                    if idx > 0 {
                                        ui.add_space(6.0);
                                    }
                                    let title = trimmed.trim_matches('=').trim();
                                    egui::Frame::none()
                                        .fill(pal.hover)
                                        .stroke(Stroke::new(1.0_f32, pal.border))
                                        .rounding(Rounding::same(6.0))
                                        .inner_margin(Margin::symmetric(10.0, 5.0))
                                        .show(ui, |ui| {
                                            ui.set_min_width(ui.available_width());
                                            ui.label(
                                                RichText::new(title)
                                                    .monospace()
                                                    .size(12.0)
                                                    .color(pal.muted),
                                            );
                                        });
                                    ui.add_space(2.0);
                                    continue;
                                }
                                if let Some((badge, fg, bg, text_col, rest)) = parse_log_badge(trimmed, pal) {
                                    ui.horizontal_top(|ui| {
                                        ui.spacing_mut().item_spacing.x = 8.0;
                                        egui::Frame::none()
                                            .fill(bg)
                                            .rounding(Rounding::same(4.0))
                                            .inner_margin(Margin::symmetric(6.0, 1.5))
                                            .show(ui, |ui| {
                                                ui.add_sized(
                                                    Vec2::new(38.0, 14.0),
                                                    egui::Label::new(
                                                        RichText::new(badge)
                                                            .monospace()
                                                            .size(10.5)
                                                            .color(fg)
                                                            .family(bold_family()),
                                                    ),
                                                );
                                            });
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(rest).monospace().size(12.0).color(text_col),
                                            )
                                            .wrap(),
                                        );
                                    });
                                } else {
                                    let color = if trimmed.starts_with("Done!") { pal.log_ok } else { pal.muted };
                                    ui.add(
                                        egui::Label::new(RichText::new(trimmed).monospace().size(12.0).color(color))
                                            .wrap(),
                                    );
                                }
                            }
                        }
                    });
            });
    });

    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let btn_label = if state.is_analyzing {
                "Analyzing..."
            } else if state.is_running {
                "Syncing..."
            } else {
                "Sync"
            };
            if icon_button(ui, pal, Vec2::new(112.0, 34.0), BtnIcon::Sync, btn_label, BtnVariant::Success, !busy) {
                action = FetcherAction::StartSync;
            }
            if state.can_remove_reshade {
                if icon_button(
                    ui,
                    pal,
                    Vec2::new(146.0, 34.0),
                    BtnIcon::Trash,
                    "Remove ReShade",
                    BtnVariant::Danger,
                    !busy,
                ) {
                    action = FetcherAction::RemoveReShade;
                }
            }
            if icon_button(ui, pal, Vec2::new(124.0, 34.0), BtnIcon::Folder, "Open Folder", BtnVariant::Info, true) {
                let p = PathBuf::from(&state.output_dir);
                let folder = p.parent().unwrap_or(&p);
                let _ = Command::new("xdg-open").arg(folder).spawn();
            }

            let prog_snapshot = state.active_progress.lock().unwrap().clone();
            let bar_h = 22.0_f32;
            let track_w = (ui.available_width() - 10.0).max(40.0);
            let (track_rect, _) = ui.allocate_exact_size(Vec2::new(track_w, bar_h), egui::Sense::hover());
            let rad = bar_h * 0.5;
            ui.painter().rect(
                track_rect,
                Rounding::same(rad),
                pal.input,
                Stroke::new(1.0_f32, pal.border),
            );

            if busy {
                ctx.request_repaint_after(Duration::from_millis(16));
                if let Some(ref prog) = prog_snapshot {
                    if let Some(frac) = prog.fraction {
                        let fill_w = track_rect.width() * frac.clamp(0.02, 1.0);
                        let fill_rect = egui::Rect::from_min_max(
                            track_rect.min,
                            Pos2::new(track_rect.left() + fill_w, track_rect.bottom()),
                        );
                        ui.painter().rect_filled(fill_rect, Rounding::same(rad), pal.success);
                    } else {
                        let phase = ((now * 2.2).sin() * 0.5 + 0.5) as f32;
                        let bar_w = track_rect.width() * 0.34;
                        let x0 = track_rect.left() + (track_rect.width() - bar_w) * phase;
                        let fill_rect = egui::Rect::from_min_max(
                            Pos2::new(x0, track_rect.top()),
                            Pos2::new(x0 + bar_w, track_rect.bottom()),
                        );
                        ui.painter().rect_filled(fill_rect, Rounding::same(rad), pal.success);
                    }
                    ui.painter()
                        .with_clip_rect(track_rect.shrink(6.0))
                        .text(
                            track_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            &prog.detail,
                            egui::FontId::monospace(11.0),
                            Color32::WHITE,
                        );
                } else {
                    let phase = ((now * 2.2).sin() * 0.5 + 0.5) as f32;
                    let bar_w = track_rect.width() * 0.34;
                    let x0 = track_rect.left() + (track_rect.width() - bar_w) * phase;
                    let fill_rect = egui::Rect::from_min_max(
                        Pos2::new(x0, track_rect.top()),
                        Pos2::new(x0 + bar_w, track_rect.bottom()),
                    );
                    ui.painter().rect_filled(fill_rect, Rounding::same(rad), pal.success);
                }
            } else if let Some(done_at) = state.last_action_time {
                let elapsed = (now - done_at).max(0.0) as f32;
                if elapsed < 0.45 {
                    ctx.request_repaint_after(Duration::from_millis(16));
                }
                let fill_t = (elapsed / 0.45).min(1.0);
                let eased = 1.0 - (1.0 - fill_t).powi(3);
                let fill_w = track_rect.width() * eased;
                let bar_color = if state.last_action_is_remove { pal.danger } else { pal.success };

                let fill_rect = egui::Rect::from_min_max(
                    track_rect.min,
                    Pos2::new(track_rect.left() + fill_w, track_rect.bottom()),
                );
                ui.painter().rect_filled(fill_rect, Rounding::same(rad), bar_color);
            }
        });
    });

    action
}
