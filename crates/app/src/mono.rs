//! mono skin v2 — refined 4.4 Focus hero bento layout, Tonal 02 Mono surfaces (issue #3).

use std::time::Instant;

use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Layout, Margin, Mesh, Pos2, Rect, Sense,
    Shape, Stroke, StrokeKind, TextureOptions, Ui, Vec2,
};
use lockin_core::{PomoAction, Task, TrackerGroup};

use crate::app::{App, DialogKind, HeatmapMode, MonoModal, UndoAction, View};
use crate::mono_legacy::{self as legacy, BtnKind};
use crate::theme;
use crate::views;

const GAP: f32 = 12.0;

// ------------------------------------------------------------------ text helpers

fn tracked_width(painter: &egui::Painter, text: &str, font: &FontId, tracking: f32) -> f32 {
    let mut w = 0.0;
    let n = text.chars().count();
    for (i, ch) in text.chars().enumerate() {
        let g = painter.layout_no_wrap(ch.to_string(), font.clone(), Color32::WHITE);
        w += g.size().x;
        if i + 1 < n {
            w += tracking;
        }
    }
    w
}

fn paint_tracked(
    painter: &egui::Painter,
    left: f32,
    cy: f32,
    text: &str,
    font: FontId,
    color: Color32,
    tracking: f32,
) -> f32 {
    let mut x = left;
    for ch in text.chars() {
        let g = painter.layout_no_wrap(ch.to_string(), font.clone(), color);
        let y = cy - g.size().y / 2.0;
        painter.galley(Pos2::new(x, y), g.clone(), color);
        x += g.size().x + tracking;
    }
    x - left
}

pub fn micro_label(ui: &mut Ui, text: &str) -> egui::Response {
    let font = FontId::new(9.5, theme::bold_family());
    let w = tracked_width(ui.painter(), text, &font, 1.4);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w.max(4.0), 13.0), Sense::hover());
    paint_tracked(ui.painter(), rect.left(), rect.center().y, text, font, theme::text_faint(), 1.4);
    resp
}

fn paint_micro(painter: &egui::Painter, left: f32, cy: f32, text: &str, color: Color32) {
    let font = FontId::new(9.5, theme::bold_family());
    paint_tracked(painter, left, cy, text, font, color, 1.4);
}

fn fmt_mmss(ms: i64) -> String {
    let s = (ms / 1000).max(0);
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn hash_id(label: &str, rect: Rect) -> egui::Id {
    egui::Id::new(("mono", label, rect.left() as i32, rect.top() as i32))
}

// ------------------------------------------------------------------ paint helpers

fn card_rect<R>(ui: &mut Ui, rect: Rect, pad: Margin, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.painter().rect_filled(rect, 12.0, theme::surface());
    let inner = Rect::from_min_max(
        Pos2::new(rect.left() + pad.left as f32, rect.top() + pad.top as f32),
        Pos2::new(rect.right() - pad.right as f32, rect.bottom() - pad.bottom as f32),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_width(inner.width().max(1.0));
    child.set_height(inner.height().max(1.0));
    child.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
    add(&mut child)
}

fn auto_card<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> (R, f32) {
    let resp = egui::Frame::new()
        .fill(theme::surface())
        .corner_radius(12.0)
        .inner_margin(Margin {
            left: 16,
            right: 16,
            top: 12,
            bottom: 12,
        })
        .show(ui, |ui| {
            ui.set_width((width - 32.0).max(10.0));
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            add(ui)
        });
    (resp.inner, resp.response.rect.height())
}

fn auto_card_pad<R>(
    ui: &mut Ui,
    width: f32,
    pad: Margin,
    add: impl FnOnce(&mut Ui) -> R,
) -> (R, f32) {
    let resp = egui::Frame::new()
        .fill(theme::surface())
        .corner_radius(12.0)
        .inner_margin(pad)
        .show(ui, |ui| {
            ui.set_width((width - pad.left as f32 - pad.right as f32).max(10.0));
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            add(ui)
        });
    (resp.inner, resp.response.rect.height())
}

fn paint_vgradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    let idx = mesh.vertices.len() as u32;
    for (pos, color) in [
        (rect.left_top(), top),
        (rect.right_top(), top),
        (rect.left_bottom(), bottom),
        (rect.right_bottom(), bottom),
    ] {
        mesh.vertices.push(egui::epaint::Vertex {
            pos,
            uv: Pos2::ZERO,
            color,
        });
    }
    mesh.indices.extend_from_slice(&[idx, idx + 1, idx + 2, idx + 1, idx + 3, idx + 2]);
    painter.add(Shape::mesh(mesh));
}

fn paint_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start: f32,
    sweep: f32,
    color: Color32,
    width: f32,
) {
    if sweep.abs() < 0.0001 {
        return;
    }
    let n = 56usize;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let a = start + sweep * i as f32 / n as f32;
            Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin())
        })
        .collect();
    painter.add(Shape::line(pts.clone(), Stroke::new(width, color)));
    painter.circle_filled(pts[0], width / 2.0, color);
    painter.circle_filled(*pts.last().unwrap(), width / 2.0, color);
}

fn paint_gradient_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start: f32,
    sweep: f32,
    width: f32,
    c0: Color32,
    c1: Color32,
) {
    if sweep.abs() < 0.0001 {
        return;
    }
    let n = ((sweep.abs() * radius / 4.0).ceil() as usize).clamp(10, 96);
    let mut prev = Pos2::new(
        center.x + radius * start.cos(),
        center.y + radius * start.sin(),
    );
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let a = start + sweep * t;
        let pos = Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin());
        let color = c0.lerp_to_gamma(c1, t);
        painter.line_segment([prev, pos], Stroke::new(width, color));
        painter.circle_filled(pos, width / 2.0, color);
        prev = pos;
    }
    painter.circle_filled(
        Pos2::new(center.x + radius * start.cos(), center.y + radius * start.sin()),
        width / 2.0,
        c0,
    );
    let end_a = start + sweep;
    painter.circle_filled(
        Pos2::new(center.x + radius * end_a.cos(), center.y + radius * end_a.sin()),
        width / 2.0,
        c1,
    );
}

/// The Orbital ring: gradient progress arc with end node, hairline inner ring,
/// soft glow and a slow orbiting sheen. Used on the Focus and Timer cards.
#[allow(clippy::too_many_arguments)]
fn draw_orbital_ring(
    painter: &egui::Painter,
    center: Pos2,
    size: f32,
    frac: f32,
    main: &str,
    sub: &str,
    main_font: f32,
    sub_font: f32,
    tracking: f32,
    time: f32,
) {
    let frac = frac.clamp(0.0, 1.0);
    let r = size * 0.41;
    let inner_r = size * 0.34;
    let stroke = size * 0.05;
    let start = -std::f32::consts::FRAC_PI_2;
    // soft glow clipped around the ring
    {
        let clip = Rect::from_center_size(center, Vec2::splat(size * 1.08));
        let gp = painter.with_clip_rect(clip);
        for (extra, a) in [
            (size * 0.20, 4u8),
            (size * 0.14, 6),
            (size * 0.08, 8),
            (size * 0.03, 10),
        ] {
            gp.circle_filled(center, r + extra, Color32::from_white_alpha(a));
        }
    }
    // track + inner hairline
    painter.circle_stroke(center, r, Stroke::new(stroke, Color32::from_white_alpha(18)));
    painter.circle_stroke(
        center,
        inner_r,
        Stroke::new((size * 0.01).max(1.0), Color32::from_white_alpha(13)),
    );
    // slow orbiting sheen
    let sheen_angle = start + time * (std::f32::consts::TAU / 13.0);
    paint_arc(
        painter,
        center,
        r,
        sheen_angle,
        std::f32::consts::TAU * 0.13,
        Color32::from_white_alpha(28),
        stroke * 0.9,
    );
    paint_arc(
        painter,
        center,
        r,
        sheen_angle - std::f32::consts::TAU * 0.04,
        std::f32::consts::TAU * 0.20,
        Color32::from_white_alpha(11),
        stroke * 1.25,
    );
    // progress arc with faint halo
    let sweep = frac * std::f32::consts::TAU;
    if sweep > 0.001 {
        paint_arc(
            painter,
            center,
            r,
            start,
            sweep,
            Color32::from_white_alpha(18),
            stroke + size * 0.035,
        );
        paint_gradient_arc(
            painter,
            center,
            r,
            start,
            sweep,
            stroke,
            Color32::WHITE,
            Color32::from_rgb(0x9e, 0xa3, 0xaf),
        );
        // end node
        let end_a = start + sweep;
        let node = Pos2::new(center.x + r * end_a.cos(), center.y + r * end_a.sin());
        let pulse = 0.5 + 0.5 * (time * 2.2).sin();
        let halo = Pos2::new(center.x + r * end_a.cos(), center.y + r * end_a.sin());
        painter.circle_filled(
            halo,
            size * 0.06,
            Color32::from_white_alpha((26.0 + 18.0 * pulse) as u8),
        );
        painter.circle_filled(node, size * 0.026, Color32::from_rgb(0xf3, 0xf4, 0xf8));
    }
    // center text (auto-fit inside the inner circle)
    let mut fs = main_font;
    let max_w = inner_r * 2.0 * 0.78;
    loop {
        let g = painter.layout_no_wrap(
            main.to_owned(),
            FontId::new(fs, theme::bold_family()),
            theme::ink(),
        );
        if g.size().x <= max_w || fs <= 9.0 {
            break;
        }
        fs -= 1.0;
    }
    painter.text(
        Pos2::new(center.x, center.y - size * 0.06),
        Align2::CENTER_CENTER,
        main,
        FontId::new(fs, theme::bold_family()),
        theme::ink(),
    );
    let sub_font_id = FontId::new(sub_font, theme::bold_family());
    let sw = tracked_width(painter, sub, &sub_font_id, tracking);
    paint_tracked(
        painter,
        center.x - sw / 2.0,
        center.y + size * 0.115,
        sub,
        sub_font_id,
        theme::text_faint(),
        tracking,
    );
}

fn gear_button(ui: &mut Ui, rect: Rect) -> bool {
    let resp = ui.interact(rect, hash_id("gear", rect), Sense::click());
    let hover = resp.hovered();
    if hover {
        ui.painter()
            .rect_filled(rect, 7.0, Color32::from_white_alpha(14));
    }
    legacy::icon_at(
        ui.painter(),
        "gear",
        rect.center(),
        (rect.height() * 0.58).clamp(12.0, 20.0),
        if hover {
            theme::ink()
        } else {
            theme::text_faint()
        },
    );
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.on_hover_text("Timer settings").clicked()
}

fn scaled_btn(
    ui: &mut Ui,
    label: &str,
    primary: bool,
    icon: Option<&str>,
    width: Option<f32>,
    scale: f32,
) -> bool {
    let scale = scale.clamp(1.0, 1.55);
    let size = 13.0 * scale;
    let height = 30.0 * scale;
    let pad = 12.0 * scale;
    let family = if primary {
        theme::medium_family()
    } else {
        theme::regular_family()
    };
    let text_color = if primary {
        theme::on_accent()
    } else {
        theme::ink()
    };
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::new(size, family.clone()),
        text_color,
    );
    let icon_w = if icon.is_some() {
        14.0 * scale + 6.0 * scale
    } else {
        0.0
    };
    let w = width.unwrap_or((galley.size().x + icon_w + pad * 2.0).max(height));
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, height), Sense::click());
    let hover = response.hovered();
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hov"), hover, 0.12);
    let base = if primary {
        theme::primary_btn()
    } else {
        Color32::from_rgb(0x05, 0x05, 0x06)
    };
    let hov = if primary {
        theme::accent_hover()
    } else {
        Color32::from_rgb(0x0e, 0x0e, 0x10)
    };
    ui.painter()
        .rect_filled(rect, 7.0, base.lerp_to_gamma(hov, t));
    if primary && hover {
        ui.painter().rect_filled(
            rect.expand(2.0),
            9.0,
            Color32::from_white_alpha(10),
        );
    }
    let total = galley.size().x + icon_w;
    let sx = rect.center().x - total / 2.0;
    if let Some(name) = icon {
        legacy::icon_at(
            ui.painter(),
            name,
            Pos2::new(sx + 7.0 * scale, rect.center().y),
            14.0 * scale,
            text_color,
        );
    }
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::new(size, family),
        text_color,
    );
    ui.painter().galley(
        Pos2::new(sx + icon_w, rect.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.clicked()
}

fn scaled_icon_btn(ui: &mut Ui, name: &str, tip: &str, scale: f32) -> bool {
    let scale = scale.clamp(1.0, 1.55);
    let sz = 27.0 * scale;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(sz, sz), Sense::click());
    let hover = resp.hovered();
    let fill = if hover {
        Color32::from_rgb(0x0e, 0x0e, 0x10)
    } else {
        Color32::from_rgb(0x05, 0x05, 0x06)
    };
    ui.painter().rect_filled(rect, 7.0, fill);
    legacy::icon_at(
        ui.painter(),
        name,
        rect.center(),
        11.0 * scale,
        if hover {
            theme::ink()
        } else {
            theme::text_muted()
        },
    );
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.on_hover_text(tip.to_owned()).clicked()
}

fn flat_input(ui: &mut Ui, width: f32, value: &mut String, hint: &str) -> egui::Response {
    let resp = egui::Frame::new()
        .fill(Color32::from_rgb(0x05, 0x05, 0x06))
        .corner_radius(7.0)
        .inner_margin(Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
            ui.add(
                egui::TextEdit::singleline(value)
                    .hint_text(hint)
                    .frame(false)
                    .desired_width((width - 18.0).max(20.0))
                    .font(theme::regular_font(12.0)),
            )
        });
    let r = resp.response.rect;
    let inner = resp.inner;
    if inner.has_focus() {
        ui.painter().rect_stroke(
            r.expand(1.0),
            8.0,
            Stroke::new(1.0_f32, Color32::from_white_alpha(40)),
            StrokeKind::Outside,
        );
    }
    inner
}

// ------------------------------------------------------------------ cover art

fn cover_pixel(preset: usize, u: f32, v: f32) -> f32 {
    let spot = |base: f32, cx: f32, cy: f32, r: f32, s: f32| -> f32 {
        let d = (((u - cx).powi(2) + (v - cy).powi(2)).sqrt() / r).clamp(0.0, 1.0);
        base + s * (1.0 - d).powf(1.6)
    };
    let g = match preset {
        0 => {
            let b = 0.165 - 0.14 * (0.55 * u + 0.45 * v);
            let g = spot(b, 0.22, 0.28, 0.58, 0.38);
            let g = spot(g, 0.82, 0.18, 0.50, 0.28);
            spot(g, 0.72, 0.88, 0.52, 0.14)
        }
        1 => {
            let b = 0.20 - 0.17 * (0.35 * u + 0.65 * v);
            let g = spot(b, 0.78, 0.26, 0.58, 0.42);
            spot(g, 0.18, 0.78, 0.55, 0.26)
        }
        _ => {
            let b = 0.12 - 0.11 * v;
            let g = spot(b, 0.50, 0.12, 0.55, 0.34);
            let g = spot(g, 0.14, 0.72, 0.45, 0.20);
            spot(g, 0.88, 0.82, 0.50, 0.16)
        }
    };
    g.clamp(0.0, 1.0)
}

fn make_cover_image(preset: usize) -> egui::ColorImage {
    let n = 192usize;
    let mut px = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let u = x as f32 / (n - 1) as f32;
            let v = y as f32 / (n - 1) as f32;
            let g = cover_pixel(preset, u, v);
            let c = (g.powf(1.1) * 255.0).round().clamp(0.0, 255.0) as u8;
            px.extend_from_slice(&[c, c, c, 255]);
        }
    }
    egui::ColorImage::from_rgba_unmultiplied([n, n], &px)
}

// ------------------------------------------------------------------ shell

impl App {
    pub fn draw_mono_v2(&mut self, ctx: &egui::Context) {
        self.v2_top_bar(ctx);
        self.v2_rail(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::canvas()))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .inner_margin(Margin {
                        left: 16,
                        right: 16,
                        top: 12,
                        bottom: 16,
                    })
                    .show(ui, |ui| {
                        let size = ui.available_size();
                        ui.allocate_ui_with_layout(
                            Vec2::new(size.x.max(10.0), size.y.max(10.0)),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width((size.x - 0.0).max(10.0));
                                match self.view {
                                    View::Tasks => self.v2_tasks(ui),
                                    View::Tracker => self.v2_tracker(ui),
                                    View::Timer => self.v2_timer(ui),
                                    View::Summary => self.v2_summary(ui),
                                    View::Log => self.v2_log(ui),
                                    View::Settings => self.v2_settings(ui),
                                }
                            },
                        );
                    });
            });

        let scrim = self.mono_modal.is_some() || self.dialog.is_some();
        if scrim {
            let r = ctx.screen_rect();
            let p = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("mono-scrim"),
            ));
            p.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 160));
        }

        self.v2_modals(ctx);
        self.mono_task_menu_window(ctx);
        self.mono_tracker_menu_window(ctx);
        self.mono_group_menu_window(ctx);
        self.dialog_window(ctx);
        self.palette_window(ctx);
        self.mono_toast_window(ctx);

        let border = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("mono-window-border"),
        ));
        border.rect_stroke(
            ctx.screen_rect(),
            0.0,
            Stroke::new(1.0_f32, Color32::from_white_alpha(18)),
            StrokeKind::Inside,
        );
    }

    fn v2_top_bar(&mut self, ctx: &egui::Context) {
        let mut close = false;
        let mut maximize = false;
        let mut minimize = false;
        egui::TopBottomPanel::top("mono-top")
            .exact_height(36.0)
            .frame(egui::Frame::NONE.fill(theme::canvas()))
            .show(ctx, |ui| {
                let bar = ui.max_rect();
                let drag = ui.interact(bar, ui.id().with("mono-drag"), Sense::click_and_drag());
                if drag.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if drag.double_clicked() {
                    let maxed = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maxed));
                }
                ui.allocate_ui_with_layout(
                    Vec2::new(bar.width(), 36.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 9.0;
                        ui.add_space(16.0);
                        // white square logo with soft glow
                        let (lr, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                        let c = lr.center();
                        ui.painter().rect_filled(
                            Rect::from_center_size(c, Vec2::splat(13.0)),
                            4.0,
                            Color32::from_white_alpha(10),
                        );
                        ui.painter().rect_filled(
                            Rect::from_center_size(c, Vec2::splat(5.0)),
                            1.0,
                            Color32::WHITE,
                        );
                        // brand, tracked uppercase
                        let font = FontId::new(10.5, theme::bold_family());
                        let bw = tracked_width(ui.painter(), "LOCK TF IN", &font, 1.6);
                        let (br, _) = ui.allocate_exact_size(Vec2::new(bw, 14.0), Sense::hover());
                        paint_tracked(
                            ui.painter(),
                            br.left(),
                            br.center().y,
                            "LOCK TF IN",
                            font,
                            theme::ink(),
                            1.6,
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            ui.add_space(6.0);
                            if v2_wc(ui, "close") {
                                close = true;
                            }
                            if v2_wc(ui, "max") {
                                maximize = true;
                            }
                            if v2_wc(ui, "min") {
                                minimize = true;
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
    }

    fn v2_rail(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("mono-rail")
            .exact_width(50.0)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(theme::canvas()))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
                ui.add_space(7.0);
                let mut goto: Option<View> = None;
                let items = [
                    (View::Tasks, "tasks"),
                    (View::Tracker, "tracker"),
                    (View::Timer, "timer"),
                    (View::Summary, "summary"),
                    (View::Log, "log"),
                ];
                for (view, icon_name) in items {
                    if v2_rail_item(ui, icon_name, self.view == view) {
                        goto = Some(view);
                    }
                }
                let h = ui.available_height();
                ui.add_space((h - 44.0).max(4.0));
                if v2_rail_item(ui, "gear", self.view == View::Settings) {
                    goto = Some(View::Settings);
                }
                if let Some(view) = goto {
                    if self.mono_modal.is_some() {
                        self.mono_modal = None;
                    }
                    self.set_view(view);
                }
            });
    }

    // -------------------------------------------------------------- tasks

    fn v2_tasks(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let h = ui.available_height();
        let right_w = if w >= 700.0 {
            (w * 0.30).clamp(300.0, 360.0)
        } else {
            (w * 0.36).clamp(210.0, 300.0)
        };
        let left_w = (w - right_w - GAP).max(180.0);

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
        let mut open_settings = false;

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
            // left column: focus hero + cover
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, h),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(left_w);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                    let hero_scale = (left_w / 526.0).clamp(1.0, 1.55);
                    let hero_pad = Margin {
                        left: (16.0 * hero_scale).round().clamp(12.0, 28.0) as i8,
                        right: (16.0 * hero_scale).round().clamp(12.0, 28.0) as i8,
                        top: (12.0 * hero_scale).round().clamp(10.0, 24.0) as i8,
                        bottom: (12.0 * hero_scale).round().clamp(10.0, 24.0) as i8,
                    };
                    let (_, hero_h) = auto_card_pad(ui, left_w, hero_pad, |ui| {
                        // header row
                        let head_h = 18.0 * hero_scale;
                        let row_w = ui.available_width();
                        let (hr, _) =
                            ui.allocate_exact_size(Vec2::new(row_w, head_h), Sense::hover());
                        let label_font = FontId::new(9.5 * hero_scale, theme::bold_family());
                        let label_w =
                            tracked_width(ui.painter(), "FOCUS", &label_font, 1.4 * hero_scale);
                        paint_tracked(
                            ui.painter(),
                            hr.left(),
                            hr.center().y,
                            "FOCUS",
                            label_font,
                            theme::text_faint(),
                            1.4 * hero_scale,
                        );
                        let _ = label_w;
                        let gear_sz = 24.0 * hero_scale;
                        let gear_rect = Rect::from_center_size(
                            Pos2::new(hr.right() - gear_sz / 2.0, hr.center().y),
                            Vec2::splat(gear_sz),
                        );
                        if gear_button(ui, gear_rect) {
                            open_settings = true;
                        }
                        ui.add_space(4.0 * hero_scale);
                        // hero row: clock + controls on the left, Orbital ring on the right
                        let ring_size = 110.0;
                        let clock_size = (54.0 * hero_scale).clamp(54.0, 90.0);
                        let clock = fmt_mmss(self.remaining_ms());
                        let avail_w = ui.available_width();
                        let left_max_w = (avail_w - ring_size - 20.0 * hero_scale).max(80.0);
                        let mut clock_size_fit = clock_size;
                        loop {
                            let g = ui.painter().layout_no_wrap(
                                clock.clone(),
                                FontId::new(clock_size_fit, theme::bold_family()),
                                theme::ink(),
                            );
                            if g.size().x <= left_max_w - 2.0 || clock_size_fit <= 24.0 {
                                break;
                            }
                            clock_size_fit -= 2.0;
                        }
                        let btn_h = (30.0 * hero_scale).clamp(30.0, 46.0);
                        let row_h = ring_size.max(clock_size_fit * 1.3 + 12.0 * hero_scale + btn_h);
                        let (rrect, _) = ui.allocate_exact_size(
                            Vec2::new(avail_w, row_h),
                            Sense::hover(),
                        );
                        let ring_rect = Rect::from_center_size(
                            Pos2::new(rrect.right() - ring_size / 2.0, rrect.center().y),
                            Vec2::splat(ring_size),
                        );
                        // faint silver radial light behind the ring + orbital ring
                        let c = ring_rect.center();
                        let left_rect = Rect::from_min_max(
                            rrect.min,
                            Pos2::new(
                                rrect.right() - ring_size - 20.0 * hero_scale,
                                rrect.bottom(),
                            ),
                        );
                        let mut child = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(left_rect)
                                .layout(Layout::top_down(Align::Min)),
                        );
                        child.spacing_mut().item_spacing = Vec2::new(0.0, 10.0 * hero_scale);
                        child.label(
                            egui::RichText::new(clock)
                                .family(theme::bold_family())
                                .size(clock_size_fit)
                                .color(theme::ink()),
                        );
                        child.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0 * hero_scale;
                            let running = self.pomo.running;
                            let ended = self.pomo.ended;
                            let (label, icon_name) = if running {
                                ("Pause", "pause")
                            } else if ended || self.remaining_ms() <= 0 {
                                ("Start next", "play")
                            } else {
                                ("Start", "play")
                            };
                            if scaled_btn(
                                ui,
                                label,
                                true,
                                Some(icon_name),
                                Some((102.0 * hero_scale).clamp(102.0, 150.0)),
                                hero_scale,
                            ) {
                                let action = if running {
                                    PomoAction::Pause
                                } else {
                                    PomoAction::Start
                                };
                                let _ = self.db.pomo_action(action);
                                self.reload_timer();
                                self.reload_tasks();
                            }
                            if scaled_icon_btn(ui, "reset", "Reset", hero_scale) {
                                let _ = self.db.pomo_action(PomoAction::Reset);
                                self.reload_timer();
                            }
                            if scaled_icon_btn(ui, "skip", "Skip", hero_scale) {
                                let _ = self.db.pomo_action(PomoAction::Skip);
                                self.reload_timer();
                            }
                        });
                        let today = self.pomo.today_focused_min.max(0) as f32;
                        let frac = (today / 480.0).clamp(0.0, 1.0);
                        let time = ui.input(|i| i.time) as f32;
                        draw_orbital_ring(
                            ui.painter(),
                            c,
                            ring_size,
                            frac,
                            &views::fmt_hm(self.pomo.today_focused_min),
                            "TODAY",
                            ring_size * 0.150,
                            (ring_size * 0.070).max(7.0),
                            1.4 * (ring_size / 102.0),
                            time,
                        );
                    });
                    ui.add_space(GAP);
                    let cover_h = (h - hero_h - GAP).max(80.0);
                    self.v2_cover_card(ui, left_w, cover_h);
                },
            );
            ui.add_space(GAP);
            // right tasks card
            let (trect, _) = ui.allocate_exact_size(Vec2::new(right_w, h), Sense::hover());
            card_rect(
                ui,
                trect,
                Margin {
                    left: 16,
                    right: 16,
                    top: 14,
                    bottom: 14,
                },
                |ui| {
                    let (done, total) = self.stats;
                    let head_w = ui.available_width();
                    let (hr, _) =
                        ui.allocate_exact_size(Vec2::new(head_w, 20.0), Sense::hover());
                    ui.painter().text(
                        Pos2::new(hr.left(), hr.center().y),
                        Align2::LEFT_CENTER,
                        "Tasks",
                        FontId::new(12.5, theme::medium_family()),
                        theme::ink(),
                    );
                    if total > 0 {
                        ui.painter().text(
                            Pos2::new(hr.right(), hr.center().y),
                            Align2::RIGHT_CENTER,
                            format!("{done} of {total} done"),
                            FontId::new(11.0, theme::regular_family()),
                            theme::text_faint(),
                        );
                    }
                    ui.add_space(8.0);
                    // add row
                    let (ar, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 34.0),
                        Sense::hover(),
                    );
                    legacy::icon_at(
                        ui.painter(),
                        "plus",
                        Pos2::new(ar.left() + 6.0, ar.center().y),
                        12.0,
                        theme::text_faint(),
                    );
                    ui.painter().line_segment(
                        [
                            Pos2::new(ar.left(), ar.bottom() - 0.5),
                            Pos2::new(ar.right(), ar.bottom() - 0.5),
                        ],
                        Stroke::new(1.0_f32, Color32::from_white_alpha(9)),
                    );
                    let has_text = !self.add_text.trim().is_empty();
                    let edit_rect = Rect::from_min_max(
                        Pos2::new(ar.left() + 20.0, ar.top()),
                        Pos2::new(ar.right() - if has_text { 54.0 } else { 4.0 }, ar.bottom()),
                    );
                    let mut child = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(edit_rect)
                            .layout(Layout::left_to_right(Align::Center)),
                    );
                    let edit = child.add(
                        egui::TextEdit::singleline(&mut self.add_text)
                            .hint_text("new task...")
                            .desired_width((edit_rect.width() - 4.0).max(30.0))
                            .frame(false)
                            .font(theme::regular_font(12.5)),
                    );
                    if edit.has_focus() && child.input(|i| i.key_pressed(egui::Key::Enter)) {
                        commit_add = true;
                    }
                    if edit.has_focus() && child.input(|i| i.key_pressed(egui::Key::Escape)) {
                        self.add_text.clear();
                    }
                    if has_text {
                        let br = Rect::from_min_max(
                            Pos2::new(ar.right() - 48.0, ar.center().y - 12.0),
                            Pos2::new(ar.right(), ar.center().y + 12.0),
                        );
                        let mut bc = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(br)
                                .layout(Layout::left_to_right(Align::Center)),
                        );
                        if legacy::btn_sm(&mut bc, "Add", BtnKind::Primary) {
                            commit_add = true;
                        }
                    }
                    ui.add_space(4.0);
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                    let cap = if self.tasks_expanded {
                        open.len()
                    } else {
                        open.len().min(4)
                    };
                    let mut commit_edit = false;
                    for task in open.iter().take(cap) {
                        let editing = self.edit_id == Some(task.id);
                        self.mono_task_row(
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
                        let line_y = ui.cursor().top() - 0.5;
                        ui.painter().line_segment(
                            [
                                Pos2::new(ui.max_rect().left(), line_y),
                                Pos2::new(ui.max_rect().right(), line_y),
                            ],
                            Stroke::new(1.0_f32, Color32::from_white_alpha(8)),
                        );
                        if editing && self.mono_task_editor_inline(ui, task) {
                            commit_edit = true;
                        }
                    }
                    if open.len() > 4 {
                        let label = if self.tasks_expanded {
                            "Show fewer".to_string()
                        } else {
                            format!("Show {} more", open.len() - 4)
                        };
                        if legacy::quiet_row(ui, &label) {
                            toggle_more = true;
                        }
                    }
                    if !done_tasks.is_empty() {
                        if legacy::quiet_row(ui, &format!("Done ({})", done_tasks.len())) {
                            toggle_done = true;
                        }
                        if !self.done_collapsed {
                            for task in &done_tasks {
                                let editing = self.edit_id == Some(task.id);
                                self.mono_task_row(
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
                                if editing && self.mono_task_editor_inline(ui, task) {
                                    commit_edit = true;
                                }
                            }
                        }
                    }
                    if commit_edit {
                        save_edit = self.edit_id;
                    }
                    if self.tasks.is_empty() {
                        let (r, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 44.0),
                            Sense::hover(),
                        );
                        ui.painter().text(
                            Pos2::new(r.left() + 4.0, r.center().y),
                            Align2::LEFT_CENTER,
                            "no tasks yet",
                            FontId::new(12.5, theme::regular_family()),
                            theme::text_faint(),
                        );
                    }
                },
            );
        });

        if open_settings {
            self.mono_modal = Some(MonoModal::TimerSettings);
            self.cfg_focus = self.pomo.focus_min.to_string();
            self.cfg_break = self.pomo.break_min.to_string();
            self.cfg_auto = self.pomo.auto_next;
            self.cfg_msg = None;
        }
        if commit_add {
            self.mono_commit_add();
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

    fn v2_cover_card(&mut self, ui: &mut Ui, w: f32, h: f32) {
        let cscale = (w / 526.0).clamp(1.0, 1.55);
        let quote_size = (w * 0.0475).clamp(25.0, 42.0).min((h * 0.145).max(22.0));
        let pad = (quote_size * 0.85).clamp(20.0, 34.0);
        let hint_size = (9.5 * (quote_size / 25.0)).clamp(9.5, 13.0);
        let strip_h = (42.0 * (quote_size / 25.0).powf(0.7)).clamp(42.0, 62.0);
        let pencil_sz = (28.0 * (quote_size / 25.0)).clamp(28.0, 36.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
        ui.painter().rect_filled(rect, 12.0, theme::surface());
        // texture
        let preset = self.mono_cover_preset % 3;
        if self.mono_cover_tex.as_ref().map(|(p, _)| *p) != Some(preset) {
            let img = make_cover_image(preset);
            let tex = ui.ctx().load_texture(
                format!("mono-cover-{preset}"),
                img,
                TextureOptions::LINEAR,
            );
            self.mono_cover_tex = Some((preset, tex));
        }
        let tex_id = self.mono_cover_tex.as_ref().unwrap().1.id();
        ui.painter().image(
            tex_id,
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        // dark bottom gradient for legibility
        paint_vgradient(
            ui.painter(),
            rect,
            Color32::from_black_alpha(40),
            Color32::from_black_alpha(150),
        );
        // quote text (clipped inside card)
        let quote = if self.mono_cover_quote.trim().is_empty() {
            "your quote".to_string()
        } else {
            self.mono_cover_quote.clone()
        };
        let content_rect = Rect::from_min_max(
            Pos2::new(rect.left() + pad, rect.top() + pad),
            Pos2::new(rect.right() - pad * 0.8, rect.bottom() - strip_h - 10.0),
        );
        let clipped = ui.painter().with_clip_rect(content_rect);
        let galley = clipped.layout(
            quote,
            FontId::new(quote_size, theme::bold_family()),
            Color32::from_rgb(0xf7, 0xf8, 0xfb),
            (content_rect.width() - pencil_sz - 4.0).max(60.0),
        );
        clipped.galley(
            Pos2::new(content_rect.left(), content_rect.top()),
            galley.clone(),
            Color32::WHITE,
        );
        let hint_y = (content_rect.top() + galley.size().y + 10.0 * cscale)
            .min(content_rect.bottom() - 10.0);
        let hint_font = FontId::new(hint_size, theme::bold_family());
        paint_tracked(
            &clipped,
            content_rect.left(),
            hint_y + 4.0,
            "TAP TO SET A COVER & QUOTE",
            hint_font,
            Color32::from_rgba_unmultiplied(241, 243, 247, 115),
            1.4 * (hint_size / 9.5),
        );
        // pencil button
        let pencil_rect = Rect::from_center_size(
            Pos2::new(rect.right() - 16.0 - pencil_sz / 2.0, rect.top() + 14.0 + pencil_sz / 2.0),
            Vec2::splat(pencil_sz),
        );
        let p_resp = ui.interact(pencil_rect, ui.id().with("mono-cover-pencil"), Sense::click());
        let p_hover = p_resp.hovered() || self.mono_cover_pop;
        ui.painter().rect_filled(
            pencil_rect,
            8.0,
            if p_hover {
                Color32::from_black_alpha(140)
            } else {
                Color32::from_black_alpha(84)
            },
        );
        legacy::icon_at(
            ui.painter(),
            "pencil",
            pencil_rect.center(),
            pencil_sz * 0.46,
            Color32::from_rgba_unmultiplied(241, 243, 247, 190),
        );
        if p_hover {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let pill_toggle = p_resp.clicked();

        // bottom frosted strip with editable day note
        let strip = Rect::from_min_max(
            Pos2::new(rect.left(), rect.bottom() - strip_h),
            rect.right_bottom(),
        );
        ui.painter().rect_filled(strip, 0.0, Color32::from_rgba_unmultiplied(3, 3, 4, 140));
        ui.painter().line_segment(
            [strip.left_top(), strip.right_top()],
            Stroke::new(1.0_f32, Color32::from_white_alpha(20)),
        );
        let note_pad = 18.0 * cscale;
        let note_rect = Rect::from_min_max(
            Pos2::new(strip.left() + note_pad, strip.top() + strip_h * 0.18),
            Pos2::new(strip.right() - note_pad * 0.7, strip.bottom() - strip_h * 0.18),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(note_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        let edit = child.add(
            egui::TextEdit::singleline(&mut self.note)
                .hint_text("one goal. lock in.")
                .desired_width(note_rect.width())
                .frame(false)
                .font(theme::regular_font((12.5 * cscale).clamp(12.5, 16.0))),
        );
        if edit.changed() {
            self.note_dirty = true;
            self.note_edited_at = Some(Instant::now());
        }

        // cover edit popover
        let was_open = self.mono_cover_pop;
        if pill_toggle {
            self.mono_cover_pop = !self.mono_cover_pop;
        }
        if self.mono_cover_pop {
            let ctx = ui.ctx().clone();
            let pop_pos = Pos2::new(
                (rect.right() - 248.0).max(ctx.screen_rect().left() + 8.0),
                pencil_rect.bottom() + 8.0,
            );
            let area = egui::Area::new(egui::Id::new("mono-cover-pop"))
                .order(egui::Order::Foreground)
                .fixed_pos(pop_pos)
                .show(&ctx, |ui| {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x15, 0x15, 0x17))
                        .corner_radius(12.0)
                        .inner_margin(Margin::symmetric(12, 12))
                        .show(ui, |ui| {
                            ui.set_width(212.0);
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                            micro_label(ui, "QUOTE");
                            ui.add_space(6.0);
                            let resp = ui.add(
                                egui::TextEdit::multiline(&mut self.mono_cover_quote)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(3)
                                    .font(theme::regular_font(12.0)),
                            );
                            if resp.changed() {
                                let _ = self.db.set_setting(
                                    "ui_mono_cover_quote",
                                    &self.mono_cover_quote,
                                );
                            }
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                ui.label(theme::t("blurred cover", 10.5).color(theme::text_faint()));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if legacy::btn_sm(ui, "Shuffle", BtnKind::Secondary) {
                                        self.mono_cover_preset = (self.mono_cover_preset + 1) % 3;
                                        let _ = self.db.set_setting(
                                            "ui_mono_cover_preset",
                                            &self.mono_cover_preset.to_string(),
                                        );
                                        self.mono_cover_tex = None;
                                    }
                                });
                            });
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    theme::t("bottom line = day notes", 10.5)
                                        .color(theme::text_faint()),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if legacy::btn_sm(ui, "Done", BtnKind::Primary) {
                                        self.mono_cover_pop = false;
                                    }
                                });
                            });
                        });
                });
            if was_open {
                let pointer = ctx.input(|i| i.pointer.interact_pos());
                let clicked_out = ctx.input(|i| i.pointer.any_click())
                    && pointer
                        .map(|p| {
                            !area.response.rect.expand(4.0).contains(p)
                                && !pencil_rect.contains(p)
                        })
                        .unwrap_or(false);
                if clicked_out {
                    self.mono_cover_pop = false;
                }
            }
        }
    }

    // -------------------------------------------------------------- tracker

    fn v2_tracker(&mut self, ui: &mut Ui) {
        if self.tracker.is_none() {
            self.reload_tracker();
        }
        let payload = self.tracker.clone().unwrap_or_default();
        let w = ui.available_width();
        let h = ui.available_height();
        if payload.groups.is_empty() {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h.min(180.0)), Sense::hover());
            card_rect(
                ui,
                rect,
                Margin::symmetric(16, 14),
                |ui| {
                    ui.label(
                        theme::t(
                            "no groups yet, hit + to add one (e.g. stream processing)",
                            12.5,
                        )
                        .color(theme::text_faint()),
                    );
                },
            );
            return;
        }
        let add_row_h = 46.0;
        if payload.groups.len() <= 2 {
            let card_h = (h - add_row_h - GAP).max(140.0);
            let col_w = ((w - GAP) / 2.0).max(120.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                for (i, group) in payload.groups.iter().take(2).enumerate() {
                    if i > 0 {
                        ui.add_space(GAP);
                    }
                    self.v2_group_card(ui, group, col_w, card_h);
                }
            });
            ui.add_space(GAP);
            if v2_add_group_row(ui, w, add_row_h) {
                self.open_prompt(
                    DialogKind::AddGroup,
                    "add group",
                    "group name (e.g. stream processing)",
                    "",
                );
            }
        } else {
            let col_w = ((w - GAP) / 2.0).max(120.0);
            let rows = payload.groups.len().div_ceil(2);
            let card_h = ((h - add_row_h - GAP - (rows.saturating_sub(1)) as f32 * GAP)
                / rows as f32)
                .max(120.0);
            for chunk in payload.groups.chunks(2) {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                    for (i, group) in chunk.iter().enumerate() {
                        if i > 0 {
                            ui.add_space(GAP);
                        }
                        self.v2_group_card(ui, group, col_w, card_h);
                    }
                });
                ui.add_space(GAP);
            }
            if v2_add_group_row(ui, w, add_row_h) {
                self.open_prompt(
                    DialogKind::AddGroup,
                    "add group",
                    "group name (e.g. stream processing)",
                    "",
                );
            }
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

    fn v2_group_card(&mut self, ui: &mut Ui, group: &TrackerGroup, w: f32, h: f32) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
        ui.painter().rect_filled(rect, 12.0, theme::surface());
        // header interaction: drag to reorder, click collapse, right-click menu
        let header = Rect::from_min_size(rect.min, Vec2::new(w, 40.0));
        let h_resp = ui.interact(header, ui.id().with(("mono-gh", group.id)), Sense::click_and_drag());
        let header_hover = h_resp.hovered() || h_resp.contains_pointer();
        let collapsed = self.group_expanded.contains(&group.id);
        let dragging = self.drag_group == Some(group.id);
        let drop_target = self.drag_group_target == Some(group.id)
            && self.drag_group.is_some()
            && self.drag_group != Some(group.id);
        if dragging || drop_target {
            ui.painter()
                .rect_filled(header, 12.0, Color32::from_white_alpha(16));
        }
        if drop_target {
            ui.painter().line_segment(
                [header.left_top(), header.right_top()],
                Stroke::new(2.0_f32, Color32::WHITE),
            );
        }
        // thin overall progress line at bottom edge of header
        if group.count > 0 {
            let pct = (group.done as f32 / group.count as f32).clamp(0.0, 1.0);
            let track = Rect::from_min_max(
                Pos2::new(rect.left() + 16.0, header.bottom() - 1.5),
                Pos2::new(rect.right() - 16.0, header.bottom()),
            );
            ui.painter()
                .rect_filled(track, 0.0, Color32::from_white_alpha(28));
            if pct > 0.0 {
                let fill =
                    Rect::from_min_size(track.min, Vec2::new(track.width() * pct, 2.0));
                ui.painter().rect_filled(
                    fill,
                    0.0,
                    if group.done >= group.count {
                        theme::success()
                    } else {
                        Color32::WHITE
                    },
                );
            }
        }
        legacy::icon_at(
            ui.painter(),
            if collapsed { "chev-right" } else { "chev-down" },
            Pos2::new(rect.left() + 18.0, rect.top() + 20.0),
            12.0,
            if header_hover {
                theme::ink()
            } else {
                theme::text_muted()
            },
        );
        ui.painter().text(
            Pos2::new(rect.left() + 34.0, rect.top() + 19.0),
            Align2::LEFT_CENTER,
            &group.name,
            FontId::new(12.5, theme::medium_family()),
            theme::ink(),
        );
        ui.painter().text(
            Pos2::new(rect.right() - 16.0, rect.top() + 19.0),
            Align2::RIGHT_CENTER,
            format!("{} subjects", group.subjects.len()),
            FontId::new(11.0, theme::regular_family()),
            theme::text_faint(),
        );
        if h_resp.drag_started() {
            self.drag_group = Some(group.id);
        }
        if self.drag_group.is_some() && header_hover {
            self.drag_group_target = Some(group.id);
        }
        if h_resp.clicked() {
            if collapsed {
                self.group_expanded.remove(&group.id);
            } else {
                self.group_expanded.insert(group.id);
            }
            self.save_tracker_collapse();
        }
        if h_resp.secondary_clicked() {
            let pos = ui
                .ctx()
                .pointer_latest_pos()
                .unwrap_or(header.center());
            self.mono_group_menu =
                Some((group.id, self.clamp_menu_pos(ui.ctx(), pos, 200.0, 160.0)));
        }
        let _ = h_resp.on_hover_text(format!(
            "{}% · {}/{} done",
            group.pct.unwrap_or(100 * group.done / group.count.max(1)),
            group.done,
            group.count
        ));
        if header_hover {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        if collapsed {
            return;
        }
        let inner = Rect::from_min_max(
            Pos2::new(rect.left(), rect.top() + 40.0),
            Pos2::new(rect.right(), rect.bottom() - 4.0),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::top_down(Align::Min)),
        );
        child.set_width(w);
        child.set_clip_rect(inner);
        child.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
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
            self.mono_subject_row(&mut child, group.id, s);
        }
        if !hold.is_empty() {
            if legacy::quiet_in_card(&mut child, &format!("On hold ({})", hold.len()), !self.hold_collapsed)
            {
                self.hold_collapsed = !self.hold_collapsed;
                self.save_tracker_collapse();
            }
            if !self.hold_collapsed {
                for s in &hold {
                    self.mono_subject_row(&mut child, group.id, s);
                }
            }
        }
        if !done.is_empty() {
            if legacy::quiet_in_card(
                &mut child,
                &format!("Done ({})", done.len()),
                !self.done_collapsed_trk,
            ) {
                self.done_collapsed_trk = !self.done_collapsed_trk;
                self.save_tracker_collapse();
            }
            if !self.done_collapsed_trk {
                for s in &done {
                    self.mono_subject_row(&mut child, group.id, s);
                }
            }
        }
        if !dropped.is_empty() {
            if legacy::quiet_in_card(
                &mut child,
                &format!("Dropped ({})", dropped.len()),
                !self.drop_collapsed,
            ) {
                self.drop_collapsed = !self.drop_collapsed;
                self.save_tracker_collapse();
            }
            if !self.drop_collapsed {
                for s in &dropped {
                    self.mono_subject_row(&mut child, group.id, s);
                }
            }
        }
        // add subject row anchored at bottom
        let remaining = child.available_height();
        if self.add_subject_group == Some(group.id) {
            child.add_space((remaining - 36.0).max(2.0));
            let row_w = w;
            let (ar, _) = child.allocate_exact_size(Vec2::new(row_w, 36.0), Sense::hover());
            legacy::icon_at(
                child.painter(),
                "plus",
                Pos2::new(ar.left() + 24.0, ar.center().y),
                12.0,
                theme::text_faint(),
            );
            let edit_rect = Rect::from_min_max(
                Pos2::new(ar.left() + 40.0, ar.top()),
                Pos2::new(ar.right() - 66.0, ar.bottom()),
            );
            let mut c = child.new_child(
                egui::UiBuilder::new()
                    .max_rect(edit_rect)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            let edit = c.add(
                egui::TextEdit::singleline(&mut self.add_subject_text)
                    .hint_text("add subject...")
                    .desired_width((edit_rect.width() - 8.0).max(30.0))
                    .frame(false)
                    .font(theme::regular_font(12.5)),
            );
            if self.add_subject_focus {
                edit.request_focus();
                self.add_subject_focus = false;
            }
            if edit.has_focus() && c.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.mono_commit_add_subject(group.id);
            }
            if edit.has_focus() && c.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.add_subject_group = None;
                self.add_subject_text.clear();
            }
            let br = Rect::from_min_max(
                Pos2::new(ar.right() - 58.0, ar.center().y - 12.0),
                Pos2::new(ar.right() - 12.0, ar.center().y + 12.0),
            );
            let mut bc = child.new_child(
                egui::UiBuilder::new()
                    .max_rect(br)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            if legacy::btn_sm(&mut bc, "Add", BtnKind::Primary) {
                self.mono_commit_add_subject(group.id);
            }
        } else {
            let add_h = 30.0;
            child.add_space((remaining - add_h).max(2.0));
            let (r, resp) = child.allocate_exact_size(
                Vec2::new(child.available_width(), add_h),
                Sense::click(),
            );
            let hover = resp.hovered();
            let color = if hover {
                theme::ink()
            } else {
                theme::text_faint()
            };
            legacy::icon_at(
                child.painter(),
                "plus",
                Pos2::new(r.left() + 24.0, r.center().y),
                11.0,
                color,
            );
            child.painter().text(
                Pos2::new(r.left() + 38.0, r.center().y),
                Align2::LEFT_CENTER,
                "Add subject",
                FontId::new(11.0, theme::medium_family()),
                color,
            );
            if hover {
                child.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                self.add_subject_group = Some(group.id);
                self.add_subject_focus = true;
                self.add_subject_text.clear();
            }
        }
    }

    // -------------------------------------------------------------- timer

    fn v2_timer(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let h = ui.available_height();
        let scale = (w / 840.0).min(h / 490.0).clamp(1.0, 1.6);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
        let pad = (20.0 * scale).clamp(20.0, 32.0);
        card_rect(
            ui,
            rect,
            Margin::symmetric(pad as i8, pad as i8),
            |ui| {
                let inner = Rect::from_min_max(
                    Pos2::new(rect.left() + pad, rect.top() + pad),
                    Pos2::new(rect.right() - pad, rect.bottom() - pad),
                );
                let gear_sz = 26.0 * scale;
                let gear_rect = Rect::from_center_size(
                    Pos2::new(inner.right() - gear_sz / 2.0, inner.top() + gear_sz / 2.0),
                    Vec2::splat(gear_sz),
                );
                if gear_button(ui, gear_rect) {
                    self.mono_modal = Some(MonoModal::TimerSettings);
                    self.cfg_focus = self.pomo.focus_min.to_string();
                    self.cfg_break = self.pomo.break_min.to_string();
                    self.cfg_auto = self.pomo.auto_next;
                    self.cfg_msg = None;
                }
                let cx = inner.center().x;
                let cy = inner.center().y;
                let ring_size = (inner.height() * 0.40)
                    .min(inner.width() * 0.34)
                    .clamp(130.0, 190.0);
                let btn_h = (30.0 * scale).clamp(30.0, 46.0);
                let gap_below = 20.0 * scale;
                let total_h = ring_size + gap_below + btn_h;
                let top = cy - total_h / 2.0;
                let ring_center = Pos2::new(cx, top + ring_size / 2.0);
                let dur = self.pomo.duration_min.max(1) as f32;
                let elapsed = ((dur * 60_000.0 - self.remaining_ms() as f32) / (dur * 60_000.0))
                    .clamp(0.0, 1.0);
                let time = ui.input(|i| i.time) as f32;
                draw_orbital_ring(
                    ui.painter(),
                    ring_center,
                    ring_size,
                    elapsed,
                    &fmt_mmss(self.remaining_ms()),
                    "FOCUS",
                    ring_size * 0.21,
                    (ring_size * 0.062).max(9.0),
                    1.6 * (ring_size / 170.0),
                    time,
                );
                let running = self.pomo.running;
                let ended = self.pomo.ended;
                let (label, icon_name) = if running {
                    ("Pause", "pause")
                } else if ended || self.remaining_ms() <= 0 {
                    ("Start next", "play")
                } else {
                    ("Start", "play")
                };
                let primary_w = (102.0 * scale).clamp(102.0, 160.0);
                let btn_sz = (27.0 * scale).clamp(27.0, 42.0);
                let gaps = 7.0 * scale * 2.0;
                let buttons_w = primary_w + btn_sz * 2.0 + gaps;
                let btn_y = top + ring_size + gap_below + btn_h / 2.0;
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(Rect::from_center_size(
                            Pos2::new(cx, btn_y),
                            Vec2::new(buttons_w + 20.0, btn_h + 6.0),
                        ))
                        .layout(Layout::left_to_right(Align::Center)),
                );
                child.spacing_mut().item_spacing.x = 7.0 * scale;
                if scaled_btn(&mut child, label, true, Some(icon_name), Some(primary_w), scale) {
                    let action = if running {
                        PomoAction::Pause
                    } else {
                        PomoAction::Start
                    };
                    let _ = self.db.pomo_action(action);
                    self.reload_timer();
                    self.reload_tasks();
                }
                if scaled_icon_btn(&mut child, "reset", "Reset", scale) {
                    let _ = self.db.pomo_action(PomoAction::Reset);
                    self.reload_timer();
                }
                if scaled_icon_btn(&mut child, "skip", "Skip", scale) {
                    let _ = self.db.pomo_action(PomoAction::Skip);
                    self.reload_timer();
                }
            },
        );
    }

    // -------------------------------------------------------------- summary

    fn v2_summary(&mut self, ui: &mut Ui) {
        if self.summary.is_none() {
            self.reload_summary();
        }
        let Some(summary) = self.summary.clone() else {
            return;
        };
        let w = ui.available_width();
        let h = ui.available_height();
        let stats_h = 64.0_f32.min((h * 0.16).max(50.0));
        let heat_h = ((h - stats_h - 24.0) * 0.36).clamp(112.0, 180.0);
        let cats_h = (h - stats_h - heat_h - 24.0).max(90.0);

        let mut new_range: Option<Option<i64>> = None;
        let mut new_mode: Option<HeatmapMode> = None;
        let mut new_year: Option<i32> = None;
        let mut export_kind: Option<lockin_core::CardKind> = None;
        let mut close_export = false;

        // ---- stats row
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
            let cw = ((w - 2.0 * GAP) / 3.0).max(80.0);
            let items = [
                ("TOTAL FOCUSED", views::fmt_hm(summary.total_min)),
                ("AVG / FOCUS DAY", views::fmt_hm(summary.avg_per_focus_day)),
                ("CURRENT STREAK", format!("{}d", summary.streak_current)),
            ];
            for (i, (label, value)) in items.iter().enumerate() {
                if i > 0 {
                    ui.add_space(GAP);
                }
                let (r, _) = ui.allocate_exact_size(Vec2::new(cw, stats_h), Sense::hover());
                ui.painter().rect_filled(r, 12.0, theme::surface());
                let pad = 14.0;
                paint_micro(
                    ui.painter(),
                    r.left() + pad,
                    r.top() + 16.0,
                    label,
                    theme::text_faint(),
                );
                ui.painter().text(
                    Pos2::new(r.left() + pad, r.bottom() - 17.0),
                    Align2::LEFT_CENTER,
                    value,
                    FontId::new(21.0, theme::bold_family()),
                    theme::ink(),
                );
            }
        });
        ui.add_space(GAP);

        // ---- heatmap card
        let heat = self.heatmap.clone();
        let years = self.heatmap_years.clone();
        let cur_year = self.heatmap_year;
        let cur_mode = self.heatmap_mode;
        let heat_label = self.heatmap_label.clone();
        let (hrect, _) = ui.allocate_exact_size(Vec2::new(w, heat_h), Sense::hover());
        ui.painter().rect_filled(hrect, 12.0, theme::surface());
        let inner = Rect::from_min_max(
            Pos2::new(hrect.left() + 16.0, hrect.top() + 10.0),
            Pos2::new(hrect.right() - 16.0, hrect.bottom() - 10.0),
        );
        ui.painter().text(
            Pos2::new(inner.left(), inner.top() + 9.0),
            Align2::LEFT_CENTER,
            "Heatmap",
            FontId::new(12.5, theme::medium_family()),
            theme::ink(),
        );
        // right side header controls laid out right-to-left via child ui
        let mut head_child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    Pos2::new(inner.left() + 70.0, inner.top()),
                    Pos2::new(inner.right(), inner.top() + 20.0),
                ))
                .layout(Layout::right_to_left(Align::Center)),
        );
        head_child.spacing_mut().item_spacing.x = 10.0;
        // legend
        let legend_w = 132.0;
        let (leg_rect, _) =
            head_child.allocate_exact_size(Vec2::new(legend_w, 16.0), Sense::hover());
        let mut lx = leg_rect.left();
        head_child.painter().text(
            Pos2::new(lx, leg_rect.center().y),
            Align2::LEFT_CENTER,
            "less",
            FontId::new(10.0, theme::regular_family()),
            theme::text_faint(),
        );
        lx += 24.0;
        for a in [13u8, 36, 71, 128, 214] {
            let sq = Rect::from_min_size(
                Pos2::new(lx, leg_rect.center().y - 3.5),
                Vec2::splat(7.0),
            );
            head_child.painter().rect_filled(sq, 2.0, Color32::from_white_alpha(a));
            lx += 10.0;
        }
        head_child.painter().text(
            Pos2::new(lx + 4.0, leg_rect.center().y),
            Align2::LEFT_CENTER,
            "more",
            FontId::new(10.0, theme::regular_family()),
            theme::text_faint(),
        );
        // year nav
        if cur_mode == HeatmapMode::Calendar {
            let yr = cur_year.to_string();
            let g = head_child.painter().layout_no_wrap(
                yr.clone(),
                FontId::new(11.0, theme::medium_family()),
                theme::text_muted(),
            );
            let (r, _) = head_child.allocate_exact_size(
                Vec2::new(g.size().x.max(30.0) + 28.0, 18.0),
                Sense::hover(),
            );
            let prev_rect = Rect::from_center_size(
                Pos2::new(r.left() + 6.0, r.center().y),
                Vec2::new(14.0, 18.0),
            );
            let next_rect = Rect::from_center_size(
                Pos2::new(r.right() - 6.0, r.center().y),
                Vec2::new(14.0, 18.0),
            );
            let prev = head_child.interact(prev_rect, ui.id().with("mono-hm-prev"), Sense::click());
            let next = head_child.interact(next_rect, ui.id().with("mono-hm-next"), Sense::click());
            head_child.painter().text(
                prev_rect.center(),
                Align2::CENTER_CENTER,
                "‹",
                FontId::new(12.0, theme::regular_family()),
                if prev.hovered() { theme::ink() } else { theme::text_faint() },
            );
            head_child.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                yr,
                FontId::new(11.0, theme::medium_family()),
                theme::text_muted(),
            );
            head_child.painter().text(
                next_rect.center(),
                Align2::CENTER_CENTER,
                "›",
                FontId::new(12.0, theme::regular_family()),
                if next.hovered() { theme::ink() } else { theme::text_faint() },
            );
            if prev.clicked() {
                if let Some(idx) = years.iter().position(|y| *y == cur_year) {
                    if idx > 0 {
                        new_year = Some(years[idx - 1]);
                    }
                }
            }
            if next.clicked() {
                if let Some(idx) = years.iter().position(|y| *y == cur_year) {
                    if idx + 1 < years.len() {
                        new_year = Some(years[idx + 1]);
                    }
                }
            }
        } else {
            head_child.label(theme::t(heat_label.clone(), 11.0).color(theme::text_muted()));
        }
        // mode seg
        let cur_seg = if cur_mode == HeatmapMode::Calendar { 0 } else { 1 };
        if let Some(i) = legacy::seg(&mut head_child, &["jan 1", "first session"], cur_seg) {
            new_mode = Some(if i == 0 {
                HeatmapMode::Calendar
            } else {
                HeatmapMode::SinceFirst
            });
        }
        // heat grid
        if let Some(first) = heat.first() {
            if let Ok(first_date) = chrono::NaiveDate::parse_from_str(&first.date, "%Y-%m-%d") {
                use chrono::Datelike;
                let today = chrono::Local::now().date_naive();
                let first_col = first_date.weekday().num_days_from_monday() as usize;
                let cols = (first_col + heat.len()).div_ceil(7);
                let grid_top = inner.top() + 30.0;
                let grid_h = (inner.bottom() - grid_top).max(40.0);
                let months_h = 12.0;
                let gap = 3.0_f32;
                let avail_h = (grid_h - months_h - 2.0).max(30.0);
                let cell_h = ((avail_h - 6.0 * gap) / 7.0).floor().clamp(4.0, 14.0);
                let grid_left = inner.left() + 26.0;
                let avail_w = (inner.right() - grid_left).max(60.0);
                let cell_w =
                    ((avail_w - gap * (cols as f32 - 1.0)) / cols as f32).floor().clamp(4.0, 14.0);
                let cell = cell_h.min(cell_w);
                let grid_y0 = grid_top + months_h;
                let painter = ui.painter();
                // month labels
                let mut last_label_x = f32::NEG_INFINITY;
                for (i, day) in heat.iter().enumerate() {
                    if let Ok(date) = chrono::NaiveDate::parse_from_str(&day.date, "%Y-%m-%d") {
                        if date.day() == 1 || i == 0 {
                            let col = (first_col + i) / 7;
                            let x = grid_left + col as f32 * (cell + gap);
                            if x >= last_label_x + 30.0 && x < inner.right() - 12.0 {
                                painter.text(
                                    Pos2::new(x, grid_top),
                                    Align2::LEFT_TOP,
                                    date.format("%b").to_string().to_lowercase(),
                                    FontId::new(9.0, theme::regular_family()),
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
                            grid_left - 6.0,
                            grid_y0 + row as f32 * (cell + gap) + cell / 2.0,
                        ),
                        Align2::RIGHT_CENTER,
                        label,
                        FontId::new(9.0, theme::regular_family()),
                        theme::text_faint(),
                    );
                }
                let max_min = heat.iter().map(|d| d.minutes).max().unwrap_or(0).max(1) as f32;
                let levels = [
                    Color32::from_white_alpha(13),
                    Color32::from_white_alpha(36),
                    Color32::from_white_alpha(71),
                    Color32::from_white_alpha(128),
                    Color32::from_white_alpha(214),
                ];
                for (i, day) in heat.iter().enumerate() {
                    let idx = first_col + i;
                    let col = idx / 7;
                    let row = idx % 7;
                    let x = grid_left + col as f32 * (cell + gap);
                    let y = grid_y0 + row as f32 * (cell + gap);
                    let r = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(cell));
                    let date = chrono::NaiveDate::parse_from_str(&day.date, "%Y-%m-%d").ok();
                    let future = date.map(|d| d > today).unwrap_or(false);
                    let is_today = date.map(|d| d == today).unwrap_or(false);
                    let color = if future {
                        Color32::from_white_alpha(6)
                    } else if day.minutes == 0 {
                        levels[0]
                    } else {
                        let lvl = ((day.minutes as f32 / max_min) * 4.99).ceil().clamp(1.0, 5.0) as usize;
                        levels[lvl.min(4)]
                    };
                    painter.rect_filled(r, 2.5, color);
                    if is_today {
                        painter.rect_stroke(
                            r,
                            2.5,
                            Stroke::new(1.0_f32, Color32::WHITE),
                            StrokeKind::Outside,
                        );
                    }
                    let tip = format!("{} — {}", day.date, views::fmt_hm(day.minutes));
                    let resp =
                        ui.interact(r, ui.id().with(("mono-hm", i)), Sense::hover());
                    resp.on_hover_text(tip);
                }
            }
        }
        ui.add_space(GAP);

        // ---- categories card
        let (crect, _) = ui.allocate_exact_size(Vec2::new(w, cats_h), Sense::hover());
        ui.painter().rect_filled(crect, 12.0, theme::surface());
        let cinner = Rect::from_min_max(
            Pos2::new(crect.left() + 16.0, crect.top() + 10.0),
            Pos2::new(crect.right() - 16.0, crect.bottom() - 10.0),
        );
        paint_micro(
            ui.painter(),
            cinner.left(),
            cinner.top() + 8.0,
            "TOP CATEGORIES",
            theme::text_faint(),
        );
        ui.painter().text(
            Pos2::new(cinner.left(), cinner.top() + 24.0),
            Align2::LEFT_CENTER,
            format!(
                "today {} · {} periods",
                views::fmt_hm(self.pomo.today_focused_min),
                self.pomo.today_periods
            ),
            FontId::new(11.0, theme::regular_family()),
            theme::text_faint(),
        );
        // right header controls
        let mut ctrl = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    Pos2::new(cinner.left() + 180.0, cinner.top()),
                    Pos2::new(cinner.right(), cinner.top() + 22.0),
                ))
                .layout(Layout::right_to_left(Align::Center)),
        );
        ctrl.spacing_mut().item_spacing.x = 8.0;
        let dl_rect = Rect::from_center_size(
            Pos2::new(cinner.right() - 12.0, cinner.top() + 11.0),
            Vec2::splat(26.0),
        );
        // reserve manually: paint download button and place seg to its left
        let dl_resp = ui.interact(dl_rect, ui.id().with("mono-dl"), Sense::click());
        let dl_h = dl_resp.hovered() || self.mono_export_open;
        ui.painter().rect_filled(
            dl_rect,
            7.0,
            if dl_h {
                Color32::from_white_alpha(14)
            } else {
                Color32::from_rgb(0x05, 0x05, 0x06)
            },
        );
        legacy::icon_at(
            ui.painter(),
            "download",
            dl_rect.center(),
            13.0,
            if dl_h { theme::ink() } else { theme::text_muted() },
        );
        if dl_h {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if dl_resp.clicked() {
            self.mono_export_open = !self.mono_export_open;
        }
        let mut seg_child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    Pos2::new(cinner.right() - 36.0 - 180.0, cinner.top()),
                    Pos2::new(cinner.right() - 36.0, cinner.top() + 22.0),
                ))
                .layout(Layout::right_to_left(Align::Center)),
        );
        let options = ["7d", "30d", "90d", "all"];
        let days = [Some(7i64), Some(30), Some(90), None];
        let cur = days
            .iter()
            .position(|d| *d == self.summary_range)
            .unwrap_or(1);
        if let Some(i) = legacy::seg(&mut seg_child, &options, cur) {
            new_range = Some(days[i]);
        }
        // rows
        let cats: Vec<(String, i64)> = self.summary_cats.iter().take(4).cloned().collect();
        let rows_top = cinner.top() + 36.0;
        let row_area_h = (cinner.bottom() - rows_top).max(20.0);
        let row_h = (row_area_h / 4.0).clamp(18.0, 30.0);
        if cats.is_empty() {
            ui.painter().text(
                Pos2::new(cinner.left(), rows_top + 16.0),
                Align2::LEFT_CENTER,
                "no focus yet",
                FontId::new(12.0, theme::regular_family()),
                theme::text_faint(),
            );
        } else {
            let max_val = cats.first().map(|c| c.1).unwrap_or(1).max(1) as f32;
            for (i, (name, min)) in cats.iter().enumerate() {
                let cy = rows_top + row_h * i as f32 + row_h / 2.0;
                let painter = ui.painter();
                painter.text(
                    Pos2::new(cinner.left(), cy),
                    Align2::LEFT_CENTER,
                    name,
                    FontId::new(12.0, theme::regular_family()),
                    theme::text_muted(),
                );
                let val_text = views::fmt_hm(*min);
                let val_galley = painter.layout_no_wrap(
                    val_text,
                    FontId::new(11.0, theme::regular_family()),
                    theme::text_faint(),
                );
                painter.galley(
                    Pos2::new(cinner.right() - val_galley.size().x, cy - val_galley.size().y / 2.0),
                    val_galley.clone(),
                    theme::text_faint(),
                );
                let track_left = cinner.left() + 92.0;
                let track_right = cinner.right() - 58.0;
                let track = Rect::from_min_size(
                    Pos2::new(track_left, cy - 1.0),
                    Vec2::new((track_right - track_left).max(20.0), 2.0),
                );
                painter.rect_filled(track, 1.0, Color32::from_white_alpha(18));
                let frac = (*min as f32 / max_val).clamp(0.0, 1.0);
                if frac > 0.0 {
                    let fill = Rect::from_min_size(
                        track.min,
                        Vec2::new(track.width() * frac, 2.0),
                    );
                    painter.rect_filled(fill, 1.0, Color32::WHITE);
                }
            }
        }
        // export popover
        let was_open = self.mono_export_open;
        if self.mono_export_open {
            let ctx = ui.ctx().clone();
            let pos = Pos2::new(
                (dl_rect.left() - 160.0).max(ctx.screen_rect().left() + 8.0),
                dl_rect.bottom() + 6.0,
            );
            let area = egui::Area::new(egui::Id::new("mono-export-pop"))
                .order(egui::Order::Foreground)
                .fixed_pos(pos)
                .show(&ctx, |ui| {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x14, 0x14, 0x16))
                        .corner_radius(12.0)
                        .inner_margin(Margin::symmetric(12, 12))
                        .show(ui, |ui| {
                            ui.set_width(188.0);
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                            micro_label(ui, "EXPORT CARD (PNG)");
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if legacy::btn_sm(ui, "Today", BtnKind::Secondary) {
                                    export_kind = Some(lockin_core::CardKind::Day);
                                    close_export = true;
                                }
                                if legacy::btn_sm(ui, "Week", BtnKind::Secondary) {
                                    export_kind = Some(lockin_core::CardKind::Week);
                                    close_export = true;
                                }
                                if legacy::btn_sm(ui, "Month", BtnKind::Secondary) {
                                    if let Ok((y, m)) = parse_month(&self.export_month) {
                                        export_kind = Some(lockin_core::CardKind::Month {
                                            year: y,
                                            month: m,
                                        });
                                        close_export = true;
                                    }
                                }
                            });
                            ui.add_space(8.0);
                            let months = self.months.clone();
                            let shown = months
                                .iter()
                                .find(|m| **m == self.export_month)
                                .cloned()
                                .unwrap_or_else(|| self.export_month.clone());
                            egui::ComboBox::from_id_salt("mono-export-month")
                                .width(180.0)
                                .selected_text(pretty_month(&shown))
                                .show_ui(ui, |ui| {
                                    for m in &months {
                                        if ui
                                            .selectable_label(*m == self.export_month, pretty_month(m))
                                            .clicked()
                                        {
                                            self.export_month = m.clone();
                                        }
                                    }
                                });
                        });
                });
            if was_open && !dl_resp.clicked() {
                let pointer = ctx.input(|i| i.pointer.interact_pos());
                let clicked_out = ctx.input(|i| i.pointer.any_click())
                    && pointer
                        .map(|p| {
                            !area.response.rect.expand(4.0).contains(p) && !dl_rect.contains(p)
                        })
                        .unwrap_or(false);
                if clicked_out {
                    close_export = true;
                }
            }
        }
        if close_export {
            self.mono_export_open = false;
        }

        if let Some(range) = new_range {
            self.summary_range = range;
            self.reload_summary();
        }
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
        if let Some(kind) = export_kind {
            self.export_card(kind);
        }
    }

    // -------------------------------------------------------------- log

    fn v2_log(&mut self, ui: &mut Ui) {
        if !self.periods_loaded {
            self.reload_periods();
        }
        let w = ui.available_width();
        let h = ui.available_height();
        let periods = self.periods.clone();
        let categories = self.categories.clone();
        let subjects = self.subjects.clone();
        let mut open_new = false;
        let mut open_import = false;
        let mut edit_id: Option<i64> = None;
        let mut delete_id: Option<i64> = None;
        let mut toggle_menu = false;

        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
        card_rect(
            ui,
            rect,
            Margin {
                left: 16,
                right: 16,
                top: 12,
                bottom: 10,
            },
            |ui| {
                let row_w = ui.available_width();
                let (hr, _) = ui.allocate_exact_size(Vec2::new(row_w, 30.0), Sense::hover());
                ui.painter().text(
                    Pos2::new(hr.left(), hr.center().y),
                    Align2::LEFT_CENTER,
                    "Periods",
                    FontId::new(12.5, theme::medium_family()),
                    theme::ink(),
                );
                ui.painter().text(
                    Pos2::new(hr.left() + 54.0, hr.center().y),
                    Align2::LEFT_CENTER,
                    "last 60 days",
                    FontId::new(11.0, theme::regular_family()),
                    theme::text_faint(),
                );
                // right buttons: ⋯ then + Log time
                let more_rect = Rect::from_center_size(
                    Pos2::new(hr.right() - 13.0, hr.center().y),
                    Vec2::splat(26.0),
                );
                let more_resp =
                    ui.interact(more_rect, ui.id().with("mono-log-more"), Sense::click());
                let mh = more_resp.hovered() || self.mono_log_menu_open;
                ui.painter().rect_filled(
                    more_rect,
                    7.0,
                    if mh {
                        Color32::from_white_alpha(14)
                    } else {
                        Color32::from_rgb(0x05, 0x05, 0x06)
                    },
                );
                legacy::icon_at(
                    ui.painter(),
                    "more",
                    more_rect.center(),
                    14.0,
                    if mh { theme::ink() } else { theme::text_muted() },
                );
                if mh {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if more_resp.clicked() {
                    toggle_menu = true;
                }
                let log_btn_rect = Rect::from_min_max(
                    Pos2::new(hr.right() - 30.0 - 78.0, hr.center().y - 13.0),
                    Pos2::new(hr.right() - 30.0, hr.center().y + 13.0),
                );
                let mut lc = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(log_btn_rect)
                        .layout(Layout::left_to_right(Align::Center)),
                );
                if legacy::btn_sm(&mut lc, "Log time", BtnKind::Secondary) {
                    open_new = true;
                }
                // plus icon on button is omitted; label with glyph
                ui.add_space(4.0);
                // rows in scroll area
                let list_h = (ui.available_height() - 20.0).max(40.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .max_height(list_h)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        let avail = ui.available_width();
                        for p in &periods {
                            let (r, resp) = ui.allocate_exact_size(
                                Vec2::new(avail, 40.0),
                                Sense::click(),
                            );
                            let hovered = resp.hovered();
                            if hovered {
                                ui.painter().rect_filled(
                                    r,
                                    6.0,
                                    Color32::TRANSPARENT.lerp_to_gamma(Color32::from_white_alpha(14), 1.0),
                                );
                            }
                            ui.painter().line_segment(
                                [
                                    Pos2::new(r.left(), r.bottom() - 0.5),
                                    Pos2::new(r.right(), r.bottom() - 0.5),
                                ],
                                Stroke::new(1.0_f32, Color32::from_white_alpha(9)),
                            );
                            let date = p.started_at.get(..10).unwrap_or(&p.started_at);
                            let start = p.started_at.get(11..16).unwrap_or("");
                            let end = p.ended_at.get(11..16).unwrap_or("");
                            let when = format!("{} · {start} – {end}", views::fmt_date(date));
                            let when_galley = ui.painter().layout_no_wrap(
                                when,
                                FontId::new(12.0, theme::regular_family()),
                                theme::ink(),
                            );
                            ui.painter().galley(
                                Pos2::new(r.left() + 4.0, r.center().y - when_galley.size().y / 2.0),
                                when_galley,
                                theme::ink(),
                            );
                            let dur_x = r.left() + (r.width() * 0.46).max(150.0);
                            ui.painter().text(
                                Pos2::new(dur_x, r.center().y),
                                Align2::LEFT_CENTER,
                                views::fmt_hm(p.minutes),
                                FontId::new(12.5, theme::medium_family()),
                                theme::ink(),
                            );
                            let chip_x = dur_x + 70.0;
                            let cat_name = p
                                .category_name
                                .clone()
                                .unwrap_or_else(|| "Unallocated".into());
                            let ci = categories
                                .iter()
                                .position(|c| c.name == cat_name)
                                .unwrap_or(9);
                            let dot_color = match ci % 3 {
                                0 => Color32::WHITE,
                                1 => theme::text_muted(),
                                _ => theme::text_faint(),
                            };
                            let chip_w = legacy::paint_chip(
                                ui.painter(),
                                Pos2::new(chip_x, r.center().y),
                                &cat_name,
                                dot_color,
                                Color32::from_white_alpha(14),
                            );
                            let subj_x = chip_x + chip_w + 12.0;
                            let subj = p
                                .subject_id
                                .and_then(|id| {
                                    subjects
                                        .iter()
                                        .find(|(sid, _, _)| *sid == id)
                                        .map(|(_, name, _)| name.clone())
                                })
                                .unwrap_or_default();
                            let acts_left = r.right() - 54.0;
                            if !subj.is_empty() && acts_left > subj_x + 20.0 {
                                let max_w = (acts_left - subj_x - 6.0).max(20.0);
                                let g = ui.painter().layout(
                                    subj.clone(),
                                    FontId::new(11.5, theme::regular_family()),
                                    theme::text_faint(),
                                    max_w,
                                );
                                let clipped = ui
                                    .painter()
                                    .with_clip_rect(Rect::from_min_max(
                                        Pos2::new(subj_x, r.top()),
                                        Pos2::new(acts_left, r.bottom()),
                                    ));
                                clipped.galley(
                                    Pos2::new(subj_x, r.center().y - g.size().y / 2.0),
                                    g,
                                    theme::text_faint(),
                                );
                            }
                            let del_rect = Rect::from_center_size(
                                Pos2::new(r.right() - 16.0, r.center().y),
                                Vec2::splat(24.0),
                            );
                            let edit_rect = del_rect.translate(Vec2::new(-26.0, 0.0));
                            if legacy::icon_btn_rect_vis(ui, edit_rect, "pencil", false, "Edit period", hovered) {
                                edit_id = Some(p.id);
                            }
                            if legacy::icon_btn_rect_vis(ui, del_rect, "x", true, "Delete period", hovered) {
                                delete_id = Some(p.id);
                            }
                        }
                    });
                let (fr, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 18.0),
                    Sense::hover(),
                );
                ui.painter().text(
                    Pos2::new(fr.left() + 4.0, fr.center().y),
                    Align2::LEFT_CENTER,
                    "edit or delete a row from its hover actions",
                    FontId::new(11.0, theme::regular_family()),
                    theme::text_faint(),
                );
            },
        );

        let was_log_menu = self.mono_log_menu_open;
        if toggle_menu {
            self.mono_log_menu_open = !self.mono_log_menu_open;
        }
        if self.mono_log_menu_open {
            let ctx = ui.ctx().clone();
            let pos = Pos2::new(
                (rect.right() - 212.0).max(ctx.screen_rect().left() + 8.0),
                rect.top() + 44.0,
            );
            let area = egui::Area::new(egui::Id::new("mono-log-menu"))
                .order(egui::Order::Foreground)
                .fixed_pos(pos)
                .show(&ctx, |ui| {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x14, 0x14, 0x16))
                        .corner_radius(10.0)
                        .inner_margin(Margin::symmetric(4, 4))
                        .show(ui, |ui| {
                            ui.set_width(194.0);
                            let resp = ui.add(
                                egui::Button::new(theme::t("Import from pomofocus", 12.0).color(theme::ink()))
                                    .fill(Color32::TRANSPARENT)
                                    .frame(false),
                            );
                            if resp.clicked() {
                                open_import = true;
                            }
                        });
                });
            let pointer = ctx.input(|i| i.pointer.interact_pos());
            let clicked_out = ctx.input(|i| i.pointer.any_click())
                && pointer
                    .map(|p| !area.response.rect.expand(4.0).contains(p))
                    .unwrap_or(false);
            if open_import || (was_log_menu && clicked_out) {
                self.mono_log_menu_open = false;
            }
        }
        if open_new {
            self.log_editing = None;
            self.log_date = chrono::Local::now().format("%Y-%m-%d").to_string();
            self.log_start.clear();
            self.log_end.clear();
            self.log_minutes.clear();
            self.log_category = None;
            self.log_subject = None;
            self.log_msg = None;
            self.mono_modal = Some(MonoModal::LogEntry);
        }
        if open_import {
            self.import_text.clear();
            self.import_msg.clear();
            self.mono_modal = Some(MonoModal::Import);
        }
        if let Some(id) = edit_id {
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
                self.log_msg = None;
                self.mono_modal = Some(MonoModal::LogEntry);
            }
        }
        if let Some(id) = delete_id {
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
    }

    // -------------------------------------------------------------- settings

    fn v2_settings(&mut self, ui: &mut Ui) {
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
        let mut reset_size = false;
        let mut toggle_top: Option<bool> = None;
        let mut set_zoom: Option<f32> = None;
        let mut rename: Option<(i64, String)> = None;
        let mut delete: Option<(i64, String)> = None;
        let mut do_merge = false;
        let mut do_assign = false;

        let (cw, ch) = self.native_window_size(ui.ctx());
        let cats = self.categories.clone();
        let w = ui.available_width();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);
                // --- appearance
                let (_, ah) = auto_card(ui, w, |ui| {
                    micro_label(ui, "APPEARANCE");
                    ui.add_space(2.0);
                    v2_set_row(ui, "Interface", "Classic keeps the 1998 look", |ui| {
                        let cur = if self.skin == theme::SkinId::Mono { 1 } else { 0 };
                        if let Some(i) = legacy::seg(ui, &["Classic", "Mono"], cur) {
                            new_skin = Some(if i == 0 {
                                theme::SkinId::Classic
                            } else {
                                theme::SkinId::Mono
                            });
                        }
                    });
                });
                let _ = ah;
                // --- window & display
                auto_card(ui, w, |ui| {
                    micro_label(ui, "WINDOW & DISPLAY");
                    ui.add_space(2.0);
                    v2_set_row(ui, "Default size", "resizing saves automatically", |ui| {
                        flat_input(ui, 54.0, &mut self.settings_w, "");
                        flat_input(ui, 54.0, &mut self.settings_h, "");
                        if legacy::btn_sm(ui, "Apply", BtnKind::Secondary) {
                            apply_size = true;
                        }
                    });
                    v2_hairline(ui);
                    v2_set_row(ui, "Current window", &format!("{cw} × {ch}"), |ui| {
                        if legacy::btn_sm(ui, "Fit to screen", BtnKind::Secondary) {
                            fit_screen = true;
                        }
                        if legacy::btn_sm(ui, "Reset", BtnKind::Secondary) {
                            reset_size = true;
                        }
                    });
                    v2_hairline(ui);
                    v2_set_row(ui, "Always on top", "keeps window above other apps", |ui| {
                        let mut on = self.always_on_top;
                        if legacy::switch(ui, &mut on) {
                            toggle_top = Some(on);
                        }
                    });
                    v2_hairline(ui);
                    v2_set_row(ui, "Zoom", "Ctrl + / Ctrl - / Ctrl 0", |ui| {
                        let presets = [90.0_f32, 100.0, 125.0, 155.0];
                        let options = ["90%", "100%", "125%", "155%"];
                        let pct = (self.zoom * 100.0).round();
                        let cur = presets
                            .iter()
                            .position(|p| (*p - pct).abs() < 0.5)
                            .unwrap_or(3);
                        if let Some(i) = legacy::seg(ui, &options, cur) {
                            set_zoom = Some(presets[i] / 100.0);
                        }
                    });
                });
                // --- categories
                auto_card(ui, w, |ui| {
                    let row_w = ui.available_width();
                    let (hr, _) = ui.allocate_exact_size(Vec2::new(row_w, 14.0), Sense::hover());
                    paint_micro(ui.painter(), hr.left(), hr.center().y, "CATEGORIES", theme::text_faint());
                    ui.painter().text(
                        Pos2::new(hr.right(), hr.center().y),
                        Align2::RIGHT_CENTER,
                        "merge & clean up",
                        FontId::new(11.0, theme::regular_family()),
                        theme::text_faint(),
                    );
                    ui.add_space(2.0);
                    for (i, c) in cats.iter().enumerate() {
                        let (r, resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 28.0),
                            Sense::click(),
                        );
                        let hovered = resp.hovered();
                        if hovered {
                            ui.painter().rect_filled(r, 6.0, Color32::from_white_alpha(9));
                        }
                        ui.painter().line_segment(
                            [
                                Pos2::new(r.left(), r.bottom() - 0.5),
                                Pos2::new(r.right(), r.bottom() - 0.5),
                            ],
                            Stroke::new(1.0_f32, Color32::from_white_alpha(9)),
                        );
                        let dot_color = match i % 3 {
                            0 => Color32::WHITE,
                            1 => theme::text_muted(),
                            _ => theme::text_faint(),
                        };
                        ui.painter().circle_filled(
                            Pos2::new(r.left() + 6.0, r.center().y),
                            3.5,
                            dot_color,
                        );
                        ui.painter().text(
                            Pos2::new(r.left() + 20.0, r.center().y),
                            Align2::LEFT_CENTER,
                            &c.name,
                            FontId::new(12.0, theme::regular_family()),
                            theme::ink(),
                        );
                        ui.painter().text(
                            Pos2::new(r.right() - 52.0, r.center().y),
                            Align2::RIGHT_CENTER,
                            views::fmt_hm(c.total_min),
                            FontId::new(11.0, theme::regular_family()),
                            theme::text_faint(),
                        );
                        let del_rect = Rect::from_center_size(
                            Pos2::new(r.right() - 12.0, r.center().y),
                            Vec2::splat(22.0),
                        );
                        let ren_rect = del_rect.translate(Vec2::new(-24.0, 0.0));
                        if legacy::icon_btn_rect_vis(ui, ren_rect, "pencil", false, "Rename", hovered) {
                            rename = Some((c.id, c.name.clone()));
                        }
                        if legacy::icon_btn_rect_vis(ui, del_rect, "x", true, "Delete", hovered) {
                            delete = Some((c.id, c.name.clone()));
                        }
                    }
                    ui.add_space(6.0);
                    // merge row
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
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                        ui.label(theme::t("merge", 11.0).color(theme::text_faint()));
                        egui::ComboBox::from_id_salt("mono-merge-from")
                            .width(94.0)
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
                        ui.label(theme::t("→", 12.0).color(theme::text_faint()));
                        egui::ComboBox::from_id_salt("mono-merge-to")
                            .width(94.0)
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
                        if legacy::btn_sm(ui, "Merge", BtnKind::Secondary) {
                            do_merge = true;
                        }
                    });
                    let unalloc = self.db.unallocated_minutes().unwrap_or(0);
                    let selected_unalloc = cats
                        .iter()
                        .find(|c| Some(c.id) == self.cat_unalloc_to)
                        .map(|c| c.name.clone())
                        .unwrap_or_else(|| "assign to…".into());
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                        ui.label(
                            theme::t(
                                format!("unallocated: {}", views::fmt_hm(unalloc)),
                                11.0,
                            )
                            .color(theme::text_faint()),
                        );
                        egui::ComboBox::from_id_salt("mono-unalloc-to")
                            .width(94.0)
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
                        if legacy::btn_sm(ui, "Assign", BtnKind::Secondary) {
                            do_assign = true;
                        }
                    });
                    if let Some((msg, ok, at)) = &self.settings_msg {
                        if at.elapsed().as_secs() < 3 {
                            ui.label(
                                theme::t(msg.clone(), 11.0).color(if *ok {
                                    theme::success()
                                } else {
                                    theme::error()
                                }),
                            );
                        }
                    }
                });
            });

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
            self.open_prompt(DialogKind::RenameCategory(id), "rename category", "name", &name);
        }
        if let Some((id, name)) = delete {
            let label = format!("delete \"{name}\"? its focus periods become Unallocated.");
            self.open_prompt(DialogKind::ConfirmDeleteCategory(id), "delete category", &label, "");
        }
        if do_merge {
            if let (Some(from), Some(to)) = (self.cat_merge_from, self.cat_merge_to) {
                match self.db.merge_category(from, to) {
                    Ok(()) => {
                        self.cat_merge_from = None;
                        self.cat_merge_to = None;
                        self.reload_categories();
                        self.reload_timer();
                        self.settings_msg = Some(("categories merged".into(), true, Instant::now()));
                    }
                    Err(e) => self.settings_msg = Some((e.to_string(), false, Instant::now())),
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
                    Err(e) => self.settings_msg = Some((e.to_string(), false, Instant::now())),
                }
            }
        }
    }

    // -------------------------------------------------------------- modals

    fn v2_modals(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.mono_modal.is_some() {
                self.mono_modal = None;
            }
            self.mono_cover_pop = false;
            self.mono_export_open = false;
            self.mono_log_menu_open = false;
        }
        match self.mono_modal {
            Some(MonoModal::TimerSettings) => self.v2_timer_modal(ctx),
            Some(MonoModal::LogEntry) => self.v2_log_modal(ctx),
            Some(MonoModal::Import) => self.v2_import_modal(ctx),
            None => {}
        }
    }

    fn v2_timer_modal(&mut self, ctx: &egui::Context) {
        let mut close = false;
        let mut save = false;
        egui::Area::new(egui::Id::new("mono-timer-modal"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                theme::textured_panel(
                    ui,
                    self.ceramic.id(),
                    Some(340.0),
                    Margin::symmetric(16, 16),
                    |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                        ui.horizontal(|ui| {
                            ui.label(theme::b("Timer settings", 13.0).color(theme::ink()));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if v2_close_x(ui) {
                                    close = true;
                                }
                            });
                        });
                        ui.add_space(12.0);
                        micro_label(ui, "TIMER");
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                micro_label(ui, "FOCUS");
                                ui.add_space(4.0);
                                flat_input(ui, 140.0, &mut self.cfg_focus, "25");
                            });
                            ui.add_space(10.0);
                            ui.vertical(|ui| {
                                micro_label(ui, "BREAK");
                                ui.add_space(4.0);
                                flat_input(ui, 140.0, &mut self.cfg_break, "5");
                            });
                        });
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label(theme::t("auto-start next phase", 12.0).color(theme::text_muted()));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let mut on = self.cfg_auto;
                                if legacy::switch(ui, &mut on) {
                                    self.cfg_auto = on;
                                }
                            });
                        });
                        ui.add_space(12.0);
                        let w = ui.available_width();
                        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
                        ui.painter().rect_filled(r, 0.0, Color32::from_white_alpha(18));
                        ui.add_space(12.0);
                        micro_label(ui, "CONTEXT");
                        ui.add_space(6.0);
                        let cats = self.categories.clone();
                        let cur_cat = self.pomo.category.as_ref().map(|c| c.id);
                        let selected_cat = self
                            .pomo
                            .category
                            .as_ref()
                            .map(|c| c.name.clone())
                            .unwrap_or_else(|| "Unallocated".into());
                        egui::ComboBox::from_id_salt("mono-modal-cat")
                            .width(w)
                            .selected_text(selected_cat)
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_label(cur_cat.is_none(), "Unallocated")
                                    .clicked()
                                {
                                    let _ = self
                                        .db
                                        .pomo_action(PomoAction::SetCategory(None));
                                    self.reload_timer();
                                }
                                for c in &cats {
                                    if ui.selectable_label(Some(c.id) == cur_cat, &c.name).clicked() {
                                        let _ =
                                            self.db.pomo_action(PomoAction::SetCategory(Some(c.id)));
                                        self.reload_timer();
                                    }
                                }
                            });
                        ui.add_space(8.0);
                        let subjects = self.subjects.clone();
                        let cur_subj = self.pomo.subject.as_ref().map(|s| s.id);
                        let selected_subj = self
                            .pomo
                            .subject
                            .as_ref()
                            .map(|s| s.name.clone())
                            .unwrap_or_else(|| "none".into());
                        egui::ComboBox::from_id_salt("mono-modal-subj")
                            .width(w)
                            .selected_text(selected_subj)
                            .show_ui(ui, |ui| {
                                if ui.selectable_label(cur_subj.is_none(), "none").clicked() {
                                    let _ = self.db.pomo_action(PomoAction::SetSubject(None));
                                    self.reload_timer();
                                }
                                for (id, name, group) in &subjects {
                                    if ui
                                        .selectable_label(
                                            Some(*id) == cur_subj,
                                            format!("{group} · {name}"),
                                        )
                                        .clicked()
                                    {
                                        let _ = self
                                            .db
                                            .pomo_action(PomoAction::SetSubject(Some(*id)));
                                        self.reload_timer();
                                    }
                                }
                            });
                        if let Some((msg, ok, at)) = &self.cfg_msg {
                            if at.elapsed().as_secs() < 3 {
                                ui.add_space(6.0);
                                ui.label(theme::t(msg.clone(), 11.5).color(if *ok {
                                    theme::success()
                                } else {
                                    theme::error()
                                }));
                            }
                        }
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if legacy::btn_sm(ui, "Save", BtnKind::Primary) {
                                    save = true;
                                }
                                if legacy::btn_sm(ui, "Cancel", BtnKind::Secondary) {
                                    close = true;
                                }
                            });
                        });
                    },
                );
            });
        if save {
            let focus: i64 = self.cfg_focus.trim().parse().unwrap_or(-1);
            let brk: i64 = self.cfg_break.trim().parse().unwrap_or(-1);
            if !(1..=600).contains(&focus) || !(1..=600).contains(&brk) {
                self.cfg_msg = Some((
                    "focus and break must be 1..600".into(),
                    false,
                    Instant::now(),
                ));
            } else {
                let _ = self.db.pomo_action(PomoAction::Config {
                    focus_min: focus,
                    break_min: brk,
                    auto_next: self.cfg_auto,
                });
                self.reload_timer();
                close = true;
            }
        }
        if close {
            self.mono_modal = None;
            self.cfg_msg = None;
        }
    }

    fn v2_log_modal(&mut self, ctx: &egui::Context) {
        let mut close = false;
        let mut submit = false;
        egui::Area::new(egui::Id::new("mono-log-modal"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                theme::textured_panel(
                    ui,
                    self.ceramic.id(),
                    Some(340.0),
                    Margin::symmetric(16, 16),
                    |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                        ui.horizontal(|ui| {
                            ui.label(theme::b("Log time", 13.0).color(theme::ink()));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if v2_close_x(ui) {
                                    close = true;
                                }
                            });
                        });
                        ui.add_space(12.0);
                        micro_label(ui, "DATE");
                        ui.add_space(4.0);
                        flat_input(ui, ui.available_width(), &mut self.log_date, "YYYY-MM-DD");
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                micro_label(ui, "START");
                                ui.add_space(4.0);
                                flat_input(ui, 140.0, &mut self.log_start, "HH:MM");
                            });
                            ui.add_space(10.0);
                            ui.vertical(|ui| {
                                micro_label(ui, "END");
                                ui.add_space(4.0);
                                flat_input(ui, 140.0, &mut self.log_end, "HH:MM");
                            });
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                micro_label(ui, "OR MIN");
                                ui.add_space(4.0);
                                flat_input(ui, 140.0, &mut self.log_minutes, "min");
                            });
                            ui.add_space(10.0);
                            ui.vertical(|ui| {
                                micro_label(ui, "CATEGORY");
                                ui.add_space(4.0);
                                let cats = self.categories.clone();
                                let selected = cats
                                    .iter()
                                    .find(|c| Some(c.id) == self.log_category)
                                    .map(|c| c.name.clone())
                                    .unwrap_or_else(|| "Unallocated".into());
                                egui::ComboBox::from_id_salt("mono-log-cat")
                                    .width(140.0)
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
                                                .selectable_label(
                                                    Some(c.id) == self.log_category,
                                                    &c.name,
                                                )
                                                .clicked()
                                            {
                                                self.log_category = Some(c.id);
                                            }
                                        }
                                    });
                            });
                        });
                        ui.add_space(8.0);
                        micro_label(ui, "SUBJECT");
                        ui.add_space(4.0);
                        let subjects = self.subjects.clone();
                        let selected = subjects
                            .iter()
                            .find(|(id, _, _)| Some(*id) == self.log_subject)
                            .map(|(_, name, _)| name.clone())
                            .unwrap_or_else(|| "none".into());
                        egui::ComboBox::from_id_salt("mono-log-subj")
                            .width(ui.available_width())
                            .selected_text(selected)
                            .show_ui(ui, |ui| {
                                if ui.selectable_label(self.log_subject.is_none(), "none").clicked() {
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
                        if let Some((msg, ok, at)) = &self.log_msg {
                            if !*ok && at.elapsed().as_secs() < 5 {
                                ui.add_space(6.0);
                                ui.label(theme::t(msg.clone(), 11.5).color(theme::error()));
                            }
                        }
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let label = if self.log_editing.is_some() {
                                    "Save"
                                } else {
                                    "Add"
                                };
                                if legacy::btn_sm(ui, label, BtnKind::Primary) {
                                    submit = true;
                                }
                                if legacy::btn_sm(ui, "Cancel", BtnKind::Secondary) {
                                    close = true;
                                }
                            });
                        });
                    },
                );
            });
        if submit {
            self.commit_log();
            if let Some((_, true, _)) = self.log_msg {
                close = true;
            }
        }
        if close {
            self.mono_modal = None;
            if self.log_editing.is_some() {
                self.log_editing = None;
            }
            self.log_msg = None;
        }
    }

    fn v2_import_modal(&mut self, ctx: &egui::Context) {
        let mut close = false;
        let mut preview = false;
        let mut import = false;
        egui::Area::new(egui::Id::new("mono-import-modal"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                theme::textured_panel(
                    ui,
                    self.ceramic.id(),
                    Some(380.0),
                    Margin::symmetric(16, 16),
                    |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                        ui.horizontal(|ui| {
                            ui.label(theme::b("Import from pomofocus", 13.0).color(theme::ink()));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if v2_close_x(ui) {
                                    close = true;
                                }
                            });
                        });
                        ui.add_space(10.0);
                        micro_label(ui, "PASTE ROWS");
                        ui.add_space(4.0);
                        ui.add(
                            egui::TextEdit::multiline(&mut self.import_text)
                                .hint_text("23-Sep-2026\n14:39 ~ 16:56\nclickhouse\n113")
                                .desired_width(f32::INFINITY)
                                .desired_rows(5)
                                .font(theme::regular_font(11.5)),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            theme::t(
                                "Duplicates are skipped. Preview shows the parsed rows before importing.",
                                11.0,
                            )
                            .color(theme::text_faint()),
                        );
                        if !self.import_msg.is_empty() {
                            ui.add_space(6.0);
                            ui.label(theme::t(self.import_msg.clone(), 11.0).color(theme::text_muted()));
                        }
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if legacy::btn_sm(ui, "Import", BtnKind::Primary) {
                                    import = true;
                                }
                                if legacy::btn_sm(ui, "Preview", BtnKind::Secondary) {
                                    preview = true;
                                }
                                if legacy::btn_sm(ui, "Cancel", BtnKind::Secondary) {
                                    close = true;
                                }
                            });
                        });
                    },
                );
            });
        if preview || import {
            let text = self.import_text.clone();
            if text.trim().is_empty() {
                self.import_msg = "nothing to import".into();
            } else {
                match self.db.import_pomofocus(&text, preview) {
                    Ok(res) => {
                        if preview {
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
                            let msg = format!(
                                "imported {}, skipped {} (duplicates) of {} parsed.",
                                res.imported, res.skipped, res.parsed
                            );
                            self.import_msg = msg.clone();
                            self.toast(msg);
                            self.reload_periods();
                            close = true;
                        }
                    }
                    Err(e) => self.import_msg = e.to_string(),
                }
            }
        }
        if close {
            self.mono_modal = None;
            self.import_msg.clear();
        }
    }
}

// ------------------------------------------------------------------ free widgets

fn v2_wc(ui: &mut Ui, kind: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    let hover = response.hovered();
    if hover {
        let fill = if kind == "close" {
            theme::error()
        } else {
            Color32::from_white_alpha(14)
        };
        ui.painter().rect_filled(rect, 6.0, fill);
    }
    let color = if hover && kind == "close" {
        Color32::WHITE
    } else if hover {
        theme::ink()
    } else {
        theme::text_muted()
    };
    legacy::icon_at(
        ui.painter(),
        kind,
        rect.center(),
        if kind == "x" { 13.0 } else { 12.0 },
        color,
    );
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.clicked()
}

fn v2_close_x(ui: &mut Ui) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
    let hover = response.hovered();
    if hover {
        ui.painter()
            .rect_filled(rect, 6.0, Color32::from_white_alpha(18));
    }
    legacy::icon_at(
        ui.painter(),
        "x",
        rect.center(),
        11.0,
        if hover { theme::ink() } else { theme::text_faint() },
    );
    response.clicked()
}

fn v2_rail_item(ui: &mut Ui, icon_name: &str, active: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(50.0, 34.0), Sense::click());
    let hover = response.hovered() || response.contains_pointer();
    if hover && !active {
        ui.painter().rect_filled(
            rect.shrink2(Vec2::new(8.0, 0.0)),
            8.0,
            Color32::from_white_alpha(12),
        );
    }
    if active {
        let x = rect.left() + 0.5;
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(x - 3.0, rect.top() + 8.0),
                Vec2::new(8.0, rect.height() - 16.0),
            ),
            2.0,
            Color32::from_white_alpha(22),
        );
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(x, rect.top() + 8.0),
                Vec2::new(2.0, rect.height() - 16.0),
            ),
            1.0,
            Color32::WHITE,
        );
    }
    let color = if active || hover {
        Color32::WHITE
    } else {
        Color32::from_rgba_unmultiplied(241, 243, 247, 107)
    };
    legacy::icon_at(ui.painter(), icon_name, rect.center(), 17.0, color);
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.on_hover_text(icon_name).clicked()
}

fn v2_add_group_row(ui: &mut Ui, w: f32, h: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hover = resp.hovered();
    let color = if hover {
        theme::text_muted()
    } else {
        theme::text_faint()
    };
    let stroke = Stroke::new(1.0_f32, Color32::from_white_alpha(if hover { 30 } else { 18 }));
    // dashed top/bottom edges + solid rounded corners approximated with dashed lines
    let r = 12.0;
    let l = rect.left();
    let t = rect.top();
    let rr = rect.right();
    let b = rect.bottom();
    let dash = |p: &egui::Painter, pts: [Pos2; 2]| {
        p.add(Shape::dashed_line(&pts, stroke, 5.0, 4.0));
    };
    dash(ui.painter(), [Pos2::new(l + r, t), Pos2::new(rr - r, t)]);
    dash(ui.painter(), [Pos2::new(l + r, b), Pos2::new(rr - r, b)]);
    dash(ui.painter(), [Pos2::new(l, t + r), Pos2::new(l, b - r)]);
    dash(ui.painter(), [Pos2::new(rr, t + r), Pos2::new(rr, b - r)]);
    let label = "Add group";
    let g = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::new(11.5, theme::medium_family()),
        color,
    );
    let total_w = 11.0 + 7.0 + g.size().x;
    let sx = rect.center().x - total_w / 2.0;
    legacy::icon_at(ui.painter(), "plus", Pos2::new(sx + 5.0, rect.center().y), 11.0, color);
    ui.painter().galley(
        Pos2::new(sx + 18.0, rect.center().y - g.size().y / 2.0),
        g,
        color,
    );
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn v2_hairline(ui: &mut Ui) {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
    ui.painter()
        .rect_filled(r, 0.0, Color32::from_white_alpha(9));
}

fn v2_set_row(ui: &mut Ui, title: &str, desc: &str, right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_width(ui.available_width());
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(
                egui::RichText::new(title)
                    .family(theme::medium_family())
                    .size(12.0)
                    .color(theme::ink()),
            );
            ui.label(theme::t(desc, 11.0).color(theme::text_faint()));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                right(ui);
            });
        });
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
