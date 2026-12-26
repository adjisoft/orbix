//! Screens outside of flight: title, station, ship, system map, galaxy map and test report.

use crate::art;
use crate::comms::Channel;
use crate::economy::{self, Legal, GOODS};
use crate::faces::face;
use crate::fit::{design, slots, Fit, Module, Spec};
use crate::galaxy::{self, Body, Class, Figure, Galaxy, Kind, Star, System, AU};
use crate::game::{Game, Mode, Target};
use crate::hud::body_color;
use crate::kinds::{Faction, Grade};
use crate::missions::Mission;
use crate::people::{bio, posts, Person};
use crate::perf::{ram_mb, Level, Report};
use crate::render::{ink, light, upload, Render};
use crate::rng::derive;
use crate::ui::*;
use crate::world::armoury;
use macroquad::prelude::*;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

/// Where a screen leads.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Go { Stay, Close, Galaxy, System(usize), World(usize), Plan }

#[derive(PartialEq)]
pub enum Pick { None, Play, Reset, Bench, Quality, Music, Credits }

pub fn title(ui: &mut Ui, saved: bool, auto: bool, level: Level, music: bool) -> Pick {
    ui.fill(Rect::new(0.0, 0.0, ui.w, ui.h), Color::new(0.01, 0.03, 0.05, 0.30));
    let x = ui.pad + 30.0;
    ui.text("ORBIX", x, 80.0, 92.0, INK, Align::Left);
    ui.fill(Rect::new(x + 3.0, 118.0, 230.0, 2.0), AMBER);
    ui.text("Command, trade and explore among real stars", x + 3.0, 136.0, 18.0, TEAL, Align::Left);
    let row = |i: f32| Rect::new(x, 160.0 + i * 44.0, 236.0, 37.0);
    let half = |i: f32, k: f32| Rect { x: x + k * 121.0, w: 115.0, ..row(i) };
    let mut pick = Pick::None;
    if ui.icon_button(row(0.0), "cruise", if saved { "Continue" } else { "Start" }, true, true) || is_key_pressed(KeyCode::Enter) {
        pick = Pick::Play;
    }
    let q = if auto { format!("Quality: Auto ({})", level.name()) } else { format!("Quality: {}", level.name()) };
    if ui.button(row(1.0), &q, false, true) {
        pick = Pick::Quality;
    }
    if ui.icon_button(half(2.0, 0.0), "music", if music { "Music on" } else { "Music off" }, false, true) {
        pick = Pick::Music;
    }
    if ui.button(half(2.0, 1.0), "Credits", false, true) {
        pick = Pick::Credits;
    }
    if ui.button(row(3.0), "Phone test (35 seconds)", false, true) {
        pick = Pick::Bench;
    }
    if saved && ui.button(row(4.0), "New game", false, true) {
        pick = Pick::Reset;
    }
    ui.text(&format!("{}, RAM {} MB", env!("CARGO_PKG_VERSION"), ram_mb()), ui.w - ui.pad, ui.h - 14.0, 13.0, DIM, Align::Right);
    pick
}

/// `true` when closed.
pub fn credits(ui: &mut Ui) -> bool {
    ui.fill(Rect::new(0.0, 0.0, ui.w, ui.h), Color::new(0.01, 0.03, 0.05, 0.75));
    let all = Rect::new(ui.w * 0.5 - 270.0, 14.0, 540.0, ui.h - 28.0);
    ui.panel(all);
    let x = all.x + 24.0;
    ui.text("Credits", x, 44.0, 28.0, AMBER, Align::Left);
    let mut y = 78.0;
    for (head, text) in [
        ("Stars", "HYG Database v4.1 by David Nash, licensed CC BY-SA 4.0. The list was shortened and rearranged for this game."),
        ("Constellations", "Figures, Messier objects: d3-celestial, Olaf Frohn, BSD 3-Clause."),
        ("Lettering", "Share Tech Mono by Carrois Type Design, SIL Open Font License 1.1."),
        ("Pictures", "Drawn in code with Cairo for Orbix. Map of Earth: Natural Earth, public domain."),
        ("Music", "Composed for Orbix and played by the Surge XT synthesizer."),
        ("Engine", "macroquad and miniquad by Fedor Logachev, MIT or Apache 2.0."),
    ] {
        ui.text(head, x, y, 15.0, TEAL, Align::Left);
        y = ui.wrap(text, x + 160.0, y, all.w - 190.0, 14.0, INK) + 4.0;
    }
    ui.button(Rect::new(x, ui.h - 66.0, 160.0, 38.0), "Close", true, true) || is_key_pressed(KeyCode::Escape)
}

/// A yes or no question. `Some(true)` when accepted.
pub fn confirm(ui: &mut Ui, question: &str, yes: &str) -> Option<bool> {
    ui.fill(Rect::new(0.0, 0.0, ui.w, ui.h), Color::new(0.0, 0.0, 0.0, 0.6));
    let r = Rect::new(ui.w * 0.5 - 170.0, 130.0, 340.0, 130.0);
    ui.plate(r, 10.0, Color { a: 1.0, ..BACK });
    ui.panel(r);
    ui.text(question, ui.w * 0.5, 168.0, 18.0, INK, Align::Center);
    if ui.button(Rect::new(r.x + 16.0, 208.0, 148.0, 38.0), yes, true, true) {
        return Some(true);
    }
    ui.button(Rect::new(r.x + 176.0, 208.0, 148.0, 38.0), "Cancel", false, true).then_some(false)
}

/// A list that is longer than its place on the screen.
#[derive(Default)]
pub struct List { scroll: f32, drag: Option<(u64, Vec2, f32)> }

impl List {
    /// Moves the list, and returns the place of a tap counted from its top.
    pub(crate) fn run(&mut self, ui: &Ui, area: Rect, height: f32) -> Option<Vec2> {
        let end = (height - area.h).max(0.0);
        let wheel = mouse_wheel().1;
        if wheel != 0.0 && ui.fingers.iter().all(|f| area.contains(f.pos)) {
            self.scroll -= wheel.signum() * 50.0;
        }
        let mut tap = None;
        for f in &ui.fingers {
            if f.down && area.contains(f.pos) {
                self.drag = Some((f.id, f.pos, self.scroll));
            }
            if let Some((_, from, start)) = self.drag.filter(|d| d.0 == f.id) {
                self.scroll = start + from.y - f.pos.y;
                if f.up {
                    self.drag = None;
                    if from.distance(f.pos) < 8.0 {
                        tap = Some(f.pos - vec2(area.x, area.y - start.clamp(0.0, end)));
                    }
                }
            }
        }
        self.scroll = self.scroll.clamp(0.0, end);
        if end > 0.0 {
            let k = area.h / height;
            ui.fill(Rect::new(area.x + area.w - 3.0, area.y + self.scroll * k, 3.0, area.h * k), fade(TEAL, 0.5));
        }
        tap
    }
    /// Place and visibility of a row; `None` when it lies outside. Rows fade out at the ends.
    pub(crate) fn row(&self, area: Rect, y: f32, h: f32) -> Option<(f32, f32)> {
        let y = area.y + y - self.scroll;
        let a = ((y + h * 0.4 - area.y) / (h * 0.4)).min((area.y + area.h - y) / h).clamp(0.0, 1.0);
        (a > 0.02).then_some((y, a))
    }
}

pub(crate) fn paint(c: [f32; 3]) -> Color {
    Color::new(c[0], c[1], c[2], 1.0)
}
/// Size at which a text fits into a width.
pub(crate) fn fit(ui: &Ui, t: &str, size: f32, w: f32) -> f32 {
    size * (w / ui.width(t, size)).min(1.0)
}
fn danger(d: u8) -> &'static str {
    ["safe", "low danger", "medium danger", "high danger"][d.min(3) as usize]
}
/// Tonnes, thousands or millions of tonnes.
fn tonnes(t: f32) -> String {
    if t < 100.0 { format!("{t:.1} t") } else if t < 1.0e6 { format!("{} t", thousands(t as i64)) } else { format!("{:.1} million t", t / 1.0e6) }
}
fn money(n: i64) -> String {
    if n >= 10_000_000_000 { format!("{:.1} billion cr", n as f64 / 1e9) } else if n >= 100_000_000 { format!("{} million cr", n / 1_000_000) } else { format!("{} cr", thousands(n)) }
}
/// Grade and technology in a small coloured box.
fn badge(ui: &Ui, grade: Grade, tech: &str, at: Vec2, a: f32) {
    let c = fade(paint(grade.color()), a);
    let r = Rect::new(at.x, at.y - 7.5, 40.0, 15.0);
    ui.fill(r, fade(c, 0.18));
    ui.frame(r, fade(c, 0.7));
    ui.text(&format!("{} {tech}", grade.name()), r.x + 20.0, at.y, 11.5, c, Align::Center);
}
fn stars(ui: &Ui, n: u8, of: u8, at: Vec2, c: Color) {
    for i in 0..of {
        ui.fill(Rect::new(at.x + i as f32 * 6.0, at.y - 3.0, 4.5, 6.0), fade(c, if i < n { 1.0 } else { 0.2 }));
    }
}

// --- Station ---

pub const TABS: [(&str, &str); 8] = [("market", "Market"), ("services", "Services"), ("shipyard", "Shipyard"), ("fit", "Outfitting"), ("crew", "Crew"), ("mission", "Missions"), ("news", "News"), ("weapons", "Armoury")];

#[derive(Default)]
pub struct Station {
    /// Whether it covers the rooms of the station.
    pub open: bool,
    tab: usize, list: List, other: List, chosen: usize,
    /// Worked out once per visit or trade, because they take a few milliseconds.
    seen: Option<Seen>,
}
struct Seen { at: (usize, usize, u64), credits: i64, ships: Vec<Fit>, parts: Vec<Module>, board: Vec<Mission>, people: Vec<Person>, run: Option<(usize, u32, i64, usize)>, news: Vec<String> }

impl Station {
    pub fn show(&mut self, tab: usize) {
        (self.tab, self.chosen, self.list, self.other) = (tab, 0, List::default(), List::default());
        self.seen = None;
        self.open = true;
    }

    pub fn draw(&mut self, ui: &mut Ui, g: &mut Game, r: &Render) -> Go {
        let (Some(b), Mode::Docked(at)) = (g.dock_station().cloned(), g.mode) else { return Go::Stay };
        let p = ui.pad;
        let all = Rect::new(p, 8.0, ui.w - p * 2.0, ui.h - 16.0);
        ui.plate(all, 10.0, Color { a: 0.72, ..BACK });
        ui.panel(all);
        let right = p + all.w - 12.0;
        let tone = paint(b.faction.color());
        ui.icon(["faction_human", "faction_augmented", "faction_synthetic"][b.faction as usize], vec2(p + 28.0, 36.0), 32.0, tone);
        ui.text(&b.name, p + 50.0, 26.0, 22.0, tone, Align::Left);
        let where_ = format!("{}, {}. {}. {}", g.sys.bodies[b.parent].name, g.galaxy.stars[g.here].name, b.describe(), b.faction.name());
        ui.text(&where_, p + 50.0, 46.0, fit(ui, &where_, 13.0, all.w - 420.0), DIM, Align::Left);
        ui.text(&format!("{} cr", thousands(g.credits)), right - 200.0, 26.0, 19.0, AMBER, Align::Right);
        ui.text(&format!("Hold {} of {} t", thousands((g.me().spec().cargo - g.room()) as i64), thousands(g.me().spec().cargo as i64)), right - 200.0, 46.0, 13.0, DIM, Align::Right);
        let mut go = Go::Stay;
        if ui.icon_button(Rect::new(right - 188.0, 18.0, 96.0, 32.0), "map", "Maps", false, true) {
            go = Go::Galaxy;
        }
        if ui.icon_button(Rect::new(right - 86.0, 18.0, 86.0, 32.0), "close", "Close", true, true) || is_key_pressed(KeyCode::Escape) {
            self.open = false;
        }
        let (icon, name) = TABS[self.tab.min(TABS.len() - 1)];
        ui.fill(Rect::new(p + 12.0, 61.0, all.w - 24.0, 1.0), fade(tone, 0.5));
        ui.icon(icon, vec2(p + 24.0, 75.0), 18.0, TEAL);
        ui.text(name, p + 40.0, 75.0, 15.0, INK, Align::Left);

        let day = (g.time / 600.0) as u64;
        if self.seen.as_ref().is_none_or(|s| s.at != (g.here, at, day)) {
            let star = &g.galaxy.stars[g.here];
            self.seen = Some(Seen { at: (g.here, at, day), credits: g.credits, ships: g.ships_for_sale(), parts: g.modules_for_sale(), board: g.board_here(), people: g.applicants(), run: g.best_run(), news: economy::news(&star.name, star.seed, g.time) });
        }
        let mut seen = self.seen.take();
        if let Some(s) = &mut seen {
            if s.credits != g.credits {
                (s.credits, s.run) = (g.credits, g.best_run());
            }
            let area = Rect::new(p + 12.0, 91.0, all.w - 24.0, ui.h - 107.0);
            match self.tab {
                0 => self.market(ui, g, at, s, area),
                1 => services(ui, g, area),
                2 => self.shipyard(ui, g, r, s, area),
                3 => self.outfitting(ui, g, s, area),
                4 => self.crew(ui, g, &b, s, area),
                5 => self.missions(ui, g, s, area),
                7 => armoury(ui, g, area, true),
                _ => news(ui, g, &b, s, area),
            }
        }
        self.seen = seen;
        go
    }

    fn market(&mut self, ui: &mut Ui, g: &mut Game, at: usize, s: &Seen, a: Rect) {
        let Some(m) = g.market(at) else { return };
        let x = |k: f32| a.x + a.w * k;
        for (t, k) in [("Stock", 0.335), ("Buy", 0.43), ("Sell", 0.52), ("Hold", 0.59)] {
            ui.text(t, x(k), a.y + 5.0, 12.0, DIM, Align::Right);
        }
        let area = Rect::new(a.x, a.y + 14.0, a.w, a.h - 34.0);
        const H: f32 = 26.0;
        self.list.run(ui, area, GOODS.len() as f32 * H);
        for (i, good) in GOODS.iter().enumerate() {
            let Some((y, k)) = self.list.row(area, i as f32 * H, H) else { continue };
            let mid = y + H * 0.5;
            if i % 2 == 0 {
                ui.fill(Rect::new(a.x, y, a.w - 6.0, H - 1.0), fade(TEAL, 0.05 * k));
            }
            let q = m.quote(i);
            let law = m.law(i);
            ui.icon(good.key, vec2(a.x + 14.0, mid), 19.0, fade(if law == Legal::Legal { TEAL } else { ALERT }, k));
            ui.text(good.name, a.x + 30.0, mid, fit(ui, good.name, 15.0, a.w * 0.19), fade(INK, k), Align::Left);
            if law != Legal::Legal {
                ui.text(law.name(), x(0.275), mid, 10.0, fade(ALERT, k), Align::Right);
            }
            ui.text(&thousands(q.stock as i64), x(0.335), mid, 13.0, fade(DIM, k), Align::Right);
            let cheap = q.buy.is_some_and(|p| (p as f64) < good.base * 0.9);
            let dear = q.sell.is_some_and(|p| p as f64 > good.base * 1.1);
            ui.text(&q.buy.map_or("-".into(), thousands), x(0.43), mid, 15.0, fade(if cheap { TEAL } else { INK }, k), Align::Right);
            ui.text(&q.sell.map_or("-".into(), thousands), x(0.52), mid, 15.0, fade(if dear { AMBER } else { INK }, k), Align::Right);
            if q.trend.abs() > 0.01 {
                let up = q.trend > 0.0;
                let c = vec2(x(0.532), mid);
                let d = if up { -3.5 } else { 3.5 };
                ui.triangle(c + vec2(0.0, d), c + vec2(3.5, -d), c + vec2(-3.5, -d), fade(if up { AMBER } else { TEAL }, k * 0.8));
            }
            let own = g.cargo[i];
            ui.text(&thousands(own as i64), x(0.59), mid, 15.0, fade(if own > 0 { AMBER } else { DIM }, k), Align::Right);
            if k < 0.6 {
                continue;
            }
            let bw = (a.w * 0.40 - 6.0) / 4.0;
            let cell = |n: f32| Rect::new(x(0.60) + n * bw, y + 2.0, bw - 4.0, H - 5.0);
            let can = q.buy.is_some_and(|p| p <= g.credits) && q.stock > 0 && g.fits(i) > 0;
            let sells = own > 0 && q.sell.is_some() && q.demand > 0;
            let lot = (g.me().spec().cargo / 20).max(1);
            let small = if lot > 1 { format!("Buy {lot}") } else { "Buy 1".into() };
            if ui.button(cell(0.0), &small, false, can) {
                g.buy(i, lot);
            }
            if ui.button(cell(1.0), "Fill", false, can) {
                g.buy(i, u32::MAX);
            }
            if ui.button(cell(2.0), &small.replace("Buy", "Sell"), false, sells) {
                g.sell(i, lot);
            }
            if ui.button(cell(3.0), "Sell all", false, sells) {
                g.sell(i, u32::MAX);
            }
        }
        let y = a.y + a.h - 8.0;
        match s.run {
            Some((good, n, profit, to)) if profit > 0 => {
                let t = format!("Best run in this system: {n} units of {} to {}, about +{}", GOODS[good].name.to_lowercase(), g.sys.bodies[to].name, money(profit));
                ui.text(&t, a.x + 4.0, y, fit(ui, &t, 14.0, a.w - 110.0), TEAL, Align::Left);
                if ui.button(Rect::new(a.x + a.w - 96.0, y - 11.0, 96.0, 22.0), "Set target", false, true) {
                    g.aim_for(to);
                    g.say(format!("Target: {}", g.sys.bodies[to].name));
                }
            }
            _ => ui.text("No good trade inside this system. Look at the news, or try the stars nearby.", a.x + 4.0, y, 13.0, DIM, Align::Left),
        }
    }

    fn shipyard(&mut self, ui: &mut Ui, g: &mut Game, r: &Render, s: &Seen, a: Rect) {
        const H: f32 = 40.0;
        let left = Rect::new(a.x, a.y, a.w * 0.40, a.h);
        if let Some(p) = self.list.run(ui, left, s.ships.len() as f32 * H) {
            self.chosen = (p.y / H) as usize;
        }
        self.chosen = self.chosen.min(s.ships.len().saturating_sub(1));
        for (i, f) in s.ships.iter().enumerate() {
            let Some((y, k)) = self.list.row(left, i as f32 * H, H) else { continue };
            ui.fill(Rect::new(left.x, y, left.w - 6.0, H - 3.0), fade(if i == self.chosen { AMBER } else { TEAL }, 0.08 * k + if i == self.chosen { 0.1 } else { 0.0 }));
            ui.text(f.hull.name(), left.x + 10.0, y + 12.0, 16.0, fade(INK, k), Align::Left);
            ui.text(&format!("{} m", f.hull.length()), left.x + 10.0, y + 28.0, 12.0, fade(DIM, k), Align::Left);
            badge(ui, f.grade(), f.tech().name(), vec2(left.x + left.w - 52.0, y + 12.0), k);
            ui.text(&money(f.price()), left.x + left.w - 12.0, y + 28.0, 13.0, fade(if f.price() - g.trade_in() <= g.credits { AMBER } else { DIM }, k), Align::Right);
        }
        let Some(f) = s.ships.get(self.chosen) else { return };
        let x = left.x + left.w + 14.0;
        let w = a.x + a.w - x;
        let (new, old) = (f.spec(), g.me().spec().clone());
        ui.text(f.hull.name(), x, a.y + 12.0, 22.0, INK, Align::Left);
        ui.text(&format!("{}, {}", f.faction.name(), f.faction.people()), x, a.y + 31.0, 12.5, paint(f.faction.color()), Align::Left);
        ui.wrap(design(f.hull).about, x, a.y + 48.0, w * 0.55, 13.0, DIM);
        // Both ships side by side, to one scale
        let tall = 116.0;
        let per = tall / new.length.max(old.length);
        let mid = vec2(x + w - 62.0, a.y + 62.0);
        r.show(f.hull, f.faction, mid * ui.s, (new.length * per).max(3.0) * ui.s, 0.0);
        let mine = vec2(x + w - 122.0, mid.y + tall * 0.5 - (old.length * per).max(3.0) * 0.5);
        r.show(g.me().class(), g.me().faction(), mine * ui.s, (old.length * per).max(3.0) * ui.s, 0.0);
        ui.text("yours", mine.x, a.y + 128.0, 10.0, DIM, Align::Center);
        ui.text("new", mid.x, a.y + 128.0, 10.0, AMBER, Align::Center);
        compare(ui, &new, &old, Rect::new(x, a.y + 74.0, w * 0.60, 140.0));
        let cost = f.price() - g.trade_in();
        ui.text(&format!("Your ship brings {}", money(g.trade_in())), x + w, a.y + a.h - 76.0, 11.5, DIM, Align::Right);
        ui.text(&if cost >= 0 { format!("To pay {}", money(cost)) } else { format!("You get {}", money(-cost)) }, x + w, a.y + a.h - 58.0, 16.0, AMBER, Align::Right);
        if ui.icon_button(Rect::new(x + w - 170.0, a.y + a.h - 42.0, 170.0, 36.0), "shipyard", "Buy this ship", true, cost <= g.credits) {
            match g.buy_ship(f.clone()) {
                Ok(()) => g.say(format!("{} is ready to fly", f.hull.name())),
                Err(e) => g.say(e),
            }
        }
    }

    fn outfitting(&mut self, ui: &mut Ui, g: &mut Game, s: &Seen, a: Rect) {
        const H: f32 = 25.0;
        let hull = g.me().class();
        let kinds: Vec<_> = slots(hull).collect();
        let left = Rect::new(a.x, a.y, a.w * 0.44, a.h - 34.0);
        if let Some(p) = self.list.run(ui, left, kinds.len() as f32 * H) {
            self.chosen = (p.y / H) as usize;
            self.other = List::default();
        }
        self.chosen = self.chosen.min(kinds.len() - 1);
        for (i, slot) in kinds.iter().enumerate() {
            let Some((y, k)) = self.list.row(left, i as f32 * H, H) else { continue };
            slot_row(ui, Rect::new(left.x, y, left.w - 6.0, H - 2.0), slot, g.me().fit.slots[i], i == self.chosen, k);
        }
        load_bars(ui, g.me().spec(), Rect::new(a.x, a.y + a.h - 26.0, a.w * 0.44 - 6.0, 24.0));

        let slot = kinds[self.chosen];
        let now = g.me().fit.slots[self.chosen];
        let x = left.x + left.w + 12.0;
        let w = a.x + a.w - x;
        ui.text(slot.name(), x, a.y + 10.0, 18.0, INK, Align::Left);
        ui.text(if slot.is_external() { "outside the hull" } else { "inside the hull" }, x + w, a.y + 10.0, 12.0, DIM, Align::Right);
        let about = now.map_or_else(|| "The slot is empty".to_string(), |m| m.kind.about().to_string());
        let mut y = ui.wrap(&about, x, a.y + 29.0, w - 112.0, 12.5, DIM);
        if let Some(m) = now {
            if ui.button(Rect::new(x + w - 106.0, a.y + 22.0, 106.0, 26.0), &format!("Sell {}", money(g.module_value(m))), false, true) {
                if let Err(e) = g.sell_module(self.chosen) {
                    g.say(e);
                }
            }
        }
        y = y.max(a.y + 58.0);
        // Own spare parts come first, then the dealer
        let own: Vec<(usize, Module)> = g.life.spares.iter().copied().enumerate().filter(|(_, m)| slot.takes(m.kind)).collect();
        let mut sale: Vec<Module> = s.parts.iter().copied().filter(|m| slot.takes(m.kind) && now != Some(*m)).collect();
        sale.sort_by(|a, b| (a.kind, a.price(hull)).cmp(&(b.kind, b.price(hull))));
        let area = Rect::new(x, y, w, a.y + a.h - y);
        const R: f32 = 33.0;
        let n = own.len() + sale.len();
        self.other.run(ui, area, n as f32 * R);
        if n == 0 {
            ui.text("The dealer has nothing for this slot today", x, y + 14.0, 14.0, DIM, Align::Left);
        }
        for i in 0..n {
            let Some((y, k)) = self.other.row(area, i as f32 * R, R) else { continue };
            let spare = own.get(i);
            let m = spare.map_or_else(|| sale[i - own.len()], |o| o.1);
            ui.fill(Rect::new(x, y, w - 6.0, R - 3.0), fade(if spare.is_some() { AMBER } else { TEAL }, 0.07 * k));
            ui.icon(m.kind.icon(), vec2(x + 15.0, y + 15.0), 21.0, fade(TEAL, k));
            let name = m.name();
            ui.text(&name, x + 31.0, y + 9.5, fit(ui, &name, 14.0, w * 0.36), fade(INK, k), Align::Left);
            let gain = m.quality() / now.filter(|o| o.kind == m.kind).map_or(1.0, |o| o.quality()) - 1.0;
            let t = if spare.is_some() { "In your hold".to_string() } else { money(m.price(hull)) };
            ui.text(&t, x + 31.0, y + 23.0, 12.0, fade(AMBER, k), Align::Left);
            badge(ui, m.grade, m.tech.name(), vec2(x + w * 0.44, y + 15.0), k);
            if now.is_some_and(|o| o.kind == m.kind) {
                ui.text(&format!("{:+.0}%", gain * 100.0), x + w * 0.44 + 70.0, y + 15.0, 13.0, fade(if gain >= 0.0 { TEAL } else { ALERT }, k), Align::Center);
            }
            let old = now.map_or(0, |o| g.module_value(o));
            let can = spare.is_some() || m.price(hull) - old <= g.credits;
            if k > 0.6 && ui.button(Rect::new(x + w - 96.0, y + 3.0, 86.0, 24.0), if spare.is_some() { "Install" } else { "Buy" }, spare.is_some(), can) {
                let done = match spare { Some(o) => g.install_spare(self.chosen, o.0), None => g.install(self.chosen, m) };
                g.say(done.map_or_else(|e| e.to_string(), |_| format!("{} {} installed", m.name(), m.label())));
                break;
            }
        }
    }

    fn crew(&mut self, ui: &mut Ui, g: &mut Game, b: &Body, s: &mut Seen, a: Rect) {
        let left = Rect::new(a.x, a.y + 16.0, a.w * 0.47, a.h - 16.0);
        let free = g.life.crew.free(g.me().class());
        ui.text(&format!("Your crew, {} of {} posts filled", posts(g.me().class()).len() - free.len(), posts(g.me().class()).len()), a.x, a.y + 5.0, 14.0, TEAL, Align::Left);
        crew_list(ui, g, &mut self.list, left, true);
        let x = left.x + left.w + 12.0;
        let area = Rect::new(x, a.y + 16.0, a.x + a.w - x, a.h - 16.0);
        ui.text("Looking for a ship", x, a.y + 5.0, 14.0, TEAL, Align::Left);
        // The person who runs the port
        let boss = g.harbourmaster(b).title();
        ui.text(&boss, a.x + a.w, a.y + 5.0, 12.0, DIM, Align::Right);
        const H: f32 = 62.0;
        self.other.run(ui, area, s.people.len() as f32 * H);
        let mut hired = None;
        for (i, p) in s.people.iter().enumerate() {
            let Some((y, k)) = self.other.row(area, i as f32 * H, H) else { continue };
            if k < 0.5 {
                continue;
            }
            ui.fill(Rect::new(x, y, area.w - 6.0, H - 3.0), fade(TEAL, 0.06));
            face(ui, p, Rect::new(x + 4.0, y + 4.0, 51.0, 51.0), false);
            person_lines(ui, p, vec2(x + 62.0, y), area.w - 176.0);
            ui.text(&format!("{} cr per hour", thousands(p.salary())), x + area.w - 12.0, y + 12.0, 11.0, DIM, Align::Right);
            let post = free.contains(&p.role);
            if ui.button(Rect::new(x + area.w - 104.0, y + 24.0, 94.0, 28.0), &if post { format!("Hire {} cr", thousands(p.fee())) } else { "No post".into() }, false, post && p.fee() <= g.credits) {
                hired = Some(i);
            }
        }
        if let Some(i) = hired {
            let p = s.people.remove(i);
            let name = p.title();
            match g.hire(p) {
                Ok(()) => g.say(format!("{name} joins the crew")),
                Err(e) => g.say(e),
            }
        }
    }

    fn missions(&mut self, ui: &mut Ui, g: &mut Game, s: &mut Seen, a: Rect) {
        const H: f32 = 38.0;
        let left = Rect::new(a.x, a.y, a.w * 0.50, a.h);
        if let Some(p) = self.list.run(ui, left, s.board.len() as f32 * H) {
            self.chosen = (p.y / H) as usize;
        }
        self.chosen = self.chosen.min(s.board.len().saturating_sub(1));
        for (i, m) in s.board.iter().enumerate() {
            let Some((y, k)) = self.list.row(left, i as f32 * H, H) else { continue };
            ui.fill(Rect::new(left.x, y, left.w - 6.0, H - 3.0), fade(if i == self.chosen { AMBER } else { TEAL }, k * if i == self.chosen { 0.18 } else { 0.06 }));
            ui.text(&m.title, left.x + 8.0, y + 11.0, fit(ui, &m.title, 14.5, left.w - 116.0), fade(INK, k), Align::Left);
            let sub = format!("{}, {}", m.kind.name(), m.giver.0);
            ui.text(&sub, left.x + 8.0, y + 26.0, fit(ui, &sub, 11.5, left.w - 116.0), fade(paint(m.giver.1.color()), k * 0.8), Align::Left);
            ui.text(&format!("{} cr", thousands(m.reward)), left.x + left.w - 12.0, y + 11.0, 14.0, fade(AMBER, k), Align::Right);
            stars(ui, m.risk, 4, vec2(left.x + left.w - 38.0, y + 26.0), fade(ALERT, k));
        }
        let x = left.x + left.w + 14.0;
        let w = a.x + a.w - x;
        let Some(m) = s.board.get(self.chosen).cloned() else {
            return ui.text("No work here at the moment. The board changes with time.", a.x, a.y + 14.0, 15.0, DIM, Align::Left);
        };
        ui.text(&m.title, x, a.y + 12.0, fit(ui, &m.title, 18.0, w), INK, Align::Left);
        let y = ui.wrap(&m.text, x, a.y + 36.0, w, 14.0, INK);
        let rows = [("Reward", format!("{} cr", thousands(m.reward))), ("Time", format!("{:.0} min", ((m.deadline - g.time) / 60.0).max(0.0))), ("Standing", format!("+{} with {}", m.standing, m.giver.1.name())), ("Needs", match m.space() { (0, 0) => "nothing special".into(), (t, 0) => format!("{t} t of hold"), (0, c) => format!("{c} free cabins"), (t, c) => format!("{t} t and {c} cabins") })];
        for (i, (n, v)) in rows.iter().enumerate() {
            ui.text(n, x, y + 8.0 + i as f32 * 17.0, 13.0, DIM, Align::Left);
            ui.text(v, x + 74.0, y + 8.0 + i as f32 * 17.0, 13.0, if i == 0 { AMBER } else { INK }, Align::Left);
        }
        if ui.icon_button(Rect::new(x, a.y + a.h - 40.0, w, 36.0), "mission", "Accept", true, true) {
            let id = m.id;
            match g.accept(m) {
                Ok(()) => {
                    s.board.retain(|b| b.id != id);
                    let i = g.life.missions.len() - 1;
                    g.head_for(i);
                    g.say("Mission accepted. The course is set");
                }
                Err(e) => g.say(e),
            }
        }
    }
}

/// Numbers of a new ship beside those of the old one.
fn compare(ui: &Ui, new: &Spec, old: &Spec, r: Rect) {
    let rows: [(&str, f32, f32, &str); 9] = [
        ("Hull", new.hull, old.hull, ""), ("Shield", new.shield, old.shield, ""), ("Speed", new.speed, old.speed, " m/s"), ("Acceleration", new.accel, old.accel, " m/s\u{b2}"), ("Hold", new.cargo as f32, old.cargo as f32, " t"),
        ("Jump range", new.range, old.range, " ly"), ("Weapons", new.guns.len() as f32, old.guns.len() as f32, ""), ("Radar", new.radar / 1000.0, old.radar / 1000.0, " km"), ("Bunks", new.bunks as f32, old.bunks as f32, ""),
    ];
    let h = r.h / rows.len() as f32;
    for (i, (name, a, b, unit)) in rows.iter().enumerate() {
        let y = r.y + (i as f32 + 0.5) * h;
        // The font has no small two
        let show = |v: f32| if v < 30.0 && v.fract() > 0.05 { format!("{v:.1}{}", unit.replace('\u{b2}', "2")) } else { format!("{}{}", thousands(v.round() as i64), unit.replace('\u{b2}', "2")) };
        ui.text(name, r.x, y, 12.5, DIM, Align::Left);
        ui.text(&show(*a), r.x + r.w * 0.66, y, 12.5, if a > b { TEAL } else if a < b { ALERT } else { INK }, Align::Right);
        ui.text(&show(*b), r.x + r.w, y, 11.5, DIM, Align::Right);
    }
}

fn slot_row(ui: &Ui, r: Rect, slot: &crate::fit::Slot, m: Option<Module>, on: bool, k: f32) {
    ui.fill(r, fade(if on { AMBER } else { TEAL }, k * if on { 0.2 } else if slot.is_external() { 0.09 } else { 0.05 }));
    let mid = r.y + r.h * 0.5;
    match m {
        Some(m) => {
            ui.icon(m.kind.icon(), vec2(r.x + 13.0, mid), 18.0, fade(TEAL, k));
            let name = m.name();
            ui.text(&name, r.x + 27.0, mid, fit(ui, &name, 13.5, r.w - 78.0), fade(INK, k), Align::Left);
            badge(ui, m.grade, m.tech.name(), vec2(r.x + r.w - 44.0, mid), k);
        }
        None => {
            ui.frame(Rect::new(r.x + 6.0, mid - 6.5, 13.0, 13.0), fade(DIM, k * 0.5));
            ui.text(&format!("{}: empty", slot.name()), r.x + 27.0, mid, 13.5, fade(DIM, k), Align::Left);
        }
    }
}
/// How much of the reactor and of the computer is in use.
fn load_bars(ui: &Ui, s: &Spec, r: Rect) {
    for (i, (icon, name, (used, all))) in [("mod_reactor", "Power", s.power), ("mod_core", "Computing", s.compute)].into_iter().enumerate() {
        let w = r.w * 0.5;
        let x = r.x + i as f32 * w;
        let k = used / all.max(0.1);
        let c = if k > 1.0 { ALERT } else if k > 0.9 { AMBER } else { TEAL };
        ui.icon(icon, vec2(x + 9.0, r.y + r.h * 0.5), 16.0, c);
        ui.text(&format!("{name} {:.0}%", k * 100.0), x + 22.0, r.y + r.h * 0.3, 12.0, c, Align::Left);
        ui.bar(Rect::new(x + 22.0, r.y + r.h * 0.7, w - 34.0, 5.0), k, c);
    }
}

fn person_lines(ui: &Ui, p: &Person, at: Vec2, w: f32) {
    let name = p.title();
    ui.text(&name, at.x, at.y + 12.0, fit(ui, &name, 14.5, w), paint(p.faction.color()), Align::Left);
    let role = format!("{}, {}", p.role.name(), ["human", "half human, half AI", "full AI"][p.faction as usize]);
    ui.text(&role, at.x, at.y + 27.0, fit(ui, &role, 12.0, w), DIM, Align::Left);
    stars(ui, p.skill, 10, vec2(at.x, at.y + 40.0), AMBER);
    // Only what matters most, or nobody could read it
    let mut parts = p.bonus().parts();
    parts.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    let bonus: Vec<String> = parts.iter().take(4).map(|(n, v)| format!("{:+.0}% {}", v * 100.0, n.to_lowercase())).collect();
    let bonus = bonus.join(", ");
    ui.text(&bonus, at.x, at.y + 52.0, fit(ui, &bonus, 11.5, w), TEAL, Align::Left);
}
/// The officers on board, with a button to send them away while the ship is docked.
fn crew_list(ui: &mut Ui, g: &mut Game, list: &mut List, area: Rect, docked: bool) {
    const H: f32 = 62.0;
    let people = g.life.crew.officers.clone();
    let free = g.life.crew.free(g.me().class());
    list.run(ui, area, people.len() as f32 * H + free.len() as f32 * 36.0);
    let mut gone = None;
    for (i, p) in people.iter().enumerate() {
        let Some((y, k)) = list.row(area, i as f32 * H, H) else { continue };
        if k < 0.5 {
            continue;
        }
        ui.fill(Rect::new(area.x, y, area.w - 6.0, H - 3.0), fade(AMBER, 0.06));
        face(ui, p, Rect::new(area.x + 4.0, y + 4.0, 51.0, 51.0), false);
        person_lines(ui, p, vec2(area.x + 62.0, y), area.w - 150.0);
        if docked && ui.button(Rect::new(area.x + area.w - 78.0, y + 24.0, 66.0, 26.0), "Dismiss", false, true) {
            gone = Some(i);
        }
    }
    for (i, role) in free.iter().enumerate() {
        let Some((y, k)) = list.row(area, people.len() as f32 * H + i as f32 * 36.0, 36.0) else { continue };
        ui.fill(Rect::new(area.x, y, area.w - 6.0, 33.0), fade(TEAL, 0.04 * k));
        ui.text(&format!("Free post: {}", role.name()), area.x + 10.0, y + 10.5, 13.0, fade(INK, k * 0.85), Align::Left);
        ui.text(role.duty(), area.x + 10.0, y + 24.0, fit(ui, role.duty(), 11.0, area.w - 26.0), fade(DIM, k), Align::Left);
    }
    if let Some(i) = gone {
        g.dismiss(i);
    }
}

fn services(ui: &mut Ui, g: &mut Game, a: Rect) {
    let s = g.me().spec().clone();
    let (fuel, repair, data) = (g.refuel_cost(), g.repair_cost(), g.life.data_value());
    let rows = [
        ("fuel", "Fuel", format!("{} of {}", tonnes(g.fuel), tonnes(s.fuel)), fuel, "Refuel", fuel > 0 && g.credits > 0),
        ("hull", "Hull", match g.wounds.iter().filter(|w| w.any()).count() { 0 => format!("{:.0}% intact", g.me().hull / s.hull * 100.0), n => format!("{:.0}% intact, {n} rooms damaged", g.me().hull / s.hull * 100.0) }, repair, "Repair", repair > 0 && repair <= g.credits),
        ("danger", "Fines", if g.bounty > 0 { "Wanted by the police".into() } else { "Clean record".into() }, g.bounty, "Pay", g.bounty > 0 && g.bounty <= g.credits),
        ("scan", "Exploration data", match g.life.data.len() { 0 => "Survey worlds from low orbit, or explore them on the ground".into(), 1 => "1 record".into(), n => format!("{n} records") }, data, "Sell", data > 0),
    ];
    let h = (a.h - 22.0) / rows.len() as f32;
    for (i, (icon, name, state, cost, verb, ok)) in rows.into_iter().enumerate() {
        let y = a.y + i as f32 * h;
        let mid = y + (h - 6.0) * 0.5;
        ui.fill(Rect::new(a.x, y, a.w, h - 6.0), fade(TEAL, 0.05));
        ui.icon(icon, vec2(a.x + 30.0, mid), 30.0, TEAL);
        ui.text(name, a.x + 60.0, mid - 10.0, 18.0, INK, Align::Left);
        ui.text(&state, a.x + 60.0, mid + 10.0, 14.0, DIM, Align::Left);
        ui.text(&format!("{} cr", thousands(cost)), a.x + a.w - 150.0, mid, 18.0, AMBER, Align::Right);
        if ui.button(Rect::new(a.x + a.w - 136.0, mid - 17.0, 122.0, 34.0), verb, false, ok) {
            match i {
                0 => g.refuel(),
                1 => { g.repair(); }
                2 => { g.pay_bounty(); }
                _ => g.sell_data(),
            }
        }
    }
    ui.text(&format!("Pirates defeated: {}   Jumps: {}   Landings: {}   Worlds surveyed: {}", g.kills, g.jumps, g.life.landings, g.life.surveyed.len()), a.x + 6.0, a.y + a.h - 8.0, 13.0, DIM, Align::Left);
}

fn news(ui: &mut Ui, g: &Game, b: &Body, s: &Seen, a: Rect) {
    let boss = g.harbourmaster(b);
    face(ui, &boss, Rect::new(a.x, a.y, 118.0, 118.0), get_time() % 11.0 < 4.0);
    let x = a.x + 132.0;
    let w = a.w - 136.0;
    ui.text(&boss.title(), x, a.y + 10.0, 17.0, paint(b.faction.color()), Align::Left);
    let hello = ["Welcome. The docks are open, and so is the bar.", "We are glad that you came. Half of us already knew.", "Your arrival was expected with a probability of 0.93."][b.faction as usize];
    ui.text(hello, x, a.y + 30.0, 14.0, INK, Align::Left);
    ui.text(&format!("Population {}. Your standing: {}", if b.people >= 1e6 { format!("{:.1} million", b.people / 1e6) } else { thousands(b.people as i64) }, g.life.standing.rank(b.faction)), x, a.y + 48.0, 13.0, DIM, Align::Left);
    let mut y = a.y + 74.0;
    ui.text("News from this system", x, y, 14.0, TEAL, Align::Left);
    y += 20.0;
    if s.news.is_empty() {
        ui.text("Nothing out of the ordinary.", x, y, 14.0, DIM, Align::Left);
        y += 20.0;
    }
    for n in &s.news {
        y = ui.wrap(n, x, y, w, 14.0, INK) + 5.0;
    }
    if g.life.log.messages.iter().any(|m| m.channel != Channel::Direct) {
        ui.text("Radio", x, y + 6.0, 14.0, TEAL, Align::Left);
    }
    y += 26.0;
    for m in g.life.log.messages.iter().rev().filter(|m| m.channel != Channel::Direct) {
        if y > a.y + a.h - 6.0 {
            break;
        }
        let t = format!("{}: {}", m.who, m.text);
        ui.text(&t, x, y, fit(ui, &t, 13.0, w), DIM, Align::Left);
        y += 17.0;
    }
}

// --- The ship from inside ---

const PAGES: [(&str, &str); 7] = [("computers", "Computer"), ("commander", "Commander"), ("crew", "Crew"), ("mission", "Missions"), ("comms", "Radio log"), ("news", "Journal"), ("weapons", "Equipment")];

#[derive(Default)]
pub struct ShipView { page: usize, list: List, chosen: usize }

impl ShipView {
    pub fn at(page: usize) -> ShipView {
        ShipView { page, ..Default::default() }
    }
    /// `true` when closed.
    pub fn draw(&mut self, ui: &mut Ui, g: &mut Game, r: &Render) -> bool {
        let p = ui.pad;
        let all = Rect::new(p, 8.0, ui.w - p * 2.0, ui.h - 16.0);
        ui.plate(all, 10.0, Color { a: 0.78, ..BACK });
        ui.panel(all);
        let w = (all.w - 104.0) / PAGES.len() as f32;
        for (i, (icon, name)) in PAGES.into_iter().enumerate() {
            if ui.icon_button(Rect::new(p + 12.0 + i as f32 * w, 18.0, w - 4.0, 30.0), icon, name, self.page == i, true) {
                *self = ShipView::at(i);
            }
        }
        let close = ui.button(Rect::new(p + all.w - 84.0, 18.0, 72.0, 30.0), "Close", false, true) || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::C);
        let a = Rect::new(p + 12.0, 58.0, all.w - 24.0, ui.h - 74.0);
        match self.page {
            0 => self.computer(ui, g, r, a),
            1 => commander(ui, g, a),
            2 => {
                let area = Rect { w: a.w * 0.56, ..a };
                crew_list(ui, g, &mut self.list, area, false);
                let x = a.x + a.w * 0.56 + 14.0;
                ui.text("What the crew adds", x, a.y + 8.0, 15.0, TEAL, Align::Left);
                for (i, (name, v)) in g.life.bonus().parts().iter().enumerate() {
                    ui.text(name, x, a.y + 30.0 + i as f32 * 18.0, 13.5, DIM, Align::Left);
                    ui.text(&format!("{:+.0}%", v * 100.0), x + 170.0, a.y + 30.0 + i as f32 * 18.0, 13.5, if *v >= 0.0 { INK } else { ALERT }, Align::Right);
                }
                ui.text(&format!("Wages: {} cr per hour, paid at the next dock", thousands(g.life.crew.salary())), x, a.y + a.h - 10.0, 12.0, AMBER, Align::Left);
            }
            3 => self.missions(ui, g, a),
            6 => armoury(ui, g, a, false),
            4 => {
                let lines: Vec<_> = g.life.log.messages.iter().rev().cloned().collect();
                const H: f32 = 34.0;
                self.list.run(ui, a, lines.len() as f32 * H);
                for (i, m) in lines.iter().enumerate() {
                    let Some((y, k)) = self.list.row(a, i as f32 * H, H) else { continue };
                    let c = match m.channel { Channel::Emergency => ALERT, Channel::Unknown => paint(Grade::U.color()), Channel::Direct => TEAL, _ => DIM };
                    ui.text(&format!("{}, {}, {:.0} min ago", m.who, m.channel.name().to_lowercase(), (g.time - m.time) / 60.0), a.x + 6.0, y + 9.0, 12.0, fade(c, k), Align::Left);
                    ui.text(&m.text, a.x + 6.0, y + 23.0, fit(ui, &m.text, 14.0, a.w - 20.0), fade(INK, k), Align::Left);
                }
                if lines.is_empty() {
                    ui.text("The radio has been silent so far", a.x + 6.0, a.y + 12.0, 15.0, DIM, Align::Left);
                }
            }
            _ => {
                let area = Rect { w: a.w * 0.68, ..a };
                let lines: Vec<_> = g.life.journal.iter().rev().cloned().collect();
                const H: f32 = 48.0;
                self.list.run(ui, area, lines.len() as f32 * H);
                for (i, l) in lines.iter().enumerate() {
                    let Some((y, k)) = self.list.row(area, i as f32 * H, H) else { continue };
                    ui.fill(Rect::new(area.x, y, area.w - 6.0, H - 3.0), fade(TEAL, 0.05 * k));
                    let n = ui.width(l, 12.5) / (area.w - 24.0);
                    let short: String = if n > 2.8 { l.chars().take((l.chars().count() as f32 * 2.7 / n) as usize).chain("...".chars()).collect() } else { l.clone() };
                    ui.wrap(&short, area.x + 8.0, y + 8.5, area.w - 24.0, 12.5, fade(INK, k));
                }
                if lines.is_empty() {
                    ui.text("Nothing has happened yet that is worth a line", a.x + 6.0, a.y + 12.0, 15.0, DIM, Align::Left);
                }
                let x = a.x + a.w * 0.68 + 12.0;
                let rows = [("Hours in space", format!("{:.1}", g.time / 3600.0)), ("Jumps", g.jumps.to_string()), ("Landings", g.life.landings.to_string()), ("Worlds surveyed", g.life.surveyed.len().to_string()), ("Pirates defeated", g.kills.to_string()), ("Data to sell", format!("{} cr", thousands(g.life.data_value())))];
                for (i, (n, v)) in rows.iter().enumerate() {
                    ui.text(n, x, a.y + 10.0 + i as f32 * 20.0, 13.5, DIM, Align::Left);
                    ui.text(v, a.x + a.w, a.y + 10.0 + i as f32 * 20.0, 13.5, INK, Align::Right);
                }
            }
        }
        close
    }

    fn computer(&mut self, ui: &mut Ui, g: &mut Game, r: &Render, a: Rect) {
        const H: f32 = 22.0;
        let me = g.me().clone();
        let kinds: Vec<_> = slots(me.class()).collect();
        let w = a.w * 0.68;
        let (inner, outer): (Vec<usize>, Vec<usize>) = (0..kinds.len()).partition(|i| !kinds[*i].is_external());
        let area = Rect::new(a.x, a.y + 18.0, w, a.h - 48.0);
        self.list.run(ui, area, inner.len().max(outer.len()) as f32 * H);
        for (col, (head, list)) in [("Inside the hull", &inner), ("Outside the hull", &outer)].into_iter().enumerate() {
            let x = a.x + col as f32 * w * 0.5;
            ui.text(head, x + 2.0, a.y + 6.0, 13.0, TEAL, Align::Left);
            for (n, i) in list.iter().enumerate() {
                let Some((y, k)) = self.list.row(area, n as f32 * H, H) else { continue };
                slot_row(ui, Rect::new(x, y, w * 0.5 - 8.0, H - 2.0), &kinds[*i], me.fit.slots[*i], false, k);
            }
        }
        load_bars(ui, me.spec(), Rect::new(a.x, a.y + a.h - 26.0, w - 8.0, 24.0));
        let x = a.x + w + 8.0;
        let right = a.x + a.w;
        let s = me.spec();
        let mid = vec2(right - 34.0, a.y + 56.0);
        r.show(me.class(), me.faction(), mid * ui.s, 112.0 * ui.s, 0.0);
        ui.text(me.class().name(), x, a.y + 10.0, 19.0, INK, Align::Left);
        ui.text(&format!("{} m, {}", thousands(s.length as i64), me.faction().name()), x, a.y + 28.0, 11.5, paint(me.faction().color()), Align::Left);
        badge(ui, me.fit.grade(), me.fit.tech().name(), vec2(x, a.y + 46.0), 1.0);
        ui.text(&money(me.fit.price()), x, a.y + 66.0, 12.5, AMBER, Align::Left);
        let rows = [
            ("Mass", tonnes(me.mass())), ("Hull", thousands(s.hull as i64)), ("Shield", thousands(s.shield as i64)), ("Speed", format!("{:.0} m/s", s.speed)), ("Jump range", format!("{:.1} ly", g.range())), ("Fuel", tonnes(s.fuel)), ("Hold", tonnes(s.cargo as f32)),
            ("Radar", format!("{:.0} km", s.radar / 1000.0)), ("Weapons", s.guns.len().to_string()), ("Bunks", s.bunks.to_string()), ("Suit air", format!("{:.0} min", s.air / 60.0)), ("Spare parts", g.life.spares.len().to_string()),
        ];
        let top = a.y + 122.0;
        let h = ((a.h - 124.0) / rows.len() as f32).min(17.0);
        for (i, (n, v)) in rows.iter().enumerate() {
            ui.text(n, x, top + i as f32 * h, 12.0, DIM, Align::Left);
            ui.text(v, right, top + i as f32 * h, 12.0, INK, Align::Right);
        }
    }

    fn missions(&mut self, ui: &mut Ui, g: &mut Game, a: Rect) {
        if g.life.missions.is_empty() {
            return ui.text("No missions. Look at the board of any station.", a.x + 6.0, a.y + 12.0, 15.0, DIM, Align::Left);
        }
        const H: f32 = 40.0;
        let left = Rect { w: a.w * 0.5, ..a };
        if let Some(p) = self.list.run(ui, left, g.life.missions.len() as f32 * H) {
            self.chosen = (p.y / H) as usize;
        }
        self.chosen = self.chosen.min(g.life.missions.len() - 1);
        for (i, m) in g.life.missions.iter().enumerate() {
            let Some((y, k)) = self.list.row(left, i as f32 * H, H) else { continue };
            ui.fill(Rect::new(left.x, y, left.w - 6.0, H - 3.0), fade(if i == self.chosen { AMBER } else { TEAL }, k * if i == self.chosen { 0.18 } else { 0.06 }));
            ui.text(&m.mission.title, left.x + 8.0, y + 11.0, fit(ui, &m.mission.title, 14.5, left.w - 90.0), fade(INK, k), Align::Left);
            let t = m.status();
            ui.text(&t, left.x + 8.0, y + 27.0, fit(ui, &t, 12.0, left.w - 20.0), fade(TEAL, k), Align::Left);
            ui.text(&format!("{:.0} min", ((m.mission.deadline - g.time) / 60.0).max(0.0)), left.x + left.w - 12.0, y + 11.0, 13.0, fade(AMBER, k), Align::Right);
        }
        let i = self.chosen;
        let m = g.life.missions[i].mission.clone();
        let x = left.x + left.w + 14.0;
        let w = a.x + a.w - x;
        ui.text(&m.title, x, a.y + 12.0, fit(ui, &m.title, 18.0, w), INK, Align::Left);
        let y = ui.wrap(&m.text, x, a.y + 36.0, w, 14.0, INK);
        ui.text(&format!("{} cr, +{} with {}", thousands(m.reward), m.standing, m.giver.1.name()), x, y + 8.0, 13.0, AMBER, Align::Left);
        if ui.icon_button(Rect::new(x, a.y + a.h - 40.0, w * 0.62, 36.0), "target", "Set course", true, g.mode != Mode::Hyper { left: 0.0, to: 0 }) {
            g.head_for(i);
        }
        if ui.button(Rect::new(x + w * 0.66, a.y + a.h - 40.0, w * 0.34, 36.0), "Give up", false, true) {
            g.give_up(i);
            self.chosen = 0;
        }
    }
}

fn commander(ui: &mut Ui, g: &mut Game, a: Rect) {
    let p = g.life.crew.commander.clone();
    let side = (a.h - 6.0).min(210.0);
    face(ui, &p, Rect::new(a.x, a.y, side, side), false);
    let x = a.x + side + 18.0;
    let w = a.w * 0.62 - side - 18.0;
    let name = p.title();
    ui.text(&name, x, a.y + 14.0, fit(ui, &name, 24.0, w), INK, Align::Left);
    let line = format!("{}, call sign {}", p.faction.people(), p.call);
    ui.text(&line, x, a.y + 36.0, fit(ui, &line, 13.5, w), paint(p.faction.color()), Align::Left);
    ui.text("Skill", x, a.y + 56.0, 13.0, DIM, Align::Left);
    stars(ui, p.skill, 10, vec2(x + 40.0, a.y + 56.0), AMBER);
    if let Some(n) = p.next_level() {
        ui.bar(Rect::new(x + 108.0, a.y + 53.5, (w - 110.0).max(20.0), 5.0), p.xp as f32 / n.max(1) as f32, AMBER);
    }
    let mut y = ui.wrap(&bio(&p), x, a.y + 76.0, w, 13.0, INK) + 4.0;
    for t in p.traits {
        ui.text(t.name(), x, y, 13.0, TEAL, Align::Left);
        y = ui.wrap(t.text(), x + 88.0, y, w - 88.0, 12.0, DIM) + 2.0;
    }
    ui.text("Another commander", a.x, a.y + a.h - 46.0, 12.5, DIM, Align::Left);
    for (i, f) in Faction::ALL.into_iter().enumerate() {
        if ui.button(Rect::new(a.x + i as f32 * 122.0, a.y + a.h - 34.0, 116.0, 30.0), ["Human", "Half AI", "Full AI"][i], p.faction == f, true) {
            g.another_me(f);
        }
    }
    let x = a.x + a.w * 0.65;
    let w = a.x + a.w - x;
    ui.text("Standing", x, a.y + 8.0, 15.0, TEAL, Align::Left);
    for (i, f) in Faction::ALL.into_iter().enumerate() {
        let y = a.y + 32.0 + i as f32 * 62.0;
        let n = g.life.standing.of(f);
        let c = paint(f.color());
        ui.icon(["faction_human", "faction_augmented", "faction_synthetic"][i], vec2(x + 15.0, y + 12.0), 28.0, c);
        ui.text(f.name(), x + 38.0, y, 15.0, c, Align::Left);
        ui.text(&format!("{}, {n:+}", g.life.standing.rank(f)), x + 38.0, y + 17.0, 13.0, INK, Align::Left);
        ui.fill(Rect::new(x + 38.0, y + 30.0, w - 40.0, 5.0), fade(c, 0.15));
        let half = (w - 40.0) * 0.5;
        let k = n as f32 / 100.0 * half;
        ui.fill(Rect::new(x + 38.0 + half + k.min(0.0), y + 30.0, k.abs().max(1.5), 5.0), if n < 0 { ALERT } else { c });
    }
}

// --- The system map ---

/// Map of one system: orbits seen from above, or the same bodies as a list. Any system can be looked at from the galaxy map.
pub struct SystemView {
    star: usize,
    /// Bodies of a system where the ship is not.
    away: Option<System>,
    chosen: usize, list: List, listed: bool, real: bool,
    center: DVec2, scale: f64, drag: Option<(u64, Vec2, Vec2)>, pinch: f32, follow: bool,
}

const ROW: f32 = 31.0;

impl SystemView {
    pub fn new(g: &Game) -> SystemView {
        SystemView::of(g, g.here)
    }
    pub fn of(g: &Game, star: usize) -> SystemView {
        let away = (star != g.here).then(|| { let mut s = g.galaxy.system(star, g.now()); s.turn(g.clock); s });
        let chosen = match g.target { Some(Target::Body(i)) if away.is_none() && i < g.sys.bodies.len() => i, _ if away.is_none() => g.nearest().0, _ => 0 };
        let mut v = SystemView { star, away, chosen, list: List { scroll: (chosen as f32 - 3.0).max(0.0) * ROW, drag: None }, listed: false, real: false, center: DVec2::ZERO, scale: 1.0, drag: None, pinch: 0.0, follow: false };
        v.whole(g);
        v
    }
    pub fn choose(&mut self, i: usize) {
        self.chosen = i;
    }
    /// Shows the list, or the map to true scale.
    pub fn style(mut self, g: &Game, listed: bool, real: bool) -> SystemView {
        (self.listed, self.real) = (listed, real);
        self.whole(g);
        self
    }
    fn sys<'a>(&'a self, g: &'a Game) -> &'a System {
        self.away.as_ref().unwrap_or(&g.sys)
    }
    /// Place on the map. To true scale one unit is a million kilometres; otherwise distances are logarithmic at every
    /// level, so that moons and stations stand clear of their planet.
    fn at(&self, sys: &System, i: usize) -> DVec2 {
        let b = &sys.bodies[i];
        if self.real {
            return b.pos / 1.0e9;
        }
        if i == 0 {
            return DVec2::ZERO;
        }
        let host = &sys.bodies[b.parent];
        self.at(sys, b.parent) + (b.pos - host.pos).normalize_or(DVec2::X) * self.ring(sys, i)
    }
    /// Radius of the orbit on the map.
    fn ring(&self, sys: &System, i: usize) -> f64 {
        let b = &sys.bodies[i];
        if self.real {
            return b.orbit / 1.0e9;
        }
        let host = &sys.bodies[b.parent];
        if host.is_star() {
            // Never closer together than their order asks for
            let place = sys.bodies.iter().filter(|o| o.parent == b.parent && o.orbit < b.orbit && !std::ptr::eq(*o, host)).count();
            (16.0 + 26.0 * (1.0 + b.orbit / (0.12 * AU)).ln()).max(18.0 + place as f64 * 9.0) * if b.parent == 0 { 1.0 } else { 0.35 }
        } else {
            let place = sys.bodies.iter().filter(|o| o.parent == b.parent && o.orbit < b.orbit && !o.is_ground()).count();
            (1.5 + 0.75 * (b.orbit / host.radius).ln()).max(1.6 + place as f64 * 0.55)
        }
    }
    fn whole(&mut self, g: &Game) {
        let sys = self.away.as_ref().unwrap_or(&g.sys);
        let far = (1..sys.bodies.len()).map(|i| self.at(sys, i).length()).fold(1.0, f64::max);
        (self.center, self.scale, self.follow) = (DVec2::ZERO, 158.0 / far, false);
    }

    pub fn draw(&mut self, ui: &mut Ui, g: &mut Game, r: &mut Render) -> Go {
        let p = ui.pad;
        let wide = 250.0;
        let star = g.galaxy.stars[self.star].clone();
        let home = self.away.is_none();
        let field = Rect::new(0.0, 0.0, ui.w - p - wide - 6.0, ui.h);
        ui.fill(Rect::new(0.0, 0.0, ui.w, ui.h), Color::new(0.01, 0.02, 0.04, if self.listed { 0.8 } else { 0.86 }));
        if self.listed {
            self.rows(ui, g, Rect::new(p, 62.0, field.w - p, ui.h - 114.0));
        } else {
            self.orrery(ui, g, r, field);
        }
        // Title and switches, over the map
        ui.fill(Rect::new(0.0, 0.0, field.w, 56.0), Color { a: 0.6, ..BACK });
        ui.text(&format!("{} system", star.name), p, 20.0, fit(ui, &star.name, 22.0, 170.0), INK, Align::Left);
        let sys = self.sys(g);
        let ports = sys.bodies.iter().filter(|b| b.is_port()).count();
        let info = format!("{} bodies, {ports} stations, {}", sys.bodies.len() - ports, danger(star.danger));
        ui.text(&info, p, 41.0, 12.5, if star.danger > 1 { ALERT } else { DIM }, Align::Left);
        let mut go = Go::Stay;
        let below = crate::world::ground_below(g);
        for (i, (icon, name, to, ok)) in [("map", "Galaxy", Go::Galaxy, true), ("region", "World", Go::World(below.unwrap_or(0)), below.is_some()), ("plan", "Rooms", Go::Plan, true)].into_iter().enumerate() {
            if ui.icon_button(Rect::new(field.w - 6.0 - (3 - i) as f32 * 86.0, 12.0, 82.0, 32.0), icon, name, false, ok) {
                go = to;
            }
        }
        // How the system is shown
        let mut x = field.w - 6.0;
        let mut switch = |ui: &mut Ui, icon: &str, name: &str, w: f32, on: bool| { x -= w + 5.0; ui.icon_button(Rect::new(x, ui.h - 46.0, w, 34.0), icon, name, on, true) };
        if switch(ui, "system", if self.listed { "Map" } else { "List" }, 66.0, self.listed) {
            self.listed = !self.listed;
        }
        if switch(ui, "orrery", "True scale", 96.0, self.real && !self.listed) {
            (self.real, self.listed) = (!self.real, false);
            self.whole(g);
        }

        // Details
        let b = self.sys(g).bodies[self.chosen].clone();
        let side = Rect::new(ui.w - p - wide, 8.0, wide, ui.h - 16.0);
        ui.fill(side, BACK);
        ui.panel(side);
        let (x, w) = (side.x + 14.0, wide - 28.0);
        r.body(&b, vec2(x + w * 0.5, 72.0) * ui.s, 52.0 * ui.s);
        ui.text(&b.name, x, 140.0, fit(ui, &b.name, 20.0, w), body_color(&b), Align::Left);
        let what = if self.chosen == 0 { b.describe().to_string() } else { format!("{}, {} {}", b.describe(), if b.is_ground() { "on" } else { "orbiting" }, self.sys(g).bodies[b.parent].name) };
        ui.text(&what, x, 158.0, fit(ui, &what, 13.0, w), INK, Align::Left);
        let mut rows: Vec<(&str, String)> = vec![];
        if b.is_port() {
            rows.push(("Owner", b.faction.name().into()));
            rows.push(("People", thousands(b.people as i64)));
            rows.push(("Across", distance(b.radius * 2.0)));
        } else {
            rows.push(("Radius", format!("{} km", thousands((b.radius / 1000.0) as i64))));
            rows.push(("Gravity", { let k = b.gm / b.radius.powi(2) / crate::physics::G; if k > 1e6 { format!("{:.0} billion g", k / 1e9) } else if k > 100.0 { format!("{} g", thousands(k as i64)) } else { format!("{k:.2} g") } }));
        }
        if self.chosen > 0 && !b.is_ground() {
            rows.push(("Orbit", distance(b.orbit)));
            let t = b.period;
            rows.push(("Year", if t < 172_800.0 { format!("{:.1} hours", t / 3600.0) } else if t < 6.3e7 { format!("{:.1} days", t / 86_400.0) } else { format!("{:.1} years", t / 3.156e7) }));
        }
        if home {
            rows.push(("From the ship", distance((b.pos.distance(g.me().pos) - b.radius).max(0.0))));
        }
        let mut y = 176.0;
        for (n, v) in &rows {
            ui.text(n, x, y, 12.5, DIM, Align::Left);
            ui.text(v, x + w, y, 12.5, INK, Align::Right);
            y += 15.0;
        }
        y += 4.0;
        if b.is_port() {
            // What the station makes is cheap, what it lacks sells well
            if let Kind::Station(trade, _) = b.kind {
                ui.text(&format!("{}: {}", trade.name(), trade.about()), x, y, fit(ui, &format!("{}: {}", trade.name(), trade.about()), 12.0, w), TEAL, Align::Left);
                let list = |f: &dyn Fn(economy::Supply) -> bool| (0..GOODS.len()).filter(|i| f(economy::role(trade, b.faction, *i))).take(5).map(|i| GOODS[i].name.to_lowercase()).collect::<Vec<_>>().join(", ");
                y = ui.wrap(&format!("Sells {}", list(&|s| s.made())), x, y + 16.0, w, 12.0, INK);
                ui.wrap(&format!("Wants {}", list(&|s| s.wanted())), x, y, w, 12.0, AMBER);
            }
        } else {
            y = ui.wrap(&b.note, x, y, w, 12.0, DIM);
            // Known worlds can be read about; the others wait for somebody who looks
            let sys = self.sys(g);
            let known = b.is_star() || galaxy::inhabited(&star, &sys.bodies, self.chosen) || g.life.surveyed.contains(&(self.star, self.chosen));
            if y < ui.h - 106.0 {
                ui.text(if known { "Known" } else { "Unknown: a survey pays well" }, x, y + 2.0, 12.5, if known { TEAL } else { AMBER }, Align::Left);
            }
            if home && b.has_ground() && ui.icon_button(Rect::new(x, ui.h - 92.0, w, 30.0), "region", "Regions of this world", false, true) {
                go = Go::World(self.chosen);
            }
        }
        if home {
            // In flight the journey begins at once; elsewhere the place is only marked
            let fly = g.mode == Mode::Normal && g.charge.is_none();
            if ui.icon_button(Rect::new(x, ui.h - 56.0, w - 76.0, 36.0), if fly { "cruise" } else { "target" }, if fly { "Travel" } else { "Set target" }, true, !matches!(g.mode, Mode::Surface(_) | Mode::Trek(_))) {
                g.target = Some(Target::Body(self.chosen));
                // Choosing something nearby means that the jump is off
                (g.route, g.course) = (None, None);
                g.path.clear();
                if fly {
                    match g.can_travel() {
                        Ok(_) => g.engage(),
                        Err(e) => g.say(e),
                    }
                }
                go = Go::Close;
            }
        } else if ui.icon_button(Rect::new(x, ui.h - 56.0, w - 76.0, 36.0), "jump", "Plot route", true, true) {
            match g.plot(self.star) {
                Some(n) => { g.say(format!("Route to {}: {n} jumps", star.name)); go = Go::Close; }
                None => g.say("Beyond the reach of this ship"),
            }
        }
        if ui.button(Rect::new(x + w - 70.0, ui.h - 56.0, 70.0, 36.0), "Close", false, true) || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::N) {
            go = Go::Close;
        }
        go
    }

    fn orrery(&mut self, ui: &mut Ui, g: &Game, r: &mut Render, field: Rect) {
        let mid = vec2(field.w * 0.5, 56.0 + (ui.h - 56.0) * 0.5);
        if self.follow {
            self.center = self.at(self.sys(g), self.chosen);
        }
        let sys = self.sys(g);
        let sys_at: Vec<DVec2> = (0..sys.bodies.len()).map(|i| self.at(sys, i)).collect();
        let (center, scale) = (self.center, self.scale);
        let to = move |p: DVec2| mid + ((p - center) * scale).as_vec2();
        let reach = field.w.max(ui.h) as f64;
        for i in 1..sys.bodies.len() {
            let b = &sys.bodies[i];
            // What stands on the ground is on the map of its world
            if b.is_ground() {
                continue;
            }
            let host = sys_at[b.parent];
            let ring = self.ring(sys, i) * scale;
            let gap = ((center - host) * scale).length();
            if ring < 7.0 || (gap - ring).abs() > reach {
                continue;
            }
            // Only the arc that can be seen, so that great orbits stay smooth
            let half = (reach * 1.2 / ring).min(std::f64::consts::PI);
            let toward = if half > 3.0 { 0.0 } else { (center - host).to_angle() };
            let n = 48;
            let c = if b.is_station() { fade(paint(b.faction.color()), 0.28) } else if matches!(b.kind, Kind::Moon(_)) { fade(DIM, 0.35) } else { fade(TEAL, 0.32) };
            let q = |k: i32| to(host + DVec2::from_angle(toward + half * k as f64 / n as f64) * ring / scale);
            let mut last = q(-n);
            for k in 1 - n..=n {
                let next = q(k);
                if field.contains(next) || field.contains(last) {
                    ui.line(last, next, if i == self.chosen { 1.6 } else { 1.0 }, if i == self.chosen { fade(AMBER, 0.6) } else { c });
                }
                last = next;
            }
        }
        // Asteroid belts as a haze of dots
        if let Some(sun) = sys_at.first().copied() {
            let mut dots = vec![];
            for (n, (inner, outer)) in sys.belts.iter().enumerate() {
                let f = |orbit: f64| if self.real { orbit / 1.0e9 } else { 16.0 + 26.0 * (1.0 + orbit / (0.12 * AU)).ln() };
                for k in 0..220u64 {
                    let h = derive(400 + n as u64, k);
                    let u = |s: u32| (h >> s & 1023) as f64 / 1023.0;
                    let at = to(sun + DVec2::from_angle(u(0) * std::f64::consts::TAU + g.clock * 1e-9) * (f(*inner) + (f(*outer) - f(*inner)) * u(10)));
                    if field.contains(at) {
                        dots.push((art::GLOW, at * ui.s, (3.0 + 2.5 * u(20) as f32) * ui.s, light([0.75, 0.66, 0.55], 0.5)));
                    }
                }
            }
            r.marks(&dots);
        }
        let mut taken: Vec<Rect> = vec![];
        let mut order: Vec<usize> = (0..sys.bodies.len()).filter(|i| !sys.bodies[*i].is_ground()).collect();
        order.sort_by_key(|i| (*i != self.chosen, sys.bodies[*i].is_station(), matches!(sys.bodies[*i].kind, Kind::Moon(_)), *i));
        let near = (scale as f32).max(0.2).powf(0.4);
        let spots: Vec<(usize, Vec2, f32)> = order.iter().map(|i| {
            let b = &sys.bodies[*i];
            let size = match b.kind { Kind::Star(c) => if c.is_compact() { 13.0 } else { 15.0 + 2.0 * (b.radius / galaxy::SUN_RADIUS).ln().clamp(-2.0, 5.0) as f32 }, Kind::Station(..) => 4.2, _ => 3.2 + 1.7 * (b.radius / 1.0e6).ln().clamp(0.0, 5.0) as f32 };
            let grown = (size * near * 0.9).clamp(size * 0.7, size * 3.2);
            (*i, to(sys_at[*i]), if self.real { grown.max((b.radius / 1.0e9 * scale) as f32).min(if b.is_star() { 2000.0 } else { 400.0 }) } else { grown })
        }).collect();
        let bodies: Vec<Body> = order.iter().map(|i| sys.bodies[*i].clone()).collect();
        let mut names = vec![];
        for ((i, at, size), b) in spots.iter().zip(&bodies).rev() {
            if !Rect::new(-size, 56.0 - size, field.w + size * 2.0, ui.h + size * 2.0).contains(*at) {
                continue;
            }
            if b.is_station() && *size < 9.0 {
                ui.fill(Rect::new(at.x - 2.6, at.y - 2.6, 5.2, 5.2), paint(b.faction.color()));
            } else {
                // `body` draws a star smaller, to leave room for its glow
                r.body(b, *at * ui.s, *size * ui.s);
            }
            if *i == self.chosen {
                ui.circle(*at, size + 5.0, 1.6, AMBER);
            }
            if self.away.is_none() && g.target == Some(Target::Body(*i)) {
                ui.icon("target", *at + vec2(size + 9.0, -size - 5.0), 13.0, AMBER);
            }
            names.push((*i, *at, *size));
        }
        for (i, at, size) in names.into_iter().rev() {
            let b = &self.sys(g).bodies[i];
            let w = ui.width(&b.name, 12.0);
            let label = Rect::new(at.x - w * 0.5, at.y + size + 4.0, w, 12.0);
            // Companions of a planet get their names once there is room
            let host = to(sys_at[b.parent]).distance(at);
            if i != self.chosen && (taken.iter().any(|t| t.overlaps(&label)) || i > 0 && host < 26.0) || label.x + w > field.w {
                continue;
            }
            taken.push(label);
            ui.text(&b.name, at.x, label.y + 6.0, 12.0, fade(body_color(b), 0.95), Align::Center);
        }
        if self.away.is_none() {
            // The ship itself, between the bodies that are nearest to it
            let me = g.me().pos;
            let p = if self.real { me / 1.0e9 } else {
                let host = g.anchor.host;
                let b = &g.sys.bodies[host];
                let d = me - b.pos;
                let far = d.length();
                let k = if b.is_star() { (16.0 + 26.0 * (1.0 + far / (0.12 * AU)).ln()) * if host == 0 { 1.0 } else { 0.35 } } else { 1.5 + 0.75 * (far / b.radius).max(1.0).ln() };
                sys_at[host] + d.normalize_or(DVec2::X) * k
            };
            let q = to(p);
            let d = g.me().dir();
            ui.triangle(q + d * 8.0, q - d * 5.0 + d.perp() * 5.0, q - d * 5.0 - d.perp() * 5.0, INK);
            ui.circle(q, 11.0, 1.0, fade(INK, 0.6));
        }

        // Fingers: one drags, two zoom, a tap chooses
        let mut zoom = 1.0f64;
        ui.fill(Rect::new(ui.pad, ui.h - 46.0, 200.0, 34.0), BACK);
        for (n, (label, k)) in [("-", 0.6), ("+", 1.7)].into_iter().enumerate() {
            if ui.button(Rect::new(ui.pad + n as f32 * 44.0, ui.h - 46.0, 38.0, 34.0), label, false, true) {
                zoom = k;
            }
        }
        if ui.button(Rect::new(ui.pad + 88.0, ui.h - 46.0, 58.0, 34.0), "Whole", false, true) {
            self.whole(g);
        }
        if ui.button(Rect::new(ui.pad + 152.0, ui.h - 46.0, 70.0, 34.0), "Zoom to", self.follow, true) {
            self.follow = true;
            let sys = self.sys(g);
            // As close as the moons and stations of the chosen body need
            let around = (0..sys.bodies.len()).filter(|i| *i != self.chosen && sys.bodies[*i].parent == self.chosen && !sys.bodies[*i].is_ground()).map(|i| self.ring(sys, i)).fold(0.0, f64::max);
            let want = 120.0 / if around > 0.0 { around } else if self.real { sys.bodies[self.chosen].radius * 6.0 / 1.0e9 } else { 6.0 };
            self.scale = want;
        }
        if mouse_wheel().1 != 0.0 {
            zoom = if mouse_wheel().1 > 0.0 { 1.25 } else { 0.8 };
        }
        if let [a, b] = ui.fingers[..] {
            let gap = a.pos.distance(b.pos).max(20.0);
            if self.pinch > 0.0 && !a.up && !b.up {
                zoom *= (gap / self.pinch) as f64;
            }
            self.pinch = gap;
            self.drag = None;
        } else {
            self.pinch = 0.0;
        }
        self.scale = (self.scale * zoom).clamp(if self.real { 1e-5 } else { 0.3 }, if self.real { 1e6 } else { 80.0 });
        for f in ui.fingers.clone() {
            if f.down && ui.taps.contains(&f.pos) && field.contains(f.pos) && f.pos.y > 56.0 && self.pinch == 0.0 {
                self.drag = Some((f.id, f.pos, f.pos));
            }
            if let Some((id, from, last)) = self.drag.filter(|d| d.0 == f.id) {
                let moved = f.pos - last;
                if from.distance(f.pos) > 8.0 {
                    self.follow = false;
                }
                self.center -= (moved / self.scale as f32).as_dvec2();
                self.drag = Some((id, from, f.pos));
                if f.up {
                    self.drag = None;
                    if from.distance(f.pos) < 8.0 {
                        if let Some((i, ..)) = spots.iter().filter(|s| s.1.distance(f.pos) < s.2 + 20.0).min_by(|a, b| (a.1.distance(f.pos) - a.2 * 0.5).total_cmp(&(b.1.distance(f.pos) - b.2 * 0.5))) {
                            self.chosen = *i;
                        }
                    }
                }
            }
        }
    }

    /// The bodies as a tree: planets under their star, moons and stations under their planet.
    fn rows(&mut self, ui: &mut Ui, g: &Game, area: Rect) {
        let n = self.sys(g).bodies.len();
        if let Some(p) = self.list.run(ui, area, n as f32 * ROW) {
            self.chosen = ((p.y / ROW) as usize).min(n - 1);
        }
        let sys = self.sys(g);
        for (i, b) in sys.bodies.iter().enumerate() {
            let Some((y, a)) = self.list.row(area, i as f32 * ROW, ROW) else { continue };
            let mut depth = 0;
            let mut up = i;
            while up != 0 {
                up = sys.bodies[up].parent;
                depth += 1;
            }
            let x = area.x + 6.0 + depth as f32 * 20.0;
            if i == self.chosen {
                ui.fill(Rect::new(area.x, y, area.w, ROW - 3.0), fade(AMBER, 0.18 * a));
            }
            let (icon, size) = match b.kind { Kind::Star(_) => ("star", 17.0), Kind::Planet(_) => ("planet", 16.0), Kind::Moon(_) => ("moon", 15.0), Kind::Station(..) => (if b.is_ground() { "gate" } else { "station" }, 15.0) };
            let mid = y + ROW * 0.5 - 1.5;
            ui.icon(icon, vec2(x + 9.0, mid), 17.0, fade(body_color(b), a));
            ui.text(&b.name, x + 24.0, mid, size, fade(if b.is_port() { body_color(b) } else { INK }, a), Align::Left);
            if self.away.is_none() {
                if g.target == Some(Target::Body(i)) {
                    ui.icon("target", vec2(x + 36.0 + ui.width(&b.name, size), mid), 14.0, fade(AMBER, a));
                }
                ui.text(&distance(b.pos.distance(g.me().pos)), area.x + area.w - 14.0, mid, 14.0, fade(DIM, a), Align::Right);
            } else if i > 0 {
                ui.text(&distance(b.orbit), area.x + area.w - 14.0, mid, 14.0, fade(DIM, a), Align::Right);
            }
        }
    }
}

pub struct Map {
    center: Vec2, scale: f32, chosen: usize, drag: Option<(u64, Vec2, Vec2)>, pinch: f32, note: String,
    /// The Milky Way bent to the scale of the map and as it really is, unpacked on another thread.
    back: Vec<Texture2D>, pub ready: bool, loading: Receiver<(usize, Vec<u8>)>,
}

impl Map {
    pub fn new(g: &Game) -> Map {
        let (tx, loading) = channel();
        std::thread::spawn(move || for name in ["map", "galaxy"] {
            if let Some(p) = art::picture(name, 1024) {
                // The map may have been closed in the meantime
                let _ = tx.send(p);
            }
        });
        Map { center: g.galaxy.stars[g.here].pos, scale: 9.0, chosen: g.course.unwrap_or(g.here), drag: None, pinch: 0.0, note: String::new(), back: vec![], ready: false, loading }
    }
    pub fn view(mut self, center: Vec2, scale: f32) -> Map {
        (self.center, self.scale) = (center, scale);
        self
    }

    pub fn draw(&mut self, ui: &mut Ui, g: &mut Game, r: &Render) -> Go {
        match self.loading.try_recv() {
            Ok((n, px)) => self.back.push(upload(n, &px)),
            Err(TryRecvError::Disconnected) => self.ready = true,
            Err(TryRecvError::Empty) => {}
        }
        let wide = 236.0;
        let mid = vec2((ui.w - ui.pad - wide) * 0.5, ui.h * 0.5);
        let at = |p: Vec2, m: &Map| mid + (p - m.center) * m.scale;
        if let Some(t) = self.back.first() {
            let (a, side) = (at(Vec2::splat(-260.0), self) * ui.s, 520.0 * self.scale * ui.s);
            draw_texture_ex(t, a.x, a.y, Color::new(0.62, 0.68, 0.85, 1.0), DrawTextureParams { dest_size: Some(vec2(side, side)), ..Default::default() });
        }
        let stars = &g.galaxy.stars;
        let here = at(stars[g.here].pos, self);
        ui.circle(here, g.range() * self.scale, 1.2, fade(TEAL, 0.45));
        ui.disc(here, g.range() * self.scale, fade(TEAL, 0.05));
        let mut from = here;
        for (n, i) in g.path.iter().enumerate() {
            let to = at(stars[*i].pos, self);
            ui.line(from, to, if n == 0 { 2.0 } else { 1.4 }, fade(AMBER, if n == 0 { 1.0 } else { 0.6 }));
            from = to;
        }

        let first = |i: usize| i == g.here || self.chosen == i || g.route == Some(i) || g.course == Some(i);
        let con = stars[self.chosen].con;
        let edge = Rect::new(-20.0, -20.0, ui.w - wide - ui.pad + 20.0, ui.h + 40.0);
        let mut seen: Vec<(usize, Vec2)> = (0..stars.len()).map(|i| (i, at(stars[i].pos, self))).filter(|(_, p)| edge.contains(*p)).collect();
        // Stars shrink when the whole Galaxy is in view
        let k = (self.scale / 6.0).clamp(0.45, 1.0);
        let mut marks = vec![];
        for (i, p) in &seen {
            let s = &stars[*i];
            let c = s.color();
            if let Some(glow) = s.nebula() {
                marks.push((art::SMOKE, *p * ui.s, 58.0 * k * ui.s, light(glow, 0.55)));
                marks.push((art::GLOW, *p * ui.s, 64.0 * k * ui.s, light(glow, 0.5)));
            }
            // Stars without a name are only dots until the map is close
            if s.made && self.scale < 2.2 {
                marks.push((art::GLOW, *p * ui.s, 13.0 * k * ui.s, light(c, 0.75)));
                continue;
            }
            let big = if s.giant || s.magnitude < 1.0 { 1.35 } else if s.made { 0.8 } else { 1.0 };
            marks.push((art::GLOW, *p * ui.s, 26.0 * k * big * ui.s, light(c, 0.8)));
            marks.push((art::DOT, *p * ui.s, 6.4 * k * big * ui.s, ink(c, 1.0)));
            if s.stations > 0 && self.scale > 3.0 {
                marks.push((art::RING, *p * ui.s, 13.0 * k * big * ui.s, light(s.owner.color(), 0.9)));
            }
            if !con.is_empty() && s.con == con {
                marks.push((art::RING, *p * ui.s, 20.0 * k * big * ui.s, light([0.55, 0.75, 1.0], 0.55)));
            }
        }
        r.marks(&marks);
        ui.circle(here, 11.0, 1.6, TEAL);
        ui.circle(at(stars[self.chosen].pos, self), 13.0, 1.8, AMBER);
        // Names that would overlap are left out; the famous and the inhabited come first
        seen.sort_by(|a, b| {
            let rank = |i: usize| (!first(i), if stars[i].class == Class::Supermassive { -99.0 } else if !stars[i].made && stars[i].class.is_compact() { 3.0 } else { stars[i].magnitude + if stars[i].made { 9.0 } else { 0.0 } + if stars[i].stations > 0 { 0.0 } else { 3.0 } });
            let (a, b) = (rank(a.0), rank(b.0));
            a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
        });
        // Nothing is written across the inset, the ship or the chosen star
        let mut taken = vec![Rect::new(0.0, ui.h - 130.0, ui.pad + 120.0, 130.0)];
        taken.extend([here, at(stars[self.chosen].pos, self)].map(|p| Rect::new(p.x - 9.0, p.y - 9.0, 18.0, 18.0)));
        let most = 12 + (self.scale * 8.0) as usize;
        for (i, p) in &seen {
            if taken.len() > most {
                break;
            }
            let w = ui.width(&stars[*i].name, 12.0);
            let label = Rect::new(p.x - w * 0.5 - 2.0, p.y + 11.0, w + 4.0, 12.0);
            let quiet = stars[*i].made && self.scale < 7.0 && !first(*i);
            if !quiet && !taken.iter().any(|t| t.overlaps(&label)) {
                taken.push(label);
                ui.text(&stars[*i].name, p.x, p.y + 17.0, 12.0, fade(INK, if first(*i) { 1.0 } else { 0.8 }), Align::Center);
            }
        }

        // Where all this lies in the real Milky Way, 100,000 light years across
        if let Some(t) = self.back.get(1) {
            let a = Rect::new(ui.pad, ui.h - 128.0, 118.0, 118.0);
            draw_texture_ex(t, a.x * ui.s, a.y * ui.s, WHITE, DrawTextureParams { dest_size: Some(vec2(a.w, a.h) * ui.s), ..Default::default() });
            ui.frame(a, fade(TEAL, 0.35));
            let spot = |s: &Star| {
                let ly = if s.pos.length() <= 30.0 { s.pos.length() } else { 30.0 * (s.pos.length() / 30.0 - 1.0).exp() };
                vec2(a.x, a.y) + (vec2(0.5, 0.767) + s.pos.normalize_or_zero() * ly / 100_000.0) * a.w
            };
            let (me, goal) = (spot(&stars[g.here]), spot(&stars[self.chosen]));
            ui.circle(me, 3.5, 1.2, TEAL);
            if goal.distance(me) > 2.0 {
                ui.circle(goal, 3.5, 1.2, AMBER);
            }
            ui.text("Milky Way, true scale", a.x + a.w * 0.5, a.y + 8.0, 10.0, INK, Align::Center);
        }

        let mut go = Go::Stay;
        let side = Rect::new(ui.w - ui.pad - wide, 10.0, wide, ui.h - 20.0);
        ui.fill(side, Color { a: 0.75, ..BACK });
        ui.panel(side);
        let (x, w) = (side.x + 14.0, wide - 28.0);
        let i = self.chosen;
        let s = stars[i].clone();
        let shrunk = |ui: &Ui, t: &str, size: f32| size * (w / ui.width(t, size)).min(1.0);
        ui.text(&s.name, x, 30.0, shrunk(ui, &s.name, 24.0), INK, Align::Left);
        let area = g.galaxy.figure(s.con).map(|f| f.name);
        let title = match area { Some(c) if s.designation != s.name => format!("{}, in {c}", s.designation), Some(c) => format!("In {c}"), None => s.designation.to_string() };
        ui.text(&title, x, 50.0, shrunk(ui, &title, 14.0), TEAL, Align::Left);
        let class = format!("{} ({})", s.describe(), s.spectrum);
        let far = if s.con.is_empty() { "Home of humanity".into() } else { format!("{} from Sol", light_years(s.ly)) };
        let port = match s.stations { 0 => "No stations".into(), 1 => "1 station".into(), n => format!("{n} stations") };
        let mates: Vec<_> = s.mates.iter().map(|m| m.0.as_str()).collect();
        let mut y = 67.0;
        if !s.note.is_empty() {
            y = ui.wrap(s.note, x, y, w, 12.5, INK);
        }
        let mut rows = vec![(class, DIM), (far, DIM), (format!("{port}, {}", danger(s.danger)), if s.danger > 1 { ALERT } else { DIM })];
        if s.stations > 0 {
            rows.push((format!("{} space", s.owner.name()), paint(s.owner.color())));
        }
        // Ships with a harbour on board travel on a known timetable
        let epoch = g.now();
        for (when, e) in [("is here", epoch), ("comes next", epoch + 1)] {
            for n in g.galaxy.visitors(i, e) {
                let c = &g.galaxy.carriers[n];
                rows.push((format!("{} {} {when}", c.port.name(), c.name), AMBER));
            }
        }
        if !s.class.scoopable() {
            rows.push(("No fuel to scoop".into(), ALERT));
        }
        if !mates.is_empty() {
            rows.push((format!("With {}", mates.join(", ")), DIM));
        }
        for (t, c) in &rows {
            ui.text(t, x, y, shrunk(ui, t, 13.0), *c, Align::Left);
            y += 14.5;
        }
        if let Some(f) = g.galaxy.figure(s.con) {
            sky_view(ui, r, &g.galaxy, f, i, Rect::new(x, y.max(142.0), w, 255.0 - y.max(142.0)));
        }
        if i != g.here {
            if ui.icon_button(Rect::new(x, 262.0, w * 0.56, 34.0), "jump", "Plot route", true, true) {
                self.note = match g.plot(i) {
                    Some(1) => "1 jump".into(),
                    Some(n) => format!("{n} jumps"),
                    None => "Beyond the reach of this ship".into(),
                };
            }
        } else if g.stranded() && ui.button(Rect::new(x, 262.0, w, 34.0), "Call fuel rescue", true, true) {
            g.rescue();
        }
        if ui.icon_button(if i == g.here && g.stranded() { Rect::new(x, 226.0, w, 30.0) } else if i == g.here { Rect::new(x, 262.0, w, 34.0) } else { Rect::new(x + w * 0.58, 262.0, w * 0.42, 34.0) }, "orrery", "System", i == g.here, true) {
            go = Go::System(i);
        }
        let hop = g.route.map(|to| g.jump_cost(g.galaxy.distance(g.here, to)));
        let status = match hop { Some(c) if self.note.is_empty() => format!("Next jump uses {c:.1} of {:.1} t", g.fuel), Some(c) => format!("{}, next uses {c:.1} of {:.1} t", self.note, g.fuel), None => self.note.clone() };
        ui.text(&status, x, 308.0, shrunk(ui, &status, 13.5), if hop.is_some_and(|c| c > g.fuel) { ALERT } else { AMBER }, Align::Left);
        let unit = (w - 12.0) / 3.0;
        let mut zoom = 1.0;
        for (n, (label, k)) in [("-", 0.7), ("+", 1.43)].into_iter().enumerate() {
            if ui.button(Rect::new(x + n as f32 * (unit + 6.0), 320.0, unit, 28.0), label, false, true) {
                zoom = k;
            }
        }
        if ui.button(Rect::new(x + 2.0 * (unit + 6.0), 320.0, unit, 28.0), "My ship", false, true) {
            (self.center, self.scale, self.chosen) = (g.galaxy.stars[g.here].pos, 9.0, g.here);
        }
        if ui.button(Rect::new(x, 353.0, w, 30.0), "Close", false, true) || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::M) {
            go = Go::Close;
        }
        if mouse_wheel().1 != 0.0 {
            zoom = if mouse_wheel().1 > 0.0 { 1.2 } else { 0.83 };
        }

        // Two fingers zoom, one finger drags, a tap chooses
        if let [a, b] = ui.fingers[..] {
            let gap = a.pos.distance(b.pos).max(20.0);
            if self.pinch > 0.0 && !a.up && !b.up {
                zoom *= gap / self.pinch;
            }
            self.pinch = gap;
            self.drag = None;
        } else {
            self.pinch = 0.0;
        }
        self.scale = (self.scale * zoom).clamp(0.75, 26.0);
        for f in ui.fingers.clone() {
            if f.down && !side.contains(f.pos) && self.pinch == 0.0 {
                self.drag = Some((f.id, f.pos, f.pos));
            }
            if let Some((id, from, last)) = self.drag.filter(|d| d.0 == f.id) {
                self.center = (self.center - (f.pos - last) / self.scale).clamp(Vec2::splat(-270.0), Vec2::splat(270.0));
                self.drag = Some((id, from, f.pos));
                if f.up {
                    self.drag = None;
                    if from.distance(f.pos) < 8.0 {
                        let p = self.center + (f.pos - mid) / self.scale;
                        let best = g.galaxy.stars.iter().enumerate().min_by(|a, b| a.1.pos.distance(p).total_cmp(&b.1.pos.distance(p)));
                        if let Some((i, _)) = best.filter(|(_, s)| s.pos.distance(p) * self.scale < 26.0) {
                            self.chosen = i;
                            self.note.clear();
                        }
                    }
                }
            }
        }
        go
    }
}

/// The constellation as it looks in the night sky of Earth, with the chosen star marked.
fn sky_view(ui: &Ui, r: &Render, g: &Galaxy, f: &Figure, chosen: usize, area: Rect) {
    ui.fill(area, Color::new(0.0, 0.02, 0.05, 0.7));
    let dir = |p: Vec2| { let (a, d) = (p.x.to_radians(), p.y.to_radians()); vec3(d.cos() * a.cos(), d.cos() * a.sin(), d.sin()) };
    let near: Vec<usize> = (0..g.stars.len()).filter(|i| g.stars[*i].con == f.con && (!g.stars[*i].made || *i == chosen)).collect();
    let mid = f.lines.iter().flatten().chain(near.iter().map(|i| &g.stars[*i].sky)).map(|p| dir(*p)).sum::<Vec3>().normalize_or_zero();
    // Stereographic projection around the middle; east is left, because we look up from the ground
    let east = vec3(-mid.y, mid.x, 0.0).normalize_or_zero();
    let north = mid.cross(east);
    let flat = |p: Vec2| { let v = dir(p); vec2(-v.dot(east), -v.dot(north)) / (1.0 + v.dot(mid)).max(0.1) };
    let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
    for p in f.lines.iter().flatten().copied().chain(near.iter().map(|i| g.stars[*i].sky)) {
        (low, high) = (low.min(flat(p)), high.max(flat(p)));
    }
    let size = (high - low).max(Vec2::splat(0.01));
    let k = ((area.w - 24.0) / size.x).min((area.h - 32.0) / size.y);
    let at = |p: Vec2| (flat(p) - (low + high) * 0.5) * k + vec2(area.x + area.w * 0.5, area.y + (area.h - 14.0) * 0.5);
    for line in &f.lines {
        for w in line.windows(2) {
            ui.line(at(w[0]), at(w[1]), 1.0, fade(TEAL, 0.45));
        }
    }
    let marks: Vec<_> = near.iter().map(|i| {
        let s = &g.stars[*i];
        (art::GLOW, at(s.sky) * ui.s, (22.0 - s.magnitude * 2.2).clamp(7.0, 24.0) * ui.s, light(s.color(), 1.0))
    }).collect();
    r.marks(&marks);
    ui.circle(at(g.stars[chosen].sky), 7.0, 1.4, AMBER);
    ui.text(&format!("{} seen from Earth", f.name), area.x + area.w * 0.5, area.y + area.h - 8.0, 11.0, DIM, Align::Center);
}

#[derive(PartialEq)]
pub enum After { Stay, Share, Close }

pub fn report(ui: &mut Ui, r: &Report) -> After {
    ui.fill(Rect::new(0.0, 0.0, ui.w, ui.h), Color::new(0.01, 0.03, 0.05, 0.75));
    let all = Rect::new(ui.w * 0.5 - 250.0, 14.0, 500.0, ui.h - 28.0);
    ui.panel(all);
    ui.text(&format!("Result: {}", r.verdict), all.x + 22.0, 44.0, 28.0, AMBER, Align::Left);
    for (i, l) in r.lines.iter().enumerate() {
        let size = 16.0 * ((all.w - 44.0) / ui.width(l, 16.0)).min(1.0);
        ui.text(l, all.x + 22.0, 80.0 + i as f32 * 25.0, size, if (4..7).contains(&i) { INK } else { DIM }, Align::Left);
    }
    if ui.button(Rect::new(all.x + 22.0, ui.h - 66.0, 222.0, 38.0), "Share report", true, true) {
        return After::Share;
    }
    if ui.button(Rect::new(all.x + 256.0, ui.h - 66.0, 222.0, 38.0), "Done", false, true) { After::Close } else { After::Stay }
}

/// Whether the ship is in a station.
pub fn docked(g: &Game) -> bool {
    matches!(g.mode, Mode::Docked(_))
}
