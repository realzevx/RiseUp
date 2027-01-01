//! Android has no reliable text input in this toolkit, so the app draws its own keys.
use eframe::egui::{self, vec2, Align2, Button, Event, Id, Key, Order};

#[derive(Default)]
pub struct Keyboard {
    field: Option<Id>,
    pub queue: Vec<Event>,
    page: usize,
    tapped: bool,
}

const PAGES: [[&str; 4]; 3] = [
    ["1234567890", "qwertyuiop", "asdfghjkl@", "zxcvbnm._-"],
    ["1234567890", "QWERTYUIOP", "ASDFGHJKL@", "ZXCVBNM._-"],
    ["1234567890", "!#$%^&*()=", "+/\\|[]{}<>", ":;'\",?~`@."],
];

impl Keyboard {
    pub fn open(&self) -> bool {
        self.field.is_some()
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        self.tapped = false;
        if self.field.is_none() {
            return;
        }
        let width = ctx.screen_rect().width();
        egui::Area::new(Id::new("keys")).order(Order::Tooltip).anchor(Align2::CENTER_BOTTOM, vec2(0.0, -16.0)).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 5.0);
                ui.spacing_mut().button_padding = vec2(0.0, 0.0);
                let key = vec2((width - 48.0).min(600.0) / 10.0, 42.0);
                for row in PAGES[self.page] {
                    ui.horizontal(|ui| {
                        for c in row.chars() {
                            if ui.add_sized(key, Button::new(c.to_string())).clicked() {
                                self.queue.push(Event::Text(c.to_string()));
                                self.tapped = true;
                            }
                        }
                    });
                }
                ui.horizontal(|ui| {
                    let wide = vec2(key.x * 2.4, key.y);
                    if ui.add_sized(wide, Button::new("Aa / #")).clicked() {
                        self.page = (self.page + 1) % PAGES.len();
                        self.tapped = true;
                    }
                    if ui.add_sized(wide, Button::new("space")).clicked() {
                        self.queue.push(Event::Text(" ".into()));
                        self.tapped = true;
                    }
                    if ui.add_sized(wide, Button::new("delete")).clicked() {
                        self.queue.push(Event::Key {
                            key: Key::Backspace,
                            physical_key: None,
                            pressed: true,
                            repeat: false,
                            modifiers: Default::default(),
                        });
                        self.tapped = true;
                    }
                    if ui.add_sized(wide, Button::new("done")).clicked() {
                        if let Some(id) = self.field.take() {
                            ui.memory_mut(|m| m.surrender_focus(id));
                        }
                    }
                });
            });
        });
    }

    /// Call after the screen is drawn: tapping a key must not close the text field.
    pub fn finish(&mut self, ctx: &egui::Context) {
        if let (true, Some(id)) = (self.tapped, self.field) {
            ctx.memory_mut(|m| m.request_focus(id));
            ctx.request_repaint();
        } else {
            self.field = if ctx.wants_keyboard_input() { ctx.memory(|m| m.focused()) } else { None };
        }
    }
}
