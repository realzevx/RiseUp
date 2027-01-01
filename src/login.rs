//! The sign-in screen and the saved session.

use crate::auth::{self, AuthError, Session};
use crate::figure::Move;
use crate::theme::{accent, card, demo, primary, GREEN, MUTED};
use crate::{logic, system};
use eframe::egui::{self, Frame, RichText, TextEdit};
use std::sync::mpsc::{channel, Receiver};

enum Reply {
    SignedIn(Result<Session, AuthError>),
    Restored(Session, Result<Session, AuthError>),
    ResetSent(Result<(), AuthError>),
}

#[derive(Default)]
pub struct Login {
    email: String,
    password: String,
    creating: bool,
    message: String,
    job: Option<Receiver<Reply>>,
}

impl Login {
    /// If someone signed in before, verify that sign-in in the background.
    pub fn restore(ctx: &egui::Context) -> Self {
        let mut login = Login::default();
        if let Some((uid, email, refresh_token)) = system::read_session() {
            let saved = Session { uid, email, refresh_token, id_token: String::new() };
            login.run(ctx, move || Reply::Restored(saved.clone(), auth::refresh(saved)));
        }
        login
    }

    fn run(&mut self, ctx: &egui::Context, work: impl FnOnce() -> Reply + Send + 'static) {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(work());
            ctx.request_repaint();
        });
        self.job = Some(rx);
        self.message.clear();
    }

    fn finish(&mut self, session: Session) -> Option<Session> {
        if let Err(e) = system::write_session(&session.uid, &session.email, &session.refresh_token) {
            self.message = format!("Could not remember your sign-in: {e}");
        }
        self.password.clear();
        Some(session)
    }

    /// Draws the screen. Returns the session once someone is signed in.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<Session> {
        if let Some(reply) = self.job.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.job = None;
            match reply {
                Reply::SignedIn(Ok(s)) => return self.finish(s),
                Reply::SignedIn(Err(e)) => self.message = e.message(),
                Reply::Restored(_, Ok(s)) => return self.finish(s),
                // No internet: keep the person signed in so the app still works.
                Reply::Restored(saved, Err(AuthError::Offline)) => return Some(saved),
                Reply::Restored(saved, Err(e)) => {
                    system::clear_session();
                    self.email = saved.email;
                    self.message = format!("Please sign in again. {}", e.message());
                }
                Reply::ResetSent(Ok(())) => {
                    self.message = "If that account exists, a reset email is on its way.".into();
                }
                Reply::ResetSent(Err(e)) => self.message = e.message(),
            }
        }

        let busy = self.job.is_some();
        egui::CentralPanel::default()
            .frame(Frame::none().inner_margin(24.0))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.set_max_width(380.0);
                        ui.label(RichText::new("RiseUp (Beta)").size(40.0).strong().color(accent()));
                        demo(ui, Move::March, 170.0);
                        card(ui, |ui| {
                            let title = if self.creating { "Create your account" } else { "Welcome back" };
                            ui.label(RichText::new(title).size(20.0).strong());
                            ui.add(TextEdit::singleline(&mut self.email).hint_text("Email").desired_width(f32::INFINITY));
                            let pass = ui.add(
                                TextEdit::singleline(&mut self.password)
                                    .password(true)
                                    .hint_text("Password")
                                    .desired_width(f32::INFINITY),
                            );
                            let enter = pass.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            let label = if self.creating { "Sign up" } else { "Sign in" };
                            let clicked = primary(ui, !busy, label).clicked();
                            if (clicked || enter) && !busy {
                                match logic::check_login(&self.email, &self.password) {
                                    Ok(()) => {
                                        let email = self.email.trim().to_string();
                                        let password = self.password.clone();
                                        let creating = self.creating;
                                        self.run(ui.ctx(), move || {
                                            Reply::SignedIn(auth::sign_in(&email, &password, creating))
                                        });
                                    }
                                    Err(e) => self.message = e.into(),
                                }
                            }
                            if busy {
                                ui.spinner();
                            }
                            let switch = if self.creating { "I already have an account" } else { "Create an account" };
                            if ui.link(switch).clicked() {
                                self.creating = !self.creating;
                                self.message.clear();
                            }
                            if !self.creating && ui.link("Forgot password?").clicked() && !busy {
                                let email = self.email.trim().to_string();
                                if email.contains('@') {
                                    self.run(ui.ctx(), move || Reply::ResetSent(auth::reset_password(&email)));
                                } else {
                                    self.message = "Type your email first.".into();
                                }
                            }
                            if !self.message.is_empty() {
                                ui.label(RichText::new(&self.message).color(GREEN));
                            }
                            ui.label(RichText::new("Your progress is saved on this PC.").color(MUTED));
                        });
                    });
                });
            });
        None
    }
}
