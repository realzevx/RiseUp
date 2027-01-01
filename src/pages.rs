//! Today, Workout, Nutrition and Blocker.

use crate::figure::Move;
use crate::logic::{self, Targets};
use crate::theme::*;
use crate::App;
use eframe::egui::{self, vec2, Align2, Button, FontId, Id, RichText, Sense, Ui};
use std::time::{Duration, Instant};

const UNLOCK_PHRASE: &str = "I choose to turn my protection off";
const UNLOCK_WAIT: u64 = 60;

impl App {
    /// Today's exercises one after another, each with a moving example.
    fn preview_card(&mut self, ui: &mut Ui) {
        let plan = &logic::WEEK[logic::weekday(self.state.day)];
        let count = plan.exercises.len();
        if self.preview.1.elapsed() > Duration::from_secs(8) {
            self.preview = (self.preview.0 + 1, Instant::now());
        }
        let i = self.preview.0 % count;
        let (name, sets) = plan.exercises[i];
        let movement = Move::for_exercise(name);
        card(ui, |ui| {
            heading(ui, &format!("Do this today: {}", plan.title));
            demo(ui, movement, 210.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(name).size(17.0).strong());
                ui.label(RichText::new(sets).color(accent()));
                note(ui, movement.tip());
            });
            ui.horizontal(|ui| {
                if ui.button("◀").clicked() {
                    self.preview = (i + count - 1, Instant::now());
                }
                if ui.button("▶").clicked() {
                    self.preview = (i + 1, Instant::now());
                }
                note(ui, &format!("{} of {count}", i + 1));
                if primary(ui, true, "Open workout").clicked() {
                    let today = logic::weekday(self.state.day);
                    self.go(1);
                    self.day_tab = today;
                    self.demo_index = i;
                }
            });
        });
    }

    pub fn today_page(&mut self, ui: &mut Ui) {
        // A new quote every 12 seconds, fading in and out.
        let t = self.started.elapsed().as_secs_f32();
        let slot = t % 12.0;
        let fade = if reduced_motion() { 1.0 } else { slot.min(12.0 - slot).clamp(0.0, 1.0) };
        let index = (self.state.day as usize + (t / 12.0) as usize) % logic::QUOTES.len();
        card(ui, |ui| {
            let quote = RichText::new(logic::QUOTES[index]).size(21.0).strong();
            ui.label(quote.color(TEXT.gamma_multiply(fade)));
        });

        split(ui, 2, |cols| {
            self.preview_card(cols.at(0));

            let done = self.state.habits.count_ones();
            let total = logic::HABITS.len() as u32;
            card(cols.at(1), |ui| {
                heading(ui, "Today's habits");
                ring(ui, done as f32 / total as f32, &format!("{done}/{total}"));
                for (i, name) in logic::HABITS.iter().enumerate() {
                    let mut on = self.state.habits & (1 << i) != 0;
                    if ui.checkbox(&mut on, *name).changed() {
                        self.state.set_habit(i, on);
                        self.save();
                    }
                }
                note(ui, &format!("{} habits keeps your streak alive.", logic::STREAK_GOAL));
            });
            card(cols.at(1), |ui| {
                heading(ui, "Advice for today");
                ui.label(logic::ADVICE[self.state.day as usize % logic::ADVICE.len()]);
            });
        });
    }

    pub fn workout_page(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for (i, w) in logic::WEEK.iter().enumerate() {
                if pill(ui, w.day, self.day_tab == i) {
                    self.day_tab = i;
                    self.demo_index = 0;
                }
            }
        });
        let plan = &logic::WEEK[self.day_tab];
        let is_today = self.day_tab == logic::weekday(self.state.day);
        split(ui, 2, |cols| {
            card(cols.at(0), |ui| {
                heading(ui, plan.title);
                if !is_today {
                    note(ui, "You can tick exercises on their own day.");
                }
                for (i, (name, sets)) in plan.exercises.iter().enumerate() {
                    ui.separator();
                    ui.horizontal(|ui| {
                        let mut on = is_today && self.state.exercises & (1 << i) != 0;
                        if ui.add_enabled(is_today, egui::Checkbox::without_text(&mut on)).changed() {
                            self.state.exercises ^= 1 << i;
                            self.save();
                        }
                        ui.vertical(|ui| {
                            if ui.selectable_label(self.demo_index == i, *name).clicked() {
                                self.demo_index = i;
                            }
                            note(ui, sets);
                        });
                    });
                }
            });

            let (name, _) = plan.exercises[self.demo_index % plan.exercises.len()];
            let movement = Move::for_exercise(name);
            card(cols.at(1), |ui| {
                heading(ui, name);
                demo(ui, movement, 240.0);
                ui.vertical_centered(|ui| note(ui, movement.tip()));
            });
            card(cols.at(1), |ui| {
                heading(ui, "Rest timer");
                let total = self.state.rest_secs;
                let left = self
                    .rest_until
                    .map_or(0.0, |end| end.saturating_duration_since(Instant::now()).as_secs_f32());
                ring(ui, left / total as f32, &format!("{}s", left.ceil() as u32));
                ui.vertical_centered(|ui| {
                    if primary(ui, true, &format!("Rest {total} s")).clicked() {
                        self.rest_until = Some(Instant::now() + Duration::from_secs(total as u64));
                    }
                });
                if left > 0.0 {
                    ui.ctx().request_repaint();
                }
            });
        });
        note(ui, "Stop if you feel sharp pain, chest pain or dizziness. Check with a doctor first if you have a health condition.");
    }

    pub fn quests_page(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            heading(ui, "Event");
            ui.label(logic::event(self.state.day).1);
        });
        for q in logic::quests(&self.state) {
            card(ui, |ui| {
                heading(ui, q.name);
                note(ui, &format!("{} of {}. Reward: {} points and {} bonus XP", q.done, q.goal, q.points, q.xp));
                ui.add(egui::ProgressBar::new(q.done as f32 / q.goal as f32).fill(accent()));
                if self.state.claimed.contains(&(q.key, q.id)) {
                    ui.colored_label(GREEN, "Claimed");
                } else if primary(ui, q.done >= q.goal, "Claim reward").clicked() {
                    self.state.claim(q.id);
                    self.save();
                }
            });
        }
    }

    pub fn focus_page(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            heading(ui, "Start focus mode");
            note(ui, "Hides everything but the timer. Keep the app open until it ends.");
            ui.horizontal(|ui| {
                for minutes in [15u64, 25, 50] {
                    if primary(ui, true, &format!("Focus {minutes} min")).clicked() {
                        self.focus_until = Some(Instant::now() + Duration::from_secs(minutes * 60));
                    }
                }
            });
        });
    }

    pub fn nutrition_page(&mut self, ui: &mut Ui) {
        match logic::targets(&self.state.profile) {
            Targets::Minor => card(ui, |ui| {
                heading(ui, "Eat well and keep growing");
                ui.label("Under 18, skip calorie cutting. Eat regular balanced meals and ask a doctor or dietitian about weight goals.");
            }),
            Targets::Adult { calories, protein_g, water_l, goal } => {
                heading(ui, goal);
                split(ui, 3, |c| {
                    tile(c.at(0), "kcal per day", calories as f32, 0, accent());
                    tile(c.at(1), "grams of protein", protein_g as f32, 0, GREEN);
                    tile(c.at(2), "litres of water", water_l, 1, accent());
                });
                note(ui, "Estimates, not medical advice. Pregnant, breastfeeding, unwell or with a history of eating problems? Ask a professional instead.");
            }
        }

        let before = self.state.profile;
        split(ui, 2, |cols| {
            card(cols.at(0), |ui| {
                heading(ui, "About you");
                let p = &mut self.state.profile;
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut p.male, true, "Male");
                    ui.selectable_value(&mut p.male, false, "Female");
                });
                ui.add(egui::Slider::new(&mut p.age, 13..=90).text("age"));
                ui.add(egui::Slider::new(&mut p.height_cm, 130.0..=220.0).fixed_decimals(0).text("cm"));
                ui.add(egui::Slider::new(&mut p.weight_kg, 35.0..=200.0).fixed_decimals(1).text("kg"));
                for (i, name) in ["Mostly sitting", "Lightly active", "Very active"].iter().enumerate() {
                    ui.radio_value(&mut p.activity, i as u8, *name);
                }
            });
            card(cols.at(1), |ui| {
                heading(ui, "Sample day");
                for (meal, food) in logic::MEALS {
                    ui.label(RichText::new(meal).strong().color(GREEN));
                    ui.label(food);
                }
            });
        });
        if before != self.state.profile {
            self.save();
        }

        card(ui, |ui| {
            heading(ui, "Weight trend");
            if primary(ui, true, "Save today's weight").clicked() {
                self.state.log_weight();
                self.save();
            }
            chart(ui, &self.state.weights);
        });
    }

    pub fn blocker_page(&mut self, ui: &mut Ui) {
        let glow = ui.ctx().animate_bool_with_time(Id::new("shield"), self.blocked, dur(0.6));
        let busy = self.job.is_some();
        card(ui, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 140.0), Sense::hover());
            let color = mix(MUTED, GREEN, glow);
            let pulse = if reduced_motion() {
                0.5
            } else {
                (ui.input(|i| i.time) as f32 * 2.0).sin() * 0.5 + 0.5
            };
            ui.painter().circle_filled(rect.center(), 48.0 + 14.0 * pulse * glow, color.gamma_multiply(0.18));
            ui.painter().circle_filled(rect.center(), 44.0, color);
            let word = if self.blocked { "ON" } else { "OFF" };
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, word, FontId::proportional(24.0), BG);
            if self.blocked && !reduced_motion() {
                ui.ctx().request_repaint_after(Duration::from_millis(33));
            }
            ui.vertical_centered(|ui| {
                ui.label("Blocks a list of adult sites and uses a family DNS filter. Windows will ask for administrator permission.");
                let label = if self.blocked { "Update protection" } else { "Turn protection on" };
                if primary(ui, !busy, label).clicked() {
                    self.start_job(ui.ctx(), true);
                }
            });
        });

        card(ui, |ui| {
            heading(ui, "Your own blocked sites");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.new_site).hint_text("example.com"));
                if ui.button("Add").clicked() {
                    match logic::clean_domain(&self.new_site) {
                        Some(d) => {
                            if !self.state.custom.contains(&d) {
                                self.state.custom.push(d);
                                self.save();
                            }
                            self.new_site.clear();
                            self.message = "Added. Press the protection button to apply it.".into();
                        }
                        None => self.message = "That does not look like a website address.".into(),
                    }
                }
            });
            // Sites can only be removed while protection is off.
            let mut remove = None;
            for (i, site) in self.state.custom.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(site.as_str());
                    if !self.blocked && ui.small_button("Remove").clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                self.state.custom.remove(i);
                self.save();
            }
        });

        if !self.blocked {
            return;
        }
        card(ui, |ui| {
            heading(ui, "Turning it off");
            match self.unlock_since {
                None => {
                    if ui.button("I want to turn it off").clicked() {
                        self.unlock_since = Some(Instant::now());
                        self.unlock_text.clear();
                    }
                }
                Some(since) => {
                    let left = UNLOCK_WAIT.saturating_sub(since.elapsed().as_secs());
                    ui.label(format!("Urges pass. Wait {left}s, breathe, then type: {UNLOCK_PHRASE}"));
                    ui.text_edit_singleline(&mut self.unlock_text);
                    let ready = left == 0 && self.unlock_text.trim() == UNLOCK_PHRASE && !busy;
                    ui.horizontal(|ui| {
                        if primary(ui, true, "Keep me protected").clicked() {
                            self.unlock_since = None;
                        }
                        if ui.add_enabled(ready, Button::new("Turn off")).clicked() {
                            self.unlock_since = None;
                            self.start_job(ui.ctx(), false);
                        }
                    });
                    ui.ctx().request_repaint_after(Duration::from_millis(250));
                }
            }
        });
    }
}
