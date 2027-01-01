//! Colours and the reusable pieces every page is built from.

use crate::figure::Move;
use eframe::egui::{
    self, vec2, Align2, Button, Color32, CursorIcon, FontId, Frame, Id, Pos2, Response, RichText,
    Rounding, Sense, Shape, Stroke, TextureHandle, TextureOptions, Ui,
};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::Duration;

pub const BG: Color32 = Color32::from_rgb(12, 14, 22);
pub const CARD: Color32 = Color32::from_rgb(18, 18, 22);
pub const LINE: Color32 = Color32::from_rgb(40, 40, 48);
pub const TEXT: Color32 = Color32::from_rgb(234, 237, 247);
pub const MUTED: Color32 = Color32::from_rgb(180, 188, 212);
pub const GREEN: Color32 = Color32::from_rgb(64, 214, 160);
pub const RED: Color32 = Color32::from_rgb(255, 107, 120);

pub const ACCENTS: [(&str, Color32); 4] = [
    ("Violet", Color32::from_rgb(124, 108, 255)),
    ("Blue", Color32::from_rgb(56, 142, 255)),
    ("Orange", Color32::from_rgb(240, 128, 48)),
    ("Pink", Color32::from_rgb(232, 84, 160)),
];

static ACCENT: AtomicU8 = AtomicU8::new(0);
static REDUCE: AtomicBool = AtomicBool::new(false);

pub const MOBILE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// Side by side on a wide screen, stacked on a phone.
pub enum Cols<'a> {
    One(&'a mut Ui),
    Many(&'a mut [Ui]),
}

impl Cols<'_> {
    pub fn at(&mut self, i: usize) -> &mut Ui {
        match self {
            Cols::One(ui) => ui,
            Cols::Many(list) => &mut list[i],
        }
    }
}

pub fn split(ui: &mut Ui, n: usize, add: impl FnOnce(&mut Cols<'_>)) {
    if ui.available_width() < 640.0 {
        add(&mut Cols::One(ui));
    } else {
        ui.columns(n, |list| add(&mut Cols::Many(list)));
    }
}

pub fn accent() -> Color32 {
    ACCENTS[ACCENT.load(Ordering::Relaxed) as usize % ACCENTS.len()].1
}

pub fn reduced_motion() -> bool {
    REDUCE.load(Ordering::Relaxed)
}

/// Animation length in seconds, zero when motion is reduced.
pub fn dur(seconds: f32) -> f32 {
    if reduced_motion() { 0.0 } else { seconds }
}

pub fn apply(ctx: &egui::Context, accent_index: u8, reduce: bool) {
    ACCENT.store(accent_index, Ordering::Relaxed);
    REDUCE.store(reduce, Ordering::Relaxed);
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.extreme_bg_color = Color32::from_black_alpha(100);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = accent().gamma_multiply(0.6);
    v.hyperlink_color = accent();
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
        w.rounding = Rounding::same(8.0);
    }
    v.widgets.inactive.weak_bg_fill = LINE;
    v.widgets.inactive.bg_fill = LINE;
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(12.0, 10.0);
        s.spacing.button_padding = vec2(16.0, 9.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.slider_width = 220.0;
    });
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

/// A plain black screen behind the glass.
pub fn backdrop(ctx: &egui::Context) {
    let painter = ctx.layer_painter(egui::LayerId::background());
    painter.rect_filled(ctx.screen_rect(), 0.0, Color32::BLACK);
}

pub fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    Frame::none()
        .fill(CARD)
        .stroke(Stroke::new(1.0, LINE))
        .rounding(12.0)
        .inner_margin(18.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    ui.add_space(6.0);
}

/// A centred pop-up that dims and blocks everything behind it.
pub fn modal(ctx: &egui::Context, add: impl FnOnce(&mut Ui)) {
    let screen = ctx.screen_rect();
    egui::Area::new(Id::new("dim")).order(egui::Order::Middle).fixed_pos(screen.min).show(ctx, |ui| {
        let r = ui.allocate_response(screen.size(), Sense::click_and_drag());
        ui.painter().rect_filled(r.rect, 0.0, Color32::from_black_alpha(180));
    });
    egui::Area::new(Id::new("popup"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .show(ctx, |ui| {
            Frame::none()
                .fill(CARD)
                .stroke(Stroke::new(1.0, LINE))
                .rounding(12.0)
                .inner_margin(26.0)
                .show(ui, |ui| {
                    ui.set_width(340.0);
                    add(ui);
                })
                ;
        });
}

pub fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(18.0).strong());
}

pub fn note(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(13.0).color(MUTED));
}

pub fn primary(ui: &mut Ui, enabled: bool, text: &str) -> Response {
    let button = Button::new(RichText::new(text).strong().color(Color32::WHITE))
        .fill(accent())
        .min_size(vec2(130.0, 36.0));
    ui.add_enabled(enabled, button).on_hover_cursor(CursorIcon::PointingHand)
}

/// A small card with one big number.
pub fn tile(ui: &mut Ui, label: &str, target: f32, decimals: usize, color: Color32) {
    let value = ui.ctx().animate_value_with_time(Id::new(("tile", label)), target, dur(0.5));
    card(ui, |ui| {
        ui.label(RichText::new(format!("{value:.decimals$}")).size(30.0).strong().color(color));
        note(ui, label);
    });
}

pub fn pill(ui: &mut Ui, text: &str, selected: bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(64.0, 36.0), Sense::click());
    let r = r.on_hover_cursor(CursorIcon::PointingHand);
    let on = ui.ctx().animate_bool_with_time(r.id, selected, dur(0.2));
    let hover = ui.ctx().animate_bool_with_time(r.id.with("hover"), r.hovered(), dur(0.15));
    let rect = rect.expand(2.0 * hover);
    ui.painter().rect_filled(rect, 18.0, mix(LINE, accent(), on));
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(15.0), TEXT);
    r.clicked()
}

pub fn ring(ui: &mut Ui, target: f32, label: &str) {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 160.0), Sense::hover());
    let value = ui.ctx().animate_value_with_time(r.id, target.clamp(0.0, 1.0), dur(0.5));
    let center = rect.center();
    ui.painter().circle_stroke(center, 66.0, Stroke::new(12.0, BG));
    if value > 0.001 {
        let points: Vec<Pos2> = (0..=90)
            .map(|i| {
                let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * value * i as f32 / 90.0;
                center + vec2(a.cos(), a.sin()) * 66.0
            })
            .collect();
        ui.painter().add(Shape::line(points, Stroke::new(12.0, mix(accent(), GREEN, value))));
    }
    ui.painter().text(center, Align2::CENTER_CENTER, label, FontId::proportional(30.0), TEXT);
}

const CAT: &[u8] = include_bytes!("../assets/cat.png");

/// A round profile picture. Other people's data is untrusted, so size is limited.
pub fn avatar(ui: &mut Ui, pfp: &str, size: f32) {
    use base64::Engine;
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let id = Id::new(("pfp", pfp));
    let texture = ui.data(|d| d.get_temp::<TextureHandle>(id)).or_else(|| {
        let bytes = if pfp.is_empty() {
            CAT.to_vec()
        } else if pfp.len() <= 40_000 {
            base64::engine::general_purpose::STANDARD.decode(pfp).ok()?
        } else {
            return None;
        };
        let mut reader = image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(128);
        limits.max_image_height = Some(128);
        reader.limits(limits);
        let img = reader.decode().ok()?.to_rgba8();
        let dims = [img.width() as usize, img.height() as usize];
        let pixels = egui::ColorImage::from_rgba_unmultiplied(dims, img.as_raw());
        let texture = ui.ctx().load_texture("pfp", pixels, TextureOptions::LINEAR);
        ui.data_mut(|d| d.insert_temp(id, texture.clone()));
        Some(texture)
    });
    match texture {
        Some(t) => egui::Image::new(&t).rounding(size / 2.0).paint_at(ui, rect),
        None => {
            ui.painter().circle_filled(rect.center(), size / 2.0, LINE);
        }
    }
}

/// The samurai cat doing one exercise.
pub fn demo(ui: &mut Ui, movement: Move, height: f32) {
    const FUR: Color32 = Color32::from_rgb(52, 47, 40);
    const FAR: Color32 = Color32::from_rgb(32, 29, 25);
    const CREAM: Color32 = Color32::from_rgb(226, 207, 163);
    const BAND: Color32 = Color32::from_rgb(205, 88, 70);
    const HAIR: Color32 = Color32::from_rgb(255, 160, 0);
    const GOLD: Color32 = Color32::from_rgb(172, 148, 68);

    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let s = height.min(rect.width()) / 100.0;
    let origin = rect.center() - vec2(50.0, 50.0) * s;
    let time = ui.input(|i| i.time) as f32;
    // With reduced motion the cat holds the end position.
    let seconds = if reduced_motion() { movement.period() / 2.0 } else { time };
    let p = movement.pose(seconds).map(|(x, y)| origin + vec2(x, y) * s);
    let painter = ui.painter();
    // A light backdrop so the dark fur stands out.
    painter.circle_filled(rect.center(), 50.0 * s, Color32::from_rgb(132, 124, 110));
    let line = |a: Pos2, b: Pos2, w: f32, c: Color32| {
        painter.line_segment([a, b], Stroke::new(w * s, c));
        painter.circle_filled(a, w * s / 2.0, c);
        painter.circle_filled(b, w * s / 2.0, c);
    };
    let floor = origin.y + 93.0 * s;
    painter.line_segment([Pos2::new(origin.x, floor), Pos2::new(origin.x + 100.0 * s, floor)], Stroke::new(2.0, LINE));

    let (head, neck, hip) = (p[0], p[1], p[2]);
    // "up" and "front" follow the body, so the cat also works lying down.
    let up = (neck - hip).normalized();
    let front = vec2(-up.y, up.x);

    // Tail: a curl that sways behind the hips.
    let sway = if reduced_motion() { 0.0 } else { (time * 2.0).sin() * 2.0 };
    let tail = [(0.0, 0.0), (9.0, -6.0), (17.0, -4.0), (20.0, 4.0), (18.0, 11.0), (13.0, 9.0)];
    let tail: Vec<Pos2> = tail
        .iter()
        .enumerate()
        .map(|(i, &(back, rise))| hip - front * back * s + up * (rise + sway * i as f32 / 5.0) * s)
        .collect();
    painter.add(Shape::line(tail, Stroke::new(3.0 * s, FUR)));

    // Far limbs first.
    for (a, b, w) in [(2, 5, 7.0), (5, 6, 5.0), (1, 9, 5.5), (9, 10, 4.5)] {
        line(p[a], p[b], w, FAR);
    }
    // Katana on the back.
    let grip = neck - front * 8.0 * s + up * 12.0 * s;
    let guard = neck - front * 7.0 * s + up * 3.0 * s;
    let tip = hip - front * 5.0 * s - up * 12.0 * s;
    line(grip, tip, 2.2, Color32::from_rgb(18, 17, 13));
    line(guard - front * 3.0 * s, guard + front * 3.0 * s, 1.6, GOLD);
    painter.circle_filled(grip, 1.6 * s, GOLD);

    line(neck, hip, 15.0, FUR);
    line(neck + front * 3.5 * s, hip + front * 3.5 * s + up * 3.0 * s, 8.0, CREAM);
    for (a, b, w) in [(2, 3, 8.0), (3, 4, 5.5), (1, 7, 6.0), (7, 8, 5.0)] {
        line(p[a], p[b], w, FUR);
    }
    for i in [4, 8] {
        painter.circle_filled(p[i], 3.0 * s, CREAM);
    }

    // Head.
    let hu = (head - neck).normalized();
    let hf = vec2(-hu.y, hu.x);
    let at = |f: f32, u: f32| head + hf * f * s + hu * u * s;
    line(neck, head, 9.0, FUR);
    painter.circle_filled(head, 8.0 * s, FUR);
    painter.circle_filled(at(7.0, -2.5), 3.2 * s, CREAM);
    painter.circle_filled(at(9.6, -1.6), 1.1 * s, Color32::BLACK);
    painter.circle_filled(at(4.5, 0.5), 1.4 * s, Color32::WHITE);
    painter.circle_filled(at(5.0, 0.5), 0.8 * s, Color32::BLACK);
    // Curly orange top.
    for (f, u) in [(-5.5, 6.5), (-3.0, 8.8), (0.0, 9.6), (3.0, 8.8), (5.5, 6.5)] {
        painter.circle_filled(at(f, u), 2.8 * s, HAIR);
    }
    // Red headband with two tails.
    line(at(-7.0, 3.8), at(7.0, 3.8), 4.0, BAND);
    line(at(-7.5, 3.8), at(-14.0, 5.0 + sway), 2.0, BAND);
    line(at(-7.5, 3.8), at(-12.0, -2.0 - sway), 2.0, BAND);

    if movement.holds_weights() {
        painter.circle_filled(p[8], 3.5 * s, GREEN);
        painter.circle_filled(p[10], 2.5 * s, GREEN);
    }
    if !reduced_motion() {
        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }
}

pub fn chart(ui: &mut Ui, weights: &[(i64, f32)]) {
    if weights.len() < 2 {
        note(ui, "Save your weight on two different days to see the line.");
        return;
    }
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 130.0), Sense::hover());
    let area = rect.shrink(10.0);
    let low = weights.iter().map(|w| w.1).fold(f32::MAX, f32::min) - 0.5;
    let high = weights.iter().map(|w| w.1).fold(f32::MIN, f32::max) + 0.5;
    let first = weights[0].0;
    let span = (weights[weights.len() - 1].0 - first).max(1) as f32;
    let points: Vec<Pos2> = weights
        .iter()
        .map(|&(d, w)| {
            Pos2::new(
                area.left() + area.width() * (d - first) as f32 / span,
                area.bottom() - area.height() * (w - low) / (high - low),
            )
        })
        .collect();
    for p in &points {
        ui.painter().circle_filled(*p, 4.0, GREEN);
    }
    ui.painter().add(Shape::line(points, Stroke::new(2.5, GREEN)));
}
