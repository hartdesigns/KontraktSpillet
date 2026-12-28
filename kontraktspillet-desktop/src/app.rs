//! Kontraktkontoret — desktop-spillet i Rust (kernlogik).

use macroquad::prelude::*;
use std::fs;

use crate::logic::*;
use crate::view;

// ---------- farver  ----------
pub const PAPER: Color = Color::new(0.933, 0.980, 0.957, 1.0);
pub const CARD: Color = Color::new(1.0, 1.0, 1.0, 1.0);
pub const INK: Color = Color::new(0.114, 0.169, 0.227, 1.0);
pub const MUTED: Color = Color::new(0.302, 0.373, 0.431, 1.0);
pub const BERRY: Color = Color::new(0.761, 0.094, 0.357, 1.0);
pub const BERRY_SOFT: Color = Color::new(1.0, 0.878, 0.925, 1.0);
pub const TEAL: Color = Color::new(0.043, 0.455, 0.467, 1.0);
pub const TEAL_SOFT: Color = Color::new(0.827, 0.957, 0.945, 1.0);
pub const BUTTER: Color = Color::new(1.0, 0.847, 0.302, 1.0);
pub const BUTTER_SOFT: Color = Color::new(1.0, 0.957, 0.761, 1.0);
pub const LINE: Color = Color::new(0.725, 0.851, 0.792, 1.0);
pub const STAR_GOLD: Color = Color::new(1.0, 0.78, 0.18, 1.0);
pub const PAPER_NOTE: Color = Color::new(1.0, 0.965, 0.85, 1.0);
pub const DARK_OVERLAY: Color = Color::new(0.114, 0.169, 0.227, 0.55);
pub const OK_GREEN: Color = Color::new(0.043, 0.55, 0.30, 1.0);
pub const BAD_RED: Color = Color::new(0.761, 0.094, 0.357, 1.0);
pub const DOT: Color = Color::new(0.804, 0.922, 0.859, 1.0);
pub const SOFT_GREY: Color = Color::new(0.88, 0.89, 0.88, 1.0);

pub fn rgb(c: (f32, f32, f32)) -> Color { Color::new(c.0, c.1, c.2, 1.0) }

// ---------- skærme  ----------
#[derive(Clone, Copy, PartialEq)]
pub enum Screen { Title, Intro, Day, DayResult, Finale }

#[derive(Clone, Copy, PartialEq)]
pub enum Phase { Office, Review, Verdict }

#[derive(Clone, Copy, PartialEq)]
pub enum Focus { None, Name, Price }

#[derive(Clone, Copy, PartialEq)]
pub struct Rect2D { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

impl Rect2D {
    pub fn cx(&self) -> f32 { self.x + self.w / 2.0 }
    pub fn cy(&self) -> f32 { self.y + self.h / 2.0 }
    pub fn x2(&self) -> f32 { self.x + self.w }
    pub fn y2(&self) -> f32 { self.y + self.h }
}

pub fn hit(r: Rect2D, mx: f32, my: f32) -> bool {
    mx >= r.x && my >= r.y && mx <= r.x + r.w && my <= r.y + r.h
}

// ---------- form  ----------
#[derive(Clone, Default)]
pub struct Form {
    pub name: String,
    pub service: Option<Service>,
    pub duration: Option<String>,
    pub date: Option<String>,
    pub price: Option<i32>,
}

impl Form {
    pub fn missing(&self) -> usize {
        let mut m = 0;
        if norm(&self.name).is_empty() { m += 1; }
        if self.service.is_none() { m += 1; }
        if self.duration.is_none() { m += 1; }
        if self.date.is_none() { m += 1; }
        if self.price.is_none() { m += 1; }
        m
    }
    pub fn value_of(&self, field: &str) -> Option<String> {
        match field {
            "name" => Some(norm(&self.name)),
            "service" => self.service.map(|s| s.name().to_string()),
            "duration" => self.duration.clone(),
            "date" => self.date.clone(),
            "price" => self.price.map(|p| p.to_string()),
            _ => None,
        }
    }
    pub fn display(&self, f: &str) -> String {
        match f {
            "name" => if self.name.is_empty() { "—".to_string() } else { self.name.clone() },
            "service" => self.service.map(|s| s.name().to_string()).unwrap_or_else(|| "—".to_string()),
            "duration" => self.duration.clone().unwrap_or_else(|| "—".to_string()),
            "date" => self.date.clone().unwrap_or_else(|| "—".to_string()),
            "price" => self.price.map(|p| format_kr(p)).unwrap_or_else(|| "—".to_string()),
            _ => "—".to_string(),
        }
    }
}

#[derive(Clone, Default)]
pub struct ResultRow { pub navn: String, pub ok: bool, pub stars: u32, pub missed: bool }

#[derive(Clone)]
pub struct Verdict {
    pub ok: bool,
    pub wrong: Vec<String>,
    pub remark: String,
    pub bo_line: String,
    pub stars: u32,
    pub is_final: bool,
}

pub struct Best { pub money: i32, pub stars: i32, pub day: u32 }

#[derive(Clone)]
pub struct Scribble { pub pts: Vec<(f32, f32)>, pub t0: f64 }

#[derive(Clone)]
pub enum Action {
    StartGame, StartDay, Stamp, Retry, NextCustomer, NextDay, Replay,
    NoopService(Service), NoopDuration(String), NoopDate(String),
}

#[derive(Clone)]
pub struct Button { pub rect: Rect2D, pub label: String, pub action: Action, pub primary: bool }

pub const TICK_SECS: f64 = 0.5;

// ---------- hoved-struktur  ----------
pub struct App {
    pub font400: Font,
    pub font700: Font,
    pub font800: Font,
    pub screen: Screen,
    pub phase: Phase,
    pub day: u32,
    pub customers: Vec<Customer>,
    pub idx: usize,
    pub form: Form,
    pub retry_office: bool,
    pub started: f64,
    pub retry_note: Option<String>,
    pub kaj_shown: bool,
    pub change_shown: bool,
    pub clock: u32,
    pub last_tick: f64,
    pub signing: Option<f64>,
    pub scribble: Option<Scribble>,
    pub signed: bool,
    pub focus: Focus,
    pub results: Vec<ResultRow>,
    pub day_money: i32,
    pub day_stars: i32,
    pub money: i32,
    pub total_money: i32,
    pub total_stars: i32,
    pub contracts_done: u32,
    pub best: Best,
    pub recent: Vec<String>,
    pub tries: u32,
    pub review_start: Option<f64>,
    pub rev_step: usize,
    pub verdict: Option<Verdict>,
    pub perfect_day: bool,
    pub passed: bool,
    pub early_bonus: i32,
    pub hint: Option<(String, f64)>,
    pub buttons_local: Vec<Button>,
    pub rnd: Rng,
}

impl App {
    pub fn new() -> Self {
        App {
            font400: load_ttf_font_from_bytes(include_bytes!("../assets/nunito-400.ttf")).expect("font400"),
            font700: load_ttf_font_from_bytes(include_bytes!("../assets/nunito-700.ttf")).expect("font700"),
            font800: load_ttf_font_from_bytes(include_bytes!("../assets/nunito-800.ttf")).expect("font800"),
            screen: Screen::Title,
            phase: Phase::Office,
            day: 1,
            customers: Vec::new(),
            idx: 0,
            form: Form::default(),
            retry_office: false,
            started: 0.0,
            retry_note: None,
            kaj_shown: false,
            change_shown: false,
            clock: 0,
            last_tick: 0.0,
            signing: None,
            scribble: None,
            signed: false,
            focus: Focus::None,
            results: Vec::new(),
            day_money: 0,
            day_stars: 0,
            money: 0,
            total_money: 0,
            total_stars: 0,
            contracts_done: 0,
            best: load_best(),
            recent: Vec::new(),
            tries: 1,
            review_start: None,
            rev_step: 0,
            verdict: None,
            perfect_day: false,
            passed: false,
            early_bonus: 0,
            hint: None,
            buttons_local: Vec::new(),
            rnd: Rng::new(),
        }
    }

    // ==================== flow ====================

    pub fn start_day(&mut self) {
        let built = build_day(self.day, &self.recent, &mut self.rnd);
        let mut recent = self.recent.clone();
        for c in &built { recent.push(c.name.split_whitespace().next().unwrap_or("").to_string()); }
        while recent.len() > 30 { recent.remove(0); }
        self.recent = recent;
        self.customers = built;
        self.clock = 0;
        self.results = Vec::new();
        self.day_money = 0;
        self.day_stars = 0;
        self.idx = 0;
        self.tries = 1;
        self.perfect_day = true;
        self.passed = false;
        self.early_bonus = 0;
        self.screen = Screen::Intro;
    }

    pub fn begin_office(&mut self) {
        self.screen = Screen::Day;
        self.start_customer(0);
    }

    pub fn start_customer(&mut self, idx: usize) {
        self.idx = idx;
        self.form = Form::default();
        self.signed = false;
        self.signing = None;
        self.scribble = None;
        self.retry_note = None;
        self.kaj_shown = false;
        self.change_shown = false;
        self.started = get_time();
        self.retry_office = false;
        self.tries = 1;
        self.phase = Phase::Office;
        self.verdict = None;
        self.review_start = None;
        self.rev_step = 0;
        self.focus = Focus::None;
        self.last_tick = get_time();
    }

    pub fn done_talking_sec(&self) -> f64 {
        let c = &self.customers[self.idx];
        let mut d: f64 = 1.6;
        if c.kaj.is_some() { d = d.max(3.1); }
        if c.change.is_some() { d = d.max(4.9); }
        d
    }

    pub fn talking(&self) -> bool {
        if self.retry_office || self.phase != Phase::Office { return false; }
        (get_time() - self.started) < self.done_talking_sec()
    }

    pub fn retry(&mut self) {
        if let Some(v) = &self.verdict {
            self.retry_note = Some(format!("Chef Bo: {}", v.remark));
        }
        self.tries += 1;
        self.signed = false;
        self.signing = None;
        self.scribble = None;
        self.verdict = None;
        self.retry_office = true;
        self.started = get_time();
        self.phase = Phase::Office;
        self.kaj_shown = true;
        self.change_shown = true;
        self.hint = Some(("Ret fejlen og send igen!".to_string(), get_time() + 4.0));
    }

    pub fn signature_clicked(&mut self) {
        if self.talking() { self.hint = Some(("Vent på, at kunden taler færdigt…".to_string(), get_time() + 1.6)); return; }
        if self.form.missing() > 0 { self.hint = Some(("Fyld alle felterne ud først!".to_string(), get_time() + 1.6)); return; }
        if self.signed { self.hint = Some(("Allerede signeret!".to_string(), get_time() + 1.4)); return; }
        if self.signing.is_some() { return; }
        let mut pts = Vec::new();
        let mut x = 24.0f32; let mut y = 32.0f32;
        for _ in 0..46 {
            x += 3.0 + self.rnd.range(2, 9) as f32;
            y += (self.rnd.range(0, 20) as f32 - 10.0);
            y = y.clamp(8.0, 43.0);
            x = x.min(620.0);
            pts.push((x, y));
        }
        self.scribble = Some(Scribble { pts, t0: get_time() });
        self.signing = Some(get_time());
    }

    pub fn stamp(&mut self) {
        if self.talking() { self.hint = Some(("Vent på, at kunden taler færdigt…".to_string(), get_time() + 1.6)); return; }
        if self.form.missing() > 0 { self.hint = Some(("Fyld alle felterne ud først!".to_string(), get_time() + 1.6)); return; }
        if !self.signed { self.hint = Some(("Signér kontrakten først!".to_string(), get_time() + 1.6)); return; }
        let c = self.customers[self.idx].clone();
        let form = &self.form;
        let mut wrong: Vec<String> = Vec::new();
        if norm(form.name.as_str()) != norm(c.correct.name.as_str()) { wrong.push("name".to_string()); }
        if form.service != Some(c.correct.service) { wrong.push("service".to_string()); }
        if form.duration.as_deref() != Some(c.correct.duration.as_str()) { wrong.push("duration".to_string()); }
        if form.date.as_deref() != Some(c.correct.date.as_str()) { wrong.push("date".to_string()); }
        if form.price != Some(c.correct.price) { wrong.push("price".to_string()); }

        let ok = wrong.is_empty();
        let stars = if ok { if self.tries == 1 { 3 } else { 1 } } else { 0 };
        let final_verdict = ok || self.tries >= 2;
        let remark = if ok {
            pick_yes(&mut self.rnd)
        } else if let Some(kaj) = &c.kaj {
            let form_val = form.value_of(&kaj.field);
            let kaj_match = match form_val.as_deref() {
                Some(v) => v == kaj.val || (kaj.field == "price" && v == kaj.val.trim_end_matches(" kr")),
                None => false,
            };
            if kaj_match && wrong.contains(&kaj.field) {
                pick_kaj_no(&mut self.rnd)
            } else {
                pick_no_for(&mut self.rnd, &wrong, form, &c)
            }
        } else {
            pick_no_for(&mut self.rnd, &wrong, form, &c)
        };
        self.verdict = Some(Verdict {
            ok, wrong, remark,
            bo_line: if ok { BO_YES[self.rnd.range(0, BO_YES.len())].to_string() } else { BO_NO[self.rnd.range(0, BO_NO.len())].to_string() },
            stars, is_final: final_verdict,
        });
        self.phase = Phase::Review;
        self.review_start = Some(get_time());
        self.rev_step = 0;
    }

    pub fn reveal(&mut self) {
        let c = self.customers[self.idx].clone();
        let v = self.verdict.as_ref().unwrap().clone();
        if v.ok {
            self.money += c.correct.price;
            self.total_money += c.correct.price;
            self.day_money += c.correct.price;
            self.total_stars += v.stars as i32;
            self.day_stars += v.stars as i32;
            self.contracts_done += 1;
        }
        if v.is_final {
            if !v.ok || v.stars < 3 { self.perfect_day = false; }
            self.results.push(ResultRow { navn: c.name.clone(), ok: v.ok, stars: v.stars, missed: false });
        }
    }

    pub fn next_customer(&mut self) {
        if self.clock >= DAY_MIN { self.time_up(); return; }
        self.idx += 1;
        if self.idx >= self.customers.len() { self.finish_day(); return; }
        self.start_customer(self.idx);
    }

    pub fn time_up(&mut self) {
        for i in self.idx..self.customers.len() {
            let navn = self.customers[i].name.clone();
            self.results.push(ResultRow { navn, ok: false, stars: 0, missed: true });
        }
        self.perfect_day = false;
        self.clock = DAY_MIN;
        self.finish_day();
    }

    pub fn finish_day(&mut self) {
        let n = self.customers.len();
        let goal = n as i32 * 2;
        self.passed = self.day_stars >= goal;
        let time_up = self.clock >= DAY_MIN;
        let bonus_x = DAYS[(self.day - 1).min((MAX_DAY - 1) as u32) as usize].bonus_x;
        self.early_bonus = if !time_up { ((DAY_MIN.saturating_sub(self.clock)) / 30 * 10) as i32 * bonus_x as i32 } else { 0 };
        self.money += self.early_bonus;
        self.total_money += self.early_bonus;
        self.day_money += self.early_bonus;
        if self.passed {
            let b = &mut self.best;
            b.day = b.day.max(self.day);
            b.money = b.money.max(self.total_money);
            b.stars = b.stars.max(self.day_stars);
            let _ = save_best(b);
        }
        self.screen = Screen::DayResult;
    }

    pub fn next_day(&mut self) {
        if self.day >= MAX_DAY {
            self.screen = Screen::Finale;
        } else {
            self.day += 1;
            self.start_day();
        }
    }

    pub fn replay(&mut self) {
        self.screen = Screen::Title;
        self.day = 1;
        self.money = 0;
        self.total_money = 0;
        self.total_stars = 0;
        self.contracts_done = 0;
        self.results = Vec::new();
        self.recent.clear();
        self.perfect_day = false;
        self.passed = false;
        self.early_bonus = 0;
        self.clock = 0;
        self.verdict = None;
        self.phase = Phase::Office;
    }

    // ==================== update ====================

    pub fn update(&mut self) {
        let now = get_time();
        if let Some((_, until)) = self.hint { if now > until { self.hint = None; } }

        if self.screen == Screen::Day {
            self.update_day(now);
        }

        if self.screen == Screen::Day && self.phase == Phase::Office {
            self.handle_text_input();
        }

        if let Some(t0) = self.signing {
            if now - t0 >= 1.15 {
                self.signed = true;
                self.signing = None;
                self.scribble = None;
            }
        }

        let (mx, my) = mouse_position();
        if is_mouse_button_pressed(MouseButton::Left) {
            self.click_handling(mx, my);
        }
    }

    fn update_day(&mut self, now: f64) {
        let elapsed = now - self.started;
        if self.phase == Phase::Office {
            if now - self.last_tick >= TICK_SECS {
                self.last_tick = now;
                self.clock += 1;
                if self.clock >= DAY_MIN {
                    self.time_up();
                    return;
                }
            }
            let c = self.customers[self.idx].clone();
            if c.kaj.is_some() && elapsed >= 2.6 && !self.kaj_shown { self.kaj_shown = true; }
            if c.change.is_some() && elapsed >= 4.35 && !self.change_shown { self.change_shown = true; }
        }
        if self.phase == Phase::Review {
            if let Some(t) = self.review_start {
                let passed = now - t;
                self.rev_step = ((passed / 0.82) as usize).min(5);
                if passed >= 4.25 {
                    self.reveal();
                    self.phase = Phase::Verdict;
                }
            }
        }
    }

    fn handle_text_input(&mut self) {
        if let Some(c) = get_char_pressed() {
            let allowed = match self.focus {
                Focus::Name => c.is_alphanumeric() || matches!(c, ' ' | '-' | '.' | 'æ' | 'ø' | 'å' | 'Æ' | 'Ø' | 'Å'),
                Focus::Price => c.is_ascii_digit(),
                Focus::None => false,
            };
            if allowed {
                match self.focus {
                    Focus::Name => {
                        if self.form.name.chars().count() < 32 { self.form.name.push(c); }
                    }
                    Focus::Price => {
                        let mut s = self.form.price.map(|p| p.to_string()).unwrap_or_default();
                        if s.chars().count() < 5 {
                            s.push(c);
                            self.form.price = s.parse::<i32>().ok();
                        }
                    }
                    Focus::None => {}
                }
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            match self.focus {
                Focus::Name => { self.form.name.pop(); }
                Focus::Price => {
                    if let Some(p) = self.form.price.take() {
                        let mut s = p.to_string();
                        s.pop();
                        self.form.price = s.parse::<i32>().ok();
                    }
                }
                Focus::None => {}
            }
        }
        if is_key_pressed(KeyCode::Escape) { self.focus = Focus::None; }
    }

    fn click_handling(&mut self, mx: f32, my: f32) {
        if self.screen == Screen::Day && self.phase == Phase::Office {
            if hit(view::name_rect(), mx, my) {
                self.focus = if self.focus == Focus::Name { Focus::None } else { Focus::Name };
                return;
            }
            if hit(view::price_rect(), mx, my) {
                self.focus = if self.focus == Focus::Price { Focus::None } else { Focus::Price };
                return;
            }
            if hit(view::signature_rect(), mx, my) {
                self.focus = Focus::None;
                self.signature_clicked();
                return;
            }
            self.focus = Focus::None;
        }
        let buttons: Vec<Button> = self.buttons_local.clone();
        for b in &buttons {
            if hit(b.rect, mx, my) { self.activate(b.action.clone()); return; }
        }
    }

    fn activate(&mut self, action: Action) {
        match action {
            Action::StartGame => {
                self.money = 0; self.total_money = 0; self.total_stars = 0; self.contracts_done = 0;
                self.day = 1; self.recent.clear(); self.start_day();
            }
            Action::StartDay => self.begin_office(),
            Action::Stamp => self.stamp(),
            Action::Retry => self.retry(),
            Action::NextCustomer => self.next_customer(),
            Action::NextDay => self.next_day(),
            Action::Replay => self.replay(),
            Action::NoopService(svc) => {
                self.focus = Focus::None;
                self.form.service = if self.form.service == Some(svc) { None } else { Some(svc) };
            }
            Action::NoopDuration(d) => {
                self.focus = Focus::None;
                self.form.duration = if self.form.duration.as_deref() == Some(d.as_str()) { None } else { Some(d) };
            }
            Action::NoopDate(d) => {
                self.focus = Focus::None;
                self.form.date = if self.form.date.as_deref() == Some(d.as_str()) { None } else { Some(d) };
            }
        }
    }

    // ==================== draw ====================

    pub fn draw(&mut self) {
        self.buttons_local = Vec::new();
        clear_background(PAPER);
        view::draw_paper_dots();
        match self.screen {
            Screen::Title => view::draw_title(self),
            Screen::Intro => view::draw_intro(self),
            Screen::Day => view::draw_day(self),
            Screen::DayResult => view::draw_day_result(self),
            Screen::Finale => view::draw_finale(self),
        }
        if let Some((text, _)) = &self.hint {
            if self.screen == Screen::Day {
                view::draw_hint_toast(self, text);
            }
        }
    }

    pub fn time_text(&self) -> String {
        let total = 8 * 60 + self.clock as u32;
        format!("{:02}:{:02}", total / 60, total % 60)
    }

    pub fn stamp_ready(&self) -> bool {
        !self.talking() && self.form.missing() == 0 && self.signed
    }

    pub fn stamp_hint(&self) -> String {
        if self.signed { "Klar til at stemple!".to_string() }
        else if self.talking() { "Vent på, at kunden taler færdigt…".to_string() }
        else if self.form.missing() > 0 { format!("Fyld alle felterne ({} tilbage)", self.form.missing()) }
        else { "Signér kontrakten først".to_string() }
    }
}

pub async fn run() {
    let mut app = App::new();
    loop {
        app.update();
        app.draw();
        next_frame().await;
    }
}

// ---------- best.txt  ----------
fn load_best() -> Best {
    let text = match fs::read_to_string("best.txt") { Ok(s) => s, Err(_) => return Best { money: 0, stars: 0, day: 0 } };
    let mut best = Best { money: 0, stars: 0, day: 0 };
    for line in text.lines() {
        let mut parts = line.splitn(2, '=');
        if let (Some(k), Some(v)) = (parts.next(), parts.next()) {
            match k.trim() {
                "money" => best.money = v.trim().parse().unwrap_or(0),
                "stars" => best.stars = v.trim().parse().unwrap_or(0),
                "day" => best.day = v.trim().parse().unwrap_or(0),
                _ => {}
            }
        }
    }
    best
}

fn save_best(b: &Best) -> std::io::Result<()> {
    fs::write("best.txt", format!("money={}\nstars={}\nday={}\n", b.money, b.stars, b.day))
}

// ---------- tekst-valg  ----------
fn pick_yes(rnd: &mut Rng) -> String {
    let w = YES;
    w[rnd.range(0, w.len())].to_string()
}
fn pick_kaj_no(rnd: &mut Rng) -> String {
    let w = KAJ_NO;
    w[rnd.range(0, w.len())].to_string()
}
fn pick_no_for(rnd: &mut Rng, wrong: &Vec<String>, form: &Form, c: &Customer) -> String {
    if wrong.is_empty() { return "Vent…".to_string(); }
    // undgå at gøre én given kunde unødigt hård
    let f = &wrong[rnd.range(0, wrong.len())];
    match f.as_str() {
        "name" => {
            let v = form.name.trim().to_string();
            let line = NO_NAME[rnd.range(0, NO_NAME.len())];
            line.replace("{v}", &v)
        }
        "service" => {
            let v = form.service.map(|s| s.name().to_string()).unwrap_or_else(|| "<tom>".to_string());
            let line = NO_SERVICE[rnd.range(0, NO_SERVICE.len())];
            line.replace("{v}", &v)
        }
        "duration" => {
            let v = form.duration.clone().unwrap_or_else(|| "<tom>".to_string());
            let line = NO_DURATION[rnd.range(0, NO_DURATION.len())];
            line.replace("{v}", &v.to_lowercase()).replace("{V}", &v.to_uppercase())
        }
        "date" => {
            let v = form.date.clone().unwrap_or_else(|| "<tom>".to_string());
            let line = NO_DATE[rnd.range(0, NO_DATE.len())];
            line.replace("{v}", &v.to_lowercase()).replace("{V}", &v.to_uppercase())
        }
        "price" => {
            let v = form.price.map(|p| format_kr(p)).unwrap_or_else(|| "<tom>".to_string());
            if c.math_rate.is_some() {
                let line = NO_MATH[rnd.range(0, NO_MATH.len())];
                line.replace("{v}", &v.to_lowercase()).replace("{V}", &v.to_uppercase())
            } else {
                let line = NO_PRICE[rnd.range(0, NO_PRICE.len())];
                line.replace("{v}", &v.to_lowercase()).replace("{V}", &v.to_uppercase())
            }
        }
        _ => "Ret — der er lidt forkert.".to_string(),
    }
}
