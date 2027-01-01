//! Leaderboard, Profile and Settings, plus the network work behind them.

use crate::auth::{self, AuthError, Info, Session};
use crate::cloud::{self, Entry};
use crate::theme::*;
use crate::{logic, system, App};
use eframe::egui::{self, RichText, TextEdit, Ui};
use std::sync::mpsc::{channel, Receiver};

enum Outcome {
    Board(Vec<Entry>),
    Joined,
    Left,
    Info(Info),
    /// A change worked. Show the text and re-read the account.
    Changed(String),
    Note(String),
    Deleted,
    CodeSent,
}

type Reply = Result<(Session, Outcome), String>;

#[derive(Default)]
pub struct Account {
    job: Option<Receiver<Reply>>,
    board: Option<Vec<Entry>>,
    info: Option<Info>,
    asked_info: bool,
    asked_board: bool,
    message: String,
    password: String,
    new_password: String,
    delete_word: String,
    popup: bool,
    sent: bool,
    code: String,
}

impl Account {
    /// Forget typed secrets and reload fresh data on the next visit.
    pub fn leave_page(&mut self) {
        self.password.clear();
        self.new_password.clear();
        self.delete_word.clear();
        self.popup = false;
        self.sent = false;
        self.code.clear();
        self.message.clear();
        self.asked_info = false;
        self.asked_board = false;
    }
}

fn secret_field(ui: &mut Ui, value: &mut String, hint: &str) {
    ui.add(TextEdit::singleline(value).password(true).hint_text(hint).desired_width(260.0));
}

#[cfg(any(target_os = "android", target_os = "ios"))]
fn pick_picture() -> Option<Result<String, String>> {
    Some(Err("Choosing a photo is only in the computer version for now.".into()))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn pick_picture() -> Option<Result<String, String>> {
    use base64::Engine;
    let path = rfd::FileDialog::new().add_filter("Pictures", &["png", "jpg", "jpeg"]).pick_file()?;
    let encode = || -> Result<String, image::ImageError> {
        let small = image::open(path)?.resize_to_fill(64, 64, image::imageops::FilterType::Triangle);
        let mut out = std::io::Cursor::new(Vec::new());
        small.to_rgba8().write_to(&mut out, image::ImageFormat::Png)?;
        Ok(base64::engine::general_purpose::STANDARD.encode(out.into_inner()))
    };
    Some(encode().map_err(|_| "Could not read that picture.".into()))
}

impl App {
    fn busy(&self) -> bool {
        self.account.job.is_some()
    }

    /// Runs network work in the background with a copy of the sign-in.
    fn run(
        &mut self,
        ctx: &egui::Context,
        work: impl FnOnce(Session) -> Result<(Session, Outcome), AuthError> + Send + 'static,
    ) {
        let Some(session) = self.session.clone() else { return };
        if self.busy() {
            return;
        }
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(work(session).map_err(|e| e.message()));
            ctx.request_repaint();
        });
        self.account.job = Some(rx);
    }

    pub fn poll_account(&mut self, ctx: &egui::Context) {
        let Some(reply) = self.account.job.as_ref().and_then(|rx| rx.try_recv().ok()) else { return };
        self.account.job = None;
        let (session, outcome) = match reply {
            Ok(done) => done,
            Err(e) => {
                self.account.message = e;
                return;
            }
        };
        if !matches!(outcome, Outcome::Deleted) {
            if let Err(e) = system::write_session(&session.uid, &session.email, &session.refresh_token) {
                self.account.message = format!("Could not remember your sign-in: {e}");
            }
            self.session = Some(session.clone());
        }
        match outcome {
            Outcome::Board(entries) => self.account.board = Some(entries),
            Outcome::Joined => {
                self.account.message.clear();
                self.state.share = true;
                self.account.asked_board = false;
                self.save();
            }
            Outcome::Left => {
                self.state.share = false;
                self.account.asked_board = false;
                self.account.message = "Your entry was removed.".into();
                self.save();
            }
            Outcome::Info(info) => self.account.info = Some(info),
            Outcome::CodeSent => {
                self.account.message.clear();
                self.account.sent = true;
            }
            Outcome::Changed(text) => {
                self.account.leave_page();
                self.account.message = text;
            }
            Outcome::Note(text) => self.account.message = text,
            Outcome::Deleted => {
                system::delete_account_data(&session.uid);
                self.sign_out(ctx);
            }
        }
    }

    // ----- leaderboard -----

    fn publish_and_load(&mut self, ctx: &egui::Context) {
        let share = self.state.share;
        let pfp = self.state.pfp.clone();
        let name = self.display_name();
        let points = logic::points(&self.state).min(100_000);
        let streak = logic::streak(&self.state.done_days, self.state.day);
        self.run(ctx, move |s| {
            let s = auth::refresh(s)?;
            if share {
                cloud::publish(&s, &name, points, streak, &pfp)?;
            }
            let entries = cloud::top(&s)?;
            Ok((s, Outcome::Board(entries)))
        });
    }

    pub fn leaderboard_page(&mut self, ui: &mut Ui) {
        if !self.account.asked_board && !self.busy() {
            self.account.asked_board = true;
            self.publish_and_load(ui.ctx());
        }
        let busy = self.busy();
        card(ui, |ui| {
            if self.state.share {
                heading(ui, &format!("You are on the board as {}", self.display_name()));
                note(ui, "Others see only this name, your picture, points and your streak. Change the name on Profile.");
                ui.horizontal(|ui| {
                    if primary(ui, !busy, "Refresh").clicked() {
                        self.account.message.clear();
                        self.publish_and_load(ui.ctx());
                    }
                    if ui.add_enabled(!busy, egui::Button::new("Leave leaderboard")).clicked() {
                        self.run(ui.ctx(), |s| {
                            let s = auth::refresh(s)?;
                            cloud::leave(&s)?;
                            Ok((s, Outcome::Left))
                        });
                    }
                });
            } else {
                heading(ui, "Join the leaderboard?");
                ui.label(format!("Signed-in users will see the name \"{}\", your points and your streak.", self.display_name()));
                note(ui, "Your email, weight, habits and blocker settings stay private.");
                if primary(ui, !busy, "Join").clicked() {
                    let name = self.display_name();
                    let points = logic::points(&self.state).min(100_000);
                    let streak = logic::streak(&self.state.done_days, self.state.day);
                    let pfp = self.state.pfp.clone();
                    self.run(ui.ctx(), move |s| {
                        let s = auth::refresh(s)?;
                        cloud::publish(&s, &name, points, streak, &pfp)?;
                        Ok((s, Outcome::Joined))
                    });
                }
            }
            if !self.account.message.is_empty() {
                ui.colored_label(GREEN, &self.account.message);
            }
        });

        let me = self.session.as_ref().map_or("", |s| s.uid.as_str());
        card(ui, |ui| {
            heading(ui, "Top 50");
            if busy {
                ui.spinner();
            }
            match &self.account.board {
                None => note(ui, "Nothing loaded yet."),
                Some(list) if list.is_empty() => note(ui, "No one is here yet. Be the first."),
                Some(list) => {
                    egui::Grid::new("board").num_columns(4).striped(true).spacing([40.0, 12.0]).show(ui, |ui| {
                        for title in ["Rank", "Name", "Streak", "Points"] {
                            note(ui, title);
                        }
                        ui.end_row();
                        for (i, e) in list.iter().enumerate() {
                            let color = if e.uid == me { accent() } else { TEXT };
                            let rank = match i {
                                0 => "🥇".to_string(),
                                1 => "🥈".to_string(),
                                2 => "🥉".to_string(),
                                _ => (i + 1).to_string(),
                            };
                            ui.label(rank);
                            ui.horizontal(|ui| {
                                avatar(ui, &e.pfp, 32.0);
                                ui.label(RichText::new(&e.name).strong().color(color));
                            });
                            ui.label(format!("{} days", e.streak));
                            ui.label(RichText::new(e.points.to_string()).color(color));
                            ui.end_row();
                        }
                    });
                }
            }
        });
    }

    // ----- profile -----

    pub fn profile_page(&mut self, ui: &mut Ui) {
        let points = logic::points(&self.state);
        let xp = logic::xp(&self.state);
        let (level, progress) = logic::level(xp);
        let streak = logic::streak(&self.state.done_days, self.state.day);
        let best = logic::best_streak(&self.state.done_days);
        let good_days = self.state.done_days.len();

        card(ui, |ui| {
            heading(ui, &format!("{}, level {level} {}", self.display_name(), logic::rank(level)));
            let bar = egui::ProgressBar::new(progress)
                .fill(accent())
                .text(format!("{} XP to level {}", 200 - xp % 200, level + 1));
            ui.add(bar);
            ui.horizontal(|ui| {
                avatar(ui, &self.state.pfp, 64.0);
                if !MOBILE && ui.button("Choose picture").clicked() {
                    match pick_picture() {
                        Some(Ok(pfp)) => {
                            self.state.pfp = pfp;
                            self.save();
                        }
                        Some(Err(e)) => self.message = e,
                        None => {}
                    }
                }
                if ui.button("Use the cat").clicked() {
                    self.state.pfp.clear();
                    self.save();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Public name");
                let field = TextEdit::singleline(&mut self.state.name).char_limit(24).hint_text("Your nickname");
                let response = ui.add(field);
                if response.lost_focus() {
                    self.state.name = logic::clean_name(&self.state.name);
                }
                if response.changed() || response.lost_focus() {
                    self.save();
                }
            });
            note(ui, "Use a nickname if you join the leaderboard.");
        });

        split(ui, 4, |c| {
            tile(c.at(0), "points", points as f32, 0, accent());
            tile(c.at(1), "current streak", streak as f32, 0, GREEN);
            tile(c.at(2), "best streak", best as f32, 0, GREEN);
            tile(c.at(3), "good days", good_days as f32, 0, accent());
        });

        card(ui, |ui| {
            heading(ui, "Badges");
            let badges = [
                ("🌱 First good day", good_days >= 1),
                ("🔥 3 day streak", best >= 3),
                ("⚡ 7 day streak", best >= 7),
                ("🏅 30 day streak", best >= 30),
                ("💪 500 points", points >= 500),
                ("👑 2000 points", points >= 2000),
            ];
            ui.horizontal_wrapped(|ui| {
                for (name, earned) in badges {
                    let color = if earned { TEXT } else { MUTED.gamma_multiply(0.5) };
                    let fill = if earned { accent().gamma_multiply(0.35) } else { BG };
                    egui::Frame::none().fill(fill).rounding(16.0).inner_margin(12.0).show(ui, |ui| {
                        ui.label(RichText::new(name).color(color));
                    });
                }
            });
        });

        card(ui, |ui| {
            heading(ui, "Weight trend");
            chart(ui, &self.state.weights);
        });
    }

    // ----- settings -----

    pub fn settings_page(&mut self, ui: &mut Ui) {
        if !self.account.asked_info && !self.busy() {
            self.account.asked_info = true;
            self.run(ui.ctx(), |s| {
                let s = auth::refresh(s)?;
                let info = auth::info(&s)?;
                Ok((s, Outcome::Info(info)))
            });
        }
        if self.busy() {
            ui.spinner();
        }
        if !self.account.message.is_empty() {
            ui.colored_label(GREEN, &self.account.message);
        }
        if self.account.popup {
            self.password_popup(ui.ctx());
        }
        split(ui, 2, |cols| {
            self.app_settings(cols.at(0));
            self.account_settings(cols.at(0));
            self.danger_zone(cols.at(1));
        });
    }

    fn app_settings(&mut self, ui: &mut Ui) {
        let mut changed = false;
        card(ui, |ui| {
            heading(ui, "Appearance");
            ui.horizontal(|ui| {
                for (i, (name, color)) in ACCENTS.iter().enumerate() {
                    let text = RichText::new(*name).color(*color);
                    changed |= ui.selectable_value(&mut self.state.accent, i as u8, text).changed();
                }
            });
            changed |= ui.checkbox(&mut self.state.reduce_motion, "Reduce motion").changed();
            ui.horizontal(|ui| {
                ui.label("Size");
                for (label, zoom) in [("Small", 0.9), ("Normal", 1.0), ("Large", 1.15)] {
                    changed |= ui.selectable_value(&mut self.state.zoom, zoom, label).changed();
                }
            });
            changed |= ui
                .add(egui::Slider::new(&mut self.state.rest_secs, 30..=180).text("rest timer, s"))
                .changed();
            note(ui, concat!("RiseUp (Beta) ", env!("CARGO_PKG_VERSION")));
        });
        if changed {
            self.apply_settings(ui.ctx());
            self.save();
        }
    }

    fn account_settings(&mut self, ui: &mut Ui) {
        let busy = self.busy();
        let email = self.session.as_ref().map_or(String::new(), |s| s.email.clone());
        card(ui, |ui| {
            heading(ui, "Account");
            ui.label(&email);
            match self.account.info.as_ref().map(|i| i.email_verified) {
                Some(true) => {
                    ui.colored_label(GREEN, "Email verified");
                }
                Some(false) => {
                    note(ui, "Email not verified.");
                    if ui.add_enabled(!busy, egui::Button::new("Send verification email")).clicked() {
                        self.run(ui.ctx(), |s| {
                            let s = auth::refresh(s)?;
                            auth::send_verification(&s)?;
                            let text = "Email sent. Click its link, then reopen Settings.";
                            Ok((s, Outcome::Note(text.into())))
                        });
                    }
                }
                None => note(ui, "Account details not loaded."),
            }
            ui.separator();
            if primary(ui, !busy, "Change password").clicked() {
                self.account.message.clear();
                self.account.popup = true;
                self.send_code(ui.ctx(), email.clone());
            }
            ui.separator();
            if ui.button("Sign out").clicked() {
                self.sign_out(ui.ctx());
            }
        });
    }

    fn send_code(&mut self, ctx: &egui::Context, email: String) {
        self.run(ctx, move |s| {
            auth::reset_password(&email)?;
            Ok((s, Outcome::CodeSent))
        });
    }

    fn password_popup(&mut self, ctx: &egui::Context) {
        let busy = self.busy();
        let Some(email) = self.session.as_ref().map(|s| s.email.clone()) else { return };
        modal(ctx, |ui| {
            heading(ui, "Change password");
            if self.account.sent && MOBILE {
                ui.label(format!("We sent an email to {email}."));
                note(ui, "Tap its link to set a new password, then sign out here and sign in with it.");
            } else if self.account.sent {
                ui.label(format!("We sent a verification email to {email}."));
                note(ui, "Don't click the link. Right-click it, copy the link address and paste it here. Check spam too.");
                secret_field(ui, &mut self.account.code, "Paste the link or code");
                secret_field(ui, &mut self.account.new_password, "New password (6+ characters)");
                let ready = !busy && !self.account.code.is_empty() && self.account.new_password.chars().count() >= 6;
                if primary(ui, ready, "Save new password").clicked() {
                    let (email, new) = (email.clone(), self.account.new_password.clone());
                    let code = auth::code_from(&self.account.code);
                    self.run(ui.ctx(), move |_| {
                        auth::apply_reset(&email, &code, &new)?;
                        // Old sign-ins stop working, so sign in again with the new password.
                        let s = auth::sign_in(&email, &new, false)?;
                        Ok((s, Outcome::Changed("Password changed.".into())))
                    });
                }
            }
            if busy {
                ui.spinner();
            }
            if !self.account.message.is_empty() {
                ui.colored_label(GREEN, &self.account.message);
            }
            ui.horizontal(|ui| {
                if ui.add_enabled(!busy, egui::Button::new("Send again")).clicked() {
                    self.account.message.clear();
                    self.send_code(ui.ctx(), email.clone());
                }
                if ui.button("Cancel").clicked() {
                    self.account.leave_page();
                    self.account.asked_info = true;
                }
            });
        });
    }

    fn danger_zone(&mut self, ui: &mut Ui) {
        let busy = self.busy();
        let Some(email) = self.session.as_ref().map(|s| s.email.clone()) else { return };
        card(ui, |ui| {
            ui.label(RichText::new("Delete account").size(18.0).strong().color(RED));
            note(ui, "Removes your account, leaderboard entry and progress on this PC. This cannot be undone. The blocker stays as it is.");
            ui.collapsing("I want to delete my account", |ui| {
                secret_field(ui, &mut self.account.password, "Current password");
                ui.add(TextEdit::singleline(&mut self.account.delete_word).hint_text("Type DELETE").desired_width(260.0));
                let ready = !busy && !self.account.password.is_empty() && self.account.delete_word == "DELETE";
                if ui.add_enabled(ready, egui::Button::new("Delete forever").fill(RED)).clicked() {
                    let password = self.account.password.clone();
                    let shared = self.state.share;
                    self.run(ui.ctx(), move |_| {
                        let s = auth::sign_in(&email, &password, false)?;
                        // Remove the public entry while we can still prove who we are.
                        let left = cloud::leave(&s);
                        if shared {
                            left?;
                        }
                        auth::delete_account(&s)?;
                        Ok((s, Outcome::Deleted))
                    });
                }
            });
        });
    }
}
