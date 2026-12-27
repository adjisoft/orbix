//! Touch and keyboard controls, and everything shown on the screen in flight, on the ground and on foot inside.
//!
//! The instruments are rings around the ship, the buttons are slices of a ring around the right thumb, and everything
//! else waits in the devices of the pilot, see `device.rs`. The rest of the screen belongs to space.

use crate::comms::Channel;
use crate::arms::{Arm, Side};
use crate::deck::{Deck, Room, Site, Use};
use crate::social::Ask;
use crate::device::{Gear, Kind as Screen};
use crate::economy::GOODS;
use crate::faces::face;
use crate::galaxy::{Body, Kind};
use crate::game::{self, Game, Input, Mode, Target, WARPS};
use crate::land::DESCENT;
use crate::voyage::PACES;
use crate::physics;
use crate::render::{blip, Render};
use crate::ship::{Ctrl, Team};
use crate::ui::*;
use macroquad::prelude::*;

const STICK: f32 = 50.0;
/// Radius of the instrument ring around the ship.
const RING: f32 = 88.0;

#[derive(Default)]
pub struct Controls {
    /// Finger, where it began, and where it is now.
    stick: Option<(u64, Vec2, Vec2)>,
    slide: Option<u64>,
    fire: Option<u64>,
    pub throttle: f32,
    /// Watch, phone, tablet or the ship's computer: everything that has no button of its own.
    pub gear: Gear,
    /// The list of orbital elements is open.
    pub orbit: bool,
    /// On the own ship: close to the pilot, instead of the whole ship at once.
    pub near: bool,
    /// The room that was tapped last.
    pub room: Option<usize>,
    /// A finger that may become a tap on a room: which, where and when.
    press: Option<(u64, Vec2, f64)>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Action { None, Nav, Map, Ship, Page(usize), Panel(usize), World, Plan }

/// What the devices can do besides their own apps.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Order { Roam,  Dock, Land, Hail, Warp, Ship, System, Galaxy, World, Plan, Assist, Walk, Launch, Undock, Helm, Ride, Outside, Closer, Crew, Drop, Panel(usize) }

pub(crate) struct Slice { pub order: Order, pub icon: &'static str, pub label: String, pub on: bool, pub ready: bool }

fn rad(d: f32) -> f32 {
    d.to_radians()
}

/// Buttons around the right thumb: middle, and the slices of the ring around it from bottom left to top right.
struct Thumb { mid: Vec2, stick: Vec2 }
const PETAL: (f32, f32) = (45.0, 89.0);

fn thumb(ui: &Ui) -> Thumb {
    Thumb { mid: vec2(ui.w - ui.pad - 46.0, ui.h - 52.0), stick: vec2(ui.pad + 104.0, ui.h - 94.0) }
}
/// Slice number `i` of four.
fn petal(i: usize) -> (f32, f32) {
    (rad(154.0 + i as f32 * 35.5), rad(154.0 + (i + 1) as f32 * 35.5))
}
/// The throttle bends around the stick: from full reverse at the bottom to full power at the top.
const GAS: (f32, f32) = (138.0, 296.0);
const GAS_AT: f32 = 78.0;
fn gas(t: f32) -> f32 {
    rad(GAS.0 + (t + 0.3) / 1.3 * (GAS.1 - GAS.0))
}
fn dial_place(ui: &Ui) -> Vec2 {
    vec2(ui.w - ui.pad - 26.0, 34.0)
}

/// Everything that a device can do at this moment. All maps lie behind one entry: which one opens first depends on where the
/// pilot is, and from there one gets to the others.
pub(crate) fn orders(g: &Game) -> Vec<Slice> {
    let s = |order, icon, label: &str, on, ready| Slice { order, icon, label: label.to_string(), on, ready };
    let calm = g.life.talk.is_none();
    let ship = s(Order::Ship, "computers", "Ship", false, true);
    let ground = match g.mode { Mode::Surface(_) | Mode::Trek(_) => true, Mode::Docked(i) => g.sys.bodies[i].is_ground(), _ => false };
    let maps = if ground { s(Order::World, "region", "Maps", false, true) } else { s(Order::System, "orrery", "Maps", false, true) };
    match g.mode {
        Mode::Surface(_) => {
            let launch = g.land.as_ref().is_some_and(|l| l.at_ship() && l.on_foot);
            let gate = g.land.as_ref().is_some_and(|l| l.gate.is_some());
            vec![s(Order::Launch, if gate { "gate" } else { "launch" }, if gate { "Enter" } else { "Launch" }, false, launch), ship, maps]
        }
        Mode::Trek(_) => vec![ship, maps],
        Mode::Docked(_) => {
            let mut v = vec![s(Order::Undock, "undock", "Undock", true, true)];
            for (i, (icon, name)) in crate::menu::TABS.into_iter().enumerate() {
                v.push(s(Order::Panel(i), icon, name, false, true));
            }
            if g.passage().is_some() {
                v.push(s(Order::Ride, "jump", "Passage", false, true));
            }
            if ground {
                v.push(s(Order::Outside, "gate", "Outside", false, true));
            }
            v.extend([ship, s(Order::Plan, "plan", "Plan", false, true), maps]);
            v
        }
        _ if g.deck.is_some() => {
            let hurt = g.wounds.iter().any(|w| w.any());
            let mut v = vec![s(Order::Closer, "scan", "Zoom", false, true), s(Order::Crew, "mod_repair", "Repair", hurt, hurt), ship, s(Order::Plan, "plan", "Plan", false, true), maps];
            v.push(if g.mode == Mode::Cruise { s(Order::Drop, "drop", "Drop out", false, true) } else { s(Order::Helm, "cruise", "Helm", true, true) });
            v
        }
        Mode::Roam => vec![s(Order::Drop, "drop", "Drop out", true, true), ship, maps],
        _ => {
            let normal = g.mode == Mode::Normal;
            vec![
                s(Order::Dock, "dock", if g.autodock { "Cancel" } else { "Dock" }, g.autodock, normal && g.station_near().is_some()),
                ship,
                maps,
                s(Order::Land, "land", "Land", false, normal && g.landable().is_some()),
                s(Order::Hail, "comms", "Hail", false, normal && calm && g.listener().is_some() && g.life.incoming.is_none()),
                s(Order::Warp, "warp", &format!("Time x{}", thousands(WARPS[g.warp] as i64)), g.warp > 0, normal && (g.warp > 0 || g.can_hurry())),
                s(Order::Assist, "assist", "Assist", g.me().assist, normal),
                s(Order::Roam, "roam", "Free flight", false, g.can_roam().is_ok()),
                s(Order::Walk, "crew", "Walk", g.wounds.iter().any(|w| w.any()), normal),
            ]
        }
    }
}
fn middle(ui: &Ui) -> Vec2 {
    vec2(ui.w * 0.5, ui.h * 0.5)
}

/// The one or two things that matter right here, offered below the ship.
fn offers(g: &Game) -> Vec<(Order, &'static str, String, bool)> {
    let mut v = vec![];
    // The conversation needs the attention
    if g.mode != Mode::Normal || g.life.talk.is_some() || g.deck.is_some() {
        return v;
    }
    if g.station_near().is_some() {
        v.push((Order::Dock, "dock", if g.autodock { "Cancel docking".into() } else { "Dock".into() }, g.autodock));
    }
    if g.warp > 0 {
        v.push((Order::Warp, "warp", format!("Time x{}", thousands(WARPS[g.warp] as i64)), true));
    }
    if let Some(i) = g.landable() {
        // First the place, then the landing
        let site = g.site.filter(|s| s.0 == i).and_then(|s| g.regions_of(i).get(s.1).map(|r| r.name.clone()));
        v.push(match site { Some(name) => (Order::Land, "land", format!("Land: {name}"), false), None => (Order::World, "region", format!("Map of {}", g.sys.bodies[i].name), false) });
    }
    if v.len() < 2 && g.can_roam().is_ok() && g.me().quiet > 6.0 && !g.autodock && g.charge.is_none() {
        v.push((Order::Roam, "roam", "Free flight".into(), false));
    }
    v.truncate(3);
    v
}
/// In free flight: the next body on the sensors, the nearest first.
fn next_sight(g: &mut Game) {
    let list: Vec<usize> = g.sights().iter().map(|s| s.0).take(9).collect();
    let now = match g.target { Some(Target::Body(i)) => list.iter().position(|k| *k == i), _ => None };
    if let Some(i) = list.get(now.map_or(0, |n| (n + 1) % list.len().max(1))) {
        g.target = Some(Target::Body(*i));
    }
}
fn offer_rect(ui: &Ui, i: usize, n: usize) -> Rect {
    let w = 128.0;
    Rect::new(ui.w * 0.5 - n as f32 * (w + 6.0) * 0.5 + i as f32 * (w + 6.0), ui.h - 44.0, w, 30.0)
}

impl Controls {
    fn throttle_at(mid: Vec2, p: Vec2) -> f32 {
        let a = (p - mid).to_angle().to_degrees().rem_euclid(360.0);
        // On the far side of the ring the nearer end counts
        let a = if a > GAS.1 + 101.0 || a < GAS.0 - 101.0 { GAS.0 } else { a.clamp(GAS.0, GAS.1) };
        let t = (a - GAS.0) / (GAS.1 - GAS.0) * 1.3 - 0.3;
        // Stopping must be easy: anything near zero counts as zero
        if t.abs() < 0.07 { 0.0 } else if t > 0.97 { 1.0 } else { t }
    }
    fn grip(&mut self, ui: &Ui, f: &Finger) {
        if let Some((id, from, now)) = &mut self.stick {
            if *id == f.id {
                *now = f.pos;
                // The base of the stick is dragged along, so turning back stays quick
                let d = *now - *from;
                if d.length() > STICK {
                    *from = *now - d.normalize() * STICK;
                }
            }
        }
        let held = |id: u64| ui.fingers.iter().any(|f| f.id == id && !f.up);
        self.stick = self.stick.filter(|s| held(s.0));
        self.slide = self.slide.filter(|s| held(*s));
        self.fire = self.fire.filter(|s| held(*s));
    }
    /// Direction and strength of the stick.
    fn lean(&self) -> Option<(f32, f32)> {
        let (_, from, now) = self.stick?;
        let d = now - from;
        (d.length() > 9.0).then(|| (d.to_angle(), (d.length() / STICK).min(1.0)))
    }
    fn release(&mut self) {
        (self.stick, self.slide, self.fire) = (None, None, None);
    }

    /// Carries out an order from a device or a key.
    pub(crate) fn obey(&mut self, g: &mut Game, o: Order) -> Action {
        match o {
            Order::Dock => g.request_dock(),
            Order::Land => {
                // Without a landing site the map asks for one
                if g.landable().is_some_and(|i| g.site.is_none_or(|s| s.0 != i)) {
                    return Action::World;
                }
                g.request_land();
            }
            Order::Hail => g.hail(),
            Order::Warp => g.hurry(),
            Order::Assist => {
                let on = !g.ships[0].assist;
                g.ships[0].assist = on;
                g.say(if on { "Flight assist on" } else { "Flight assist off: only Newton steers now" });
            }
            Order::Walk => g.rise(),
            Order::Helm => g.take_helm(),
            Order::Outside => g.go_out(),
            Order::Closer => self.near = !self.near,
            Order::Roam => g.roam(),
            Order::Drop => g.engage(),
            Order::Crew => {
                let n = g.all_hands();
                g.say(match n { 0 => "Nothing needs repair".to_string(), 1 => "One of the crew is on the way".into(), n => format!("{n} of the crew are on their way") });
            }
            Order::World => return Action::World,
            Order::Plan => return Action::Plan,
            Order::Launch => g.launch(),
            Order::Undock => g.undock(),
            Order::Ride => g.ride(),
            Order::Ship => return Action::Ship,
            Order::System => return Action::Nav,
            Order::Galaxy => return Action::Map,
            Order::Panel(i) => return Action::Panel(i),
        }
        Action::None
    }
    /// The keys that work wherever the ship is under control.
    fn keys(&mut self, g: &mut Game) -> Action {
        for (key, o) in [(KeyCode::C, Order::Ship), (KeyCode::N, Order::System), (KeyCode::M, Order::Galaxy)] {
            if is_key_pressed(key) {
                return self.obey(g, o);
            }
        }
        if is_key_pressed(KeyCode::G) {
            self.gear.toggle(g);
        }
        Action::None
    }

    pub fn read(&mut self, ui: &mut Ui, g: &mut Game, r: &Render) -> (Input, Action) {
        let l = thumb(ui);
        if !matches!(g.mode, Mode::Normal | Mode::Surface(_) | Mode::Trek(_) | Mode::Roam) && g.deck.is_none() {
            // Nothing can be controlled in the tunnel or after being destroyed
            self.release();
            self.gear.open = false;
            return (Input::default(), Action::None);
        }
        if ui.on_slice(l.mid, PETAL, petal(3)) {
            self.gear.toggle(g);
        }
        // A device takes the touches on it before anything below gets them
        let whole = self.gear.hold(ui, g);
        let mut action = if self.gear.typing() { Action::None } else { self.keys(g) };
        if whole {
            // The large screens need both hands: the ship keeps its course meanwhile
            self.release();
            let mut input = Input::default();
            if g.deck.is_none() && matches!(g.mode, Mode::Normal | Mode::Roam) { input.ctrl.throttle = self.throttle }
            return (input, action);
        }
        if g.deck.is_some() {
            return self.stroll(ui, g, r, action);
        }
        if let Mode::Surface(_) = g.mode {
            return (self.walk(ui, g, r), action);
        }
        if let Mode::Trek(_) = g.mode {
            self.release();
            if ui.tapped_circle(l.mid, PETAL.0) || is_key_pressed(KeyCode::Space) {
                if let Some(t) = &mut g.trek {
                    t.fast = !t.fast;
                }
            }
            return (Input::default(), action);
        }

        let roams = g.mode == Mode::Roam;
        let mut c = Ctrl::default();
        let list = offers(g);
        for (i, (o, ..)) in list.iter().enumerate() {
            if ui.tapped(offer_rect(ui, i, list.len())) {
                action = self.obey(g, *o);
            }
        }
        for (key, o) in [(KeyCode::E, Order::Dock), (KeyCode::L, Order::Land), (KeyCode::H, Order::Hail), (KeyCode::Tab, Order::Warp), (KeyCode::Z, Order::Assist), (KeyCode::B, Order::Walk)] {
            if is_key_pressed(key) && orders(g).iter().any(|s| s.order == o && s.ready) {
                action = self.obey(g, o);
            }
        }
        for i in 0..3 {
            if is_key_pressed([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3][i]) {
                g.ships[0].shift_power(i);
            }
        }
        if ui.tapped_circle(dial_place(ui), 30.0) {
            self.orbit = !self.orbit;
        }
        if roams {
            if ui.tapped_circle(l.mid, PETAL.0) || is_key_pressed(KeyCode::Space) {
                g.engage();
                return (Input::default(), action);
            }
            if ui.on_slice(l.mid, PETAL, petal(0)) || is_key_pressed(KeyCode::X) {
                // Back to the slowest speed of the drive, for a careful look around
                self.throttle = if self.throttle > 0.3 { 0.25 } else { 1.0 };
            }
            if ui.on_slice(l.mid, PETAL, petal(1)) || is_key_pressed(KeyCode::T) {
                next_sight(g);
            }
            if ui.on_slice(l.mid, PETAL, petal(2)) || is_key_pressed(KeyCode::F) {
                // Out of free flight and on to the target by itself
                if g.target.is_none() { next_sight(g) }
                g.roam_stop();
                if g.can_roam().is_ok() { g.engage() }
                return (Input::default(), action);
            }
        } else {
        c.boost = ui.on_slice(l.mid, PETAL, petal(0)) || is_key_pressed(KeyCode::LeftShift);
        if ui.on_slice(l.mid, PETAL, petal(1)) || is_key_pressed(KeyCode::T) {
            g.next_target();
        }
        if is_key_pressed(KeyCode::O) {
            action = self.obey(g, Order::Roam);
        }
        if ui.on_slice(l.mid, PETAL, petal(2)) || is_key_pressed(KeyCode::F) {
            g.engage();
        }
        }

        for f in ui.fingers.clone() {
            if f.down && ui.taps.contains(&f.pos) {
                let far = f.pos.distance(l.stick);
                let turn = (f.pos - l.stick).to_angle().to_degrees().rem_euclid(360.0);
                if (62.0..104.0).contains(&far) && (GAS.0 - 14.0..GAS.1 + 14.0).contains(&turn) {
                    self.slide = Some(f.id);
                } else if f.pos.distance(l.mid) < PETAL.0 {
                    self.fire = Some(f.id);
                } else if let Some(t) = pick(ui, g, r, f.pos) {
                    g.target = Some(t);
                } else if f.pos.x < ui.w * 0.45 && f.pos.y > 80.0 {
                    self.stick = Some((f.id, f.pos, f.pos));
                }
            }
            if self.slide == Some(f.id) {
                self.throttle = Controls::throttle_at(l.stick, f.pos);
            }
            self.grip(ui, &f);
        }
        if ui.fingers.is_empty() {
            self.release();
        }

        let mut steering = false;
        if let Some((a, _)) = self.lean() {
            c.aim = Some(a);
            steering = true;
        }
        let turn = axis([KeyCode::A, KeyCode::Left], [KeyCode::D, KeyCode::Right]);
        if turn != 0.0 {
            c.turn = turn;
            steering = true;
        }
        let push = axis([KeyCode::S, KeyCode::Down], [KeyCode::W, KeyCode::Up]);
        self.throttle = (self.throttle + push * get_frame_time() * 0.9).clamp(-0.3, 1.0);
        c.throttle = self.throttle;
        c.fire = self.fire.is_some() || is_key_down(KeyCode::Space);
        (Input { ctrl: c, push: 0.0, steering }, action)
    }

    /// The stick or the keys as a direction to walk in.
    fn legs(&mut self, ui: &Ui) -> Input {
        for f in ui.fingers.clone() {
            if f.down && ui.taps.contains(&f.pos) && f.pos.x < ui.w * 0.5 && f.pos.y > 80.0 {
                self.stick = Some((f.id, f.pos, f.pos));
            }
            self.grip(ui, &f);
        }
        if ui.fingers.is_empty() {
            self.stick = None;
        }
        let mut input = Input::default();
        let keys = vec2(axis([KeyCode::A, KeyCode::Left], [KeyCode::D, KeyCode::Right]), axis([KeyCode::W, KeyCode::Up], [KeyCode::S, KeyCode::Down]));
        if let Some((a, k)) = self.lean() {
            (input.ctrl.aim, input.push, input.steering) = (Some(a), k, true);
        } else if keys != Vec2::ZERO {
            (input.ctrl.aim, input.push, input.steering) = (Some(keys.to_angle()), 1.0, true);
        }
        input
    }

    /// Inside a station or the own ship: walk, use what is at hand, fight, and give orders to the crew.
    fn stroll(&mut self, ui: &mut Ui, g: &mut Game, r: &Render, mut action: Action) -> (Input, Action) {
        let l = thumb(ui);
        let (main, around) = keys(g);
        let mut pressed = vec![];
        if ui.tapped_circle(l.mid, PETAL.0) {
            pressed.push(main.0);
        }
        for (i, k) in around.iter().enumerate() {
            if let Some((k, ..)) = k.as_ref().filter(|_| ui.on_slice(l.mid, PETAL, petal(i))) {
                pressed.push(*k);
            }
        }
        for (key, k) in [(KeyCode::Space, main.0), (KeyCode::X, Press::Attack), (KeyCode::Q, Press::Swap), (KeyCode::Tab, Press::Pace), (KeyCode::T, Press::Wait), (KeyCode::F, Press::Drop)] {
            if is_key_pressed(key) && (k == main.0 || around.iter().flatten().any(|a| a.0 == k)) {
                pressed.push(k);
            }
        }
        // The large button keeps striking while it is held
        if main.0 == Press::Attack && (ui.fingers.iter().any(|f| f.pos.distance(l.mid) < PETAL.0) || is_key_down(KeyCode::Space)) {
            pressed.push(Press::Attack);
        }

        let own = g.deck.as_ref().is_some_and(|d| matches!(d.site, Site::Own(..)));
        let desk = g.deck.as_ref().and_then(|d| d.at_hand().map(|i| (d.desks[i].what, d.desks[i].pos)));
        // Talking to somebody: the answers are buttons on the card
        if let Some(d) = g.deck.as_mut().filter(|d| d.social.meeting.is_some()) {
            let help = d.social.meeting.as_ref().and_then(|m| m.help);
            if let Some((ask, _, _)) = answers(ui, help, !own).into_iter().find(|a| ui.tapped(a.2)) {
                d.ask(ask);
            }
            ui.tapped(talk_card(ui));
        }
        // A tap on somebody near starts a talk as well
        let other = g.deck.as_ref().filter(|d| d.social.meeting.is_none()).and_then(|d| d.neighbour().map(|i| (i, d.folk[i].pos)));
        if let Some((who, _)) = other.filter(|(_, p)| r.indoors(*p).is_some_and(|p| ui.tapped_circle(p * r.upscale() / ui.s, 26.0))) {
            if let Some(d) = &mut g.deck { d.address(who) }
        }
        let tapped = desk.is_some_and(|(_, p)| r.indoors(p).is_some_and(|p| ui.tapped_circle(p * r.upscale() / ui.s, 30.0)));
        // The card of a room comes before that of a desk
        if let Some(z) = self.room {
            let [send, go] = room_buttons(ui);
            if own && ui.tapped(send) {
                match g.send_crew(z) {
                    Some(name) => g.say(format!("{name} is on the way to the {}", g.room_name(z).to_lowercase())),
                    None => g.say("Nobody is free to go"),
                }
                self.room = None;
            } else if ui.tapped(go) {
                if let Some(d) = &mut g.deck {
                    d.walk_to(z);
                }
                self.room = None;
            } else if ui.tapped(room_card(ui)) {
                self.room = None;
            }
        } else if desk.is_some() && ui.tapped(card(ui)) {
            pressed.push(Press::Use);
        } else if desk.is_none() && hurt(g) && ui.tapped(offer_rect(ui, 0, 1)) {
            self.obey(g, Order::Crew);
        }
        if tapped || is_key_pressed(KeyCode::E) {
            pressed.push(Press::Use);
        }
        for k in pressed {
            match k {
                Press::Use => action = match desk.map(|d| d.0) {
                    Some(Use::Page(i)) => Action::Panel(i),
                    Some(Use::Launch) => self.obey(g, Order::Undock),
                    Some(Use::Ride) => self.obey(g, Order::Ride),
                    Some(Use::Helm) if g.mode == Mode::Cruise => { g.say("The autopilot holds the course"); Action::None }
                    Some(Use::Helm) => self.obey(g, Order::Helm),
                    Some(Use::Ship(i)) => Action::Page(i),
                    Some(Use::Chart) => Action::Map,
                    Some(Use::Outside) => self.obey(g, Order::Outside),
                    Some(Use::Lift) => { g.lift(); Action::None }
                    Some(Use::Play) => { self.gear.arcade(g); Action::None }
                    None => action,
                },
                Press::Talk => if let Some(d) = &mut g.deck {
                    if d.social.meeting.is_some() { d.ask(Ask::Bye) } else if let Some(who) = d.neighbour() { d.address(who) }
                },
                Press::Attack => g.strike_out(),
                Press::Swap => g.kit.next(),
                Press::Pace => g.hurry_up(),
                Press::Wait => g.wait(),
                Press::Drop => action = self.obey(g, Order::Drop),
                Press::Helm => action = self.obey(g, Order::Helm),
            }
        }
        // A short tap on a room chooses it; a longer touch on the left is the stick
        for f in ui.fingers.clone() {
            if f.down && ui.taps.contains(&f.pos) && f.pos.y > 62.0 {
                self.press = Some((f.id, f.pos, get_time()));
            }
            if let Some((_, from, when)) = self.press.filter(|p| p.0 == f.id && f.up) {
                self.press = None;
                if from.distance(f.pos) < 9.0 && get_time() - when < 0.35 {
                    let at = r.floor_at(f.pos * ui.s / r.upscale());
                    self.room = g.deck.as_ref().and_then(|d| d.zone(at?).filter(|z| (d.zone(d.pos) != Some(*z) || own) && self.room != Some(*z)));
                }
            }
        }
        let mut input = self.legs(ui);
        input.ctrl.throttle = self.throttle;
        (input, action)
    }

    /// On the ground: the stick walks or drives.
    fn walk(&mut self, ui: &mut Ui, g: &mut Game, r: &Render) -> Input {
        let l = thumb(ui);
        let Some(land) = &g.land else { return Input::default() };
        let (ship, ride) = (land.at_ship() && land.on_foot, !land.on_foot || land.at_rover());
        let fight = fights(g);
        if fight {
            if ui.fingers.iter().any(|f| f.pos.distance(l.mid) < PETAL.0) || is_key_down(KeyCode::Space) {
                g.attack();
            }
            ui.tapped_circle(l.mid, PETAL.0);
        } else if ui.tapped_circle(l.mid, PETAL.0) || is_key_pressed(KeyCode::Space) {
            let (hand, home) = (land.at_hand().is_some() || land.work.is_some(), land.doorstep().is_some());
            let other = land.city.as_ref().filter(|_| land.on_foot).and_then(|c| c.neighbour(land.pos));
            match g.land.as_mut().and_then(|l| l.city.as_mut()) {
                Some(c) if c.social.meeting.is_some() => c.ask(Ask::Bye),
                _ if hand => g.work(),
                _ if home => g.enter(),
                Some(c) => if let Some(who) = other { c.address(who) },
                None => g.work(),
            }
        }
        if let (Some(land), false) = (&mut g.land, fight) {
            let (pos, foot) = (land.pos, land.on_foot);
            if let Some(c) = &mut land.city {
                if let Some(m) = &c.social.meeting {
                    if let Some((ask, _, _)) = answers(ui, m.help, true).into_iter().find(|a| ui.tapped(a.2)) { c.ask(ask) }
                    ui.tapped(talk_card(ui));
                } else if let Some(who) = c.neighbour(pos).filter(|_| foot) {
                    // A tap on somebody near starts a talk as well
                    let p = c.spot(who).and_then(|p| r.outdoors(p));
                    if p.is_some_and(|(p, _)| ui.tapped_circle(p * r.upscale() / ui.s, 26.0)) { c.address(who) }
                }
            }
        }
        if ui.on_slice(l.mid, PETAL, petal(0)) || is_key_pressed(KeyCode::Q) {
            if fight {
                g.kit.next();
            } else {
                g.sound();
            }
        }
        if ride && (ui.on_slice(l.mid, PETAL, petal(1)) || is_key_pressed(KeyCode::R)) {
            g.board();
        }
        if ship && (ui.on_slice(l.mid, PETAL, petal(2)) || is_key_pressed(KeyCode::L)) {
            g.launch();
        }
        self.legs(ui)
    }
}

/// What the buttons around the right thumb do on foot inside.
#[derive(Clone, Copy, PartialEq)]
enum Press { Use, Talk, Attack, Swap, Pace, Wait, Drop, Helm }
type Key = (Press, &'static str, String, Color, bool, f32);

/// The large button and the three slices around it, for reading and for drawing.
fn keys(g: &Game) -> (Key, [Option<Key>; 3]) {
    let Some(d) = &g.deck else { return ((Press::Use, "crew", String::new(), DIM, false, 0.0), [None, None, None]) };
    if d.fray.foes() > 0 {
        let arm = g.kit.arm();
        let ready = if arm.is_blade() { (d.fray.hero.swing / arm.pause()).min(1.0) } else { d.fray.hero.power };
        return ((Press::Attack, arm.key(), "Attack".into(), ALERT, d.fray.hero.swing < 0.15, ready), [(g.kit.arms.len() > 1).then(|| (Press::Swap, "trade", "Weapon".into(), TEAL, false, 0.0)), None, None]);
    }
    let hand = d.at_hand().map(|i| &d.desks[i]);
    if hand.is_none() && (d.social.meeting.is_some() || d.neighbour().is_some()) {
        let word = if d.social.meeting.is_some() { "Goodbye" } else { "Talk" };
        return ((Press::Talk, "news", word.into(), AMBER, false, 1.0), around(g));
    }
    let icon = match hand.map(|h| h.what) {
        Some(Use::Page(i)) => crate::menu::TABS[i].0,
        Some(Use::Launch) => "undock",
        Some(Use::Ride) => "jump",
        Some(Use::Helm) => "cruise",
        Some(Use::Chart) => "map",
        Some(Use::Ship(_)) => "computers",
        Some(Use::Outside) => "gate",
        Some(Use::Lift) => "launch",
        Some(Use::Play) => "games",
        None => "crew",
    };
    let main = (Press::Use, icon, hand.map_or("Nothing here", |h| h.verb).to_string(), if hand.is_some() { AMBER } else { fade(DIM, 0.6) }, false, if hand.is_some() { 1.0 } else { 0.0 });
    (main, around(g))
}
fn around(g: &Game) -> [Option<Key>; 3] {
    match (&g.voyage, g.mode) {
        (Some(v), Mode::Cruise) => {
            let last = PACES.len() - 1;
            let x = if v.pace == last { 1 } else { PACES[v.pace] };
            [Some((Press::Pace, "warp", format!("Time x{x}"), TEAL, v.pace > 0 && v.pace < last, 0.0)), Some((Press::Wait, "wait", if v.pace == last { "Waiting" } else { "Wait" }.into(), AMBER, v.pace == last, 0.0)), Some((Press::Drop, "drop", "Drop".into(), INK, false, 0.0))]
        }
        (_, Mode::Normal) => [None, None, Some((Press::Helm, "cruise", "Helm".into(), AMBER, true, 0.0))],
        _ => [None, None, None],
    }
}
/// Something on the own ship is broken, and nobody shoots.
fn hurt(g: &Game) -> bool {
    g.deck.as_ref().is_some_and(|d| matches!(d.site, Site::Own(..)) && d.fray.foes() == 0) && g.wounds.iter().any(|w| w.any())
}
/// On the ground somebody stands near enough to be fought.
fn fights(g: &Game) -> bool {
    g.land.as_ref().is_some_and(|l| l.weapon(g.kit.arm()).is_some_and(|a| l.fray.nearest_foe(l.pos, a.reach().max(15.0) * 1.3).is_some()))
}

fn axis(a: [KeyCode; 2], b: [KeyCode; 2]) -> f32 {
    f32::from(b.iter().any(|k| is_key_down(*k))) - f32::from(a.iter().any(|k| is_key_down(*k)))
}

/// A point of the world in interface units.
fn place(ui: &Ui, r: &Render, p: DVec2) -> Vec2 {
    r.screen(p) * r.upscale() / ui.s
}
/// Where a body is drawn, and how large.
fn spot(ui: &Ui, r: &Render, i: usize) -> (Vec2, f32) {
    let k = r.upscale() / ui.s;
    r.spots.get(i).map_or((vec2(-999.0, -999.0), 0.0), |s| (s.0 * k, s.1 * k))
}

fn pick(ui: &Ui, g: &Game, r: &Render, at: Vec2) -> Option<Target> {
    let mut best: Option<(f32, Target)> = None;
    let mut offer = |d: f32, t: Target| {
        if d < 24.0 && best.is_none_or(|b| d < b.0) {
            best = Some((d, t));
        }
    };
    if g.mode == Mode::Normal {
        for s in &g.ships[1..] {
            offer(place(ui, r, s.pos).distance(at), Target::Ship(s.id));
        }
    }
    for (i, b) in g.sys.bodies.iter().enumerate() {
        if b.is_ground() {
            continue;
        }
        let (p, size) = spot(ui, r, i);
        // Anywhere on a globe counts, but a ship in front of it comes first
        offer((p.distance(at) - size.min(60.0)).max(0.0) + 6.0, Target::Body(i));
    }
    best.map(|b| b.1)
}

fn color(c: [f32; 3]) -> Color {
    Color::new(c[0], c[1], c[2], 1.0)
}

pub fn body_color(b: &Body) -> Color {
    match b.kind {
        Kind::Station(..) => color(b.faction.color()),
        Kind::Star(c) => color(c.color()),
        Kind::Planet(_) => Color::new(0.60, 0.78, 0.92, 1.0),
        Kind::Moon(_) => Color::new(0.55, 0.62, 0.68, 1.0),
    }
}

pub fn draw(ui: &mut Ui, g: &mut Game, r: &Render, k: &Controls) {
    match g.mode {
        Mode::Hyper { to, .. } => {
            let s = &g.galaxy.stars[to];
            ui.text(&s.name, ui.w * 0.5, ui.h - 70.0, 28.0, INK, Align::Center);
            return ui.text(&format!("{}. {}", s.designation, s.describe()), ui.w * 0.5, ui.h - 44.0, 14.0, DIM, Align::Center);
        }
        _ if g.deck.is_some() => {
            return indoors(ui, g, r, k);
        }
        Mode::Descent { left, to } => return descent(ui, g, left, to),
        Mode::Surface(i) => {
            return ground(ui, g, r, k, i);
        }
        Mode::Trek(i) => {
            return trek(ui, g, k, i);
        }
        _ => {}
    }
    markers(ui, g, r);
    header(ui, g);
    target_line(ui, g);
    if let Mode::Dead(_) = g.mode {
        ui.text("SHIP DESTROYED", ui.w * 0.5, ui.h * 0.45, 36.0, ALERT, Align::Center);
        return;
    }
    message(ui, g);
    rings(ui, g, r);
    orbit(ui, g, k.orbit);
    touch(ui, g, k);
    ticker(ui, g);
}

pub fn message(ui: &Ui, g: &Game) {
    // The banner says it better
    if g.message.1 > 0.0 && g.notice.is_none() {
        let a = g.message.1.min(1.0);
        let size = 14.5 * ((ui.w - 60.0) / ui.width(&g.message.0, 14.5)).min(1.0);
        let w = ui.width(&g.message.0, size) + 30.0;
        // Below an open conversation
        let y = if g.life.talk.is_some() { 266.0 } else if g.life.incoming.is_some() { 118.0 } else if g.trek.is_some() { 68.0 } else { 58.0 };
        ui.plate(Rect::new((ui.w - w) * 0.5, y, w, 22.0), 6.0, fade(BACK, a * 0.8));
        ui.text(&g.message.0, ui.w * 0.5, y + 11.0, size, fade(AMBER, a), Align::Center);
    }
}

/// The newest line on the radio, and the mission that matters here.
fn ticker(ui: &Ui, g: &Game) {
    if let Some(p) = g.life.missions.iter().find(|p| p.target().system == g.here).or_else(|| g.life.missions.first()) {
        let t = p.status();
        ui.text(&t, ui.pad, 52.0, 11.0 * (230.0 / ui.width(&t, 11.0)).min(1.0), fade(AMBER, 0.85), Align::Left);
    }
    if let Some(m) = g.life.log.messages.back().filter(|m| m.channel != Channel::Direct && g.time - m.time < 9.0) {
        let a = (9.0 - (g.time - m.time) as f32).min(1.0);
        let t = format!("{}: {}", m.who, m.text);
        let size = 11.5 * ((ui.w * 0.60) / ui.width(&t, 11.5)).min(1.0);
        ui.text(&t, ui.w * 0.5, ui.h - 6.0, size, fade(if m.channel == Channel::Emergency { ALERT } else { INK }, a * 0.8), Align::Center);
    }
}

/// Where the ship is, and what the pilot owns. Two short lines without a box.
fn header(ui: &Ui, g: &Game) {
    let x = ui.pad;
    let star = &g.galaxy.stars[g.here];
    ui.fill(Rect::new(x - 7.0, 10.0, 2.0, 30.0), color(star.owner.color()));
    ui.text(&star.name, x, 17.0, 16.0 * (190.0 / ui.width(&star.name, 16.0)).min(1.0), INK, Align::Left);
    let money = format!("{} cr", thousands(g.credits));
    ui.text(&money, x, 34.0, 12.5, AMBER, Align::Left);
    if g.bounty > 0 {
        ui.text(&format!("WANTED {} cr", thousands(g.bounty)), x + ui.width(&money, 12.5) + 12.0, 34.0, 12.5, ALERT, Align::Left);
    }
}

/// The target in two lines at the top.
fn target_line(ui: &Ui, g: &Game) {
    let Some(p) = g.target_pos() else { return };
    let d = p.distance(g.me().pos);
    let c = ui.w * 0.5;
    let line = |name: &str, tone: Color, far: &str, below: &str| {
        let size = 15.0 * (250.0 / ui.width(&format!("{name}  {far}"), 15.0)).min(1.0);
        let w = ui.width(&format!("{name}  {far}"), size);
        let under = 11.5 * (250.0 / ui.width(below, 11.5)).min(1.0);
        let full = (w.max(ui.width(below, under)) * 0.5 + 12.0).max(66.0);
        ui.plate(Rect::new(c - full, 9.0, full * 2.0, 29.0), 6.0, fade(BACK, 0.55));
        ui.text(name, c - w * 0.5, 16.0, size, tone, Align::Left);
        ui.text(far, c + w * 0.5, 16.0, size, INK, Align::Right);
        ui.text(below, c, 32.0, under, DIM, Align::Center);
        // Brackets hold it together
        for s in [-1.0, 1.0] {
            let x = c + s * full;
            ui.line(vec2(x, 9.0), vec2(x, 38.0), 1.4, fade(tone, 0.8));
            ui.line(vec2(x, 9.0), vec2(x - s * 6.0, 9.0), 1.4, fade(tone, 0.8));
            ui.line(vec2(x, 38.0), vec2(x - s * 6.0, 38.0), 1.4, fade(tone, 0.8));
        }
    };
    match g.target {
        Some(Target::Body(i)) => {
            let b = &g.sys.bodies[i];
            let below = b.describe().to_string();
            line(&b.name, body_color(b), &distance((d - b.radius).max(0.0)), &below);
        }
        Some(Target::Ship(id)) => {
            let Some(s) = g.ships.iter().find(|s| s.id == id) else { return };
            let role = if s.ai.adrift { "Derelict" } else { match s.team { Team::Pirate => "Pirate", Team::Police => "Patrol", Team::Trader => "Trader", Team::Alien => "Unknown", _ => "Fleet" } };
            line(&s.name, color(blip(s, g.bounty > 0)), &distance(d), &format!("{role}, {} {} {}", s.class().name().to_lowercase(), s.fit.grade().name(), s.fit.tech().name()));
            ui.bar(Rect::new(c - 60.0, 41.0, 120.0, 2.6), s.shield / s.spec().shield.max(1.0), TEAL);
            ui.bar(Rect::new(c - 60.0, 46.0, 120.0, 2.6), s.hull / s.spec().hull, AMBER);
        }
        None => {}
    }
}

fn markers(ui: &Ui, g: &Game, r: &Render) {
    // Names that would overlap an earlier one are left out; the target and stations come first
    let mut taken: Vec<Rect> = vec![];
    let mut order: Vec<usize> = (0..g.sys.bodies.len()).collect();
    order.sort_by_key(|i| (g.target != Some(Target::Body(*i)), !g.sys.bodies[*i].is_station(), *i));
    for i in order {
        let b = &g.sys.bodies[i];
        // What stands on the ground belongs to its world
        if b.is_ground() {
            continue;
        }
        let (p, size) = spot(ui, r, i);
        let near = b.pos.distance(g.me().pos);
        // In ordinary flight only what matters nearby has its name written beside it
        if !(b.is_station() && near < 60_000.0 || size > 8.0 || g.target == Some(Target::Body(i))) {
            continue;
        }
        // The target has its name at the top of the screen already
        if g.target == Some(Target::Body(i)) {
            continue;
        }
        let y = p.y + size.max(6.0) + 11.0;
        let w = ui.width(&b.name, 13.0);
        let box_ = Rect::new(p.x - w * 0.5, y - 7.0, w, 14.0);
        if p.x < 0.0 || p.x > ui.w || y < 0.0 || y > ui.h || taken.iter().any(|t| t.overlaps(&box_)) {
            continue;
        }
        taken.push(box_);
        ui.text(&b.name, p.x, y, 13.0, fade(body_color(b), 0.85), Align::Center);
    }
    for d in &g.drift {
        let p = place(ui, r, d.pos);
        if p.x > 0.0 && p.x < ui.w && p.y > 0.0 && p.y < ui.h && d.pos.distance(g.me().pos) < 3000.0 {
            let t = match d.what { game::Loot::Goods(i, n) => format!("{n} t {}", GOODS[i].name.to_lowercase()), game::Loot::Find(_) => "Beacon".into() };
            ui.text(&t, p.x, p.y + 15.0, 11.0, fade(TEAL, 0.8), Align::Center);
        }
    }

    if let Some(m) = &g.roaming {
        // What the sensors have found, and the way to the nearest worlds
        let c = ship_spot(ui, g, r);
        let near = g.signal_near();
        for (i, s) in m.signals.iter().enumerate() {
            let far = g.signal_pos(s) - g.me().pos;
            let d = far.normalize_or_zero().as_vec2();
            let time = far.length() / m.speed.max(1.0);
            let q = c + d * (RING + 34.0 + 30.0 * d.y.max(0.0).powi(3));
            let tone = if near == Some(i) { AMBER } else { INK };
            ui.disc(q, 13.0, fade(BACK, 0.8));
            ui.circle(q, 13.0, 1.2, fade(tone, 0.8));
            ui.icon(s.kind.icon(), q, 15.0, tone);
            let label = if near == Some(i) { format!("{}: drop out", s.kind.name()) } else if time < 90.0 { format!("{} {time:.0} s", s.kind.name()) } else { format!("{} {}", s.kind.name(), distance(far.length())) };
            let w = ui.width(&label, 11.0) * 0.5;
            ui.text(&label, q.x + d.x.signum() * (w + 17.0), q.y, 11.0, tone, Align::Center);
        }
        let mut angles: Vec<Vec2> = m.signals.iter().map(|s| (g.signal_pos(s) - g.me().pos).normalize_or_zero().as_vec2()).collect();
        for (i, far) in g.sights().into_iter().filter(|s| g.target != Some(Target::Body(s.0))) {
            let (at, size) = spot(ui, r, i);
            let d = (g.sys.bodies[i].pos - g.me().pos).normalize_or_zero().as_vec2();
            let seen = size > 8.0 && Rect::new(0.0, 0.0, ui.w, ui.h).contains(at);
            if seen || angles.len() > 7 || angles.iter().any(|a| a.dot(d) > 0.92) {
                continue;
            }
            angles.push(d);
            pointer(ui, c, d, &format!("{} {}", g.sys.bodies[i].name, distance((far - g.sys.bodies[i].radius).max(0.0))), fade(body_color(&g.sys.bodies[i]), 0.75), 0.0);
        }
    }

    let Some(pos) = g.target_pos() else { return };
    let (p, size) = match g.target { Some(Target::Body(i)) => spot(ui, r, i), _ => (place(ui, r, pos), 0.0) };
    let c = if let Some(Target::Ship(id)) = g.target {
        g.ships.iter().find(|s| s.id == id).map_or(AMBER, |s| color(blip(s, g.bounty > 0)))
    } else {
        AMBER
    };
    let area = Rect::new(20.0, 20.0, ui.w - 40.0, ui.h - 40.0);
    if area.contains(p) {
        let k = match g.target {
            Some(Target::Ship(id)) => g.ships.iter().find(|s| s.id == id).map_or(20.0, |s| (s.spec().length * 0.55 * r.zoom() * r.upscale() / ui.s).clamp(16.0, 90.0)),
            _ => (size + 6.0).max(12.0),
        };
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let q = p + vec2(x, y) * k;
            ui.line(q, q - vec2(x * k * 0.4, 0.0), 1.6, c);
            ui.line(q, q - vec2(0.0, y * k * 0.4), 1.6, c);
        }
        // Lead mark: point the nose here to hit
        if let (Some(Target::Ship(id)), Some(gun)) = (g.target, g.me().spec().guns.first()) {
            let far = pos.distance(g.me().pos);
            if let Some(s) = g.ships.iter().find(|s| s.id == id).filter(|_| far < (gun.speed * gun.life * 1.1) as f64) {
                let a = game::aim_at(g.me(), s, gun.speed);
                let q = place(ui, r, g.me().pos + Vec2::from_angle(a).as_dvec2() * far);
                ui.circle(q, 5.0, 1.4, c);
            }
        }
    } else {
        // An arrow points to a target outside the screen
        let real = (pos - g.me().pos).as_vec2().normalize_or_zero();
        pointer(ui, ship_spot(ui, g, r), real, &distance(pos.distance(g.me().pos)), c, 0.0);
    }
}

/// Middle of the instrument ring: the ship itself, wherever the camera puts it.
fn ship_spot(ui: &Ui, g: &Game, r: &Render) -> Vec2 {
    let p = place(ui, r, g.me().pos);
    vec2(p.x.clamp(ui.w * 0.3, ui.w * 0.7), p.y.clamp(150.0, 236.0))
}

/// An arrow outside the ring towards something out of view.
fn pointer(ui: &Ui, mid: Vec2, d: Vec2, label: &str, c: Color, further: f32) {
    let (q, at) = label_place(ui, mid, d, label, further);
    let n = d.perp();
    ui.triangle(q + d * 9.0, q + n * 5.5 - d * 3.0, q - n * 5.5 - d * 3.0, c);
    ui.text(label, at.x, at.y, 11.5, c, Align::Center);
}
/// The arrow of a pointer and the middle of its words.
fn label_place(ui: &Ui, mid: Vec2, d: Vec2, label: &str, further: f32) -> (Vec2, Vec2) {
    let q = mid + d * (RING + 24.0 + further);
    (q, q + d * vec2(18.0 + ui.width(label, 11.5) * 0.5, 18.0))
}

/// The instruments around the ship: shield and hull on the left, guns and heat on the right, fuel and boost below, and
/// everything on the radar as a mark in its true direction.
fn rings(ui: &Ui, g: &Game, r: &Render) {
    let (me, c) = (g.me(), ship_spot(ui, g, r));
    let s = me.spec();
    let (hull, fuel) = (me.hull / s.hull, g.fuel / s.fuel);
    let flash = if (get_time() * 4.0).sin() > 0.0 { 1.0 } else { 0.45 };
    let warn = |bad: bool, normal: Color| if bad { fade(ALERT, flash) } else { normal };
    ui.arc(c, RING + 11.0, 0.8, 0.0, std::f32::consts::TAU, fade(TEAL, 0.20));
    let (left, right, down) = ((rad(140.0), rad(220.0)), (rad(40.0), rad(-40.0)), (rad(118.0), rad(62.0)));
    ui.dial(c, RING, 4.0, left, me.shield / s.shield.max(1.0), TEAL);
    ui.dial(c, RING - 7.0, 4.0, left, hull, warn(hull < 0.35, INK));
    ui.dial(c, RING, 4.0, right, me.weapon / 100.0, AMBER);
    ui.dial(c, RING - 7.0, 4.0, right, me.heat / 100.0, if me.heat > 75.0 { fade(ALERT, flash) } else { Color::new(1.0, 0.52, 0.34, 1.0) });
    ui.dial(c, RING, 4.0, down, fuel, warn(fuel < 0.25, AMBER));
    ui.dial(c, RING - 7.0, 4.0, down, me.engine / 100.0, TEAL);
    // Names only as large as one needs to learn them
    let tag = |a: f32, far: f32, t: &str, k: Color, al: Align| { let p = c + Vec2::from_angle(rad(a)) * far; ui.text(t, p.x, p.y, 9.0, fade(k, 0.8), al) };
    tag(224.0, RING + 3.0, "SHD", TEAL, Align::Right);
    tag(219.0, RING - 12.0, "HUL", INK, Align::Left);
    tag(-44.0, RING + 3.0, "GUN", AMBER, Align::Left);
    tag(-39.0, RING - 12.0, "HOT", Color::new(1.0, 0.52, 0.34, 1.0), Align::Right);
    tag(126.0, RING, "FUEL", AMBER, Align::Center);
    tag(54.0, RING, "BST", TEAL, Align::Center);

    // Speed below the ring
    let roams = g.mode == Mode::Roam;
    let text = speed(if roams { g.cruise } else { me.vel.length() as f64 });
    let w = ui.width(&text, 19.0) + 22.0;
    ui.plate(Rect::new(c.x - w * 0.5, c.y + RING + 11.0, w, 22.0), 6.0, fade(BACK, 0.5));
    ui.text(&text, c.x, c.y + RING + 22.0, 19.0, INK, Align::Center);
    let note = if s.power.0 > s.power.1 { ("POWER SHORT", ALERT) } else if s.compute.0 > s.compute.1 { ("COMPUTER BUSY", ALERT) } else if g.autodock { ("DOCKING", AMBER) } else if roams { ("FREE FLIGHT", TEAL) } else if !me.assist { ("ASSIST OFF", AMBER) } else { ("", DIM) };
    ui.text(note.0, c.x, c.y + RING + 38.0, 10.5, note.1, Align::Center);
    let alarm = [(me.heat > 100.0, "OVERHEATING"), (g.tide > physics::TIDE_LIMIT, "TIDAL STRESS")].into_iter().filter(|t| t.0).map(|t| t.1).collect::<Vec<_>>().join("  ");
    ui.text(&alarm, c.x, c.y - RING + 26.0, 14.0, fade(ALERT, flash), Align::Center);

    // Contacts. Near ones are large, far ones small
    let reach = s.radar as f64;
    let mark = |p: DVec2, k: f32| { let d = (p - me.pos).normalize_or_zero().as_vec2(); (c + d * (RING + 11.0), d, k) };
    for (i, b) in g.sys.bodies.iter().enumerate() {
        let far = b.pos.distance(me.pos);
        let chosen = g.target == Some(Target::Body(i));
        if b.is_ground() || !(b.is_station() && far < reach || chosen || i == g.anchor.host || roams && !matches!(b.kind, Kind::Moon(_))) {
            continue;
        }
        let near = 1.0 - (far / reach).min(1.0) as f32;
        let (p, d, k) = mark(b.pos, near);
        if b.is_station() {
            let (a, n) = (d * (2.6 + 1.8 * k), d.perp() * (2.6 + 1.8 * k));
            ui.triangle(p + a, p + n, p - a, body_color(b));
            ui.triangle(p + a, p - n, p - a, body_color(b));
        } else {
            ui.disc(p, if matches!(b.kind, Kind::Moon(_)) { 1.6 } else { 2.2 } + 1.8 * k, body_color(b));
        }
        if chosen {
            ui.circle(p, 7.0, 1.2, AMBER);
        }
    }
    {
        for d in g.drift.iter().filter(|d| d.pos.distance(me.pos) < reach) {
            ui.disc(mark(d.pos, 0.0).0, 1.5, TEAL);
        }
        for s in g.ships[1..].iter().filter(|s| s.pos.distance(me.pos) < reach) {
            let (p, d, k) = mark(s.pos, 1.0 - (s.pos.distance(me.pos) / reach) as f32);
            let tone = color(blip(s, g.bounty > 0));
            let (a, n) = (d * (4.0 + 3.0 * k), d.perp() * (2.4 + 2.0 * k));
            ui.triangle(p + a, p + n - a * 0.4, p - n - a * 0.4, tone);
            if g.target == Some(Target::Ship(s.id)) {
                ui.circle(p, 7.5, 1.2, tone);
            }
        }
        // Where the ship really goes, which is not where it points
        if me.vel.length() > 12.0 && !roams {
            let d = me.vel.normalize();
            let p = c + d * (RING - 16.0);
            ui.circle(p, 3.0, 1.0, TEAL);
            ui.line(p + d * 3.0, p + d * 6.0, 1.0, TEAL);
        }
    }
    let (d, n) = (me.dir(), me.dir().perp());
    let p = c + d * (RING - 3.0);
    ui.triangle(p + d * 6.0, p + n * 4.0 - d * 2.0, p - n * 4.0 - d * 2.0, INK);
}

/// The path around the ruling world as a small dial. A tap opens the numbers.
fn orbit(ui: &Ui, g: &Game, open: bool) {
    let (i, o) = g.orbit();
    let b = &g.sys.bodies[i];
    let (at, vel) = g.relative(i);
    let me = g.me();
    let far = at.length();
    let mid = dial_place(ui);
    let normal = g.mode == Mode::Normal;
    let moored = g.anchor.port.is_some() && me.assist;
    ui.disc(mid, 26.0, fade(BACK, 0.55));
    ui.arc(mid, 26.0, 1.0, 0.0, std::f32::consts::TAU, fade(TEAL, if open { 0.9 } else { 0.4 }));
    if normal && o.low.is_finite() && far < b.reach {
        let edge = if o.high.is_finite() { o.high } else { far * 1.6 }.max(b.radius * 1.3).max(far);
        let k = 23.0 / edge;
        ui.disc(mid, (b.radius * k) as f32, fade(body_color(b), 0.55));
        let c = if o.low < b.radius && !moored { ALERT } else { TEAL };
        let n = 40;
        let point = |j: i32| {
            let a = j as f64 / n as f64 * std::f64::consts::TAU;
            let r = o.param / (1.0 + o.shape * a.cos());
            (r > 0.0 && r <= edge * 1.02).then(|| mid + (DVec2::from_angle(o.toward + a) * r * k).as_vec2())
        };
        for j in 0..n {
            if let (Some(p), Some(q)) = (point(j), point(j + 1)) {
                ui.line(p, q, 1.0, fade(c, 0.8));
            }
        }
        ui.disc(mid + (at * k).as_vec2(), 2.0, INK);
    } else {
        ui.disc(mid, 6.0, fade(body_color(b), 0.8));
    }
    let x = mid.x - 34.0;
    ui.text(&b.name, x, 25.0, 13.0 * (110.0 / ui.width(&b.name, 13.0)).min(1.0), body_color(b), Align::Right);
    ui.text(&distance((far - b.radius).max(0.0)), x, 41.0, 11.5, INK, Align::Right);
    let survey = g.life.survey.filter(|s| s.0 == g.nearest_world().0);
    if let Some((_, left)) = survey {
        ui.text("SURVEY", x, 55.0, 9.5, TEAL, Align::Right);
        ui.arc(mid, 29.5, 2.4, rad(-90.0), rad(-90.0 + 360.0 * (1.0 - left / 9.0)), TEAL);
    }
    // Close to a collapsed star the numbers are a matter of life
    if !normal || !(open || g.tide > 1.0 || g.rate < 0.999) {
        return;
    }
    let pull = b.gm / far.max(b.radius).powi(2);
    let height = |d: f64| if d < b.radius { "impact".into() } else if !d.is_finite() { "escape".into() } else { distance(d - b.radius) };
    let mut rows = vec![("Gravity", pulls(pull), if pull > me.accel() as f64 * 0.6 { AMBER } else { INK }), ("Speed", speed(vel.length()), INK)];
    if moored {
        rows.push(("Orbit", "with station".into(), DIM));
    } else {
        rows.push(("Lowest", height(o.low), if o.low < b.radius { ALERT } else { INK }));
        rows.push(("Highest", height(o.high), INK));
        if o.period.is_finite() && o.low > b.radius {
            let t = o.period;
            rows.push(("Period", if t < 0.1 { format!("{:.1} ms", t * 1000.0) } else if t < 90.0 { format!("{t:.2} s") } else if t < 5400.0 { format!("{:.0} min", t / 60.0) } else if t < 172_800.0 { format!("{:.1} h", t / 3600.0) } else if t < 6.0e7 { format!("{:.0} days", t / 86_400.0) } else { format!("{} years", thousands((t / 3.156e7) as i64)) }, DIM));
        }
    }
    rows.push(("Delta-v", format!("{} km/s", thousands((physics::delta_v(me.mass() as f64, g.fuel as f64) / 1000.0) as i64)), if g.fuel <= 0.0 { ALERT } else { TEAL }));
    if g.tide > 1.0 || g.rate < 0.999 {
        rows.push(("Tide", pulls(g.tide), if g.tide > physics::TIDE_LIMIT { ALERT } else { AMBER }));
        rows.push(("Ship clock", format!("{:.1}%", g.rate * 100.0), AMBER));
    }
    let w = 164.0;
    let all = Rect::new(ui.w - ui.pad - w, 66.0, w, 10.0 + rows.len() as f32 * 14.0);
    ui.plate(all, 8.0, fade(BACK, 0.7));
    for (n, (label, value, c)) in rows.iter().enumerate() {
        let y = all.y + 12.0 + n as f32 * 14.0;
        ui.text(label, all.x + 9.0, y, 11.0, DIM, Align::Left);
        ui.text(value, all.x + w - 9.0, y, 11.0, *c, Align::Right);
    }
}

/// An acceleration in g, short even beside a neutron star.
fn pulls(a: f64) -> String {
    let v = a / physics::G;
    if v < 10.0 { format!("{v:.3} g") } else if v < 1e6 { format!("{} g", thousands(v as i64)) } else if v < 1e9 { format!("{:.1} million g", v / 1e6) } else { format!("{:.1} billion g", v / 1e9) }
}

fn stick(ui: &Ui, k: &Controls, rest: Vec2) {
    let (base, knob) = k.stick.map_or((rest, rest), |(_, a, b)| (a, b));
    let on = k.stick.is_some();
    ui.disc(base, STICK, fade(BACK, 0.30));
    for i in 0..4 {
        // Four arcs instead of a full circle
        let a = rad(i as f32 * 90.0 + 18.0);
        ui.arc(base, STICK, 1.6, a, a + rad(54.0), fade(TEAL, if on { 0.9 } else { 0.45 }));
        let d = Vec2::from_angle(rad(i as f32 * 90.0));
        ui.line(base + d * (STICK - 5.0), base + d * (STICK + 3.0), 1.2, fade(TEAL, 0.5));
    }
    ui.disc(knob, 15.0, fade(TEAL, if on { 0.55 } else { 0.16 }));
    ui.arc(knob, 17.0, 1.4, 0.0, std::f32::consts::TAU, fade(TEAL, 0.8));
}

/// The large button in the middle of the ring, and up to four slices around it.
#[allow(clippy::type_complexity)]
fn cluster(ui: &Ui, k: &Controls, (icon, label, tone, held, ready): (&str, &str, Color, bool, f32), around: [Option<(&str, &str, Color, bool, f32)>; 3]) {
    let m = thumb(ui).mid;
    ui.disc(m, 38.0, fade(BACK, 0.6));
    ui.disc(m, 38.0, fade(tone, if held { 0.42 } else { 0.13 }));
    ui.arc(m, 38.0, 1.2, 0.0, std::f32::consts::TAU, fade(tone, 0.45));
    if ready > 0.0 {
        ui.arc(m, 38.0, 3.0, rad(-90.0), rad(-90.0 + 360.0 * ready.min(1.0)), tone);
    }
    ui.icon(icon, m - vec2(0.0, 6.0), 32.0, INK);
    ui.text(label, m.x, m.y + 21.0, 11.0 * (51.0 / ui.width(label, 11.0)).min(1.0), fade(INK, 0.9), Align::Center);
    for (i, p) in around.into_iter().enumerate() {
        if let Some((icon, label, tone, on, ready)) = p {
            ui.slice(m, PETAL, petal(i), icon, label, tone, on, ready);
        } else {
            let (a, b) = petal(i);
            ui.arc(m, PETAL.0, 0.8, a + 0.04, b - 0.04, fade(DIM, 0.3));
        }
    }
    let kind = if k.gear.open { k.gear.kind } else { k.gear.next };
    ui.slice(m, PETAL, petal(3), kind.icon(), kind.name(), INK, k.gear.open, 0.0);
    if k.gear.news > 0 && !k.gear.open {
        // So many letters and messages wait
        let (a, b) = petal(3);
        let p = m + Vec2::from_angle(b - (b - a) * 0.18) * (PETAL.1 - 6.0);
        ui.disc(p, 7.0, ALERT);
        ui.text(&k.gear.news.min(99).to_string(), p.x, p.y, 9.5, BLACK, Align::Center);
    }
}

fn touch(ui: &Ui, g: &Game, k: &Controls) {
    let l = thumb(ui);
    let me = g.me();
    // Throttle. The bright part in the middle is the speed with the tightest turns
    ui.arc(l.stick, GAS_AT, 13.0, gas(-0.3), gas(1.0), fade(BACK, 0.45));
    {
        ui.arc(l.stick, GAS_AT, 13.0, gas(0.34), gas(0.66), fade(TEAL, 0.14));
    }
    for i in 0..=13 {
        let t = -0.3 + i as f32 * 0.1;
        let d = Vec2::from_angle(gas(t));
        ui.line(l.stick + d * (GAS_AT + 6.5), l.stick + d * (GAS_AT + if i % 5 == 3 { 12.0 } else { 9.0 }), 1.0, fade(TEAL, 0.6));
    }
    let tone = if k.throttle < 0.0 { ALERT } else { TEAL };
    if k.throttle != 0.0 {
        let (a, b) = (gas(0.0), gas(k.throttle));
        ui.arc(l.stick, GAS_AT, 7.0, a.min(b), a.max(b), fade(tone, 0.75));
    }
    let d = Vec2::from_angle(gas(k.throttle));
    ui.line(l.stick + d * (GAS_AT - 9.0), l.stick + d * (GAS_AT + 9.0), 4.0, INK);
    let p = l.stick + Vec2::from_angle(gas(1.0)) * GAS_AT;
    ui.text(&format!("{:.0}%", k.throttle * 100.0), p.x + 12.0, p.y - 2.0, 11.0, fade(INK, 0.8), Align::Left);
    stick(ui, k, l.stick);

    if g.mode == Mode::Roam {
        let near = g.signal_near().and_then(|i| g.roaming.as_ref().map(|r| (r.signals[i].kind.icon(), r.signals[i].kind.name().to_string())));
        let at = near.or_else(|| g.haven_near().map(|i| ("land", g.sys.bodies[i].name.clone())));
        let (icon, name) = at.clone().unwrap_or(("drop", "Drop out".into()));
        cluster(ui, k, (icon, &name, if at.is_some() { AMBER } else { TEAL }, false, at.is_some() as u8 as f32), [Some(("boost", if k.throttle > 0.3 { "Slow" } else { "Fast" }, TEAL, false, 0.0)), Some(("target", "Target", AMBER, g.target.is_some(), 0.0)), Some(("cruise", "Travel", AMBER, false, 0.0))]);
        return;
    }
    let (icon, name, ready) = match (g.charge, g.route, g.mode) {
        (Some((left, d)), ..) => ("close", "Cancel", 1.0 - left / if d == game::Drive::Cruise { 2.5 } else { 4.0 }),
        (_, Some(_), _) => ("jump", "Jump", 0.0),
        _ => ("cruise", "Travel", 0.0),
    };
    let drive = (icon, name, AMBER, g.charge.is_some(), ready);
    let target = Some(("target", "Target", AMBER, matches!(g.target, Some(Target::Ship(_))), 0.0));
    cluster(ui, k, ("fire", "Fire", ALERT, k.fire.is_some(), me.weapon / 100.0), [Some(("boost", "Boost", TEAL, me.boosting > 0.0, me.engine / 45.0)), target, Some(drive)]);
    let list = offers(g);
    for (i, (_, icon, label, on)) in list.iter().enumerate() {
        chip(ui, offer_rect(ui, i, list.len()), icon, label, *on);
    }
}

/// The look of a button whose taps are read elsewhere.
fn chip(ui: &Ui, r: Rect, icon: &str, label: &str, on: bool) {
    let c = if on { AMBER } else { TEAL };
    ui.plate(r, 7.0, BACK);
    ui.plate(r, 7.0, fade(c, 0.20));
    ui.rim(r, 7.0, 1.2, c);
    ui.icon(icon, vec2(r.x + 14.0, r.y + r.h * 0.5), 16.0, INK);
    let size = 13.5 * ((r.w - 30.0) / ui.width(label, 13.5)).min(1.0);
    ui.text(label, r.x + 25.0 + (r.w - 28.0) * 0.5, r.y + r.h * 0.5, size, INK, Align::Center);
}

// --- On foot inside ---

/// The card of the person or thing within reach, at the bottom.
fn card(ui: &Ui) -> Rect {
    Rect::new(ui.w * 0.5 - 130.0, ui.h - 62.0, 260.0, 52.0)
}

/// The card of a room that was tapped, with its two buttons.
fn room_card(ui: &Ui) -> Rect {
    Rect::new(ui.w * 0.5 - 178.0, ui.h - 62.0, 356.0, 52.0)
}
fn room_buttons(ui: &Ui) -> [Rect; 2] {
    let c = room_card(ui);
    [Rect::new(c.x + c.w - 178.0, c.y + 9.0, 88.0, 34.0), Rect::new(c.x + c.w - 86.0, c.y + 9.0, 78.0, 34.0)]
}
fn person_color(health: f32) -> Color {
    if health < 0.3 { ALERT } else if health < 0.65 { AMBER } else { TEAL }
}

fn indoors(ui: &mut Ui, g: &mut Game, r: &Render, k: &Controls) {
    let Some(d) = g.deck.as_deref() else { return };
    let at = |p: Vec2| r.indoors(p).map(|q| q * r.upscale() / ui.s);
    let own = matches!(d.site, Site::Own(..));
    let whole = own && !k.near;
    let (name, below) = match (own, g.dock_station()) {
        _ if matches!(d.site, Site::House { .. }) => {
            let Site::House { id, kind, floor } = d.site else { return };
            let place = g.land.as_ref().and_then(|l| g.regions_of(l.body).get(l.region).map(|r| r.name.clone())).unwrap_or_default();
            (kind.name().to_string(), format!("{} of {}, {place}", if floor == 0 { "Ground floor".to_string() } else { format!("Floor {floor}") }, kind.floors(id)))
        }
        (false, Some(b)) => (b.name.clone(), format!("{}, {}", g.sys.bodies[b.parent].name, g.galaxy.stars[g.here].name)),
        _ => (format!("{} {}", ["Human", "Augmented", "Synthetic"][d.faction as usize], g.me().class().name().to_lowercase()), if g.mode == Mode::Cruise { format!("{} system", g.galaxy.stars[g.here].name) } else { format!("On autopilot, {}", speed(g.me().vel.length() as f64)) }),
    };
    if whole {
        rooms(ui, g, d, k, &at);
    } else {
        // Signs above the doors
        let here = d.zone(d.pos);
        for (i, z) in d.zones.iter().enumerate() {
            let Some(door) = z.door else { continue };
            let Some(p) = at(door + z.into * 0.1) else { continue };
            // On a tram the signs would only rush past
            if here == Some(i) || d.vel.length() > 14.0 || !Rect::new(-20.0, 40.0, ui.w + 40.0, ui.h - 40.0).contains(p) {
                continue;
            }
            let w = ui.width(d.title(z.room), 11.5) + 28.0;
            let b = Rect::new(p.x - w * 0.5, p.y - 9.0, w, 18.0);
            ui.plate(b, 5.0, fade(BACK, 0.9));
            ui.rim(b, 5.0, 1.0, fade(color(d.faction.color()), 0.7));
            ui.icon(z.room.icon(), vec2(b.x + 12.0, p.y), 13.0, INK);
            ui.text(d.title(z.room), b.x + 22.0, p.y, 11.5, INK, Align::Left);
        }
    }
    ui.plate(Rect::new(ui.pad - 12.0, 5.0, 206.0, 56.0), 7.0, fade(BACK, 0.72));
    ui.fill(Rect::new(ui.pad - 7.0, 10.0, 2.0, 46.0), color(d.faction.color()));
    ui.text(&name, ui.pad, 17.0, 16.0 * (190.0 / ui.width(&name, 16.0)).min(1.0), INK, Align::Left);
    ui.text(&below, ui.pad, 34.0, 11.5 * (190.0 / ui.width(&below, 11.5)).min(1.0), DIM, Align::Left);
    ui.text(&format!("{} cr", thousands(g.credits)), ui.pad, 50.0, 12.5, AMBER, Align::Left);
    let foes = d.fray.foes();
    if g.voyage.is_some() && g.mode == Mode::Cruise {
        strip(ui, g);
    } else if let Some(z) = d.zone(d.pos).map(|i| &d.zones[i]) {
        ui.plate(Rect::new(ui.w * 0.5 - 74.0, 5.0, 148.0, 24.0), 7.0, fade(BACK, 0.72));
        ui.text(d.title(z.room), ui.w * 0.5, 17.0, 15.0, INK, Align::Center);
        ui.line(vec2(ui.w * 0.5 - 50.0, 28.0), vec2(ui.w * 0.5 + 50.0, 28.0), 1.0, fade(color(d.faction.color()), 0.7));
    }
    if own && (foes > 0 || d.health < 0.99) {
        life(ui, g, d);
    }
    if own && (foes > 0 || g.wounds.iter().any(|w| w.any()) || d.folk.iter().any(|f| f.crew.is_some() && f.health < 0.9)) {
        crew(ui, g, d, k.near);
    }
    if !whole {
        plan(ui, d);
    }
    message(ui, g);
    let grow = r.upscale() / ui.s;
    let place = |p| r.indoors(p).map(|q| q * grow);
    bubbles(ui, &d.social, d.pos, &|i| d.folk.get(i).map(|f| f.pos), &place);
    plea(ui, d, &place);
    stick(ui, k, thumb(ui).stick);

    let (main, around) = keys(g);
    let show = |k: &Key| (k.1, k.2.clone(), k.3, k.4, k.5);
    let (m, a) = (show(&main), around.each_ref().map(|k| k.as_ref().map(show)));
    cluster(ui, k, (m.0, &m.1, m.2, m.3, m.4), [0, 1, 2].map(|i| a[i].as_ref().map(|a| (a.0, a.1.as_str(), a.2, a.3, a.4))));
    if let Some(z) = k.room.filter(|z| *z < d.zones.len()) {
        let c = room_card(ui);
        ui.plate(c, 9.0, Color { a: 0.88, ..BACK });
        ui.rim(c, 9.0, 1.2, fade(TEAL, 0.8));
        let room = d.zones[z].room;
        ui.icon(room.icon(), vec2(c.x + 24.0, c.y + 26.0), 26.0, INK);
        ui.text(d.title(room), c.x + 44.0, c.y + 17.0, 14.0, INK, Align::Left);
        let (t, tone) = if own { state(g, z) } else { (room.about().to_string(), DIM) };
        ui.text(&t, c.x + 44.0, c.y + 36.0, 11.5 * (126.0 / ui.width(&t, 11.5)).min(1.0), tone, Align::Left);
        let [send, go] = room_buttons(ui);
        if own {
            ui.button(send, "Send crew", true, true);
        }
        ui.button(go, "Go there", false, true);
        return;
    }
    if let Some(m) = &d.social.meeting {
        meeting(ui, m, &d.social, own);
        return;
    }
    let Some(h) = d.at_hand().map(|i| &d.desks[i]).filter(|_| foes == 0) else {
        if hurt(g) {
            chip(ui, offer_rect(ui, 0, 1), "mod_repair", "Crew: repair", true);
        }
        return;
    };
    let c = card(ui);
    ui.plate(c, 9.0, Color { a: 0.85, ..BACK });
    ui.rim(c, 9.0, 1.2, fade(AMBER, 0.8));
    let mut x = c.x + 14.0;
    let mut words = h.title.to_string();
    let price = g.passage().filter(|_| h.what == Use::Ride);
    let verb = price.map_or(h.verb.to_string(), |(to, cr)| format!("To {} for {} cr", g.galaxy.stars[to].name, thousands(cr)));
    if let Some(p) = h.person.clone() {
        x = c.x + 56.0;
        words = format!("{}, {}", h.title, p.title());
        face(ui, &p, Rect::new(c.x + 5.0, c.y + 5.0, 42.0, 42.0), get_time() % 5.0 < 1.8);
    }
    let room = c.x + c.w - x - 10.0;
    ui.text(&words, x, c.y + 17.0, 12.5 * (room / ui.width(&words, 12.5)).min(1.0), INK, Align::Left);
    ui.text(&verb, x, c.y + 36.0, 14.0 * (room / ui.width(&verb, 14.0)).min(1.0), AMBER, Align::Left);
}

/// The card of a talk, and the answers of the pilot along its lower edge.
fn talk_card(ui: &Ui) -> Rect {
    let w = (ui.w - 2.0 * ui.pad - 330.0).clamp(300.0, 430.0);
    Rect::new(ui.w * 0.5 - w * 0.5, ui.h - 112.0, w, 104.0)
}
fn answers(ui: &Ui, help: Option<&'static str>, asks: bool) -> Vec<(Ask, &'static str, Rect)> {
    let c = talk_card(ui);
    let mut list = vec![(Ask::Rumour, "Any news?"), (Ask::About, "About you")];
    if let Some(h) = help { list.insert(0, (Ask::Help, h)) } else if asks { list.push((Ask::Address, "Your address?")) }
    let w = (c.w - 70.0) / list.len() as f32;
    list.into_iter().enumerate().map(|(i, (a, t))| (a, t, Rect::new(c.x + 62.0 + i as f32 * w, c.y + c.h - 33.0, w - 6.0, 27.0))).collect()
}
fn meeting(ui: &mut Ui, m: &crate::social::Meeting, s: &crate::social::Social, own: bool) {
    let c = talk_card(ui);
    ui.plate(c, 9.0, Color { a: 0.90, ..BACK });
    ui.rim(c, 9.0, 1.2, fade(TEAL, 0.8));
    let role = m.person.role.name();
    face(ui, &m.person, Rect::new(c.x + 7.0, c.y + 8.0, 48.0, 48.0), get_time() % 1.1 < 0.5);
    let name = if m.name.contains(role) { m.name.clone() } else { format!("{}, {}", m.name, role.to_lowercase()) };
    ui.text(&name, c.x + 64.0, c.y + 13.0, 12.5 * ((c.w - 74.0) / ui.width(&name, 12.5)).min(1.0), AMBER, Align::Left);
    // Three lines at most, however much somebody has to say
    let size = [12.5, 11.5, 10.5, 9.5].into_iter().find(|s| ui.width(&m.words, *s) * 1.12 < (c.w - 76.0) * (42.0 / (s * 1.25)).floor()).unwrap_or(9.0);
    ui.wrap(&m.words, c.x + 64.0, c.y + 30.0, c.w - 74.0, size, INK);
    if !own {
        // What they are like, once the pilot knows them, and what they think of the pilot
        if let Some((_, bond, has)) = s.known.iter().find(|k| k.0 == m.person.seed) {
            let mind = crate::mind::Mind::of(m.person.faction, m.person.seed);
            let t = crate::contacts::tie(*bond);
            ui.text(mind.temper.name(), c.x + 31.0, c.y + 66.0, 8.5 * (52.0 / ui.width(mind.temper.name(), 8.5)).min(1.0), DIM, Align::Center);
            ui.text(t, c.x + 31.0, c.y + 78.0, 9.5 * (52.0 / ui.width(t, 9.5)).min(1.0), if *bond < -5 { ALERT } else { TEAL }, Align::Center);
            if *has { ui.icon("comms", vec2(c.x + 31.0, c.y + 91.0), 11.0, TEAL) }
        }
    }
    for (a, t, r) in answers(ui, m.help, !own) {
        ui.button(r, t, a == Ask::Help, true);
    }
}
/// Words over the heads of people who talk nearby.
fn bubbles(ui: &Ui, s: &crate::social::Social, me: Vec2, spot: &dyn Fn(usize) -> Option<Vec2>, at: &dyn Fn(Vec2) -> Option<Vec2>) {
    let mut list: Vec<(f32, Vec2, &crate::social::Bubble)> = s.bubbles.iter().filter_map(|b| spot(b.who).map(|p| (p.distance(me), p, b))).filter(|b| b.0 < 17.0).collect();
    list.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut taken: Vec<Rect> = vec![];
    for (far, p, b) in list.into_iter().take(4) {
        let Some(p) = at(p) else { continue };
        let size = 10.5;
        let wide = ui.width(&b.text, size);
        // Short lines stay in one row
        let w = if wide < 130.0 { wide } else { (wide / (wide / 150.0).ceil() + 16.0).min(170.0) };
        let mut rows = 1;
        let mut line = 0.0;
        let gap = ui.width(" ", size);
        for word in b.text.split_whitespace() {
            let k = ui.width(word, size);
            if line > 0.0 && line + gap + k > w + 0.5 { rows += 1; line = k } else { line += if line > 0.0 { gap + k } else { k } }
        }
        let h = rows as f32 * size * 1.25 + 7.0;
        let mut c = Rect::new((p.x - w * 0.5 - 7.0).clamp(4.0, ui.w - w - 18.0), p.y - 25.0 - h, w + 14.0, h);
        while let Some(t) = taken.iter().find(|t| t.overlaps(&c)) {
            c.y = t.y - h - 3.0;
        }
        if c.y < 34.0 || p.x < -20.0 || p.x > ui.w + 20.0 || p.y > ui.h + 10.0 {
            continue;
        }
        let k = (b.age * 6.0).min((b.life - b.age) * 3.0).clamp(0.0, 1.0) * if far > 10.0 { 0.72 } else { 0.96 };
        ui.plate(c, 5.0, fade(Color::new(0.90, 0.94, 0.96, 1.0), 0.93 * k));
        if (p.y - 25.0 - h - c.y).abs() < 1.0 {
            let x = p.x.clamp(c.x + 8.0, c.x + c.w - 8.0);
            ui.triangle(vec2(x - 5.0, c.y + c.h - 0.5), vec2(x + 5.0, c.y + c.h - 0.5), vec2(p.x.clamp(x - 8.0, x + 8.0), c.y + c.h + 7.0), fade(Color::new(0.90, 0.94, 0.96, 1.0), 0.93 * k));
        }
        ui.wrap(&b.text, c.x + 7.0, c.y + 3.5 + size * 0.62, w + 1.0, size, Color::new(0.04, 0.08, 0.11, k));
        taken.push(c);
    }
}
/// A mark over somebody who needs help.
fn plea(ui: &Ui, d: &Deck, at: &dyn Fn(Vec2) -> Option<Vec2>) {
    if let Some(p) = d.social.need().and_then(|i| at(d.folk[i].pos)) {
        let q = p - vec2(0.0, 30.0 + 2.0 * (get_time() as f32 * 4.0).sin());
        ui.disc(q, 8.0, AMBER);
        ui.text("!", q.x, q.y, 14.0, BACK, Align::Center);
    }
}
/// Draws a floor on a plan. `at` turns metres into interface units.
pub fn floor(ui: &Ui, s: &crate::shape::Shape, at: &dyn Fn(Vec2) -> Vec2, c: Color) {
    let n = match s {
        crate::shape::Shape::Quad(_) => 1,
        crate::shape::Shape::Arc { a0, a1, sides, .. } => { let whole = if sides % 5 == 0 || sides % 8 == 0 { 40 } else { 48 }; (whole as f32 * (a1 - a0) / std::f32::consts::TAU).ceil() as i32 }
    };
    let mut last = (at(s.point(0.0, 0.0)), at(s.point(0.0, 1.0)));
    for i in 1..=n {
        let k = i as f32 / n as f32;
        let next = (at(s.point(k, 0.0)), at(s.point(k, 1.0)));
        ui.triangle(last.0, next.0, next.1, c);
        ui.triangle(last.0, next.1, last.1, c);
        last = next;
    }
}

/// What is wrong in a room of the own ship, in a few words.
pub fn state(g: &Game, z: usize) -> (String, Color) {
    let w = g.wounds.get(z).copied().unwrap_or_default();
    let who = g.deck.as_ref().map_or(0, |d| d.folk.iter().filter(|f| f.job == Some(z)).count());
    let sent = if who > 0 { format!(", {who} at work") } else { String::new() };
    if w.fire > 0.0 {
        (format!("Fire{}{sent}", if w.breach > 0.0 { " and a hole" } else { "" }), ALERT)
    } else if w.breach > 0.0 {
        (format!("Hole in the hull{sent}"), ALERT)
    } else if w.wear > 0.0 {
        (format!("{:.0}% damaged{sent}", (w.wear * 100.0).max(1.0)), AMBER)
    } else {
        ("Everything works".into(), TEAL)
    }
}

/// Icons over the rooms when the whole ship is in view, with what is wrong in them.
fn rooms(ui: &Ui, g: &Game, d: &Deck, k: &Controls, at: &dyn Fn(Vec2) -> Option<Vec2>) {
    for (i, z) in d.zones.iter().enumerate() {
        let (Some(a), Some(b), Some(hub)) = (at(vec2(z.area.x, z.area.y)), at(vec2(z.area.x + z.area.w, z.area.y + z.area.h)), at(z.hub)) else { continue };
        if b.x < 0.0 || a.x > ui.w || b.y < 0.0 || a.y > ui.h {
            continue;
        }
        let w = g.wounds.get(i).copied().unwrap_or_default();
        let tone = if w.fire > 0.0 { ALERT } else if w.breach > 0.0 { Color::new(0.45, 0.75, 1.0, 1.0) } else if w.wear > 0.0 { AMBER } else { INK };
        if k.room == Some(i) || w.any() {
            let beat = 0.55 + 0.45 * (get_time() as f32 * 5.0).sin().abs();
            ui.rim(Rect::new(a.x, a.y, b.x - a.x, b.y - a.y), 3.0, 1.6, fade(if k.room == Some(i) { TEAL } else { tone }, if k.room == Some(i) { 1.0 } else { beat }));
        }
        if z.door.is_none() && i == 1 && !w.any() {
            continue;
        }
        let wide = b.x - a.x;
        let size = (wide * 0.30).clamp(10.0, 17.0);
        let p = vec2(if i == 1 { hub.x } else { (a.x + b.x) * 0.5 }, a.y + size * 0.72 + 1.0);
        let label = ui.width(z.room.name(), 9.5);
        let full = label + size + 10.0 < wide;
        let half = if full { (label + size + 8.0) * 0.5 } else { size * 0.72 };
        ui.plate(Rect::new(p.x - half, p.y - size * 0.62, half * 2.0, size * 1.24), 3.0, fade(BACK, 0.75));
        ui.icon(z.room.icon(), vec2(if full { p.x - half + size * 0.5 + 2.0 } else { p.x }, p.y), size, fade(tone, 0.95));
        if full {
            ui.text(z.room.name(), p.x - half + size + 5.0, p.y, 9.5, fade(tone, 0.95), Align::Left);
        }
        if w.wear > 0.0 {
            ui.bar(Rect::new(a.x + 3.0, b.y - 5.0, wide - 6.0, 3.0), 1.0 - w.wear, tone);
        }
    }
}

/// From where to where, how far, and how long it still takes.
fn strip(ui: &Ui, g: &Game) {
    let Some(v) = &g.voyage else { return };
    let mid = ui.w * 0.5;
    let half = ((ui.w - 2.0 * ui.pad) * 0.5 - 206.0).clamp(130.0, 210.0);
    let (x0, x1) = (mid - half, mid + half);
    ui.plate(Rect::new(x0 - 10.0, 5.0, half * 2.0 + 20.0, 48.0), 7.0, fade(BACK, 0.80));
    let to = match g.site.filter(|s| s.0 == v.to) { Some(s) => g.regions_of(v.to).get(s.1).map_or(String::new(), |r| format!("{}, {}", r.name, g.sys.bodies[v.to].name)), None => g.sys.bodies[v.to].name.clone() };
    let from = &g.sys.bodies[v.from].name;
    let half_line = half - 30.0;
    ui.text(from, x0, 15.0, 13.0 * (half_line / ui.width(from, 13.0)).min(1.0), DIM, Align::Left);
    ui.text(&to, x1, 15.0, 13.0 * (half_line / ui.width(&to, 13.0)).min(1.0), AMBER, Align::Right);
    let done = v.share() as f32;
    ui.fill(Rect::new(x0, 28.0, half * 2.0, 1.6), fade(TEAL, 0.35));
    ui.fill(Rect::new(x0, 27.6, half * 2.0 * done, 2.4), TEAL);
    let p = vec2(x0 + half * 2.0 * done, 28.8);
    ui.triangle(p + vec2(7.0, 0.0), p + vec2(-5.0, -5.0), p + vec2(-5.0, 5.0), INK);
    ui.circle(vec2(x1, 28.8), 3.4, 1.4, AMBER);
    let left = v.length * (1.0 - v.share());
    ui.text(&format!("{} to go, {}", distance(left), speed(g.cruise)), x0, 44.0, 11.0, DIM, Align::Left);
    let t = g.eta() / PACES[v.pace] as f32;
    let slow = g.drive() < 0.9;
    ui.text(&format!("{}arrives in {}:{:02}", if slow { "engines weak, " } else { "" }, t as i32 / 60, t as i32 % 60), x1, 44.0, 12.0, if slow { ALERT } else { INK }, Align::Right);
}

/// Health of the pilot and charge of the weapon, below the name of the ship.
fn life(ui: &Ui, g: &Game, d: &Deck) {
    let (x, y) = (ui.pad, 70.0);
    ui.plate(Rect::new(x - 12.0, y - 7.0, 206.0, 30.0), 6.0, fade(BACK, 0.72));
    ui.text("You", x, y, 11.0, INK, Align::Left);
    ui.bar(Rect::new(x + 54.0, y - 2.0, 130.0, 4.0), d.health, person_color(d.health));
    let arm = g.kit.arm();
    ui.text(arm.name(), x, y + 14.0, 10.0 * (50.0 / ui.width(arm.name(), 10.0)).min(1.0), DIM, Align::Left);
    ui.bar(Rect::new(x + 54.0, y + 12.0, 130.0, 4.0), if arm.is_blade() { 1.0 } else { d.fray.hero.power }, color(arm.color()));
}
/// The officers and how they feel, while there is something to worry about.
fn crew(ui: &mut Ui, g: &Game, d: &Deck, near: bool) {
    let list: Vec<(crate::people::Person, f32, Option<usize>)> = d.folk.iter().filter_map(|f| g.life.crew.officers.get(f.crew?).map(|p| (p.clone(), f.health, f.job))).take(4).collect();
    let y0 = if d.fray.foes() > 0 || d.health < 0.99 { 102.0 } else { 72.0 };
    // Beside a wide ship there is only room for the faces
    let tight = !near;
    for (i, (p, health, job)) in list.iter().enumerate() {
        let (x, y) = (ui.pad, y0 + i as f32 * 27.0);
        if tight {
            ui.plate(Rect::new(x - 13.0, y - 1.0, 29.0, 25.0), 4.0, fade(BACK, 0.66));
            face(ui, p, Rect::new(x - 7.0, y, 23.0, 23.0), false);
            ui.fill(Rect::new(x - 11.0, y + 1.0 + 21.0 * (1.0 - health), 2.6, 21.0 * health), person_color(*health));
            continue;
        }
        ui.plate(Rect::new(x - 5.0, y - 1.0, 104.0, 25.0), 4.0, fade(BACK, 0.66));
        face(ui, p, Rect::new(x - 3.0, y, 23.0, 23.0), false);
        let name = p.name.split(' ').next().unwrap_or("").to_string();
        ui.text(&name, x + 25.0, y + 7.0, 10.0 * (68.0 / ui.width(&name, 10.0)).min(1.0), INK, Align::Left);
        ui.bar(Rect::new(x + 25.0, y + 13.0, 68.0, 2.6), *health, person_color(*health));
        let t = job.map_or(p.role.name(), |z| g.room_name(z));
        ui.text(t, x + 25.0, y + 20.0, 8.0, if job.is_some() { AMBER } else { DIM }, Align::Left);
    }
}

/// A small plan of the part of the station around the pilot, in the upper right corner. On a tram line it shows everything.
fn plan(ui: &Ui, d: &Deck) {
    let here = d.zone(d.pos);
    let part = here.map_or(0, |z| d.zones[z].part);
    let far = here.is_some_and(|z| d.zones[z].room == Room::Line);
    let whole = far || matches!(d.site, Site::Own(..)) && d.long < 330.0;
    let field = if whole { d.bounds } else { d.part(part, d.pos) };
    let k = (150.0 / field.w).min(74.0 / field.h);
    let (w, h) = (field.w * k, field.h * k);
    let from = vec2(ui.w - ui.pad - w, 12.0);
    let all = Rect::new(from.x - 6.0, from.y - 5.0, w + 12.0, h + 10.0);
    ui.plate(all, 7.0, fade(BACK, 0.78));
    ui.rim(all, 7.0, 0.8, fade(TEAL, 0.4));
    let at = |p: Vec2| from + (p - field.point()) * k;
    for s in &d.slabs {
        let z = &d.zones[s.zone];
        if !whole && (z.part != part || z.room == Room::Line || !s.bounds.overlaps(&field)) || s.shape.size().max_element() * k < 1.2 {
            continue;
        }
        let inside = here == Some(s.zone);
        if s.shape.size().min_element() * k < 1.4 {
            // Too thin to fill
            for i in 0..16 {
                ui.line(at(s.shape.point(i as f32 / 16.0, 0.5)), at(s.shape.point((i + 1) as f32 / 16.0, 0.5)), 1.2, fade(if inside { AMBER } else { TEAL }, 0.6));
            }
            continue;
        }
        floor(ui, &s.shape, &at, fade(if inside { AMBER } else { TEAL }, if inside { 0.45 } else if z.room.open() { 0.34 } else { 0.22 }));
    }
    for z in d.zones.iter().filter(|z| z.door.is_some() && (whole || z.part == part) && z.area.w.min(z.area.h) * k > 8.0) {
        ui.icon(z.room.icon(), at(z.area.center()), 9.5, fade(INK, 0.85));
    }
    if let Some(i) = d.social.need() {
        ui.disc(at(d.folk[i].pos), 2.2, ALERT);
    }
    let p = at(d.pos);
    ui.disc(p, 2.6, INK);
    ui.circle(p, 4.6, 1.0, AMBER);
}

// --- Going down, and on the ground ---

fn descent(ui: &Ui, g: &Game, left: f32, to: usize) {
    let b = &g.sys.bodies[to];
    let t = (left / DESCENT).clamp(0.0, 1.0) as f64;
    let top = crate::galaxy::low_orbit(b) - b.radius;
    let x = ui.pad + 6.0;
    ui.plate(Rect::new(ui.pad - 8.0, 6.0, 210.0, 120.0), 8.0, fade(BACK, 0.62));
    ui.fill(Rect::new(ui.pad - 1.0, 12.0, 2.0, 108.0), body_color(b));
    ui.text(&b.name, x, 26.0, 22.0 * (190.0 / ui.width(&b.name, 22.0)).min(1.0), INK, Align::Left);
    ui.text(b.describe(), x, 48.0, 14.0, DIM, Align::Left);
    let rows = [("Altitude", distance(top * t.powi(2))), ("Falling", speed((b.gm / b.radius).sqrt() * (0.02 + t.powf(1.5)))), ("Air", format!("{:.0}%", 100.0 * physics::air(b, top * t.powi(2)).min(9.99)))];
    for (i, (name, value)) in rows.iter().enumerate() {
        ui.text(name, x, 76.0 + i as f32 * 18.0, 14.0, DIM, Align::Left);
        ui.text(value, x + 150.0, 76.0 + i as f32 * 18.0, 14.0, INK, Align::Right);
    }
    let mid = vec2(ui.w * 0.5, ui.h * 0.44);
    ui.dial(mid, 112.0, 5.0, (rad(130.0), rad(230.0)), 1.0 - t as f32, AMBER);
    ui.dial(mid, 112.0, 5.0, (rad(50.0), rad(-50.0)), physics::air(b, top * t.powi(2)).min(1.0) as f32, TEAL);
    ui.text(if g.me().class().length() > 60.0 { "Lander on its way down" } else { "Final approach" }, ui.w * 0.5, ui.h - 40.0, 14.0, AMBER, Align::Center);
}

fn ground(ui: &mut Ui, g: &Game, r: &Render, k: &Controls, i: usize) {
    let Some(l) = &g.land else { return };
    let b = &g.sys.bodies[i];
    let x = ui.pad;
    // The picture runs a little ahead of the walker
    let grow = r.upscale() / ui.s;
    let at = |p: Vec2| r.outdoors(p).map(|(q, _)| q * grow);
    let (mid, zoom) = r.outdoors(l.pos).map_or((middle(ui), ui.h / 32.0), |(q, z)| (q * grow, z * grow));
    if let Some(c) = &l.city { bubbles(ui, &c.social, l.pos, &|i| c.spot(i), &at) }
    // Direction and distance of what the scanner has found, and of the way back
    let mut signs: Vec<(Vec2, String, Color)> = l.found.iter().map(|t| (t.pos, t.what.name().to_string(), AMBER)).collect();
    signs.sort_by(|a, b| a.0.distance(l.pos).total_cmp(&b.0.distance(l.pos)));
    signs.truncate(5);
    // The ship stands beside the station
    signs.push(if l.gate.is_some() { (crate::land::GATE + vec2(0.0, 12.0), "Spaceport".into(), TEAL) } else { (Vec2::ZERO, "Ship".into(), TEAL) });
    if l.on_foot {
        signs.push((l.rover, l.ride.name().into(), INK));
    }
    for f in l.fray.fighters.iter().filter(|f| f.side == Side::Foe && f.pos.distance(l.pos) < 60.0).take(4) {
        signs.push((f.pos, if f.kind == crate::arms::Kind::Machine { "Machine" } else { "Raider" }.into(), ALERT));
    }
    // The next sign in the same direction stands further out
    let mut used: Vec<Rect> = vec![];
    for (p, name, c) in &signs {
        let d = *p - l.pos;
        if (d * zoom).abs().cmpgt(vec2(ui.w * 0.5 - 40.0, ui.h * 0.5 - 30.0)).any() {
            let (label, u) = (format!("{name} {:.0} m", d.length()), d.normalize_or_zero());
            let place = |k: i32| {
                let further = k as f32 * 16.0 - 8.0;
                let (q, at) = label_place(ui, mid, u, &label, further);
                let w = ui.width(&label, 11.5) * 0.5 + 3.0;
                (further, Rect::new(at.x - w, at.y - 7.0, w * 2.0, 14.0).combine_with(Rect::new(q.x - 8.0, q.y - 8.0, 16.0, 16.0)))
            };
            if let Some((further, area)) = (0..8).map(place).find(|p| used.iter().all(|r| !r.overlaps(&p.1))) {
                used.push(area);
                pointer(ui, mid, u, &label, *c, further);
            }
        }
    }

    ui.plate(Rect::new(x - 12.0, 5.0, 214.0, 56.0), 7.0, fade(BACK, 0.62));
    ui.fill(Rect::new(x - 7.0, 10.0, 2.0, 46.0), body_color(b));
    let place = g.regions_of(i).get(l.region).map_or(b.name.clone(), |r| format!("{}, {}", r.name, b.name));
    ui.text(&place, x, 17.0, 16.0 * (190.0 / ui.width(&place, 16.0)).min(1.0), INK, Align::Left);
    ui.text(&format!("{}, {:.2} g", l.biome.name, l.pull), x, 34.0, 11.5, DIM, Align::Left);
    let state = if l.storm() > 0.25 { "Storm" } else if l.biome.breathable { "Breathable air" } else if l.on_foot { "Suit closed" } else { l.ride.name() };
    ui.text(state, x, 50.0, 11.5, if l.storm() > 0.25 { ALERT } else { DIM }, Align::Left);
    let hold = format!("Hold {} of {} t", g.me().spec().cargo - g.room(), g.me().spec().cargo);
    let w = ui.width(&hold, 11.5) + 16.0;
    ui.plate(Rect::new(ui.w - ui.pad + 8.0 - w, 7.0, w, 20.0), 5.0, fade(BACK, 0.62));
    ui.text(&hold, ui.w - ui.pad, 17.0, 11.5, INK, Align::Right);
    // What is known about the region
    if let Some(n) = g.life.fields.get(&(g.here, i, l.region)) {
        let t = format!("Life {}  Minerals {}  Metals {}", n[0], n[1], n[2]);
        ui.text(&t, ui.w - ui.pad, 37.0, 11.0, TEAL, Align::Right);
    }
    message(ui, g);

    // Air on the left, health on the right
    // Where one can breathe and nothing hurts, neither is worth a look
    let air = if l.biome.breathable { 1.0 } else { l.air / l.air_max.max(1.0) };
    let calm = l.biome.breathable && l.health > 0.99;
    if !calm {
    ui.dial(mid, RING - 14.0, 4.0, (rad(140.0), rad(220.0)), air, if air < 0.25 { ALERT } else { TEAL });
    ui.dial(mid, RING - 14.0, 4.0, (rad(40.0), rad(-40.0)), l.health, if l.health < 0.35 { ALERT } else { INK });
    for (a, t, c) in [(229.0, "AIR", TEAL), (-49.0, "SUIT", INK)] {
        let p = mid + Vec2::from_angle(rad(a)) * (RING - 14.0);
        ui.text(t, p.x, p.y, 9.0, fade(c, 0.8), Align::Center);
    }
    }

    stick(ui, k, thumb(ui).stick);
    let hand = l.at_hand();
    let (house, other) = (l.doorstep(), l.city.as_ref().and_then(|c| c.neighbour(l.pos)).filter(|_| l.on_foot));
    let talks = l.city.as_ref().is_some_and(|c| c.social.meeting.is_some());
    let main = if talks {
        ("news", "Goodbye", AMBER, false, 1.0)
    } else if let Some((t, left)) = &l.work {
        ("close", "Stop", AMBER, true, 1.0 - left / t.what.deed().map_or(1.0, |d| d.1))
    } else if hand.is_none() && house.is_some() {
        ("gate", "Enter", AMBER, true, 1.0)
    } else if hand.is_none() && other.is_some() {
        ("news", "Talk", AMBER, false, 1.0)
    } else {
        let (name, c) = hand.and_then(|t| t.what.deed()).map_or(("Nothing here", fade(DIM, 0.6)), |d| (d.0, AMBER));
        ("dig", name, c, false, if hand.is_some() { 1.0 } else { 0.0 })
    };
    let fight = fights(g);
    let arm = l.weapon(g.kit.arm()).unwrap_or(Arm::Pistol);
    let hero = &l.fray.hero;
    let main = if fight { (arm.key(), "Attack", ALERT, hero.swing < 0.15, if arm.is_blade() { (hero.swing / arm.pause()).min(1.0) } else { hero.power }) } else { main };
    let ride = (!l.on_foot || l.at_rover()).then_some((l.ride.key(), if l.on_foot { "Drive" } else { "Leave" }, TEAL, !l.on_foot, 0.0));
    let up = (l.at_ship() && l.on_foot).then_some(if l.gate.is_some() { ("gate", "Enter", AMBER, true, 1.0) } else { ("launch", "Launch", AMBER, true, 1.0) });
    let first = if fight { (l.on_foot && g.kit.arms.len() > 1).then_some(("trade", "Weapon", TEAL, false, 0.0)) } else { Some(("scan", "Scan", TEAL, l.pulse < 1.0, l.pulse / 4.0)) };
    cluster(ui, k, main, [first, ride, up]);
    if let Some(m) = l.city.as_ref().and_then(|c| c.social.meeting.as_ref().map(|m| (m, &c.social))) {
        return meeting(ui, m.0, m.1, false);
    }
    if let Some(t) = hand.filter(|_| !fight) {
        ui.text(t.what.name(), mid.x, mid.y - 46.0, 14.0, AMBER, Align::Center);
    } else if let Some((t, p)) = house.filter(|_| !fight).and_then(|t| at(l.door(&t).0).map(|p| (t, p))) {
        // The sign beside the door
        let kind = crate::indoors::House::of(t.id);
        let floors = kind.floors(t.id);
        let text = if floors > 1 { format!("{}, {floors} floors", kind.name()) } else { kind.name().to_string() };
        let w = ui.width(&text, 12.5) + 32.0;
        let b = Rect::new((p.x - w * 0.5).clamp(8.0, ui.w - w - 8.0), (p.y - 58.0).max(70.0), w, 20.0);
        ui.plate(b, 5.0, fade(BACK, 0.9));
        ui.rim(b, 5.0, 1.0, fade(AMBER, 0.7));
        ui.icon(kind.icon(), vec2(b.x + 13.0, b.y + 10.0), 14.0, INK);
        ui.text(&text, b.x + 24.0, b.y + 10.0, 12.5, INK, Align::Left);
    }
    if l.balk > 0.0 {
        let t = if l.on_foot { "Too deep to wade" } else { "Too deep for these wheels" };
        ui.text(t, mid.x, mid.y + 52.0, 13.0, fade(ALERT, l.balk.min(1.0)), Align::Center);
    }
}

/// On the way from one region to another.
fn trek(ui: &Ui, g: &Game, k: &Controls, i: usize) {
    let Some(t) = &g.trek else { return };
    let all = g.regions_of(i);
    let name = |n: usize| all.get(n).map_or("", |r| r.name.as_str());
    let mid = ui.w * 0.5;
    let half = 170.0;
    let (x0, x1) = (mid - half, mid + half);
    ui.plate(Rect::new(x0 - 12.0, 8.0, half * 2.0 + 24.0, 54.0), 8.0, fade(BACK, 0.78));
    ui.text(name(t.from), x0, 20.0, 14.0 * (150.0 / ui.width(name(t.from), 14.0)).min(1.0), DIM, Align::Left);
    ui.text(name(t.to), x1, 20.0, 14.0 * (150.0 / ui.width(name(t.to), 14.0)).min(1.0), AMBER, Align::Right);
    let done = 1.0 - (t.left / t.span).clamp(0.0, 1.0);
    ui.bar(Rect::new(x0, 34.0, half * 2.0, 2.4), done, TEAL);
    ui.icon(g.kit.ride.key(), vec2(x0 + half * 2.0 * done, 33.0), 18.0, INK);
    ui.text(&format!("{} km to go on {}", thousands((t.km * (1.0 - done as f64)) as i64), g.sys.bodies[i].name), x0, 52.0, 11.5, DIM, Align::Left);
    let left = t.left / if t.fast { 8.0 } else { 1.0 };
    ui.text(&format!("{left:.0} s"), x1, 52.0, 12.5, INK, Align::Right);
    message(ui, g);
    cluster(ui, k, ("warp", if t.fast { "Time x8" } else { "Time x1" }, AMBER, t.fast, done), [None, None, None]);
}

/// What the ship met on its way. The journey waits for the answer. `true` while something is shown.
pub fn incident(ui: &mut Ui, g: &mut Game) -> bool {
    let Some(e) = g.incident.clone() else { return false };
    let c = ui.w * 0.5;
    ui.fill(Rect::new(0.0, 0.0, ui.w, ui.h), Color::new(0.0, 0.0, 0.0, 0.40));
    let n = e.choices.len();
    let h = if e.end.is_some() { 196.0 } else { 116.0 + n as f32 * 42.0 };
    let r = Rect::new(c - 250.0, (ui.h - h) * 0.5, 500.0, h);
    ui.plate(r, 10.0, Color { a: 0.95, ..BACK });
    ui.panel(r);
    let beat = 0.6 + 0.4 * (get_time() as f32 * 4.0).sin().abs();
    ui.icon(e.kind.icon(), vec2(r.x + 34.0, r.y + 32.0), 34.0, if e.end.is_some() { AMBER } else { fade(ALERT, beat) });
    ui.text(e.title, r.x + 62.0, r.y + 23.0, 20.0, AMBER, Align::Left);
    let y = ui.wrap(e.end.as_ref().unwrap_or(&e.text), r.x + 62.0, r.y + 46.0, r.w - 82.0, 14.0, INK);
    if e.end.is_some() {
        if g.wounds.iter().any(|w| w.any()) {
            ui.wrap("Tap a room and send somebody, or use the button at the bottom to send everybody.", r.x + 62.0, y + 6.0, r.w - 82.0, 12.0, DIM);
        }
        if ui.button(Rect::new(r.x + 62.0, r.y + r.h - 46.0, 160.0, 34.0), "Continue", true, true) || is_key_pressed(KeyCode::Enter) {
            g.close_incident();
        }
        return true;
    }
    let mut chosen = None;
    for (i, (label, hint)) in e.choices.iter().enumerate() {
        let at = Rect::new(r.x + 14.0, r.y + r.h - 10.0 - (n - i) as f32 * 42.0, r.w - 28.0, 38.0);
        if ui.button(at, "", false, true) {
            chosen = Some(i);
        }
        ui.text(label, at.x + 14.0, at.y + 13.0, 14.0, INK, Align::Left);
        ui.text(hint, at.x + 14.0, at.y + 28.0, 11.0 * ((at.w - 28.0) / ui.width(hint, 11.0)).min(1.0), DIM, Align::Left);
    }
    if let Some(i) = chosen {
        g.decide(i);
    }
    true
}

/// Good news, such as an arrival: it comes down from the top and leaves by itself.
pub fn banner(ui: &mut Ui, g: &mut Game) {
    let Some(n) = g.notice.clone() else { return };
    let k = (n.age / 0.25).min((6.0 - n.age) / 0.4).clamp(0.0, 1.0);
    let w = (ui.width(&n.text, 12.5).max(ui.width(&n.title, 18.0)) + 76.0).clamp(240.0, 480.0);
    let r = Rect::new((ui.w - w) * 0.5, 58.0 - 26.0 * (1.0 - k), w, 48.0);
    ui.plate(r, 9.0, fade(BACK, k));
    ui.plate(r, 9.0, fade(AMBER, 0.10 * k));
    ui.rim(r, 9.0, 1.4, fade(AMBER, k));
    ui.disc(vec2(r.x + 27.0, r.y + 24.0), 15.0, fade(AMBER, 0.18 * k));
    ui.icon("target", vec2(r.x + 27.0, r.y + 24.0), 20.0, fade(AMBER, k));
    ui.text(&n.title, r.x + 52.0, r.y + 16.0, 18.0 * ((w - 64.0) / ui.width(&n.title, 18.0)).min(1.0), fade(AMBER, k), Align::Left);
    ui.text(&n.text, r.x + 52.0, r.y + 34.0, 12.5 * ((w - 64.0) / ui.width(&n.text, 12.5)).min(1.0), fade(INK, k), Align::Left);
    if ui.tapped(r) {
        g.notice = None;
    }
}

// --- Conversations and stories ---

/// The call that waits, or the conversation that runs. The flight goes on behind it.
pub fn radio(ui: &mut Ui, g: &mut Game) {
    let c = ui.w * 0.5;
    if let Some((ship, person, trouble)) = g.caller().filter(|_| g.life.talk.is_none()) {
        let r = Rect::new(c - 170.0, 66.0, 340.0, 48.0);
        ui.fill(r, BACK);
        ui.panel(r);
        ui.icon("comms", vec2(r.x + 22.0, 90.0), 22.0, if trouble { ALERT } else { TEAL });
        ui.text("Incoming call", r.x + 42.0, 79.0, 12.0, DIM, Align::Left);
        ui.text(&ship, r.x + 42.0, 97.0, 16.0 * (130.0 / ui.width(&ship, 16.0)).min(1.0), if trouble { ALERT } else { INK }, Align::Left);
        let _ = person;
        if ui.button(Rect::new(r.x + 178.0, 73.0, 76.0, 34.0), "Answer", true, true) || is_key_pressed(KeyCode::Y) {
            g.pick_up_call();
        }
        if ui.button(Rect::new(r.x + 260.0, 73.0, 72.0, 34.0), "Ignore", false, true) {
            g.life.incoming = None;
        }
        return;
    }
    let Some(t) = g.life.talk.clone() else { return };
    let options = g.replies();
    // Up to three rows of options under the text, tall enough for a thumb
    let n = options.len();
    let across = if n > 4 { 3 } else { 2 };
    let rows = if t.over() { 1 } else { n.div_ceil(across).max(1) };
    let r = Rect::new(c - 235.0, 64.0, 470.0, 110.0 + rows as f32 * 30.0);
    ui.plate(r, 10.0, Color { a: 0.92, ..BACK });
    ui.panel(r);
    // Letters appear while the other side speaks
    let speaks = g.life.log.messages.iter().rev().find(|m| m.channel == Channel::Direct).is_some_and(|m| g.time - m.time < t.line().len() as f64 * 0.045);
    if let Some((_, p)) = g.life.other.clone().filter(|_| t.contact.kind != crate::comms::Kind::Unknown) {
        face(ui, &p, Rect::new(r.x + 8.0, r.y + 8.0, 92.0, 92.0), speaks);
    } else {
        ui.fill(Rect::new(r.x + 8.0, r.y + 8.0, 92.0, 92.0), Color::new(0.08, 0.0, 0.08, 1.0));
        for i in 0..18 {
            let h = ((get_time() * 3.0 + i as f64 * 0.7).sin() * (get_time() * 1.3 + i as f64).cos()).abs() as f32 * 40.0 + 1.0;
            ui.fill(Rect::new(r.x + 11.0 + i as f32 * 4.9, r.y + 54.0 - h, 2.6, h * 2.0), Color::new(0.95, 0.30, 0.85, 0.8));
        }
    }
    let x = r.x + 110.0;
    let tone = color(t.contact.faction.color());
    ui.text(&t.contact.person_name, x, r.y + 17.0, 16.0 * (250.0 / ui.width(&t.contact.person_name, 16.0)).min(1.0), tone, Align::Left);
    ui.text(&t.contact.name, x, r.y + 33.0, 12.0 * (250.0 / ui.width(&t.contact.name, 12.0)).min(1.0), DIM, Align::Left);
    ui.text(["Friendly", "Calm", "Wary", "Angry", "Afraid", "Strange"][t.mood() as usize], r.x + r.w - 12.0, r.y + 17.0, 12.0, DIM, Align::Right);
    ui.wrap(t.line(), x, r.y + 53.0, r.w - 122.0, 14.5, INK);
    if t.over() {
        if ui.button(Rect::new(x, r.y + 106.0, 140.0, 27.0), "Close", true, true) {
            g.hang_up();
        }
        return;
    }
    let w = (r.w - 16.0) / across as f32;
    let mut chosen = None;
    for (i, (o, open)) in options.iter().enumerate() {
        let at = Rect::new(r.x + 8.0 + (i % across) as f32 * w, r.y + 106.0 + (i / across) as f32 * 30.0, w - 5.0, 27.0);
        if ui.button(at, &o.label, false, *open) {
            chosen = Some(i);
        }
    }
    if let Some(i) = chosen {
        g.reply(i);
    }
}

/// A story or a find. The world waits meanwhile. `true` while something is shown.
pub fn story(ui: &mut Ui, g: &mut Game) -> bool {
    let c = ui.w * 0.5;
    if let Some((title, text)) = g.life.tale.clone() {
        ui.fill(Rect::new(0.0, 0.0, ui.w, ui.h), Color::new(0.0, 0.0, 0.0, 0.45));
        let r = Rect::new(c - 220.0, 110.0, 440.0, 150.0);
        ui.plate(r, 10.0, Color { a: 0.95, ..BACK });
        ui.panel(r);
        ui.text(&title, r.x + 20.0, r.y + 24.0, 20.0, AMBER, Align::Left);
        ui.wrap(&text, r.x + 20.0, r.y + 52.0, r.w - 40.0, 16.0, INK);
        if ui.button(Rect::new(r.x + 20.0, r.y + 106.0, 140.0, 32.0), "Continue", true, true) || is_key_pressed(KeyCode::Enter) {
            g.life.tale = None;
        }
        return true;
    }
    let Some(s) = g.life.story.clone() else { return false };
    ui.fill(Rect::new(0.0, 0.0, ui.w, ui.h), Color::new(0.0, 0.0, 0.0, 0.5));
    let r = Rect::new(c - 285.0, 26.0, 570.0, ui.h - 52.0);
    ui.plate(r, 10.0, Color { a: 0.95, ..BACK });
    ui.panel(r);
    let mut x = r.x + 20.0;
    let mut w = r.w - 40.0;
    if let Some(p) = &s.person {
        face(ui, p, Rect::new(x, r.y + 18.0, 120.0, 120.0), s.end.is_none() && get_time() % 9.0 < 3.0);
        let name = p.title();
        ui.text(&name, x + 60.0, r.y + 150.0, 12.0 * (124.0 / ui.width(&name, 12.0)).min(1.0), color(p.faction.color()), Align::Center);
        x += 136.0;
        w -= 136.0;
    }
    ui.text(s.event.title, x, r.y + 28.0, 21.0, AMBER, Align::Left);
    let y = ui.wrap(s.end.as_ref().map_or(&s.text, |e| &e.0), x, r.y + 54.0, w, 15.5, INK);
    if let Some((_, lines)) = &s.end {
        for (i, l) in lines.iter().enumerate() {
            ui.text(l, x, y + 8.0 + i as f32 * 18.0, 15.0, TEAL, Align::Left);
        }
        if ui.button(Rect::new(r.x + 20.0, r.y + r.h - 50.0, 170.0, 36.0), "Continue", true, true) || is_key_pressed(KeyCode::Enter) {
            g.close_story();
        }
        return true;
    }
    let scene = g.scene();
    let n = s.event.choices.len();
    let mut chosen = None;
    for (i, o) in s.event.choices.iter().enumerate() {
        let closed = o.blocked(&scene, &|k| g.have(k));
        let at = Rect::new(r.x + 20.0, r.y + r.h - 12.0 - (n - i) as f32 * 40.0, r.w - 40.0, 34.0);
        let label = closed.as_ref().map_or(o.label.to_string(), |why| format!("{}  ({why})", o.label));
        if ui.button(at, &label, false, closed.is_none()) {
            chosen = Some(i);
        }
    }
    if let Some(i) = chosen {
        g.answer(i);
    }
    true
}

impl Controls {
    /// The device over everything else, and what it was asked to do.
    pub fn device(&mut self, ui: &mut Ui, g: &mut Game, dt: f32) -> Action {
        match self.gear.show(ui, g, dt) {
            Some(o) => self.obey(g, o),
            None => Action::None,
        }
    }
}
impl Screen {
    pub fn icon(self) -> &'static str {
        match self { Screen::Watch => "watch", Screen::Phone => "comms", Screen::Tablet => "tablet", Screen::Computer => "computers" }
    }
}
