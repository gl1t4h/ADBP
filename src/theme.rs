//! Visual language for ADBP: deep navy surfaces, mint-green accent, crisp line icons.
#![allow(dead_code)]

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Painter,
    Pos2, Rect, Stroke, StrokeKind, pos2, vec2,
};
use std::sync::Arc;

// ---------- palette ----------
pub const BG: Color32 = Color32::from_rgb(9, 14, 24);
pub const BG_DEEP: Color32 = Color32::from_rgb(7, 11, 19);
pub const SIDEBAR: Color32 = Color32::from_rgb(12, 18, 31);
pub const HEADER: Color32 = Color32::from_rgb(11, 17, 29);
pub const SURFACE: Color32 = Color32::from_rgb(16, 25, 42);
pub const CARD: Color32 = Color32::from_rgb(16, 25, 42);
pub const CARD_HOVER: Color32 = Color32::from_rgb(21, 33, 54);
pub const INPUT_BG: Color32 = Color32::from_rgb(9, 15, 27);
pub const CONSOLE_BG: Color32 = Color32::from_rgb(6, 10, 18);
pub const BORDER: Color32 = Color32::from_rgb(33, 48, 73);
pub const BORDER_SOFT: Color32 = Color32::from_rgb(24, 36, 57);
pub const BORDER_BRIGHT: Color32 = Color32::from_rgb(48, 69, 103);

pub const TEXT: Color32 = Color32::from_rgb(232, 239, 250);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(186, 200, 222);
pub const MUTED: Color32 = Color32::from_rgb(137, 155, 184);
pub const DIM: Color32 = Color32::from_rgb(92, 110, 141);

pub const ACCENT: Color32 = Color32::from_rgb(61, 220, 132);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(96, 235, 157);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(22, 84, 58);
pub const ACCENT_INK: Color32 = Color32::from_rgb(5, 28, 18);
pub const SKY: Color32 = Color32::from_rgb(92, 180, 255);
pub const SKY_DIM: Color32 = Color32::from_rgb(26, 54, 86);
pub const AMBER: Color32 = Color32::from_rgb(246, 185, 76);
pub const AMBER_DIM: Color32 = Color32::from_rgb(74, 54, 20);
pub const RED: Color32 = Color32::from_rgb(250, 113, 113);
pub const RED_DIM: Color32 = Color32::from_rgb(83, 31, 38);
pub const PURPLE: Color32 = Color32::from_rgb(174, 148, 255);
pub const PURPLE_DIM: Color32 = Color32::from_rgb(47, 40, 82);

pub const RADIUS_SM: u8 = 7;
pub const RADIUS_MD: u8 = 10;
pub const RADIUS_LG: u8 = 14;
pub const RADIUS_XL: u8 = 18;

pub fn semibold_family() -> FontFamily {
    FontFamily::Name("ADBP SemiBold".into())
}

pub fn font_semibold(size: f32) -> FontId {
    FontId::new(size, semibold_family())
}

pub fn font_mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn font_ui(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

/// Load prettier system fonts when they exist, with egui's built-in fonts as fallback.
pub fn configure(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    #[cfg(target_os = "windows")]
    {
        add_font(&mut fonts, "segoe-ui", &["C:/Windows/Fonts/segoeui.ttf", "C:/Windows/Fonts/segoeui.ttf"]);
        add_font(&mut fonts, "segoe-semibold", &["C:/Windows/Fonts/seguisb.ttf", "C:/Windows/Fonts/seguisb.ttf"]);
        add_font(&mut fonts, "segoe-symbol", &["C:/Windows/Fonts/seguisym.ttf"]);
        add_font(&mut fonts, "consolas", &["C:/Windows/Fonts/consola.ttf"]);
    }
    #[cfg(target_os = "macos")]
    {
        add_font(&mut fonts, "sf", &["/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/Helvetica.ttc"]);
        add_font(&mut fonts, "menlo", &["/System/Library/Fonts/Menlo.ttc"]);
    }
    #[cfg(target_os = "linux")]
    {
        add_font(&mut fonts, "inter", &[
            "/usr/share/fonts/truetype/inter/Inter-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ]);
        add_font(&mut fonts, "inter-semibold", &[
            "/usr/share/fonts/truetype/inter/Inter-SemiBold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        ]);
        add_font(&mut fonts, "mono", &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        ]);
    }

    let proportional = fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default();
    if fonts.font_data.contains_key("segoe-ui") || fonts.font_data.contains_key("inter") {
        let ui_font = if fonts.font_data.contains_key("segoe-ui") { "segoe-ui" } else { "inter" };
        proportional.insert(0, ui_font.to_owned());
    }
    for symbol in ["segoe-symbol"] {
        if fonts.font_data.contains_key(symbol) {
            proportional.push(symbol.to_owned());
        }
    }

    let monospace = fonts.families.entry(FontFamily::Monospace).or_default();
    for mono in ["consolas", "menlo", "mono"] {
        if fonts.font_data.contains_key(mono) {
            monospace.insert(0, mono.to_owned());
        }
    }

    let mut semibold = Vec::new();
    for name in ["segoe-semibold", "inter-semibold", "segoe-ui", "inter"] {
        if fonts.font_data.contains_key(name) {
            semibold.push(name.to_owned());
            if name.contains("semibold") {
                break;
            }
        }
    }
    semibold.extend(fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
    semibold.dedup();
    fonts.families.insert(semibold_family(), semibold);

    ctx.set_fonts(fonts);
    install_style(ctx);
}

fn add_font(fonts: &mut FontDefinitions, key: &str, candidates: &[&str]) {
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(key.to_owned(), Arc::new(FontData::from_owned(bytes)));
            return;
        }
    }
}

pub fn install_style(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Dark);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = SURFACE;
    style.visuals.faint_bg_color = SURFACE;
    style.visuals.extreme_bg_color = INPUT_BG;
    style.visuals.window_stroke = Stroke::new(1.0, BORDER);
    style.visuals.window_corner_radius = CornerRadius::same(RADIUS_LG);
    style.visuals.menu_corner_radius = CornerRadius::same(RADIUS_MD);
    style.visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(61, 220, 132, 72);
    style.visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    style.visuals.hyperlink_color = ACCENT;
    style.visuals.warn_fg_color = AMBER;

    let w = &mut style.visuals.widgets;
    w.noninteractive.bg_fill = SURFACE;
    w.noninteractive.weak_bg_fill = SURFACE;
    w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SOFT);
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_SOFT);
    w.noninteractive.corner_radius = CornerRadius::same(RADIUS_SM);

    w.inactive.bg_fill = Color32::from_rgb(20, 31, 51);
    w.inactive.weak_bg_fill = Color32::from_rgb(20, 31, 51);
    w.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    w.inactive.fg_stroke = Stroke::new(1.0, TEXT_SOFT);
    w.inactive.corner_radius = CornerRadius::same(RADIUS_SM);

    w.hovered.bg_fill = Color32::from_rgb(28, 43, 68);
    w.hovered.weak_bg_fill = Color32::from_rgb(28, 43, 68);
    w.hovered.bg_stroke = Stroke::new(1.0, BORDER_BRIGHT);
    w.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    w.hovered.corner_radius = CornerRadius::same(RADIUS_SM);

    w.active.bg_fill = Color32::from_rgb(34, 52, 82);
    w.active.weak_bg_fill = Color32::from_rgb(34, 52, 82);
    w.active.bg_stroke = Stroke::new(1.0, ACCENT);
    w.active.fg_stroke = Stroke::new(1.0, TEXT);
    w.active.corner_radius = CornerRadius::same(RADIUS_SM);

    w.open.bg_fill = Color32::from_rgb(24, 38, 61);
    w.open.weak_bg_fill = Color32::from_rgb(24, 38, 61);
    w.open.bg_stroke = Stroke::new(1.0, BORDER_BRIGHT);
    w.open.fg_stroke = Stroke::new(1.0, TEXT);
    w.open.corner_radius = CornerRadius::same(RADIUS_SM);

    style.spacing.item_spacing = vec2(10.0, 8.0);
    style.spacing.button_padding = vec2(12.0, 6.0);
    style.spacing.interact_size = vec2(32.0, 30.0);
    style.spacing.combo_width = 160.0;
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.floating = true;
    style.text_styles.insert(egui::TextStyle::Body, font_ui(14.0));
    style.text_styles.insert(egui::TextStyle::Button, font_ui(13.5));
    style.text_styles.insert(egui::TextStyle::Small, font_ui(11.5));
    style.text_styles.insert(
        egui::TextStyle::Heading,
        FontId::new(24.0, semibold_family()),
    );
    style.text_styles.insert(egui::TextStyle::Monospace, font_mono(12.5));
    ctx.set_style_of(egui::Theme::Dark, style);
}

// ---------- reusable frame helpers ----------

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER_SOFT))
        .corner_radius(CornerRadius::same(RADIUS_LG))
        .inner_margin(Margin::same(16))
}

pub fn panel_frame(fill: Color32, margin: Margin) -> egui::Frame {
    egui::Frame::new().fill(fill).inner_margin(margin)
}

pub fn input_frame(focused: bool) -> egui::Frame {
    egui::Frame::new()
        .fill(INPUT_BG)
        .stroke(Stroke::new(
            1.0,
            if focused { ACCENT } else { BORDER },
        ))
        .corner_radius(CornerRadius::same(RADIUS_SM))
        .inner_margin(Margin::symmetric(9, 5))
}

/// Draw a rounded tag/pill. Returns its rect.
pub fn pill(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        font_semibold(10.5),
        fg,
    );
    let size = vec2(galley.size().x + 16.0, 21.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, fg);
    response
}

pub fn dot(ui: &mut egui::Ui, color: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), size / 2.0, color);
}

// ---------- line icons ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IconKind {
    Home,
    Star,
    Device,
    Network,
    Download,
    Box,
    Key,
    Folder,
    Terminal,
    Activity,
    Display,
    Power,
    Pulse,
    Shield,
    Robot,
    Lab,
    Search,
    Settings,
    Refresh,
    Play,
    Stop,
    Copy,
    Trash,
    Check,
    ChevronDown,
    ChevronRight,
    Wifi,
    Link,
    Plus,
    FolderOpen,
}

pub fn paint_icon(ui: &mut egui::Ui, kind: IconKind, size: f32, color: Color32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    paint_icon_at(ui.painter(), rect.center(), size, kind, color);
    response
}

pub fn paint_icon_at(painter: &Painter, center: Pos2, size: f32, kind: IconKind, color: Color32) {
    let s = size * 0.5;
    let stroke = Stroke::new((size * 0.085).clamp(1.3, 2.2), color);
    let r = |x: f32, y: f32| pos2(center.x + x * s, center.y + y * s);

    match kind {
        IconKind::Home => {
            painter.line_segment([r(-0.85, -0.05), r(0.0, -0.8)], stroke);
            painter.line_segment([r(0.0, -0.8), r(0.85, -0.05)], stroke);
            painter.line_segment([r(-0.62, -0.15), r(-0.62, 0.75)], stroke);
            painter.line_segment([r(0.62, -0.15), r(0.62, 0.75)], stroke);
            painter.line_segment([r(-0.62, 0.75), r(0.62, 0.75)], stroke);
            painter.line_segment([r(-0.18, 0.75), r(-0.18, 0.2)], stroke);
            painter.line_segment([r(-0.18, 0.2), r(0.18, 0.2)], stroke);
            painter.line_segment([r(0.18, 0.2), r(0.18, 0.75)], stroke);
        }
        IconKind::Star => {
            let pts = star_points(center, s * 0.95, s * 0.42, 5);
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        IconKind::Device => {
            let rect = Rect::from_min_max(r(-0.48, -0.88), r(0.48, 0.88));
            painter.rect_stroke(rect, CornerRadius::same(4), stroke, StrokeKind::Inside);
            painter.line_segment([r(-0.18, 0.62), r(0.18, 0.62)], stroke);
            painter.line_segment([r(-0.12, -0.66), r(0.12, -0.66)], stroke);
        }
        IconKind::Network | IconKind::Wifi => {
            for radius in [0.32_f32, 0.66, 1.0] {
                let n = 20;
                let mut last: Option<Pos2> = None;
                for i in 0..=n {
                    let a = (-135.0 + 90.0 * i as f32 / n as f32).to_radians();
                    let p = pos2(center.x + a.cos() * radius * s, center.y + 0.45 * s + a.sin() * radius * s);
                    if let Some(prev) = last {
                        painter.line_segment([prev, p], stroke);
                    }
                    last = Some(p);
                }
            }
            painter.circle_filled(r(0.0, 0.55), size * 0.09, color);
        }
        IconKind::Download => {
            painter.line_segment([r(0.0, -0.8), r(0.0, 0.3)], stroke);
            painter.line_segment([r(-0.38, -0.05), r(0.0, 0.32)], stroke);
            painter.line_segment([r(0.38, -0.05), r(0.0, 0.32)], stroke);
            painter.line_segment([r(-0.72, 0.65), r(0.72, 0.65)], stroke);
            painter.line_segment([r(0.72, 0.65), r(0.72, 0.28)], stroke);
            painter.line_segment([r(-0.72, 0.65), r(-0.72, 0.28)], stroke);
        }
        IconKind::Box => {
            painter.rect_stroke(
                Rect::from_min_max(r(-0.72, -0.55), r(0.72, 0.8)),
                CornerRadius::same(3),
                stroke,
                StrokeKind::Inside,
            );
            painter.line_segment([r(-0.72, -0.18), r(0.72, -0.18)], stroke);
            painter.line_segment([r(-0.26, -0.55), r(-0.26, -0.18)], stroke);
            painter.line_segment([r(0.26, -0.55), r(0.26, -0.18)], stroke);
            painter.line_segment([r(-0.72, 0.18), r(-0.92, 0.02)], stroke);
            painter.line_segment([r(0.72, 0.18), r(0.92, 0.02)], stroke);
        }
        IconKind::Key => {
            painter.circle_stroke(r(-0.38, -0.28), s * 0.34, stroke);
            painter.line_segment([r(-0.14, -0.04), r(0.78, 0.82)], stroke);
            painter.line_segment([r(0.42, 0.46), r(0.62, 0.26)], stroke);
            painter.line_segment([r(0.62, 0.66), r(0.82, 0.46)], stroke);
        }
        IconKind::Folder | IconKind::FolderOpen => {
            let pts = vec![
                r(-0.86, -0.58),
                r(-0.22, -0.58),
                r(-0.06, -0.36),
                r(0.86, -0.36),
                r(0.86, 0.68),
                r(-0.86, 0.68),
            ];
            painter.add(egui::Shape::closed_line(pts, stroke));
        }
        IconKind::Terminal => {
            painter.rect_stroke(
                Rect::from_min_max(r(-0.9, -0.72), r(0.9, 0.72)),
                CornerRadius::same(4),
                stroke,
                StrokeKind::Inside,
            );
            painter.line_segment([r(-0.5, -0.22), r(-0.14, 0.1)], stroke);
            painter.line_segment([r(-0.5, 0.42), r(-0.14, 0.1)], stroke);
            painter.line_segment([r(0.12, 0.4), r(0.55, 0.4)], stroke);
        }
        IconKind::Activity => {
            painter.circle_stroke(center, s * 0.86, stroke);
            let tri = vec![r(-0.22, -0.42), r(0.48, 0.0), r(-0.22, 0.42)];
            painter.add(egui::Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        IconKind::Display => {
            painter.rect_stroke(
                Rect::from_min_max(r(-0.88, -0.72), r(0.88, 0.46)),
                CornerRadius::same(4),
                stroke,
                StrokeKind::Inside,
            );
            painter.line_segment([r(0.0, 0.46), r(0.0, 0.8)], stroke);
            painter.line_segment([r(-0.42, 0.82), r(0.42, 0.82)], stroke);
        }
        IconKind::Power => {
            painter.circle_stroke(center, s * 0.8, stroke);
            painter.rect_filled(Rect::from_min_max(r(-0.2, -1.02), r(0.2, -0.05)), CornerRadius::same(1), color);
            painter.line_segment([r(0.0, -0.78), r(0.0, -0.05)], Stroke::new(stroke.width + 0.6, color));
        }
        IconKind::Pulse => {
            let pts = vec![
                r(-0.92, 0.08),
                r(-0.5, 0.08),
                r(-0.24, -0.56),
                r(0.1, 0.62),
                r(0.32, -0.12),
                r(0.5, 0.08),
                r(0.92, 0.08),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        IconKind::Shield => {
            let pts = vec![
                r(0.0, -0.86),
                r(0.74, -0.56),
                r(0.68, 0.18),
                r(0.36, 0.62),
                r(0.0, 0.86),
                r(-0.36, 0.62),
                r(-0.68, 0.18),
                r(-0.74, -0.56),
            ];
            painter.add(egui::Shape::closed_line(pts, stroke));
            painter.line_segment([r(-0.28, 0.02), r(-0.04, 0.26)], stroke);
            painter.line_segment([r(-0.04, 0.26), r(0.36, -0.22)], stroke);
        }
        IconKind::Robot => {
            painter.rect_stroke(
                Rect::from_min_max(r(-0.64, -0.42), r(0.64, 0.5)),
                CornerRadius::same(5),
                stroke,
                StrokeKind::Inside,
            );
            painter.line_segment([r(0.0, -0.42), r(0.0, -0.78)], stroke);
            painter.circle_filled(r(0.0, -0.82), size * 0.08, color);
            painter.circle_filled(r(-0.25, 0.02), size * 0.075, color);
            painter.circle_filled(r(0.25, 0.02), size * 0.075, color);
            painter.line_segment([r(-0.22, 0.3), r(0.22, 0.3)], stroke);
            painter.line_segment([r(-0.64, -0.05), r(-0.9, -0.05)], stroke);
            painter.line_segment([r(0.64, -0.05), r(0.9, -0.05)], stroke);
        }
        IconKind::Lab => {
            painter.line_segment([r(-0.3, -0.82), r(0.3, -0.82)], stroke);
            painter.line_segment([r(-0.16, -0.82), r(-0.16, -0.26)], stroke);
            painter.line_segment([r(0.16, -0.82), r(0.16, -0.26)], stroke);
            painter.line_segment([r(-0.16, -0.26), r(-0.76, 0.66)], stroke);
            painter.line_segment([r(0.16, -0.26), r(0.76, 0.66)], stroke);
            painter.line_segment([r(-0.76, 0.66), r(0.76, 0.66)], stroke);
            painter.line_segment([r(-0.46, 0.28), r(0.46, 0.28)], stroke);
        }
        IconKind::Search => {
            painter.circle_stroke(r(-0.16, -0.16), s * 0.56, stroke);
            painter.line_segment([r(0.26, 0.26), r(0.8, 0.8)], stroke);
        }
        IconKind::Settings => {
            painter.circle_stroke(center, s * 0.34, stroke);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let p1 = pos2(center.x + a.cos() * s * 0.6, center.y + a.sin() * s * 0.6);
                let p2 = pos2(center.x + a.cos() * s * 0.94, center.y + a.sin() * s * 0.94);
                painter.line_segment([p1, p2], Stroke::new(stroke.width * 1.3, color));
            }
        }
        IconKind::Refresh => {
            let radius = s * 0.68;
            let n = 24;
            let start = -60.0_f32.to_radians();
            let end = 235.0_f32.to_radians();
            let mut prev = None;
            for i in 0..=n {
                let a = start + (end - start) * i as f32 / n as f32;
                let p = pos2(center.x + a.cos() * radius, center.y + a.sin() * radius);
                if let Some(q) = prev {
                    painter.line_segment([q, p], stroke);
                }
                prev = Some(p);
            }
            let tip = pos2(center.x + end.cos() * radius, center.y + end.sin() * radius);
            painter.line_segment([tip, tip + vec2(-s * 0.42, -s * 0.04)], stroke);
            painter.line_segment([tip, tip + vec2(s * 0.04, -s * 0.44)], stroke);
        }
        IconKind::Play => {
            let tri = vec![r(-0.4, -0.62), r(0.66, 0.0), r(-0.4, 0.62)];
            painter.add(egui::Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        IconKind::Stop => {
            painter.rect_filled(
                Rect::from_min_max(r(-0.55, -0.55), r(0.55, 0.55)),
                CornerRadius::same(2),
                color,
            );
        }
        IconKind::Copy => {
            painter.rect_stroke(
                Rect::from_min_max(r(-0.68, -0.42), r(0.36, 0.82)),
                CornerRadius::same(3),
                stroke,
                StrokeKind::Inside,
            );
            painter.line_segment([r(-0.32, -0.42), r(-0.32, -0.8)], stroke);
            painter.line_segment([r(-0.32, -0.8), r(0.66, -0.8)], stroke);
            painter.line_segment([r(0.66, -0.8), r(0.66, 0.42)], stroke);
            painter.line_segment([r(0.66, 0.42), r(0.36, 0.42)], stroke);
        }
        IconKind::Trash => {
            painter.line_segment([r(-0.76, -0.52), r(0.76, -0.52)], stroke);
            painter.line_segment([r(-0.28, -0.52), r(-0.22, -0.82)], stroke);
            painter.line_segment([r(0.28, -0.52), r(0.22, -0.82)], stroke);
            painter.line_segment([r(-0.22, -0.82), r(0.22, -0.82)], stroke);
            painter.line_segment([r(-0.56, -0.52), r(-0.46, 0.82)], stroke);
            painter.line_segment([r(0.56, -0.52), r(0.46, 0.82)], stroke);
            painter.line_segment([r(-0.46, 0.82), r(0.46, 0.82)], stroke);
            painter.line_segment([r(-0.16, -0.2), r(-0.12, 0.48)], stroke);
            painter.line_segment([r(0.16, -0.2), r(0.12, 0.48)], stroke);
        }
        IconKind::Check => {
            painter.line_segment([r(-0.66, 0.02), r(-0.18, 0.5)], Stroke::new(stroke.width * 1.25, color));
            painter.line_segment([r(-0.18, 0.5), r(0.7, -0.46)], Stroke::new(stroke.width * 1.25, color));
        }
        IconKind::ChevronDown => {
            painter.line_segment([r(-0.55, -0.24), r(0.0, 0.32)], stroke);
            painter.line_segment([r(0.55, -0.24), r(0.0, 0.32)], stroke);
        }
        IconKind::ChevronRight => {
            painter.line_segment([r(-0.24, -0.55), r(0.32, 0.0)], stroke);
            painter.line_segment([r(-0.24, 0.55), r(0.32, 0.0)], stroke);
        }
        IconKind::Link => {
            painter.circle_stroke(r(-0.38, 0.0), s * 0.32, stroke);
            painter.circle_stroke(r(0.38, 0.0), s * 0.32, stroke);
            painter.line_segment([r(-0.06, 0.0), r(0.06, 0.0)], stroke);
        }
        IconKind::Plus => {
            painter.line_segment([r(-0.65, 0.0), r(0.65, 0.0)], stroke);
            painter.line_segment([r(0.0, -0.65), r(0.0, 0.65)], stroke);
        }
    }
}

fn star_points(center: Pos2, outer: f32, inner: f32, points: usize) -> Vec<Pos2> {
    let mut out = Vec::with_capacity(points * 2);
    for i in 0..points * 2 {
        let radius = if i % 2 == 0 { outer } else { inner };
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / points as f32;
        out.push(pos2(center.x + a.cos() * radius, center.y + a.sin() * radius));
    }
    out
}

/// App window icon: dark rounded tile with a green terminal prompt.
pub fn app_icon() -> egui::IconData {
    const S: usize = 64;
    let mut rgba = vec![0u8; S * S * 4];
    let mut plot = |x: i32, y: i32, color: Color32, alpha: u8| {
        if x >= 0 && y >= 0 && (x as usize) < S && (y as usize) < S {
            let idx = (y as usize * S + x as usize) * 4;
            rgba[idx] = color.r();
            rgba[idx + 1] = color.g();
            rgba[idx + 2] = color.b();
            rgba[idx + 3] = alpha;
        }
    };

    let mint = ACCENT;
    let radius = 14.0_f32;
    for y in 0..S as i32 {
        for x in 0..S as i32 {
            let cx = (x as f32 + 0.5).clamp(radius, S as f32 - radius);
            let cy = (y as f32 + 0.5).clamp(radius, S as f32 - radius);
            let dist = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            if dist <= radius {
                // subtle vertical gradient
                let t = y as f32 / S as f32;
                let col = Color32::from_rgb(
                    (11.0 + 6.0 * t) as u8,
                    (20.0 + 12.0 * t) as u8,
                    (34.0 + 14.0 * t) as u8,
                );
                plot(x, y, col, 255);
                if (radius - dist) < 1.6 {
                    plot(x, y, Color32::from_rgb(48, 220, 140), 255);
                }
            }
        }
    }
    // Prompt ">" glyph.
    let gt: &[&str] = &[
        "1100000",
        "0110000",
        "0011000",
        "0001100",
        "0000110",
        "0001100",
        "0011000",
        "0110000",
        "1100000",
    ];
    for (row, line) in gt.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == '1' {
                for dy in 0..3 {
                    for dx in 0..3 {
                        plot(17 + col as i32 * 3 + dx, 17 + row as i32 * 3 + dy, mint, 255);
                    }
                }
            }
        }
    }
    // Underscore cursor.
    for y in 42..49 {
        for x in 38..53 {
            plot(x, y, Color32::from_rgb(92, 190, 255), 255);
        }
    }

    egui::IconData {
        rgba,
        width: S as u32,
        height: S as u32,
    }
}
