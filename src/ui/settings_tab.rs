use crate::config::{cache_file, default_repos, save_settings, RepoSpec, Settings, ThemeMode};
use crate::installer::{install_app, uninstall_app};
use crate::ui::theme::{apply_visuals, bold_family, card_frame, icon_button, BtnIcon, BtnVariant, Palette};
use eframe::egui::{self, Color32, Margin, Pos2, RichText, Rounding, Sense, Stroke, Vec2};
use std::fs;

pub struct SettingsViewState {
    pub repo_input: String,
    pub repo_filter: String,
    pub selected_repo: Option<usize>,
    pub show_token: bool,
    pub installed: bool,
}

fn draw_eye_button(ui: &mut egui::Ui, pal: &Palette, revealed: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(36.0, 32.0), Sense::click());
    let bg = if resp.hovered() { pal.hover } else { pal.input };
    let border = if resp.hovered() { pal.tab_settings } else { pal.border };
    ui.painter().rect(rect, Rounding::same(7.0), bg, Stroke::new(1.0_f32, border));

    let c = rect.center();
    let fg = if revealed { pal.tab_settings } else { pal.muted };
    let stroke = Stroke::new(1.5_f32, fg);

    let mut top = Vec::new();
    let mut bot = Vec::new();
    for i in 0..=8 {
        let t = (i as f32 / 8.0) * 2.0 - 1.0;
        let x = c.x + t * 8.0;
        let y_off = (1.0 - t * t) * 4.5;
        top.push(Pos2::new(x, c.y - y_off));
        bot.push(Pos2::new(x, c.y + y_off));
    }
    ui.painter().add(egui::Shape::line(top, stroke));
    ui.painter().add(egui::Shape::line(bot, stroke));
    ui.painter().circle_filled(c, 2.3, fg);
    if !revealed {
        ui.painter().line_segment([c + Vec2::new(-6.0, 5.0), c + Vec2::new(6.0, -5.0)], stroke);
    }

    resp.clicked()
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
        ui.horizontal(|ui| {
            ui.add_sized(
                Vec2::new(88.0, 34.0),
                egui::Label::new(RichText::new("Appearance").size(14.0).family(bold_family())),
            );

            egui::Frame::none()
                .fill(pal.input)
                .stroke(Stroke::new(1.0_f32, pal.border))
                .rounding(Rounding::same(8.0))
                .inner_margin(Margin::same(3.0))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    for (mode, lbl) in [(ThemeMode::Auto, "Auto"), (ThemeMode::Light, "Light"), (ThemeMode::Dark, "Dark")] {
                        let active = settings.theme == mode;
                        let btn = egui::Button::new(
                            RichText::new(lbl)
                                .color(if active { Color32::WHITE } else { pal.muted })
                                .family(bold_family()),
                        )
                        .fill(if active { pal.tab_settings } else { Color32::TRANSPARENT })
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(6.0));
                        if ui.add_sized(Vec2::new(66.0, 28.0), btn).clicked() {
                            settings.theme = mode;
                            save_settings(settings);
                            apply_visuals(ctx, mode);
                            *status_text = format!("Appearance set to {lbl}.");
                        }
                    }
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if state.installed {
                    if icon_button(ui, pal, Vec2::new(104.0, 34.0), BtnIcon::Trash, "Uninstall", BtnVariant::Danger, true) {
                        let _ = uninstall_app();
                        state.installed = false;
                        *status_text = "Uninstalled cleanly.".into();
                    }
                }
                let lbl = if state.installed { "Reinstall" } else { "Install to Menu" };
                if icon_button(ui, pal, Vec2::new(132.0, 34.0), BtnIcon::Check, lbl, BtnVariant::Success, true)
                    && install_app().is_ok()
                {
                    state.installed = true;
                    *status_text = "Installed to ~/.local/bin/shadesync & Application Menu.".into();
                }
            });
        });
    });

    card_frame(pal).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);
        ui.horizontal(|ui| {
            ui.add_sized(
                Vec2::new(104.0, 22.0),
                egui::Label::new(RichText::new("GitHub Token").size(14.0).family(bold_family())),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let has_tok = !settings.github_token.trim().is_empty();
                let (txt, col) = if has_tok {
                    ("Saved (5,000 req/hr)", pal.log_ok)
                } else {
                    ("Not set (60 req/hr)", pal.muted)
                };
                ui.label(RichText::new(txt).color(col).size(12.5).family(bold_family()));
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                if has_tok {
                    ui.painter().circle_filled(dot_rect.center(), 4.0, col);
                } else {
                    ui.painter().circle_stroke(dot_rect.center(), 3.8, Stroke::new(1.4_f32, col));
                }
            });
        });

        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !settings.github_token.is_empty() {
                    if icon_button(ui, pal, Vec2::new(80.0, 32.0), BtnIcon::Clear, "Clear", BtnVariant::Danger, true) {
                        settings.github_token.clear();
                        save_settings(settings);
                        *status_text = "Saved GitHub token cleared.".into();
                    }
                }
                if icon_button(ui, pal, Vec2::new(84.0, 32.0), BtnIcon::Check, "Save", BtnVariant::Primary, true) {
                    save_settings(settings);
                    *status_text = if settings.github_token.is_empty() {
                        "Saved token cleared.".into()
                    } else {
                        "GitHub token saved (5,000 req/hr).".into()
                    };
                }
                if draw_eye_button(ui, pal, state.show_token) {
                    state.show_token = !state.show_token;
                }
                let tok_hint = RichText::new("github_pat_... (optional, raises limit from 60 to 5,000 req/hr)")
                    .color(pal.placeholder);
                ui.add_sized(
                    Vec2::new(ui.available_width(), 32.0),
                    egui::TextEdit::singleline(&mut settings.github_token)
                        .password(!state.show_token)
                        .hint_text(tok_hint)
                        .margin(Margin::symmetric(12.0, 7.0)),
                );
            });
        });
    });


    let repo_card_h = (ui.available_height() - 40.0).max(200.0);
    card_frame(pal).show(ui, |ui| {
        ui.set_min_height(repo_card_h - 32.0);
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);

        ui.horizontal(|ui| {
            let title_txt = format!("Repositories ({})", settings.repos.len());
            ui.add_sized(
                Vec2::new(136.0, 28.0),
                egui::Label::new(RichText::new(title_txt).size(14.0).family(bold_family())),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let filter_hint = RichText::new("Search repositories...").color(pal.placeholder);
                ui.add_sized(
                    Vec2::new(220.0, 28.0),
                    egui::TextEdit::singleline(&mut state.repo_filter)
                        .hint_text(filter_hint)
                        .margin(Margin::symmetric(10.0, 5.0)),
                );
            });
        });

        let scroll_h = (repo_card_h - 116.0).max(110.0);
        let q = state.repo_filter.trim().to_ascii_lowercase();
        egui::Frame::none()
            .fill(pal.input)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .rounding(Rounding::same(8.0))
            .inner_margin(Margin::same(6.0))
            .show(ui, |ui| {
                ui.set_min_size(Vec2::new(ui.available_width(), scroll_h));
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .max_height(scroll_h)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let row_w = ui.available_width();
                        let sep_color = Color32::from_rgba_unmultiplied(
                            pal.border.r(),
                            pal.border.g(),
                            pal.border.b(),
                            150,
                        );
                        let visible_repos: Vec<(usize, &RepoSpec)> = settings
                            .repos
                            .iter()
                            .enumerate()
                            .filter(|(_, repo)| {
                                q.is_empty() || repo.label().to_ascii_lowercase().contains(&q)
                            })
                            .collect();

                        for (vis_i, (idx, repo)) in visible_repos.iter().enumerate() {
                            let idx = *idx;
                            let selected = state.selected_repo == Some(idx);
                            let (rect, resp) = ui.allocate_exact_size(Vec2::new(row_w, 34.0), Sense::click());
                            if resp.clicked() {
                                state.selected_repo = Some(idx);
                            }
                            let bg = if selected {
                                pal.tab_settings
                            } else if resp.hovered() {
                                pal.hover
                            } else {
                                Color32::TRANSPARENT
                            };
                            ui.painter().rect_filled(rect, Rounding::same(6.0), bg);

                            if vis_i > 0 && !selected {
                                let y = rect.top();
                                ui.painter().line_segment(
                                    [Pos2::new(rect.left() + 8.0, y), Pos2::new(rect.right() - 8.0, y)],
                                    Stroke::new(1.0_f32, sep_color),
                                );
                            }

                            let slug = format!("{}/{}", repo.owner, repo.repo);
                            let text_col = if selected { Color32::WHITE } else { pal.text };
                            ui.painter().text(
                                rect.left_center() + Vec2::new(12.0, 0.0),
                                egui::Align2::LEFT_CENTER,
                                slug,
                                egui::FontId::proportional(13.0),
                                text_col,
                            );

                            let branch_txt = format!("@ {}", repo.branch);
                            let badge_w = (branch_txt.len() as f32 * 7.2 + 16.0).max(58.0);
                            let badge_rect = egui::Rect::from_center_size(
                                Pos2::new(rect.right() - badge_w * 0.5 - 10.0, rect.center().y),
                                Vec2::new(badge_w, 20.0),
                            );
                            let badge_bg = if selected {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 45)
                            } else {
                                pal.badge_bg
                            };
                            let badge_fg = if selected { Color32::WHITE } else { pal.muted };
                            ui.painter().rect_filled(badge_rect, Rounding::same(5.0), badge_bg);
                            ui.painter().text(
                                badge_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                branch_txt,
                                egui::FontId::monospace(11.0),
                                badge_fg,
                            );
                        }
                    });
            });

        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if icon_button(ui, pal, Vec2::new(86.0, 32.0), BtnIcon::Reset, "Reset", BtnVariant::Info, true) {
                    settings.repos = default_repos();
                    save_settings(settings);
                    let _ = fs::remove_file(cache_file());
                    *status_text = "Repository list reset to defaults.".into();
                }
                if icon_button(
                    ui,
                    pal,
                    Vec2::new(98.0, 32.0),
                    BtnIcon::Trash,
                    "Remove",
                    BtnVariant::Danger,
                    state.selected_repo.is_some(),
                ) {
                    if let Some(idx) = state.selected_repo.take() {
                        if idx < settings.repos.len() {
                            let removed = settings.repos.remove(idx).label();
                            save_settings(settings);
                            let _ = fs::remove_file(cache_file());
                            *status_text = format!("Removed repository: {removed}");
                        }
                    }
                }
                if icon_button(ui, pal, Vec2::new(82.0, 32.0), BtnIcon::Plus, "Add", BtnVariant::Success, true) {
                    if let Some(spec) = RepoSpec::parse(&state.repo_input) {
                        if !settings.repos.contains(&spec) {
                            let lbl = spec.label();
                            settings.repos.push(spec);
                            save_settings(settings);
                            let _ = fs::remove_file(cache_file());
                            state.repo_input.clear();
                            *status_text = format!("Added repository: {lbl}");
                        }
                    }
                }
                let repo_hint = RichText::new("owner/repo@branch (e.g. martymcmodding/iMMERSE@main)")
                    .color(pal.placeholder);
                ui.add_sized(
                    Vec2::new(ui.available_width(), 32.0),
                    egui::TextEdit::singleline(&mut state.repo_input)
                        .hint_text(repo_hint)
                        .margin(Margin::symmetric(12.0, 7.0)),
                );
            });
        });
    });
}
