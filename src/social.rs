//! The life on a deck: who sits, works, walks and talks, and with whom. Rumours are made from what really happens in the
//! galaxy. Rules only; the words are in `talk.rs` and the bubbles are drawn in `hud.rs`.

use crate::arms::Arm;
use crate::deck::{Deck, Folk, Pose, Room, Site, Use};
use crate::economy::{self, GOODS};
use crate::game::Game;
use crate::contacts::{trusts, Deed};
use crate::kinds::Faction;
use crate::mind::{Fret, Mind, Temper};
use crate::people::Role;
use crate::rng::{derive, Rng};
use crate::talk::{self, Scene, SCENES};
use macroquad::math::Vec2;
use std::collections::VecDeque;

/// People further away than this come back somewhere near the pilot, out of sight.
const FAR: f32 = 75.0;
/// How close somebody must be for a talk.
pub const NEAR: f32 = 1.9;

/// Words over the head of somebody: number of the person, text, age and length in seconds.
#[derive(Clone, Debug)]
pub struct Bubble { pub who: usize, pub text: String, pub age: f32, pub life: f32 }

/// Several people in one conversation; every line knows its speaker by the place in `cast`.
#[derive(Clone, Debug)]
struct Chat { cast: Vec<usize>, lines: VecDeque<(usize, String)>, wait: f32, late: f32, scene: Option<usize>, fallen: Option<usize>,
    /// The play is over and somebody still needs help, for so many seconds.
    help: f32 }

/// The pilot talks to somebody.
#[derive(Clone, Debug)]
pub struct Meeting { pub who: usize, pub name: String, pub words: String, pub person: crate::people::Person,
    /// The words on the button if they need help.
    pub help: Option<&'static str>,
    /// How often they held the pilot back, and whether they already gave their address or refused it.
    pub more: usize, pub given: Option<bool> }

/// What the pilot can ask.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ask { Rumour, About, Address, Help, Bye }

#[derive(Clone, Debug, Default)]
pub struct Social {
    pub bubbles: Vec<Bubble>,
    chats: Vec<Chat>,
    pub meeting: Option<Meeting>,
    /// Things worth telling, made by `rumours`; the first ones are true.
    pub rumours: Vec<String>,
    /// Names for the braces in the words: station, star, world, ship, pilot.
    pub names: [String; 5],
    /// The district where the people are.
    part: u8,
    think: f32, quiet: f32, pub(crate) next_scene: f32, told: usize, used: Vec<u64>,
    /// Credits that the pilot earned with a kindness; `Game` collects them.
    pub thanks: i64,
    /// What happened between people and the pilot; `Game` collects that, too.
    pub deeds: Vec<Deed>,
    /// Whom the pilot knows: seed, bond and whether they gave their address.
    pub known: Vec<(u64, i32, bool)>,
}

impl Social {
    pub(crate) fn fill(&self, s: &str) -> String {
        if !s.contains('{') {
            return s.to_string();
        }
        ["{station}", "{star}", "{world}", "{ship}", "{pilot}"].iter().zip(&self.names).fold(s.to_string(), |t, (k, n)| t.replace(k, if n.is_empty() { "this place" } else { n }))
    }
    /// Whether somebody takes part in a conversation or a scene.
    pub fn busy(&self, who: usize) -> bool {
        self.chats.iter().any(|c| c.cast.contains(&who)) || self.meeting.as_ref().is_some_and(|m| m.who == who)
    }
    pub fn bond(&self, seed: u64) -> Option<i32> {
        self.known.iter().find(|k| k.0 == seed).map(|k| k.1)
    }
    /// Who waits for help right now.
    pub fn need(&self) -> Option<usize> {
        self.chats.iter().find(|c| c.help > 0.0).map(|c| c.cast[0])
    }
    pub(crate) fn say(&mut self, who: usize, text: String) -> f32 {
        let life = 1.7 + text.len() as f32 * 0.055;
        self.bubbles.retain(|b| b.who != who);
        self.bubbles.push(Bubble { who, text, age: 0.0, life });
        life
    }
    /// What somebody answers to a question, in their own way of speaking.
    pub(crate) fn reply(&mut self, what: Ask, who: &crate::people::Person, mind: &Option<Mind>, own: bool, r: &mut Rng) {
        let Some(m) = self.meeting.clone() else { return };
        let mut given = None;
        let mut words: String = match what {
            Ask::Address => {
                let bond = self.bond(m.person.seed);
                if own {
                    "You know where to find me, Commander. Two decks down.".into()
                } else if self.known.iter().any(|k| k.0 == m.person.seed && k.2) || m.given == Some(true) {
                    "You have my address already. Use it!".into()
                } else if m.given == Some(false) {
                    r.pick(&["I said no.", "Still no.", "Ask me again another day."]).into()
                } else if mind.as_ref().is_some_and(|k| trusts(k, bond.unwrap_or(0), r)) {
                    given = Some(true);
                    let who = who.clone();
                    let mail = crate::contacts::address(&who, &self.names[1]);
                    self.deeds.push(Deed::Address(who));
                    format!("{mail} {}", r.pick(&["is mine. Write to me!", "- but not before noon.", "reaches me anywhere.", "- I answer when I am online."]))
                } else {
                    given = Some(false);
                    r.pick(&["We have only just met. Perhaps next time.", "I do not give that to everybody.", "No. Buy me a coffee first."]).into()
                }
            }
            Ask::Rumour => {
                let n = self.told;
                self.told += 1;
                let list = &self.rumours;
                // Two in three have something to do with the galaxy out there
                if !list.is_empty() && n % 3 != 2 { list[(n - n / 3) % list.len()].clone() } else { self.fresh(r, talk::LEGENDS).to_string() }
            }
            Ask::About if own => {
                let t = m.person.traits.map(|t| t.text());
                format!("They call me {}. People say that I {}.", m.person.call, t[r.below(2)])
            }
            Ask::About if mind.is_some_and(|k| k.temper != Temper::Machine) && r.chance(0.4) => {
                let k: Mind = mind.expect("checked");
                r.pick(&["People say that I am a bit {t}. They are right. I love {l}, and I cannot stand {h}.", "I love {l}. If you want to see me angry, try {h}.", "Me? I live for {l}. And without {h}, please."]).replace("{t}", &k.temper.name().to_lowercase()).replace("{l}", k.loves).replace("{h}", k.hates).replace("a bit talks too much", "a bit talkative").replace("a bit dreamer", "a bit of a dreamer").replace("a bit joker", "a bit of a joker").replace("a bit worrier", "a bit of a worrier").replace("a bit show-off", "a bit of a show-off")
            }
            Ask::About => {
                let line = self.fresh(r, talk::ABOUT);
                self.fill(line).replace("{home}", &m.person.home)
            }
            Ask::Help | Ask::Bye => return,
        };
        if let Some(k) = mind.as_ref().filter(|_| what != Ask::Address) { words = k.voice(&words) }
        if let Some(m) = &mut self.meeting {
            m.words = words;
            m.given = given.or(m.given);
            m.help = None;
        }
    }
    /// The pilot says goodbye. `false` if they have one more thing to say; some people are not so easy to leave.
    pub(crate) fn part(&mut self, mind: &Option<Mind>, r: &mut Rng) -> bool {
        let Some(m) = &mut self.meeting else { return true };
        if let Some(more) = mind.as_ref().and_then(|k| k.one_more(m.more, r)) {
            m.words = more.into();
            m.more += 1;
            return false;
        }
        let who = m.who;
        let line = match mind { Some(k) if r.chance(0.75) => k.parts(r), _ => r.pick(talk::BYES) };
        self.meeting = None;
        self.say(who, line.into());
        true
    }
    /// A line that was not heard lately.
    pub(crate) fn fresh<'a>(&mut self, r: &mut Rng, list: &[&'a str]) -> &'a str {
        let mut pick = r.pick(list);
        for _ in 0..8 {
            if !self.used.contains(&key(pick)) {
                break;
            }
            pick = r.pick(list);
        }
        self.used.push(key(pick));
        if self.used.len() > 60 {
            self.used.remove(0);
        }
        pick
    }
}
fn key(s: &str) -> u64 {
    s.bytes().fold(7, |a, b| derive(a, b as u64))
}

/// Somebody new: from the place, or from anywhere.
fn stranger(d: &mut Deck, pos: Vec2, zone: usize) -> Folk {
    let faction = if d.rng.chance(d.mix) { d.faction } else { Faction::ALL[d.rng.below(3)] };
    let role = d.rng.pick(&[Role::Settler, Role::Settler, Role::Trader, Role::Engineer, Role::Pilot, Role::Scientist, Role::Quartermaster, Role::Medic, Role::Broker]);
    let (look, face, wait, seed) = (1 + d.rng.below(3) as u8, d.rng.angle(), d.rng.range(0.0, 7.0), d.rng.next());
    Folk { face, wait, seed, role, ..Folk::new(faction, look, pos, zone) }
}
fn civil(f: &Folk) -> bool {
    !f.post && f.crew.is_none()
}
/// Rooms not far from the pilot, streets twice as likely as others.
fn around(d: &Deck, far: f32) -> Vec<usize> {
    let mut v = vec![];
    for (i, z) in d.zones.iter().enumerate().filter(|z| z.1.room != Room::Line) {
        let a = z.area;
        let p = d.pos.clamp(a.point(), a.point() + a.size());
        if p.distance(d.pos) < far {
            v.push(i);
            if z.room.open() { v.push(i); }
        }
    }
    v
}
/// The first people, some of them already seated.
pub fn fill(d: &mut Deck) {
    for n in 0..d.crowd {
        let i = d.folk.len();
        let f = stranger(d, d.pos, 0);
        d.folk.push(f);
        if !settle(d, i, if n < 6 { 4.0 } else { 9.0 }, 60.0) {
            d.folk.pop();
        }
    }
    d.social.next_scene = d.rng.range(9.0, 24.0);
}
/// Puts somebody at a new place between two distances from the pilot: on a seat, at a machine or on their feet.
fn settle(d: &mut Deck, i: usize, near: f32, far: f32) -> bool {
    let good = |d: &Deck, p: Vec2| { let r = p.distance(d.pos); r > near && r < far };
    if d.rng.chance(0.5) {
        let list: Vec<usize> = (0..d.seats.len()).filter(|s| good(d, d.seats[*s].pos) && d.seats[*s].pose != Pose::Lie && d.seat_free(*s)).collect();
        if !list.is_empty() {
            let s = d.rng.pick(&list);
            let (seat, wait) = (d.seats[s], d.rng.range(6.0, 40.0));
            let f = &mut d.folk[i];
            (f.pos, f.face, f.pose, f.seat, f.wait, f.room) = (seat.pos, seat.face, seat.pose, Some(s), wait, seat.zone);
            return true;
        }
    }
    let zones = around(d, far);
    for _ in 0..10 {
        if zones.is_empty() {
            return false;
        }
        let z = d.rng.pick(&zones);
        if let Some(p) = d.somewhere(z, d.pos).filter(|p| good(d, *p)) {
            let f = &mut d.folk[i];
            (f.pos, f.room, f.seat, f.pose) = (p, z, None, Pose::Stand);
            return true;
        }
    }
    false
}

/// Everybody decides what to do next, conversations go on, new ones begin.
pub fn step(d: &mut Deck, dt: f32) {
    let mut s = std::mem::take(&mut d.social);
    for b in &mut s.bubbles { b.age += dt }
    s.bubbles.retain(|b| b.age < b.life);
    if d.fray.foes() > 0 {
        // Nobody chats in a fight
        s.chats.clear();
        s.bubbles.clear();
        s.meeting = None;
        d.social = s;
        return;
    }
    if let Some(m) = &s.meeting {
        let f = &mut d.folk[m.who];
        f.hold = 0.5;
        if f.seat.is_none() && f.pose != Pose::Lie {
            let turn = crate::ship::wrap((d.pos - f.pos).to_angle() - f.face);
            f.face += turn * (1.0 - (-dt * 7.0).exp());
        }
        if f.pos.distance(d.pos) > NEAR + 1.2 || f.job.is_some() {
            s.meeting = None;
        }
    }
    talk_on(d, &mut s, dt);
    fret(d, &mut s, dt);
    ahead(d, &mut s);
    s.think -= dt;
    s.quiet -= dt;
    if s.think <= 0.0 {
        s.think = 0.35;
        let own = matches!(d.site, Site::Own(..));
        if d.pace < 12.0 || d.vel.length() < 12.0 {
            for i in 0..d.folk.len() {
                if civil(&d.folk[i]) && !s.busy(i) { decide(d, i) }
            }
            greet(d, &mut s, own);
            begin(d, &mut s, own);
        }
        s.next_scene -= 0.35;
        if s.next_scene <= 0.0 && !own {
            s.next_scene = if stage(d, &mut s) { d.rng.range(35.0, 80.0) } else { 6.0 };
        }
    }
    d.social = s;
}

/// The next district fills with people while the pilot is still on the tram, too far away to see them come.
fn ahead(d: &mut Deck, s: &mut Social) {
    if !d.swift(d.pos) {
        return;
    }
    let near = |z: &crate::deck::Zone| z.room != Room::Line && { let a = z.area; let r = d.pos.clamp(a.point(), a.point() + a.size()).distance(d.pos); r > 40.0 && r < 170.0 };
    let Some(part) = d.zones.iter().find(|z| z.part != s.part && near(z)).map(|z| z.part) else { return };
    let going = d.path.last().copied().or_else(|| (d.vel.length() > 1.0).then(|| d.pos + d.vel.normalize_or_zero() * 200.0));
    let toward = going.is_some_and(|to| d.zones.iter().filter(|z| z.part == part && z.room != Room::Line).any(|z| z.area.center().distance(to) < z.area.center().distance(d.pos)));
    if !toward {
        return;
    }
    s.part = part;
    for i in 0..d.folk.len() {
        if civil(&d.folk[i]) && !s.busy(i) && d.folk[i].pos.distance(d.pos) > 40.0 {
            let kept = d.folk[i].clone();
            d.folk[i] = stranger(d, kept.pos, kept.room);
            if !settle(d, i, 40.0, 200.0) { d.folk[i] = kept }
        }
    }
}

fn decide(d: &mut Deck, i: usize) {
    if d.folk[i].pos.distance(d.pos) > FAR {
        let kept = d.folk[i].clone();
        d.folk[i] = stranger(d, kept.pos, kept.room);
        if !settle(d, i, 18.0, 48.0) {
            d.folk[i] = kept;
        }
        return;
    }
    if !d.folk[i].idle() {
        return;
    }
    d.folk[i].wait -= 0.35;
    if d.folk[i].wait > 0.0 {
        return;
    }
    let (pos, what) = (d.folk[i].pos, d.rng.unit());
    if what < 0.42 {
        let list: Vec<usize> = (0..d.seats.len()).filter(|s| { let q = &d.seats[*s]; q.pos.distance(pos) < 34.0 && q.pos.distance(d.pos) < 60.0 && d.folk[i].seat != Some(*s) && (q.pose != Pose::Lie || d.zones[q.zone].room == Room::Homes) && d.seat_free(*s) }).collect();
        if !list.is_empty() {
            let seat = d.rng.pick(&list);
            d.sit(i, seat);
            d.folk[i].wait = d.rng.range(12.0, 50.0);
            return;
        }
    }
    let zones = around(d, 55.0);
    if zones.is_empty() {
        return;
    }
    let z = d.rng.pick(&zones);
    if let Some(p) = d.somewhere(z, d.pos) {
        d.send(i, p, z);
        d.folk[i].wait = d.rng.range(2.0, 11.0);
    }
}

/// Who is held up by the pilot says so, each in their own way, and in the end they lose their temper.
fn fret(d: &mut Deck, s: &mut Social, dt: f32) {
    let own = matches!(d.site, Site::Own(..));
    for i in 0..d.folk.len() {
        let f = &mut d.folk[i];
        if f.vexed <= 0.0 { continue }
        f.vexed -= dt * 0.35;
        if f.vexed <= 0.0 {
            (f.vexed, f.fret) = (0.0, 0);
            continue;
        }
        if f.job.is_some() || s.busy(i) || f.pos.distance(d.pos) > 2.2 { continue }
        let mind = f.mind();
        let Some(how) = mind.fret(f.vexed) else { continue };
        let step = how as u8 + 1;
        if step <= f.fret || own && step > 1 { continue }
        f.fret = step;
        let away = (d.pos - f.pos).normalize_or(Vec2::X);
        f.face = away.to_angle();
        f.greeted = 0.0;
        let who = f.who();
        let mut r = Rng(d.rng.next());
        if own {
            s.say(i, r.pick(&["May I, Commander?", "Behind you, Commander.", "Excuse me, Commander. Hot soup."]).into());
            continue;
        }
        let line = mind.blocked(how, &mut r);
        s.say(i, line.into());
        s.quiet = s.quiet.max(3.0);
        if how == Fret::Annoyed && mind.temper != Temper::Machine { s.deeds.push(Deed::Upset(who.clone(), 2)) }
        if how == Fret::Angry {
            s.deeds.push(Deed::Upset(who, 9));
            // The hot-headed do not go around the pilot
            let push = d.pos + away * 0.7;
            if mind.temper == Temper::HotHead && d.free(push) && d.walkable(d.pos, push) { d.pos = push }
            if let Some(b) = near_witness(d, s, i) {
                let line = r.pick(&["Easy, easy. It is only a door.", "Come on, let them pass, pilot.", "Every day the same theatre.", "Uh-oh."]);
                s.say(b, line.into());
            }
        }
    }
}
/// Somebody else who sees it.
fn near_witness(d: &Deck, s: &Social, who: usize) -> Option<usize> {
    (0..d.folk.len()).find(|b| *b != who && d.folk[*b].pos.distance(d.pos) < 6.0 && d.folk[*b].pose != Pose::Lie && !s.busy(*b) && s.bubbles.iter().all(|x| x.who != *b))
}

fn greet(d: &mut Deck, s: &mut Social, own: bool) {
    if s.quiet > 0.0 || s.meeting.is_some() {
        return;
    }
    let near = (0..d.folk.len()).filter(|i| { let f = &d.folk[*i]; f.greeted > 70.0 && f.job.is_none() && f.pose != Pose::Lie && f.pos.distance(d.pos) < 2.7 && !s.busy(*i) }).min_by(|a, b| d.folk[*a].pos.distance(d.pos).total_cmp(&d.folk[*b].pos.distance(d.pos)));
    let Some(i) = near else { return };
    d.folk[i].greeted = 0.0;
    s.quiet = d.rng.range(4.0, 9.0);
    let mind = d.folk[i].mind();
    let bond = s.bond(d.folk[i].seed);
    // The shy look at the floor, the talkative greet everybody
    if !own && bond.is_none() && !d.rng.chance(0.25 + mind.chatter * 0.75) || own && d.rng.chance(0.3) {
        return;
    }
    let mut r = Rng(d.rng.next());
    let text = match mind.greets(bond, &mut r).filter(|_| !own && (bond.is_some() || r.chance(0.6))) {
        Some(t) => t.to_string(),
        None => { let line = s.fresh(&mut r, if own { talk::CREW_GREETS } else { talk::GREETS[d.folk[i].faction as usize] }); s.fill(line) }
    };
    s.say(i, text);
    let f = &mut d.folk[i];
    if f.path.is_empty() && f.seat.is_none() {
        f.face = (d.pos - f.pos).to_angle();
        f.hold = 1.5;
    }
}

/// Two people who have time begin to talk.
fn begin(d: &mut Deck, s: &mut Social, own: bool) {
    if s.chats.len() >= 3 || !d.rng.chance(0.30) {
        return;
    }
    let free = |d: &Deck, s: &Social, i: usize| { let f = &d.folk[i]; f.idle() && f.pose != Pose::Lie && f.pos.distance(d.pos) < 17.0 && !s.busy(i) && (f.post || f.seat.is_some() || !d.doorway(f.pos)) };
    let list: Vec<usize> = (0..d.folk.len()).filter(|i| free(d, s, *i)).collect();
    if list.is_empty() {
        return;
    }
    let a = d.rng.pick(&list);
    let mut r = Rng(d.rng.next());
    // A customer goes to somebody behind a counter
    if !own && civil(&d.folk[a]) && r.chance(0.4) {
        let desk = d.desks.iter().filter(|k| k.person.is_some() && k.spot.distance(d.folk[a].pos) < 14.0 && k.spot.distance(d.pos) > 1.6).min_by(|p, q| p.spot.distance(d.folk[a].pos).total_cmp(&q.spot.distance(d.folk[a].pos))).map(|k| (k.what, k.pos, k.spot));
        if let Some((Use::Page(page), at, spot)) = desk {
            if let Some(b) = (0..d.folk.len()).find(|b| d.folk[*b].post && d.folk[*b].pos.distance(at) < 0.4 && !s.busy(*b)) {
                if d.folk.iter().all(|f| f.pos.distance(spot) > 0.9) {
                    let line = s.fresh(&mut r, talk::COUNTER[page.min(7)]);
                    let zone = d.zone(spot).unwrap_or(0);
                    d.send(a, spot, zone);
                    open(s, vec![a, b], line);
                    return;
                }
            }
        }
    }
    let near = list.iter().copied().filter(|b| *b != a && !(d.folk[a].post && d.folk[*b].post && d.folk[a].pos.distance(d.folk[*b].pos) > 5.0)).map(|b| (b, d.folk[b].pos.distance(d.folk[a].pos))).filter(|b| b.1 < 11.0).min_by(|a, b| a.1.total_cmp(&b.1));
    let Some((b, far)) = near else { return };
    // Whoever is not at a post and does not sit goes to the other
    let fixed = |d: &Deck, i: usize| d.folk[i].post || d.folk[i].seat.is_some();
    if far > 2.6 {
        let (go, stay) = if fixed(d, a) { (b, a) } else { (a, b) };
        if d.folk[go].post {
            return;
        }
        let Some(p) = beside(d, stay, go) else { return };
        let zone = d.zone(p).unwrap_or(0);
        d.send(go, p, zone);
    }
    let room = d.zone(d.folk[b].pos).map_or("", |z| d.zones[z].room.name());
    let place = talk::PLACES.iter().find(|p| p.0 == room).map(|p| p.1);
    let (fa, fb) = (d.folk[a].faction, d.folk[b].faction);
    let list = match place {
        Some(l) if r.chance(0.45) => l,
        _ if own => talk::CREW,
        _ if fa == Faction::Synthetic && fb == Faction::Synthetic && r.chance(0.7) => talk::SYNTHETIC,
        _ if fa == Faction::Augmented && fb == Faction::Augmented && r.chance(0.6) => talk::AUGMENTED,
        _ => talk::SMALL,
    };
    // Now and then they pass on a rumour, and the pilot can listen
    if !own && !s.rumours.is_empty() && r.chance(0.22) {
        let text = s.rumours[r.below(s.rumours.len())].clone();
        let open_with = r.pick(&["Have you heard?", "Listen to this.", "Did you see the news?", "Between you and me..."]);
        let reply = r.pick(&["No! Really?", "Who told you that?", "I knew it.", "That explains a lot.", "I will believe it when I see it."]);
        s.chats.push(Chat { cast: vec![a, b], lines: VecDeque::from([(0, open_with.to_string()), (0, text), (1, reply.to_string())]), wait: 0.4, late: 14.0, scene: None, fallen: None, help: 0.0 });
        return;
    }
    let line = s.fresh(&mut r, list);
    open(s, vec![a, b], line);
}
fn open(s: &mut Social, cast: Vec<usize>, line: &str) {
    let lines = line.split('|').enumerate().map(|(i, t)| (i % 2, s.fill(t))).collect();
    s.chats.push(Chat { cast, lines, wait: 0.4, late: 14.0, scene: None, fallen: None, help: 0.0 });
}
/// A free place at arm's length from somebody.
fn beside(d: &Deck, who: usize, go: usize) -> Option<Vec2> {
    let c = d.folk[who].seat.map_or(d.folk[who].pos, |s| d.seats[s].way);
    let first = (d.folk[go].pos - c).to_angle();
    [1.25, 1.5, 1.0].iter().flat_map(|r| (0..8).map(move |k| c + Vec2::from_angle(first + [0.0, 0.7, -0.7, 1.4, -1.4, 2.2, -2.2, 3.1][k]) * *r)).find(|p| d.free(*p) && !d.doorway(*p) && d.folk.iter().enumerate().all(|(i, f)| i == go || f.pos.distance(*p) > 0.75) && d.pos.distance(*p) > 0.9)
}

fn talk_on(d: &mut Deck, s: &mut Social, dt: f32) {
    let mut chats = std::mem::take(&mut s.chats);
    chats.retain_mut(|c| {
        if c.cast.iter().any(|i| d.folk[*i].job.is_some()) || c.cast.iter().any(|i| d.folk[*i].pos.distance(d.pos) > 40.0) {
            leave(d, c);
            return false;
        }
        let ready = c.cast.iter().all(|i| d.folk[*i].path.is_empty());
        for i in &c.cast { d.folk[*i].hold = 0.6 }
        if !ready {
            c.late -= dt;
            if c.late < 0.0 { leave(d, c); }
            return c.late >= 0.0;
        }
        let mid = c.cast.iter().map(|i| d.folk[*i].pos).sum::<Vec2>() / c.cast.len() as f32;
        let speaker = s.bubbles.iter().rev().find(|b| c.cast.contains(&b.who)).map(|b| b.who);
        for (n, i) in c.cast.iter().copied().enumerate() {
            let f = &mut d.folk[i];
            if c.fallen == Some(n) {
                f.pose = Pose::Lie;
            } else if f.seat.is_none() {
                let to = match speaker { Some(k) if k != i => d.folk[k].pos, _ => mid };
                let f = &mut d.folk[i];
                f.pose = if speaker == Some(i) { Pose::Talk } else { Pose::Stand };
                let way = to - f.pos;
                if way.length() > 0.1 {
                    f.face += crate::ship::wrap(way.to_angle() - f.face) * (1.0 - (-dt * 7.0).exp());
                }
            }
        }
        c.wait -= dt;
        if c.wait > 0.0 {
            return true;
        }
        if let Some((n, t)) = c.lines.pop_front() {
            let who = c.cast[n.min(c.cast.len() - 1)];
            c.wait = s.say(who, t) * 0.82;
            if c.lines.is_empty() && c.scene.is_some_and(|k| SCENES[k].help.is_some()) {
                c.help = 30.0;
            }
            return true;
        }
        c.help -= dt;
        if c.help > 0.0 {
            return true;
        }
        leave(d, c);
        false
    });
    chats.append(&mut s.chats);
    s.chats = chats;
}
/// Everybody goes on with their day.
fn leave(d: &mut Deck, c: &Chat) {
    for (n, i) in c.cast.iter().copied().enumerate() {
        let wait = d.rng.range(0.5, 5.0);
        let f = &mut d.folk[i];
        (f.hold, f.wait) = (0.0, wait);
        if f.seat.is_none() { f.pose = Pose::Stand }
        if c.scene.is_some_and(|k| SCENES[k].guard == Some(n)) && !f.post { f.armed = None }
    }
}

/// Something happens in public: a few people come together near the pilot.
fn stage(d: &mut Deck, s: &mut Social) -> bool {
    if s.chats.iter().any(|c| c.scene.is_some()) || s.meeting.is_some() || d.at_hand().is_some() {
        return false;
    }
    let mut r = Rng(d.rng.next());
    let list: Vec<usize> = (0..SCENES.len()).filter(|i| !s.used.contains(&(*i as u64))).collect();
    let k = if list.is_empty() { r.below(SCENES.len()) } else { r.pick(&list) };
    let play: &Scene = &SCENES[k];
    let mut cast: Vec<usize> = (0..d.folk.len()).filter(|i| civil(&d.folk[*i]) && d.folk[*i].hold <= 0.0 && !s.busy(*i) && d.folk[*i].pos.distance(d.pos) < 30.0).collect();
    cast.sort_by(|a, b| d.folk[*a].pos.distance(d.pos).total_cmp(&d.folk[*b].pos.distance(d.pos)));
    if cast.len() < play.cast {
        return false;
    }
    cast.truncate(play.cast);
    // A free spot in view of the pilot, with room for everybody
    let spot = (0..24).map(|_| d.pos + Vec2::from_angle(r.angle()) * r.range(3.6, 6.5)).find(|p| (0..6).all(|k| d.free(*p + Vec2::from_angle(k as f32 * 1.047) * 1.2)) && d.desks.iter().all(|k| k.spot.distance(*p) > 2.5) && !d.doorway(*p) && d.walkable(d.pos, *p));
    let Some(spot) = spot else { return false };
    let zone = d.zone(spot).unwrap_or(0);
    let turn = r.angle();
    for (n, i) in cast.iter().copied().enumerate() {
        let p = spot + Vec2::from_angle(turn + n as f32 * std::f32::consts::TAU / play.cast as f32) * if play.cast == 2 { 0.62 } else { 0.9 };
        d.send(i, p, zone);
        if play.guard == Some(n) {
            (d.folk[i].armed, d.folk[i].role) = (Some(Arm::Pistol), Role::Security);
        }
    }
    s.used.push(k as u64);
    let lines = play.lines.iter().map(|(n, t)| (*n, s.fill(t))).collect();
    s.chats.push(Chat { cast, lines, wait: 0.5, late: 25.0, scene: Some(k), fallen: play.fallen, help: 0.0 });
    true
}

impl Deck {
    /// Whom the pilot could talk to: the nearest one, when no desk is at hand.
    pub fn neighbour(&self) -> Option<usize> {
        if self.at_hand().is_some() || self.fray.foes() > 0 {
            return None;
        }
        (0..self.folk.len()).filter(|i| self.folk[*i].pos.distance(self.pos) < NEAR && self.folk[*i].job.is_none()).min_by(|a, b| self.folk[*a].pos.distance(self.pos).total_cmp(&self.folk[*b].pos.distance(self.pos)))
    }
    /// The words on the button if that person is in a scene that waits for help.
    fn plea(&self, who: usize) -> Option<(usize, usize)> {
        self.social.chats.iter().position(|c| c.help > 0.0 && c.cast.contains(&who)).and_then(|n| Some((n, self.social.chats[n].scene?)))
    }
    /// The pilot speaks to somebody.
    pub fn address(&mut self, who: usize) {
        let mut r = Rng(self.rng.next());
        let own = matches!(self.site, Site::Own(..));
        let plea = self.plea(who);
        let f = &self.folk[who];
        let mut person = f.who();
        if !f.name.is_empty() { person.name.clone_from(&f.name) }
        let name = if f.name.is_empty() || f.role != Role::Settler && f.crew.is_some_and(|n| n < crate::deck::HAND) { person.title() } else { f.name.clone() };
        let faction = f.faction as usize;
        let (mind, bond) = (f.mind(), self.social.bond(f.seed));
        let line = match mind.greets(bond, &mut r).filter(|_| !own && (bond.is_some() || r.chance(0.8))) {
            Some(t) => t,
            None => self.social.fresh(&mut r, if own { talk::CREW_GREETS } else { talk::GREETS[faction] }),
        };
        if !own && plea.is_none() { self.social.deeds.push(Deed::Met(f.who())) }
        let words = match plea { Some((n, _)) => self.social.chats[n].cast.iter().find_map(|i| self.social.bubbles.iter().find(|b| b.who == *i)).map_or("Can you help us?".into(), |b| b.text.clone()), None => self.social.fill(line) };
        if plea.is_none() {
            // They stop what they do
            if self.folk[who].seat.is_none() || !self.folk[who].path.is_empty() {
                self.rise(who);
                self.folk[who].path.clear();
            }
            self.social.chats.retain(|c| !c.cast.contains(&who));
        }
        self.folk[who].greeted = 0.0;
        self.path.clear();
        self.social.bubbles.retain(|b| b.who != who);
        self.social.meeting = Some(Meeting { who, name, words, person, help: plea.and_then(|(_, k)| SCENES[k].help).map(|h| h.0), more: 0, given: None });
    }
    pub fn ask(&mut self, what: Ask) {
        let Some(m) = self.social.meeting.clone() else { return };
        let mut r = Rng(self.rng.next());
        let own = matches!(self.site, Site::Own(..));
        // Everybody has their own way of speaking, except the crew on duty
        let Some(f) = self.folk.get(m.who) else { return };
        let (who, mind) = (f.who(), (!own).then(|| f.mind()));
        if what == Ask::Bye {
            if self.social.part(&mind, &mut r) {
                self.folk[m.who].wait = 1.5;
                self.folk[m.who].hold = 1.0;
            }
            return;
        }
        if what != Ask::Help {
            return self.social.reply(what, &who, &mind, own, &mut r);
        }
        let words: String = match self.plea(m.who) {
            Some((n, k)) => {
                let c = self.social.chats.remove(n);
                leave(self, &c);
                for (n, i) in c.cast.iter().enumerate() {
                    if c.fallen == Some(n) { self.folk[*i].pose = Pose::Stand }
                }
                let (_, thanks, pay) = SCENES[k].help.unwrap_or(("", "Thank you.", 0));
                self.social.thanks += pay;
                if !own { self.social.deeds.push(Deed::Helped(self.folk[m.who].who())) }
                if pay > 0 { format!("{thanks} (+{pay} cr)") } else { thanks.into() }
            }
            None => "It is over already. Thank you, though.".into(),
        };
        if let Some(m) = &mut self.social.meeting {
            (m.words, m.help) = (words, None);
        }
    }
    /// How many people sit, work, lie or talk. For tests.
    pub fn busy_people(&self) -> [usize; 4] {
        [Pose::Sit, Pose::Work, Pose::Lie, Pose::Talk].map(|p| self.folk.iter().filter(|f| f.pose == p).count())
    }
}

/// What people have heard: prices, ships on their way, dangerous stars and strange ones. All of it is true in this galaxy.
pub fn rumours(g: &Game) -> Vec<String> {
    let mut r = Rng(derive(g.pilot ^ g.here as u64, (g.time / 600.0) as u64));
    let here = &g.galaxy.stars[g.here];
    let mut v = vec![];
    let mut near: Vec<usize> = g.galaxy.around(g.here, 45.0).filter(|i| *i != g.here).collect();
    near.sort_by(|a, b| g.galaxy.distance(g.here, *a).total_cmp(&g.galaxy.distance(g.here, *b)));
    if let Some((good, units, profit, to)) = g.best_run() {
        let _ = units;
        if let Some(b) = g.sys.bodies.get(to).filter(|_| profit > 0) {
            v.push(format!("Traders carry {} from here to {}. They come back with a smile.", GOODS[good].name.to_lowercase(), b.name));
        }
    }
    for i in std::iter::once(g.here).chain(near.iter().copied().filter(|i| g.galaxy.stars[*i].stations > 0).take(14)) {
        let s = &g.galaxy.stars[i];
        v.extend(economy::news(&s.name, s.seed, g.time).into_iter().take(1));
    }
    for c in &g.galaxy.carriers {
        let next = c.stop(g.epoch + 1);
        if c.stop(g.epoch) == g.here {
            v.push(format!("The {} is in the system. Next stop: {}.", c.name, g.galaxy.stars[next].name));
        } else if next == g.here {
            v.push(format!("The {} comes here next. The whole dock is already sweeping.", c.name));
        }
    }
    let pick = |r: &mut Rng, list: Vec<usize>| (!list.is_empty()).then(|| r.pick(&list));
    if let Some(i) = pick(&mut r, near.iter().copied().filter(|i| g.galaxy.stars[*i].danger >= 2).take(6).collect()) {
        let s = &g.galaxy.stars[i];
        v.push(format!("Stay away from {}, {:.0} light years from here. Pirates everywhere, my cousin says.", s.name, g.galaxy.distance(g.here, i)));
    }
    if let Some(i) = pick(&mut r, near.iter().copied().filter(|i| g.galaxy.stars[*i].danger == 0 && g.galaxy.stars[*i].stations > 0).take(8).collect()) {
        v.push(format!("If you want a quiet run, fly to {}. Nothing ever happens there.", g.galaxy.stars[i].name));
    }
    let stars = &g.galaxy.stars;
    if let Some(i) = pick(&mut r, (0..stars.len()).filter(|i| stars[*i].quark > 0).collect()) {
        v.push(format!("A scientist told me that {} may not be a neutron star at all. Quarks, all the way down. Somebody should look.", stars[i].name));
    }
    if let Some(i) = pick(&mut r, (0..stars.len()).filter(|i| stars[*i].class.is_hole() && *i != g.here).collect()) {
        v.push(format!("Have you seen {}? It is a black hole, {:.0} light years from Sol. The light bends around it like water.", stars[i].name, stars[i].ly));
    }
    let worlds: Vec<usize> = (0..g.sys.bodies.len()).filter(|i| g.sys.bodies[*i].world().is_some()).collect();
    if let Some(i) = pick(&mut r, worlds) {
        let b = &g.sys.bodies[i];
        v.push(if b.has_ground() { format!("You can land on {}. Take enough air with you.", b.name) } else { format!("{} looks best from this side of {}. Ask anybody.", b.name, here.name) });
    }
    // The order changes with the time, so that nobody hears the same first
    let n = v.len().max(1);
    v.rotate_left(r.below(n));
    v
}
/// The names that people here use.
pub fn names(g: &Game, station: &str) -> [String; 5] {
    let world = g.dock_station().and_then(|b| g.sys.bodies.get(b.parent)).map_or(g.sys.bodies[0].name.clone(), |b| b.name.clone());
    [station.to_string(), g.galaxy.stars[g.here].name.clone(), world, g.me().class().name().to_lowercase(), g.life.crew.commander.short()]
}
