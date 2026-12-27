//! Journeys inside a system. The pilot picks a place, the ship needs its time, and meanwhile life on board goes on:
//! rocks, raiders, signals and fires, rooms that break and a crew that mends them. No drawing here.

use crate::arms::{raider, Arm, Side};
use crate::career::Data;
use crate::deck::{rooms_of, Deck, Room, Wound, HAND};
use crate::galaxy::{low_orbit, Body, Class, Kind};
use crate::game::{hostile, Drift, Event, Game, Loot, Mode, Target};
use crate::kinds::Hull;
use crate::people::Role;
use crate::rng::{derive, Rng};
use crate::ship::Team;
use macroquad::math::{DVec2, Vec2};

/// How much faster the journey can run. The last one is for waiting until something happens.
pub const PACES: [u32; 4] = [1, 3, 10, 40];

/// A journey from one body to another.
#[derive(Clone, Debug)]
pub struct Voyage {
    pub to: usize,
    pub from: usize,
    /// Start and end, measured from the two bodies.
    leave: DVec2, land: DVec2,
    /// How far the course swings out to stay clear of the stars.
    bow: f64,
    /// Seconds in all, and seconds behind us.
    pub span: f32, pub done: f32,
    /// Place in `PACES`.
    pub pace: usize,
    /// When something will happen, in seconds, the next one last.
    pub(crate) fates: Vec<f32>,
    pub length: f64,
}

impl Voyage {
    /// Share of the way, 0 to 1: slow near both ends.
    pub fn share(&self) -> f64 {
        let u = (self.done / self.span).clamp(0.0, 1.0) as f64;
        let k = 4.0f64;
        let half = |u: f64| 0.5 * ((k * u).exp() - 1.0) / ((k * 0.5).exp() - 1.0);
        if u < 0.5 { half(u) } else { 1.0 - half(1.0 - u) }
    }
    pub fn left(&self) -> f32 {
        (self.span - self.done).max(0.0)
    }
}

/// Seconds that a way of this length takes.
pub fn span(far: f64) -> f32 {
    (14.0 + 11.0 * (far / 1.0e7).max(1.0).log10()).min(80.0) as f32
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trouble { Rocks, Raiders, Signal, Flare, Fault }

impl Trouble {
    pub const ALL: [Trouble; 5] = [Trouble::Rocks, Trouble::Raiders, Trouble::Signal, Trouble::Flare, Trouble::Fault];
    pub fn icon(self) -> &'static str {
        ["danger", "attack", "comms", "star", "engine"][self as usize]
    }
}

/// Something that stops the journey and wants an answer.
#[derive(Clone, Debug)]
pub struct Incident {
    pub kind: Trouble, pub title: &'static str, pub text: String,
    /// What can be done, and what that means.
    pub choices: Vec<(String, String)>,
    /// How it ended.
    pub end: Option<String>,
    seed: u64, price: i64,
}

/// A banner over everything else.
#[derive(Clone, Debug)]
pub struct Notice { pub title: String, pub text: String, pub age: f32 }

impl Game {
    pub fn notify(&mut self, title: impl Into<String>, text: impl Into<String>) {
        self.notice = Some(Notice { title: title.into(), text: text.into(), age: 0.0 });
        self.events.push(Event::Chime);
    }

    // --- On the way ---

    /// Whether a journey to the target can begin, and why not.
    pub fn can_travel(&self) -> Result<usize, &'static str> {
        let Some(Target::Body(i)) = self.target else { return Err("Choose a destination on the map first") };
        let to = self.harbour_world(i);
        let b = &self.sys.bodies[to];
        let close = if b.is_station() { 45_000.0 } else if b.is_star() { 0.6 * star_berth(b) } else { (low_orbit(b) - b.radius) * 1.4 };
        if b.pos.distance(self.me().pos) - b.radius < close { Err("You are already there") } else { Ok(to) }
    }
    /// A station on the ground is reached through the orbit of its world.
    pub(crate) fn harbour_world(&self, i: usize) -> usize {
        let b = &self.sys.bodies[i];
        if b.is_ground() { b.parent } else { i }
    }
    pub(crate) fn set_out(&mut self) {
        let Ok(to) = self.can_travel() else { return };
        if let Some(Target::Body(i)) = self.target {
            if self.sys.bodies[i].is_ground() {
                self.site = Some((to, self.sys.bodies[i].region));
            }
        }
        let p = self.me().pos;
        let from = self.nearest().0;
        let b = &self.sys.bodies[to];
        let mut way = (p - b.pos).normalize_or(DVec2::X);
        if b.is_station() {
            // On the open side, never between the station and the ground
            let out = (b.pos - self.sys.bodies[b.parent].pos).normalize_or(DVec2::X);
            let up = way.dot(out);
            way = (way - out * up + out * up.max(0.25)).normalize_or(out);
        }
        let far = if b.is_star() { star_berth(b) } else if b.is_station() { b.radius + 3200.0 + self.me().spec().length as f64 } else { low_orbit(b) };
        let (leave, land) = (p - self.sys.bodies[from].pos, way * far);
        let length = p.distance(b.pos + land);
        let mut v = Voyage { to, from, leave, land, bow: 0.0, span: span(length), done: 0.0, pace: 0, fates: vec![], length };
        // The smallest bend that keeps the ship away from every star
        let stars: Vec<(DVec2, f64)> = self.sys.bodies.iter().filter(|b| b.is_star()).map(|b| (b.pos, if matches!(b.kind, Kind::Star(c) if c.is_compact()) { (b.radius * 6.0).max(2.0e7) } else { b.radius * 1.75 })).collect();
        for k in 0..60 {
            v.bow = ((k + 1) / 2) as f64 * 0.05 * length * if k % 2 == 0 { 1.0 } else { -1.0 };
            let (a, b) = (p, b.pos + land);
            if (1..64).all(|i| { let q = path(a, b, v.bow, i as f64 / 64.0); stars.iter().all(|(s, safe)| q.distance(*s) > *safe) }) {
                break;
            }
        }
        let danger = self.galaxy.stars[self.here].danger as f32;
        let mut r = Rng(self.rng.next());
        for (first, chance) in [(0.22, 0.55 + 0.1 * danger), (0.58, 0.22 + 0.1 * danger)] {
            if v.span > 16.0 && r.chance(chance) {
                v.fates.push(v.span * (first + r.range(0.0, 0.26)));
            }
        }
        v.fates.reverse();
        self.ships.truncate(1);
        self.bolts.clear();
        self.drift.clear();
        self.ships[0].vel = Vec2::ZERO;
        self.ships[0].hold = None;
        (self.tide, self.rate, self.warp, self.autodock) = (0.0, 1.0, 0, false);
        self.mode = Mode::Cruise;
        self.voyage = Some(v);
        self.incident = None;
        self.rooms_ready();
        if self.deck.is_none() {
            self.deck = Some(Box::new(self.own_deck()));
        }
        self.message.1 = 0.0;
    }
    pub(crate) fn own_deck(&self) -> Deck {
        let me = self.me();
        let mut d = Deck::own(me.class(), me.faction(), &self.life.crew);
        d.rng = Rng(derive(self.pilot, self.time as u64));
        d.social.names = crate::social::names(self, "the ship");
        d.social.rumours = crate::social::rumours(self);
        d
    }
    /// One entry for every room of the ship; a new ship is whole.
    pub(crate) fn rooms_ready(&mut self) {
        let n = rooms_of(self.me().class(), self.me().faction()).len();
        if self.wounds.len() != n {
            self.wounds = vec![Wound::default(); n];
        }
    }
    pub fn hurry_up(&mut self) {
        if let Some(v) = &mut self.voyage {
            v.pace = (v.pace + 1) % (PACES.len() - 1);
        }
    }
    /// Lets the time run until the ship arrives or something happens.
    pub fn wait(&mut self) {
        let calm = self.aboard();
        if let Some(v) = self.voyage.as_mut().filter(|_| calm) {
            v.pace = if v.pace == PACES.len() - 1 { 0 } else { PACES.len() - 1 };
        }
    }
    fn aboard(&self) -> bool {
        self.deck.as_ref().is_none_or(|d| d.fray.foes() == 0)
    }
    /// How many steps of time belong to one step of the game.
    pub(crate) fn pace(&self) -> u32 {
        let waits = self.incident.is_some() || self.life.story.is_some() || self.life.tale.is_some();
        match &self.voyage {
            Some(v) if self.mode == Mode::Cruise && !waits => PACES[v.pace],
            Some(_) if self.mode == Mode::Cruise => 0,
            _ => 1,
        }
    }
    /// How well a system of the ship works, 1 when nothing is broken. The best of several rooms counts.
    pub fn works(&self, room: Room) -> f32 {
        let rooms = rooms_of(self.me().class(), self.me().faction());
        let best = rooms.iter().zip(&self.wounds).filter(|(r, _)| **r == room || room == Room::Bridge && **r == Room::Cockpit).map(|(_, w)| w.wear).fold(9.0, f32::min);
        if best > 1.0 { 1.0 } else { 1.0 - best }
    }
    /// How fast the journey goes, compared with a whole ship.
    pub fn drive(&self) -> f32 {
        let helm = if self.works(Room::Bridge) < 0.5 { 0.7 } else { 1.0 };
        (0.25 + 0.75 * self.works(Room::Engines)) * helm * (1.0 + self.life.bonus().thrust * 0.5)
    }
    /// Real seconds until the ship arrives, as fast as time runs now.
    pub fn eta(&self) -> f32 {
        self.voyage.as_ref().map_or(0.0, |v| v.left() / self.drive().max(0.05))
    }

    pub(crate) fn voyage_step(&mut self, dt: f32) {
        let Some(mut v) = self.voyage.take() else {
            return self.drop_out(None);
        };
        let before = self.ships[0].pos;
        // A fight on board does not stop the engines, but nobody hurries now
        if !self.aboard() {
            v.pace = 0;
        }
        v.done += dt * self.drive();
        let (a, b) = (self.sys.bodies[v.from].pos + v.leave, self.sys.bodies[v.to].pos + v.land);
        let p = path(a, b, v.bow, v.share());
        let ahead = path(a, b, v.bow, (v.share() + 1.0e-4).min(1.0));
        let me = &mut self.ships[0];
        me.pos = p;
        me.angle = (ahead - p).normalize_or(DVec2::from_angle(me.angle as f64)).to_angle() as f32;
        me.thrust = 0.8;
        me.recharge(dt);
        self.cruise = p.distance(before) / dt.max(1e-4) as f64;
        self.anchor.host = self.ruler(p);
        (self.anchor.pos, self.anchor.vel, self.anchor.port) = (p, self.sys.bodies[self.anchor.host].vel, None);
        if v.done >= v.span {
            return self.make_port(v.to);
        }
        let due = v.fates.last().is_some_and(|t| v.done >= *t) && self.life.story.is_none() && self.aboard() && self.charge.is_none();
        if due {
            v.fates.pop();
            v.pace = 0;
        }
        self.voyage = Some(v);
        if due {
            self.happen(None);
        }
    }
    fn make_port(&mut self, to: usize) {
        self.voyage = None;
        self.drop_out(Some(to));
        let b = &self.sys.bodies[to];
        let name = b.name.clone();
        let text = if b.is_station() {
            "Traffic control has you on its screens".to_string()
        } else if let Some((_, r)) = self.site.filter(|s| s.0 == to) {
            format!("In orbit. {} lies below", self.regions_of(to).get(r).map_or("The landing site".into(), |r| r.name.clone()))
        } else if b.is_star() {
            "The scoops fill the tank while you stay here".into()
        } else if b.has_ground() {
            "In orbit. Open the world map to choose where to land".into()
        } else {
            "In orbit. There is no ground below these clouds".into()
        };
        self.notify(format!("Arrived at {name}"), text);
        self.events.push(Event::Save);
    }

    // --- What can happen ---

    /// Something happens on the way: what fits the place, unless `what` says so.
    pub fn happen(&mut self, what: Option<Trouble>) {
        let star = &self.galaxy.stars[self.here];
        let danger = star.danger as f32;
        let mut r = Rng(self.rng.next());
        let hot = matches!(self.sys.bodies[0].kind, Kind::Star(c) if !c.is_compact() && c != Class::WhiteDwarf && c != Class::L);
        let kind = what.unwrap_or_else(|| {
            let table = [(Trouble::Rocks, 3.0), (Trouble::Raiders, 0.7 + 1.5 * danger), (Trouble::Signal, 3.0), (Trouble::Flare, if hot { 1.3 } else { 0.0 }), (Trouble::Fault, 1.6)];
            let mut roll = r.unit() * table.iter().map(|t| t.1).sum::<f32>();
            table.into_iter().find(|t| { roll -= t.1; roll < 0.0 }).map_or(Trouble::Rocks, |t| t.0)
        });
        let price = ((self.me().fit.price() as f64 * 0.012).max(300.0) as i64 / 50 * 50).min(self.credits.max(300));
        let two = |a: &str, b: &str| (a.to_string(), b.to_string());
        let (title, text, choices) = match kind {
            Trouble::Rocks => ("Rocks ahead", r.pick(&["The bow radar shows a loose swarm of stones right across the course. The first ones pass before the alarm is over.", "An asteroid has broken up here not long ago. The pieces have not yet moved apart.", "Dust on the sensors, then gravel, then something the size of a house."]).to_string(),
                vec![two("Evade", "A good pilot gets through without a scratch"), two("Raise the shields and push through", "Shields take the worst, some stones will hit"), two("Slow down and creep past", "Safe, but it takes time")]),
            Trouble::Raiders => ("Raiders", r.pick(&["A ship without a name crosses the bow and matches speed. Its magnets are already warm.", "Two shadows leave the glare of the star behind you. Neither answers the radio.", "\"Cut your drive and open the lock,\" says a voice. \"We only want what is in the hold.\""]).to_string(),
                vec![two("Drop out and fight", "A battle in open space"), two("Outrun them", "The reactor must hold. They will shoot"), two("Let them board, then fight in the corridors", "Hand to hand. Your weapons decide"), (format!("Pay {} cr", crate::ui::thousands(price)), "They keep their word, mostly".into())]),
            Trouble::Signal => ("A signal", r.pick(&["A distress beacon, very weak, repeats a call sign that no register knows.", "Somebody taps on an open channel. Long, short, short. Then a pause, always the same length.", "The antenna picks up a transponder of a ship that was lost eleven years ago."]).to_string(),
                vec![two("Drop out and look", "It may be a wreck, a trap, or somebody in need"), two("Record it from here", "The data is worth a little"), two("Fly on", "Somebody else will come")]),
            Trouble::Flare => ("Stellar flare", format!("{} throws a loop of plasma into space. The radiation will be here in a minute.", self.sys.bodies[0].name),
                vec![two("Shut down and drift behind the shield", "Costs time, saves the wiring"), two("Keep going", "Something will burn out")]),
            Trouble::Fault => {
                let engine = r.chance(0.5);
                (if engine { "Coolant leak" } else { "Short circuit" }, if engine { "White steam fills the reactor room. The pressure falls, and with it the power." } else { "A smell of hot plastic, then a bang behind a panel. The lights in one room go out." }.to_string(),
                    vec![two("Send the crew", "They will put it out and mend it"), two("Cut the power of that room", "No fire, but the room stays dead until it is repaired")])
            }
        };
        if let Some(v) = &mut self.voyage {
            v.pace = 0;
        }
        self.incident = Some(Incident { kind, title, text, choices, end: None, seed: r.next(), price });
        self.events.push(Event::Alarm);
    }

    pub fn decide(&mut self, choice: usize) {
        let Some(mut e) = self.incident.take() else { return };
        if e.end.is_some() || choice >= e.choices.len() {
            self.incident = Some(e);
            return;
        }
        let mut r = Rng(e.seed);
        let bonus = self.life.bonus();
        let shield = self.works(Room::Shields) * (self.me().shield / self.me().spec().shield.max(1.0));
        let name = |g: &Game, z: usize| g.room_name(z).to_lowercase();
        let end = match (e.kind, choice) {
            (Trouble::Rocks, 0) => {
                if r.chance((0.55 + bonus.turn) * self.works(Room::Bridge)) {
                    "The ship rolls, once, twice, and the stones are behind you.".into()
                } else {
                    let z = self.strike(&mut r, 0.55, true);
                    format!("One stone was faster. It went through the {}.", name(self, z))
                }
            }
            (Trouble::Rocks, 1) => {
                self.ships[0].shield *= 0.35;
                let n = 1 + usize::from(r.chance(0.8 - 0.6 * shield)) + usize::from(r.chance(0.4 - 0.3 * shield));
                let hit: Vec<String> = (0..n).map(|_| { let z = self.strike(&mut r, 0.45 - 0.22 * shield, shield < 0.3); name(self, z) }).collect();
                format!("The shields glow white. Stones got through to the {}.", hit.join(" and the "))
            }
            (Trouble::Raiders, 0) => {
                self.drop_out(None);
                for _ in 0..1 + r.below(1 + self.galaxy.stars[self.here].danger as usize) {
                    let at = self.me().pos;
                    self.spawn_kind(Team::Pirate, at, 3000.0);
                }
                self.target = self.ships.iter().skip(1).find(|s| hostile(Team::Player, s.team, false)).map(|s| Target::Ship(s.id));
                self.say("Battle stations!");
                return;
            }
            (Trouble::Raiders, 1) => {
                let fast = r.chance((0.45 + bonus.thrust) * self.works(Room::Engines));
                let z = self.strike(&mut r, 0.4, false);
                if fast {
                    format!("Their last shots hit the {}. Then they fall behind and grow small.", name(self, z))
                } else {
                    let more = self.strike(&mut r, 0.5, true);
                    let n = self.boarders(&mut r);
                    format!("They are faster. The {} and the {} are hit, and the lock is forced open: {n} of them are on board.", name(self, z), name(self, more))
                }
            }
            (Trouble::Raiders, 2) => {
                let n = self.boarders(&mut r);
                format!("The lock opens. {n} raiders step into the corridor and see too late that you are waiting for them.")
            }
            (Trouble::Raiders, _) => {
                self.credits = (self.credits - e.price).max(0);
                if r.chance(0.12) {
                    let n = self.boarders(&mut r);
                    format!("They take the money and come on board all the same: {n} of them.")
                } else {
                    "The money is gone, and so are they.".into()
                }
            }
            (Trouble::Signal, 0) => {
                self.look_into(&mut r);
                return;
            }
            (Trouble::Signal, 1) => {
                let value = 120 + r.below(260) as i64;
                self.life.data.push(Data { name: format!("Recorded signal near {}", self.galaxy.stars[self.here].name), value });
                format!("Four minutes of it are on file. A station will pay about {value} cr for the recording.")
            }
            (Trouble::Flare, 1) => {
                self.ships[0].heat = 80.0;
                let z = self.strike(&mut r, 0.6, false);
                let far = self.wounds.len();
                let other = r.below(far);
                self.wounds[other].fire = self.wounds[other].fire.max(0.3);
                format!("The hull ticks and sings. Fuses burn out in the {}, and something smells of smoke in the {}.", name(self, z), name(self, other))
            }
            (Trouble::Fault, _) => {
                let z = if e.title == "Coolant leak" { 0 } else { 3 + r.below(self.wounds.len() - 3) };
                let w = &mut self.wounds[z];
                if choice == 0 {
                    (w.wear, w.fire) = (w.wear.max(0.45), 0.35);
                    self.send_crew(z);
                    format!("The nearest hands run to the {}.", name(self, z))
                } else {
                    w.wear = w.wear.max(0.8);
                    format!("It is dark and quiet in the {} now. Send somebody when there is time.", name(self, z))
                }
            }
            (kind, _) => {
                if let Some(v) = self.voyage.as_mut().filter(|_| kind != Trouble::Signal) {
                    v.span += 14.0;
                }
                if kind == Trouble::Signal { "The voice grows weaker. After an hour it is gone.".into() } else if kind == Trouble::Rocks { "An hour of small corrections, and not one scratch.".into() } else { "Everything off, everybody behind the shield. Then the lights come back, one by one.".into() }
            }
        };
        e.end = Some(end);
        self.incident = Some(e);
    }
    pub fn close_incident(&mut self) {
        self.incident = None;
        self.events.push(Event::Save);
    }
    /// What waits at the source of a signal.
    fn look_into(&mut self, r: &mut Rng) {
        let danger = self.galaxy.stars[self.here].danger;
        self.drop_out(None);
        let at = self.me().pos;
        let trap = r.chance(0.10 + 0.12 * danger as f32);
        for _ in 0..if trap { 1 } else { 2 + r.below(3) } {
            let pos = at + DVec2::from_angle(r.angle() as f64) * r.range(500.0, 1500.0) as f64;
            let good = r.below(crate::economy::GOODS.len());
            let n = 1 + r.below(1 + (self.me().spec().cargo as usize / 8).min(40)) as u32;
            self.drift.push(Drift { pos, what: Loot::Goods(good, n) });
        }
        let text = if trap {
            self.spawn_kind(Team::Pirate, at, 3500.0);
            "A buoy, and behind it a ship that has waited for somebody like you"
        } else if r.chance(0.35) {
            let id = self.spawn(Hull::Sloop, Team::Trader, at, 1200.0);
            if let Some(s) = self.ships.iter_mut().find(|s| s.id == id) {
                s.ai.adrift = true;
            }
            "A ship without power, and its cargo drifting around it. Hail it"
        } else {
            "Nobody left. The cargo still floats where the ship broke up"
        };
        self.notify("Source of the signal", text);
    }

    // --- Damage and repair ---

    pub fn room_name(&self, zone: usize) -> &'static str {
        rooms_of(self.me().class(), self.me().faction()).get(zone).map_or("Hull", |r| r.name())
    }
    /// A hit on some room; returns which.
    pub(crate) fn strike(&mut self, r: &mut Rng, k: f32, hole: bool) -> usize {
        self.rooms_ready();
        let z = loop {
            let z = r.below(self.wounds.len());
            if z != 1 || r.chance(0.2) { break z }
        };
        let k = k * r.range(0.75, 1.3) * self.me().spec().armor.clamp(0.4, 1.0);
        let w = &mut self.wounds[z];
        w.wear = (w.wear + k).min(1.0);
        if hole && r.chance(0.5) {
            w.breach = 1.0;
        }
        if r.chance(0.42) {
            w.fire = w.fire.max(0.35);
        }
        let me = &mut self.ships[0];
        me.hull = (me.hull - me.spec().hull * k * 0.12).max(me.spec().hull * 0.05);
        self.events.push(Event::Jolt(k));
        z
    }
    /// Raiders come through the airlock. Returns how many.
    pub fn boarders(&mut self, r: &mut Rng) -> usize {
        let danger = self.galaxy.stars[self.here].danger;
        let n = (1 + r.below(2) + (danger as usize).min(2) + usize::from(self.me().class() >= Hull::Frigate) + usize::from(self.me().class() >= Hull::Battleship) * 2).min(6);
        let owner = self.galaxy.stars[self.here].owner;
        if self.deck.is_none() {
            self.deck = Some(Box::new(self.own_deck()));
        }
        let Some(d) = &mut self.deck else { return 0 };
        let gate = d.zones.iter().position(|z| z.room == Room::Airlock).unwrap_or(0);
        let mut there = 0;
        for i in 0..n {
            let zone = if i < 2 { gate } else { 1 };
            let Some(pos) = d.spot(zone) else { continue };
            d.fray.fighters.push(raider(pos, owner, danger, r));
            there += 1;
        }
        d.path.clear();
        there
    }
    /// Orders the best free hands to a room. Returns who goes.
    pub fn send_crew(&mut self, zone: usize) -> Option<String> {
        let d = self.deck.as_mut()?;
        if zone >= d.zones.len() {
            return None;
        }
        let mid = d.zones[zone].hub;
        let officers = &self.life.crew.officers;
        // Engineers first, then whoever is near; people who already work somewhere else stay there if they can
        let worth = |f: &crate::deck::Folk| f.pos.distance(mid) + if f.job.is_some() { 30.0 } else { 0.0 } - if f.crew.and_then(|n| officers.get(n)).is_some_and(|p| p.role == Role::Engineer) { 12.0 } else { 0.0 };
        let i = (0..d.folk.len()).filter(|i| d.folk[*i].crew.is_some() && d.folk[*i].health > 0.25 && d.folk[*i].job != Some(zone)).min_by(|a, b| worth(&d.folk[*a]).total_cmp(&worth(&d.folk[*b])))?;
        send(d, i, zone);
        Some(d.folk[i].name.clone())
    }
    /// Everybody to where it burns.
    pub fn all_hands(&mut self) -> usize {
        let Some(d) = &mut self.deck else { return 0 };
        let mut need: Vec<(usize, f32)> = self.wounds.iter().enumerate().filter(|w| w.1.any()).map(|(i, w)| (i, w.need())).collect();
        need.sort_by(|a, b| b.1.total_cmp(&a.1));
        if need.is_empty() {
            return 0;
        }
        let mut sent = 0;
        for i in 0..d.folk.len() {
            if d.folk[i].crew.is_some() && d.folk[i].health > 0.25 {
                send(d, i, need[sent % need.len()].0);
                sent += 1;
            }
        }
        sent
    }

    /// Fires, holes and repairs, and the crew that runs between them. Works without a deck as well, but more slowly.
    pub(crate) fn tend(&mut self, dt: f32) {
        if !matches!(self.mode, Mode::Normal | Mode::Cruise) || self.wounds.is_empty() {
            return;
        }
        let rooms = rooms_of(self.me().class(), self.me().faction());
        let mend = 1.0 + self.life.bonus().repair;
        let air = self.works(Room::Air);
        let burning = self.wounds.iter().any(|w| w.any());
        if burning {
            let mut spread = None;
            for (i, w) in self.wounds.iter_mut().enumerate() {
                if w.fire > 0.0 {
                    // Without air no flame lives
                    w.fire = if w.breach > 0.3 { w.fire - 0.35 * dt } else { (w.fire + 0.022 * dt).min(1.0) }.max(0.0);
                    w.wear = (w.wear + 0.018 * w.fire * dt).min(1.0);
                    if w.fire > 0.7 && self.rng.chance(0.03 * dt) {
                        spread = Some((i + 1 + self.rng.below(2)) % rooms.len());
                    }
                }
            }
            if let Some(w) = spread.and_then(|i| self.wounds.get_mut(i)) {
                w.fire = w.fire.max(0.25);
            }
            let flames: f32 = self.wounds.iter().map(|w| w.fire).sum();
            let me = &mut self.ships[0];
            me.hull = (me.hull - me.spec().hull * 0.0012 * flames * dt).max(me.spec().hull * 0.05);
            let hold = rooms.iter().zip(&self.wounds).any(|(r, w)| *r == Room::Hold && w.breach > 0.5);
            if hold && self.rng.chance(0.06 * dt) {
                if let Some(i) = (0..self.cargo.len()).find(|i| self.cargo[*i] > 0) {
                    self.cargo[i] -= 1;
                    self.say(format!("A tonne of {} went out through the hole in the hold", crate::economy::GOODS[i].name.to_lowercase()));
                }
            }
        }
        let Some(mut d) = self.deck.take() else {
            if burning {
                // The crew works on its own while the pilot flies
                let n = (1 + self.life.crew.officers.len() + crate::deck::hands(self.me().class())) as f32;
                if let Some(w) = self.wounds.iter_mut().max_by(|a, b| a.need().total_cmp(&b.need())) {
                    fix(w, 0.02 * n.sqrt() * mend * dt);
                }
            }
            return;
        };
        if !matches!(d.site, crate::deck::Site::Own(..)) || d.zones.len() != self.wounds.len() {
            self.deck = Some(d);
            return;
        }
        let officers = &self.life.crew.officers;
        let heal = self.works(Room::Sickbay);
        for i in 0..d.folk.len() {
            let Some(n) = d.folk[i].crew else { continue };
            let zone = d.zone(d.folk[i].pos);
            if let Some(w) = zone.and_then(|z| self.wounds.get(z)) {
                d.folk[i].health -= (0.05 * w.fire + 0.07 * w.breach) * dt;
            }
            if air < 0.4 {
                d.folk[i].health -= 0.004 * dt;
            }
            let rest = zone.is_some_and(|z| d.zones[z].room == Room::Sickbay && !self.wounds[z].any());
            d.folk[i].health = (d.folk[i].health + (0.004 + if rest { 0.05 * heal } else { 0.0 }) * dt).clamp(0.05, 1.0);
            // Whoever is badly hurt goes to rest, whatever the orders say
            if d.folk[i].health < 0.25 && d.folk[i].job.is_some() {
                d.folk[i].job = None;
                let bay = d.zones.iter().position(|z| z.room == Room::Sickbay).or_else(|| d.zones.iter().position(|z| z.room == Room::Quarters)).unwrap_or(2);
                walk(&mut d, i, bay);
            }
            if !d.folk[i].path.is_empty() {
                continue;
            }
            match d.folk[i].job {
                Some(job) if zone == Some(job) => {
                    let skill = officers.get(n).map_or(if n >= HAND { 0.06 } else { 0.05 }, |p| if p.role == Role::Engineer { 0.10 + 0.012 * p.skill as f32 } else { 0.055 + 0.004 * p.skill as f32 });
                    if self.wounds[job].any() {
                        fix(&mut self.wounds[job], skill * mend * dt);
                        d.folk[i].face += (d.time * 3.0 + i as f32).sin() * dt * 1.5;
                    } else {
                        d.folk[i].job = None;
                    }
                }
                Some(job) => walk(&mut d, i, job),
                None => {
                    // Without orders they find the work themselves after a while, and otherwise keep to their posts
                    let help = |d: &Deck, z: usize| d.folk.iter().filter(|f| f.job == Some(z)).count();
                    let worst = (0..self.wounds.len()).filter(|z| self.wounds[*z].any() && help(&d, *z) < 2).max_by(|a, b| self.wounds[*a].need().total_cmp(&self.wounds[*b].need()));
                    match worst.filter(|_| d.folk[i].health > 0.4) {
                        Some(z) if self.rng.chance(dt * 0.16) => send(&mut d, i, z),
                        Some(_) => {}
                        // In the middle of a talk nobody walks away
                        None if d.folk[i].hold > 0.0 => {}
                        None if self.rng.chance(dt * if d.folk[i].seat.is_some() { 0.02 } else { 0.07 }) => {
                            if self.rng.chance(0.6) && sit_down(&mut d, i, &mut self.rng) {
                                continue;
                            }
                            let home = d.folk[i].home;
                            let to = if zone != Some(home) || self.rng.chance(0.6) { home } else { self.rng.below(d.zones.len()) };
                            walk(&mut d, i, to);
                        }
                        None => {}
                    }
                }
            }
        }
        // The pilot lends a hand where they stand
        if let Some(w) = d.zone(d.pos).filter(|_| d.vel.length() < 0.6 && d.fray.foes() == 0).and_then(|z| self.wounds.get_mut(z)) {
            fix(w, 0.09 * mend * dt);
        }
        if let Some(w) = d.zone(d.pos).and_then(|z| self.wounds.get(z)) {
            d.health -= (0.02 * w.fire + 0.03 * w.breach) * dt;
        }
        d.health = (d.health + 0.012 * dt).min(1.0);
        self.brawl(&mut d, dt);
        self.deck = Some(d);
    }

    /// The fight in the corridors.
    fn brawl(&mut self, d: &mut Deck, dt: f32) {
        if d.fray.foes() == 0 && d.fray.shots.is_empty() && d.fray.sparks.is_empty() {
            return;
        }
        let there = d.fray.foes();
        for i in 0..d.folk.len() {
            let f = &mut d.folk[i];
            if f.crew.is_none() || f.health < 0.25 {
                continue;
            }
            f.gun -= dt;
            f.armed = (there > 0).then_some(Arm::Pistol);
            let pos = f.pos;
            let near = d.fray.nearest_foe(pos, 9.0).map(|j| d.fray.fighters[j].pos).filter(|p| crate::arms::Field::clear(&*d, pos, *p));
            if let Some(p) = near.filter(|_| d.folk[i].gun <= 0.0) {
                let way = (p - pos).to_angle() + self.rng.range(-0.12, 0.12);
                (d.folk[i].gun, d.folk[i].face) = (self.rng.range(0.8, 1.6), way);
                d.fray.shoot(pos, way, Arm::Pistol, 0.6);
            }
            // Stray shots hurt the crew as well
            let hit = d.fray.shots.iter().any(|s| s.side == Side::Foe && s.pos.distance(pos) < 0.4);
            if hit {
                d.folk[i].health = (d.folk[i].health - 0.9 * dt).max(0.05);
            }
        }
        let mut r = Rng(self.rng.next());
        let harm = d.fight(self.kit.arm(), &mut r, dt);
        d.health -= harm / 100.0 * (1.0 - self.kit.armor.stops());
        // They break what they can reach
        if let Some(z) = d.fray.fighters.first().and_then(|f| d.zone(f.pos)) {
            if self.rng.chance(0.05 * dt) {
                self.wounds[z].wear = (self.wounds[z].wear + 0.2).min(1.0);
            }
        }
        if d.health <= 0.0 {
            let loss = (self.credits / 8).max(0);
            self.credits -= loss;
            d.fray = Default::default();
            d.health = 0.35;
            let bed = d.zones.iter().position(|z| matches!(z.room, Room::Sickbay | Room::Quarters)).unwrap_or(0);
            if let Some(p) = d.spot(bed) {
                (d.pos, d.vel) = (p, Vec2::ZERO);
            }
            self.notify("You were knocked out", format!("The raiders left with {} cr. The crew carried you to a bed", crate::ui::thousands(loss)));
        } else if there > 0 && d.fray.foes() == 0 {
            let pay = 220 * d.fray.downed as i64;
            d.fray.downed = 0;
            self.credits += pay;
            self.life.crew.commander.learn(6);
            d.folk.iter_mut().filter(|f| f.crew.is_some()).for_each(|f| f.armed = None);
            self.notify("The ship is yours again", format!("Bounty for the raiders: {} cr", crate::ui::thousands(pay)));
        }
    }
    /// Strikes with the weapon in hand, on deck.
    pub fn strike_out(&mut self) {
        let arm = self.kit.arm();
        let mut r = Rng(self.rng.next());
        let Some(d) = &mut self.deck else { return };
        let mut fray = std::mem::take(&mut d.fray);
        if let Some(way) = fray.attack(&**d, d.pos, d.face, arm, &mut r) {
            d.face = way;
            d.path.clear();
        }
        d.fray = fray;
    }
}

/// Fire first, then the hole, then everything that is broken.
fn fix(w: &mut Wound, k: f32) {
    if w.fire > 0.0 {
        w.fire = (w.fire - k * 2.6).max(0.0);
    } else if w.breach > 0.0 {
        w.breach = (w.breach - k * 2.0).max(0.0);
    } else {
        w.wear = (w.wear - k).max(0.0);
    }
}
fn send(d: &mut Deck, i: usize, zone: usize) {
    d.folk[i].job = Some(zone);
    walk(d, i, zone);
}
fn walk(d: &mut Deck, i: usize, zone: usize) {
    if let Some(p) = d.spot(zone) {
        d.send(i, p, zone);
    }
}
/// Off duty: a seat at the table, a bunk, or the machines of the room.
fn sit_down(d: &mut Deck, i: usize, r: &mut Rng) -> bool {
    let list: Vec<usize> = (0..d.seats.len()).filter(|s| d.folk[i].seat != Some(*s) && d.seat_free(*s)).collect();
    if list.is_empty() {
        return false;
    }
    let seat = r.pick(&list);
    d.sit(i, seat);
    true
}

/// How far from a star the ship stops: near enough for the scoops, far enough for the radiators.
pub fn star_berth(b: &Body) -> f64 {
    match b.kind {
        Kind::Star(c) if c.is_compact() => low_orbit(b),
        Kind::Star(Class::O | Class::WolfRayet) => b.radius * 3.35,
        _ => b.radius * 2.9,
    }
}

fn path(a: DVec2, b: DVec2, bow: f64, f: f64) -> DVec2 {
    a.lerp(b, f) + (b - a).perp().normalize_or(DVec2::Y) * bow * 4.0 * f * (1.0 - f)
}
