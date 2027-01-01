
mod account;
mod auth;
mod cloud;
mod figure;
mod keyboard;
mod logic;
mod login;
mod pages;
mod system;
mod theme;

use account::Account;
use auth::Session;
use eframe::egui::{
    self, vec2, Align, Align2, CursorIcon, FontId, Frame, Id, Layout, RichText, Sense,
};
use logic::State;
use login::Login;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};
use theme::{accent, dur, mix, CARD, GREEN, MUTED, TEXT};

/// (icon, title, subtitle)
const PAGES: [(&str, &str, &str); 9] = [
    ("🏠", "Today", "One good day at a time"),
    ("💪", "Workout", "Your week, with demonstrations"),
    ("🍎", "Nutrition", "Fuel for muscle and fat loss"),
    ("🛡", "Blocker", "Protect your focus"),
    ("🏆", "Leaderboard", "Friendly competition"),
    ("👤", "Profile", "Your progress"),
    ("⚙", "Settings", "Account and app"),
    ("🎯", "Quests", "Quests and events"),
    ("⏳", "Focus", "One thing at a time"),
];
/// Side menu groups.
const MENU: [(&str, &[usize]); 3] = [("Daily", &[0, 1, 2, 8]), ("Progress", &[7, 4, 5]), ("App", &[3, 6])];

pub fn run() -> eframe::Result {
    #[cfg(target_os = "ios")]
    if let Some(home) = std::env::var_os("HOME") {
        let _ = system::MOBILE_DIR.set(std::path::PathBuf::from(home).join("Documents"));
    }
    // Administrator helper mode: change the blocker, then quit without a window.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(flag @ ("--block" | "--unblock")) = args.first().map(String::as_str) {
        let custom: Vec<String> = args
            .get(1)
            .map(|a| a.split(',').filter_map(logic::clean_domain).collect())
            .unwrap_or_default();
        let code = match system::apply(flag == "--block", &custom) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("{e}");
                1
            }
        };
        std::process::exit(code);
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([940.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native("RiseUp (Beta)", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    if let Some(dir) = app.internal_data_path() {
        let _ = system::MOBILE_DIR.set(dir);
    }
    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };
    let _ = eframe::run_native("RiseUp (Beta)", options, Box::new(|cc| Ok(Box::new(App::new(cc)))));
}

struct App {
    keys: keyboard::Keyboard,
    menu_open: bool,
    session: Option<Session>,
    login: Login,
    account: Account,
    state: State,
    page: usize,
    page_since: Instant,
    started: Instant,
    day_tab: usize,
    demo_index: usize,
    preview: (usize, Instant),
    rest_until: Option<Instant>,
    focus_until: Option<Instant>,
    breathe: Option<Instant>,
    new_site: String,
    blocked: bool,
    job: Option<Receiver<Result<(), String>>>,
    message: String,
    /// The startup notice, shown every launch until dismissed.
    notice: bool,
    unlock_since: Option<Instant>,
    unlock_text: String,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx, 0, false);
        Self {
            keys: Default::default(),
            menu_open: !theme::MOBILE,
            session: None,
            login: Login::restore(&cc.egui_ctx),
            account: Account::default(),
            state: State::default(),
            page: 0,
            page_since: Instant::now(),
            started: Instant::now(),
            day_tab: logic::weekday(system::today()),
            demo_index: 0,
            preview: (0, Instant::now()),
            rest_until: None,
            focus_until: None,
            breathe: None,
            new_site: String::new(),
            blocked: system::is_blocked(),
            job: None,
            message: String::new(),
            notice: true,
            unlock_since: None,
            unlock_text: String::new(),
        }
    }

    fn save(&mut self) {
        let Some(session) = &self.session else { return };
        if let Err(e) = system::save(&session.uid, &self.state) {
            self.message = format!("Could not save: {e}");
        }
    }

    fn apply_settings(&self, ctx: &egui::Context) {
        theme::apply(ctx, self.state.accent, self.state.reduce_motion);
        ctx.set_zoom_factor(self.state.zoom);
    }

    fn go(&mut self, page: usize) {
        self.page = page;
        self.page_since = Instant::now();
        self.message.clear();
        self.account.leave_page();
    }

    fn sign_in(&mut self, ctx: &egui::Context, session: Session) {
        let today = system::today();
        self.state = system::load(&session.uid);
        self.state.roll_over(today);
        self.session = Some(session);
        self.account = Account::default();
        self.day_tab = logic::weekday(today);
        self.preview = (0, Instant::now());
        self.demo_index = 0;
        self.go(0);
        self.apply_settings(ctx);
        self.save();
    }

    fn sign_out(&mut self, ctx: &egui::Context) {
        system::clear_session();
        self.session = None;
        self.state = State::default();
        self.login = Login::default();
        self.account = Account::default();
        self.unlock_since = None;
        self.new_site.clear();
        self.rest_until = None;
        self.focus_until = None;
        self.breathe = None;
        self.apply_settings(ctx);
    }

    fn start_job(&mut self, ctx: &egui::Context, block: bool) {
        let (tx, rx) = channel();
        let custom = self.state.custom.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(system::run_elevated(block, &custom));
            ctx.request_repaint();
        });
        self.job = Some(rx);
        self.message = "Waiting for Windows...".into();
    }

    /// Icons and names when open, icons only when closed.
    fn side_menu(&mut self, ui: &mut egui::Ui) {
        let wide = ui.available_width() > 150.0;
        if ui.add_sized([44.0, 36.0], egui::Button::new(RichText::new("☰").size(20.0))).on_hover_text("Open or close the menu").clicked() {
            self.menu_open = !self.menu_open;
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (group, pages) in MENU {
                ui.add_space(10.0);
                if wide {
                    ui.label(RichText::new(group).size(12.0).color(MUTED));
                } else {
                    ui.separator();
                }
                for &page in pages {
                    if theme::MOBILE && page == 3 {
                        continue;
                    }
                    let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 38.0), Sense::click());
                    let r = r.on_hover_cursor(CursorIcon::PointingHand);
                    let on = self.page == page;
                    let hover = ui.ctx().animate_bool_with_time(r.id, r.hovered(), dur(0.15));
                    let fill = if on { accent().gamma_multiply(0.25) } else { theme::LINE.gamma_multiply(hover) };
                    ui.painter().rect_filled(rect, 8.0, fill);
                    if on {
                        let bar = egui::Rect::from_min_size(rect.min + egui::vec2(0.0, 8.0), egui::vec2(3.0, 22.0));
                        ui.painter().rect_filled(bar, 2.0, accent());
                    }
                    let color = if on { TEXT } else { mix(MUTED, TEXT, hover) };
                    let at = rect.left_center();
                    ui.painter().text(at + egui::vec2(22.0, 0.0), Align2::CENTER_CENTER, PAGES[page].0, FontId::proportional(17.0), color);
                    if wide {
                        ui.painter().text(at + egui::vec2(46.0, 0.0), Align2::LEFT_CENTER, PAGES[page].1, FontId::proportional(15.0), color);
                    }
                    let r = if wide { r } else { r.on_hover_text(PAGES[page].1) };
                    if r.clicked() {
                        if !on {
                            self.go(page);
                        }
                        // On a phone the menu covers the page, so close it after a choice.
                        if ui.ctx().screen_rect().width() < 640.0 {
                            self.menu_open = false;
                        }
                    }
                }
            }
        });
    }

    fn display_name(&self) -> String {
        if !self.state.name.is_empty() {
            return self.state.name.clone();
        }
        let email = self.session.as_ref().map_or("", |s| s.email.as_str());
        logic::clean_name(email.split('@').next().unwrap_or(""))
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let (_, title, subtitle) = PAGES[self.page];
        let streak = logic::streak(&self.state.done_days, self.state.day);
        let points = logic::points(&self.state);
        let narrow = ui.available_width() < 640.0;
        let row = if narrow { egui::Layout::top_down(Align::Min) } else { egui::Layout::left_to_right(Align::Center) };
        let size = egui::vec2(ui.available_width(), if narrow { 0.0 } else { 52.0 });
        ui.allocate_ui_with_layout(size, row, |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(title).size(30.0).strong());
                ui.label(RichText::new(subtitle).color(MUTED));
            });
            let layout = if narrow {
                Layout::left_to_right(Align::Min)
            } else {
                Layout::right_to_left(Align::Center)
            };
            ui.with_layout(layout, |ui| {
                let me = ui.scope(|ui| theme::avatar(ui, &self.state.pfp, 44.0)).response;
                let me = ui.interact(me.rect, Id::new("me"), Sense::click());
                if me.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Your profile").clicked() {
                    self.go(5);
                }
                if ui.button("Calm down").on_hover_text("One minute of breathing").clicked() {
                    self.breathe = Some(Instant::now());
                }
                for (text, color) in [(format!("{points} pts"), accent()), (format!("🔥 {streak} day streak"), GREEN)] {
                    Frame::none().fill(CARD).rounding(20.0).inner_margin(10.0).show(ui, |ui| {
                        ui.label(RichText::new(text).strong().color(color));
                    });
                }
            });
        });
        if !self.message.is_empty() {
            ui.label(RichText::new(&self.message).color(GREEN));
        }
        ui.add_space(8.0);
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, input: &mut egui::RawInput) {
        input.events.append(&mut self.keys.queue);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Keep clear of the status bar, notch and home indicator.
        if theme::MOBILE {
            for (panel, height) in [(egui::TopBottomPanel::top("safe_top"), 40.0), (egui::TopBottomPanel::bottom("safe_bottom"), 18.0)] {
                panel.exact_height(height).show_separator_line(false).frame(Frame::none()).show(ctx, |_| {});
            }
        }
        if cfg!(target_os = "android") {
            self.keys.show(ctx);
        }
        self.screen(ctx);
        if self.notice {
            theme::modal(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    theme::heading(ui, "Welcome to RiseUp (Beta)");
                    ui.label("This app is a project made \"for fun\".");
                    ui.label("It is still in alpha, and it may get cancelled.");
                    theme::note(ui, "Expect bugs and missing features. Made by @realzevx.");
                    if theme::primary(ui, true, "I understand").clicked() {
                        self.notice = false;
                        ctx.request_repaint();
                    }
                });
            });
        }
        if cfg!(target_os = "android") {
            self.keys.finish(ctx);
        }
    }
}

impl App {
    fn screen(&mut self, ctx: &egui::Context) {
        theme::backdrop(ctx);
        if self.session.is_none() {
            if let Some(session) = self.login.show(ctx) {
                self.sign_in(ctx, session);
                ctx.request_repaint();
            }
            return;
        }

        let today = system::today();
        if today != self.state.day {
            self.state.roll_over(today);
            self.day_tab = logic::weekday(today);
            self.save();
        }
        if let Some(result) = self.job.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.job = None;
            self.blocked = system::is_blocked();
            self.message = match result {
                Ok(()) => "Done. Close and reopen your browser.".into(),
                Err(e) => e,
            };
        }
        self.poll_account(ctx);
        if self.session.is_none() {
            ctx.request_repaint();
            return;
        }

        // Focus mode takes over the whole window.
        if let Some(end) = self.focus_until {
            let left = end.saturating_duration_since(Instant::now()).as_secs_f32().ceil() as u64;
            if left > 0 {
                egui::CentralPanel::default().frame(Frame::none()).show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(50.0);
                        ui.label(RichText::new(format!("{:02}:{:02}", left / 60, left % 60)).size(72.0).strong());
                        theme::demo(ui, figure::Move::Rest, 320.0);
                        ui.label("Put your phone away and do one thing.");
                        if ui.button("End early (no reward)").clicked() {
                            self.focus_until = None;
                        }
                    });
                });
                ctx.request_repaint_after(Duration::from_millis(250));
                return;
            }
            self.focus_until = None;
            self.state.focused = self.state.day;
            self.save();
            self.go(7);
            self.message = "Focus session done. Claim your reward.".into();
        }

        let narrow = ctx.screen_rect().width() < 640.0;
        let menu_frame = Frame::none().fill(theme::CARD).inner_margin(10.0);
        if narrow && self.menu_open {
            egui::CentralPanel::default().frame(menu_frame).show(ctx, |ui| self.side_menu(ui));
            return;
        }
        if narrow {
            egui::TopBottomPanel::top("menu_bar").frame(menu_frame).show(ctx, |ui| {
                if ui.button("☰  Menu").clicked() {
                    self.menu_open = true;
                }
            });
        } else {
            let target = if self.menu_open { 210.0 } else { 64.0 };
            let width = ctx.animate_value_with_time(Id::new("menu_w"), target, dur(0.2));
            egui::SidePanel::left("menu")
                .exact_width(width - 20.0)
                .resizable(false)
                .frame(menu_frame)
                .show(ctx, |ui| self.side_menu(ui));
        }

        egui::CentralPanel::default()
            .frame(Frame::none().inner_margin(24.0))
            .show(ctx, |ui| {
                // Each new page fades in and rises into place.
                let length = dur(0.35);
                let t = if length > 0.0 {
                    (self.page_since.elapsed().as_secs_f32() / length).min(1.0)
                } else {
                    1.0
                };
                let ease = 1.0 - (1.0 - t).powi(3);
                if t < 1.0 {
                    ctx.request_repaint();
                }
                egui::ScrollArea::vertical()
                    .id_salt(self.page)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_opacity(ease);
                        ui.add_space(18.0 * (1.0 - ease));
                        // Keep content centred and readable on wide screens.
                        let width = ui.available_width().min(1040.0);
                        let side = (ui.available_width() - width) / 2.0;
                        ui.horizontal_top(|ui| {
                            ui.add_space(side);
                            ui.vertical(|ui| {
                                ui.set_width(width - 12.0);
                                self.header(ui);
                                match self.page {
                                    0 => self.today_page(ui),
                                    1 => self.workout_page(ui),
                                    2 => self.nutrition_page(ui),
                                    3 => self.blocker_page(ui),
                                    4 => self.leaderboard_page(ui),
                                    5 => self.profile_page(ui),
                                    6 => self.settings_page(ui),
                                    7 => self.quests_page(ui),
                                    _ => self.focus_page(ui),
                                }
                                // Room to scroll a text field above the keyboard.
                                if self.keys.open() {
                                    ui.add_space(260.0);
                                }
                            });
                        });
                    });
            });

        if let Some(start) = self.breathe {
            let t = start.elapsed().as_secs_f32() % 14.0;
            let (word, size) = if t < 4.0 {
                ("Breathe in", t / 4.0)
            } else if t < 8.0 {
                ("Hold", 1.0)
            } else {
                ("Breathe out", 1.0 - (t - 8.0) / 6.0)
            };
            let size = if theme::reduced_motion() { 0.5 } else { size };
            theme::modal(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(220.0, 220.0), Sense::hover());
                    let radius = 40.0 + 65.0 * size;
                    ui.painter().circle_filled(rect.center(), radius, accent().gamma_multiply(0.35));
                    ui.painter().circle_filled(rect.center(), radius * 0.65, accent());
                    ui.label(RichText::new(word).size(26.0).strong());
                    ui.label("Urges and stress rise, peak and pass.");
                    if ui.button("I'm okay now").clicked() {
                        self.breathe = None;
                    }
                });
            });
            ctx.request_repaint_after(Duration::from_millis(33));
        }

        // Keeps the quote and the exercise preview moving without using much CPU.
        if self.page == 0 {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}
