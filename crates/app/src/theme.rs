use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, Response, RichText,
    Sense, Stroke, Ui, Vec2,
};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SkinId {
    Classic,
    Mono,
}

impl SkinId {
    pub fn as_str(self) -> &'static str {
        match self {
            SkinId::Classic => "classic",
            SkinId::Mono => "mono",
        }
    }

    pub fn from_setting(s: &str) -> Self {
        match s {
            "mono" | "t3" => SkinId::Mono,
            _ => SkinId::Classic,
        }
    }
}

/// Every colour used by the UI. Classic holds the 1998 palette; mono holds the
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
    // mono tokens
    pub canvas: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub raised: Color32,
    pub overlay: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub input_border: Color32,
    pub hover: Color32,
    pub selected: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub text_faint: Color32,
    pub error: Color32,
    pub error_soft: Color32,
    pub success: Color32,
    pub success_soft: Color32,
    pub warning: Color32,
    pub warning_soft: Color32,
    #[allow(dead_code)]
    pub shadow: Color32,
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
    canvas: rgb(0x0e, 0x0e, 0x10),
    sidebar: rgb(0x14, 0x14, 0x16),
    surface: rgb(0x17, 0x17, 0x1a),
    raised: rgb(0x1f, 0x1f, 0x23),
    overlay: rgb(0x26, 0x26, 0x2b),
    border: rgba(255, 255, 255, 20),
    border_strong: rgba(255, 255, 255, 36),
    input_border: rgba(255, 255, 255, 28),
    hover: rgba(255, 255, 255, 10),
    selected: rgba(255, 255, 255, 20),
    accent: rgb(0x73, 0x70, 0xfa),
    accent_hover: rgb(0x8a, 0x88, 0xff),
    accent_soft: rgba(115, 112, 250, 41),
    text: rgb(0xf1, 0xf3, 0xf7),
    text_muted: rgb(0x9b, 0x9b, 0xa4),
    text_faint: rgb(0x6b, 0x6b, 0x74),
    error: rgb(0xe5, 0x48, 0x4d),
    error_soft: rgba(229, 72, 77, 31),
    success: rgb(0x69, 0xd6, 0x9a),
    success_soft: rgba(105, 214, 154, 31),
    warning: rgb(0xee, 0xa5, 0x2b),
    warning_soft: rgba(238, 165, 43, 31),
    shadow: rgba(0, 0, 0, 128),
};

// mono palette: Tonal 02 Mono (issue #3).
const MONO_PALETTE: Palette = Palette {
    gold: rgb(0xf1, 0xf3, 0xf7),
    bright: rgb(0xf1, 0xf3, 0xf7),
    muted: rgb(0x9b, 0x9b, 0xa4),
    dim: rgb(0x9b, 0x9b, 0xa4),
    faint: rgb(0x80, 0x80, 0x8b),
    red: rgb(0xe8, 0xe9, 0xed),
    red_hot: rgb(0xff, 0xff, 0xff),
    line_soft: rgba(255, 255, 255, 9),
    field: rgb(0x05, 0x05, 0x06),
    bevel_hi: rgba(255, 255, 255, 20),
    bevel_lo: rgb(0x00, 0x00, 0x00),
    hover_bg: rgba(255, 255, 255, 10),
    active_bg: rgba(255, 255, 255, 18),
    primary_btn: rgb(0xef, 0xf0, 0xf4),
    secondary_btn: rgb(0x05, 0x05, 0x06),
    selection_bg: rgba(255, 255, 255, 30),
    row_hover: rgba(255, 255, 255, 10),
    row_drag: rgba(255, 255, 255, 18),
    menu_hover: rgba(255, 255, 255, 18),
    title_bar: rgb(0x00, 0x00, 0x00),
    panel_overlay: rgb(0x08, 0x08, 0x0a),
    panel_border: rgba(255, 255, 255, 18),
    plate_bg: rgb(0x03, 0x03, 0x04),
    plate_shadow: rgba(255, 255, 255, 18),
    cell_future_bg: rgba(255, 255, 255, 6),
    cell_future_stroke: rgba(255, 255, 255, 9),
    cell_zero_bg: rgba(255, 255, 255, 12),
    cell_stroke: rgba(255, 255, 255, 9),
    heat_levels: [
        rgba(255, 255, 255, 13),
        rgba(255, 255, 255, 36),
        rgba(255, 255, 255, 71),
        rgba(255, 255, 255, 128),
    ],
    bar_zero: rgba(255, 255, 255, 13),
    canvas: rgb(0x00, 0x00, 0x00),
    sidebar: rgb(0x00, 0x00, 0x00),
    surface: rgb(0x03, 0x03, 0x04),
    raised: rgb(0x0a, 0x0a, 0x0b),
    overlay: rgb(0x08, 0x08, 0x0a),
    border: rgba(255, 255, 255, 13),
    border_strong: rgba(255, 255, 255, 20),
    input_border: rgba(255, 255, 255, 16),
    hover: rgba(255, 255, 255, 10),
    selected: rgba(255, 255, 255, 18),
    accent: rgb(0xe8, 0xe9, 0xed),
    accent_hover: rgb(0xff, 0xff, 0xff),
    accent_soft: rgba(255, 255, 255, 30),
    text: rgb(0xf1, 0xf3, 0xf7),
    text_muted: rgb(0x9b, 0x9b, 0xa4),
    text_faint: rgb(0x80, 0x80, 0x8b),
    error: rgb(0xe5, 0x48, 0x4d),
    error_soft: rgba(229, 72, 77, 31),
    success: rgb(0x69, 0xd6, 0x9a),
    success_soft: rgba(105, 214, 154, 31),
    warning: rgb(0xee, 0xa5, 0x2b),
    warning_soft: rgba(238, 165, 43, 31),
    shadow: rgba(0, 0, 0, 128),
};

/// Palette + typography + metrics for one skin.
#[derive(Clone, Copy)]
#[allow(dead_code)]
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

const MONO_SKIN: Skin = Skin {
    id: SkinId::Mono,
    p: MONO_PALETTE,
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

static SKINS: [Skin; 2] = [CLASSIC_SKIN, MONO_SKIN];
static ACTIVE: AtomicU8 = AtomicU8::new(0);

pub fn set_active(id: SkinId) {
    ACTIVE.store(
        match id {
            SkinId::Classic => 0,
            SkinId::Mono => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn active() -> SkinId {
    match ACTIVE.load(Ordering::Relaxed) {
        1 => SkinId::Mono,
        _ => SkinId::Classic,
    }
}

pub fn is_mono() -> bool {
    active() == SkinId::Mono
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
#[allow(dead_code)]
pub fn field() -> Color32 { skin().p.field }
pub fn bevel_hi() -> Color32 { skin().p.bevel_hi }
pub fn bevel_lo() -> Color32 { skin().p.bevel_lo }
pub fn hover_bg() -> Color32 { skin().p.hover_bg }
#[allow(dead_code)]
pub fn active_bg() -> Color32 { skin().p.active_bg }
pub fn primary_btn() -> Color32 { skin().p.primary_btn }
pub fn secondary_btn() -> Color32 { skin().p.secondary_btn }
#[allow(dead_code)]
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
pub fn accent() -> Color32 { skin().p.accent }
pub fn accent_hover() -> Color32 { skin().p.accent_hover }
pub fn accent_soft() -> Color32 { skin().p.accent_soft }
#[allow(dead_code)]
pub fn on_accent() -> Color32 {
    if is_mono() {
        Color32::from_rgb(0x07, 0x07, 0x09)
    } else {
        Color32::WHITE
    }
}
pub fn error() -> Color32 { skin().p.error }
pub fn error_soft() -> Color32 { skin().p.error_soft }
pub fn success() -> Color32 { skin().p.success }
pub fn success_soft() -> Color32 { skin().p.success_soft }
pub fn warning() -> Color32 { skin().p.warning }
pub fn warning_soft() -> Color32 { skin().p.warning_soft }
pub fn canvas() -> Color32 { skin().p.canvas }
pub fn sidebar() -> Color32 { skin().p.sidebar }
pub fn surface() -> Color32 { skin().p.surface }
pub fn raised() -> Color32 { skin().p.raised }
pub fn overlay() -> Color32 { skin().p.overlay }
pub fn border() -> Color32 { skin().p.border }
pub fn border_strong() -> Color32 { skin().p.border_strong }
pub fn input_border() -> Color32 { skin().p.input_border }
pub fn hover_fill() -> Color32 { skin().p.hover }
pub fn selected() -> Color32 { skin().p.selected }
pub fn ink() -> Color32 { skin().p.text }
pub fn text_muted() -> Color32 { skin().p.text_muted }
pub fn text_faint() -> Color32 { skin().p.text_faint }
#[allow(dead_code)]
pub fn shadow() -> Color32 { skin().p.shadow }

pub fn regular_family() -> FontFamily {
    if is_mono() {
        FontFamily::Name("inter".into())
    } else {
        FontFamily::Proportional
    }
}

pub fn medium_family() -> FontFamily {
    if is_mono() {
        FontFamily::Name("inter-medium".into())
    } else {
        FontFamily::Proportional
    }
}

pub fn bold_family() -> FontFamily {
    if is_mono() {
        FontFamily::Name("inter-semibold".into())
    } else {
        FontFamily::Name("bold".into())
    }
}

#[allow(dead_code)]
pub fn bold_heavy_family() -> FontFamily {
    if is_mono() {
        FontFamily::Name("inter-bold".into())
    } else {
        FontFamily::Name("bold".into())
    }
}

pub fn italic_family() -> FontFamily {
    if is_mono() {
        FontFamily::Name("inter".into())
    } else {
        FontFamily::Name("italic".into())
    }
}

pub fn regular_font(size: f32) -> FontId {
    FontId::new(size, regular_family())
}

pub fn bold_font(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

#[allow(dead_code)]
pub fn medium_font(size: f32) -> FontId {
    FontId::new(size, medium_family())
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

pub fn m(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).size(size).family(medium_family())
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
    fonts.font_data.insert(
        "inter-regular".into(),
        FontData::from_static(include_bytes!("../../../assets/fonts/Inter-Regular.ttf")).into(),
    );
    fonts.font_data.insert(
        "inter-medium".into(),
        FontData::from_static(include_bytes!("../../../assets/fonts/Inter-Medium.ttf")).into(),
    );
    fonts.font_data.insert(
        "inter-semibold".into(),
        FontData::from_static(include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf")).into(),
    );
    fonts.font_data.insert(
        "inter-bold".into(),
        FontData::from_static(include_bytes!("../../../assets/fonts/Inter-Bold.ttf")).into(),
    );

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
    for (family, font) in [
        ("inter", "inter-regular"),
        ("inter-medium", "inter-medium"),
        ("inter-semibold", "inter-semibold"),
        ("inter-bold", "inter-bold"),
    ] {
        fonts.families.insert(
            FontFamily::Name(family.into()),
            std::iter::once(font.to_string())
                .chain(fallback.iter().cloned())
                .collect(),
        );
    }
    ctx.set_fonts(fonts);
    apply_style(ctx);
}

/// Apply the egui `Visuals` and text styles of the active skin.
pub fn apply_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    let p = skin().p;
    if is_mono() {
        let w = &mut style.visuals;
        *w = egui::Visuals::dark();
        w.override_text_color = None;
        w.panel_fill = Color32::TRANSPARENT;
        w.window_fill = p.overlay;
        w.extreme_bg_color = Color32::from_rgb(0x05, 0x05, 0x06);
        w.faint_bg_color = p.hover;
        w.code_bg_color = p.surface;
        w.selection.bg_fill = p.accent_soft;
        w.selection.stroke = Stroke::new(1.0_f32, p.accent);
        w.window_stroke = Stroke::NONE;
        w.window_fill = p.overlay;
        w.window_corner_radius = egui::CornerRadius::from(12u8);
        w.menu_corner_radius = egui::CornerRadius::from(10u8);
        w.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
        w.widgets.noninteractive.bg_stroke = Stroke::NONE;
        w.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
        w.widgets.inactive.bg_fill = Color32::from_rgb(0x05, 0x05, 0x06);
        w.widgets.inactive.weak_bg_fill = Color32::from_rgb(0x05, 0x05, 0x06);
        w.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.line_soft);
        w.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
        w.widgets.hovered.bg_fill = Color32::from_rgb(0x0e, 0x0e, 0x10);
        w.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x0e, 0x0e, 0x10);
        w.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.line_soft);
        w.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
        w.widgets.active.bg_fill = Color32::from_rgb(0x14, 0x14, 0x16);
        w.widgets.active.weak_bg_fill = Color32::from_rgb(0x14, 0x14, 0x16);
        w.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.line_soft);
        w.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
        w.widgets.open.bg_fill = Color32::from_rgb(0x14, 0x14, 0x16);
        w.widgets.open.weak_bg_fill = Color32::from_rgb(0x14, 0x14, 0x16);
        w.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.line_soft);
        w.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text);
        for wv in [
            &mut w.widgets.noninteractive,
            &mut w.widgets.inactive,
            &mut w.widgets.hovered,
            &mut w.widgets.active,
            &mut w.widgets.open,
        ] {
            wv.corner_radius = egui::CornerRadius::from(6u8);
        }
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(10.0, 5.0);
        style.spacing.interact_size.y = 30.0;
        style.text_styles.insert(
            egui::TextStyle::Body,
            FontId::new(13.0, FontFamily::Name("inter".into())),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            FontId::new(13.0, FontFamily::Name("inter-medium".into())),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            FontId::new(11.0, FontFamily::Name("inter".into())),
        );
        style.text_styles.insert(
            egui::TextStyle::Heading,
            FontId::new(18.0, FontFamily::Name("inter-semibold".into())),
        );
    } else {
        let w = &mut style.visuals;
        *w = egui::Visuals::dark();
        w.override_text_color = Some(p.gold);
        w.panel_fill = Color32::TRANSPARENT;
        w.window_fill = p.field;
        w.extreme_bg_color = p.field;
        w.faint_bg_color = Color32::TRANSPARENT;
        w.code_bg_color = p.field;
        w.selection.bg_fill = p.selection_bg;
        w.selection.stroke = Stroke::new(1.0_f32, p.red);
        w.window_stroke = Stroke::new(1.0_f32, p.bevel_hi);
        w.window_corner_radius = egui::CornerRadius::ZERO;
        w.menu_corner_radius = egui::CornerRadius::ZERO;
        w.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
        w.widgets.noninteractive.bg_stroke = Stroke::NONE;
        w.widgets.inactive.bg_fill = Color32::TRANSPARENT;
        w.widgets.inactive.weak_bg_fill = p.field;
        w.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.line_soft);
        w.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.gold);
        w.widgets.hovered.bg_fill = p.hover_bg;
        w.widgets.hovered.weak_bg_fill = p.hover_bg;
        w.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.bevel_hi);
        w.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.bright);
        w.widgets.active.bg_fill = p.active_bg;
        w.widgets.active.weak_bg_fill = p.active_bg;
        w.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.red);
        w.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.bright);
        w.widgets.open.bg_fill = p.hover_bg;
        w.widgets.open.weak_bg_fill = p.hover_bg;
        w.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.bevel_hi);
        w.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.bright);
        style.spacing.item_spacing = Vec2::new(8.0, 4.0);
        style.spacing.button_padding = Vec2::new(6.0, 3.0);
        style.text_styles.insert(
            egui::TextStyle::Body,
            FontId::new(13.0, regular_family()),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            FontId::new(13.0, regular_family()),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            FontId::new(11.0, regular_family()),
        );
        style.text_styles.insert(
            egui::TextStyle::Heading,
            FontId::new(22.0, bold_family()),
        );
    }
    ctx.set_style(style);
}

/// Red underlined text link, exact CSS-ish hit area.
pub fn link(ui: &mut egui::Ui, text: &str, size: f32, color: Color32) -> Response {
    if is_mono() {
        let base = accent_hover();
        let galley = ui.painter().layout_no_wrap(
            text.to_owned(),
            FontId::new(size, medium_family()),
            base,
        );
        let pad = Vec2::new(4.0, 2.0);
        let (rect, response) =
            ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::click());
        let hover = response.hovered();
        let color = if hover { ink() } else { base };
        if hover {
            ui.painter()
                .rect_filled(rect, skin().radius_xs, hover_fill());
        }
        let galley = ui.painter().layout_no_wrap(
            text.to_owned(),
            FontId::new(size, medium_family()),
            color,
        );
        let y = rect.top() + (rect.height() - galley.size().y) / 2.0;
        ui.painter().galley(Pos2::new(rect.left() + pad.x, y), galley, color);
        if hover {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        return response;
    }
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
    if is_mono() {
        let galley = ui.painter().layout_no_wrap(
            text.to_owned(),
            FontId::new(13.0, medium_family()),
            text_muted(),
        );
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(galley.size().x + 20.0, 30.0),
            Sense::click(),
        );
        let hover = response.hovered();
        let fill = if current {
            selected()
        } else if hover {
            hover_fill()
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, skin().radius_sm, fill);
        let color = if current || hover { ink() } else { text_muted() };
        let galley = ui.painter().layout_no_wrap(
            text.to_owned(),
            FontId::new(13.0, if current { bold_family() } else { regular_family() }),
            color,
        );
        let y = rect.top() + (rect.height() - galley.size().y) / 2.0;
        ui.painter()
            .galley(Pos2::new(rect.center().x - galley.size().x / 2.0, y), galley, color);
        if hover || current {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        return response;
    }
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
    if is_mono() {
        let galley = ui.painter().layout_no_wrap(
            text.to_owned(),
            FontId::new(13.0, if primary { medium_family() } else { regular_family() }),
            if primary { Color32::WHITE } else { ink() },
        );
        let size = Vec2::new((galley.size().x + 24.0).max(30.0), 30.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let hover = response.hovered();
        let fill = if primary {
            if hover { accent_hover() } else { accent() }
        } else if hover {
            hover_fill()
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 8)
        };
        let r = skin().radius_sm;
        ui.painter().rect_filled(rect, r, fill);
        if !primary {
            ui.painter().rect_stroke(
                rect,
                r,
                Stroke::new(1.0_f32, if hover { input_border() } else { border() }),
                egui::StrokeKind::Inside,
            );
        }
        let color = if primary { Color32::WHITE } else { ink() };
        let galley = ui.painter().layout_no_wrap(
            text.to_owned(),
            FontId::new(13.0, if primary { medium_family() } else { regular_family() }),
            color,
        );
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, color);
        if hover {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        return response;
    }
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
    let mono = is_mono();
    if mono {
        let galley = ui.painter().layout_no_wrap(
            text.to_owned(),
            FontId::new(12.0, medium_family()),
            text_muted(),
        );
        let size = Vec2::new(galley.size().x + 22.0, 26.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let hover = response.hovered();
        let color = if hover { ink() } else { text_muted() };
        if hover {
            ui.painter().rect_filled(rect, skin().radius_xs, hover_fill());
        }
        paint_caret(
            ui.painter(),
            Pos2::new(rect.left() + 10.0, rect.center().y),
            6.0,
            color,
            caret,
        );
        let galley = ui.painter().layout_no_wrap(
            text.to_owned(),
            FontId::new(12.0, medium_family()),
            color,
        );
        let y = rect.top() + (rect.height() - galley.size().y) / 2.0;
        ui.painter()
            .galley(Pos2::new(rect.left() + 19.0, y), galley, color);
        if hover {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        return response;
    }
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
    if is_mono() {
        let r = 12.0;
        let mut shapes = Vec::new();
        for (off, alpha) in [(18.0_f32, 34_u8), (8.0, 46), (2.0, 70)] {
            shapes.push(egui::Shape::rect_filled(
                rect.translate(Vec2::new(0.0, off)),
                r,
                Color32::from_rgba_unmultiplied(0, 0, 0, alpha),
            ));
        }
        shapes.push(egui::Shape::rect_filled(rect, r, overlay()));
        shapes.push(egui::Shape::rect_filled(
            egui::Rect::from_min_size(rect.min, Vec2::new(rect.width(), 1.0)),
            r,
            Color32::from_rgba_unmultiplied(255, 255, 255, 14),
        ));
        ui.painter().set(bg_idx, egui::Shape::Vec(shapes));
        return inner.inner;
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(c: Color32) -> f32 {
        let f = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (l1, l2) = if lum(a) > lum(b) {
            (lum(a), lum(b))
        } else {
            (lum(b), lum(a))
        };
        (l1 + 0.05) / (l2 + 0.05)
    }

    #[test]
    fn skin_setting_roundtrip() {
        assert_eq!(SkinId::from_setting("classic"), SkinId::Classic);
        assert_eq!(SkinId::from_setting("mono"), SkinId::Mono);
        assert_eq!(SkinId::from_setting(""), SkinId::Classic);
        assert_eq!(SkinId::Mono.as_str(), "mono");
        assert_eq!(SkinId::Classic.as_str(), "classic");
    }

    #[test]
    fn classic_palette_is_unchanged() {
        let p = CLASSIC_SKIN.p;
        assert_eq!(p.gold, Color32::from_rgb(0xd8, 0xa2, 0x48));
        assert_eq!(p.bright, Color32::from_rgb(0xf0, 0xd0, 0xa0));
        assert_eq!(p.red, Color32::from_rgb(0xbb, 0x00, 0x00));
        assert_eq!(p.field, Color32::from_rgb(0x1a, 0x0e, 0x00));
    }

    #[test]
    fn mono_body_text_meets_aa_contrast() {
        let p = MONO_PALETTE;
        for bg in [p.canvas, p.sidebar, p.surface, p.overlay] {
            assert!(contrast(p.text, bg) >= 4.5, "ink on bg {bg:?}");
            assert!(contrast(p.text_muted, bg) >= 4.5, "muted on bg {bg:?}");
        }
        // faint is only for tertiary hints on page/sidebar/surface backgrounds
        for bg in [p.canvas, p.sidebar, p.surface] {
            assert!(contrast(p.text_faint, bg) >= 4.5, "faint on bg {bg:?}");
        }
    }
}
