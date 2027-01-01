use crate::config::ThemeMode;
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Margin, Pos2, Rect, Rounding,
    Sense, Stroke, TextStyle, Vec2,
};
use std::{fs, process::Command};

pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub input: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub placeholder: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub tab_sync: Color32,
    pub tab_settings: Color32,
    pub success: Color32,
    pub success_hover: Color32,
    pub info: Color32,
    pub info_bg: Color32,
    pub info_border: Color32,
    pub danger: Color32,
    pub danger_bg: Color32,
    pub danger_border: Color32,
    pub drop_bg: Color32,
    pub drop_border: Color32,
    pub badge_bg: Color32,
    pub log_dl: Color32,
    pub log_ok: Color32,
    pub log_warn: Color32,
    pub log_err: Color32,
}

impl Palette {
    pub fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                bg: Color32::from_rgb(14, 17, 23),
                surface: Color32::from_rgb(22, 27, 36),
                input: Color32::from_rgb(30, 37, 49),
                hover: Color32::from_rgb(41, 50, 66),
                border: Color32::from_rgb(46, 56, 74),
                text: Color32::from_rgb(243, 246, 251),
                muted: Color32::from_rgb(148, 163, 184),
                placeholder: Color32::from_rgb(98, 114, 138),
                accent: Color32::from_rgb(59, 130, 246),
                accent_hover: Color32::from_rgb(37, 99, 235),
                tab_sync: Color32::from_rgb(14, 165, 233),
                tab_settings: Color32::from_rgb(139, 92, 246),
                success: Color32::from_rgb(16, 185, 129),
                success_hover: Color32::from_rgb(5, 150, 105),
                info: Color32::from_rgb(96, 165, 250),
                info_bg: Color32::from_rgb(24, 38, 62),
                info_border: Color32::from_rgb(48, 84, 140),
                danger: Color32::from_rgb(248, 113, 113),
                danger_bg: Color32::from_rgb(48, 24, 32),
                danger_border: Color32::from_rgb(136, 46, 58),
                drop_bg: Color32::from_rgb(19, 28, 43),
                drop_border: Color32::from_rgb(45, 82, 138),
                badge_bg: Color32::from_rgb(28, 38, 56),
                log_dl: Color32::from_rgb(56, 189, 248),
                log_ok: Color32::from_rgb(52, 211, 153),
                log_warn: Color32::from_rgb(251, 191, 36),
                log_err: Color32::from_rgb(248, 113, 113),
            }
        } else {
            Self {
                bg: Color32::from_rgb(243, 246, 250),
                surface: Color32::from_rgb(255, 255, 255),
                input: Color32::from_rgb(241, 245, 249),
                hover: Color32::from_rgb(226, 232, 240),
                border: Color32::from_rgb(203, 213, 225),
                text: Color32::from_rgb(15, 23, 42),
                muted: Color32::from_rgb(100, 116, 139),
                placeholder: Color32::from_rgb(148, 163, 184),
                accent: Color32::from_rgb(37, 99, 235),
                accent_hover: Color32::from_rgb(29, 78, 216),
                tab_sync: Color32::from_rgb(2, 132, 199),
                tab_settings: Color32::from_rgb(124, 58, 237),
                success: Color32::from_rgb(5, 150, 105),
                success_hover: Color32::from_rgb(4, 120, 87),
                info: Color32::from_rgb(37, 99, 235),
                info_bg: Color32::from_rgb(239, 246, 255),
                info_border: Color32::from_rgb(147, 197, 253),
                danger: Color32::from_rgb(220, 38, 38),
                danger_bg: Color32::from_rgb(254, 242, 242),
                danger_border: Color32::from_rgb(252, 165, 165),
                drop_bg: Color32::from_rgb(238, 246, 255),
                drop_border: Color32::from_rgb(125, 211, 252),
                badge_bg: Color32::from_rgb(226, 232, 240),
                log_dl: Color32::from_rgb(2, 132, 199),
                log_ok: Color32::from_rgb(5, 150, 105),
                log_warn: Color32::from_rgb(217, 119, 6),
                log_err: Color32::from_rgb(220, 38, 38),
            }
        }
    }
}

pub fn bold_family() -> FontFamily {
    FontFamily::Name("sys_bold".into())
}

#[derive(Clone, Copy)]
pub enum BtnIcon {
    Plus,
    Trash,
    Check,
    Clear,
    Sync,
    Folder,
    File,
    Reset,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnVariant {
    Primary,
    Success,
    Info,
    Danger,
}

pub fn icon_button(
    ui: &mut egui::Ui,
    pal: &Palette,
    size: Vec2,
    icon: BtnIcon,
    label: &str,
    variant: BtnVariant,
    enabled: bool,
) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let is_solid = matches!(variant, BtnVariant::Primary | BtnVariant::Success);

    let bg = if !enabled {
        pal.input
    } else {
        match variant {
            BtnVariant::Primary => if resp.hovered() { pal.accent_hover } else { pal.accent },
            BtnVariant::Success => if resp.hovered() { pal.success_hover } else { pal.success },
            BtnVariant::Info => if resp.hovered() { pal.accent } else { pal.info_bg },
            BtnVariant::Danger => if resp.hovered() { pal.danger } else { pal.danger_bg },
        }
    };

    let border = if !enabled {
        Stroke::new(1.0_f32, pal.border)
    } else {
        match variant {
            BtnVariant::Primary | BtnVariant::Success => Stroke::NONE,
            BtnVariant::Info => Stroke::new(1.0_f32, if resp.hovered() { pal.accent } else { pal.info_border }),
            BtnVariant::Danger => Stroke::new(1.0_f32, if resp.hovered() { pal.danger } else { pal.danger_border }),
        }
    };

    let fg = if !enabled {
        pal.muted
    } else if is_solid
        || (variant == BtnVariant::Danger && resp.hovered())
        || (variant == BtnVariant::Info && resp.hovered())
    {
        Color32::WHITE
    } else if variant == BtnVariant::Danger {
        pal.danger
    } else {
        pal.info
    };

    ui.painter().rect(rect, Rounding::same(7.0), bg, border);

    let font = FontId::new(13.0, if is_solid { bold_family() } else { FontFamily::Proportional });
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let icon_w = 13.0_f32;
    let gap = 6.0_f32;
    let total_w = icon_w + gap + galley.size().x;
    let start_x = rect.center().x - total_w * 0.5;
    let ic = Pos2::new(start_x + icon_w * 0.5, rect.center().y);
    let st = Stroke::new(1.5_f32, fg);

    match icon {
        BtnIcon::Plus => {
            ui.painter().line_segment([ic + Vec2::new(-4.5, 0.0), ic + Vec2::new(4.5, 0.0)], st);
            ui.painter().line_segment([ic + Vec2::new(0.0, -4.5), ic + Vec2::new(0.0, 4.5)], st);
        }
        BtnIcon::Trash => {
            ui.painter().line_segment([ic + Vec2::new(-5.0, -3.5), ic + Vec2::new(5.0, -3.5)], st);
            ui.painter().line_segment([ic + Vec2::new(-2.0, -5.5), ic + Vec2::new(2.0, -5.5)], st);
            ui.painter().rect_stroke(Rect::from_center_size(ic + Vec2::new(0.0, 1.0), Vec2::new(7.5, 8.5)), Rounding::same(1.5), st);
        }
        BtnIcon::Check => {
            ui.painter().line_segment([ic + Vec2::new(-4.5, 0.5), ic + Vec2::new(-1.0, 4.0)], st);
            ui.painter().line_segment([ic + Vec2::new(-1.0, 4.0), ic + Vec2::new(5.0, -3.5)], st);
        }
        BtnIcon::Clear => {
            ui.painter().line_segment([ic + Vec2::new(-4.0, -4.0), ic + Vec2::new(4.0, 4.0)], st);
            ui.painter().line_segment([ic + Vec2::new(4.0, -4.0), ic + Vec2::new(-4.0, 4.0)], st);
        }
        BtnIcon::Sync => {
            ui.painter().line_segment([ic + Vec2::new(0.0, -4.5), ic + Vec2::new(0.0, 3.0)], st);
            ui.painter().line_segment([ic + Vec2::new(-3.5, 0.0), ic + Vec2::new(0.0, 3.5)], st);
            ui.painter().line_segment([ic + Vec2::new(3.5, 0.0), ic + Vec2::new(0.0, 3.5)], st);
            ui.painter().line_segment([ic + Vec2::new(-4.5, 5.0), ic + Vec2::new(4.5, 5.0)], st);
        }
        BtnIcon::Folder => {
            ui.painter().rect_stroke(Rect::from_center_size(ic + Vec2::new(0.0, 1.0), Vec2::new(10.0, 7.5)), Rounding::same(1.5), st);
            ui.painter().line_segment([ic + Vec2::new(-5.0, -3.0), ic + Vec2::new(-1.0, -3.0)], st);
        }
        BtnIcon::File => {
            ui.painter().rect_stroke(Rect::from_center_size(ic, Vec2::new(8.5, 10.5)), Rounding::same(1.5), st);
            ui.painter().line_segment([ic + Vec2::new(-2.0, -1.5), ic + Vec2::new(2.0, -1.5)], st);
            ui.painter().line_segment([ic + Vec2::new(-2.0, 1.5), ic + Vec2::new(2.0, 1.5)], st);
        }
        BtnIcon::Reset => {
            ui.painter().circle_stroke(ic, 4.5, st);
            ui.painter().line_segment([ic + Vec2::new(2.0, -4.5), ic + Vec2::new(5.0, -2.0)], st);
        }
    }

    ui.painter().galley(Pos2::new(start_x + icon_w + gap, rect.center().y - galley.size().y * 0.5), galley, fg);
    enabled && resp.clicked()
}

fn resolve_font_bytes(patterns: &[&str], fallback_paths: &[&str]) -> Option<Vec<u8>> {
    for pat in patterns {
        if let Ok(out) = Command::new("fc-match")
            .args(["-f", "%{file}", pat])
            .output()
        {
            if out.status.success() {
                let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if (path.ends_with(".ttf") || path.ends_with(".otf")) && !path.is_empty() {
                    if let Ok(bytes) = fs::read(&path) {
                        return Some(bytes);
                    }
                }
            }
        }
    }
    for path in fallback_paths {
        if let Ok(bytes) = fs::read(path) {
            return Some(bytes);
        }
    }
    None
}

pub fn configure_fonts_and_style(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    if let Some(bytes) = resolve_font_bytes(
        &[
            "Inter:weight=regular",
            "Adwaita Sans:weight=regular",
            "Cantarell:weight=regular",
            "IBM Plex Sans:weight=regular",
            "Noto Sans:weight=regular",
            "sans-serif:weight=regular",
        ],
        &[
            "/usr/share/fonts/inter/Inter-Regular.ttf",
            "/usr/share/fonts/TTF/Inter-Regular.ttf",
            "/usr/share/fonts/cantarell/Cantarell-Regular.otf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/TTF/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ],
    ) {
        fonts.font_data.insert("sys_sans".into(), FontData::from_owned(bytes));
        if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
            fam.insert(0, "sys_sans".into());
        }
    }

    let mut bold_list = Vec::new();
    if let Some(bytes) = resolve_font_bytes(
        &[
            "Inter:weight=bold",
            "Inter:weight=semibold",
            "Adwaita Sans:weight=bold",
            "Cantarell:weight=bold",
            "IBM Plex Sans:weight=bold",
            "Noto Sans:weight=bold",
            "sans-serif:weight=bold",
        ],
        &[
            "/usr/share/fonts/inter/Inter-SemiBold.ttf",
            "/usr/share/fonts/inter/Inter-Bold.ttf",
            "/usr/share/fonts/TTF/Inter-Bold.ttf",
            "/usr/share/fonts/cantarell/Cantarell-Bold.otf",
            "/usr/share/fonts/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/TTF/NotoSans-Bold.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        ],
    ) {
        fonts.font_data.insert("sys_bold_font".into(), FontData::from_owned(bytes));
        bold_list.push("sys_bold_font".into());
    }
    if let Some(prop) = fonts.families.get(&FontFamily::Proportional) {
        bold_list.extend(prop.clone());
    }
    fonts.families.insert(bold_family(), bold_list);

    if let Some(bytes) = resolve_font_bytes(
        &[
            "JetBrains Mono:weight=regular",
            "Fira Code:weight=regular",
            "Cascadia Code:weight=regular",
            "IBM Plex Mono:weight=regular",
            "Ubuntu Mono:weight=regular",
            "Noto Sans Mono:weight=regular",
            "monospace:weight=regular",
        ],
        &[
            "/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf",
            "/usr/share/fonts/jetbrains-mono/JetBrainsMono-Regular.ttf",
            "/usr/share/fonts/TTF/FiraCode-Regular.ttf",
            "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
            "/usr/share/fonts/TTF/NotoSansMono-Regular.ttf",
        ],
    ) {
        fonts.font_data.insert("sys_mono".into(), FontData::from_owned(bytes));
        if let Some(fam) = fonts.families.get_mut(&FontFamily::Monospace) {
            fam.insert(0, "sys_mono".into());
        }
    }

    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(TextStyle::Body, FontId::new(13.5, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Button, FontId::new(13.0, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Small, FontId::new(11.5, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Monospace, FontId::new(12.2, FontFamily::Monospace));
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    ctx.set_style(style);
}

pub fn card_frame(p: &Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(Rounding::same(12.0))
        .inner_margin(Margin::same(16.0))
}

pub fn sleek_checkbox(ui: &mut egui::Ui, pal: &Palette, checked: &mut bool, label: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
        if resp.clicked() {
            *checked = !*checked;
        }
        let fill = if *checked { pal.tab_sync } else { pal.input };
        let stroke = if *checked || resp.hovered() { pal.tab_sync } else { pal.border };
        ui.painter().rect(rect, Rounding::same(4.0), fill, Stroke::new(1.2_f32, stroke));
        if *checked {
            let c = rect.center();
            let check_stroke = Stroke::new(2.0_f32, Color32::WHITE);
            ui.painter().line_segment([c + Vec2::new(-4.0, 0.0), c + Vec2::new(-1.0, 3.5)], check_stroke);
            ui.painter().line_segment([c + Vec2::new(-1.0, 3.5), c + Vec2::new(4.5, -3.5)], check_stroke);
        }
        let lbl_resp = ui.add(egui::Label::new(egui::RichText::new(label).size(12.5).color(pal.text)).sense(Sense::click()));
        if lbl_resp.clicked() {
            *checked = !*checked;
        }
    });
}

pub fn paint_dashed_pill(painter: &egui::Painter, rect: Rect, color: Color32) {
    let r = rect.shrink(1.0);
    let rad = r.height() * 0.5;
    let stroke = Stroke::new(1.2_f32, color);
    let dash = 6.0_f32;
    let gap = 4.0_f32;

    let draw_line = |a: Pos2, b: Pos2| {
        let diff = b - a;
        let len = diff.length();
        if len <= 0.0 { return; }
        let dir = diff / len;
        let mut t = 0.0;
        while t < len {
            let end = (t + dash).min(len);
            painter.line_segment([a + dir * t, a + dir * end], stroke);
            t += dash + gap;
        }
    };

    let draw_arc = |center: Pos2, a_start: f32, a_end: f32| {
        let arc_len = rad * (a_end - a_start).abs();
        let mut s = 0.0;
        while s < arc_len {
            let e = (s + dash).min(arc_len);
            let t0 = a_start + (a_end - a_start) * (s / arc_len);
            let t1 = a_start + (a_end - a_start) * (e / arc_len);
            let tm = (t0 + t1) * 0.5;
            let p0 = Pos2::new(center.x + rad * t0.cos(), center.y + rad * t0.sin());
            let pm = Pos2::new(center.x + rad * tm.cos(), center.y + rad * tm.sin());
            let p1 = Pos2::new(center.x + rad * t1.cos(), center.y + rad * t1.sin());
            painter.line_segment([p0, pm], stroke);
            painter.line_segment([pm, p1], stroke);
            s += dash + gap;
        }
    };

    draw_line(Pos2::new(r.left() + rad, r.top()), Pos2::new(r.right() - rad, r.top()));
    draw_line(Pos2::new(r.right() - rad, r.bottom()), Pos2::new(r.left() + rad, r.bottom()));
    draw_arc(Pos2::new(r.right() - rad, r.center().y), -std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2);
    draw_arc(Pos2::new(r.left() + rad, r.center().y), std::f32::consts::FRAC_PI_2, std::f32::consts::PI * 1.5);
}

pub fn normalize_svg(svg_str: &str) -> String {
    let valid_ns = ["http://w3.org", "2000", "svg"].join("/");
    let fixed_ns = format!(r#"xmlns="{valid_ns}""#);
    svg_str.replace(r#"xmlns="http://w3.org""#, &fixed_ns)
}

pub fn render_best_icon_rgba(_svg_str: &str, size: u32) -> (Vec<u8>, u32, u32) {
    use resvg::tiny_skia::*;
    let mut pm = Pixmap::new(size, size).unwrap();
    let sc = size as f32 / 128.0;
    let tf = Transform::from_scale(sc, sc);

    let rrect = |x: f32, y: f32, w: f32, h: f32, r: f32| {
        let mut pb = PathBuilder::new();
        pb.move_to(x + r, y);
        pb.line_to(x + w - r, y);
        pb.quad_to(x + w, y, x + w, y + r);
        pb.line_to(x + w, y + h - r);
        pb.quad_to(x + w, y + h, x + w - r, y + h);
        pb.line_to(x + r, y + h);
        pb.quad_to(x, y + h, x, y + h - r);
        pb.line_to(x, y + r);
        pb.quad_to(x, y, x + r, y);
        pb.close();
        pb.finish().unwrap()
    };

    let screen = rrect(6.0, 20.0, 116.0, 84.0, 6.0);
    let bg_grad = LinearGradient::new(
        Point::from_xy(6.0, 20.0),
        Point::from_xy(122.0, 104.0),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(14, 165, 233, 255)),
            GradientStop::new(0.55, Color::from_rgba8(2, 132, 199, 255)),
            GradientStop::new(1.0, Color::from_rgba8(30, 58, 138, 255)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap();
    let mut paint = Paint { shader: bg_grad, anti_alias: true, ..Default::default() };
    pm.fill_path(&screen, &paint, FillRule::Winding, tf, None);
    paint.shader = Shader::SolidColor(Color::from_rgba8(17, 24, 39, 255));
    pm.stroke_path(&screen, &paint, &Stroke { width: 3.5, ..Default::default() }, tf, None);

    let wheel_colors = [
        (236, 72, 153), (239, 68, 68), (249, 115, 22), (234, 179, 8),
        (132, 204, 22), (16, 185, 129), (6, 182, 212), (37, 99, 235), (99, 102, 241),
    ];
    let segs = wheel_colors.len();
    for (i, (r, g, b)) in wheel_colors.iter().enumerate() {
        let a0 = (i as f32 / segs as f32) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let a1 = ((i + 1) as f32 / segs as f32) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2 + 0.04;
        let mut pb = PathBuilder::new();
        pb.move_to(64.0 + 27.0 * a0.cos(), 62.0 + 27.0 * a0.sin());
        for s in 1..=8 {
            let a = a0 + (a1 - a0) * (s as f32 / 8.0);
            pb.line_to(64.0 + 27.0 * a.cos(), 62.0 + 27.0 * a.sin());
        }
        if let Some(arc) = pb.finish() {
            paint.shader = Shader::SolidColor(Color::from_rgba8(*r, *g, *b, 255));
            pm.stroke_path(&arc, &paint, &Stroke { width: 14.0, ..Default::default() }, tf, None);
        }
    }

    let panel = rrect(12.0, 25.0, 33.0, 74.0, 2.0);
    paint.shader = Shader::SolidColor(Color::from_rgba8(30, 32, 36, 255));
    pm.fill_path(&panel, &paint, FillRule::Winding, tf, None);
    let hdr = rrect(12.0, 25.0, 33.0, 6.0, 1.0);
    paint.shader = Shader::SolidColor(Color::from_rgba8(59, 89, 152, 255));
    pm.fill_path(&hdr, &paint, FillRule::Winding, tf, None);
    for (y, w, col) in [
        (36.0, 18.0, (96, 165, 250, 220)),
        (42.0, 24.0, (100, 116, 139, 160)),
        (48.0, 21.0, (52, 211, 153, 220)),
        (54.0, 25.0, (100, 116, 139, 160)),
        (60.0, 16.0, (244, 114, 182, 220)),
    ] {
        let line = rrect(16.0, y, w, 2.5, 1.0);
        paint.shader = Shader::SolidColor(Color::from_rgba8(col.0, col.1, col.2, col.3));
        pm.fill_path(&line, &paint, FillRule::Winding, tf, None);
    }

    let badge = PathBuilder::from_circle(98.0, 92.0, 24.0).unwrap();
    paint.shader = Shader::SolidColor(Color::from_rgba8(17, 22, 34, 255));
    pm.fill_path(&badge, &paint, FillRule::Winding, tf, None);
    paint.shader = Shader::SolidColor(Color::from_rgba8(56, 189, 248, 255));
    pm.stroke_path(&badge, &paint, &Stroke { width: 2.5, ..Default::default() }, tf, None);

    let body = PathBuilder::from_oval(Rect::from_xywh(86.5, 80.5, 23.0, 29.0).unwrap()).unwrap();
    paint.shader = Shader::SolidColor(Color::from_rgba8(30, 41, 59, 255));
    pm.fill_path(&body, &paint, FillRule::Winding, tf, None);
    let belly = PathBuilder::from_oval(Rect::from_xywh(90.5, 87.5, 15.0, 20.0).unwrap()).unwrap();
    paint.shader = Shader::SolidColor(Color::from_rgba8(248, 250, 252, 255));
    pm.fill_path(&belly, &paint, FillRule::Winding, tf, None);

    for ex in [94.5, 101.5] {
        let eye = PathBuilder::from_circle(ex, 85.5, 2.1).unwrap();
        paint.shader = Shader::SolidColor(Color::from_rgba8(255, 255, 255, 255));
        pm.fill_path(&eye, &paint, FillRule::Winding, tf, None);
        let pupil = PathBuilder::from_circle(ex, 85.5, 1.0).unwrap();
        paint.shader = Shader::SolidColor(Color::from_rgba8(15, 23, 42, 255));
        pm.fill_path(&pupil, &paint, FillRule::Winding, tf, None);
    }
    let mut beak = PathBuilder::new();
    beak.move_to(94.5, 89.0);
    beak.line_to(101.5, 89.0);
    beak.line_to(98.0, 92.5);
    beak.close();
    paint.shader = Shader::SolidColor(Color::from_rgba8(245, 158, 11, 255));
    pm.fill_path(&beak.finish().unwrap(), &paint, FillRule::Winding, tf, None);
    for fx in [88.3, 99.3] {
        let foot = PathBuilder::from_oval(Rect::from_xywh(fx, 106.5, 8.4, 4.0).unwrap()).unwrap();
        pm.fill_path(&foot, &paint, FillRule::Winding, tf, None);
    }

    (pm.take(), size, size)
}

pub fn render_best_icon_png(svg_str: &str, size: u32) -> Option<Vec<u8>> {
    let (rgba, w, h) = render_best_icon_rgba(svg_str, size);
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
    pixmap.data_mut().copy_from_slice(&rgba);
    pixmap.encode_png().ok()
}

pub fn load_best_icon_texture(ctx: &egui::Context, svg_str: &str, size: u32) -> egui::TextureHandle {
    let (rgba, w, h) = render_best_icon_rgba(svg_str, size);
    let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    ctx.load_texture("shadesync_app_icon", img, egui::TextureOptions::LINEAR)
}

pub fn apply_visuals(ctx: &egui::Context, mode: ThemeMode) {
    let dark = match mode {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::Auto => Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "color-scheme"])
            .output()
            .map(|o| !String::from_utf8_lossy(&o.stdout).contains("prefer-light"))
            .unwrap_or(true),
    };
    let p = Palette::from_dark(dark);
    let mut visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    visuals.window_fill = Color32::TRANSPARENT;
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    visuals.extreme_bg_color = p.input;
    visuals.faint_bg_color = p.surface;
    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.inactive.bg_fill = p.input;
    visuals.widgets.inactive.weak_bg_fill = p.input;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.inactive.rounding = Rounding::same(7.0);
    visuals.widgets.hovered.bg_fill = p.hover;
    visuals.widgets.hovered.weak_bg_fill = p.hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.hovered.rounding = Rounding::same(7.0);
    visuals.widgets.active.bg_fill = p.hover;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.active.rounding = Rounding::same(7.0);
    visuals.selection.bg_fill = p.accent;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    ctx.set_visuals(visuals);
}
