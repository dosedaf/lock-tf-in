use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, Response, RichText,
    Sense, Stroke, Ui, Vec2,
};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SkinId {
    Classic,
    T3,
}

impl SkinId {
    pub fn as_str(self) -> &'static str {
        match self {
            SkinId::Classic => "classic",
            SkinId::T3 => "t3",
        }
    }

    pub fn from_setting(s: &str) -> Self {
        match s {
            "t3" => SkinId::T3,
            _ => SkinId::Classic,
        }
    }
}

/// Every colour used by the UI. Classic holds the 1998 palette; t3 holds the
/// flat dark palette from issue #2.
#[derive(Clone, Copy)]
pub struct Palette {
    pub gold: Color32,
    pub bright: Color32,
    pub muted: Color32,
    pub dim: Color32,
    pub faint: Color32,
    pub red: Color32,
    pub red_hot: Color32,
    pub line_soft: Color32,
    pub field: Color32,
    pub bevel_hi: Color32,
    pub bevel_lo: Color32,
    pub hover_bg: Color32,
    pub active_bg: Color32,
    pub primary_btn: Color32,
    pub secondary_btn: Color32,
    pub selection_bg: Color32,
    pub row_hover: Color32,
    pub row_drag: Color32,
    pub menu_hover: Color32,
    pub title_bar: Color32,
    pub panel_overlay: Color32,
    pub panel_border: Color32,
    pub plate_bg: Color32,
    pub plate_shadow: Color32,
    pub cell_future_bg: Color32,
    pub cell_future_stroke: Color32,
    pub cell_zero_bg: Color32,
    pub cell_stroke: Color32,
    pub heat_levels: [Color32; 4],
    pub bar_zero: Color32,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const fn premul(v: u8, a: u8) -> u8 {
    ((v as u16 * a as u16 + 127) / 255) as u8
}

const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(premul(r, a), premul(g, a), premul(b, a), a)
}

const CLASSIC_PALETTE: Palette = Palette {
    gold: rgb(0xd8, 0xa2, 0x48),
    bright: rgb(0xf0, 0xd0, 0xa0),
    muted: rgb(0xa8, 0x78, 0x30),
    dim: rgb(0x8a, 0x62, 0x28),
    faint: rgb(0x8a, 0x5a, 0x10),
    red: rgb(0xbb, 0x00, 0x00),
    red_hot: rgb(0xff, 0x00, 0x00),
    line_soft: rgb(0x3a, 0x24, 0x00),
    field: rgb(0x1a, 0x0e, 0x00),
    bevel_hi: rgb(0x6a, 0x4a, 0x10),
    bevel_lo: rgb(0x00, 0x00, 0x00),
    hover_bg: rgb(0x33, 0x20, 0x0a),
    active_bg: rgb(0x40, 0x28, 0x10),
    primary_btn: rgb(0x33, 0x20, 0x0b),
    secondary_btn: rgb(0x26, 0x17, 0x06),
    selection_bg: rgb(0x4a, 0x10, 0x08),
    row_hover: rgba(215, 160, 90, 8),
    row_drag: rgba(215, 160, 75, 12),
    menu_hover: rgba(215, 160, 90, 10),
    title_bar: rgba(0, 0, 0, 64),
    panel_overlay: rgba(16, 10, 3, 105),
    panel_border: rgb(0xa8, 0x78, 0x30),
    plate_bg: rgba(8, 5, 1, 110),
    plate_shadow: rgba(0, 0, 0, 90),
    cell_future_bg: rgba(19, 11, 3, 80),
    cell_future_stroke: rgba(138, 98, 40, 110),
    cell_zero_bg: rgb(0x13, 0x0b, 0x03),
    cell_stroke: rgba(0, 0, 0, 80),
    heat_levels: [
        rgb(0x4a, 0x34, 0x14),
        rgb(0x7a, 0x56, 0x20),
        rgb(0xa8, 0x78, 0x30),
        rgb(0xd8, 0xa2, 0x48),
    ],
    bar_zero: rgb(0x2a, 0x1a, 0x08),
};

/// Palette + typography + metrics for one skin.
#[derive(Clone, Copy)]
pub struct Skin {
    pub id: SkinId,
    pub p: Palette,
    pub radius_xs: f32,
    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,
    pub pad: f32,
    pub gap: f32,
    pub row_h: f32,
    pub side_w: f32,
    pub rail_w: f32,
    pub content_max: f32,
}

const CLASSIC_SKIN: Skin = Skin {
    id: SkinId::Classic,
    p: CLASSIC_PALETTE,
    radius_xs: 0.0,
    radius_sm: 0.0,
    radius_md: 0.0,
    radius_lg: 0.0,
    pad: 24.0,
    gap: 8.0,
    row_h: 20.0,
    side_w: 0.0,
    rail_w: 0.0,
    content_max: f32::INFINITY,
};

const T3_SKIN: Skin = Skin {
    id: SkinId::T3,
    p: CLASSIC_PALETTE,
    radius_xs: 4.0,
    radius_sm: 6.0,
    radius_md: 8.0,
    radius_lg: 12.0,
    pad: 24.0,
    gap: 8.0,
    row_h: 36.0,
    side_w: 220.0,
    rail_w: 56.0,
    content_max: 880.0,
};

static SKINS: [Skin; 2] = [CLASSIC_SKIN, T3_SKIN];
static ACTIVE: AtomicU8 = AtomicU8::new(0);

pub fn set_active(id: SkinId) {
    ACTIVE.store(
        match id {
            SkinId::Classic => 0,
            SkinId::T3 => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn active() -> SkinId {
    match ACTIVE.load(Ordering::Relaxed) {
        1 => SkinId::T3,
        _ => SkinId::Classic,
    }
}

pub fn is_t3() -> bool {
    active() == SkinId::T3
}

pub fn skin() -> &'static Skin {
    &SKINS[ACTIVE.load(Ordering::Relaxed) as usize]
}

pub fn gold() -> Color32 { skin().p.gold }
pub fn bright() -> Color32 { skin().p.bright }
pub fn muted() -> Color32 { skin().p.muted }
pub fn dim() -> Color32 { skin().p.dim }
pub fn faint() -> Color32 { skin().p.faint }
pub fn red() -> Color32 { skin().p.red }
pub fn red_hot() -> Color32 { skin().p.red_hot }
pub fn line_soft() -> Color32 { skin().p.line_soft }
pub fn field() -> Color32 { skin().p.field }
pub fn bevel_hi() -> Color32 { skin().p.bevel_hi }
pub fn bevel_lo() -> Color32 { skin().p.bevel_lo }
pub fn hover_bg() -> Color32 { skin().p.hover_bg }
pub fn active_bg() -> Color32 { skin().p.active_bg }
pub fn primary_btn() -> Color32 { skin().p.primary_btn }
pub fn secondary_btn() -> Color32 { skin().p.secondary_btn }
pub fn selection_bg() -> Color32 { skin().p.selection_bg }
pub fn row_hover() -> Color32 { skin().p.row_hover }
pub fn row_drag() -> Color32 { skin().p.row_drag }
pub fn menu_hover() -> Color32 { skin().p.menu_hover }
pub fn title_bar() -> Color32 { skin().p.title_bar }
pub fn panel_overlay() -> Color32 { skin().p.panel_overlay }
pub fn panel_border() -> Color32 { skin().p.panel_border }
pub fn plate_bg() -> Color32 { skin().p.plate_bg }
pub fn plate_shadow() -> Color32 { skin().p.plate_shadow }
pub fn cell_future_bg() -> Color32 { skin().p.cell_future_bg }
pub fn cell_future_stroke() -> Color32 { skin().p.cell_future_stroke }
pub fn cell_zero_bg() -> Color32 { skin().p.cell_zero_bg }
pub fn cell_stroke() -> Color32 { skin().p.cell_stroke }
pub fn heat_levels() -> [Color32; 4] { skin().p.heat_levels }
pub fn bar_zero() -> Color32 { skin().p.bar_zero }

pub fn regular_family() -> FontFamily {
    FontFamily::Proportional
}

pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn italic_family() -> FontFamily {
    FontFamily::Name("italic".into())
}

pub fn regular_font(size: f32) -> FontId {
    FontId::new(size, regular_family())
}

pub fn bold_font(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

pub fn italic_font(size: f32) -> FontId {
    FontId::new(size, italic_family())
}

pub fn t(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).size(size).family(regular_family())
}

pub fn b(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).size(size).family(bold_family())
}

pub fn i(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).size(size).family(italic_family())
}

pub fn tc(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    t(text, size).color(color)
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let regular = FontData::from_static(include_bytes!(
        "../../../assets/fonts/LiberationSans-Regular.ttf"
    ));
    let bold = FontData::from_static(include_bytes!(
        "../../../assets/fonts/LiberationSans-Bold.ttf"
    ));
    let italic = FontData::from_static(include_bytes!(
        "../../../assets/fonts/LiberationSans-Italic.ttf"
    ));
    fonts.font_data.insert("ls-regular".into(), regular.into());
    fonts.font_data.insert("ls-bold".into(), bold.into());
    fonts.font_data.insert("ls-italic".into(), italic.into());

    let fallback: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let proportional: Vec<String> = std::iter::once("ls-regular".to_string())
        .chain(fallback.iter().cloned())
        .collect();
    fonts
        .families
        .insert(FontFamily::Proportional, proportional);
    fonts.families.insert(
        FontFamily::Name("bold".into()),
        std::iter::once("ls-bold".to_string())
            .chain(fallback.iter().cloned())
            .collect(),
    );
    fonts.families.insert(
        FontFamily::Name("italic".into()),
        std::iter::once("ls-italic".to_string())
            .chain(fallback.iter().cloned())
            .collect(),
    );
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    let p = skin().p;
    style.visuals.override_text_color = Some(p.gold);
    style.visuals.panel_fill = Color32::TRANSPARENT;
    style.visuals.window_fill = p.field;
    style.visuals.extreme_bg_color = p.field;
    style.visuals.faint_bg_color = Color32::TRANSPARENT;
    style.visuals.code_bg_color = p.field;
    style.visuals.selection.bg_fill = p.selection_bg;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, p.red);
    style.visuals.window_stroke = Stroke::new(1.0_f32, p.bevel_hi);
    style.visuals.window_corner_radius = egui::CornerRadius::ZERO;
    style.visuals.menu_corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
    style.visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    style.visuals.widgets.inactive.weak_bg_fill = p.field;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.line_soft);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.gold);
    style.visuals.widgets.hovered.bg_fill = p.hover_bg;
    style.visuals.widgets.hovered.weak_bg_fill = p.hover_bg;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.bevel_hi);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.bright);
    style.visuals.widgets.active.bg_fill = p.active_bg;
    style.visuals.widgets.active.weak_bg_fill = p.active_bg;
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.red);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.bright);
    style.visuals.widgets.open.bg_fill = p.hover_bg;
    style.visuals.widgets.open.weak_bg_fill = p.hover_bg;
    style.visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.bevel_hi);
    style.visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.bright);
    style.spacing.item_spacing = Vec2::new(8.0, 4.0);
    style.spacing.button_padding = Vec2::new(6.0, 3.0);
    style
        .text_styles
        .insert(egui::TextStyle::Body, FontId::new(13.0, regular_family()));
    style
        .text_styles
        .insert(egui::TextStyle::Button, FontId::new(13.0, regular_family()));
    style
        .text_styles
        .insert(egui::TextStyle::Small, FontId::new(11.0, regular_family()));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, FontId::new(22.0, bold_family()));
    ctx.set_style(style);
}

/// Red underlined text link, exact CSS-ish hit area.
pub fn link(ui: &mut egui::Ui, text: &str, size: f32, color: Color32) -> Response {
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), FontId::new(size, regular_family()), color);
    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::click());
    let hover = response.hovered();
    let color = if hover { red_hot() } else { color };
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), FontId::new(size, regular_family()), color);
    let y = rect.top() + (rect.height() - galley.size().y) / 2.0;
    ui.painter()
        .galley(Pos2::new(rect.left(), y), galley, color);
    ui.painter().line_segment(
        [
            Pos2::new(rect.left(), rect.bottom() - 1.0),
            Pos2::new(rect.right(), rect.bottom() - 1.0),
        ],
        Stroke::new(1.0_f32, color),
    );
    if hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// Gold underlined link (current nav item is bright and un-underlined).
pub fn nav_link(ui: &mut egui::Ui, text: &str, current: bool) -> Response {
    let (color, underline) = if current {
        (bright(), false)
    } else {
        (red(), true)
    };
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::new(
            13.0,
            if current {
                bold_family()
            } else {
                regular_family()
            },
        ),
        color,
    );
    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::click());
    let hover = response.hovered() && !current;
    let color = if hover { red_hot() } else { color };
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::new(
            13.0,
            if current {
                bold_family()
            } else {
                regular_family()
            },
        ),
        color,
    );
    let y = rect.top() + (rect.height() - galley.size().y) / 2.0;
    ui.painter()
        .galley(Pos2::new(rect.left(), y), galley, color);
    if underline {
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, color),
        );
    }
    if hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// 1998 bevel button.
pub fn bevel(ui: &mut egui::Ui, text: &str, primary: bool) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::new(
            12.0,
            if primary {
                bold_family()
            } else {
                regular_family()
            },
        ),
        if primary { bright() } else { gold() },
    );
    let size = Vec2::new(galley.size().x + 22.0, 25.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hover = response.hovered();
    let fill = if hover {
        hover_bg()
    } else if primary {
        primary_btn()
    } else {
        secondary_btn()
    };
    ui.painter().rect_filled(rect, 0.0, fill);
    let hi = if response.is_pointer_button_down_on() {
        bevel_lo()
    } else {
        bevel_hi()
    };
    let lo = if response.is_pointer_button_down_on() {
        bevel_hi()
    } else {
        bevel_lo()
    };
    ui.painter().line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1.0_f32, hi),
    );
    ui.painter().line_segment(
        [rect.left_top(), rect.left_bottom()],
        Stroke::new(1.0_f32, hi),
    );
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0_f32, lo),
    );
    ui.painter().line_segment(
        [rect.right_top(), rect.right_bottom()],
        Stroke::new(1.0_f32, lo),
    );
    let color = if hover { bright() } else { gold() };
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::new(
            12.0,
            if primary {
                bold_family()
            } else {
                regular_family()
            },
        ),
        color,
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
    if hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

pub fn empty_note(ui: &mut Ui, text: &str, indent: f32) {
    ui.horizontal(|ui| {
        ui.add_space(indent);
        ui.label(i(text, 13.0).color(muted()));
    });
}

/// Paint a horizontal strikethrough over a rect.
pub fn strike(painter: &egui::Painter, rect: Rect, color: Color32) {
    let mid = rect.center().y;
    painter.line_segment(
        [Pos2::new(rect.left(), mid), Pos2::new(rect.right(), mid)],
        Stroke::new(1.0_f32, color),
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Caret {
    Right,
    Down,
}

pub fn paint_caret(painter: &egui::Painter, center: Pos2, size: f32, color: Color32, caret: Caret) {
    let s = size;
    let points = match caret {
        Caret::Right => vec![
            Pos2::new(center.x - s * 0.45, center.y - s * 0.6),
            Pos2::new(center.x - s * 0.45, center.y + s * 0.6),
            Pos2::new(center.x + s * 0.55, center.y),
        ],
        Caret::Down => vec![
            Pos2::new(center.x - s * 0.6, center.y - s * 0.45),
            Pos2::new(center.x + s * 0.6, center.y - s * 0.45),
            Pos2::new(center.x, center.y + s * 0.55),
        ],
    };
    painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
}

pub fn paint_x(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
    let h = size / 2.0;
    painter.line_segment(
        [
            Pos2::new(center.x - h, center.y - h),
            Pos2::new(center.x + h, center.y + h),
        ],
        Stroke::new(1.0_f32, color),
    );
    painter.line_segment(
        [
            Pos2::new(center.x + h, center.y - h),
            Pos2::new(center.x - h, center.y + h),
        ],
        Stroke::new(1.0_f32, color),
    );
}

pub fn paint_plus(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
    let h = size / 2.0;
    painter.line_segment(
        [
            Pos2::new(center.x - h, center.y),
            Pos2::new(center.x + h, center.y),
        ],
        Stroke::new(1.0_f32, color),
    );
    painter.line_segment(
        [
            Pos2::new(center.x, center.y - h),
            Pos2::new(center.x, center.y + h),
        ],
        Stroke::new(1.0_f32, color),
    );
}

pub fn paint_pencil(painter: &egui::Painter, rect: Rect, color: Color32) {
    let a = Pos2::new(rect.left() + 1.0, rect.bottom() - 1.0);
    let b = Pos2::new(rect.right() - 1.0, rect.top() + 1.0);
    painter.line_segment([a, b], Stroke::new(1.0_f32, color));
    painter.line_segment(
        [
            Pos2::new(b.x - 2.0, b.y + 2.0),
            Pos2::new(b.x + 1.0, b.y - 1.0),
        ],
        Stroke::new(1.0_f32, color),
    );
}

pub fn caret_link(ui: &mut egui::Ui, text: &str, caret: Caret) -> Response {
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), FontId::new(13.0, regular_family()), red());
    let size = Vec2::new(galley.size().x + 12.0, galley.size().y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hover = response.hovered();
    let color = if hover { red_hot() } else { red() };
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), FontId::new(13.0, regular_family()), color);
    let cy = rect.center().y;
    paint_caret(
        ui.painter(),
        Pos2::new(rect.left() + 3.0, cy),
        7.0,
        color,
        caret,
    );
    let text_left = rect.left() + 12.0;
    let y = rect.top() + (rect.height() - galley.size().y) / 2.0;
    ui.painter().galley(Pos2::new(text_left, y), galley, color);
    ui.painter().line_segment(
        [
            Pos2::new(text_left, rect.bottom() - 1.0),
            Pos2::new(rect.right(), rect.bottom() - 1.0),
        ],
        Stroke::new(1.0_f32, color),
    );
    if hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

pub fn text_width(ui: &egui::Ui, text: &str, font: FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, gold())
        .size()
        .x
}

pub fn centered_big(ui: &mut egui::Ui, text: &str, size: f32, color: Color32) {
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), FontId::new(size, bold_family()), color);
    let h = galley.size().y;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    ui.painter().galley(
        Pos2::new(rect.center().x - galley.size().x / 2.0, rect.top()),
        galley,
        color,
    );
}

pub fn paint_kebab(painter: &egui::Painter, center: Pos2, color: Color32) {
    for dx in [-3.0, 0.0, 3.0] {
        painter.circle_filled(Pos2::new(center.x + dx, center.y), 1.0, color);
    }
}

pub fn paint_star(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    filled: bool,
    color: Color32,
) {
    let mut points = Vec::with_capacity(10);
    for i in 0..10 {
        let r = if i % 2 == 0 { radius } else { radius * 0.45 };
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        points.push(Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r));
    }
    if filled {
        painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
    } else {
        let mut closed = points.clone();
        closed.push(points[0]);
        painter.add(egui::Shape::line(closed, Stroke::new(1.0_f32, color)));
    }
}

pub fn paint_trash(painter: &egui::Painter, rect: Rect, color: Color32) {
    let lid_y = rect.top() + 2.0;
    painter.line_segment(
        [
            Pos2::new(rect.left() + 1.0, lid_y),
            Pos2::new(rect.right() - 1.0, lid_y),
        ],
        Stroke::new(1.0_f32, color),
    );
    painter.line_segment(
        [
            Pos2::new(rect.left() + 3.5, lid_y - 1.5),
            Pos2::new(rect.right() - 3.5, lid_y - 1.5),
        ],
        Stroke::new(1.0_f32, color),
    );
    let body = Rect::from_min_max(
        Pos2::new(rect.left() + 2.5, lid_y + 1.5),
        Pos2::new(rect.right() - 2.5, rect.bottom() - 1.0),
    );
    painter.rect_stroke(
        body,
        0.0,
        Stroke::new(1.0_f32, color),
        egui::StrokeKind::Middle,
    );
}

pub fn paint_link_arrow(painter: &egui::Painter, rect: Rect, color: Color32) {
    let a = Pos2::new(rect.left() + 1.0, rect.bottom() - 1.0);
    let b = Pos2::new(rect.right() - 1.0, rect.top() + 1.0);
    painter.line_segment([a, b], Stroke::new(1.0_f32, color));
    painter.line_segment(
        [Pos2::new(b.x - 3.0, b.y), Pos2::new(b.x, b.y + 3.0)],
        Stroke::new(1.0_f32, color),
    );
}

/// Paint the ceramic texture behind a popup/menu, then let the content sit on top.
/// `tex` must be the ceramic texture loaded with repeat wrapping.
pub fn textured_panel<R>(
    ui: &mut Ui,
    tex: egui::TextureId,
    width: Option<f32>,
    margin: egui::Margin,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let bg_idx = ui.painter().add(egui::Shape::Noop);
    let inner = egui::Frame::new().inner_margin(margin).show(ui, |ui| {
        if let Some(width) = width {
            ui.set_width(width);
        }
        add(ui)
    });
    let rect = inner.response.rect;
    let screen = ui.ctx().screen_rect();
    let tile = 480.0;
    let uv = Rect::from_min_max(
        Pos2::new(
            (rect.left() - screen.left()) / tile,
            (rect.top() - screen.top()) / tile,
        ),
        Pos2::new(
            (rect.right() - screen.left()) / tile,
            (rect.bottom() - screen.top()) / tile,
        ),
    );
    let shapes = vec![
        egui::Shape::rect_filled(rect.translate(Vec2::new(4.0, 4.0)), 0.0, bevel_lo()),
        egui::Shape::image(tex, rect, uv, Color32::WHITE),
        egui::Shape::rect_filled(rect, 0.0, panel_overlay()),
        egui::Shape::rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0_f32, bevel_lo()),
            egui::StrokeKind::Inside,
        ),
        egui::Shape::rect_stroke(
            rect.shrink(1.0),
            0.0,
            Stroke::new(1.0_f32, panel_border()),
            egui::StrokeKind::Inside,
        ),
        egui::Shape::rect_stroke(
            rect.shrink(2.0),
            0.0,
            Stroke::new(1.0_f32, bevel_lo()),
            egui::StrokeKind::Inside,
        ),
    ];
    ui.painter().set(bg_idx, egui::Shape::Vec(shapes));
    inner.inner
}
