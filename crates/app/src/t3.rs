//! The t3 skin: sidebar navigation, card-based content, Inter, flat dark surfaces.
//! Classic skin rendering stays in app.rs / views.rs.

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Layout, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2,
};
use lockin_core::{PomoAction, Task, TrackerGroup, TrackerSubject};

use crate::app::{App, DialogKind, HeatmapMode, UndoAction, View};
use crate::theme;
use crate::views;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Primary,
    Secondary,
    Ghost,
}

// ------------------------------------------------------------------ icons

fn icon_points(name: &str) -> (Vec<Vec<(f32, f32)>>, Vec<(f32, f32, f32)>, Vec<Vec<(f32, f32)>>) {
    // (polylines, circles (cx, cy, r), filled polygons)
    let mut lines: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut circles: Vec<(f32, f32, f32)> = Vec::new();
    let mut filled: Vec<Vec<(f32, f32)>> = Vec::new();
    match name {
        "tasks" => {
            lines.push(vec![(9.0, 6.0), (20.0, 6.0)]);
            lines.push(vec![(9.0, 12.0), (20.0, 12.0)]);
            lines.push(vec![(9.0, 18.0), (20.0, 18.0)]);
            lines.push(vec![(4.0, 6.0), (5.5, 7.5), (8.0, 5.0)]);
            lines.push(vec![(4.0, 12.0), (5.5, 13.5), (8.0, 11.0)]);
            lines.push(vec![(4.0, 18.0), (5.5, 19.5), (8.0, 17.0)]);
        }
        "tracker" => {
            lines.push(vec![(12.0, 3.0), (3.0, 8.0), (12.0, 13.0), (21.0, 8.0), (12.0, 3.0)]);
            lines.push(vec![(3.0, 12.5), (12.0, 17.5), (21.0, 12.5)]);
            lines.push(vec![(3.0, 17.0), (12.0, 22.0), (21.0, 17.0)]);
        }
        "timer" => {
            circles.push((12.0, 12.0, 9.0));
            lines.push(vec![(12.0, 7.0), (12.0, 12.0), (15.0, 14.0)]);
        }
        "summary" => {
            lines.push(vec![(5.0, 20.0), (5.0, 14.0)]);
            lines.push(vec![(12.0, 20.0), (12.0, 6.0)]);
            lines.push(vec![(19.0, 20.0), (19.0, 11.0)]);
        }
        "log" => {
            lines.push(vec![(8.0, 6.0), (21.0, 6.0)]);
            lines.push(vec![(8.0, 12.0), (21.0, 12.0)]);
            lines.push(vec![(8.0, 18.0), (21.0, 18.0)]);
            circles.push((3.5, 6.0, 0.9));
            circles.push((3.5, 12.0, 0.9));
            circles.push((3.5, 18.0, 0.9));
        }
        "settings" => {
            lines.push(vec![(4.0, 6.0), (13.0, 6.0)]);
            lines.push(vec![(17.0, 6.0), (20.0, 6.0)]);
            circles.push((15.0, 6.0, 2.0));
            lines.push(vec![(4.0, 12.0), (7.0, 12.0)]);
            lines.push(vec![(11.0, 12.0), (20.0, 12.0)]);
            circles.push((9.0, 12.0, 2.0));
            lines.push(vec![(4.0, 18.0), (15.0, 18.0)]);
            lines.push(vec![(19.0, 18.0), (20.0, 18.0)]);
            circles.push((17.0, 18.0, 2.0));
        }
        "plus" => {
            lines.push(vec![(12.0, 5.0), (12.0, 19.0)]);
            lines.push(vec![(5.0, 12.0), (19.0, 12.0)]);
        }
        "x" | "min" => {
            if name == "min" {
                lines.push(vec![(5.0, 12.0), (19.0, 12.0)]);
            } else {
                lines.push(vec![(6.0, 6.0), (18.0, 18.0)]);
                lines.push(vec![(18.0, 6.0), (6.0, 18.0)]);
            }
        }
        "max" => {
            lines.push(vec![(6.0, 6.0), (18.0, 6.0), (18.0, 18.0), (6.0, 18.0), (6.0, 6.0)]);
        }
        "pencil" => {
            lines.push(vec![(4.0, 20.0), (8.0, 20.0), (18.0, 10.0), (14.0, 6.0), (4.0, 16.0), (4.0, 20.0)]);
            lines.push(vec![(13.0, 7.0), (17.0, 11.0)]);
        }
        "trash" => {
            lines.push(vec![(4.0, 7.0), (20.0, 7.0)]);
            lines.push(vec![(10.0, 11.0), (10.0, 17.0)]);
            lines.push(vec![(14.0, 11.0), (14.0, 17.0)]);
            lines.push(vec![(6.0, 7.0), (7.0, 20.0), (17.0, 20.0), (18.0, 7.0)]);
            lines.push(vec![(9.0, 7.0), (9.0, 4.0), (15.0, 4.0), (15.0, 7.0)]);
        }
        "kebab" => {
            for y in [5.0, 12.0, 19.0] {
                circles.push((12.0, y, 1.3));
            }
        }
        "grip" => {
            for y in [6.0, 12.0, 18.0] {
                circles.push((9.0, y, 1.1));
                circles.push((15.0, y, 1.1));
            }
        }
        "check" => {
            lines.push(vec![(5.0, 12.0), (9.0, 16.0), (19.0, 7.0)]);
        }
        "chev-right" => {
            lines.push(vec![(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)]);
        }
        "chev-down" => {
            lines.push(vec![(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)]);
        }
        "chev-left" => {
            lines.push(vec![(15.0, 6.0), (9.0, 12.0), (15.0, 18.0)]);
        }
        "star" | "star-fill" => {
            let mut pts = Vec::new();
            for i in 0..10 {
                let r = if i % 2 == 0 { 8.5 } else { 3.8 };
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                pts.push((12.0 + a.cos() * r, 12.0 + a.sin() * r));
            }
            if name == "star-fill" {
                filled.push(pts);
            } else {
                let mut outline = pts.clone();
                outline.push(pts[0]);
                lines.push(outline);
            }
        }
        "link" => {
            lines.push(vec![(8.0, 16.0), (16.0, 8.0)]);
            lines.push(vec![(11.0, 8.0), (16.0, 8.0), (16.0, 13.0)]);
        }
        "play" => {
            filled.push(vec![(7.0, 5.0), (19.0, 12.0), (7.0, 19.0)]);
        }
        "pause" => {
            lines.push(vec![(8.0, 5.0), (8.0, 19.0)]);
            lines.push(vec![(16.0, 5.0), (16.0, 19.0)]);
        }
        "reset" => {
            let mut arc = Vec::new();
            for i in 0..=(24) {
                let a = (-60.0 + i as f32 * 12.0).to_radians();
                arc.push((12.0 + a.cos() * 8.0, 12.0 + a.sin() * 8.0));
            }
            lines.push(arc);
            lines.push(vec![(2.5, 8.0), (4.0, 14.0), (9.0, 11.0)]);
        }
        "skip" => {
            filled.push(vec![(5.0, 5.0), (14.0, 12.0), (5.0, 19.0)]);
            lines.push(vec![(19.0, 5.0), (19.0, 19.0)]);
        }
        "download" => {
            lines.push(vec![(12.0, 4.0), (12.0, 15.0)]);
            lines.push(vec![(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)]);
            lines.push(vec![(5.0, 19.0), (19.0, 19.0)]);
        }
        _ => {}
    }
    (lines, circles, filled)
}

pub fn paint_icon(painter: &egui::Painter, name: &str, rect: Rect, color: Color32) {
    let s = rect.width() / 24.0;
    let pt = |x: f32, y: f32| Pos2::new(rect.left() + x * s, rect.top() + y * s);
    let width = if name == "pause" { 2.6 * s } else { 1.6 * s };
    let stroke = Stroke::new(width.max(1.2), color);
    let (lines, circles, filled) = icon_points(name);
    for line in lines {
        let pts: Vec<Pos2> = line.into_iter().map(|(x, y)| pt(x, y)).collect();
        painter.add(Shape::line(pts, stroke));
    }
    for (cx, cy, r) in circles {
        let rr = r * s;
        if name == "kebab" || name == "grip" || (name == "log" && r < 1.0) {
            painter.circle_filled(pt(cx, cy), rr.max(1.2), color);
        } else {
            painter.circle_stroke(pt(cx, cy), rr, Stroke::new((1.6 * s).max(1.2), color));
        }
    }
    for poly in filled {
        let pts: Vec<Pos2> = poly.into_iter().map(|(x, y)| pt(x, y)).collect();
        painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
    }
}

/// Paint an icon centered in `center` with a square size.
pub fn icon_at(painter: &egui::Painter, name: &str, center: Pos2, size: f32, color: Color32) {
    let r = Rect::from_center_size(center, Vec2::splat(size));
    paint_icon(painter, name, r, color);
}

// ------------------------------------------------------------------ widgets

pub fn btn(ui: &mut Ui, label: &str, kind: BtnKind, icon_name: Option<&str>) -> bool {
    btn_sized(ui, label, kind, icon_name, None, 30.0, 13.0)
}

pub fn btn_sm(ui: &mut Ui, label: &str, kind: BtnKind) -> bool {
    btn_sized(ui, label, kind, None, None, 26.0, 12.0)
}

pub fn btn_w(ui: &mut Ui, label: &str, kind: BtnKind, icon_name: Option<&str>, width: f32) -> bool {
    btn_sized(ui, label, kind, icon_name, Some(width), 30.0, 13.0)
}

fn btn_sized(
    ui: &mut Ui,
    label: &str,
    kind: BtnKind,
    icon_name: Option<&str>,
    width: Option<f32>,
    height: f32,
    size: f32,
) -> bool {
    let family = if matches!(kind, BtnKind::Primary) {
        theme::medium_family()
    } else {
        theme::regular_family()
    };
    let text_color = match kind {
        BtnKind::Primary => Color32::WHITE,
        BtnKind::Ghost => theme::text_muted(),
        BtnKind::Secondary => theme::ink(),
    };
    let text_color_hover = match kind {
        BtnKind::Primary => Color32::WHITE,
        _ => theme::ink(),
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::new(size, family.clone()), text_color);
    let pad = if height < 30.0 { 10.0 } else { 12.0 };
    let icon_w = if icon_name.is_some() { 14.0 + 6.0 } else { 0.0 };
    let w = width.unwrap_or((galley.size().x + icon_w + pad * 2.0).max(height));
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, height), Sense::click());
    let hover = response.hovered();
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hov"), hover, 0.12);
    let (base_fill, hover_fill_col) = match kind {
        BtnKind::Primary => (theme::accent(), theme::accent_hover()),
        BtnKind::Secondary => (
            Color32::from_rgba_unmultiplied(255, 255, 255, 8),
            theme::hover_fill(),
        ),
        BtnKind::Ghost => (Color32::TRANSPARENT, theme::hover_fill()),
    };
    let fill = base_fill.lerp_to_gamma(hover_fill_col, t);
    let r = theme::skin().radius_sm;
    ui.painter().rect_filled(rect, r, fill);
    if matches!(kind, BtnKind::Secondary) {
        ui.painter().rect_stroke(
            rect,
            r,
            Stroke::new(
                1.0_f32,
                if hover {
                    theme::input_border()
                } else {
                    theme::border()
                },
            ),
            StrokeKind::Inside,
        );
    }
    let color = if hover { text_color_hover } else { text_color };
    let total = galley.size().x + icon_w;
    let start_x = rect.center().x - total / 2.0;
    if let Some(name) = icon_name {
        icon_at(
            ui.painter(),
            name,
            Pos2::new(start_x + 7.0, rect.center().y),
            14.0,
            color,
        );
    }
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::new(size, family), color);
    ui.painter().galley(
        Pos2::new(start_x + icon_w, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.clicked()
}

pub fn icon_btn(ui: &mut Ui, name: &str, danger: bool, tip: Option<&str>) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
    let hover = response.hovered();
    if hover {
        let fill = if danger {
            theme::error_soft()
        } else {
            theme::selected()
        };
        ui.painter().rect_filled(rect, theme::skin().radius_sm, fill);
    }
    let color = if hover {
        if danger {
            theme::error()
        } else {
            theme::ink()
        }
    } else {
        theme::text_faint()
    };
    icon_at(ui.painter(), name, rect.center(), 14.0, color);
    let response = if let Some(tip) = tip {
        response.on_hover_text(tip)
    } else {
        response
    };
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.clicked()
}

/// A pill chip: dot + 11px medium label. Returns its width.
pub fn paint_chip(
    painter: &egui::Painter,
    left: Pos2,
    label: &str,
    color: Color32,
    soft: Color32,
) -> f32 {
    let galley = painter.layout_no_wrap(
        label.to_owned(),
        FontId::new(11.0, theme::medium_family()),
        color,
    );
    let w = galley.size().x + 20.0;
    let rect = Rect::from_min_size(Pos2::new(left.x, left.y - 10.0), Vec2::new(w, 20.0));
    painter.rect_filled(rect, 10.0, soft);
    painter.circle_filled(Pos2::new(left.x + 9.0, left.y), 2.5, color);
    painter.galley(
        Pos2::new(left.x + 15.0, left.y - galley.size().y / 2.0),
        galley,
        color,
    );
    w
}

pub fn chip(ui: &mut Ui, label: &str, color: Color32, soft: Color32) {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::new(11.0, theme::medium_family()),
        color,
    );
    let (rect, _) = ui.allocate_exact_size(Vec2::new(galley.size().x + 20.0, 20.0), Sense::hover());
    ui.painter().rect_filled(rect, 10.0, soft);
    ui.painter()
        .circle_filled(Pos2::new(rect.left() + 9.0, rect.center().y), 2.5, color);
    ui.painter().galley(
        Pos2::new(rect.left() + 15.0, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
}

/// Card frame: surface fill, 1px border, 8px radius.
pub fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let width = ui.available_width();
    egui::Frame::new()
        .fill(theme::surface())
        .stroke(Stroke::new(1.0_f32, theme::border()))
        .corner_radius(theme::skin().radius_md)
        .show(ui, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            add(ui);
        });
}

/// 44px card header with title, optional description and right-aligned controls.
pub fn card_header(
    ui: &mut Ui,
    title: &str,
    desc: Option<&str>,
    right: impl FnOnce(&mut Ui),
) {
    let width = ui.available_width();
    let resp = ui.allocate_ui_with_layout(
        Vec2::new(width, 44.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add_space(16.0);
            ui.label(theme::b(title, 13.0).color(theme::ink()));
            if let Some(desc) = desc {
                ui.label(theme::t(desc, 12.0).color(theme::text_muted()));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(12.0);
                right(ui);
            });
        },
    );
    let rect = resp.response.rect;
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0_f32, theme::border()),
    );
}

/// Page header: 18px title + 12px muted description, actions on the right.
pub fn page_header(
    ui: &mut Ui,
    title: &str,
    desc: &str,
    right: impl FnOnce(&mut Ui),
) {
    let width = ui.available_width();
    let has_right = true;
    ui.allocate_ui_with_layout(
        Vec2::new(width, 46.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
                ui.label(theme::b(title, 18.0).color(theme::ink()));
                if !desc.is_empty() {
                    ui.label(theme::t(desc, 12.0).color(theme::text_muted()));
                }
            });
            if has_right {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    right(ui);
                });
            }
        },
    );
}

/// 32px disclosure row inside a card.
pub fn disclosure(ui: &mut Ui, label: &str, open: bool) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
    let hover = response.hovered();
    if hover {
        ui.painter().rect_filled(rect, 0.0, theme::hover_fill());
    }
    let color = if hover {
        theme::ink()
    } else {
        theme::text_muted()
    };
    icon_at(
        ui.painter(),
        if open { "chev-down" } else { "chev-right" },
        Pos2::new(rect.left() + 22.0, rect.center().y),
        12.0,
        color,
    );
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::new(12.0, theme::medium_family()),
        color,
    );
    ui.painter().galley(
        Pos2::new(rect.left() + 34.0, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.clicked()
}

pub fn switch(ui: &mut Ui, on: &mut bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(34.0, 20.0), Sense::click());
    if response.clicked() {
        *on = !*on;
    }
    let fill = if *on {
        theme::accent()
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 26)
    };
    ui.painter().rect_filled(rect, 10.0, fill);
    let knob_x = if *on {
        rect.right() - 10.0
    } else {
        rect.left() + 10.0
    };
    ui.painter()
        .circle_filled(Pos2::new(knob_x, rect.center().y), 8.0, Color32::WHITE);
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.changed() || response.clicked()
}

/// Segmented control. Returns Some(index) when a new segment is clicked.
pub fn seg(ui: &mut Ui, options: &[&str], current: usize) -> Option<usize> {
    let mut clicked = None;
    let font = FontId::new(12.0, theme::medium_family());
    let galleys: Vec<_> = options
        .iter()
        .map(|o| ui.painter().layout_no_wrap((*o).to_owned(), font.clone(), theme::ink()))
        .collect();
    let widths: Vec<f32> = galleys.iter().map(|g| (g.size().x + 20.0).max(32.0)).collect();
    let total: f32 = widths.iter().sum::<f32>() + 4.0 + options.len() as f32 * 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, 30.0), Sense::hover());
    ui.painter().rect_filled(
        rect,
        theme::skin().radius_sm,
        Color32::from_rgba_unmultiplied(255, 255, 255, 10),
    );
    ui.painter().rect_stroke(
        rect,
        theme::skin().radius_sm,
        Stroke::new(1.0_f32, theme::border()),
        StrokeKind::Inside,
    );
    let mut x = rect.left() + 2.0;
    for (i, (opt, _galley)) in options.iter().zip(galleys.iter()).enumerate() {
        let w = widths[i];
        let seg_rect = Rect::from_min_size(Pos2::new(x, rect.top() + 2.0), Vec2::new(w, 26.0));
        let resp = ui.interact(seg_rect, ui.id().with(("seg", options[i], i, rect.left() as i32)), Sense::click());
        let on = i == current;
        let hover = resp.hovered();
        if on {
            ui.painter().rect_filled(
                seg_rect,
                theme::skin().radius_xs,
                Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            );
        } else if hover {
            ui.painter().rect_filled(
                seg_rect,
                theme::skin().radius_xs,
                Color32::from_rgba_unmultiplied(255, 255, 255, 8),
            );
        }
        let color = if on || hover {
            theme::ink()
        } else {
            theme::text_muted()
        };
        let g = ui.painter().layout_no_wrap(
            (*opt).to_owned(),
            font.clone(),
            color,
        );
        ui.painter().galley(
            Pos2::new(
                seg_rect.center().x - g.size().x / 2.0,
                seg_rect.center().y - g.size().y / 2.0,
            ),
            g,
            color,
        );
        if hover {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() && !on {
            clicked = Some(i);
        }
        x += w + 2.0;
    }
    clicked
}

// ------------------------------------------------------------------ shell

impl App {
    pub fn draw_t3(&mut self, ctx: &egui::Context) {
        let narrow = ctx.screen_rect().width() < 720.0;
        self.t3_title_bar(ctx, narrow);
        self.t3_sidebar(ctx, narrow);
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::canvas()))
            .show(ctx, |ui| {
                let pad = if narrow { 16.0 } else { theme::skin().pad };
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let avail = ui.available_width();
                        let maxw = theme::skin().content_max;
                        let cw = (avail - pad * 2.0).min(maxw).max(200.0);
                        let off = ((avail - cw) / 2.0).max(pad);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.add_space(off);
                            ui.vertical(|ui| {
                                ui.set_width(cw);
                                ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                                ui.add_space(if self.view == View::Timer { 0.0 } else { 4.0 });
                                match self.view {
                                    View::Tasks => self.t3_view_tasks(ui),
                                    View::Tracker => self.t3_view_tracker(ui),
                                    View::Timer => self.t3_view_timer(ui),
                                    View::Summary => self.t3_view_summary(ui),
                                    View::Log => self.t3_view_log(ui),
                                    View::Settings => self.t3_view_settings(ui),
                                }
                                ui.add_space(40.0);
                            });
                        });
                    });
            });

        if self.dialog.is_some() || self.settings_open {
            egui::Area::new(egui::Id::new("t3-scrim"))
                .order(egui::Order::Foreground)
                .fixed_pos(Pos2::ZERO)
                .show(ctx, |ui| {
                    let r = ctx.screen_rect();
                    ui.painter()
                        .rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 150));
                });
        }
        self.t3_task_menu_window(ctx);
        self.t3_tracker_menu_window(ctx);
        if self.settings_open {
            self.settings_popup(ctx);
        }
        self.dialog_window(ctx);
        self.palette_window(ctx);
        self.t3_toast_window(ctx);

        let border = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("t3-window-border"),
        ));
        border.rect_stroke(
            ctx.screen_rect(),
            0.0,
            Stroke::new(1.0_f32, theme::border_strong()),
            StrokeKind::Inside,
        );
    }

    fn t3_title_bar(&mut self, ctx: &egui::Context, narrow: bool) {
        let mut close = false;
        let mut maximize = false;
        let mut minimize = false;
        let mut goto_timer = false;
        egui::TopBottomPanel::top("t3-top")
            .exact_height(40.0)
            .frame(egui::Frame::NONE.fill(theme::sidebar()))
            .show(ctx, |ui| {
                let bar = ui.max_rect();
                ui.painter().line_segment(
                    [bar.left_bottom(), bar.right_bottom()],
                    Stroke::new(1.0_f32, theme::border()),
                );
                let drag = ui.interact(bar, ui.id().with("t3-drag"), Sense::click_and_drag());
                if drag.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if drag.double_clicked() {
                    let maxed = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maxed));
                }
                ui.allocate_ui_with_layout(
                    Vec2::new(bar.width(), 40.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        ui.add_space(16.0);
                        ui.label(theme::b("lock tf in", 13.0).color(theme::ink()));
                        if !narrow {
                            ui.label(
                                theme::t("est. black mesa research facility.", 11.0)
                                    .color(theme::text_faint()),
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            ui.add_space(8.0);
                            if t3_wc_button(ui, "close") {
                                close = true;
                            }
                            if t3_wc_button(ui, "max") {
                                maximize = true;
                            }
                            if t3_wc_button(ui, "min") {
                                minimize = true;
                            }
                            ui.add_space(8.0);
                            let phase = if self.pomo.ended {
                                format!("{} done", self.pomo.phase)
                            } else {
                                self.pomo.phase.clone()
                            };
                            let clock = views::fmt_clock(self.remaining_ms());
                            if t3_timer_pill(ui, &phase, &clock, self.pomo.running) {
                                goto_timer = true;
                            }
                        });
                    },
                );
            });
        if close {
            self.quitting = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if maximize {
            let maxed = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maxed));
        }
        if minimize {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        if goto_timer {
            self.set_view(View::Timer);
        }
    }

    fn t3_sidebar(&mut self, ctx: &egui::Context, narrow: bool) {
        let width = if narrow {
            theme::skin().rail_w
        } else {
            theme::skin().side_w
        };
        let margin = if narrow { 6 } else { 8 };
        egui::SidePanel::left("t3-side")
            .exact_width(width)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(theme::sidebar())
                    .inner_margin(egui::Margin::symmetric(margin, 8)),
            )
            .show(ctx, |ui| {
                let edge_x = ui.max_rect().right() + margin as f32;
                ui.painter().line_segment(
                    [
                        Pos2::new(edge_x, ui.max_rect().top() - 8.0),
                        Pos2::new(edge_x, ui.max_rect().bottom() + 8.0),
                    ],
                    Stroke::new(1.0_f32, theme::border()),
                );
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
                let (done, total) = self.stats;
                let badge = if total > 0 {
                    Some(format!("{done}/{total}"))
                } else {
                    None
                };
                let items: [(View, &str, &str, Option<String>); 5] = [
                    (View::Tasks, "Tasks", "tasks", badge),
                    (View::Tracker, "Tracker", "tracker", None),
                    (View::Timer, "Timer", "timer", None),
                    (View::Summary, "Summary", "summary", None),
                    (View::Log, "Log", "log", None),
                ];
                let mut goto: Option<View> = None;
                for (view, label, icon_name, badge) in &items {
                    if t3_nav_item(ui, label, icon_name, badge.as_deref(), self.view == *view, narrow) {
                        goto = Some(*view);
                    }
                }
                let bottom = if narrow { 40.0 } else { 96.0 };
                let h = ui.available_height();
                if h > bottom + 8.0 {
                    ui.add_space(h - bottom);
                } else {
                    ui.add_space(8.0);
                }
                if !narrow {
                    let w = ui.available_width();
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(w, 62.0), Sense::hover());
                    ui.painter().line_segment(
                        [rect.left_top(), rect.right_top()],
                        Stroke::new(1.0_f32, theme::border()),
                    );
                    ui.painter().text(
                        Pos2::new(rect.left() + 2.0, rect.top() + 12.0),
                        Align2::LEFT_TOP,
                        "today",
                        FontId::new(11.0, theme::regular_family()),
                        theme::text_faint(),
                    );
                    ui.painter().text(
                        Pos2::new(rect.left() + 2.0, rect.top() + 28.0),
                        Align2::LEFT_TOP,
                        views::fmt_hm(self.pomo.today_focused_min),
                        FontId::new(14.0, theme::bold_family()),
                        theme::ink(),
                    );
                }
                if t3_nav_item(ui, "Settings", "settings", None, self.view == View::Settings, narrow)
                {
                    goto = Some(View::Settings);
                }
                if let Some(view) = goto {
                    self.set_view(view);
                }
            });
    }

    // -------------------------------------------------------------- tasks

    fn t3_view_tasks(&mut self, ui: &mut Ui) {
        let (done, total) = self.stats;
        let desc = if total > 0 {
            format!("{done} of {total} done")
        } else {
            String::new()
        };
        page_header(ui, "Tasks", &desc, |_ui| {});
        ui.add_space(20.0);

        let open: Vec<Task> = self.tasks.iter().filter(|t| !t.is_done()).cloned().collect();
        let done_tasks: Vec<Task> = self.tasks.iter().filter(|t| t.is_done()).cloned().collect();
        let mut commit_add = false;
        let mut delete_task: Option<i64> = None;
        let mut cycle_task: Option<(i64, String)> = None;
        let mut open_menu: Option<(i64, Pos2)> = None;
        let mut open_edit: Option<i64> = None;
        let mut save_edit: Option<i64> = None;
        let mut toggle_more = false;
        let mut toggle_done = false;
        let mut drag_started: Option<i64> = None;
        let mut drag_target: Option<i64> = None;

        card(ui, |ui| {
            // add row
            let (row_rect, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), 36.0),
                Sense::hover(),
            );
            let mut add_circle = row_rect;
            add_circle.set_right(add_circle.left() + 16.0 + 16.0);
            let _ = add_circle;
            icon_at(
                ui.painter(),
                "plus",
                Pos2::new(row_rect.left() + 24.0, row_rect.center().y),
                14.0,
                theme::text_faint(),
            );
            let edit_rect = Rect::from_min_max(
                Pos2::new(row_rect.left() + 44.0, row_rect.top()),
                Pos2::new(row_rect.right() - 70.0, row_rect.bottom()),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(edit_rect)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            let edit = child.add(
                egui::TextEdit::singleline(&mut self.add_text)
                    .hint_text("new task... (Enter)")
                    .desired_width((edit_rect.width() - 8.0).max(40.0))
                    .frame(false)
                    .font(theme::regular_font(13.0)),
            );
            if edit.has_focus() && child.input(|i| i.key_pressed(egui::Key::Enter)) {
                commit_add = true;
            }
            if edit.has_focus() && child.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.add_text.clear();
            }
            let btn_rect = Rect::from_min_max(
                Pos2::new(row_rect.right() - 58.0, row_rect.center().y - 13.0),
                Pos2::new(row_rect.right() - 8.0, row_rect.center().y + 13.0),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(btn_rect)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            if btn_sm(&mut child, "Add", BtnKind::Primary) {
                commit_add = true;
            }
            ui.painter().line_segment(
                [
                    Pos2::new(row_rect.left(), row_rect.bottom() - 0.5),
                    Pos2::new(row_rect.right(), row_rect.bottom() - 0.5),
                ],
                Stroke::new(1.0_f32, theme::border()),
            );

            let cap = if self.tasks_expanded {
                open.len()
            } else {
                open.len().min(4)
            };
            // open task rows (editor is drawn right after its row)
            let mut commit_edit = false;
            for task in open.iter().take(cap) {
                let editing = self.edit_id == Some(task.id);
                self.t3_task_row(
                    ui,
                    task,
                    false,
                    editing,
                    &mut cycle_task,
                    &mut open_menu,
                    &mut delete_task,
                    &mut open_edit,
                    &mut drag_started,
                    &mut drag_target,
                );
                if editing && self.t3_task_editor_inline(ui, task) {
                    commit_edit = true;
                }
            }
            if open.len() > 4 {
                let label = if self.tasks_expanded {
                    "Show fewer tasks".to_string()
                } else {
                    format!("Show more ({} hidden)", open.len() - 4)
                };
                if disclosure(ui, &label, self.tasks_expanded) {
                    toggle_more = true;
                }
            }
            if !done_tasks.is_empty() {
                if disclosure(ui, &format!("Done ({})", done_tasks.len()), !self.done_collapsed) {
                    toggle_done = true;
                }
                if !self.done_collapsed {
                    for task in &done_tasks {
                        let editing = self.edit_id == Some(task.id);
                        self.t3_task_row(
                            ui,
                            task,
                            true,
                            editing,
                            &mut cycle_task,
                            &mut open_menu,
                            &mut delete_task,
                            &mut open_edit,
                            &mut drag_started,
                            &mut drag_target,
                        );
                        if editing && self.t3_task_editor_inline(ui, task) {
                            commit_edit = true;
                        }
                    }
                }
            }
            if commit_edit {
                save_edit = self.edit_id;
            }
            if self.tasks.is_empty() {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::hover());
                ui.painter().text(
                    Pos2::new(rect.left() + 16.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    "no tasks yet",
                    FontId::new(13.0, theme::regular_family()),
                    theme::text_faint(),
                );
            }
        });

        ui.add_space(8.0);
        let quip = "lock the fuck in lil bitch";
        let mut note_changed = false;
        let saved = self
            .note_saved_until
            .map(|t| t.elapsed() < Duration::from_millis(1100))
            .unwrap_or(false);
        card(ui, |ui| {
            card_header(ui, "Day notes", Some(quip), |ui| {
                if saved {
                    ui.label(theme::t("Saved ✓", 11.0).color(theme::text_faint()));
                }
            });
            let edit = ui.add(
                egui::TextEdit::multiline(&mut self.note)
                    .hint_text("one goal. lock in.")
                    .desired_width(f32::INFINITY)
                    .desired_rows(4)
                    .frame(false)
                    .font(theme::regular_font(13.0))
                    .margin(egui::Margin::symmetric(16, 12)),
            );
            if edit.changed() {
                note_changed = true;
            }
        });
        if note_changed {
            self.note_dirty = true;
            self.note_edited_at = Some(Instant::now());
        }

        if commit_add {
            self.t3_commit_add();
        }
        if toggle_more {
            self.tasks_expanded = !self.tasks_expanded;
        }
        if toggle_done {
            self.done_collapsed = !self.done_collapsed;
        }
        if let Some((id, next)) = cycle_task {
            if let Some(prev) = self.db.task_by_id(id).ok().flatten() {
                if self.db.patch_task(id, None, None, Some(&next)).is_ok() {
                    self.set_undo(UndoAction::Task(prev), "task state changed");
                    self.reload_tasks();
                    self.reload_timer();
                }
            }
        }
        if let Some((id, pos)) = open_menu {
            self.task_menu = Some((id, self.clamp_menu_pos(ui.ctx(), pos, 180.0, 190.0)));
        }
        if let Some(id) = delete_task {
            let prev = self
                .db
                .task_by_id(id)
                .ok()
                .flatten()
                .or_else(|| self.tasks.iter().find(|t| t.id == id).cloned());
            if self.db.delete_task(id).is_ok() {
                if let Some(prev) = prev {
                    self.set_undo(UndoAction::Task(prev), "task deleted");
                }
                self.reload_tasks();
                if self.edit_id == Some(id) {
                    self.edit_id = None;
                }
            }
        }
        if let Some(id) = open_edit {
            if self.edit_id == Some(id) {
                self.edit_id = None;
            } else if let Some(task) = self.tasks.iter().find(|t| t.id == id).cloned() {
                self.edit_id = Some(id);
                self.edit_text = task.text.clone();
                self.edit_details = task.details.clone();
            }
        }
        if let Some(id) = save_edit {
            if let Some(prev) = self.tasks.iter().find(|t| t.id == id).cloned() {
                if self
                    .db
                    .patch_task(id, Some(&self.edit_text), Some(&self.edit_details), None)
                    .is_ok()
                {
                    self.set_undo(UndoAction::Task(prev), "task updated");
                    self.reload_tasks();
                    self.edit_saved_until = Some(Instant::now());
                }
            }
        }
        if let Some(from) = drag_started {
            self.drag_task = Some(from);
        }
        if let Some(to) = drag_target {
            if self.drag_task.is_some() {
                self.drag_target = Some(to);
            }
        }
        if ui.input(|i| i.pointer.any_released()) {
            if let (Some(from), Some(to)) = (self.drag_task, self.drag_target) {
                if from != to {
                    let mut order: Vec<i64> = self
                        .tasks
                        .iter()
                        .filter(|t| !t.is_done())
                        .map(|t| t.id)
                        .collect();
                    if let (Some(f), Some(t)) = (
                        order.iter().position(|id| *id == from),
                        order.iter().position(|id| *id == to),
                    ) {
                        let before = order.clone();
                        let id = order.remove(f);
                        order.insert(t, id);
                        if self.db.reorder_tasks(&order).is_ok() {
                            self.set_undo(UndoAction::TaskOrder(before), "tasks reordered");
                            self.reload_tasks();
                        }
                    }
                }
            }
            self.drag_task = None;
            self.drag_target = None;
        }
    }

    fn t3_commit_add(&mut self) {
        let text = self.add_text.trim().to_string();
        if text.is_empty() {
            return;
        }
        if self.db.add_task(&text, "").is_ok() {
            self.reload_tasks();
            self.add_text.clear();
            self.add_open = false;
            self.add_focus = false;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn t3_task_row(
        &self,
        ui: &mut Ui,
        task: &Task,
        is_done: bool,
        editing: bool,
        cycle: &mut Option<(i64, String)>,
        menu: &mut Option<(i64, Pos2)>,
        delete: &mut Option<i64>,
        edit: &mut Option<i64>,
        drag_started: &mut Option<i64>,
        drag_target: &mut Option<i64>,
    ) -> bool {
        let width = ui.available_width();
        let h = theme::skin().row_h;
        let (row, response) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click_and_drag());
        let hovered = response.hovered() || response.contains_pointer();
        let t = ui.ctx().animate_bool_with_time(
            response.id.with("hov"),
            hovered || editing,
            0.12,
        );
        if t > 0.0 {
            let target = if editing {
                theme::selected()
            } else {
                theme::hover_fill()
            };
            ui.painter()
                .rect_filled(row, 0.0, Color32::TRANSPARENT.lerp_to_gamma(target, t));
        }
        if response.drag_started() {
            *drag_started = Some(task.id);
        }
        if hovered {
            *drag_target = Some(task.id);
        }
        if response.secondary_clicked() {
            let pos = ui.ctx().pointer_latest_pos().unwrap_or(row.center());
            *menu = Some((task.id, pos));
        }
        // state glyph
        let center = Pos2::new(row.left() + 24.0, row.center().y);
        let glyph_rect = Rect::from_center_size(center, Vec2::splat(26.0));
        let glyph = ui.interact(glyph_rect, ui.id().with(("t3-glyph", task.id)), Sense::click());
        let g_hover = glyph.hovered();
        match task.state.as_str() {
            "doing" => {
                let r = 7.5;
                ui.painter().circle_stroke(
                    center,
                    r,
                    Stroke::new(1.5_f32, theme::accent()),
                );
                ui.painter()
                    .circle_filled(center, 3.5, if g_hover { theme::accent_hover() } else { theme::accent() });
            }
            "done" => {
                ui.painter()
                    .circle_filled(center, 8.0, theme::success());
                icon_at(ui.painter(), "check", center, 11.0, Color32::from_rgb(0x0e, 0x0e, 0x10));
            }
            _ => {
                ui.painter().circle_stroke(
                    center,
                    7.5,
                    Stroke::new(
                        1.5_f32,
                        if g_hover {
                            theme::text_muted()
                        } else {
                            theme::text_faint()
                        },
                    ),
                );
            }
        }
        if glyph.clicked() {
            let next = match task.state.as_str() {
                "todo" => "doing",
                "doing" => "done",
                _ => "todo",
            };
            *cycle = Some((task.id, next.to_string()));
        }
        if g_hover {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        // text
        let text_left = row.left() + 44.0;
        let (text_color, family) = if is_done {
            (theme::text_faint(), theme::regular_family())
        } else if task.state == "doing" {
            (theme::ink(), theme::medium_family())
        } else {
            (theme::ink(), theme::regular_family())
        };
        let galley = ui.painter().layout_no_wrap(
            task.text.clone(),
            FontId::new(13.0, family),
            text_color,
        );
        let text_rect = Rect::from_min_size(
            Pos2::new(text_left, row.center().y - galley.size().y / 2.0),
            galley.size(),
        );
        let clip_rect = Rect::from_min_max(
            Pos2::new(row.left() + 44.0, row.top()),
            Pos2::new(row.right() - 100.0, row.bottom()),
        );
        let clipped = ui.painter().with_clip_rect(clip_rect);
        clipped.galley(text_rect.min, galley.clone(), text_color);
        if is_done {
            let mid = text_rect.center().y;
            clipped.line_segment(
                [Pos2::new(text_rect.left(), mid), Pos2::new(text_rect.right(), mid)],
                Stroke::new(1.0_f32, theme::text_faint()),
            );
        }
        if !task.details.is_empty() {
            icon_at(
                &clipped,
                "pencil",
                Pos2::new(text_rect.right() + 14.0, row.center().y),
                13.0,
                theme::text_faint(),
            );
        }
        // actions on hover: edit, kebab, x  (right aligned)
        let actions_visible = hovered && !editing;
        let mut ax = row.right() - 16.0 - 13.0;
        let x_rect = Rect::from_center_size(Pos2::new(ax, row.center().y), Vec2::splat(26.0));
        ax -= 28.0;
        let k_rect = Rect::from_center_size(Pos2::new(ax, row.center().y), Vec2::splat(26.0));
        ax -= 28.0;
        let e_rect = Rect::from_center_size(Pos2::new(ax, row.center().y), Vec2::splat(26.0));
        let x_resp = ui.interact(x_rect, ui.id().with(("t3-del", task.id)), Sense::click());
        let k_resp = ui.interact(k_rect, ui.id().with(("t3-kebab", task.id)), Sense::click());
        let e_resp = ui.interact(e_rect, ui.id().with(("t3-edit", task.id)), Sense::click());
        if actions_visible || x_resp.hovered() || k_resp.hovered() || e_resp.hovered() {
            for (r, resp, name, danger) in [
                (x_rect, &x_resp, "x", true),
                (k_rect, &k_resp, "kebab", false),
                (e_rect, &e_resp, "pencil", false),
            ] {
                if resp.hovered() {
                    ui.painter().rect_filled(
                        r,
                        theme::skin().radius_sm,
                        if danger {
                            theme::error_soft()
                        } else {
                            theme::selected()
                        },
                    );
                }
                let color = if resp.hovered() {
                    if danger {
                        theme::error()
                    } else {
                        theme::ink()
                    }
                } else {
                    theme::text_faint()
                };
                let sz = if name == "kebab" { 14.0 } else { 13.0 };
                icon_at(ui.painter(), name, r.center(), sz, color);
            }
        }
        if actions_visible {
            if x_resp.clicked() {
                *delete = Some(task.id);
            }
            if k_resp.clicked() {
                *menu = Some((task.id, Pos2::new(k_rect.left(), k_rect.bottom() + 4.0)));
            }
            if e_resp.clicked() {
                *edit = Some(task.id);
            }
        }
        let mut hit_rect = text_rect;
        hit_rect.set_right(hit_rect.right().min(row.right() - 100.0));
        let text_resp = ui.interact(
            hit_rect,
            ui.id().with(("t3-text", task.id)),
            Sense::click_and_drag(),
        );
        if text_resp.drag_started() {
            *drag_started = Some(task.id);
        }
        if text_resp.clicked() {
            *edit = Some(task.id);
        }
        if text_resp.hovered() || glyph.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        hovered
    }

    /// Inline task editor block; returns true when Save clicked.
    fn t3_task_editor_inline(&mut self, ui: &mut Ui, _task: &Task) -> bool {
        let mut save = false;
        let mut close = false;
        let width = ui.available_width();
        egui::Frame::new()
            .fill(theme::raised())
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(theme::t("text", 11.0).color(theme::text_muted()));
                t3_text_input(ui, 0.0, &mut self.edit_text, None, "");
                ui.label(theme::t("details", 11.0).color(theme::text_muted()));
                let edit = ui.add(
                    egui::TextEdit::multiline(&mut self.edit_details)
                        .hint_text("notes, commands, links...")
                        .desired_width(f32::INFINITY)
                        .desired_rows(3)
                        .font(theme::regular_font(13.0)),
                );
                let _ = edit;
                ui.horizontal(|ui| {
                    if btn_sm(ui, "Save", BtnKind::Primary) {
                        save = true;
                    }
                    if btn_sm(ui, "Close", BtnKind::Ghost) {
                        close = true;
                    }
                    if self
                        .edit_saved_until
                        .map(|t| t.elapsed() < Duration::from_millis(1200))
                        .unwrap_or(false)
                    {
                        ui.label(theme::t("saved ✓", 11.0).color(theme::text_faint()));
                    }
                });
            });
        if close {
            self.edit_id = None;
        }
        save
    }

    // -------------------------------------------------------------- timer

    fn t3_view_timer(&mut self, ui: &mut Ui) {
        let remaining = self.remaining_ms();
        let running = self.pomo.running;
        let ended = self.pomo.ended;
        let phase_text = if ended {
            format!("{} done", self.pomo.phase)
        } else {
            self.pomo.phase.clone()
        };
        let blink = ui.input(|i| i.time * 3.2).sin() > -0.3;
        let card_w = ui.available_width().min(420.0);
        let top = ((ui.ctx().screen_rect().height() - 40.0 - 300.0) / 2.0).max(12.0);
        ui.add_space(top);
        ui.horizontal(|ui| {
            let off = ((ui.available_width() - card_w) / 2.0).max(0.0);
            ui.add_space(off);
            ui.vertical(|ui| {
                ui.set_width(card_w);
                let mut toggle = false;
                let mut reset = false;
                let mut skip = false;
                let mut open_settings = false;
                egui::Frame::new()
                    .fill(theme::surface())
                    .stroke(Stroke::new(1.0_f32, theme::border()))
                    .corner_radius(theme::skin().radius_md)
                    .inner_margin(egui::Margin::symmetric(24, 20))
                    .show(ui, |ui| {
                        ui.set_width(card_w - 48.0);
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                        ui.horizontal(|ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_btn(ui, "settings", false, Some("Timer settings")) {
                                    open_settings = true;
                                }
                            });
                        });
                        ui.vertical_centered(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                            let (chip_color, chip_soft) = if ended {
                                (theme::text_muted(), theme::hover_fill())
                            } else if self.pomo.phase == "break" {
                                (theme::warning(), theme::warning_soft())
                            } else {
                                (theme::accent_hover(), theme::accent_soft())
                            };
                            chip(ui, &phase_text.to_lowercase(), chip_color, chip_soft);
                            ui.add_space(14.0);
                            let clock_color = if ended {
                                if blink {
                                    theme::error()
                                } else {
                                    theme::text_faint()
                                }
                            } else {
                                theme::ink()
                            };
                            let text = views::fmt_clock(remaining);
                            let size = 56.0_f32;
                            let cell = (size * 0.62).ceil();
                            let total = cell * text.chars().count() as f32;
                            let galley = ui.painter().layout_no_wrap(
                                text.clone(),
                                FontId::new(size, theme::bold_family()),
                                clock_color,
                            );
                            let height = galley.size().y.max(size);
                            let (r, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), height),
                                Sense::hover(),
                            );
                            let x0 = r.center().x - total / 2.0;
                            let digit_font =
                                FontId::new(size, theme::bold_family());
                            for (i, ch) in text.chars().enumerate() {
                                let g = ui.painter().layout_no_wrap(
                                    ch.to_string(),
                                    digit_font.clone(),
                                    clock_color,
                                );
                                let cx = x0 + cell * i as f32 + cell / 2.0;
                                ui.painter().galley(
                                    Pos2::new(cx - g.size().x / 2.0, r.top() + (height - g.size().y) / 2.0),
                                    g,
                                    clock_color,
                                );
                            }
                            ui.add_space(16.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let total_w = 102.0 + 90.0 + 88.0 + 16.0;
                                ui.add_space(((ui.available_width() - total_w) / 2.0).max(0.0));
                                let (label, icon_name) = if running {
                                    ("Pause", "pause")
                                } else if ended || remaining <= 0 {
                                    ("Start next", "play")
                                } else {
                                    ("Start", "play")
                                };
                                if btn_w(ui, label, BtnKind::Primary, Some(icon_name), 102.0) {
                                    toggle = true;
                                }
                                let mut reset_done = false;
                                {
                                    // Reset button
                                    let (r, resp) = ui.allocate_exact_size(
                                        Vec2::new(90.0, 30.0),
                                        Sense::click(),
                                    );
                                    let h = resp.hovered();
                                    ui.painter().rect_filled(
                                        r,
                                        theme::skin().radius_sm,
                                        if h {
                                            theme::hover_fill()
                                        } else {
                                            Color32::from_rgba_unmultiplied(255, 255, 255, 8)
                                        },
                                    );
                                    ui.painter().rect_stroke(
                                        r,
                                        theme::skin().radius_sm,
                                        Stroke::new(
                                            1.0_f32,
                                            if h {
                                                theme::input_border()
                                            } else {
                                                theme::border()
                                            },
                                        ),
                                        StrokeKind::Inside,
                                    );
                                    let color = theme::ink();
                                    let g = ui.painter().layout_no_wrap(
                                        "Reset".into(),
                                        FontId::new(13.0, theme::regular_family()),
                                        color,
                                    );
                                    let tw = 14.0 + 6.0 + g.size().x;
                                    let sx = r.center().x - tw / 2.0;
                                    icon_at(
                                        ui.painter(),
                                        "reset",
                                        Pos2::new(sx + 7.0, r.center().y),
                                        14.0,
                                        color,
                                    );
                                    ui.painter().galley(
                                        Pos2::new(sx + 20.0, r.center().y - g.size().y / 2.0),
                                        g,
                                        color,
                                    );
                                    if h {
                                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                    }
                                    if resp.clicked() {
                                        reset_done = true;
                                    }
                                }
                                if reset_done {
                                    reset = true;
                                }
                                if btn_w(ui, "Skip", BtnKind::Secondary, Some("skip"), 88.0) {
                                    skip = true;
                                }
                            });
                            ui.add_space(16.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                let a = ui.painter().layout_no_wrap(
                                    "today ".into(),
                                    FontId::new(12.0, theme::regular_family()),
                                    theme::text_muted(),
                                );
                                let val = views::fmt_hm(self.pomo.today_focused_min);
                                let b = ui.painter().layout_no_wrap(
                                    val,
                                    FontId::new(12.0, theme::bold_family()),
                                    theme::ink(),
                                );
                                let total = a.size().x + b.size().x;
                                ui.add_space(((ui.available_width() - total) / 2.0).max(0.0));
                                ui.label(theme::t("today ", 12.0).color(theme::text_muted()));
                                ui.label(theme::b(
                                    views::fmt_hm(self.pomo.today_focused_min),
                                    12.0,
                                )
                                .color(theme::ink()));
                            });
                        });
                    });
                if open_settings {
                    self.settings_open = !self.settings_open;
                    if self.settings_open {
                        self.settings_opened_frame = self.frames;
                        self.cfg_focus = self.pomo.focus_min.to_string();
                        self.cfg_break = self.pomo.break_min.to_string();
                        self.cfg_auto = self.pomo.auto_next;
                    }
                }
                if toggle {
                    let action = if running {
                        PomoAction::Pause
                    } else {
                        PomoAction::Start
                    };
                    let _ = self.db.pomo_action(action);
                    self.reload_timer();
                    self.reload_tasks();
                }
                if reset {
                    let _ = self.db.pomo_action(PomoAction::Reset);
                    self.reload_timer();
                }
                if skip {
                    let _ = self.db.pomo_action(PomoAction::Skip);
                    self.reload_timer();
                }
            });
        });
    }

    // -------------------------------------------------------------- toast

    fn t3_toast_window(&mut self, ctx: &egui::Context) {
        let Some(toast) = &self.toast else {
            return;
        };
        if toast.at.elapsed() > std::time::Duration::from_secs(5) {
            self.toast = None;
            self.last_undo = None;
            return;
        }
        let text = toast.text.clone();
        let can_undo = toast.undo;
        let mut clicked = false;
        egui::Area::new(egui::Id::new("t3-toast"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -20.0])
            .show(ctx, |ui| {
                let bg = ui.painter().add(Shape::Noop);
                let inner = egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(16, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            ui.label(theme::t(text, 13.0).color(theme::ink()));
                            if can_undo {
                                let galley = ui.painter().layout_no_wrap(
                                    "Undo".into(),
                                    FontId::new(13.0, theme::medium_family()),
                                    theme::accent_hover(),
                                );
                                let (r, resp) = ui.allocate_exact_size(
                                    Vec2::new(galley.size().x + 20.0, 28.0),
                                    Sense::click(),
                                );
                                if resp.hovered() {
                                    ui.painter().rect_filled(
                                        r,
                                        14.0,
                                        theme::accent_soft(),
                                    );
                                }
                                ui.painter().galley(
                                    Pos2::new(
                                        r.center().x - galley.size().x / 2.0,
                                        r.center().y - galley.size().y / 2.0,
                                    ),
                                    galley,
                                    theme::accent_hover(),
                                );
                                if resp.hovered() {
                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                }
                                if resp.clicked() {
                                    clicked = true;
                                }
                            }
                        });
                    });
                let rect = inner.response.rect;
                let mut shapes = Vec::new();
                for (off, alpha) in [(12.0_f32, 30_u8), (5.0, 44)] {
                    shapes.push(Shape::rect_filled(
                        rect.translate(Vec2::new(0.0, off)),
                        20.0,
                        Color32::from_rgba_unmultiplied(0, 0, 0, alpha),
                    ));
                }
                shapes.push(Shape::rect_filled(rect, 20.0, theme::overlay()));
                shapes.push(Shape::rect_stroke(
                    rect,
                    20.0,
                    Stroke::new(1.0_f32, theme::border_strong()),
                    StrokeKind::Inside,
                ));
                ui.painter().set(bg, Shape::Vec(shapes));
            });
        if clicked {
            self.perform_undo();
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
}

fn t3_wc_button(ui: &mut Ui, kind: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    let hover = response.hovered();
    if hover {
        let fill = if kind == "close" {
            theme::error()
        } else {
            theme::hover_fill()
        };
        ui.painter().rect_filled(rect, theme::skin().radius_sm, fill);
    }
    let color = if hover && kind == "close" {
        Color32::WHITE
    } else if hover {
        theme::ink()
    } else {
        theme::text_muted()
    };
    icon_at(
        ui.painter(),
        kind,
        rect.center(),
        if kind == "x" { 14.0 } else { 13.0 },
        color,
    );
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.clicked()
}

fn t3_timer_pill(ui: &mut Ui, phase: &str, clock: &str, running: bool) -> bool {
    let phase = phase.to_lowercase();
    let pf = FontId::new(12.0, theme::medium_family());
    let cf = FontId::new(12.0, theme::medium_family());
    let pg = ui
        .painter()
        .layout_no_wrap(phase.clone(), pf.clone(), theme::text_muted());
    let cg = ui
        .painter()
        .layout_no_wrap(clock.to_owned(), cf.clone(), theme::ink());
    let w = 10.0 + 6.0 + 6.0 + pg.size().x + 8.0 + cg.size().x + 12.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::click());
    let hover = response.hovered();
    ui.painter().rect_filled(
        rect,
        12.0,
        if running {
            Color32::from_rgba_unmultiplied(255, 255, 255, 16)
        } else if hover {
            theme::selected()
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 10)
        },
    );
    ui.painter().rect_stroke(
        rect,
        12.0,
        Stroke::new(
            1.0_f32,
            if running {
                theme::accent()
            } else {
                theme::border()
            },
        ),
        StrokeKind::Inside,
    );
    let dot_color = if running {
        theme::accent()
    } else {
        theme::text_faint()
    };
    ui.painter()
        .circle_filled(Pos2::new(rect.left() + 13.0, rect.center().y), 3.0, dot_color);
    let pcolor = if running {
        theme::ink()
    } else {
        theme::text_muted()
    };
    let pg_w = pg.size().x;
    let pg = ui.painter().layout_no_wrap(phase, pf, pcolor);
    ui.painter().galley(
        Pos2::new(rect.left() + 22.0, rect.center().y - pg.size().y / 2.0),
        pg,
        pcolor,
    );
    let cx = rect.left() + 22.0 + pg_w + 8.0;
    let cg2 = ui.painter().layout_no_wrap(clock.to_owned(), cf, theme::ink());
    ui.painter().galley(
        Pos2::new(cx, rect.center().y - cg2.size().y / 2.0),
        cg2,
        theme::ink(),
    );
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.clicked()
}

fn t3_nav_item(
    ui: &mut Ui,
    label: &str,
    icon_name: &str,
    badge: Option<&str>,
    active: bool,
    narrow: bool,
) -> bool {
    let width = ui.available_width();
    let h = if narrow { 36.0 } else { 34.0 };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click());
    let hover = response.hovered();
    let t = ui.ctx().animate_bool_with_time(
        response.id.with("bg"),
        active || hover,
        0.12,
    );
    let target_fill = if active {
        theme::selected()
    } else {
        theme::hover_fill()
    };
    if t > 0.0 {
        ui.painter().rect_filled(
            rect,
            theme::skin().radius_md,
            Color32::TRANSPARENT.lerp_to_gamma(target_fill, t),
        );
    }
    if active {
        let bar = Rect::from_min_size(
            Pos2::new(rect.left() - if narrow { 6.0 } else { 8.0 }, rect.center().y - 9.0),
            Vec2::new(2.0, 18.0),
        );
        ui.painter().rect_filled(bar, 1.0, theme::accent());
    }
    let color = theme::text_muted().lerp_to_gamma(theme::ink(), t);
    if narrow {
        icon_at(ui.painter(), icon_name, rect.center(), 17.0, color);
    } else {
        icon_at(
            ui.painter(),
            icon_name,
            Pos2::new(rect.left() + 18.0, rect.center().y),
            16.0,
            color,
        );
        let galley = ui.painter().layout_no_wrap(
            label.to_owned(),
            FontId::new(
                13.0,
                if active {
                    theme::medium_family()
                } else {
                    theme::regular_family()
                },
            ),
            color,
        );
        ui.painter().galley(
            Pos2::new(rect.left() + 36.0, rect.center().y - galley.size().y / 2.0),
            galley,
            color,
        );
        if let Some(badge) = badge {
            let bg = ui.painter().layout_no_wrap(
                badge.to_owned(),
                FontId::new(11.0, theme::regular_family()),
                theme::text_faint(),
            );
            let bw = bg.size().x + 14.0;
            let br = Rect::from_center_size(
                Pos2::new(rect.right() - 10.0 - bw / 2.0, rect.center().y),
                Vec2::new(bw, 18.0),
            );
            ui.painter()
                .rect_filled(br, 9.0, Color32::from_rgba_unmultiplied(255, 255, 255, 10));
            ui.painter().galley(
                Pos2::new(br.center().x - bg.size().x / 2.0, br.center().y - bg.size().y / 2.0),
                bg,
                theme::text_faint(),
            );
        }
    }
    let response = response.on_hover_text(label.to_owned());
    if hover || active {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.clicked()
}

fn t3_text_input(
    ui: &mut Ui,
    width: f32,
    value: &mut String,
    hint: Option<&str>,
    label: &str,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if !label.is_empty() {
            ui.label(theme::t(label, 11.0).color(theme::text_muted()));
        }
        let w = if width > 0.0 { width } else { ui.available_width() };
        t3_input_box(ui, w, |ui| {
            let mut te = egui::TextEdit::singleline(value)
                .desired_width(f32::INFINITY)
                .frame(false)
                .font(theme::regular_font(13.0));
            if let Some(h) = hint {
                te = te.hint_text(h);
            }
            let resp = ui.add(te);
            if resp.changed() {
                changed = true;
            }
            resp
        });
    });
    changed
}

fn t3_input_box(
    ui: &mut Ui,
    width: f32,
    add: impl FnOnce(&mut Ui) -> egui::Response,
) -> egui::Response {
    let bg_idx = ui.painter().add(Shape::Noop);
    let inner = egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 8))
        .corner_radius(theme::skin().radius_sm)
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
            add(ui)
        });
    let rect = inner.response.rect;
    let resp = inner.inner;
    let focused = resp.has_focus();
    let hovered = resp.hovered() || inner.response.hovered();
    let r = theme::skin().radius_sm;
    let stroke = if focused {
        Stroke::new(1.0_f32, theme::accent())
    } else if hovered {
        Stroke::new(1.0_f32, theme::input_border())
    } else {
        Stroke::new(1.0_f32, theme::border())
    };
    let mut shapes = vec![Shape::rect_stroke(rect, r, stroke, StrokeKind::Inside)];
    if focused {
        shapes.push(Shape::rect_stroke(
            rect.expand(2.0),
            r + 2.0,
            Stroke::new(2.0_f32, theme::accent_soft()),
            StrokeKind::Outside,
        ));
    }
    ui.painter().set(bg_idx, Shape::Vec(shapes));
    resp
}

fn icon_btn_rect(ui: &mut Ui, rect: Rect, name: &str, danger: bool, tip: &str) -> bool {
    icon_btn_rect_vis(ui, rect, name, danger, tip, true)
}

/// Register the interaction even when the button is only shown on hover, so
/// the row underneath does not lose its hover state and flicker.
fn icon_btn_rect_vis(
    ui: &mut Ui,
    rect: Rect,
    name: &str,
    danger: bool,
    tip: &str,
    visible: bool,
) -> bool {
    let id = ui.id().with((
        "t3ib",
        name,
        rect.left() as i32,
        rect.top() as i32,
    ));
    let resp = ui.interact(rect, id, Sense::click());
    let hover = resp.hovered();
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hov"), hover, 0.12);
    if visible || t > 0.0 {
        if t > 0.0 {
            let target = if danger {
                theme::error_soft()
            } else {
                theme::selected()
            };
            ui.painter().rect_filled(
                rect,
                theme::skin().radius_sm,
                Color32::TRANSPARENT.lerp_to_gamma(target, t),
            );
        }
        let color = if hover {
            if danger {
                theme::error()
            } else {
                theme::ink()
            }
        } else {
            theme::text_faint()
        };
        icon_at(ui.painter(), name, rect.center(), 14.0, color);
    }
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.on_hover_text(tip.to_owned()).clicked()
}

/// A simple labelled row inside a Settings card with a bottom separator.
fn setting_row(ui: &mut Ui, title: &str, desc: &str, right: impl FnOnce(&mut Ui)) -> bool {
    let width = ui.available_width();
    let inner = egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(16, 10))
        .show(ui, |ui| {
            ui.set_width(width - 32.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - 280.0).max(120.0));
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(theme::m(title, 13.0).color(theme::ink()));
                    ui.label(theme::t(desc, 12.0).color(theme::text_muted()));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        right(ui);
                    });
                });
            });
        });
    let rect = inner.response.rect;
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0_f32, theme::border()),
    );
    true
}

impl App {
    // -------------------------------------------------------------- tracker

    fn t3_view_tracker(&mut self, ui: &mut Ui) {
        if self.tracker.is_none() {
            self.reload_tracker();
        }
        let payload = self.tracker.clone().unwrap_or_default();
        let n: usize = payload.groups.iter().map(|g| g.subjects.len()).sum();
        let doing: usize = payload
            .groups
            .iter()
            .flat_map(|g| g.subjects.iter())
            .filter(|s| s.state == "doing")
            .count();
        let mut add_group = false;
        page_header(
            ui,
            "Tracker",
            &format!("{n} subjects · {doing} in progress"),
            |ui| {
                if btn(ui, "Add group", BtnKind::Primary, Some("plus")) {
                    add_group = true;
                }
            },
        );
        ui.add_space(20.0);
        if add_group {
            self.open_prompt(
                DialogKind::AddGroup,
                "add group",
                "group name (e.g. stream processing)",
                "",
            );
        }
        if payload.groups.is_empty() {
            card(ui, |ui| {
                let (r, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 56.0), Sense::hover());
                ui.painter().text(
                    Pos2::new(r.left() + 16.0, r.center().y),
                    Align2::LEFT_CENTER,
                    "no groups yet, hit + to add one (e.g. stream processing)",
                    FontId::new(13.0, theme::regular_family()),
                    theme::text_faint(),
                );
            });
            return;
        }
        for group in &payload.groups {
            self.t3_group_card(ui, group);
        }
        if ui.input(|i| i.pointer.any_released()) {
            if let (Some(from), Some(to)) = (self.drag_group, self.drag_group_target) {
                if from != to {
                    let mut order: Vec<i64> = payload.groups.iter().map(|g| g.id).collect();
                    if let (Some(f), Some(t)) = (
                        order.iter().position(|id| *id == from),
                        order.iter().position(|id| *id == to),
                    ) {
                        let before = order.clone();
                        let id = order.remove(f);
                        order.insert(t, id);
                        if self.db.reorder_groups(&order).is_ok() {
                            self.set_undo(UndoAction::GroupOrder(before), "groups reordered");
                            self.reload_tracker();
                        }
                    }
                }
            }
            if let (Some((gid, from)), Some(to)) = (self.drag_subject, self.drag_subject_target) {
                if from != to {
                    let mut order: Vec<i64> = payload
                        .groups
                        .iter()
                        .find(|g| g.id == gid)
                        .map(|g| g.subjects.iter().map(|s| s.id).collect())
                        .unwrap_or_default();
                    if let (Some(f), Some(t)) = (
                        order.iter().position(|id| *id == from),
                        order.iter().position(|id| *id == to),
                    ) {
                        let before = order.clone();
                        let id = order.remove(f);
                        order.insert(t, id);
                        if self.db.reorder_subjects(&order).is_ok() {
                            self.set_undo(UndoAction::SubjectOrder(before), "subjects reordered");
                            self.reload_tracker();
                        }
                    }
                }
            }
            self.drag_group = None;
            self.drag_group_target = None;
            self.drag_subject = None;
            self.drag_subject_target = None;
        }
    }

    fn t3_group_card(&mut self, ui: &mut Ui, group: &TrackerGroup) {
        ui.add_space(8.0);
        card(ui, |ui| {
            let width = ui.available_width();
            let (hrect, _hresp) = ui.allocate_exact_size(Vec2::new(width, 44.0), Sense::hover());
            let dragging = self.drag_group == Some(group.id);
            let drop_target = self.drag_group_target == Some(group.id)
                && self.drag_group.is_some()
                && self.drag_group != Some(group.id);
            if dragging || drop_target {
                ui.painter()
                    .rect_filled(hrect, 0.0, theme::row_drag());
            }
            if drop_target {
                ui.painter().line_segment(
                    [hrect.left_top(), hrect.right_top()],
                    Stroke::new(2.0_f32, theme::accent()),
                );
            }
            ui.painter().line_segment(
                [hrect.left_bottom(), hrect.right_bottom()],
                Stroke::new(1.0_f32, theme::border()),
            );

            let grip_rect = Rect::from_center_size(
                Pos2::new(hrect.left() + 22.0, hrect.center().y),
                Vec2::new(24.0, 30.0),
            );
            let grip = ui.interact(
                grip_rect,
                ui.id().with(("t3-grip", group.id)),
                Sense::click_and_drag(),
            );
            if grip.drag_started() {
                self.drag_group = Some(group.id);
            }
            if self.drag_group.is_some() && grip.hovered() {
                self.drag_group_target = Some(group.id);
            }
            icon_at(ui.painter(), "grip", grip_rect.center(), 14.0, theme::text_faint());
            if grip.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }

            let collapsed = !self.group_expanded.contains(&group.id);
            let caret_rect = Rect::from_center_size(
                Pos2::new(hrect.left() + 44.0, hrect.center().y),
                Vec2::splat(26.0),
            );
            let caret = ui.interact(
                caret_rect,
                ui.id().with(("t3-gcaret", group.id)),
                Sense::click(),
            );
            if caret.hovered() {
                ui.painter().rect_filled(
                    caret_rect,
                    theme::skin().radius_sm,
                    theme::selected(),
                );
            }
            icon_at(
                ui.painter(),
                if collapsed { "chev-right" } else { "chev-down" },
                caret_rect.center(),
                14.0,
                if caret.hovered() {
                    theme::ink()
                } else {
                    theme::text_muted()
                },
            );
            if caret.clicked() {
                if collapsed {
                    self.group_expanded.insert(group.id);
                } else {
                    self.group_expanded.remove(&group.id);
                }
                self.save_tracker_collapse();
            }
            if caret.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }

            let ng = ui.painter().layout_no_wrap(
                group.name.clone(),
                FontId::new(13.0, theme::bold_family()),
                theme::ink(),
            );
            let name_rect = Rect::from_min_size(
                Pos2::new(hrect.left() + 64.0, hrect.center().y - ng.size().y / 2.0),
                ng.size(),
            );
            ui.painter().galley(name_rect.min, ng, theme::ink());
            let name_resp = ui.interact(
                name_rect,
                ui.id().with(("t3-gname", group.id)),
                Sense::click_and_drag(),
            );
            if name_resp.drag_started() {
                self.drag_group = Some(group.id);
            }
            if self.drag_group.is_some() && name_resp.hovered() {
                self.drag_group_target = Some(group.id);
            }
            if name_resp.clicked() {
                self.open_prompt(
                    DialogKind::RenameGroup(group.id),
                    "rename group",
                    "name",
                    &group.name,
                );
            }
            if name_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Text);
            }
            let pct = group
                .pct
                .map(|p| format!("{p}%"))
                .unwrap_or_else(|| "–".into());
            let meta = format!("{pct} · {}/{} done", group.done, group.count);
            let mg = ui.painter().layout_no_wrap(
                meta,
                FontId::new(12.0, theme::regular_family()),
                theme::text_muted(),
            );
            ui.painter().galley(
                Pos2::new(name_rect.right() + 10.0, hrect.center().y - mg.size().y / 2.0),
                mg,
                theme::text_muted(),
            );

            let del_rect = Rect::from_center_size(
                Pos2::new(hrect.right() - 24.0, hrect.center().y),
                Vec2::splat(26.0),
            );
            let ren_rect = del_rect.translate(Vec2::new(-28.0, 0.0));
            let add_rect = ren_rect.translate(Vec2::new(-28.0, 0.0));
            if icon_btn_rect(ui, add_rect, "plus", false, "Add subject") {
                self.add_subject_group = Some(group.id);
                self.add_subject_focus = true;
                self.add_subject_text.clear();
            }
            if icon_btn_rect(ui, ren_rect, "pencil", false, "Rename group") {
                self.open_prompt(
                    DialogKind::RenameGroup(group.id),
                    "rename group",
                    "name",
                    &group.name,
                );
            }
            if icon_btn_rect(ui, del_rect, "x", true, "Delete group") {
                self.open_prompt(
                    DialogKind::ConfirmDeleteGroup(group.id),
                    "delete group",
                    &format!(
                        "delete \"{}\" and its {} subject{}?",
                        group.name,
                        group.subjects.len(),
                        if group.subjects.len() == 1 { "" } else { "s" }
                    ),
                    "",
                );
            }

            if collapsed {
                return;
            }
            let open: Vec<_> = group
                .subjects
                .iter()
                .filter(|s| !matches!(s.state.as_str(), "done" | "dropped" | "paused"))
                .cloned()
                .collect();
            let hold: Vec<_> = group
                .subjects
                .iter()
                .filter(|s| s.state == "paused")
                .cloned()
                .collect();
            let done: Vec<_> = group
                .subjects
                .iter()
                .filter(|s| s.state == "done")
                .cloned()
                .collect();
            let dropped: Vec<_> = group
                .subjects
                .iter()
                .filter(|s| s.state == "dropped")
                .cloned()
                .collect();
            for s in &open {
                self.t3_subject_row(ui, group.id, s);
            }
            if !hold.is_empty() {
                if disclosure(ui, &format!("on hold ({})", hold.len()), !self.hold_collapsed) {
                    self.hold_collapsed = !self.hold_collapsed;
                    self.save_tracker_collapse();
                }
                if !self.hold_collapsed {
                    for s in &hold {
                        self.t3_subject_row(ui, group.id, s);
                    }
                }
            }
            if !done.is_empty() {
                if disclosure(ui, &format!("done ({})", done.len()), !self.done_collapsed_trk) {
                    self.done_collapsed_trk = !self.done_collapsed_trk;
                    self.save_tracker_collapse();
                }
                if !self.done_collapsed_trk {
                    for s in &done {
                        self.t3_subject_row(ui, group.id, s);
                    }
                }
            }
            if !dropped.is_empty() {
                if disclosure(ui, &format!("dropped ({})", dropped.len()), !self.drop_collapsed) {
                    self.drop_collapsed = !self.drop_collapsed;
                    self.save_tracker_collapse();
                }
                if !self.drop_collapsed {
                    for s in &dropped {
                        self.t3_subject_row(ui, group.id, s);
                    }
                }
            }
            // add subject row
            if self.add_subject_group == Some(group.id) {
                let width = ui.available_width();
                let (row, _) =
                    ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::hover());
                icon_at(
                    ui.painter(),
                    "plus",
                    Pos2::new(row.left() + 24.0, row.center().y),
                    13.0,
                    theme::text_faint(),
                );
                let edit_rect = Rect::from_min_max(
                    Pos2::new(row.left() + 44.0, row.top()),
                    Pos2::new(row.right() - 70.0, row.bottom()),
                );
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(edit_rect)
                        .layout(Layout::left_to_right(Align::Center)),
                );
                let edit = child.add(
                    egui::TextEdit::singleline(&mut self.add_subject_text)
                        .hint_text("add subject...")
                        .desired_width((edit_rect.width() - 8.0).max(40.0))
                        .frame(false)
                        .font(theme::regular_font(13.0)),
                );
                if self.add_subject_focus {
                    edit.request_focus();
                    self.add_subject_focus = false;
                }
                if edit.has_focus() && child.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.t3_commit_add_subject(group.id);
                }
                if edit.has_focus() && child.input(|i| i.key_pressed(egui::Key::Escape)) {
                    self.add_subject_group = None;
                    self.add_subject_text.clear();
                }
                let btn_rect = Rect::from_min_max(
                    Pos2::new(row.right() - 58.0, row.center().y - 13.0),
                    Pos2::new(row.right() - 8.0, row.center().y + 13.0),
                );
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(btn_rect)
                        .layout(Layout::left_to_right(Align::Center)),
                );
                if btn_sm(&mut child, "Add", BtnKind::Primary) {
                    self.t3_commit_add_subject(group.id);
                }
            } else {
                let width = ui.available_width();
                let (row, resp) =
                    ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::click());
                if resp.hovered() {
                    ui.painter().rect_filled(row, 0.0, theme::hover_fill());
                }
                let color = if resp.hovered() {
                    theme::ink()
                } else {
                    theme::text_muted()
                };
                icon_at(
                    ui.painter(),
                    "plus",
                    Pos2::new(row.left() + 24.0, row.center().y),
                    13.0,
                    color,
                );
                ui.painter().text(
                    Pos2::new(row.left() + 40.0, row.center().y),
                    Align2::LEFT_CENTER,
                    "Add subject",
                    FontId::new(12.0, theme::medium_family()),
                    color,
                );
                if resp.clicked() {
                    self.add_subject_group = Some(group.id);
                    self.add_subject_focus = true;
                    self.add_subject_text.clear();
                }
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
            }
            ui.add_space(6.0);
        });
    }

    fn t3_commit_add_subject(&mut self, group_id: i64) {
        let name = self.add_subject_text.trim().to_string();
        if name.is_empty() {
            self.add_subject_group = None;
            self.add_subject_focus = false;
            return;
        }
        if self
            .db
            .add_subject(group_id, &name, "other", "", "", None)
            .is_ok()
        {
            self.add_subject_text.clear();
            self.add_subject_group = None;
            self.add_subject_focus = false;
            self.reload_tracker();
        }
    }

    fn t3_subject_row(&mut self, ui: &mut Ui, group_id: i64, subject: &TrackerSubject) {
        let width = ui.available_width();
        let h = theme::skin().row_h;
        let (row, response) =
            ui.allocate_exact_size(Vec2::new(width, h), Sense::click_and_drag());
        let hovered = response.hovered() || response.contains_pointer();
        if response.drag_started() {
            self.drag_subject = Some((group_id, subject.id));
        }
        if let Some((gid, _)) = self.drag_subject {
            if gid == group_id && hovered {
                self.drag_subject_target = Some(subject.id);
            }
        }
        let dragging = self.drag_subject == Some((group_id, subject.id));
        let drop_target = self.drag_subject_target == Some(subject.id)
            && self.drag_subject != Some((group_id, subject.id))
            && self.drag_subject.map(|(gid, _)| gid) == Some(group_id);
        if dragging || drop_target {
            ui.painter().rect_filled(row, 0.0, theme::row_drag());
        }
        if drop_target {
            ui.painter().line_segment(
                [row.left_top(), row.right_top()],
                Stroke::new(2.0_f32, theme::accent()),
            );
        }
        let ht = ui
            .ctx()
            .animate_bool_with_time(response.id.with("hov"), hovered, 0.12);
        if ht > 0.0 {
            ui.painter().rect_filled(
                row,
                0.0,
                Color32::TRANSPARENT.lerp_to_gamma(theme::hover_fill(), ht),
            );
        }
        if response.secondary_clicked() {
            let pos = ui.ctx().pointer_latest_pos().unwrap_or(row.center());
            self.tracker_menu =
                Some((subject.id, self.clamp_menu_pos(ui.ctx(), pos, 180.0, 200.0)));
        }

        // status chip (click cycles state)
        let (label, color, soft) = match subject.state.as_str() {
            "doing" => ("in progress", theme::accent_hover(), theme::accent_soft()),
            "done" => ("finished", theme::success(), theme::success_soft()),
            "paused" => ("on hold", theme::warning(), theme::warning_soft()),
            "dropped" => ("dropped", theme::error(), theme::error_soft()),
            _ => ("not started", theme::text_faint(), theme::hover_fill()),
        };
        let cg = ui.painter().layout_no_wrap(
            label.to_owned(),
            FontId::new(11.0, theme::medium_family()),
            color,
        );
        let chip_w = cg.size().x + 20.0;
        let chip_rect = Rect::from_min_size(
            Pos2::new(row.left() + 16.0, row.center().y - 10.0),
            Vec2::new(chip_w, 20.0),
        );
        let chip_resp = ui.interact(
            chip_rect,
            ui.id().with(("t3-chip", subject.id)),
            Sense::click(),
        );
        ui.painter().rect_filled(chip_rect, 10.0, soft);
        ui.painter().circle_filled(
            Pos2::new(chip_rect.left() + 9.0, chip_rect.center().y),
            2.5,
            color,
        );
        ui.painter().galley(
            Pos2::new(chip_rect.left() + 15.0, chip_rect.center().y - cg.size().y / 2.0),
            cg,
            color,
        );
        if chip_resp.clicked() {
            let next = match subject.state.as_str() {
                "todo" => "doing",
                "doing" => "done",
                "done" => "todo",
                "paused" => "doing",
                "dropped" => "todo",
                _ => "todo",
            };
            let undo = self.subject_state_undo(subject);
            if self.db.subject_state(subject.id, next).is_ok() {
                self.set_undo(undo, "tracker state changed");
                self.reload_tracker();
            }
        }
        if chip_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        // name
        let name_left = chip_rect.right() + 10.0;
        let (text_color, family) = match subject.state.as_str() {
            "doing" => (theme::ink(), theme::medium_family()),
            "paused" => (theme::text_muted(), theme::regular_family()),
            "done" | "dropped" => (theme::text_faint(), theme::regular_family()),
            _ => (theme::ink(), theme::regular_family()),
        };
        let ng = ui.painter().layout_no_wrap(
            subject.name.clone(),
            FontId::new(13.0, family),
            text_color,
        );
        let actions_n = if subject.url.is_empty() { 4 } else { 5 };
        let actions_left = row.right() - 10.0 - actions_n as f32 * 28.0;
        let max_name_w = (actions_left - name_left - 8.0).max(40.0);
        let name_rect = Rect::from_min_size(
            Pos2::new(name_left, row.center().y - ng.size().y / 2.0),
            Vec2::new(ng.size().x.min(max_name_w), ng.size().y),
        );
        ui.painter().galley(name_rect.min, ng.clone(), text_color);
        if matches!(subject.state.as_str(), "done" | "dropped") {
            let mid = name_rect.center().y;
            ui.painter().line_segment(
                [Pos2::new(name_rect.left(), mid), Pos2::new(name_rect.right(), mid)],
                Stroke::new(1.0_f32, text_color),
            );
        }
        let name_resp = ui.interact(
            name_rect,
            ui.id().with(("t3-sname", subject.id)),
            Sense::click_and_drag(),
        );
        if name_resp.drag_started() {
            self.drag_subject = Some((group_id, subject.id));
        }
        if let Some((gid, _)) = self.drag_subject {
            if gid == group_id && name_resp.hovered() {
                self.drag_subject_target = Some(subject.id);
            }
        }
        if name_resp.clicked() {
            if self.tracker_editor == Some(subject.id) {
                self.tracker_editor = None;
            } else {
                self.tracker_editor = Some(subject.id);
                self.trk_name = subject.name.clone();
                self.trk_url = subject.url.clone();
                self.trk_notes = subject.notes.clone();
                self.trk_set.clear();
            }
        }
        if name_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        // small indicators after the name
        let mut tail = name_rect.right() + 8.0;
        if !subject.url.is_empty() {
            icon_at(
                ui.painter(),
                "link",
                Pos2::new(tail + 6.0, row.center().y),
                12.0,
                theme::accent_hover(),
            );
            tail += 18.0;
        }
        if subject.stale && subject.state != "done" && subject.state != "dropped" {
            let label = format!("! {}d", subject.days_idle.unwrap_or(0));
            let bg = ui.painter().layout_no_wrap(
                label,
                FontId::new(11.0, theme::medium_family()),
                theme::warning(),
            );
            if tail + bg.size().x < actions_left - 8.0 {
                let badge = Rect::from_min_size(
                    Pos2::new(tail, row.center().y - bg.size().y / 2.0),
                    bg.size(),
                );
                let resp = ui.interact(
                    badge,
                    ui.id().with(("t3-stale", subject.id)),
                    Sense::click(),
                );
                let c = if resp.hovered() {
                    theme::error()
                } else {
                    theme::warning()
                };
                let g = ui.painter().layout_no_wrap(
                    format!("! {}d", subject.days_idle.unwrap_or(0)),
                    FontId::new(11.0, theme::medium_family()),
                    c,
                );
                ui.painter().galley(badge.min, g, c);
                if resp.clicked() {
                    self.open_prompt(
                        DialogKind::SnoozeDays(subject.id),
                        "snooze",
                        "snooze for how many days?",
                        "7",
                    );
                }
            }
        } else if subject.snoozed && subject.state != "done" && subject.state != "dropped" {
            let until = subject
                .snooze_until
                .as_deref()
                .map(views::fmt_date)
                .unwrap_or_default();
            let txt = format!("zzz until {until}");
            let g = ui.painter().layout_no_wrap(
                txt.clone(),
                FontId::new(11.0, theme::regular_family()),
                theme::text_faint(),
            );
            if tail + g.size().x < actions_left - 8.0 {
                ui.painter().galley(
                    Pos2::new(tail, row.center().y - g.size().y / 2.0),
                    g,
                    theme::text_faint(),
                );
            }
        }

        // right side: progress or hover actions
        let action_rects = |i: usize| -> Rect {
            Rect::from_center_size(
                Pos2::new(row.right() - 10.0 - 14.0 - 28.0 * i as f32, row.center().y),
                Vec2::splat(26.0),
            )
        };
        let mut idx = 0usize;
        let del_rect = action_rects(idx);
        idx += 1;
        let edit_rect = action_rects(idx);
        idx += 1;
        let keb_rect = action_rects(idx);
        idx += 1;
        let link_rect = action_rects(idx);
        if !subject.url.is_empty() {
            idx += 1;
        }
        let star_rect = action_rects(idx);
        let _ = (&link_rect, &star_rect);

        if icon_btn_rect_vis(ui, del_rect, "x", true, "Delete subject", hovered) {
            self.open_prompt(
                DialogKind::ConfirmDeleteSubject(subject.id),
                "delete subject",
                &format!(
                    "delete \"{}\"? its progress log and focus-time link go too.",
                    subject.name
                ),
                "",
            );
        }
        if icon_btn_rect_vis(ui, edit_rect, "pencil", false, "Edit subject", hovered) {
            if self.tracker_editor == Some(subject.id) {
                self.tracker_editor = None;
            } else {
                self.tracker_editor = Some(subject.id);
                self.trk_name = subject.name.clone();
                self.trk_url = subject.url.clone();
                self.trk_notes = subject.notes.clone();
                self.trk_set.clear();
            }
        }
        if icon_btn_rect_vis(ui, keb_rect, "kebab", false, "More", hovered) {
            self.tracker_menu = Some((
                subject.id,
                self.clamp_menu_pos(
                    ui.ctx(),
                    Pos2::new(keb_rect.left(), keb_rect.bottom() + 4.0),
                    180.0,
                    200.0,
                ),
            ));
        }
        if !subject.url.is_empty()
            && icon_btn_rect_vis(ui, link_rect, "link", false, "Open link", hovered)
        {
            if let Some(url) = normalize_url(&subject.url) {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        }
        if icon_btn_rect_vis(
            ui,
            star_rect,
            if subject.is_next { "star-fill" } else { "star" },
            false,
            "Next up",
            hovered,
        ) {
            let _ = self.db.tracker_set_next(subject.id, !subject.is_next);
            self.reload_tracker();
        }
        if !hovered {
            let mut right = row.right() - 16.0;
            let text;
            let mut frac = None;
            if let Some(total) = subject.unit_total {
                if total > 0.0 {
                    let pct = (subject.unit_done / total).clamp(0.0, 1.0) as f32;
                    let done = subject.state == "done";
                    let bar_w = 72.0;
                    let bar = Rect::from_min_size(
                        Pos2::new(right - 56.0 - 8.0 - bar_w, row.center().y - 2.0),
                        Vec2::new(bar_w, 4.0),
                    );
                    ui.painter().rect_filled(
                        bar,
                        2.0,
                        Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                    );
                    let fill = Rect::from_min_size(
                        bar.min,
                        Vec2::new(bar_w * pct, 4.0),
                    );
                    ui.painter().rect_filled(
                        fill,
                        2.0,
                        if done { theme::success() } else { theme::accent() },
                    );
                    text = format!("{:.0} / {:.0}", subject.unit_done, total);
                    frac = Some(pct);
                } else {
                    text = format!("{:.0} {}", subject.unit_done, subject.unit_label);
                }
            } else {
                text = format!("{:.0} {}", subject.unit_done, subject.unit_label);
            }
            let _ = frac;
            if !text.trim().is_empty() {
                let g = ui.painter().layout_no_wrap(
                    text,
                    FontId::new(12.0, theme::regular_family()),
                    theme::text_muted(),
                );
                ui.painter().galley(
                    Pos2::new(right - g.size().x, row.center().y - g.size().y / 2.0),
                    g,
                    theme::text_muted(),
                );
                let _ = &mut right;
            }
        }

        if self.tracker_editor == Some(subject.id) {
            self.t3_tracker_editor(ui, subject);
        }
    }

    fn t3_tracker_editor(&mut self, ui: &mut Ui, subject: &TrackerSubject) {
        let width = ui.available_width();
        egui::Frame::new()
            .fill(theme::raised())
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.set_width(width - 32.0);
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width((ui.available_width() * 0.5 - 8.0).max(120.0));
                        ui.label(theme::t("name", 11.0).color(theme::text_muted()));
                        t3_text_input(ui, 0.0, &mut self.trk_name, None, "");
                    });
                    ui.vertical(|ui| {
                        ui.set_width((ui.available_width() - 8.0).max(120.0));
                        ui.label(theme::t("resource link (url)", 11.0).color(theme::text_muted()));
                        t3_text_input(ui, 0.0, &mut self.trk_url, Some("https://..."), "");
                    });
                });
                ui.label(theme::t("notes", 11.0).color(theme::text_muted()));
                ui.add(
                    egui::TextEdit::multiline(&mut self.trk_notes)
                        .desired_width(f32::INFINITY)
                        .desired_rows(2)
                        .font(theme::regular_font(13.0)),
                );
                ui.horizontal(|ui| {
                    let unit = if let Some(total) = subject.unit_total {
                        format!(
                            "{:.0} / {:.0} {}",
                            subject.unit_done, total, subject.unit_label
                        )
                    } else {
                        format!("{:.0} {}", subject.unit_done, subject.unit_label)
                    };
                    ui.label(theme::t("progress", 11.0).color(theme::text_muted()));
                    ui.label(theme::m(&unit, 12.0).color(theme::ink()));
                    if btn_sm(ui, "-1", BtnKind::Secondary) {
                        let _ = self.db.subject_progress(subject.id, Some(-1.0), None, "");
                        self.reload_tracker();
                    }
                    if btn_sm(ui, "+1", BtnKind::Secondary) {
                        let _ = self.db.subject_progress(subject.id, Some(1.0), None, "");
                        self.reload_tracker();
                    }
                    if btn_sm(ui, "+10", BtnKind::Secondary) {
                        let _ = self.db.subject_progress(subject.id, Some(10.0), None, "");
                        self.reload_tracker();
                    }
                    t3_text_input(ui, 56.0, &mut self.trk_set, Some("set..."), "");
                    if btn_sm(ui, "Set", BtnKind::Secondary) {
                        if let Ok(value) = self.trk_set.trim().parse::<f64>() {
                            let undo = self.progress_undo(subject);
                            if self
                                .db
                                .subject_progress(subject.id, None, Some(value), "ui")
                                .is_ok()
                            {
                                if let Some(undo) = undo {
                                    self.set_undo(undo, "progress set");
                                }
                                self.trk_set.clear();
                                self.reload_tracker();
                            }
                        }
                    }
                });
                ui.horizontal(|ui| {
                    if btn_sm(ui, "Save", BtnKind::Primary) {
                        let name = self.trk_name.trim().to_string();
                        if !name.is_empty()
                            && self
                                .db
                                .set_subject_fields(
                                    subject.id,
                                    Some(&name),
                                    Some(&self.trk_url),
                                    Some(&self.trk_notes),
                                    None,
                                    None,
                                )
                                .is_ok()
                        {
                            self.reload_tracker();
                            self.toast("saved ✓");
                        }
                    }
                    if btn_sm(ui, "Close", BtnKind::Ghost) {
                        self.tracker_editor = None;
                    }
                });
            });
    }

    // -------------------------------------------------------------- menus

    fn t3_menu_panel(&mut self, ctx: &egui::Context, id: &str, pos: Pos2, add: impl FnOnce(&mut Ui)) -> Rect {
        let tex = self.ceramic.id();
        let area = egui::Area::new(egui::Id::new(id))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                theme::textured_panel(ui, tex, None, egui::Margin::symmetric(4, 4), |ui| {
                    ui.set_min_width(184.0);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                    add(ui);
                });
            });
        area.response.rect
    }

    fn t3_task_menu_window(&mut self, ctx: &egui::Context) {
        let Some((id, pos)) = self.task_menu else {
            return;
        };
        let mut close = false;
        let mut new_state = None;
        let mut delete = false;
        let area_rect = self.t3_menu_panel(ctx, "t3-task-menu", pos, |ui| {
            ui.label(theme::t("set state", 11.0).color(theme::text_faint()));
            if t3_menu_item(ui, "working on it", false) {
                new_state = Some("doing");
                close = true;
            }
            if t3_menu_item(ui, "not working on it", false) {
                new_state = Some("todo");
                close = true;
            }
            if t3_menu_item(ui, "done", false) {
                new_state = Some("done");
                close = true;
            }
            ui.add_space(2.0);
            let w = ui.available_width();
            let (r, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
            ui.painter().rect_filled(r, 0.0, theme::border());
            ui.add_space(2.0);
            if t3_menu_item(ui, "delete", true) {
                delete = true;
                close = true;
            }
        });
        if let Some(state) = new_state {
            let prev = self.db.task_by_id(id).ok().flatten();
            if self.db.patch_task(id, None, None, Some(state)).is_ok() {
                if let Some(prev) = prev {
                    self.set_undo(UndoAction::Task(prev), "task state changed");
                }
                self.reload_tasks();
                self.reload_timer();
            }
        }
        if delete {
            let prev = self.db.task_by_id(id).ok().flatten();
            if self.db.delete_task(id).is_ok() {
                if let Some(prev) = prev {
                    self.set_undo(UndoAction::Task(prev), "task deleted");
                }
                self.reload_tasks();
                if self.edit_id == Some(id) {
                    self.edit_id = None;
                }
            }
        }
        let menu_rect = area_rect.expand(8.0);
        let pointer = ctx.input(|i| i.pointer.interact_pos());
        let clicked_outside = ctx.input(|i| i.pointer.any_click())
            && pointer.map(|p| !menu_rect.contains(p)).unwrap_or(false);
        if close || clicked_outside {
            self.task_menu = None;
        }
    }

    fn t3_tracker_menu_window(&mut self, ctx: &egui::Context) {
        let Some((id, pos)) = self.tracker_menu else {
            return;
        };
        let subject = self.tracker.as_ref().and_then(|t| {
            t.groups
                .iter()
                .flat_map(|g| g.subjects.iter())
                .find(|s| s.id == id)
                .cloned()
        });
        let Some(subject) = subject else {
            self.tracker_menu = None;
            return;
        };
        let mut close = false;
        let mut set_state: Option<&'static str> = None;
        let mut clear_snooze = false;
        let mut delete = false;
        let area_rect = self.t3_menu_panel(ctx, "t3-tracker-menu", pos, |ui| {
            if subject.focused_min > 0 {
                ui.label(
                    theme::t(format!("{} focused", views::fmt_hm(subject.focused_min)), 11.0)
                        .color(theme::text_faint()),
                );
            }
            if subject.state == "paused" {
                if t3_menu_item(ui, "resume", false) {
                    set_state = Some("doing");
                    close = true;
                }
            } else if !matches!(subject.state.as_str(), "done" | "dropped")
                && t3_menu_item(ui, "on hold", false)
            {
                set_state = Some("paused");
                close = true;
            }
            if subject.state == "dropped" {
                if t3_menu_item(ui, "restore", false) {
                    set_state = Some("todo");
                    close = true;
                }
            } else if !matches!(subject.state.as_str(), "done" | "dropped")
                && t3_menu_item(ui, "drop this", false)
            {
                set_state = Some("dropped");
                close = true;
            }
            if subject.snoozed && t3_menu_item(ui, "clear snooze", false) {
                clear_snooze = true;
                close = true;
            }
            if t3_menu_item(ui, "delete", true) {
                delete = true;
                close = true;
            }
        });
        if let Some(state) = set_state {
            let undo = self.subject_state_undo(&subject);
            if self.db.subject_state(id, state).is_ok() {
                self.set_undo(undo, "tracker state changed");
                self.reload_tracker();
            }
        }
        if clear_snooze {
            let undo = UndoAction::Snooze {
                id,
                until: subject.snooze_until.clone(),
                reason: subject.snooze_reason.clone(),
            };
            if self.db.snooze_subject(id, None, None, "", true).is_ok() {
                self.set_undo(undo, "snooze cleared");
                self.reload_tracker();
            }
        }
        if delete {
            self.open_prompt(
                DialogKind::ConfirmDeleteSubject(id),
                "delete subject",
                &format!(
                    "delete \"{}\"? its progress log and focus-time link go too.",
                    subject.name
                ),
                "",
            );
        }
        let menu_rect = area_rect.expand(8.0);
        let pointer = ctx.input(|i| i.pointer.interact_pos());
        let clicked_outside = ctx.input(|i| i.pointer.any_click())
            && pointer.map(|p| !menu_rect.contains(p)).unwrap_or(false);
        if close || clicked_outside {
            self.tracker_menu = None;
        }
    }
}

fn normalize_url(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() {
        None
    } else if s.starts_with("http://") || s.starts_with("https://") {
        Some(s.to_string())
    } else {
        Some(format!("https://{s}"))
    }
}

fn t3_menu_item(ui: &mut Ui, text: &str, danger: bool) -> bool {
    let width = ui.available_width().max(176.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::click());
    let hover = resp.hovered();
    if hover {
        ui.painter().rect_filled(
            rect,
            theme::skin().radius_sm,
            if danger {
                theme::error_soft()
            } else {
                theme::selected()
            },
        );
    }
    let color = if hover {
        if danger {
            theme::error()
        } else {
            theme::ink()
        }
    } else if danger {
        theme::error()
    } else {
        theme::ink()
    };
    let g = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::new(13.0, theme::regular_family()),
        color,
    );
    ui.painter()
        .galley(Pos2::new(rect.left() + 10.0, rect.center().y - g.size().y / 2.0), g, color);
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn cat_color(i: usize) -> Color32 {
    match i % 5 {
        0 => theme::accent(),
        1 => theme::success(),
        2 => theme::warning(),
        3 => theme::text_muted(),
        _ => theme::error(),
    }
}

fn t3_field(
    ui: &mut Ui,
    label: &str,
    width: f32,
    add: impl FnOnce(&mut Ui) -> egui::Response,
) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(0.0, 6.0);
        ui.label(theme::t(label, 11.0).color(theme::text_muted()));
        t3_input_box(ui, width, add);
    });
}

fn t3_edit(ui: &mut Ui, value: &mut String, hint: Option<&str>) -> egui::Response {
    let mut te = egui::TextEdit::singleline(value)
        .desired_width(f32::INFINITY)
        .frame(false)
        .font(theme::regular_font(13.0));
    if let Some(h) = hint {
        te = te.hint_text(h);
    }
    ui.add(te)
}

impl App {
    // -------------------------------------------------------------- summary

    fn t3_view_summary(&mut self, ui: &mut Ui) {
        if self.summary.is_none() {
            self.reload_summary();
        }
        let Some(summary) = self.summary.clone() else {
            return;
        };
        let mut new_range: Option<Option<i64>> = None;
        let mut new_mode: Option<HeatmapMode> = None;
        let mut new_year: Option<i32> = None;
        let mut open_card: Option<lockin_core::CardKind> = None;
        let desc = match self.summary_range {
            Some(d) => format!("last {d}d"),
            None => "all time".to_string(),
        };
        page_header(ui, "Summary", &desc, |ui| {
            let options = ["7d", "30d", "90d", "all"];
            let days = [Some(7i64), Some(30), Some(90), None];
            let current = days
                .iter()
                .position(|d| *d == self.summary_range)
                .unwrap_or(1);
            if let Some(i) = seg(ui, &options, current) {
                new_range = Some(days[i]);
            }
        });
        if let Some(range) = new_range {
            self.summary_range = range;
            self.reload_summary();
        }
        ui.add_space(20.0);

        // stat cards
        let stat = |ui: &mut Ui, label: &str, value: String, sub: String| {
            let w = ui.available_width();
            egui::Frame::new()
                .fill(theme::surface())
                .stroke(Stroke::new(1.0_f32, theme::border()))
                .corner_radius(theme::skin().radius_md)
                .inner_margin(egui::Margin::symmetric(16, 14))
                .show(ui, |ui| {
                    ui.set_width(w - 32.0);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
                    ui.label(theme::t(label, 12.0).color(theme::text_muted()));
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(value)
                            .family(theme::bold_family())
                            .size(18.0)
                            .color(theme::ink()),
                    );
                    ui.label(theme::t(sub, 11.0).color(theme::text_faint()));
                });
        };
        let s1 = (
            "total focused",
            views::fmt_hm(summary.total_min),
            format!("{} focus days", summary.days_accessed),
        );
        let s2 = (
            "average focused",
            views::fmt_hm(summary.avg_per_focus_day),
            "per focus day".to_string(),
        );
        let s3 = (
            "current streak",
            format!("{}d", summary.streak_current),
            format!("longest {}d", summary.streak_best),
        );
        if ui.available_width() >= 560.0 {
            ui.columns(3, |cols| {
                stat(&mut cols[0], s1.0, s1.1.clone(), s1.2.clone());
                stat(&mut cols[1], s2.0, s2.1.clone(), s2.2.clone());
                stat(&mut cols[2], s3.0, s3.1.clone(), s3.2.clone());
            });
        } else {
            stat(ui, s1.0, s1.1.clone(), s1.2.clone());
            ui.add_space(8.0);
            stat(ui, s2.0, s2.1.clone(), s2.2.clone());
            ui.add_space(8.0);
            stat(ui, s3.0, s3.1.clone(), s3.2.clone());
        }

        ui.add_space(8.0);
        // heatmap card
        let heat = self.heatmap.clone();
        card(ui, |ui| {
            card_header(ui, "Heatmap", None, |ui| {
                let levels = theme::heat_levels();
                ui.label(theme::t("more", 11.0).color(theme::text_faint()));
                for c in [levels[3], levels[2], levels[1], levels[0]] {
                    let (r, _) =
                        ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    ui.painter().rect_filled(r, 2.0, c);
                }
                ui.label(theme::t("less", 11.0).color(theme::text_faint()));
                ui.add_space(8.0);
                if self.heatmap_mode == HeatmapMode::Calendar {
                    if icon_btn(ui, "chev-right", false, Some("Next year")) {
                        if let Some(idx) = self
                            .heatmap_years
                            .iter()
                            .position(|y| *y == self.heatmap_year)
                        {
                            if idx + 1 < self.heatmap_years.len() {
                                new_year = Some(self.heatmap_years[idx + 1]);
                            }
                        }
                    }
                    ui.label(theme::m(&self.heatmap_year.to_string(), 12.0).color(theme::ink()));
                    if icon_btn(ui, "chev-left", false, Some("Previous year")) {
                        if let Some(idx) = self
                            .heatmap_years
                            .iter()
                            .position(|y| *y == self.heatmap_year)
                        {
                            if idx > 0 {
                                new_year = Some(self.heatmap_years[idx - 1]);
                            }
                        }
                    }
                } else {
                    ui.label(
                        theme::t(self.heatmap_label.clone(), 11.0).color(theme::text_muted()),
                    );
                }
                ui.add_space(8.0);
                let modes = ["jan 1", "first session"];
                let cur = if self.heatmap_mode == HeatmapMode::Calendar {
                    0
                } else {
                    1
                };
                if let Some(i) = seg(ui, &modes, cur) {
                    new_mode = Some(if i == 0 {
                        HeatmapMode::Calendar
                    } else {
                        HeatmapMode::SinceFirst
                    });
                }
            });
            if let Some(first) = heat.first() {
                if let Ok(first_date) = chrono::NaiveDate::parse_from_str(&first.date, "%Y-%m-%d") {
                    use chrono::Datelike;
                    use eframe::egui::Align2;
                    let today = chrono::Local::now().date_naive();
                    let first_col = first_date.weekday().num_days_from_monday() as usize;
                    let cols = (first_col + heat.len()).div_ceil(7);
                    let pad = 16.0;
                    let gap = 3.0;
                    let avail = (ui.available_width() - pad * 2.0 - 34.0).max(80.0);
                    let cell = (((avail - gap * (cols as f32 - 1.0)) / cols as f32)).clamp(4.0, 12.0);
                    let height = pad + 14.0 + 7.0 * (cell + gap) - gap + pad;
                    let (outer, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), height),
                        Sense::hover(),
                    );
                    let grid_left = outer.left() + pad + 34.0;
                    let grid_top = outer.top() + pad + 14.0;
                    let painter = ui.painter();
                    let mut last_label_x = f32::NEG_INFINITY;
                    for (i, day) in heat.iter().enumerate() {
                        if let Ok(date) = chrono::NaiveDate::parse_from_str(&day.date, "%Y-%m-%d")
                        {
                            if date.day() == 1 || i == 0 {
                                let col = (first_col + i) / 7;
                                let x = grid_left + col as f32 * (cell + gap);
                                if x >= last_label_x + 26.0 {
                                    painter.text(
                                        Pos2::new(x, outer.top() + pad),
                                        Align2::LEFT_TOP,
                                        date.format("%b").to_string().to_lowercase(),
                                        FontId::new(11.0, theme::regular_family()),
                                        theme::text_faint(),
                                    );
                                    last_label_x = x;
                                }
                            }
                        }
                    }
                    for (row, label) in [(0usize, "mon"), (2, "wed"), (4, "fri")] {
                        painter.text(
                            Pos2::new(
                                grid_left - 8.0,
                                grid_top + row as f32 * (cell + gap) + cell / 2.0,
                            ),
                            Align2::RIGHT_CENTER,
                            label,
                            FontId::new(11.0, theme::regular_family()),
                            theme::text_faint(),
                        );
                    }
                    let max_min = heat.iter().map(|d| d.minutes).max().unwrap_or(0).max(1) as f32;
                    let levels = theme::heat_levels();
                    for (i, day) in heat.iter().enumerate() {
                        let idx = first_col + i;
                        let col = idx / 7;
                        let row = idx % 7;
                        let x = grid_left + col as f32 * (cell + gap);
                        let y = grid_top + row as f32 * (cell + gap);
                        let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(cell));
                        let date = chrono::NaiveDate::parse_from_str(&day.date, "%Y-%m-%d").ok();
                        let future = date.map(|d| d > today).unwrap_or(false);
                        let is_today = date.map(|d| d == today).unwrap_or(false);
                        if future {
                            painter.rect_filled(rect, 2.0, theme::cell_future_bg());
                        } else if day.minutes == 0 {
                            painter.rect_filled(rect, 2.0, theme::cell_zero_bg());
                        } else {
                            let level = ((day.minutes as f32 / max_min) * 4.0)
                                .ceil()
                                .clamp(1.0, 4.0) as usize;
                            painter.rect_filled(rect, 2.0, levels[level - 1]);
                        }
                        if is_today {
                            painter.rect_stroke(
                                rect,
                                2.0,
                                Stroke::new(1.0_f32, theme::accent_hover()),
                                StrokeKind::Inside,
                            );
                        }
                        let tip = format!("{} — {}", day.date, views::fmt_hm(day.minutes));
                        let r = ui.interact(
                            rect,
                            ui.id().with(("t3-hm", i)),
                            Sense::hover(),
                        );
                        r.on_hover_text(tip);
                    }
                }
            } else {
                let (r, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 56.0), Sense::hover());
                ui.painter().text(
                    Pos2::new(r.left() + 16.0, r.center().y),
                    Align2::LEFT_CENTER,
                    "no focus tracked yet",
                    FontId::new(13.0, theme::regular_family()),
                    theme::text_faint(),
                );
            }
        });
        if let Some(mode) = new_mode {
            let _ = self.db.set_setting(
                "ui_heatmap_mode",
                if mode == HeatmapMode::SinceFirst {
                    "first"
                } else {
                    "calendar"
                },
            );
            self.heatmap_mode = mode;
            self.reload_heatmap();
        }
        if let Some(year) = new_year {
            self.heatmap_year = year;
            self.reload_heatmap();
        }

        ui.add_space(8.0);
        // daily categories card
        card(ui, |ui| {
            card_header(ui, "Last 7 days by category", None, |_| {});
            if summary.daily_categories.iter().all(|d| d.total == 0) {
                let (r, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 56.0), Sense::hover());
                ui.painter().text(
                    Pos2::new(r.left() + 16.0, r.center().y),
                    Align2::LEFT_CENTER,
                    "no focus in the last 7 days",
                    FontId::new(13.0, theme::regular_family()),
                    theme::text_faint(),
                );
            } else {
                let pad = 16.0;
                let chart_h = 112.0;
                let (rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), chart_h + 26.0 + pad),
                    Sense::hover(),
                );
                let days = &summary.daily_categories;
                let n = days.len().max(1);
                let slots_w = (rect.width() - pad * 2.0).max(100.0);
                let slot = slots_w / n as f32;
                let bar_w = (slot * 0.55).clamp(8.0, 36.0);
                let max_total = days.iter().map(|d| d.total).max().unwrap_or(0).max(1) as f32;
                let base_y = rect.top() + pad + chart_h;
                for (i, day) in days.iter().enumerate() {
                    let x = rect.left() + pad + slot * i as f32 + (slot - bar_w) / 2.0;
                    let total_h = (day.total as f32 / max_total) * (chart_h - 6.0);
                    let mut y = base_y;
                    if day.total > 0 {
                        for (ci, (_, min)) in day.cats.iter().enumerate() {
                            let hh = (*min as f32 / day.total as f32) * total_h;
                            if hh <= 0.0 {
                                continue;
                            }
                            y -= hh;
                            let r = Rect::from_min_size(Pos2::new(x, y), Vec2::new(bar_w, hh));
                            ui.painter().rect_filled(r, 2.0, cat_color(ci));
                        }
                    } else {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(x, base_y - 2.0),
                                Vec2::new(bar_w, 2.0),
                            ),
                            1.0,
                            theme::bar_zero(),
                        );
                    }
                    ui.painter().text(
                        Pos2::new(x + bar_w / 2.0, base_y + 8.0),
                        Align2::CENTER_TOP,
                        &day.label,
                        FontId::new(11.0, theme::regular_family()),
                        theme::text_faint(),
                    );
                    let inside = day
                        .cats
                        .iter()
                        .map(|(name, min)| format!("{name} {}", views::fmt_hm(*min)))
                        .collect::<Vec<_>>()
                        .join(", ");
                    let tip = if day.total == 0 {
                        format!("{} — —", day.label)
                    } else if inside.is_empty() {
                        format!("{} — {}", day.label, views::fmt_hm(day.total))
                    } else {
                        format!("{} — {} ({inside})", day.label, views::fmt_hm(day.total))
                    };
                    let col_rect = Rect::from_min_size(
                        Pos2::new(rect.left() + pad + slot * i as f32, rect.top() + pad),
                        Vec2::new(slot, chart_h),
                    );
                    ui.interact(col_rect, ui.id().with(("t3-day", i)), Sense::hover())
                        .on_hover_text(tip);
                }
            }
        });

        ui.add_space(8.0);
        let weeks: Vec<(&str, i64)> = summary
            .weeks
            .iter()
            .map(|w| (w.label.as_str(), w.min))
            .collect();
        let months: Vec<(&str, i64)> = summary
            .months
            .iter()
            .map(|m| (m.label.as_str(), m.min))
            .collect();
        if ui.available_width() >= 600.0 {
            ui.columns(2, |cols| {
                t3_hbars_card(&mut cols[0], "Weekly", &weeks, "no weeks tracked yet");
                t3_hbars_card(&mut cols[1], "Monthly", &months, "no months tracked yet");
            });
        } else {
            t3_hbars_card(ui, "Weekly", &weeks, "no weeks tracked yet");
            ui.add_space(8.0);
            t3_hbars_card(ui, "Monthly", &months, "no months tracked yet");
        }

        ui.add_space(8.0);
        // hourly card
        card(ui, |ui| {
            card_header(ui, "Hourly", None, |_| {});
            let pad = 16.0;
            let chart_h = 104.0;
            let (rect, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), chart_h + 22.0 + pad),
                Sense::hover(),
            );
            let hours = &summary.hours;
            let max_hour = hours.iter().copied().max().unwrap_or(0).max(1) as f32;
            let slots_w = (rect.width() - pad * 2.0).max(100.0);
            let slot = slots_w / 24.0;
            let base_y = rect.top() + pad + chart_h;
            for h in 0..24 {
                let v = *hours.get(h).unwrap_or(&0) as f32;
                let bh = if v > 0.0 {
                    (v / max_hour) * (chart_h - 4.0)
                } else {
                    0.0
                };
                let x = rect.left() + pad + h as f32 * slot + 1.0;
                let bar = Rect::from_min_max(
                    Pos2::new(x, base_y - bh.max(2.0)),
                    Pos2::new(x + (slot - 2.0).max(1.0), base_y),
                );
                ui.painter().rect_filled(
                    bar,
                    2.0,
                    if v > 0.0 {
                        theme::accent()
                    } else {
                        theme::bar_zero()
                    },
                );
                ui.interact(
                    Rect::from_min_max(
                        Pos2::new(x, rect.top() + pad),
                        Pos2::new(x + slot, base_y),
                    ),
                    ui.id().with(("t3-hour", h)),
                    Sense::hover(),
                )
                .on_hover_text(format!("{h:02}:00 — {}m", hours.get(h).copied().unwrap_or(0)));
            }
            for h in [0usize, 6, 12, 18, 23] {
                let x = rect.left() + pad + h as f32 * slot + 1.0;
                ui.painter().text(
                    Pos2::new(x, base_y + 7.0),
                    Align2::LEFT_TOP,
                    format!("{h:02}"),
                    FontId::new(11.0, theme::regular_family()),
                    theme::text_faint(),
                );
            }
        });

        ui.add_space(8.0);
        // export card
        let months_list = self.months.clone();
        card(ui, |ui| {
            card_header(ui, "Export", None, |_| {});
            let pad = 16.0;
            ui.horizontal(|ui| {
                ui.add_space(pad);
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(theme::t("card", 12.0).color(theme::text_muted()));
                if btn_sm(ui, "Today", BtnKind::Secondary) {
                    open_card = Some(lockin_core::CardKind::Day);
                }
                if btn_sm(ui, "Week", BtnKind::Secondary) {
                    open_card = Some(lockin_core::CardKind::Week);
                }
                if btn_sm(ui, "Month", BtnKind::Secondary) {
                    if let Ok((y, m)) = parse_month(&self.export_month) {
                        open_card = Some(lockin_core::CardKind::Month { year: y, month: m });
                    }
                }
                let shown = months_list
                    .iter()
                    .find(|m| **m == self.export_month)
                    .cloned()
                    .unwrap_or_else(|| self.export_month.clone());
                egui::ComboBox::from_id_salt("t3-export-month")
                    .width(130.0)
                    .selected_text(pretty_month(&shown))
                    .show_ui(ui, |ui| {
                        for m in &months_list {
                            if ui
                                .selectable_label(*m == self.export_month, pretty_month(m))
                                .clicked()
                            {
                                self.export_month = m.clone();
                            }
                        }
                    });
            });
            ui.add_space(10.0);
        });
        if let Some(kind) = open_card {
            self.export_card(kind);
        }
    }

    // -------------------------------------------------------------- log

    fn t3_view_log(&mut self, ui: &mut Ui) {
        if !self.periods_loaded {
            self.reload_periods();
        }
        let mut commit = false;
        let mut cancel = false;
        let mut import_preview = false;
        let mut import_now = false;
        let mut edit: Option<i64> = None;
        let mut delete: Option<i64> = None;

        page_header(ui, "Log", "Add focus periods by hand", |_| {});
        ui.add_space(20.0);

        let cats = self.categories.clone();
        let subjects = self.subjects.clone();
        card(ui, |ui| {
            card_header(ui, "Log time", None, |_| {});
            let width = ui.available_width();
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(16, 14))
                .show(ui, |ui| {
                    ui.set_width(width - 32.0);
                    ui.spacing_mut().item_spacing = Vec2::new(16.0, 12.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 16.0;
                        ui.spacing_mut().item_spacing.y = 10.0;
                        t3_field(ui, "date", 92.0, |ui| {
                            t3_edit(ui, &mut self.log_date, Some("YYYY-MM-DD"))
                        });
                        t3_field(ui, "start", 58.0, |ui| {
                            t3_edit(ui, &mut self.log_start, Some("HH:MM"))
                        });
                        t3_field(ui, "end", 58.0, |ui| {
                            t3_edit(ui, &mut self.log_end, Some("HH:MM"))
                        });
                        t3_field(ui, "or min", 52.0, |ui| {
                            t3_edit(ui, &mut self.log_minutes, Some("min"))
                        });
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 16.0;
                        ui.spacing_mut().item_spacing.y = 10.0;
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 6.0);
                            ui.label(theme::t("category", 11.0).color(theme::text_muted()));
                            let selected = cats
                                .iter()
                                .find(|c| Some(c.id) == self.log_category)
                                .map(|c| c.name.clone())
                                .unwrap_or_else(|| "Unallocated".into());
                            egui::ComboBox::from_id_salt("t3-log-cat")
                                .width(150.0)
                                .selected_text(selected)
                                .show_ui(ui, |ui| {
                                    if ui
                                        .selectable_label(self.log_category.is_none(), "Unallocated")
                                        .clicked()
                                    {
                                        self.log_category = None;
                                    }
                                    for c in &cats {
                                        if ui
                                            .selectable_label(Some(c.id) == self.log_category, &c.name)
                                            .clicked()
                                        {
                                            self.log_category = Some(c.id);
                                        }
                                    }
                                });
                        });
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 6.0);
                            ui.label(theme::t("subject", 11.0).color(theme::text_muted()));
                            let selected = subjects
                                .iter()
                                .find(|(id, _, _)| Some(*id) == self.log_subject)
                                .map(|(_, name, _)| name.clone())
                                .unwrap_or_else(|| "none".into());
                            egui::ComboBox::from_id_salt("t3-log-subj")
                                .width(200.0)
                                .selected_text(selected)
                                .show_ui(ui, |ui| {
                                    if ui
                                        .selectable_label(self.log_subject.is_none(), "none")
                                        .clicked()
                                    {
                                        self.log_subject = None;
                                    }
                                    for (id, name, group) in &subjects {
                                        if ui
                                            .selectable_label(
                                                Some(*id) == self.log_subject,
                                                format!("{group} · {name}"),
                                            )
                                            .clicked()
                                        {
                                            self.log_subject = Some(*id);
                                        }
                                    }
                                });
                        });
                    });
                    ui.horizontal(|ui| {
                        if let Some((msg, ok, at)) = &self.log_msg {
                            if at.elapsed().as_secs() < 4 {
                                ui.label(theme::t(
                                    msg.clone(),
                                    12.0,
                                )
                                .color(if *ok { theme::success() } else { theme::error() }));
                            }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let label = if self.log_editing.is_some() { "Save" } else { "Add" };
                            if btn(ui, label, BtnKind::Primary, None) {
                                commit = true;
                            }
                            if self.log_editing.is_some() && btn(ui, "Cancel", BtnKind::Ghost, None) {
                                cancel = true;
                            }
                        });
                    });
                });
        });
        ui.add_space(8.0);

        let periods = self.periods.clone();
        card(ui, |ui| {
            card_header(
                ui,
                "Periods",
                Some(&format!("last {} days", self.periods_days)),
                |_| {},
            );
            if periods.is_empty() {
                let (r, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::hover());
                ui.painter().text(
                    Pos2::new(r.left() + 16.0, r.center().y),
                    Align2::LEFT_CENTER,
                    "no periods",
                    FontId::new(13.0, theme::regular_family()),
                    theme::text_faint(),
                );
            } else {
                for p in &periods {
                    let width = ui.available_width();
                    let (row, resp) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
                    let hovered = resp.hovered();
                    if hovered {
                        ui.painter().rect_filled(row, 0.0, theme::hover_fill());
                    }
                    let date = p.started_at.get(..10).unwrap_or(&p.started_at);
                    let start = p.started_at.get(11..16).unwrap_or("");
                    let end = p.ended_at.get(11..16).unwrap_or("");
                    let when = format!("{}  {start} – {end}", views::fmt_date(date));
                    ui.painter().text(
                        Pos2::new(row.left() + 16.0, row.center().y),
                        Align2::LEFT_CENTER,
                        when,
                        FontId::new(13.0, theme::regular_family()),
                        theme::ink(),
                    );
                    ui.painter().text(
                        Pos2::new(row.left() + 226.0, row.center().y),
                        Align2::LEFT_CENTER,
                        views::fmt_hm(p.minutes),
                        FontId::new(13.0, theme::medium_family()),
                        theme::ink(),
                    );
                    let cat_name = p
                        .category_name
                        .clone()
                        .unwrap_or_else(|| "Unallocated".into());
                    let ci = self
                        .categories
                        .iter()
                        .position(|c| c.name == cat_name)
                        .unwrap_or(3);
                    let (cc, cs) = match ci % 5 {
                        0 => (theme::accent_hover(), theme::accent_soft()),
                        1 => (theme::success(), theme::success_soft()),
                        2 => (theme::warning(), theme::warning_soft()),
                        _ => (theme::text_muted(), theme::hover_fill()),
                    };
                    paint_chip(
                        ui.painter(),
                        Pos2::new(row.left() + 300.0, row.center().y),
                        &cat_name,
                        cc,
                        cs,
                    );
                    let subj = p
                        .subject_id
                        .and_then(|id| {
                            self.subjects
                                .iter()
                                .find(|(sid, _, _)| *sid == id)
                                .map(|(_, name, _)| name.clone())
                        })
                        .unwrap_or_default();
                    if !subj.is_empty() {
                        let max_w = (row.right() - 106.0 - (row.left() + 420.0)).max(40.0);
                        let g = ui.painter().layout(
                            subj.clone(),
                            FontId::new(12.0, theme::regular_family()),
                            theme::text_muted(),
                            max_w,
                        );
                        ui.painter().galley(
                            Pos2::new(row.left() + 420.0, row.center().y - g.size().y / 2.0),
                            g,
                            theme::text_muted(),
                        );
                    }
                    let del_rect = Rect::from_center_size(
                        Pos2::new(row.right() - 24.0, row.center().y),
                        Vec2::splat(26.0),
                    );
                    let edit_rect = del_rect.translate(Vec2::new(-28.0, 0.0));
                    if icon_btn_rect_vis(ui, edit_rect, "pencil", false, "Edit period", hovered) {
                        edit = Some(p.id);
                    }
                    if icon_btn_rect_vis(ui, del_rect, "x", true, "Delete period", hovered) {
                        delete = Some(p.id);
                    }
                }
                ui.add_space(6.0);
            }
        });
        ui.add_space(8.0);

        card(ui, |ui| {
            if disclosure(ui, "Import from pomofocus", self.import_open) {
                self.import_open = !self.import_open;
            }
            if self.import_open {
                let width = ui.available_width();
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(16, 10))
                    .show(ui, |ui| {
                        ui.set_width(width - 32.0);
                        ui.spacing_mut().item_spacing.y = 8.0;
                        ui.add(
                            egui::TextEdit::multiline(&mut self.import_text)
                                .hint_text("23-Sep-2026\n14:39 ~ 16:56\nclickhouse\n113")
                                .desired_width(f32::INFINITY)
                                .desired_rows(5)
                                .font(theme::regular_font(13.0)),
                        );
                        ui.horizontal(|ui| {
                            if btn_sm(ui, "Preview", BtnKind::Secondary) {
                                import_preview = true;
                            }
                            if btn_sm(ui, "Import", BtnKind::Primary) {
                                import_now = true;
                            }
                        });
                        if !self.import_msg.is_empty() {
                            ui.label(
                                theme::t(self.import_msg.clone(), 12.0)
                                    .color(theme::text_muted()),
                            );
                        }
                    });
                ui.add_space(8.0);
            }
        });

        if commit {
            self.commit_log();
        }
        if cancel {
            self.log_editing = None;
            self.log_msg = None;
        }
        if let Some(id) = edit {
            if let Some((date, start, end, minutes, cat, sub)) =
                periods.iter().find(|p| p.id == id).map(|p| {
                    (
                        p.started_at.get(..10).unwrap_or("").to_string(),
                        p.started_at.get(11..16).unwrap_or("").to_string(),
                        p.ended_at.get(11..16).unwrap_or("").to_string(),
                        p.minutes.to_string(),
                        p.category_id,
                        p.subject_id,
                    )
                })
            {
                self.log_date = date;
                self.log_start = start;
                self.log_end = end;
                self.log_minutes = minutes;
                self.log_category = cat;
                self.log_subject = sub;
                self.log_editing = Some(id);
                self.log_msg = Some((
                    format!("editing period #{id}"),
                    true,
                    Instant::now(),
                ));
            }
        }
        if let Some(id) = delete {
            let undo = self.db.period_snapshot(id).ok().flatten();
            if self.db.delete_period(id).is_ok() {
                if let Some(undo) = undo {
                    self.set_undo(UndoAction::Period(undo), "period deleted");
                }
                self.reload_periods();
                if self.log_editing == Some(id) {
                    self.log_editing = None;
                }
            }
        }
        if import_preview || import_now {
            let text = self.import_text.clone();
            if text.trim().is_empty() {
                self.import_msg = "nothing to import".into();
            } else {
                match self.db.import_pomofocus(&text, import_preview) {
                    Ok(res) => {
                        if import_preview {
                            let mut out = format!("parsed {} rows.\n", res.parsed);
                            for r in &res.preview {
                                out.push_str(&format!(
                                    "{}  {}~{}  {:<18} {}m\n",
                                    &r.start[..10],
                                    &r.start[11..16],
                                    &r.end[11..16],
                                    r.project,
                                    r.minutes
                                ));
                            }
                            if res.parsed > res.preview.len() {
                                out.push_str(&format!(
                                    "... and {} more",
                                    res.parsed - res.preview.len()
                                ));
                            }
                            self.import_msg = out;
                        } else {
                            self.import_msg = format!(
                                "imported {}, skipped {} (duplicates) of {} parsed.",
                                res.imported, res.skipped, res.parsed
                            );
                            self.reload_periods();
                        }
                    }
                    Err(e) => self.import_msg = e.to_string(),
                }
            }
        }
    }

    // -------------------------------------------------------------- settings

    fn t3_view_settings(&mut self, ui: &mut Ui) {
        if self.settings_needs_sync {
            let (w, h) = self.native_window_size(ui.ctx());
            if w > 0 && h > 0 && w < 5000 && h < 4000 {
                self.settings_w = w.to_string();
                self.settings_h = h.to_string();
                self.settings_zoom = format!("{:.0}", self.zoom * 100.0);
                self.settings_needs_sync = false;
            }
        }
        let mut new_skin: Option<theme::SkinId> = None;
        let mut apply_size = false;
        let mut fit_screen = false;
        let mut use_current = false;
        let mut reset_size = false;
        let mut toggle_top: Option<bool> = None;
        let mut set_zoom: Option<f32> = None;
        let mut rename: Option<(i64, String)> = None;
        let mut delete: Option<(i64, String)> = None;
        let mut do_merge = false;
        let mut do_assign = false;

        page_header(ui, "Settings", "Changes save automatically", |_| {});
        ui.add_space(20.0);

        // Appearance
        card(ui, |ui| {
            card_header(ui, "Appearance", None, |_| {});
            let cur = if self.skin == theme::SkinId::T3 { 1 } else { 0 };
            setting_row(
                ui,
                "Interface",
                "Classic keeps the 1998 look. T3 uses this sidebar layout.",
                |ui| {
                    if let Some(i) = seg(ui, &["Classic", "T3"], cur) {
                        new_skin = Some(if i == 0 {
                            theme::SkinId::Classic
                        } else {
                            theme::SkinId::T3
                        });
                    }
                },
            );
        });
        ui.add_space(8.0);

        // Window
        let (cw, ch) = self.native_window_size(ui.ctx());
        card(ui, |ui| {
            card_header(ui, "Window", None, |_| {});
            setting_row(
                ui,
                "Default size",
                "resizing the window saves automatically",
                |ui| {
                    t3_input_box(ui, 62.0, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.settings_w)
                                .frame(false)
                                .desired_width(f32::INFINITY)
                                .font(theme::regular_font(13.0)),
                        )
                    });
                    t3_input_box(ui, 62.0, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.settings_h)
                                .frame(false)
                                .desired_width(f32::INFINITY)
                                .font(theme::regular_font(13.0)),
                        )
                    });
                    if btn_sm(ui, "Apply", BtnKind::Secondary) {
                        apply_size = true;
                    }
                },
            );
            setting_row(
                ui,
                "Current window",
                &format!("{cw} × {ch}"),
                |ui| {
                    if btn_sm(ui, "Fit to screen", BtnKind::Secondary) {
                        fit_screen = true;
                    }
                    if btn_sm(ui, "Use current", BtnKind::Ghost) {
                        use_current = true;
                    }
                    if btn_sm(ui, "Reset", BtnKind::Ghost) {
                        reset_size = true;
                    }
                },
            );
            setting_row(
                ui,
                "Always on top",
                "keeps the window above other apps",
                |ui| {
                    let mut on = self.always_on_top;
                    if switch(ui, &mut on) {
                        toggle_top = Some(on);
                    }
                },
            );
        });
        ui.add_space(8.0);

        // Zoom
        card(ui, |ui| {
            card_header(ui, "Zoom", None, |_| {});
            let presets = [90.0_f32, 100.0, 125.0, 155.0];
            let options = ["90%", "100%", "125%", "155%"];
            let current_pct = (self.zoom * 100.0).round();
            let cur = presets
                .iter()
                .position(|p| (*p - current_pct).abs() < 0.5)
                .unwrap_or(3);
            setting_row(
                ui,
                "Zoom",
                "applies to the whole ui · saved · Ctrl + / Ctrl - / Ctrl 0 also zoom",
                |ui| {
                    if let Some(i) = seg(ui, &options, cur) {
                        set_zoom = Some(presets[i] / 100.0);
                    }
                },
            );
        });
        ui.add_space(8.0);

        // Categories
        let cats = self.categories.clone();
        card(ui, |ui| {
            card_header(
                ui,
                "Categories",
                Some("merge duplicates and clean unallocated time"),
                |_| {},
            );
            let width = ui.available_width();
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(16, 8))
                .show(ui, |ui| {
                    ui.set_width(width - 32.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (i, c) in cats.iter().enumerate() {
                        let (row, resp) =
                            ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
                        let hovered = resp.hovered();
                        if hovered {
                            ui.painter().rect_filled(row, 0.0, theme::hover_fill());
                        }
                        ui.painter().circle_filled(
                            Pos2::new(row.left() + 14.0, row.center().y),
                            4.0,
                            cat_color(i),
                        );
                        ui.painter().text(
                            Pos2::new(row.left() + 30.0, row.center().y),
                            Align2::LEFT_CENTER,
                            &c.name,
                            FontId::new(13.0, theme::regular_family()),
                            theme::ink(),
                        );
                        let total = views::fmt_hm(c.total_min);
                        let g = ui.painter().layout_no_wrap(
                            total,
                            FontId::new(11.0, theme::regular_family()),
                            theme::text_muted(),
                        );
                        ui.painter().galley(
                            Pos2::new(row.left() + 30.0 + 150.0, row.center().y - g.size().y / 2.0),
                            g,
                            theme::text_muted(),
                        );
                        let del_rect = Rect::from_center_size(
                            Pos2::new(row.right() - 18.0, row.center().y),
                            Vec2::splat(26.0),
                        );
                        let ren_rect = del_rect.translate(Vec2::new(-28.0, 0.0));
                        if icon_btn_rect_vis(ui, ren_rect, "pencil", false, "Rename", hovered) {
                            rename = Some((c.id, c.name.clone()));
                        }
                        if icon_btn_rect_vis(ui, del_rect, "x", true, "Delete", hovered) {
                            delete = Some((c.id, c.name.clone()));
                        }
                    }
                    ui.add_space(8.0);
                    let selected_from = cats
                        .iter()
                        .find(|c| Some(c.id) == self.cat_merge_from)
                        .map(|c| c.name.clone())
                        .unwrap_or_else(|| "from…".into());
                    let selected_to = cats
                        .iter()
                        .find(|c| Some(c.id) == self.cat_merge_to)
                        .map(|c| c.name.clone())
                        .unwrap_or_else(|| "into…".into());
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.spacing_mut().item_spacing.y = 8.0;
                        ui.label(theme::t("merge", 12.0).color(theme::text_muted()));
                        egui::ComboBox::from_id_salt("t3-merge-from")
                            .width(130.0)
                            .selected_text(selected_from)
                            .show_ui(ui, |ui| {
                                for c in &cats {
                                    if ui
                                        .selectable_label(Some(c.id) == self.cat_merge_from, &c.name)
                                        .clicked()
                                    {
                                        self.cat_merge_from = Some(c.id);
                                    }
                                }
                            });
                        ui.label(theme::t("→", 12.0).color(theme::text_muted()));
                        egui::ComboBox::from_id_salt("t3-merge-to")
                            .width(130.0)
                            .selected_text(selected_to)
                            .show_ui(ui, |ui| {
                                for c in &cats {
                                    if ui
                                        .selectable_label(Some(c.id) == self.cat_merge_to, &c.name)
                                        .clicked()
                                    {
                                        self.cat_merge_to = Some(c.id);
                                    }
                                }
                            });
                        if btn_sm(ui, "Merge", BtnKind::Secondary) {
                            do_merge = true;
                        }
                    });
                    ui.add_space(8.0);
                    let unalloc = self.db.unallocated_minutes().unwrap_or(0);
                    let selected_unalloc = cats
                        .iter()
                        .find(|c| Some(c.id) == self.cat_unalloc_to)
                        .map(|c| c.name.clone())
                        .unwrap_or_else(|| "assign to…".into());
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.spacing_mut().item_spacing.y = 8.0;
                        ui.label(
                            theme::t(format!("unallocated: {}", views::fmt_hm(unalloc)), 12.0)
                                .color(theme::text_muted()),
                        );
                        egui::ComboBox::from_id_salt("t3-unalloc-to")
                            .width(130.0)
                            .selected_text(selected_unalloc)
                            .show_ui(ui, |ui| {
                                for c in &cats {
                                    if ui
                                        .selectable_label(Some(c.id) == self.cat_unalloc_to, &c.name)
                                        .clicked()
                                    {
                                        self.cat_unalloc_to = Some(c.id);
                                    }
                                }
                            });
                        if btn_sm(ui, "Assign", BtnKind::Secondary) {
                            do_assign = true;
                        }
                    });
                    if let Some((msg, ok, at)) = &self.settings_msg {
                        if at.elapsed().as_secs() < 3 {
                            ui.add_space(8.0);
                            ui.label(
                                theme::t(msg.clone(), 12.0).color(if *ok {
                                    theme::success()
                                } else {
                                    theme::error()
                                }),
                            );
                        }
                    }
                    ui.add_space(10.0);
                });
        });

        // apply deferred actions
        if let Some(skin) = new_skin {
            self.set_skin(ui.ctx(), skin);
        }
        if apply_size {
            let w = self.settings_w.trim().parse::<f32>().unwrap_or(-1.0);
            let h = self.settings_h.trim().parse::<f32>().unwrap_or(-1.0);
            self.apply_window_size(ui.ctx(), w, h);
        }
        if fit_screen {
            if let Some(mon) = ui.ctx().input(|i| i.viewport().monitor_size) {
                self.settings_w = format!("{:.0}", mon.x * 0.9);
                self.settings_h = format!("{:.0}", mon.y * 0.85);
                self.apply_window_size(ui.ctx(), mon.x * 0.9, mon.y * 0.85);
            }
        }
        if use_current {
            let (w, h) = self.native_window_size(ui.ctx());
            self.settings_w = w.to_string();
            self.settings_h = h.to_string();
        }
        if reset_size {
            self.settings_w = "960".into();
            self.settings_h = "780".into();
            self.apply_window_size(ui.ctx(), 960.0, 780.0);
        }
        if let Some(on) = toggle_top {
            self.always_on_top = on;
            let _ = self
                .db
                .set_setting("ui_always_on_top", if on { "1" } else { "0" });
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::WindowLevel(if on {
                    egui::WindowLevel::AlwaysOnTop
                } else {
                    egui::WindowLevel::Normal
                }));
            self.settings_msg = Some((
                if on {
                    "always on top enabled".into()
                } else {
                    "always on top disabled".into()
                },
                true,
                Instant::now(),
            ));
        }
        if let Some(z) = set_zoom {
            self.set_zoom(ui.ctx(), z);
            self.settings_msg = Some((
                format!("zoom {:.0}% saved", z * 100.0),
                true,
                Instant::now(),
            ));
        }
        if let Some((id, name)) = rename {
            self.open_prompt(
                DialogKind::RenameCategory(id),
                "rename category",
                "name",
                &name,
            );
        }
        if let Some((id, name)) = delete {
            let label = format!("delete \"{name}\"? its focus periods become Unallocated.");
            self.open_prompt(
                DialogKind::ConfirmDeleteCategory(id),
                "delete category",
                &label,
                "",
            );
        }
        if do_merge {
            if let (Some(from), Some(to)) = (self.cat_merge_from, self.cat_merge_to) {
                match self.db.merge_category(from, to) {
                    Ok(()) => {
                        self.cat_merge_from = None;
                        self.cat_merge_to = None;
                        self.reload_categories();
                        self.reload_timer();
                        self.settings_msg =
                            Some(("categories merged".into(), true, Instant::now()));
                    }
                    Err(e) => {
                        self.settings_msg = Some((e.to_string(), false, Instant::now()));
                    }
                }
            }
        }
        if do_assign {
            if let Some(to) = self.cat_unalloc_to {
                match self.db.assign_unallocated(to) {
                    Ok(n) => {
                        self.reload_categories();
                        self.reload_timer();
                        self.settings_msg = Some((
                            format!("assigned {n} unallocated periods"),
                            true,
                            Instant::now(),
                        ));
                    }
                    Err(e) => {
                        self.settings_msg = Some((e.to_string(), false, Instant::now()));
                    }
                }
            }
        }
    }
}

fn t3_hbars_card(ui: &mut Ui, title: &str, rows: &[(&str, i64)], empty: &str) {
    card(ui, |ui| {
        card_header(ui, title, None, |_| {});
        if rows.is_empty() {
            let (r, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
            ui.painter().text(
                Pos2::new(r.left() + 16.0, r.center().y),
                Align2::LEFT_CENTER,
                empty,
                FontId::new(12.0, theme::regular_family()),
                theme::text_faint(),
            );
            return;
        }
        let max = rows.iter().map(|(_, m)| *m).max().unwrap_or(0).max(1) as f32;
        let pad = 16.0;
        let row_h = 26.0;
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), row_h * rows.len() as f32 + pad + 8.0),
            Sense::hover(),
        );
        let label_w = 52.0;
        let value_w = 56.0;
        let track_left = rect.left() + pad + label_w + 8.0;
        let track_right = rect.right() - pad - value_w - 8.0;
        for (i, (label, min)) in rows.iter().enumerate() {
            let cy = rect.top() + pad / 2.0 + row_h * i as f32 + row_h / 2.0;
            ui.painter().text(
                Pos2::new(rect.left() + pad, cy),
                Align2::LEFT_CENTER,
                *label,
                FontId::new(12.0, theme::regular_family()),
                theme::text_muted(),
            );
            let track = Rect::from_min_size(
                Pos2::new(track_left, cy - 3.0),
                Vec2::new((track_right - track_left).max(10.0), 6.0),
            );
            ui.painter().rect_filled(
                track,
                3.0,
                Color32::from_rgba_unmultiplied(255, 255, 255, 13),
            );
            if *min > 0 {
                let pct = (*min as f32 / max).clamp(0.0, 1.0);
                let fill = Rect::from_min_size(
                    track.min,
                    Vec2::new((track.width() * pct).max(3.0), 6.0),
                );
                ui.painter().rect_filled(fill, 3.0, theme::accent());
                ui.painter().text(
                    Pos2::new(rect.right() - pad, cy),
                    Align2::RIGHT_CENTER,
                    views::fmt_hm(*min),
                    FontId::new(12.0, theme::regular_family()),
                    theme::text_muted(),
                );
            } else {
                ui.painter().text(
                    Pos2::new(rect.right() - pad, cy),
                    Align2::RIGHT_CENTER,
                    "—",
                    FontId::new(12.0, theme::regular_family()),
                    theme::text_faint(),
                );
            }
        }
    });
}

fn parse_month(value: &str) -> Result<(i32, u32), ()> {
    let (y, m) = value.split_once('-').ok_or(())?;
    Ok((y.parse().map_err(|_| ())?, m.parse().map_err(|_| ())?))
}

fn pretty_month(value: &str) -> String {
    const NAMES: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];
    match parse_month(value) {
        Ok((y, m)) if (1..=12).contains(&m) => format!("{} {y}", NAMES[m as usize - 1]),
        _ => value.to_string(),
    }
}
