//! Pure logic with no external libraries, so it can be tested on its own.

// ---------- Content ----------

pub const QUOTES: [&str; 12] = [
    "You don't need a perfect day. You need one honest rep, then another.",
    "Discipline is keeping a promise to yourself when the mood has left.",
    "Small wins, stacked daily, become a different person.",
    "Start where you are. The first week only has to happen.",
    "Your future strength is being built on an ordinary day like this one.",
    "Missed yesterday? Good. Today is a fresh chance to return.",
    "Train because your body is worth looking after, not to punish it.",
    "The urge will pass whether or not you obey it. Wait it out.",
    "Progress is quiet. Keep showing up until it gets loud.",
    "Be the person who finishes what they start, even if it is small.",
    "Rest is part of the plan, not a break from it.",
    "Compare yourself with who you were last month, nobody else.",
];

pub const ADVICE: [&str; 10] = [
    "Put your workout in your calendar like a meeting you cannot move.",
    "Include a protein food in every meal: eggs, fish, chicken, beans or yoghurt.",
    "Aim for 7 to 9 hours of sleep. Muscle is repaired while you rest.",
    "When you can do every set at the top of the range, add a little weight.",
    "Keep your phone out of the bedroom. It protects sleep and self-control.",
    "Weigh yourself a few mornings a week and watch the trend, not one reading.",
    "When an urge hits, stand up, drink water and walk for ten minutes.",
    "Swap one sugary drink for water today.",
    "Call or meet a friend. Loneliness makes every habit harder.",
    "Write down one thing you did well before you sleep.",
];

pub const HABITS: [&str; 6] = [
    "Move: today's workout or walk",
    "Protein at every meal",
    "Drink water through the day",
    "Sleep 7+ hours",
    "Read or learn for 15 minutes",
    "Stay clean: no adult content",
];

/// Habits needed for a day to count towards the streak.
pub const STREAK_GOAL: u32 = 4;

pub struct Workout {
    pub day: &'static str,
    pub title: &'static str,
    pub exercises: &'static [(&'static str, &'static str)],
}

pub const WEEK: [Workout; 7] = [
    Workout { day: "Mon", title: "Full body A", exercises: &[
        ("Warm-up: brisk walk and arm circles", "5 min"),
        ("Squat (bodyweight or goblet)", "3 x 8-12"),
        ("Push-up (incline if needed)", "3 x 6-12"),
        ("One-arm row (dumbbell or backpack)", "3 x 8-12 each"),
        ("Glute bridge", "3 x 10-15"),
        ("Plank", "3 x 20-40 s"),
    ]},
    Workout { day: "Tue", title: "Cardio and core", exercises: &[
        ("Brisk walk or cycling", "30 min"),
        ("Dead bug", "3 x 8 each side"),
        ("Side plank", "2 x 20-30 s each"),
    ]},
    Workout { day: "Wed", title: "Full body B", exercises: &[
        ("Warm-up: march in place and leg swings", "5 min"),
        ("Reverse lunge", "3 x 8-10 each"),
        ("Overhead press (dumbbells or water bottles)", "3 x 8-12"),
        ("Romanian deadlift", "3 x 8-12"),
        ("Band or towel pull-down", "3 x 10-12"),
        ("Bird dog", "3 x 8 each side"),
    ]},
    Workout { day: "Thu", title: "Mobility", exercises: &[
        ("Easy walk", "20 min"),
        ("Hip flexor stretch", "2 x 30 s each"),
        ("Chest and shoulder stretch", "2 x 30 s"),
    ]},
    Workout { day: "Fri", title: "Full body C", exercises: &[
        ("Warm-up: brisk walk and hip circles", "5 min"),
        ("Split squat", "3 x 8-10 each"),
        ("Push-up", "3 x as many good reps as you can, stop 2 short"),
        ("Two-arm row", "3 x 10-12"),
        ("Hip thrust", "3 x 10-12"),
        ("Farmer carry", "3 x 30 m"),
    ]},
    Workout { day: "Sat", title: "Fun activity", exercises: &[
        ("Football, dancing, swimming or a long walk", "30-45 min"),
    ]},
    Workout { day: "Sun", title: "Rest", exercises: &[
        ("Rest, and plan your week", "10 min"),
    ]},
];

pub const MEALS: [(&str, &str); 4] = [
    ("Breakfast", "Eggs with whole-grain bread and fruit, or moi moi with pap and milk"),
    ("Lunch", "Grilled fish or chicken, a fist of rice or yam, plenty of vegetables"),
    ("Snack", "Yoghurt, groundnuts (a small handful) or fruit"),
    ("Dinner", "Beans with a little plantain, or vegetable soup with lean meat and a small swallow"),
];

// ---------- Body numbers ----------

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Profile {
    pub male: bool,
    pub age: u32,
    pub height_cm: f32,
    pub weight_kg: f32,
    /// 0 = mostly sitting, 1 = lightly active, 2 = very active
    pub activity: u8,
}

impl Default for Profile {
    fn default() -> Self {
        Self { male: true, age: 25, height_cm: 172.0, weight_kg: 75.0, activity: 1 }
    }
}

#[derive(Debug, PartialEq)]
pub enum Targets {
    /// Under 18: no calorie numbers, a growing body needs a professional's guidance.
    Minor,
    Adult { calories: u32, protein_g: u32, water_l: f32, goal: &'static str },
}

pub fn bmi(p: &Profile) -> f32 {
    let m = p.height_cm / 100.0;
    p.weight_kg / (m * m)
}

pub fn targets(p: &Profile) -> Targets {
    if p.age < 18 {
        return Targets::Minor;
    }
    let sex = if p.male { 5.0 } else { -161.0 };
    // Mifflin-St Jeor estimate of resting energy use.
    let bmr = 10.0 * p.weight_kg + 6.25 * p.height_cm - 5.0 * p.age as f32 + sex;
    let factor = match p.activity { 0 => 1.3, 1 => 1.5, _ => 1.7 };
    let daily = bmr * factor;
    let b = bmi(p);
    let floor: f32 = if p.male { 1500.0 } else { 1400.0 };
    let (cal, goal) = if b < 18.5 {
        (daily + 250.0, "Build muscle (you are underweight, so no calorie cut)")
    } else if b < 23.0 {
        (daily, "Recomposition: keep weight steady and get stronger")
    } else {
        ((daily - 400.0).max(floor), "Lose fat slowly while building muscle")
    };
    let m = p.height_cm / 100.0;
    let protein_weight = p.weight_kg.min(27.0 * m * m);
    Targets::Adult {
        calories: ((cal / 50.0).round() * 50.0) as u32,
        protein_g: (protein_weight * 1.6).round() as u32,
        water_l: (p.weight_kg * 0.033).clamp(1.5, 3.5),
        goal,
    }
}

// ---------- Dates and streaks ----------

/// Days since 1970-01-01 for a calendar date.
pub fn day_number(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// 0 = Monday ... 6 = Sunday
pub fn weekday(day: i64) -> usize {
    (day + 3).rem_euclid(7) as usize
}

/// Consecutive successful days ending today, or yesterday if today isn't done yet.
pub fn streak(done: &[i64], today: i64) -> u32 {
    let mut d = if done.contains(&today) { today } else { today - 1 };
    let mut n = 0;
    while done.contains(&d) {
        n += 1;
        d -= 1;
    }
    n
}

// ---------- Saved data ----------

#[derive(Clone, PartialEq, Debug)]
pub struct State {
    pub day: i64,
    pub habits: u32,
    pub exercises: u32,
    pub done_days: Vec<i64>,
    pub weights: Vec<(i64, f32)>,
    pub profile: Profile,
    pub custom: Vec<String>,
    /// Habits ticked on each day, used for points.
    pub history: Vec<(i64, u32)>,
    /// Public name on the leaderboard.
    pub name: String,
    /// Whether this account appears on the leaderboard.
    pub share: bool,
    pub accent: u8,
    pub reduce_motion: bool,
    pub zoom: f32,
    pub rest_secs: u32,
    /// Small PNG as base64, empty for the default cat.
    pub pfp: String,
    pub bonus_points: u32,
    pub bonus_xp: u32,
    /// (day or week start, quest id) already rewarded.
    pub claimed: Vec<(i64, u32)>,
    /// Last day a focus session was finished.
    pub focused: i64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            day: 0, habits: 0, exercises: 0, done_days: Vec::new(), weights: Vec::new(),
            profile: Profile::default(), custom: Vec::new(), history: Vec::new(),
            name: String::new(), share: false, accent: 0, reduce_motion: false,
            zoom: 1.0, rest_secs: 90, pfp: String::new(), bonus_points: 0,
            bonus_xp: 0, claimed: Vec::new(), focused: 0,
        }
    }
}

/// A short, single-line public name.
pub fn clean_name(input: &str) -> String {
    let s: String = input.chars().filter(|c| !c.is_control()).collect();
    s.trim().chars().take(24).collect::<String>().trim_end().to_string()
}

/// 10 points per habit, plus 20 for each day that reached the streak goal.
pub fn points(s: &State) -> u32 {
    s.history.iter().map(|&(_, n)| n * 10).sum::<u32>() + s.done_days.len() as u32 * 20 + s.bonus_points
}

pub fn xp(s: &State) -> u32 {
    points(s) + s.bonus_xp
}

/// The cat evolves as you level up.
pub fn rank(level: u32) -> &'static str {
    match level { 0..=2 => "Kitten", 3..=5 => "Ronin", 6..=9 => "Samurai", 10..=19 => "Sensei", _ => "Legend" }
}

/// Reward multiplier and the event behind it.
pub fn event(day: i64) -> (u32, &'static str) {
    let new_year = day_number(2027, 1, 1);
    if (new_year..new_year + 7).contains(&day) {
        (2, "New Year kickoff: double rewards until 7 January")
    } else if weekday(day) >= 5 {
        (2, "Weekend boost: double rewards today")
    } else {
        (1, "No event today. Double rewards every weekend.")
    }
}

pub struct Quest {
    pub id: u32,
    pub name: &'static str,
    pub done: u32,
    pub goal: u32,
    pub points: u32,
    pub xp: u32,
    pub key: i64,
}

pub fn quests(s: &State) -> [Quest; 4] {
    let (m, _) = event(s.day);
    let week = s.day - weekday(s.day) as i64;
    let good = s.done_days.iter().filter(|&&d| d >= week && d <= s.day).count() as u32;
    let moves = WEEK[weekday(s.day)].exercises.len() as u32;
    let q = |id, name, done: u32, goal: u32, points: u32, xp: u32, key| {
        Quest { id, name, done: done.min(goal), goal, points: points * m, xp: xp * m, key }
    };
    [
        q(0, "Daily: tick 4 habits", s.habits.count_ones(), STREAK_GOAL, 10, 30, s.day),
        q(1, "Daily: finish today's workout", s.exercises.count_ones(), moves, 15, 40, s.day),
        q(2, "Daily: complete a focus session", (s.focused == s.day) as u32, 1, 10, 30, s.day),
        q(3, "Weekly: 5 good days", good, 5, 50, 150, week),
    ]
}

/// (level, progress towards the next one from 0 to 1)
pub fn level(points: u32) -> (u32, f32) {
    (points / 200 + 1, (points % 200) as f32 / 200.0)
}

pub fn best_streak(done: &[i64]) -> u32 {
    done.iter().map(|&d| streak(done, d)).max().unwrap_or(0)
}

impl State {
    /// Clears the daily checklist when the date changes.
    pub fn roll_over(&mut self, today: i64) {
        if self.day != today {
            self.day = today;
            self.habits = 0;
            self.exercises = 0;
        }
    }

    pub fn set_habit(&mut self, i: usize, on: bool) {
        if on { self.habits |= 1 << i } else { self.habits &= !(1 << i) }
        let today = self.day;
        self.done_days.retain(|&d| d != today);
        self.history.retain(|&(d, _)| d != today);
        if self.habits != 0 {
            self.history.push((today, self.habits.count_ones()));
        }
        if self.habits.count_ones() >= STREAK_GOAL {
            self.done_days.push(today);
        }
    }

    pub fn claim(&mut self, id: u32) {
        let Some(q) = quests(self).into_iter().find(|q| q.id == id) else { return };
        if q.done >= q.goal && !self.claimed.contains(&(q.key, id)) {
            self.claimed.push((q.key, id));
            self.bonus_points += q.points;
            self.bonus_xp += q.xp;
        }
    }

    pub fn log_weight(&mut self) {
        let today = self.day;
        self.weights.retain(|&(d, _)| d != today);
        self.weights.push((today, self.profile.weight_kg));
        self.weights.sort_by_key(|&(d, _)| d);
    }

    pub fn to_text(&self) -> String {
        let p = &self.profile;
        let join = |v: Vec<String>| v.join(",");
        format!(
            "day={}\nhabits={}\nexercises={}\ndone={}\nweights={}\nprofile={},{},{},{},{}\ncustom={}\n",
            self.day, self.habits, self.exercises,
            join(self.done_days.iter().map(|d| d.to_string()).collect()),
            join(self.weights.iter().map(|(d, w)| format!("{d}:{w}")).collect()),
            p.male, p.age, p.height_cm, p.weight_kg, p.activity,
            join(self.custom.clone()),
        ) + &format!(
            "history={}\nname={}\nshare={}\naccent={}\nreduce_motion={}\nzoom={}\nrest_secs={}\n",
            join(self.history.iter().map(|(d, n)| format!("{d}:{n}")).collect()),
            clean_name(&self.name), self.share, self.accent, self.reduce_motion,
            self.zoom, self.rest_secs,
        ) + &format!(
            "pfp={}\nbonus={},{}\nfocused={}\nclaimed={}\n",
            self.pfp, self.bonus_points, self.bonus_xp, self.focused,
            join(self.claimed.iter().map(|(d, q)| format!("{d}:{q}")).collect()),
        )
    }

    pub fn from_text(text: &str) -> State {
        let mut s = State::default();
        for line in text.lines() {
            let Some((key, val)) = line.split_once('=') else { continue };
            let items = val.split(',').filter(|x| !x.is_empty());
            match key {
                "day" => s.day = val.parse().unwrap_or(0),
                "habits" => s.habits = val.parse().unwrap_or(0),
                "exercises" => s.exercises = val.parse().unwrap_or(0),
                "done" => s.done_days = items.filter_map(|x| x.parse().ok()).collect(),
                "weights" => {
                    s.weights = items
                        .filter_map(|x| {
                            let (d, w) = x.split_once(':')?;
                            Some((d.parse().ok()?, w.parse().ok()?))
                        })
                        .collect()
                }
                "profile" => {
                    let v: Vec<&str> = val.split(',').collect();
                    if v.len() == 5 {
                        let d = Profile::default();
                        s.profile = Profile {
                            male: v[0].parse().unwrap_or(d.male),
                            age: v[1].parse().unwrap_or(d.age),
                            height_cm: v[2].parse().unwrap_or(d.height_cm),
                            weight_kg: v[3].parse().unwrap_or(d.weight_kg),
                            activity: v[4].parse().unwrap_or(d.activity),
                        };
                    }
                }
                "history" => {
                    s.history = items
                        .filter_map(|x| {
                            let (d, n) = x.split_once(':')?;
                            Some((d.parse().ok()?, n.parse().ok()?))
                        })
                        .collect()
                }
                "name" => s.name = clean_name(val),
                "share" => s.share = val == "true",
                "accent" => s.accent = val.parse().unwrap_or(0),
                "reduce_motion" => s.reduce_motion = val == "true",
                "zoom" => s.zoom = val.parse().unwrap_or(1.0_f32).clamp(0.8, 1.4),
                "rest_secs" => s.rest_secs = val.parse().unwrap_or(90_u32).clamp(30, 180),
                "custom" => s.custom = items.filter_map(clean_domain).collect(),
                "pfp" => s.pfp = val.to_string(),
                "focused" => s.focused = val.parse().unwrap_or(0),
                "bonus" => {
                    if let Some((p, x)) = val.split_once(',') {
                        s.bonus_points = p.parse().unwrap_or(0);
                        s.bonus_xp = x.parse().unwrap_or(0);
                    }
                }
                "claimed" => {
                    s.claimed = items
                        .filter_map(|x| {
                            let (d, q) = x.split_once(':')?;
                            Some((d.parse().ok()?, q.parse().ok()?))
                        })
                        .collect()
                }
                _ => {}
            }
        }
        s
    }
}

// ---------- Sign in ----------

/// Catches typing mistakes before anything is sent to Firebase.
pub fn check_login(email: &str, password: &str) -> Result<(), &'static str> {
    let valid = email.trim().split_once('@').is_some_and(|(name, domain)| {
        !name.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
    });
    if !valid {
        return Err("Enter a valid email address.");
    }
    if password.chars().count() < 6 {
        return Err("The password needs at least 6 characters.");
    }
    Ok(())
}

/// Turns a Firebase error code into a sentence a person can act on.
pub fn friendly_error(code: &str) -> String {
    let text = match code.split([' ', ':']).next().unwrap_or("") {
        "EMAIL_EXISTS" => "That email already has an account. Try signing in.",
        "INVALID_LOGIN_CREDENTIALS" | "INVALID_PASSWORD" | "EMAIL_NOT_FOUND" => "Wrong email or password.",
        "INVALID_EMAIL" => "That email address is not valid.",
        "WEAK_PASSWORD" => "Choose a stronger password.",
        "USER_DISABLED" => "This account has been disabled.",
        "TOO_MANY_ATTEMPTS_TRY_LATER" => "Too many attempts. Wait a few minutes.",
        "OPERATION_NOT_ALLOWED" | "CONFIGURATION_NOT_FOUND" => {
            "Turn on Email/Password sign-in in the Firebase console."
        }
        "MFA_STILL_ON" => "This account still has two-step verification. Remove it in Firebase first.",
        "INVALID_OOB_CODE" | "EXPIRED_OOB_CODE" => "That code is wrong, used or expired. Send a new email.",
        "UNVERIFIED_EMAIL" => "Verify your email first.",
        "CREDENTIAL_TOO_OLD_LOGIN_AGAIN" | "TOKEN_EXPIRED" => "Please sign out, sign in again and retry.",
        _ => return format!("Request failed: {code}"),
    };
    text.to_string()
}

// ---------- Website blocker ----------

const BEGIN: &str = "# >>> RiseUp blocker (start)";
const END: &str = "# <<< RiseUp blocker (end)";

/// A starter list. The family DNS filter covers far more sites than this.
pub const BLOCKED: [&str; 16] = [
    "pornhub.com", "xvideos.com", "xnxx.com", "xhamster.com", "redtube.com",
    "youporn.com", "tube8.com", "spankbang.com", "eporner.com", "beeg.com",
    "chaturbate.com", "stripchat.com", "livejasmin.com", "bongacams.com",
    "brazzers.com", "onlyfans.com",
];

/// Turns "https://www.Example.com/page" into "example.com". Rejects anything odd,
/// which also keeps unsafe characters away from the administrator command.
pub fn clean_domain(input: &str) -> Option<String> {
    let s = input.trim().to_ascii_lowercase();
    let s = s.split_once("://").map_or(s.as_str(), |(_, rest)| rest);
    let s = s.split(['/', '?', '#', ':']).next()?;
    let s = s.strip_prefix("www.").unwrap_or(s);
    let ok = s.len() <= 253
        && s.contains('.')
        && s.split('.').all(|part| {
            !part.is_empty()
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
        && s.chars().any(|c| c.is_ascii_alphabetic());
    ok.then(|| s.to_string())
}

pub fn is_blocked(hosts: &str) -> bool {
    hosts.lines().any(|l| l.trim() == BEGIN)
}

/// Removes only our own section. If the end marker is missing, nothing is removed.
pub fn remove_block(hosts: &str) -> String {
    let lines: Vec<&str> = hosts.split_inclusive('\n').collect();
    let start = lines.iter().position(|l| l.trim() == BEGIN);
    let end = lines.iter().position(|l| l.trim() == END);
    match (start, end) {
        (Some(a), Some(b)) if a < b => lines[..a].concat() + &lines[b + 1..].concat(),
        _ => hosts.to_string(),
    }
}

pub fn add_block(hosts: &str, custom: &[String]) -> String {
    let mut out = remove_block(hosts);
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str("\r\n");
    }
    out.push_str(BEGIN);
    out.push_str("\r\n");
    let all = BLOCKED.iter().map(|s| s.to_string()).chain(custom.iter().cloned());
    for d in all {
        for host in [d.clone(), format!("www.{d}"), format!("m.{d}")] {
            out.push_str(&format!("0.0.0.0 {host}\r\n:: {host}\r\n"));
        }
    }
    out.push_str(END);
    out.push_str("\r\n");
    out
}

// ---------- Tests ----------

#[cfg(test)]
mod tests {
    use super::*;

    const HOSTS: &str = "# my file\r\n127.0.0.1 localhost\r\n";

    #[test]
    fn block_then_unblock_restores_the_file() {
        let blocked = add_block(HOSTS, &["example.org".into()]);
        assert!(is_blocked(&blocked));
        assert!(blocked.contains("0.0.0.0 www.example.org"));
        assert_eq!(remove_block(&blocked), HOSTS);
    }

    #[test]
    fn blocking_twice_adds_one_section() {
        let once = add_block(HOSTS, &[]);
        assert_eq!(add_block(&once, &[]), once);
    }

    #[test]
    fn damaged_markers_never_delete_user_lines() {
        let broken = format!("{BEGIN}\r\n127.0.0.1 keepme\r\n");
        assert_eq!(remove_block(&broken), broken);
    }

    #[test]
    fn domains_are_cleaned_and_validated() {
        assert_eq!(clean_domain(" https://www.Example.com/a?b "), Some("example.com".into()));
        for bad in ["", "hello", "a b.com", "x.com'; calc", "1.2.3.4", "-a.com"] {
            assert_eq!(clean_domain(bad), None, "{bad}");
        }
    }

    #[test]
    fn points_levels_and_best_streak() {
        let mut s = State::default();
        s.roll_over(5);
        for i in 0..4 { s.set_habit(i, true); }
        assert_eq!(points(&s), 60);
        s.set_habit(0, false);
        assert_eq!(points(&s), 30);
        assert_eq!(level(450), (3, 0.25));
        assert_eq!(best_streak(&[1, 2, 3, 7, 8]), 3);
    }

    #[test]
    fn names_are_safe() {
        assert_eq!(clean_name("  Ada\nshare=true  "), "Adashare=true");
    }

    #[test]
    fn login_input_and_errors() {
        assert!(check_login("a@b.com", "123456").is_ok());
        for (email, pass) in [("ab.com", "123456"), ("a@b", "123456"), ("a@b.com", "123")] {
            assert!(check_login(email, pass).is_err(), "{email} {pass}");
        }
        assert_eq!(friendly_error("WEAK_PASSWORD : Password should be longer"), "Choose a stronger password.");
        assert!(friendly_error("SOMETHING_NEW").contains("SOMETHING_NEW"));
    }

    #[test]
    fn dates_and_weekdays() {
        assert_eq!(day_number(1970, 1, 1), 0);
        assert_eq!(weekday(day_number(2027, 1, 1)), 4); // Friday
        assert_eq!(day_number(2027, 1, 1) - day_number(2026, 12, 31), 1);
    }

    #[test]
    fn streak_counts_and_breaks() {
        assert_eq!(streak(&[8, 9, 10], 10), 3);
        assert_eq!(streak(&[8, 9], 10), 2);
        assert_eq!(streak(&[7, 8], 10), 0);
    }

    #[test]
    fn habits_feed_the_streak_and_reset_daily() {
        let mut s = State::default();
        s.roll_over(100);
        for i in 0..4 { s.set_habit(i, true); }
        assert_eq!(s.done_days, vec![100]);
        s.set_habit(0, false);
        assert!(s.done_days.is_empty());
        s.roll_over(101);
        assert_eq!(s.habits, 0);
    }

    #[test]
    fn saved_data_round_trips() {
        let mut s = State::default();
        s.roll_over(20000);
        s.log_weight();
        s.custom.push("example.com".into());
        s.name = "Ada".into();
        s.share = true;
        s.zoom = 1.2;
        for i in 0..5 { s.set_habit(i, true); }
        assert_eq!(State::from_text(&s.to_text()), s);
    }

    #[test]
    fn targets_are_safe() {
        let teen = Profile { age: 15, ..Profile::default() };
        assert_eq!(targets(&teen), Targets::Minor);
        let thin = Profile { weight_kg: 48.0, ..Profile::default() };
        let Targets::Adult { goal, .. } = targets(&thin) else { panic!() };
        assert!(goal.contains("no calorie cut"));
        let small = Profile { male: false, age: 80, height_cm: 145.0, weight_kg: 55.0, activity: 0 };
        let Targets::Adult { calories, .. } = targets(&small) else { panic!() };
        assert!(calories >= 1400);
    }
}
