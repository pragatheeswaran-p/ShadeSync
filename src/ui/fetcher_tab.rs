use crate::config::{cache_file, CACHE_TTL_SECS};
use crate::reshade_dll::has_reshade_files;
use crate::ui::theme::{bold_family, card_frame, icon_button, paint_dashed_pill, sleek_checkbox, BtnIcon, BtnVariant, Palette};
use eframe::egui::{self, Margin, RichText, Rounding, Stroke, Vec2};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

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
}

pub enum FetcherAction {
    None,
    LoadTarget(PathBuf),
    StartSync,
    RemoveReShade,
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
                          "Drag & drop your Game .exe or ReShade .ini file here, or browse below",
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
        ui.horizontal(|ui| {
            ui.add_sized(
                Vec2::new(48.0, 28.0),
                         egui::Label::new(RichText::new("Logs").size(14.5).family(bold_family())),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, pal, Vec2::new(76.0, 28.0), BtnIcon::Clear, "Clear", BtnVariant::Danger, true) {
                    state.logs.lock().unwrap().clear();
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
                ui.spacing_mut().item_spacing.y = 4.0;
                let lines = state.logs.lock().unwrap();
                if lines.is_empty() {
                    ui.label(
                        RichText::new("DLL installation details and resolved shader paths will appear here...")
                        .monospace()
                        .size(12.0)
                        .color(pal.placeholder),
                    );
                } else {

                    for line in lines.iter() {
                        let trimmed = line.trim_start_matches('\n');
                        if trimmed.is_empty() {
                            ui.add_space(4.0);
                            continue;
                        }
                        let color = if trimmed.contains("[DOWNLOADING]")
                        || trimmed.contains("[RESHADE")
                        || trimmed.contains("[D3DCOMPILER]")
                        {
                            pal.log_dl
                        } else if trimmed.contains("[SKIP EXISTING]")
                            || trimmed.contains("[HISTORY")
                            || trimmed.contains("[MIGRATED]")
                            || trimmed.contains("[DLL OVERRIDE]")
                            || trimmed.contains("[LAUNCH OPTION]")
                            || trimmed.starts_with("Done!")
                            {
                                pal.log_ok
                            } else if trimmed.contains("[WARNING]")
                                || trimmed.contains("[SKIP]")
                                || trimmed.contains("[SKIPPED]")
                                || trimmed.contains("[REMOVED")
                                {
                                    pal.log_warn
                                } else if trimmed.contains("[ERROR]") || trimmed.contains("[MISSING]") {
                                    pal.log_err
                                } else {
                                    pal.text
                                };
                            ui.add(
                                egui::Label::new(RichText::new(trimmed).monospace().size(12.0).color(color))
                                .wrap(),
                            );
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
            if icon_button(ui, pal, Vec2::new(112.0, 34.0), BtnIcon::Sync, btn_label, BtnVariant::Primary, !busy) {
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

            let track_w = (ui.available_width() - 10.0).max(40.0);
            let (track_rect, _) = ui.allocate_exact_size(Vec2::new(track_w, 10.0), egui::Sense::hover());
            ui.painter().rect(
                track_rect,
                Rounding::same(5.0),
                              pal.input,
                              Stroke::new(1.0_f32, pal.border),
            );
            if busy {
                ctx.request_repaint();
                let phase = ((now * 2.2).sin() * 0.5 + 0.5) as f32;
                let bar_w = track_rect.width() * 0.34;
                let x0 = track_rect.left() + (track_rect.width() - bar_w) * phase;
                let fill_rect = egui::Rect::from_min_max(
                    egui::Pos2::new(x0, track_rect.top()),
                                                         egui::Pos2::new(x0 + bar_w, track_rect.bottom()),
                );
                ui.painter().rect_filled(fill_rect, Rounding::same(5.0), pal.tab_sync);
            } else if let Some(done_at) = state.last_action_time {
                let elapsed = (now - done_at).max(0.0) as f32;
                let fill_t = (elapsed / 0.45).min(1.0);
                let eased = 1.0 - (1.0 - fill_t).powi(3);
                let fill_w = track_rect.width() * eased;
                let bar_color = if state.last_action_is_remove { pal.danger } else { pal.log_ok };

                let fill_rect = egui::Rect::from_min_max(
                    track_rect.min,
                    egui::Pos2::new(track_rect.left() + fill_w, track_rect.bottom()),
                );
                ui.painter().rect_filled(fill_rect, Rounding::same(5.0), bar_color);

                if elapsed < 0.9 {
                    ctx.request_repaint();
                    let sweep = (elapsed / 0.9).min(1.0);
                    let sheen_w = fill_w * 0.28;
                    let sx0 = fill_rect.left() + (fill_w - sheen_w) * sweep;
                    let sheen_rect = egui::Rect::from_min_max(
                        egui::Pos2::new(sx0, fill_rect.top()),
                                                              egui::Pos2::new(sx0 + sheen_w, fill_rect.bottom()),
                    );
                    ui.painter().rect_filled(
                        sheen_rect,
                        Rounding::same(5.0),
                                             egui::Color32::from_rgba_unmultiplied(255, 255, 255, 75),
                    );
                }
            }
        });
    });

    action
}
