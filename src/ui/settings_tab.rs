use crate::config::{default_repos, save_settings, RepoSpec, Settings, ThemeMode};
use crate::installer::{install_app, uninstall_app};
use crate::ui::theme::{
    apply_visuals, bold_family, card_frame, icon_button, BtnIcon, BtnVariant, Palette,
};
use eframe::egui::{self, Color32, Margin, Pos2, RichText, Rounding, Sense, Stroke, Vec2};

pub struct SettingsViewState {
    pub repo_input: String,
    pub repo_filter: String,
    pub selected_repo: Option<usize>,
    pub editing_repo: Option<usize>,
    pub show_token: bool,
    pub installed: bool,
}

fn render_eye_button(ui: &mut egui::Ui, pal: &Palette, revealed: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(34.0, 32.0), Sense::click());
    let bg = if resp.hovered() { pal.accent } else { pal.info_bg };
    let border = Stroke::new(1.0_f32, if resp.hovered() { pal.accent } else { pal.info_border });
    let fg = if resp.hovered() { Color32::WHITE } else { pal.info };

    ui.painter().rect(rect, Rounding::same(7.0), bg, border);
    let c = rect.center();
    let st = Stroke::new(1.5_f32, fg);

    let mut top_pts = Vec::with_capacity(9);
    let mut bot_pts = Vec::with_capacity(9);
    for i in 0..=8 {
        let t = (i as f32 / 8.0) * 2.0 - 1.0;
        let x = c.x + t * 6.5;
        let y_off = (1.0 - t * t) * 4.0;
        top_pts.push(Pos2::new(x, c.y - y_off));
        bot_pts.push(Pos2::new(x, c.y + y_off));
    }
    ui.painter().add(egui::Shape::line(top_pts, st));
    ui.painter().add(egui::Shape::line(bot_pts, st));
    ui.painter().circle_stroke(c, 2.0, st);

    if revealed {
        ui.painter().line_segment([c + Vec2::new(-5.5, 4.5), c + Vec2::new(5.5, -4.5)], st);
    }

    resp.clicked()
}

fn render_segmented_theme(ui: &mut egui::Ui, ctx: &egui::Context, pal: &Palette, settings: &mut Settings) {
    egui::Frame::none()
        .fill(pal.input)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(3.0))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            for (mode, label, active_bg) in [
                (ThemeMode::Auto, "Auto", pal.tab_settings),
                (ThemeMode::Light, "Light", Color32::from_rgb(217, 119, 6)),
                (ThemeMode::Dark, "Dark", pal.tab_sync),
            ] {
                let active = settings.theme == mode;
                let btn = egui::Button::new(
                    RichText::new(label)
                        .color(if active { Color32::WHITE } else { pal.muted })
                        .size(12.5)
                        .family(bold_family()),
                )
                .fill(if active { active_bg } else { Color32::TRANSPARENT })
                .stroke(Stroke::NONE)
                .rounding(Rounding::same(6.0));
                if ui.add_sized(Vec2::new(66.0, 26.0), btn).clicked() && !active {
                    settings.theme = mode;
                    apply_visuals(ctx, settings.theme);
                    save_settings(settings);
                }
            }
        });
}


pub fn render_settings_tab(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    pal: &Palette,
    settings: &mut Settings,
    state: &mut SettingsViewState,
    status_text: &mut String,
) {
    card_frame(pal).show(ui, |ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), 34.0),
            egui::Layout::left_to_right(egui::Align::Center),

            |ui| {
                ui.label(RichText::new("Appearance").size(14.0).family(bold_family()));
                ui.add_space(10.0);
                render_segmented_theme(ui, ctx, pal, settings);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if icon_button(
                        ui,
                        pal,
                        Vec2::new(112.0, 32.0),
                        BtnIcon::Trash,
                        "Uninstall",
                        BtnVariant::Danger,
                        state.installed,
                    ) {
                        match uninstall_app() {
                            Ok(()) => {
                                state.installed = false;
                                *status_text = "Uninstalled ShadeSync desktop shortcut & binary.".into();
                            }
                            Err(e) => *status_text = format!("Uninstall error: {e}"),
                        }
                    }
                    let inst_label = if state.installed { "Reinstall" } else { "Install App" };
                    if icon_button(
                        ui,
                        pal,
                        Vec2::new(124.0, 32.0),
                        BtnIcon::Check,
                        inst_label,
                        BtnVariant::Success,
                        true,
                    ) {
                        match install_app() {
                            Ok(()) => {
                                state.installed = true;
                                *status_text = "Installed ShadeSync to ~/.local/bin & desktop applications.".into();
                            }
                            Err(e) => *status_text = format!("Install error: {e}"),
                        }
                    }
                });
            },
        );
    });

    card_frame(pal).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("GitHub Token").size(14.0).family(bold_family()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (dot_col, badge) = if settings.github_token.trim().is_empty() {
                    (pal.muted, "Unauthenticated (60 req/hr)")
                } else {
                    (pal.log_ok, "Saved (5,000 req/hr)")
                };
                ui.label(RichText::new(badge).color(dot_col).size(12.0).family(bold_family()));
                let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(dot_r.center(), 3.5, dot_col);
            });
        });

        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if icon_button(
                    ui,
                    pal,
                    Vec2::new(78.0, 32.0),
                    BtnIcon::Clear,
                    "Clear",
                    BtnVariant::Danger,
                    !settings.github_token.is_empty(),
                ) {
                    settings.github_token.clear();
                    save_settings(settings);
                    *status_text = "GitHub token cleared.".into();
                }
                if icon_button(ui, pal, Vec2::new(82.0, 32.0), BtnIcon::Check, "Save", BtnVariant::Success, true) {
                    settings.github_token = settings.github_token.trim().to_string();
                    save_settings(settings);
                    *status_text = "GitHub token saved.".into();
                }
                if render_eye_button(ui, pal, state.show_token) {
                    state.show_token = !state.show_token;
                }
                let hint = RichText::new("Optional: ghp_... (avoids 60/hr rate limit)").color(pal.placeholder);
                ui.add_sized(
                    Vec2::new(ui.available_width(), 32.0),
                    egui::TextEdit::singleline(&mut settings.github_token)
                        .password(!state.show_token)
                        .hint_text(hint)
                        .margin(Margin::symmetric(12.0, 7.0)),
                );
            });
        });
    });

    let repo_card_height = (ui.available_height() - 48.0).max(170.0);
    card_frame(pal).show(ui, |ui| {
        ui.set_min_height(repo_card_height - 32.0);
        ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Repositories ({})", settings.repos.len()))
                    .size(14.0)
                    .family(bold_family()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let search_hint = RichText::new("Search repositories...").color(pal.placeholder);
                ui.add_sized(
                    Vec2::new(220.0, 28.0),
                    egui::TextEdit::singleline(&mut state.repo_filter)
                        .hint_text(search_hint)
                        .margin(Margin::symmetric(10.0, 5.0)),
                );
            });
        });

        let list_h = (repo_card_height - 118.0).max(90.0);
        let filter_q = state.repo_filter.trim().to_ascii_lowercase();
        let mut trigger_edit: Option<usize> = None;

        egui::Frame::none()
            .fill(pal.input)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .rounding(Rounding::same(8.0))
            .inner_margin(Margin::symmetric(8.0, 8.0))
            .show(ui, |ui| {
                ui.set_min_size(Vec2::new(ui.available_width(), list_h));
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .max_height(list_h)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        let mut shown = 0usize;
                        for (idx, repo) in settings.repos.iter().enumerate() {
                            if !filter_q.is_empty() && !repo.label().to_ascii_lowercase().contains(&filter_q) {
                                continue;
                            }
                            shown += 1;
                            let is_editing = state.editing_repo == Some(idx);
                            let selected = state.selected_repo == Some(idx) || is_editing;
                            let row_w = ui.available_width();
                            let (row_rect, resp) =
                                ui.allocate_exact_size(Vec2::new(row_w, 30.0), Sense::click());
                            if resp.clicked() && state.editing_repo.is_none() {
                                state.selected_repo = if state.selected_repo == Some(idx) {
                                    None
                                } else {
                                    Some(idx)
                                };
                            }
                            if resp.double_clicked() {
                                trigger_edit = Some(idx);
                            }

                            let row_bg = if is_editing {
                                pal.info_bg
                            } else if selected || resp.hovered() {
                                pal.hover
                            } else {
                                Color32::TRANSPARENT
                            };
                            ui.painter().rect_filled(row_rect, Rounding::same(6.0), row_bg);
                            if selected {
                                ui.painter().rect_stroke(
                                    row_rect,
                                    Rounding::same(6.0),
                                    Stroke::new(1.0_f32, if is_editing { pal.log_dl } else { pal.border }),
                                );
                            }

                            let tag_rect = egui::Rect::from_min_size(
                                Pos2::new(row_rect.left() + 8.0, row_rect.center().y - 8.5),
                                Vec2::new(38.0, 17.0),
                            );
                            ui.painter().rect_filled(
                                tag_rect,
                                Rounding::same(4.0),
                                if is_editing { pal.badge_bg } else { pal.info_bg },
                            );
                            ui.painter().text(
                                tag_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                if is_editing { "EDIT" } else { "REPO" },
                                egui::FontId::monospace(10.0),
                                pal.log_dl,
                            );

                            let branch_txt = format!("@ {}", repo.branch);
                            let pill_w = (branch_txt.len() as f32 * 7.2 + 16.0).max(56.0);
                            let pill_rect = egui::Rect::from_min_size(
                                Pos2::new(row_rect.right() - pill_w - 8.0, row_rect.center().y - 9.0),
                                Vec2::new(pill_w, 18.0),
                            );
                            ui.painter().rect_filled(pill_rect, Rounding::same(5.0), pal.badge_bg);
                            ui.painter().text(
                                pill_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                &branch_txt,
                                egui::FontId::monospace(11.0),
                                pal.log_dl,
                            );

                            ui.painter().text(
                                Pos2::new(tag_rect.right() + 10.0, row_rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                format!("{}/{}", repo.owner, repo.repo),
                                egui::FontId::monospace(12.5),
                                if selected { pal.text } else { pal.muted },
                            );
                        }
                        if shown == 0 {
                            ui.add_space(12.0);
                            ui.label(
                                RichText::new("No matching repositories found.")
                                    .color(pal.placeholder)
                                    .size(12.5),
                            );
                        }
                    });
            });

        if let Some(idx) = trigger_edit {
            if let Some(r) = settings.repos.get(idx) {
                state.selected_repo = Some(idx);
                state.editing_repo = Some(idx);
                state.repo_input = r.label();
                *status_text = format!("Editing repository: {}", r.label());
            }
        }


        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if state.editing_repo.is_some() {
                    if icon_button(
                        ui,
                        pal,
                        Vec2::new(84.0, 32.0),
                        BtnIcon::Clear,
                        "Cancel",
                        BtnVariant::Danger,
                        true,
                    ) {
                        state.editing_repo = None;
                        state.repo_input.clear();
                        *status_text = "Repository edit cancelled.".into();
                    }
                } else {
                    if icon_button(ui, pal, Vec2::new(82.0, 32.0), BtnIcon::Reset, "Reset", BtnVariant::Info, true) {
                        settings.repos = default_repos();
                        state.selected_repo = None;
                        state.editing_repo = None;
                        state.repo_input.clear();
                        save_settings(settings);
                        *status_text = "Restored default shader repository list.".into();
                    }
                    if let Some(idx) = state.selected_repo {
                        if icon_button(
                            ui,
                            pal,
                            Vec2::new(92.0, 32.0),
                            BtnIcon::Trash,
                            "Remove",
                            BtnVariant::Danger,
                            true,
                        ) {
                            if idx < settings.repos.len() {
                                let removed = settings.repos.remove(idx);
                                state.selected_repo = None;
                                save_settings(settings);
                                *status_text = format!("Removed repository: {}", removed.label());
                            }
                        }
                        if icon_button(
                            ui,
                            pal,
                            Vec2::new(76.0, 32.0),
                            BtnIcon::File,
                            "Edit",
                            BtnVariant::Info,
                            true,
                        ) {
                            if let Some(r) = settings.repos.get(idx) {
                                state.editing_repo = Some(idx);
                                state.repo_input = r.label();
                                *status_text = format!("Editing repository: {}", r.label());
                            }
                        }
                    }
                }

                let is_editing = state.editing_repo.is_some();
                let (submit_icon, submit_lbl) = if is_editing {
                    (BtnIcon::Check, "Save")
                } else {
                    (BtnIcon::Plus, "Add")
                };

                let hint = RichText::new("owner/repo@branch (e.g. martymcmodding/iMMERSE@main)")
                    .color(pal.placeholder);
                let resp = ui.add_sized(
                    Vec2::new((ui.available_width() - 88.0).max(100.0), 32.0),
                    egui::TextEdit::singleline(&mut state.repo_input)
                        .hint_text(hint)
                        .margin(Margin::symmetric(12.0, 7.0)),
                );
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if icon_button(
                    ui,
                    pal,
                    Vec2::new(80.0, 32.0),
                    submit_icon,
                    submit_lbl,
                    BtnVariant::Success,
                    true,
                ) || enter
                {
                    if let Some(spec) = RepoSpec::parse(&state.repo_input) {
                        if let Some(edit_idx) = state.editing_repo {
                            let dup = settings
                                .repos
                                .iter()
                                .enumerate()
                                .any(|(i, r)| i != edit_idx && r.label().eq_ignore_ascii_case(&spec.label()));
                            if dup {
                                *status_text = format!("Repository already exists: {}", spec.label());
                            } else if edit_idx < settings.repos.len() {
                                let lbl = spec.label();
                                settings.repos[edit_idx] = spec;
                                state.editing_repo = None;
                                state.repo_input.clear();
                                save_settings(settings);
                                *status_text = format!("Updated repository: {lbl}");
                            }
                        } else if settings.repos.iter().any(|r| r.label().eq_ignore_ascii_case(&spec.label())) {
                            *status_text = format!("Repository already in list: {}", spec.label());
                        } else {
                            let lbl = spec.label();
                            settings.repos.push(spec);
                            state.repo_input.clear();
                            save_settings(settings);
                            *status_text = format!("Added repository: {lbl} (click Refresh Index to scan)");
                        }
                    } else if !state.repo_input.trim().is_empty() {
                        *status_text = "Invalid format. Use: owner/repo or owner/repo@branch".into();
                    }
                }
            });
        });
    });
}

