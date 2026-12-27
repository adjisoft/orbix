//! The devices of the pilot: a watch on the wrist, a phone, a tablet, and the computer in the cockpit. They all have the same
//! apps, drawn into screens of different size. What the apps do is in `contacts.rs`, `arcade.rs` and `hud.rs`.

use crate::arcade::{Arcade, Hand, Kind as Toy, Play, ELEMENTS, FIELD, GRID};
use crate::contacts::{ago, Presence, Say, Sort, State};
use crate::economy::GOODS;
use crate::faces::face;
use crate::game::{Event, Game, Mode, Target};
use crate::hud::{orders, Order};
use crate::kinds::{Faction, Hull};
use crate::rng::Rng;
use crate::ui::*;
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Watch, Phone, Tablet, Computer }

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Watch, Kind::Phone, Kind::Tablet, Kind::Computer];
    pub fn name(self) -> &'static str {
        ["Watch", "Phone", "Tablet", "Computer"][self as usize]
    }
    /// The large ones show the start screen and an app side by side, and need both hands.
    pub fn wide(self) -> bool {
        matches!(self, Kind::Tablet | Kind::Computer)
    }
    /// Seconds for the first start, and for waking up later.
    fn boot(self) -> f32 {
        [1.5, 2.2, 2.4, 3.6][self as usize]
    }
}
const WAKE: f32 = 0.28;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum App { Home, Inbox, Mail(usize), Chats, Thread(u64), Card(u64), Calls, Games, Play }

/// A finger on the screen of the device.
#[derive(Clone, Copy, Debug)]
struct Touch { id: u64, from: Vec2, at: Vec2, moved: bool }

pub struct Gear {
    /// The one that opens on foot; in the cockpit it is always the computer.
    pub kind: Kind,
    hand: Kind,
    /// The one that the button opens here.
    pub next: Kind,
    pub open: bool,
    pub app: App,
    /// Letters and messages that nobody has read, for the button.
    pub news: usize,
    ready: [bool; 4],
    /// The ship whose computer was started.
    rig: Option<(Hull, Faction)>,
    /// Seconds since the device was switched on, and how long the start takes.
    pub age: f32,
    pub start: f32,
    scroll: f32,
    touch: Option<Touch>,
    tap: Option<Vec2>,
    swipe: Option<Vec2>,
    pub toy: Option<Arcade>,
    pub best: [u32; 6],
    /// Counter of the last seen news, and the note about it with its remaining seconds.
    rings: Option<u32>,
    toast: Option<(String, App, f32)>,
    /// Nothing is written to disk, for tours.
    pub quiet: bool,
    seed: u64,
}

impl Default for Gear {
    fn default() -> Self {
        Gear { kind: Kind::Watch, hand: Kind::Watch, next: Kind::Watch, open: false, app: App::Home, news: 0, ready: [false; 4], rig: None, age: 0.0, start: 0.0, scroll: 0.0, touch: None, tap: None, swipe: None, toy: None, best: [0; 6], rings: None, toast: None, quiet: false, seed: 77 }
    }
}

fn file() -> std::path::PathBuf {
    crate::save::dir().join("orbix.device")
}
fn color(c: [f32; 3]) -> Color {
    Color::new(c[0], c[1], c[2], 1.0)
}
/// The clock on board, which starts at eight.
fn clock(g: &Game) -> String {
    let t = (g.time as u64 + 8 * 3600) / 60;
    format!("{:02}:{:02}", t / 60 % 24, t % 60)
}
/// A text that ends with dots if it does not fit.
fn short(ui: &Ui, t: &str, w: f32, size: f32) -> String {
    if ui.width(t, size) <= w {
        return t.to_string();
    }
    let n = t.chars().count();
    let keep = ((w / ui.width(t, size)) * n as f32) as usize;
    t.chars().take(keep.saturating_sub(2)).collect::<String>().trim_end().to_string() + ".."
}
/// Shrinks a text to a width.
fn fit(ui: &Ui, t: &str, size: f32, w: f32) -> f32 {
    size * (w / ui.width(t, size).max(0.1)).min(1.0)
}
/// The height that `wrap` will need.
fn lines(ui: &Ui, t: &str, w: f32, size: f32) -> usize {
    let (mut n, mut line) = (1, String::new());
    for word in t.split_whitespace() {
        let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if !line.is_empty() && ui.width(&longer, size) > w {
            n += 1;
            line = word.to_string();
        } else {
            line = longer;
        }
    }
    n
}

impl Gear {
    /// With the last device and the best scores.
    pub fn load() -> Gear {
        let mut g = Gear { seed: miniquad::date::now().to_bits(), ..Gear::default() };
        for l in std::fs::read_to_string(file()).unwrap_or_default().lines() {
            let Some((k, v)) = l.split_once('=') else { continue };
            if k == "device" {
                if let Some(d) = Kind::ALL[..3].iter().find(|d| d.name() == v) { (g.kind, g.hand) = (*d, *d) }
            } else if let Some(i) = Toy::ALL.iter().position(|t| t.key() == k) {
                g.best[i] = v.parse().unwrap_or(0);
            }
        }
        g
    }
    fn store(&self) {
        if self.quiet {
            return;
        }
        let mut s = format!("device={}\n", self.hand.name());
        for (t, n) in Toy::ALL.iter().zip(self.best) { s += &format!("{}={n}\n", t.key()) }
        if let Err(e) = std::fs::write(file(), s) {
            error!("Scores were not saved: {}", e);
        }
    }

    fn at_helm(g: &Game) -> bool {
        g.deck.is_none() && !matches!(g.mode, Mode::Surface(_) | Mode::Trek(_))
    }
    fn offer(&self, g: &Game) -> Kind {
        if Gear::at_helm(g) { Kind::Computer } else { self.hand }
    }
    pub fn toggle(&mut self, g: &Game) {
        if self.open {
            self.open = false;
            return;
        }
        self.pick(self.offer(g), g);
        if !matches!(self.app, App::Play) { self.app = App::Home }
    }
    /// Takes a device and switches it on: slowly the first time, quickly later.
    pub fn pick(&mut self, kind: Kind, g: &Game) {
        let rig = Some((g.me().class(), g.me().faction()));
        if kind == Kind::Computer && self.rig != rig {
            (self.rig, self.ready[Kind::Computer as usize]) = (rig, false);
        }
        (self.kind, self.open, self.age, self.scroll, self.touch) = (kind, true, 0.0, 0.0, None);
        self.start = if self.ready[kind as usize] { WAKE } else { kind.boot() };
        self.ready[kind as usize] = true;
        if kind != Kind::Computer && self.hand != kind {
            self.hand = kind;
            self.store();
        }
    }
    /// Forgets that a device was started, so that the next start is the long one.
    pub fn power_off(&mut self) {
        self.ready = [false; 4];
        self.open = false;
    }
    fn go(&mut self, app: App) {
        (self.app, self.scroll) = (app, 0.0);
    }
    /// Keys belong to the game on the screen.
    pub fn typing(&self) -> bool {
        self.open && self.app == App::Play
    }

    /// The case of the device.
    pub fn frame(&self, ui: &Ui) -> Rect {
        match self.kind {
            Kind::Watch => Rect::new(ui.w - ui.pad - 356.0, 62.0, 206.0, 262.0),
            Kind::Phone => Rect::new(ui.w - ui.pad - 356.0, 6.0, 206.0, 388.0),
            _ => {
                let w = (ui.w - 2.0 * ui.pad - 6.0).min(640.0);
                Rect::new((ui.w - w) * 0.5, 9.0, w, 382.0)
            }
        }
    }
    fn banner(ui: &Ui) -> Rect {
        Rect::new(ui.w * 0.5 - 140.0, 64.0, 280.0, 52.0)
    }
    fn banner_keys(ui: &Ui) -> [Rect; 2] {
        let b = Gear::banner(ui);
        [Rect::new(b.x + b.w - 136.0, b.y + 10.0, 64.0, 32.0), Rect::new(b.x + b.w - 68.0, b.y + 10.0, 62.0, 32.0)]
    }
    fn note(ui: &Ui) -> Rect {
        Rect::new(ui.pad - 8.0, 66.0, 212.0, 30.0)
    }
    /// A call that waits while the device is shut.
    fn rung(&self, g: &Game) -> bool {
        !self.open && g.life.talk.is_none() && g.life.incoming.is_none() && g.book.call.as_ref().is_some_and(|c| c.incoming && c.state == State::Ringing)
    }

    /// Keeps the touches on the device away from the world below. `true` when nothing else may be controlled meanwhile.
    pub fn hold(&mut self, ui: &mut Ui, g: &mut Game) -> bool {
        if self.rung(g) {
            let [yes, no] = Gear::banner_keys(ui);
            if ui.tapped(yes) {
                g.take_call();
                self.toggle(g);
                self.start = WAKE;
                self.go(App::Calls);
            } else if ui.tapped(no) {
                g.end_talk();
            }
            ui.tapped(Gear::banner(ui));
        }
        if !self.open {
            if let Some(app) = self.toast.as_ref().map(|t| t.1).filter(|_| ui.tapped(Gear::note(ui))) {
                self.toast = None;
                self.toggle(g);
                self.go(app);
            }
            return false;
        }
        if is_key_pressed(KeyCode::Escape) {
            self.back();
        }
        let r = self.frame(ui);
        if self.kind.wide() {
            if ui.taps.iter().any(|p| !r.contains(*p)) { self.open = false }
            ui.taps.clear();
            return true;
        }
        ui.taps.retain(|p| !r.contains(*p));
        false
    }
    fn back(&mut self) {
        match self.app {
            App::Home => self.open = false,
            App::Mail(_) => self.go(App::Inbox),
            App::Thread(_) => self.go(App::Chats),
            App::Card(s) => self.go(App::Thread(s)),
            App::Play => self.go(App::Games),
            _ => self.go(App::Home),
        }
    }
    fn feel(&mut self, ui: &Ui, r: Rect) {
        (self.tap, self.swipe) = (None, None);
        for f in &ui.fingers {
            if f.down && r.contains(f.pos) && self.touch.is_none() {
                self.touch = Some(Touch { id: f.id, from: f.pos, at: f.pos, moved: false });
            }
            let Some(t) = self.touch.as_mut().filter(|t| t.id == f.id) else { continue };
            let d = f.pos - t.from;
            if !t.moved && d.length() > 10.0 { t.moved = true }
            if t.moved && self.app != App::Play { self.scroll += t.at.y - f.pos.y }
            if self.app == App::Play && d.length() > 26.0 {
                // The next turn may follow in the same movement
                self.swipe = Some(d);
                t.from = f.pos;
            }
            t.at = f.pos;
            if f.up {
                if !t.moved { self.tap = Some(t.from) }
                self.touch = None;
            }
        }
        if self.touch.is_some_and(|t| ui.fingers.iter().all(|f| f.id != t.id)) { self.touch = None }
        let roll = mouse_wheel().1;
        if roll != 0.0 { self.scroll -= roll.signum() * 40.0 }
    }

    /// Draws whatever is there and carries out what was tapped. An order for the ship is returned.
    pub(crate) fn show(&mut self, ui: &mut Ui, g: &mut Game, dt: f32) -> Option<Order> {
        self.news = g.book.unread();
        self.next = self.offer(g);
        self.tell(g, dt);
        if self.open && (Gear::at_helm(g) != (self.kind == Kind::Computer)) {
            self.open = false;
        }
        let danger = g.deck.as_ref().is_some_and(|d| d.fray.foes() > 0) || g.deck.is_none() && g.mode == Mode::Normal && g.me().quiet < 0.4;
        if self.open && danger && self.app != App::Home {
            self.open = false;
            g.say("Under attack!");
        }
        if !self.open {
            self.touch = None;
            self.outside(ui, g);
            return None;
        }
        self.age += dt;
        let r = self.frame(ui);
        self.feel(ui, r);
        if self.age < self.start && self.tap.take().is_some() {
            // Nobody has to wait for a computer
            self.age = self.start;
        }
        let glass = self.case(ui, r);
        if self.age < self.start {
            self.boot(ui, g, glass);
            return None;
        }
        // The buttons on the screen see only taps on the screen, and only when the finger did not scroll
        let kept = std::mem::replace(&mut ui.taps, self.tap.into_iter().collect());
        if g.book.call.is_some() && !matches!(self.app, App::Calls | App::Play) && g.book.call.as_ref().is_some_and(|c| c.state == State::Ringing && c.incoming) {
            self.go(App::Calls);
        }
        let out = if self.kind.wide() { self.desk(ui, g, glass, dt) } else { self.pocket(ui, g, glass, dt) };
        ui.taps = kept;
        out
    }

    /// Notes about new letters while the device is shut.
    fn tell(&mut self, g: &mut Game, dt: f32) {
        let new = self.rings.is_some_and(|n| n != g.book.rings);
        self.rings = Some(g.book.rings);
        if new {
            g.events.push(Event::Chime);
            let mail = g.book.mail.iter().enumerate().rev().find(|m| !m.1.read).map(|(i, m)| (m.at, format!("{}: {}", m.from, m.title), App::Mail(i)));
            let chat = g.book.friends.iter().filter(|f| f.known && f.unread > 0).filter_map(|f| Some((f.chat.last()?.at, format!("{}: {}", f.who().name, f.chat.last()?.text), App::Thread(f.seed)))).max_by(|a, b| a.0.total_cmp(&b.0));
            let ringing = g.book.call.as_ref().is_some_and(|c| c.state == State::Ringing);
            self.toast = [mail, chat].into_iter().flatten().max_by(|a, b| a.0.total_cmp(&b.0)).filter(|_| !ringing).map(|(_, t, app)| (t, app, 6.0));
        }
        if let Some(t) = &mut self.toast {
            t.2 -= dt;
            if t.2 <= 0.0 { self.toast = None }
        }
    }
    fn outside(&self, ui: &mut Ui, g: &Game) {
        if self.rung(g) {
            let b = Gear::banner(ui);
            let Some(p) = g.book.call.as_ref().and_then(|c| g.book.find(c.who)).map(|f| f.who()) else { return };
            // The whole banner trembles a little
            let shake = (get_time() * 40.0).sin() as f32 * if get_time() % 1.2 < 0.35 { 1.2 } else { 0.0 };
            let b = Rect::new(b.x + shake, b.y, b.w, b.h);
            ui.round(b, 12.0, Color { a: 0.94, ..BACK });
            ui.arc(vec2(b.x + 28.0, b.y + 26.0), 22.0 + (get_time() * 2.0).fract() as f32 * 9.0, 1.4, 0.0, std::f32::consts::TAU, fade(TEAL, 1.0 - (get_time() * 2.0).fract() as f32));
            face(ui, &p, Rect::new(b.x + 8.0, b.y + 6.0, 40.0, 40.0), false);
            ui.text(&p.name, b.x + 56.0, b.y + 19.0, fit(ui, &p.name, 13.0, 84.0), INK, Align::Left);
            ui.text("is calling", b.x + 56.0, b.y + 35.0, 10.5, DIM, Align::Left);
            let [yes, no] = Gear::banner_keys(ui);
            for (r, t, c) in [(yes, "Accept", TEAL), (no, "Decline", ALERT)] {
                ui.round(r, 10.0, fade(c, 0.35));
                ui.text(t, r.x + r.w * 0.5, r.y + r.h * 0.5, 12.0, INK, Align::Center);
            }
        } else if let Some((t, app, left)) = &self.toast {
            let r = Gear::note(ui);
            let k = left.min(1.0) * ((6.0 - left) * 5.0).clamp(0.0, 1.0);
            ui.round(r, 9.0, fade(BACK, 0.95 * k));
            ui.icon(if matches!(app, App::Mail(_)) { "mission" } else { "news" }, vec2(r.x + 16.0, r.y + 15.0), 16.0, fade(AMBER, k));
            ui.text(&short(ui, t, r.w - 40.0, 11.0), r.x + 30.0, r.y + 15.0, 11.0, fade(INK, k), Align::Left);
        }
    }

    // --- The case and the start ---

    /// Draws the body of the device; what is left is the glass.
    fn case(&self, ui: &Ui, r: Rect) -> Rect {
        let steel = Color::new(0.16, 0.19, 0.23, 1.0);
        let edge = Color::new(0.34, 0.39, 0.45, 1.0);
        let dark = Color::new(0.012, 0.024, 0.036, 0.985);
        let grow = (self.age / 0.18).clamp(0.0, 1.0);
        if self.kind.wide() { ui.fill(Rect::new(0.0, 0.0, ui.w, ui.h), Color::new(0.0, 0.01, 0.02, 0.45 * grow)) }
        let r = Rect::new(r.x, r.y + (1.0 - grow) * 26.0, r.w, r.h);
        let pad = |r: Rect, p: f32| Rect::new(r.x + p, r.y + p, r.w - 2.0 * p, r.h - 2.0 * p);
        match self.kind {
            Kind::Watch => {
                // Strap above and below, crown on the right
                for (y, h) in [(r.y - 34.0, 52.0), (r.y + r.h - 18.0, 52.0)] {
                    let b = Rect::new(r.x + 34.0, y, r.w - 68.0, h);
                    ui.round(b, 9.0, Color::new(0.10, 0.12, 0.15, 0.96));
                    for i in 0..4 { ui.line(vec2(b.x + 8.0, b.y + 8.0 + i as f32 * 11.0), vec2(b.x + b.w - 8.0, b.y + 8.0 + i as f32 * 11.0), 1.0, Color::new(1.0, 1.0, 1.0, 0.05)) }
                }
                ui.round(Rect::new(r.x + r.w - 3.0, r.y + 66.0, 8.0, 30.0), 3.0, AMBER);
                ui.round(r, 46.0, edge);
                ui.round(pad(r, 2.0), 44.0, steel);
                ui.round(pad(r, 7.0), 40.0, dark);
                pad(r, 16.0)
            }
            Kind::Phone => {
                ui.round(r, 26.0, edge);
                ui.round(pad(r, 1.6), 25.0, steel);
                ui.round(pad(r, 5.0), 22.0, dark);
                ui.round(Rect::new(r.x + r.w * 0.5 - 24.0, r.y + 10.0, 48.0, 8.0), 4.0, BLACK);
                Rect::new(r.x + 12.0, r.y + 21.0, r.w - 24.0, r.h - 33.0)
            }
            Kind::Tablet => {
                ui.round(r, 22.0, edge);
                ui.round(pad(r, 2.0), 20.0, steel);
                ui.round(pad(r, 11.0), 12.0, dark);
                ui.disc(vec2(r.x + 6.0, r.y + r.h * 0.5), 2.0, BLACK);
                pad(r, 17.0)
            }
            Kind::Computer => {
                // Bolted into the cockpit: cut corners, screws and a row of lamps
                ui.plate(r, 16.0, edge);
                ui.plate(pad(r, 2.0), 15.0, steel);
                ui.plate(pad(r, 11.0), 8.0, dark);
                for p in [vec2(r.x + 19.0, r.y + 6.5), vec2(r.x + r.w - 7.0, r.y + 7.0), vec2(r.x + 7.0, r.y + r.h - 7.0), vec2(r.x + r.w - 19.0, r.y + r.h - 6.5)] {
                    ui.disc(p, 2.6, Color::new(0.08, 0.10, 0.12, 1.0));
                    ui.line(p - vec2(1.6, 1.0), p + vec2(1.6, 1.0), 0.8, edge);
                }
                for i in 0..5 {
                    let on = self.age * 6.0 > i as f32 && (i != 3 || get_time() % 1.6 < 0.8);
                    ui.disc(vec2(r.x + r.w * 0.5 - 20.0 + i as f32 * 10.0, r.y + r.h - 5.5), 1.8, fade([TEAL, TEAL, TEAL, AMBER, TEAL][i], if on { 0.95 } else { 0.2 }));
                }
                pad(r, 18.0)
            }
        }
    }

    fn boot(&self, ui: &Ui, g: &Game, r: Rect) {
        let t = self.age;
        if self.start <= WAKE {
            // Only the backlight comes up
            ui.fill(r, fade(TEAL, 0.08 * (1.0 - t / WAKE)));
            return;
        }
        let k = (t / self.start).clamp(0.0, 1.0);
        let c = vec2(r.x + r.w * 0.5, r.y + r.h * 0.5);
        let ease = |a: f32, b: f32| { let x = ((k - a) / (b - a)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        let whole = std::f32::consts::TAU;
        match self.kind {
            Kind::Watch => {
                let far = r.w * 0.46;
                ui.arc(c, far, 3.0, -1.571, -1.571 + whole * ease(0.05, 0.75), TEAL);
                for i in 0..12 {
                    if ease(0.1, 0.8) * 12.0 > i as f32 {
                        let d = Vec2::from_angle(i as f32 / 12.0 * whole - 1.571);
                        ui.line(c + d * (far - 10.0), c + d * (far - if i % 3 == 0 { 20.0 } else { 15.0 }), 1.6, fade(INK, 0.8));
                    }
                }
                // It looks for the pulse
                let beat = |x: f32| { let p = (x * 3.0).fract(); if p < 0.1 { -p * 120.0 } else if p < 0.2 { -12.0 + (p - 0.1) * 300.0 } else if p < 0.3 { 18.0 - (p - 0.2) * 180.0 } else { 0.0 } };
                let n = 50;
                for i in 0..(n as f32 * ease(0.15, 0.7)) as i32 {
                    let q = |i: i32| c + vec2((i as f32 / n as f32 - 0.5) * r.w * 0.72, beat(i as f32 / n as f32));
                    ui.line(q(i), q(i + 1), 1.8, fade(ALERT, 1.0 - ease(0.78, 0.95)));
                }
                ui.text("ORBIX", c.x, c.y + 40.0, 13.0, fade(INK, ease(0.4, 0.6)), Align::Center);
                ui.text(&clock(g), c.x, c.y, 34.0, fade(INK, ease(0.85, 1.0)), Align::Center);
            }
            Kind::Phone | Kind::Tablet => {
                // A world, its moon, and the name that writes itself
                let size = if self.kind == Kind::Phone { 24.0 } else { 34.0 };
                let m = c - vec2(0.0, 26.0);
                ui.disc(m, size * ease(0.0, 0.25), fade(TEAL, 0.85));
                ui.disc(m + vec2(size * 0.28, -size * 0.2) * ease(0.0, 0.25), size * 0.86 * ease(0.05, 0.3), Color::new(0.04, 0.16, 0.20, 0.92));
                let a = -1.571 + ease(0.12, 0.85) * whole * 1.6;
                ui.arc(m, size * 1.75, 1.6, a - whole * 0.8 * ease(0.12, 0.5), a, fade(AMBER, 0.8));
                if k > 0.12 { ui.disc(m + Vec2::from_angle(a) * size * 1.75, 4.2, AMBER) }
                let word = "ORBIX";
                let n = (ease(0.3, 0.62) * word.len() as f32).ceil() as usize;
                for (i, l) in word.chars().take(n).enumerate() {
                    ui.text(&l.to_string(), c.x + (i as f32 - 2.0) * 17.0, m.y + size * 1.75 + 28.0, 22.0, INK, Align::Center);
                }
                let y = m.y + size * 1.75 + 52.0;
                ui.bar(Rect::new(c.x - 46.0, y, 92.0, 2.6), ease(0.35, 0.95), TEAL);
                let step = ["Wake up", "Address book", "Relay to the stars", "Good to see you"][((k * 4.0) as usize).min(3)];
                ui.text(step, c.x, y + 14.0, 10.5, fade(DIM, ease(0.3, 0.4)), Align::Center);
            }
            Kind::Computer => {
                let (me, s) = (g.me(), g.me().spec());
                let known = g.book.friends.iter().filter(|f| f.known).count();
                let rows = [
                    "ORBIX FLIGHT COMPUTER".to_string(),
                    format!("frame ........ {} {}", me.faction().name().to_lowercase(), me.class().name().to_lowercase()),
                    format!("reactor ...... {:.0} of {:.0} units in use", s.power.0, s.power.1),
                    format!("computing .... {:.0} of {:.0} units in use", s.compute.0, s.compute.1),
                    format!("hull ......... {:.0} / {:.0}", me.hull, s.hull),
                    format!("shield ....... {:.0} / {:.0}", me.shield, s.shield),
                    format!("fuel ......... {:.1} / {:.0} t", g.fuel, s.fuel),
                    format!("guns ......... {}", if s.guns.is_empty() { "none".into() } else { s.guns.len().to_string() }),
                    format!("sensors ...... {}", distance(s.radar as f64)),
                    format!("star chart ... {} systems", thousands(g.galaxy.stars.len() as i64)),
                    format!("relay ........ {}, {known} contacts", g.galaxy.stars[g.here].name),
                    format!("Welcome aboard, {}", g.life.commander()),
                ];
                let shown = k / 0.80 * rows.len() as f32;
                let gone = ease(0.88, 1.0);
                for (i, t) in rows.iter().enumerate() {
                    let part = (shown - i as f32).clamp(0.0, 1.0);
                    if part <= 0.0 { break }
                    let n = (t.chars().count() as f32 * (part * 1.8).min(1.0)).ceil() as usize;
                    let tone = if i == 0 { AMBER } else if i + 1 == rows.len() { INK } else { TEAL };
                    let line: String = t.chars().take(n).collect();
                    let y = r.y + 16.0 + i as f32 * 20.0;
                    ui.text(&line, r.x + 14.0, y, if i == 0 { 15.0 } else { 12.5 }, fade(tone, 1.0 - gone), Align::Left);
                    if part >= 1.0 && i > 0 && i + 1 < rows.len() { ui.text("OK", r.x + r.w * 0.60, y, 12.5, fade(INK, 1.0 - gone), Align::Left) }
                    if part < 1.0 && get_time() % 0.3 < 0.2 { ui.fill(Rect::new(r.x + 17.0 + ui.width(&line, 12.5), y - 6.0, 6.0, 11.0), TEAL) }
                }
                // The outline of a gyroscope swings into place on the right
                let m = vec2(r.x + r.w * 0.82, r.y + r.h * 0.40);
                for (i, tone) in [TEAL, AMBER, INK].into_iter().enumerate() {
                    let a = ease(0.05, 0.75) * whole * (1.0 + i as f32 * 0.5) * if i == 1 { -1.0 } else { 1.0 };
                    let far = 62.0 - i as f32 * 15.0;
                    ui.arc(m, far, 2.4, a, a + whole * (0.2 + 0.8 * ease(0.45, 0.85)), fade(tone, 0.85 * (1.0 - gone)));
                }
                ui.text(&format!("{:.0}%", ease(0.0, 0.85) * 100.0), m.x, m.y, 17.0, fade(INK, 1.0 - gone), Align::Center);
                ui.bar(Rect::new(r.x + 14.0, r.y + r.h - 16.0, r.w - 28.0, 3.0), k / 0.88, AMBER);
            }
        }
        // Lines of the screen
        let mut y = r.y + (get_time() as f32 * 30.0) % 4.0;
        while y < r.y + r.h {
            ui.fill(Rect::new(r.x, y, r.w, 0.8), Color::new(0.0, 0.0, 0.0, 0.18));
            y += 4.0;
        }
    }

    // --- Start screens ---

    /// Round buttons with a picture; the number is what waits inside.
    #[allow(clippy::too_many_arguments)]
    fn tile(&self, ui: &mut Ui, r: Rect, n: usize, icon: &str, label: &str, tone: Color, ready: bool, badge: usize) -> bool {
        // One after the other they jump onto the screen
        let since = (self.age - self.start - n as f32 * 0.022) / 0.16;
        if since <= 0.0 {
            return false;
        }
        let k = since.min(1.0);
        let k = k * (1.0 + 0.35 * (1.0 - k));
        let c = vec2(r.x + r.w * 0.5, r.y + r.h * 0.5 - 6.0);
        let side = (r.h - 17.0).min(r.w - 6.0) * k;
        let tone = if ready { tone } else { fade(DIM, 0.4) };
        ui.round(Rect::new(c.x - side * 0.5, c.y - side * 0.5, side, side), side * 0.3, fade(tone, if ready { 0.20 } else { 0.08 }));
        ui.icon(icon, c, side * 0.62, if ready { INK } else { fade(DIM, 0.5) });
        ui.text(label, c.x, r.y + r.h - 5.0, fit(ui, label, 10.0, r.w - 2.0), fade(INK, if ready { 0.9 } else { 0.4 }), Align::Center);
        if badge > 0 {
            let p = c + vec2(side * 0.45, -side * 0.42);
            ui.disc(p, 6.5, ALERT);
            ui.text(&badge.min(99).to_string(), p.x, p.y, 9.0, BLACK, Align::Center);
        }
        ui.tapped(r) && ready
    }
    fn apps(g: &Game) -> [(App, &'static str, &'static str, usize); 4] {
        let ringing = g.book.call.as_ref().is_some_and(|c| c.state != State::Over) as usize;
        [(App::Inbox, "mission", "Inbox", g.book.unread_mail()), (App::Chats, "news", "Messages", g.book.unread_chat()), (App::Calls, "comms", "Call", ringing), (App::Games, "games", "Games", 0)]
    }

    /// Watch and phone: one thing at a time.
    fn pocket(&mut self, ui: &mut Ui, g: &mut Game, r: Rect, dt: f32) -> Option<Order> {
        let watch = self.kind == Kind::Watch;
        if self.app != App::Home {
            self.head(ui, g, Rect::new(r.x, r.y, r.w, 22.0));
            let body = Rect::new(r.x, r.y + 25.0, r.w, r.h - 25.0);
            self.app(ui, g, body, dt);
            return None;
        }
        // Clock, place and health
        let mut y = r.y;
        let health = g.deck.as_ref().map(|d| d.health).or(g.land.as_ref().map(|l| l.health.clamp(0.0, 1.0)));
        if watch {
            ui.text(&clock(g), r.x + r.w * 0.5, y + 9.0, 22.0, INK, Align::Center);
            if let Some(h) = health { ui.bar(Rect::new(r.x + r.w * 0.5 - 30.0, y + 23.0, 60.0, 2.6), h, if h < 0.4 { ALERT } else { TEAL }) }
            y += 31.0;
        } else {
            ui.text(&clock(g), r.x + r.w * 0.5, y + 18.0, 34.0, INK, Align::Center);
            let place = g.dock_station().map_or(g.galaxy.stars[g.here].name.clone(), |b| b.name.clone());
            ui.text(&place, r.x + r.w * 0.5, y + 42.0, fit(ui, &place, 12.0, r.w), DIM, Align::Center);
            y += 56.0;
        }
        let list = orders(g);
        let apps = Gear::apps(g);
        let others: Vec<Kind> = Kind::ALL[..3].iter().copied().filter(|k| *k != self.kind).collect();
        let n = list.len() + apps.len() + others.len();
        let cols = 3;
        let size = vec2(r.w / cols as f32, 58.0);
        let area = Rect::new(r.x, y, r.w, r.y + r.h - y);
        let rows = n.div_ceil(cols);
        let shown = (area.h / size.y).floor() as usize;
        self.scroll = self.scroll.clamp(0.0, (rows.saturating_sub(shown)) as f32 * size.y);
        let first = (self.scroll / size.y).round() as usize;
        let mut out = None;
        let mut go = None;
        for i in first * cols..n.min((first + shown) * cols) {
            let slot = i - first * cols;
            let at = Rect::new(area.x + (slot % cols) as f32 * size.x, area.y + (slot / cols) as f32 * size.y, size.x, size.y);
            // Communication first on the phone, actions first on the watch
            let j = if watch { i } else if i < apps.len() { list.len() + i } else if i < apps.len() + list.len() { i - apps.len() } else { i };
            if let Some(s) = list.get(j) {
                if self.tile(ui, at, slot, s.icon, &s.label, if s.on { AMBER } else { TEAL }, s.ready, 0) { out = Some(s.order) }
            } else if let Some((app, icon, label, badge)) = apps.get(j - list.len()) {
                if self.tile(ui, at, slot, icon, label, AMBER, true, *badge) { go = Some(*app) }
            } else {
                let k = others[j - list.len() - apps.len()];
                if self.tile(ui, at, slot, k.icon(), k.name(), INK, true, 0) { self.pick(k, g); }
            }
        }
        // Dots tell how much there is below
        if rows > shown {
            for i in 0..=rows - shown {
                ui.disc(vec2(r.x + r.w + 4.0, area.y + area.h * 0.5 + (i as f32 - (rows - shown) as f32 * 0.5) * 8.0), 1.8, fade(INK, if i == first { 0.95 } else { 0.3 }));
            }
        }
        if let Some(a) = go { self.go(a) }
        self.done(out)
    }
    /// Switches leave the device open, everything else needs free hands.
    fn done(&mut self, out: Option<Order>) -> Option<Order> {
        if let Some(o) = out { self.open = matches!(o, Order::Warp | Order::Assist | Order::Closer) }
        out
    }
    /// The line above an app, with the way back.
    fn head(&mut self, ui: &mut Ui, g: &Game, r: Rect) {
        let back = Rect::new(r.x, r.y, 46.0, r.h);
        ui.round(back, 8.0, fade(TEAL, 0.14));
        ui.text("Back", back.x + 23.0, back.y + r.h * 0.5, 11.5, INK, Align::Center);
        let title = match self.app {
            App::Inbox | App::Mail(_) => "Inbox".into(),
            App::Chats => "Messages".into(),
            App::Thread(_) => "Message".into(),
            App::Card(_) => "Contact".into(),
            App::Calls => "Call".into(),
            App::Play => self.toy.as_ref().map_or(String::new(), |t| t.kind.name().to_string()),
            _ => "Games".to_string(),
        };
        ui.text(&title, r.x + 54.0, r.y + r.h * 0.5, 13.0, AMBER, Align::Left);
        ui.text(&clock(g), r.x + r.w - 2.0, r.y + r.h * 0.5, 11.0, DIM, Align::Right);
        if ui.tapped(Rect::new(r.x - 4.0, r.y - 4.0, 60.0, r.h + 6.0)) { self.back() }
    }

    /// Tablet and computer: actions on the left, an app on the right.
    fn desk(&mut self, ui: &mut Ui, g: &mut Game, r: Rect, dt: f32) -> Option<Order> {
        let ship = self.kind == Kind::Computer;
        // The bar at the top
        let title = if ship { format!("{} {}", g.me().faction().name(), g.me().class().name().to_lowercase()) } else { g.life.commander() };
        ui.text(&title, r.x + 4.0, r.y + 9.0, 13.5, AMBER, Align::Left);
        ui.text(&format!("{}   {} cr   {}", g.galaxy.stars[g.here].name, thousands(g.credits), clock(g)), r.x + r.w - 34.0, r.y + 9.0, 12.0, DIM, Align::Right);
        let shut = Rect::new(r.x + r.w - 26.0, r.y - 2.0, 24.0, 22.0);
        ui.icon("close", vec2(shut.x + 12.0, shut.y + 11.0), 14.0, INK);
        if ui.tapped(Rect::new(shut.x - 6.0, shut.y - 6.0, 40.0, 32.0)) { self.open = false }
        ui.line(vec2(r.x, r.y + 21.0), vec2(r.x + r.w, r.y + 21.0), 1.0, fade(TEAL, 0.3));

        let side = Rect::new(r.x, r.y + 27.0, (r.w * 0.33).min(204.0), r.h - 27.0);
        let list = orders(g);
        let others: Vec<Kind> = if ship { vec![] } else { vec![Kind::Watch, Kind::Phone] };
        let n = list.len() + others.len();
        let cols = 3;
        let size = vec2(side.w / cols as f32, (side.h / n.div_ceil(cols) as f32).min(66.0));
        let mut out = None;
        for i in 0..n {
            let at = Rect::new(side.x + (i % cols) as f32 * size.x, side.y + (i / cols) as f32 * size.y, size.x, size.y);
            if let Some(s) = list.get(i) {
                if self.tile(ui, at, i, s.icon, &s.label, if s.on { AMBER } else { TEAL }, s.ready, 0) { out = Some(s.order) }
            } else {
                let k = others[i - list.len()];
                if self.tile(ui, at, i, k.icon(), k.name(), INK, true, 0) { self.pick(k, g) }
            }
        }
        // Tabs of the apps
        let x = side.x + side.w + 10.0;
        let w = r.x + r.w - x;
        ui.line(vec2(x - 5.0, r.y + 27.0), vec2(x - 5.0, r.y + r.h), 1.0, fade(TEAL, 0.25));
        let tabs = [(App::Home, if ship { "Systems" } else { "Pilot" }, 0)].into_iter().chain(Gear::apps(g).map(|a| (a.0, a.2, a.3)));
        for (i, (app, name, badge)) in tabs.enumerate() {
            let t = Rect::new(x + i as f32 * w / 5.0, r.y + 26.0, w / 5.0 - 4.0, 24.0);
            let on = std::mem::discriminant(&self.group()) == std::mem::discriminant(&app);
            ui.round(t, 7.0, fade(if on { AMBER } else { TEAL }, if on { 0.28 } else { 0.10 }));
            ui.text(name, t.x + t.w * 0.5, t.y + 12.0, 11.5, INK, Align::Center);
            if badge > 0 {
                ui.disc(vec2(t.x + t.w - 5.0, t.y + 4.0), 6.5, ALERT);
                ui.text(&badge.min(99).to_string(), t.x + t.w - 5.0, t.y + 4.0, 9.0, BLACK, Align::Center);
            }
            if ui.tapped(t) { self.go(app) }
        }
        let pane = Rect::new(x, r.y + 57.0, w, r.h - 57.0);
        if self.app == App::Home {
            if ship { self.systems(ui, g, pane) } else { self.pilot(ui, g, pane) }
        } else {
            let deep = matches!(self.app, App::Mail(_) | App::Thread(_) | App::Card(_) | App::Play);
            if deep { self.head(ui, g, Rect::new(pane.x, pane.y, pane.w, 20.0)) }
            let skip = if deep { 24.0 } else { 0.0 };
            self.app(ui, g, Rect::new(pane.x, pane.y + skip, pane.w, pane.h - skip), dt);
        }
        self.done(out)
    }
    /// The tab to which an app belongs.
    fn group(&self) -> App {
        match self.app { App::Mail(_) => App::Inbox, App::Thread(_) | App::Card(_) => App::Chats, App::Play => App::Games, a => a }
    }

    /// The ship at a glance, and the distribution of power.
    fn systems(&self, ui: &mut Ui, g: &mut Game, r: Rect) {
        let half = r.w * 0.5;
        ui.text("Power distribution", r.x + 2.0, r.y + 9.0, 12.0, DIM, Align::Left);
        for (i, name) in ["Shield", "Engine", "Guns"].into_iter().enumerate() {
            let c = Rect::new(r.x + i as f32 * (half - 10.0) / 3.0, r.y + 20.0, (half - 10.0) / 3.0 - 6.0, 116.0);
            let tone = [TEAL, INK, AMBER][i];
            ui.round(c, 8.0, fade(tone, 0.07));
            for p in 0..4 {
                let on = p < g.me().pips[i];
                ui.round(Rect::new(c.x + 8.0, c.y + 74.0 - p as f32 * 21.0, c.w - 16.0, 16.0), 4.0, fade(tone, if on { 0.85 } else { 0.13 }));
            }
            ui.text(name, c.x + c.w * 0.5, c.y + 104.0, 11.0, INK, Align::Center);
            if ui.tapped(c) { g.ships[0].shift_power(i) }
        }
        ui.text("Tap a column to give it more", r.x + 2.0, r.y + 150.0, 10.0, fade(DIM, 0.8), Align::Left);
        let (me, s) = (g.me(), g.me().spec());
        let rows = [
            ("Hull", me.hull / s.hull, format!("{:.0}%", me.hull / s.hull * 100.0), INK),
            ("Shield", me.shield / s.shield.max(1.0), format!("{:.0}%", me.shield / s.shield.max(1.0) * 100.0), TEAL),
            ("Fuel", g.fuel / s.fuel, format!("{:.1} of {:.0} t", g.fuel, s.fuel), AMBER),
            ("Heat", me.heat / 100.0, format!("{:.0}%", me.heat), Color::new(1.0, 0.52, 0.34, 1.0)),
            ("Hold", g.cargo_used() as f32 / s.cargo.max(1) as f32, format!("{} of {} t", g.cargo_used(), s.cargo), DIM),
            ("Reactor", s.power.0 / s.power.1.max(1.0), format!("{:.0} of {:.0}", s.power.0, s.power.1), if s.power.0 > s.power.1 { ALERT } else { TEAL }),
        ];
        let x = r.x + half + 4.0;
        for (i, (name, k, t, c)) in rows.iter().enumerate() {
            let y = r.y + 9.0 + i as f32 * 25.0;
            ui.text(name, x, y, 11.5, INK, Align::Left);
            ui.text(t, r.x + r.w, y, 11.0, DIM, Align::Right);
            ui.bar(Rect::new(x, y + 9.0, half - 4.0, 4.0), *k, *c);
        }
        // What is on the screens around the pilot
        let mut y = r.y + 172.0;
        ui.line(vec2(r.x, y - 8.0), vec2(r.x + r.w, y - 8.0), 1.0, fade(TEAL, 0.2));
        let goal = match g.target {
            Some(Target::Body(i)) => format!("{}, {}", g.sys.bodies[i].name, distance((g.sys.bodies[i].pos.distance(me.pos) - g.sys.bodies[i].radius).max(0.0))),
            Some(Target::Ship(id)) => g.ships.iter().find(|s| s.id == id).map_or("lost".into(), |s| s.name.clone()),
            None => "none".into(),
        };
        let mut rows = vec![("Target", goal), ("Course", g.course.map_or("none".into(), |i| format!("{}, {} jumps", g.galaxy.stars[i].name, g.path.len().max(1))))];
        if let Some(m) = &g.roaming { rows.push(("Free flight", format!("{} flown, {} signals", distance(m.flown), m.signals.len()))) }
        for p in g.life.missions.iter().take(3) { rows.push(("Mission", p.status())) }
        for (name, t) in rows {
            ui.text(name, r.x + 2.0, y, 11.0, AMBER, Align::Left);
            ui.text(&short(ui, &t, r.w - 84.0, 11.5), r.x + 82.0, y, 11.5, INK, Align::Left);
            y += 18.0;
        }
        self.trail(ui, g, Rect::new(r.x, y + 2.0, r.w, r.y + r.h - y - 2.0));
    }
    /// Life at a glance, on the tablet.
    fn pilot(&self, ui: &mut Ui, g: &mut Game, r: Rect) {
        let me = g.life.crew.commander.clone();
        face(ui, &me, Rect::new(r.x, r.y + 2.0, 82.0, 82.0), false);
        ui.text(&g.life.commander(), r.x + 94.0, r.y + 12.0, 15.0, INK, Align::Left);
        let place = g.dock_station().map_or(g.sys.bodies[g.nearest_world().0].name.clone(), |b| b.name.clone());
        ui.text(&format!("{place}, {}", g.galaxy.stars[g.here].name), r.x + 94.0, r.y + 30.0, 11.5, DIM, Align::Left);
        ui.text(&format!("{} cr", thousands(g.credits)), r.x + 94.0, r.y + 47.0, 12.5, AMBER, Align::Left);
        let known = g.book.friends.iter().filter(|f| f.known).count();
        let here = g.book.friends.iter().filter(|f| f.known && !matches!(g.presence_of(f), Presence::Away(_))).count();
        ui.text(&format!("{known} contacts, {here} online. {} jumps, {} landings", g.jumps, g.life.landings), r.x + 94.0, r.y + 64.0, 11.0, DIM, Align::Left);
        let h = g.deck.as_ref().map(|d| d.health).or(g.land.as_ref().map(|l| l.health.clamp(0.0, 1.0))).unwrap_or(1.0);
        ui.bar(Rect::new(r.x + 94.0, r.y + 76.0, r.w - 100.0, 4.0), h, if h < 0.4 { ALERT } else { TEAL });
        let mut y = r.y + 104.0;
        for p in g.life.missions.iter().take(4) {
            ui.text("Mission", r.x + 2.0, y, 11.0, AMBER, Align::Left);
            ui.text(&short(ui, &p.status(), r.w - 64.0, 11.5), r.x + 62.0, y, 11.5, INK, Align::Left);
            y += 18.0;
        }
        self.trail(ui, g, Rect::new(r.x, y, r.w, r.y + r.h - y));
    }
    /// The last entries of the journal, as many as fit.
    fn trail(&self, ui: &Ui, g: &Game, r: Rect) {
        let n = (r.h / 16.0) as usize;
        if n < 2 {
            return;
        }
        ui.text("Journal", r.x + 2.0, r.y + 8.0, 11.0, DIM, Align::Left);
        for (i, t) in g.life.journal.iter().rev().take(n - 1).enumerate() {
            ui.text(&short(ui, t, r.w - 6.0, 11.0), r.x + 2.0, r.y + 24.0 + i as f32 * 16.0, 11.0, fade(INK, 0.75), Align::Left);
        }
    }

    // --- Apps ---

    fn app(&mut self, ui: &mut Ui, g: &mut Game, r: Rect, dt: f32) {
        match self.app {
            App::Home => {}
            App::Inbox => self.inbox(ui, g, r),
            App::Mail(i) => self.mail(ui, g, r, i),
            App::Chats => self.people(ui, g, r, false),
            App::Thread(s) => self.thread(ui, g, r, s),
            App::Card(s) => self.contact(ui, g, r, s),
            App::Calls => if g.book.call.is_some() { self.call(ui, g, r) } else { self.people(ui, g, r, true) },
            App::Games => self.games(ui, r),
            App::Play => self.play(ui, r, dt),
        }
    }
    /// The rows of a list that are in view, with their places.
    fn rows(&mut self, ui: &Ui, r: Rect, n: usize, h: f32) -> Vec<(usize, Rect)> {
        let most = (n as f32 * h - r.h).max(0.0);
        self.scroll = self.scroll.clamp(0.0, most);
        if most > 0.0 {
            // A bar at the edge shows the place in the list
            let k = r.h / (n as f32 * h);
            ui.fill(Rect::new(r.x + r.w - 2.0, r.y + (r.h - r.h * k) * self.scroll / most, 2.0, r.h * k), fade(TEAL, 0.5));
        }
        (0..n).map(|i| (i, Rect::new(r.x, r.y + i as f32 * h - self.scroll, r.w - 5.0, h - 4.0))).filter(|(_, b)| b.y > r.y - h * 0.3 && b.y + b.h < r.y + r.h + h * 0.3).map(|(i, b)| (i, b)).filter(|(_, b)| b.y >= r.y - 1.0 && b.y + b.h <= r.y + r.h + 1.0).collect()
    }
    fn empty(ui: &Ui, r: Rect, icon: &str, t: &str) {
        ui.icon(icon, vec2(r.x + r.w * 0.5, r.y + r.h * 0.28), 34.0, fade(TEAL, 0.5));
        ui.wrap(t, r.x + 8.0, r.y + r.h * 0.28 + 38.0, r.w - 16.0, 11.5, DIM);
    }
    fn small(&self) -> bool {
        self.kind == Kind::Watch
    }

    fn inbox(&mut self, ui: &mut Ui, g: &mut Game, r: Rect) {
        let n = g.book.mail.len();
        if n == 0 {
            return Gear::empty(ui, r, "mission", "No letters yet. Ports, the news service and your contacts will write to you.");
        }
        for (i, b) in self.rows(ui, r, n, 38.0) {
            let k = n - 1 - i;
            let m = &g.book.mail[k];
            ui.round(b, 7.0, fade(TEAL, if m.read { 0.05 } else { 0.14 }));
            if !m.read { ui.disc(vec2(b.x + 7.0, b.y + 11.0), 2.8, AMBER) }
            let when = ago(g.time - m.at);
            let w = ui.width(&when, 9.5);
            ui.text(&short(ui, &m.from, b.w - w - 26.0, 11.5), b.x + 14.0, b.y + 11.0, 11.5, if m.sort == Sort::Favour { AMBER } else { INK }, Align::Left);
            ui.text(&when, b.x + b.w - 5.0, b.y + 11.0, 9.5, DIM, Align::Right);
            ui.text(&short(ui, &m.title, b.w - 20.0, 11.0), b.x + 14.0, b.y + 25.0, 11.0, DIM, Align::Left);
            if ui.tapped(b) { self.go(App::Mail(k)) }
        }
    }
    fn mail(&mut self, ui: &mut Ui, g: &mut Game, r: Rect, i: usize) {
        let Some(m) = g.book.mail.get_mut(i) else { return self.go(App::Inbox) };
        m.read = true;
        let m = m.clone();
        ui.text(&short(ui, &m.from, r.w - 8.0, 13.0), r.x + 2.0, r.y + 8.0, 13.0, INK, Align::Left);
        ui.text(&format!("{}, {}", m.sort.name(), ago(g.time - m.at)), r.x + 2.0, r.y + 23.0, 10.0, DIM, Align::Left);
        let y = ui.wrap(&m.title, r.x + 2.0, r.y + 41.0, r.w - 8.0, 12.5, AMBER);
        ui.wrap(&m.text, r.x + 2.0, y + 5.0, r.w - 8.0, if self.small() { 11.0 } else { 12.0 }, INK);
        let Some(who) = m.who.filter(|w| g.book.find(*w).is_some()) else { return };
        let b = |i: usize, n: usize| Rect::new(r.x + i as f32 * r.w / n as f32, r.y + r.h - 30.0, r.w / n as f32 - 5.0, 28.0);
        let wish = g.book.find(who).and_then(|f| f.favour).filter(|w| m.sort == Sort::Favour && w.until > g.time);
        let n = 2 + wish.is_some() as usize;
        if ui.button(b(0, n), "Write", false, true) { self.go(App::Thread(who)) }
        if ui.button(b(1, n), "Call", false, true) {
            g.dial(who);
            self.go(App::Calls);
        }
        if let Some(w) = wish {
            let ready = g.can_hand_over(who);
            if ui.button(b(2, n), if ready { "Hand over" } else if w.taken { "Accepted" } else { "Accept" }, true, ready || !w.taken) {
                if ready { g.hand_over(who) } else if let Some(x) = g.book.find_mut(who).and_then(|f| f.favour.as_mut()) {
                    x.taken = true;
                    g.say("You promised to bring it");
                }
            }
        }
    }

    /// Everybody whose address the pilot has.
    fn people(&mut self, ui: &mut Ui, g: &mut Game, r: Rect, calls: bool) {
        let list = g.book.listed();
        if list.is_empty() {
            return Gear::empty(ui, r, "crew", "No contacts yet. Talk to people at stations and in towns and ask for their address.");
        }
        for (i, b) in self.rows(ui, r, list.len(), 44.0) {
            let f = g.book.friends[list[i]].clone();
            let (p, there) = (f.who(), g.presence_of(&f));
            ui.round(b, 8.0, fade(TEAL, if f.unread > 0 { 0.15 } else { 0.06 }));
            face(ui, &p, Rect::new(b.x + 3.0, b.y + 3.0, 34.0, 34.0), false);
            let tone = match there { Presence::Away(_) => DIM, _ => Color::new(0.4, 0.95, 0.5, 1.0) };
            ui.disc(vec2(b.x + 36.0, b.y + 35.0), 3.6, BLACK);
            ui.disc(vec2(b.x + 36.0, b.y + 35.0), 2.7, tone);
            let room = b.w - 48.0 - if calls { 44.0 } else { 0.0 };
            ui.text(&short(ui, &p.name, room, 12.0), b.x + 44.0, b.y + 12.0, 12.0, INK, Align::Left);
            let below = if calls { status_in(ui, g, there, r.w - 60.0, 10.0) } else { match f.chat.last() { Some(l) => format!("{}{}", if l.mine { "You: " } else { "" }, l.text), None => status(g, there) } };
            ui.text(&short(ui, &below, room - if f.unread > 0 { 16.0 } else { 0.0 }, 10.5), b.x + 44.0, b.y + 28.0, 10.5, DIM, Align::Left);
            if f.unread > 0 && !calls {
                ui.disc(vec2(b.x + b.w - 11.0, b.y + 20.0), 7.0, ALERT);
                ui.text(&f.unread.min(99).to_string(), b.x + b.w - 11.0, b.y + 20.0, 9.5, BLACK, Align::Center);
            }
            if calls {
                let c = Rect::new(b.x + b.w - 40.0, b.y + 5.0, 34.0, 30.0);
                ui.round(c, 10.0, fade(Color::new(0.4, 0.95, 0.5, 1.0), 0.26));
                ui.icon("comms", vec2(c.x + 17.0, c.y + 15.0), 17.0, INK);
            }
            if ui.tapped(b) {
                if calls { g.dial(f.seed) } else { self.go(App::Thread(f.seed)) }
            }
        }
    }

    fn thread(&mut self, ui: &mut Ui, g: &mut Game, r: Rect, who: u64) {
        let Some(f) = g.book.find_mut(who) else { return self.go(App::Chats) };
        f.unread = 0;
        let f = f.clone();
        let (p, there) = (f.who(), g.presence_of(&f));
        let head = Rect::new(r.x, r.y, r.w - 44.0, 30.0);
        face(ui, &p, Rect::new(r.x + 1.0, r.y, 28.0, 28.0), false);
        ui.text(&short(ui, &p.name, r.w - 80.0, 12.0), r.x + 35.0, r.y + 8.0, 12.0, INK, Align::Left);
        let word = if f.typing(g.time) { "writes...".into() } else { status_in(ui, g, there, r.w - 80.0, 10.0) };
        ui.text(&short(ui, &word, r.w - 80.0, 10.0), r.x + 35.0, r.y + 22.0, 10.0, if matches!(there, Presence::Away(_)) { DIM } else { Color::new(0.4, 0.95, 0.5, 1.0) }, Align::Left);
        if ui.tapped(head) { self.go(App::Card(who)) }
        if ui.button(Rect::new(r.x + r.w - 42.0, r.y + 2.0, 40.0, 24.0), "Call", true, true) {
            g.dial(who);
            self.go(App::Calls);
        }
        // Things to say: two or four in a row
        let cols = if r.w > 260.0 { 4 } else { 2 };
        let high = if self.small() { 19.0 } else { 24.0 };
        let deep = (Say::ALL.len().div_ceil(cols)) as f32 * high;
        let base = r.y + r.h - deep;
        for (i, s) in Say::ALL.into_iter().enumerate() {
            let b = Rect::new(r.x + (i % cols) as f32 * r.w / cols as f32, base + (i / cols) as f32 * high, r.w / cols as f32 - 4.0, high - 3.0);
            if ui.button(b, s.name(), false, true) { g.send_note(who, s) }
        }
        // The hand-over is worth more than words
        let mut floor = base - 4.0;
        if g.can_hand_over(who) {
            if let Some(w) = f.favour {
                floor -= 26.0;
                if ui.button(Rect::new(r.x, floor + 2.0, r.w - 4.0, 23.0), &format!("Hand over {} t {}, +{} cr", w.units, GOODS[w.good].name.to_lowercase(), w.pay), true, true) { g.hand_over(who) }
            }
        }
        // Bubbles from the bottom up
        let size = if self.small() { 10.5 } else { 11.5 };
        let wide = r.w * 0.80;
        let top = r.y + 34.0;
        let mut y = floor + self.scroll.min(0.0).abs();
        let mut hidden = 0;
        // Scrolling up shows what was said earlier
        let back = ((-self.scroll) / 30.0).max(0.0) as usize;
        self.scroll = self.scroll.clamp(-(f.chat.len().saturating_sub(1) as f32) * 30.0, 0.0);
        y = y.min(floor);
        for l in f.chat.iter().rev() {
            if hidden < back.min(f.chat.len().saturating_sub(1)) {
                hidden += 1;
                continue;
            }
            let n = lines(ui, &l.text, wide - 14.0, size);
            let h = n as f32 * size * 1.25 + 17.0;
            y -= h + 3.0;
            if y < top {
                break;
            }
            let w = if n == 1 { (ui.width(&l.text, size) + 14.0).max(62.0) } else { wide };
            let x = if l.mine { r.x + r.w - w - 5.0 } else { r.x };
            ui.round(Rect::new(x, y, w, h), 8.0, if l.mine { fade(TEAL, 0.24) } else { Color::new(0.16, 0.20, 0.25, 0.95) });
            ui.wrap(&l.text, x + 7.0, y + 9.0, wide - 14.0, size, INK);
            let mark = if l.mine { ["sent", "delivered", "read"][l.state.min(2) as usize].to_string() } else { ago(g.time - l.at) };
            ui.text(&mark, x + w - 6.0, y + h - 6.0, 8.5, DIM, Align::Right);
        }
        if f.chat.is_empty() { ui.wrap("Nothing written yet. Choose something below.", r.x + 2.0, top + 14.0, r.w - 8.0, 11.0, DIM); }
    }

    fn contact(&mut self, ui: &mut Ui, g: &mut Game, r: Rect, who: u64) {
        let Some(f) = g.book.find(who).cloned() else { return self.go(App::Chats) };
        let (p, m, there) = (f.who(), f.mind(), g.presence_of(&f));
        let side = if self.small() { 46.0 } else { 70.0 };
        face(ui, &p, Rect::new(r.x, r.y, side, side), false);
        let x = r.x + side + 8.0;
        let w = r.x + r.w - x;
        ui.text(&p.name, x, r.y + 8.0, fit(ui, &p.name, 13.0, w), INK, Align::Left);
        ui.text(&format!("{}, {}", p.faction.people(), p.role.name().to_lowercase()), x, r.y + 23.0, fit(ui, &format!("{}, {}", p.faction.people(), p.role.name().to_lowercase()), 10.5, w), color(p.faction.color()), Align::Left);
        ui.text(&status_in(ui, g, there, w, 10.5), x, r.y + 37.0, 10.5, DIM, Align::Left);
        // How close they are, from enemy to friend
        let y = r.y + side + 12.0;
        ui.text(f.tie(), r.x, y, 12.0, if f.bond < -9 { ALERT } else { AMBER }, Align::Left);
        let b = Rect::new(r.x + 100.0, y - 2.5, r.w - 106.0, 5.0);
        ui.fill(b, fade(DIM, 0.2));
        let mid = b.x + b.w * 0.5;
        let k = f.bond as f32 / 100.0 * b.w * 0.5;
        ui.fill(Rect::new(mid + k.min(0.0), b.y, k.abs(), b.h), if k < 0.0 { ALERT } else { TEAL });
        ui.fill(Rect::new(mid - 0.6, b.y - 2.0, 1.2, b.h + 4.0), INK);
        let size = if self.small() { 10.5 } else { 11.5 };
        let mut y = y + 18.0;
        for t in [g.address_of(&f), format!("Lives at {}, {}.", f.place, g.galaxy.stars[f.star].name), m.about(), format!("You met {}.", ago(g.time - f.met))] {
            y = ui.wrap(&t, r.x, y, r.w - 6.0, size, INK) + 3.0;
        }
        if let Some(w) = f.favour.filter(|w| w.until > g.time) {
            ui.wrap(&format!("Waits for {} t of {} and pays {} cr. {:.0} minutes left.", w.units, GOODS[w.good].name.to_lowercase(), w.pay, (w.until - g.time) / 60.0), r.x, y, r.w - 6.0, size, AMBER);
        }
    }

    fn call(&mut self, ui: &mut Ui, g: &mut Game, r: Rect) {
        let Some(c) = g.book.call.clone() else { return };
        let Some(f) = g.book.find(c.who).cloned() else { return };
        let p = f.who();
        let wide = r.w > 260.0;
        let side = if wide { 120.0 } else if self.small() { 56.0 } else { 104.0 };
        let at = if wide { vec2(r.x + 6.0, r.y + 6.0) } else { vec2(r.x + (r.w - side) * 0.5, r.y + 2.0) };
        let speaks = c.state == State::Talking && c.age < 1.2 + c.words.len() as f32 * 0.05;
        if c.state == State::Ringing {
            for i in 0..3 {
                let k = (get_time() as f32 * 0.7 + i as f32 / 3.0).fract();
                ui.arc(at + Vec2::splat(side * 0.5), side * (0.56 + k * if wide { 0.10 } else { 0.24 }), 1.6, 0.0, std::f32::consts::TAU, fade(TEAL, 0.7 * (1.0 - k)));
            }
        }
        face(ui, &p, Rect::new(at.x, at.y, side, side), speaks);
        let word = match c.state {
            State::Ringing => if c.incoming { "is calling".into() } else { "Ringing...".into() },
            State::Talking => format!("{:.0}:{:02.0}", (c.time / 60.0).floor(), (c.time % 60.0).floor()),
            State::Over => "Call over".to_string(),
        };
        let (x, mut y, w) = if wide { (r.x + side + 20.0, r.y + 16.0, r.w - side - 26.0) } else { (r.x + 2.0, at.y + side + 11.0, r.w - 6.0) };
        ui.text(&p.name, x, y, fit(ui, &p.name, if wide { 16.0 } else { 13.0 }, w - 50.0), INK, Align::Left);
        ui.text(&word, x + w, y, 10.5, if c.state == State::Talking { Color::new(0.4, 0.95, 0.5, 1.0) } else { DIM }, Align::Right);
        y += if wide { 24.0 } else { 16.0 };
        if !c.words.is_empty() { ui.wrap(&c.words, x, y, w, if self.small() { 10.0 } else { 11.5 }, if c.state == State::Over { DIM } else { INK }); }
        let foot = r.y + r.h;
        match c.state {
            State::Ringing if c.incoming => {
                if ui.button(Rect::new(r.x, foot - 32.0, r.w * 0.5 - 4.0, 30.0), "Accept", true, true) { g.take_call() }
                if ui.button(Rect::new(r.x + r.w * 0.5, foot - 32.0, r.w * 0.5 - 4.0, 30.0), "Decline", false, true) { g.end_talk() }
            }
            State::Talking => {
                let cols = if wide { 4 } else { 2 };
                let high = if self.small() { 18.0 } else { 25.0 };
                let rows = Say::ALL.len().div_ceil(cols) as f32;
                for (i, s) in Say::ALL.into_iter().enumerate() {
                    let b = Rect::new(r.x + (i % cols) as f32 * r.w / cols as f32, foot - 27.0 - rows * high + (i / cols) as f32 * high, r.w / cols as f32 - 4.0, high - 3.0);
                    if ui.button(b, s.name(), false, true) { g.call_say(s) }
                }
                self.hang(ui, g, Rect::new(r.x, foot - 25.0, r.w - 4.0, 24.0), "Hang up");
            }
            _ => self.hang(ui, g, Rect::new(r.x, foot - 30.0, r.w - 4.0, 28.0), if c.state == State::Over { "Close" } else { "Hang up" }),
        }
    }
    fn hang(&self, ui: &mut Ui, g: &mut Game, r: Rect, word: &str) {
        ui.round(r, 9.0, fade(ALERT, 0.38));
        ui.text(word, r.x + r.w * 0.5, r.y + r.h * 0.5, 12.5, INK, Align::Center);
        if ui.tapped(r) { g.end_talk() }
    }

    // --- Games ---

    fn games(&mut self, ui: &mut Ui, r: Rect) {
        let list: Vec<Toy> = Toy::ALL.into_iter().filter(|t| !t.needs_computer() || self.kind == Kind::Computer).collect();
        let high = if self.small() { 40.0 } else { 46.0 };
        for (i, b) in self.rows(ui, r, list.len(), high) {
            let t = list[i];
            ui.round(b, 9.0, fade(AMBER, 0.09));
            ui.icon(t.key(), vec2(b.x + 20.0, b.y + b.h * 0.5), 26.0, INK);
            ui.text(t.name(), b.x + 40.0, b.y + 13.0, 13.0, INK, Align::Left);
            let best = format!("Best {}", self.best[t as usize]);
            if b.w > 280.0 {
                ui.text(&best, b.x + b.w - 8.0, b.y + 13.0, 11.0, AMBER, Align::Right);
                ui.text(&short(ui, t.about(), b.w - 50.0, 10.5), b.x + 40.0, b.y + 29.0, 10.5, DIM, Align::Left);
            } else {
                ui.text(&best, b.x + 40.0, b.y + 28.0, 11.0, AMBER, Align::Left);
            }
            if ui.tapped(b) { self.begin(t) }
        }
    }
    /// One of the machines of an arcade: a large screen that shows a game at once.
    pub fn arcade(&mut self, g: &Game) {
        let hand = self.hand;
        self.pick(Kind::Tablet, g);
        (self.hand, self.start) = (hand, WAKE);
        self.begin(Toy::ALL[(self.seed >> 9) as usize % 4]);
    }
    pub fn begin(&mut self, t: Toy) {
        self.seed = Rng(self.seed).next();
        self.toy = Some(Arcade::new(t, self.seed));
        self.go(App::Play);
    }
    fn play(&mut self, ui: &mut Ui, r: Rect, dt: f32) {
        let Some(mut a) = self.toy.take() else { return self.go(App::Games) };
        let best = self.best[a.kind as usize];
        let wide = r.w > r.h * 1.25;
        // The field is square; score and rules stand beside or below it
        let side = if wide { r.h } else { r.w.min(r.h - 16.0) };
        let field = Rect::new(if wide { r.x } else { r.x + (r.w - side) * 0.5 }, if wide { r.y } else { r.y + 16.0 }, side, side);
        let at = |p: Vec2| (p - field.point()) / side;
        let key = |k: &[KeyCode]| k.iter().any(|k| is_key_down(*k));
        let mut hand = Hand { swipe: self.swipe, at: self.touch.map(|t| at(t.at).clamp(Vec2::ZERO, Vec2::splat(0.999))), tap: self.tap.map(at) };
        for (k, d) in [(KeyCode::Left, vec2(-1.0, 0.0)), (KeyCode::Right, vec2(1.0, 0.0)), (KeyCode::Up, vec2(0.0, -1.0)), (KeyCode::Down, vec2(0.0, 1.0))] {
            if is_key_pressed(k) { hand.swipe = Some(d) }
        }
        let (left, right) = (key(&[KeyCode::Left]), key(&[KeyCode::Right]));
        match &a.play {
            Play::Breaker { x, .. } | Play::Swarm { x, .. } if left || right => hand.at = Some(vec2(((x + if left { -30.0 } else { 30.0 }) / 100.0).clamp(0.0, 0.999), 0.5)),
            Play::Touchdown { .. } if left || right || key(&[KeyCode::Up]) => hand.at = Some(vec2(if left { 0.1 } else if right { 0.9 } else { 0.5 }, 0.5)),
            _ => {}
        }
        let was = a.over;
        a.step(&hand, dt.min(0.05));
        if a.over && !was && a.score > best {
            self.best[a.kind as usize] = a.score;
            self.store();
        }
        ui.fill(field, Color::new(0.03, 0.06, 0.09, 1.0));
        paint(ui, &a, field);
        ui.frame(field, fade(TEAL, 0.35));
        if wide {
            let x = field.x + side + 12.0;
            let w = r.x + r.w - x;
            ui.text(&a.score.to_string(), x, r.y + 12.0, 24.0, INK, Align::Left);
            ui.text(&format!("Best {}   Level {}", best.max(a.score), a.level), x, r.y + 34.0, fit(ui, "Best 99999   Level 99", 11.5, w), AMBER, Align::Left);
            ui.wrap(a.kind.about(), x, r.y + 56.0, w, 11.0, DIM);
        } else {
            ui.text(&a.score.to_string(), r.x + 2.0, r.y + 6.0, 14.0, INK, Align::Left);
            ui.text(&format!("Best {}", best.max(a.score)), r.x + r.w - 4.0, r.y + 6.0, 11.0, AMBER, Align::Right);
            if r.h - side > 70.0 { ui.wrap(a.kind.about(), r.x + 2.0, field.y + side + 14.0, r.w - 6.0, 11.0, DIM); }
        }
        if a.over {
            ui.fill(field, Color::new(0.0, 0.01, 0.02, 0.72));
            let c = vec2(field.x + side * 0.5, field.y + side * 0.5);
            ui.text("Game over", c.x, c.y - 26.0, 18.0, INK, Align::Center);
            ui.text(&if a.score > best { format!("New record: {}", a.score) } else { format!("{} points", a.score) }, c.x, c.y - 5.0, 12.5, AMBER, Align::Center);
            if ui.button(Rect::new(c.x - 48.0, c.y + 14.0, 96.0, 30.0), "Again", true, a.age > 0.0) { return self.begin(a.kind) }
        }
        self.toy = Some(a);
    }
}

/// `status` in a narrow place: the dot and the colour already say that somebody is offline.
fn status_in(ui: &Ui, g: &Game, p: Presence, w: f32, size: f32) -> String {
    let long = status(g, p);
    match p {
        Presence::Away(t) if ui.width(&long, size) > w => short(ui, &format!("Seen {}", ago(g.time - t)), w, size),
        _ => short(ui, &long, w, size),
    }
}
/// "Online", "Nearby", "Offline, last seen 12 min ago".
fn status(g: &Game, p: Presence) -> String {
    match p {
        Presence::Nearby => "Nearby".into(),
        Presence::Online => "Online".into(),
        Presence::Away(t) => format!("Offline, last seen {}", ago(g.time - t)),
    }
}

/// The picture of a game.
fn paint(ui: &Ui, a: &Arcade, f: Rect) {
    let k = f.w / FIELD.x;
    let at = |p: Vec2| f.point() + p * k;
    let hue = |i: usize| [Color::new(0.38, 0.62, 0.95, 1.0), TEAL, Color::new(0.45, 0.90, 0.45, 1.0), Color::new(0.95, 0.88, 0.40, 1.0), AMBER, Color::new(1.0, 0.52, 0.30, 1.0), ALERT, Color::new(0.95, 0.42, 0.75, 1.0), Color::new(0.68, 0.48, 0.98, 1.0)][i % 9];
    match &a.play {
        Play::Merge { cells, fresh } => {
            let s = f.w / 4.0;
            for (i, c) in cells.iter().enumerate() {
                let new = *fresh == Some(i) && a.age < 0.12;
                let p = if new { 3.0 + (1.0 - a.age / 0.12) * s * 0.4 } else { 3.0 };
                let b = Rect::new(f.x + (i % 4) as f32 * s + p, f.y + (i / 4) as f32 * s + p, s - 2.0 * p, s - 2.0 * p);
                ui.round(b, s * 0.14, if *c == 0 { fade(DIM, 0.08) } else { fade(hue(*c as usize - 1), 0.34) });
                if *c > 0 && !new {
                    let m = b.point() + b.size() * 0.5;
                    ui.text(ELEMENTS.get(*c as usize).unwrap_or(&"?"), m.x, m.y - s * 0.05, s * 0.40, INK, Align::Center);
                    ui.text(&(1u32 << *c).to_string(), m.x, m.y + s * 0.29, s * 0.17, fade(INK, 0.6), Align::Center);
                }
            }
        }
        Play::Tether { body, food, way, .. } => {
            let s = f.w / GRID as f32;
            let mid = |c: (i32, i32)| f.point() + vec2(c.0 as f32 + 0.5, c.1 as f32 + 0.5) * s;
            for i in 1..GRID { for j in 1..GRID { ui.disc(f.point() + vec2(i as f32, j as f32) * s, 0.6, fade(DIM, 0.35)) } }
            for (i, w) in body.windows(2).enumerate() { ui.line(mid(w[0]), mid(w[1]), 1.6, fade(AMBER, 0.8 - 0.4 * i as f32 / body.len() as f32)) }
            for (i, c) in body.iter().enumerate().skip(1) {
                let q = mid(*c);
                ui.round(Rect::new(q.x - s * 0.33, q.y - s * 0.33, s * 0.66, s * 0.66), 2.0, hue(i));
            }
            let (h, d) = (mid(body[0]), vec2(way.0 as f32, way.1 as f32));
            ui.triangle(h + d * s * 0.62, h - d * s * 0.42 + d.perp() * s * 0.46, h - d * s * 0.42 - d.perp() * s * 0.46, INK);
            let q = mid(*food);
            ui.icon("cargo", q, s * (1.25 + 0.15 * (get_time() * 5.0).sin() as f32), AMBER);
        }
        Play::Breaker { x, ball, rocks, lives, .. } => {
            for r in rocks {
                let c = at(r.pos);
                ui.plate(Rect::new(c.x - 5.6 * k, c.y - 2.8 * k, 11.2 * k, 5.6 * k), 1.6 * k, fade(hue((r.pos.y / 7.0) as usize), if r.hits > 1 { 0.95 } else { 0.55 }));
            }
            ui.round(Rect::new(at(vec2(x - 9.0, 0.0)).x, at(vec2(0.0, 90.5)).y, 18.0 * k, 2.6 * k), 1.3 * k, INK);
            ui.disc(at(*ball), 1.6 * k, AMBER);
            for i in 0..*lives { ui.disc(at(vec2(3.0 + i as f32 * 4.0, 97.5)), 1.1 * k, AMBER) }
        }
        Play::Circuit { on, .. } => {
            let s = f.w / 5.0;
            for (i, lit) in on.iter().enumerate() {
                let c = f.point() + vec2((i % 5) as f32 + 0.5, (i / 5) as f32 + 0.5) * s;
                if i % 5 < 4 { ui.line(c, c + vec2(s, 0.0), 1.0, fade(TEAL, 0.25)) }
                if i < 20 { ui.line(c, c + vec2(0.0, s), 1.0, fade(TEAL, 0.25)) }
                ui.disc(c, s * 0.38, Color::new(0.05, 0.09, 0.12, 1.0));
                if *lit { ui.disc(c, s * 0.42, fade(AMBER, 0.25)) }
                ui.disc(c, s * 0.30, if *lit { AMBER } else { fade(TEAL, 0.16) });
                ui.circle(c, s * 0.38, 1.2, fade(if *lit { AMBER } else { TEAL }, 0.7));
            }
        }
        Play::Touchdown { pos, vel, turn, fuel, pad, ground, thrust, wait } => {
            for i in 0..18 { ui.disc(at(vec2((i * 37 % 100) as f32, (i * 23 % 60) as f32)), 0.7, fade(INK, 0.5)) }
            for (i, w) in ground.windows(2).enumerate() {
                let (a, b) = (at(vec2(i as f32 * 2.5, w[0])), at(vec2(i as f32 * 2.5 + 2.5, w[1])));
                let y = f.y + f.h;
                let rock = Color::new(0.24, 0.27, 0.30, 1.0);
                ui.triangle(a, b, vec2(b.x, y), rock);
                ui.triangle(a, vec2(b.x, y), vec2(a.x, y), rock);
                ui.line(a, b, 1.4, DIM);
            }
            let y = ground[((pad / 2.5) as usize).min(40)];
            ui.line(at(vec2(pad - 4.2, y)), at(vec2(pad + 4.2, y)), 3.0, if get_time() % 0.8 < 0.4 { AMBER } else { TEAL });
            let c = at(*pos);
            let (u, n) = (Vec2::from_angle(*turn - std::f32::consts::FRAC_PI_2), Vec2::from_angle(*turn));
            if !a.over {
                let flame = |p: Vec2, l: f32| ui.triangle(p + n * 0.9 * k, p - n * 0.9 * k, p - u * l * k * (0.8 + 0.4 * (get_time() * 40.0).sin() as f32), AMBER);
                if thrust[1] { flame(c - u * 1.4 * k, 6.0) }
                if thrust[0] { flame(c + n * 2.2 * k, 2.6) }
                if thrust[2] { flame(c - n * 2.2 * k, 2.6) }
                for s in [-1.0, 1.0] { ui.line(c + n * s * 1.2 * k, c + (n * s * 2.8 - u * 2.2) * k, 1.4, INK) }
                ui.triangle(c + u * 2.6 * k, c + (n * 2.2 - u * 1.2) * k, c - (n * 2.2 + u * 1.2) * k, INK);
            } else {
                for i in 0..9 { ui.disc(c + Vec2::from_angle(i as f32 * 0.7) * (2.0 + a.age % 0.9 * 9.0) * k, 1.2 * k, fade(ALERT, 0.8)) }
            }
            ui.bar(Rect::new(f.x + 6.0, f.y + 6.0, f.w * 0.36, 4.0), fuel / 100.0, if *fuel < 25.0 { ALERT } else { AMBER });
            let good = vel.y < 7.5 && vel.x.abs() < 4.0;
            ui.text(&format!("fall {:.0}  drift {:.0}", vel.y.max(0.0) * 10.0, vel.x.abs() * 10.0), f.x + f.w - 6.0, f.y + 9.0, 10.0, if good { TEAL } else { ALERT }, Align::Right);
            if *wait > 0.0 { ui.text("The craft has landed", f.x + f.w * 0.5, f.y + f.h * 0.4, 14.0, TEAL, Align::Center) }
        }
        Play::Swarm { x, drones, shots, bombs, lives, .. } => {
            for (i, d) in drones.iter().enumerate() {
                let c = at(*d);
                let flap = (get_time() * 6.0 + i as f64).sin() as f32 * 0.8;
                let tone = hue(((d.y - 10.0) / 8.0) as usize + 5);
                ui.triangle(c + vec2(0.0, 2.6) * k, c + vec2(-3.0, -1.6 + flap) * k, c + vec2(3.0, -1.6 + flap) * k, tone);
                ui.disc(c - vec2(0.0, 0.4 * k), 1.0 * k, BLACK);
            }
            for s in shots { ui.line(at(*s), at(*s - vec2(0.0, 3.0)), 1.6, TEAL) }
            for b in bombs { ui.disc(at(*b), 1.0 * k, ALERT) }
            let c = at(vec2(*x, 92.0));
            ui.triangle(c + vec2(0.0, -3.6) * k, c + vec2(-3.6, 2.4) * k, c + vec2(3.6, 2.4) * k, INK);
            for i in 0..*lives { ui.disc(at(vec2(3.0 + i as f32 * 4.0, 97.5)), 1.1 * k, INK) }
        }
    }
}
