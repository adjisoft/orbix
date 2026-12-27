//! The people that the pilot knows: how fond they are of the pilot, their addresses, when they are online, and everything that
//! goes back and forth through Inbox, Messages and Call. Rules only; the screens are in `device.rs`.
//!
//! News, prices and places in these letters are true in this galaxy. What people say about their private lives is not checked.

use crate::economy::{self, GOODS};
use crate::game::{Game, Mode};
use crate::kinds::Faction;
use crate::mind::{Mind, Temper};
use crate::people::{Person, Role};
use crate::rng::{derive, Rng};

/// Somebody is reachable, or not, for so many seconds at a time.
pub const SLOT: f64 = 300.0;
const MOST: usize = 48;
const LETTERS: usize = 60;
const LINES: usize = 40;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Presence {
    /// In the same rooms as the pilot.
    Nearby,
    Online,
    /// Time when they were last there.
    Away(f64),
}

/// What the pilot can write or say to a contact.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Say { Hello, News, Work, Where, Joke, Gift, Help, Sorry }

impl Say {
    pub const ALL: [Say; 8] = [Say::Hello, Say::News, Say::Work, Say::Where, Say::Joke, Say::Gift, Say::Help, Say::Sorry];
    /// Words on the button.
    pub fn name(self) -> &'static str {
        ["How are you?", "Any news?", "Any work?", "Where are you?", "Tell a joke", "Send 100 cr", "I need help", "I am sorry"][self as usize]
    }
    fn text(self, r: &mut Rng) -> &'static str {
        r.pick(match self {
            Say::Hello => &["Hello! How are you?", "Everything all right with you?", "Just wanted to say hello."][..],
            Say::News => &["Any news?", "What do people talk about?", "Did I miss anything?"],
            Say::Work => &["Do you need anything? I have room in the hold.", "Any work for an honest pilot?"],
            Say::Where => &["Where are you these days?", "Are you still at the same place?"],
            Say::Joke => &["Why did the asteroid cross the orbit? It had no brakes.", "My navigator says we are lost. My cook says we are lunch.", "I asked the autopilot for its opinion. It turned left.", "How do you greet a black hole? Quickly.", "What do you call a quiet engine? Broken."],
            Say::Gift => &["Here, buy yourself something nice.", "For you. Do not argue."],
            Say::Help => &["I am in trouble. Can you help me?", "Things are not going well. Could you lend me something?"],
            Say::Sorry => &["I am sorry about before.", "I was rude. Forgive me."],
        })
    }
}

/// A line in a thread. `state`: 0 sent, 1 delivered, 2 read.
#[derive(Clone, PartialEq, Debug)]
pub struct Line { pub mine: bool, pub at: f64, pub text: String, pub state: u8 }

/// Something that a contact would like to have.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Favour { pub good: usize, pub units: u32, pub pay: i64, pub until: f64, pub taken: bool }

#[derive(Clone, PartialEq, Debug)]
pub struct Friend {
    pub seed: u64,
    pub faction: Faction,
    pub role: Role,
    /// Where they live: the star, and the station or town.
    pub star: usize,
    pub place: String,
    /// -100 to 100.
    pub bond: i32,
    /// They gave their address.
    pub known: bool,
    pub met: f64,
    pub chat: Vec<Line>,
    pub unread: u32,
    pub favour: Option<Favour>,
    /// Answers that they still owe: when, and to what.
    due: Vec<(f64, Say)>,
    /// When they helped the pilot last.
    lent: f64,
}

impl Friend {
    pub fn who(&self) -> Person {
        Person::new(self.seed, self.faction, self.role)
    }
    pub fn mind(&self) -> Mind {
        Mind::of(self.faction, self.seed)
    }
    /// The word for how close they are.
    pub fn tie(&self) -> &'static str {
        tie(self.bond)
    }
    fn write(&mut self, mine: bool, at: f64, text: impl Into<String>) {
        self.chat.push(Line { mine, at, text: text.into(), state: 0 });
        let n = self.chat.len().saturating_sub(LINES);
        self.chat.drain(..n);
        if !mine { self.unread += 1 }
    }
    /// Whether they will write soon, so that the screen can say so.
    pub fn typing(&self, now: f64) -> bool {
        self.due.iter().any(|d| d.0 - now < 3.0) && presence(self.faction, self.seed, now) == Presence::Online
    }
}

/// Whether somebody is online at a time. The same for everybody who asks.
pub fn presence(faction: Faction, seed: u64, now: f64) -> Presence {
    let share = Mind::of(faction, seed).online;
    // Everybody has their own hours
    let shift = (derive(seed, 0x0FF) % 300) as f64;
    let slot = |n: i64| Rng(derive(seed, 0x0A11_0000 ^ n as u64)).unit() < share;
    let n = ((now + shift) / SLOT).floor() as i64;
    if slot(n) {
        return Presence::Online;
    }
    let last = (1..40).find(|k| slot(n - k)).unwrap_or(40);
    Presence::Away((n - last + 1) as f64 * SLOT - shift)
}
/// The next moment when they are there: now, or the beginning of a slot.
fn back(f: &Friend, now: f64) -> f64 {
    let shift = (derive(f.seed, 0x0FF) % 300) as f64;
    (0..60).map(|k| if k == 0 { now } else { (((now + shift) / SLOT).floor() + k as f64) * SLOT - shift + 1.0 }).find(|t| presence(f.faction, f.seed, *t) == Presence::Online).unwrap_or(now + 60.0 * SLOT)
}
/// "just now", "12 min ago", "3 h ago".
pub fn ago(seconds: f64) -> String {
    match seconds.max(0.0) {
        s if s < 60.0 => "just now".into(),
        s if s < 3600.0 => format!("{:.0} min ago", (s / 60.0).floor()),
        s if s < 172_800.0 => format!("{:.0} h ago", (s / 3600.0).floor()),
        s => format!("{:.0} days ago", (s / 86_400.0).floor()),
    }
}
fn slug(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase()
}
/// For example `mira.tan42@sol`.
pub fn address(p: &Person, star: &str) -> String {
    let words: Vec<String> = p.name.split([' ', '-']).map(slug).filter(|w| !w.is_empty()).take(2).collect();
    format!("{}{}@{}", words.join("."), 10 + derive(p.seed, 0xADD) % 90, slug(star))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort { Letter, Harbour, News, Tip, Favour, Missed }
impl Sort {
    pub const ALL: [Sort; 6] = [Sort::Letter, Sort::Harbour, Sort::News, Sort::Tip, Sort::Favour, Sort::Missed];
    pub fn name(self) -> &'static str {
        ["Letter", "Harbour", "News", "Market tip", "Request", "Missed call"][self as usize]
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Mail { pub sort: Sort, pub at: f64, pub from: String, pub title: String, pub text: String, pub read: bool,
    /// The contact behind it, if there is one.
    pub who: Option<u64> }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State { Ringing, Talking, Over }

#[derive(Clone, PartialEq, Debug)]
pub struct Call {
    pub who: u64,
    pub incoming: bool,
    pub state: State,
    /// Seconds in this state.
    pub age: f32,
    /// Seconds of talk.
    pub time: f32,
    /// What they said last, or why it is over.
    pub words: String,
    /// When an outgoing call is answered, or None if it will not be.
    picks: Option<f32>,
    asked: u32,
}

impl Call {
    /// Somebody calls the pilot.
    pub fn from(who: u64) -> Call {
        Call { who, incoming: true, state: State::Ringing, age: 0.0, time: 0.0, words: String::new(), picks: None, asked: 0 }
    }
}

/// What people with this bond call each other.
pub fn tie(bond: i32) -> &'static str {
    match bond {
        ..=-40 => "Enemy",
        -39..=-10 => "Cold",
        -9..=9 => "Stranger",
        10..=29 => "Acquaintance",
        30..=59 => "Friend",
        60..=84 => "Good friend",
        _ => "Close friend",
    }
}
/// Something that happened between people on a deck or in a town.
#[derive(Clone, PartialEq, Debug)]
pub enum Deed { Met(Person), Helped(Person), Address(Person), Upset(Person, i32) }

#[derive(Clone)]
pub struct Book {
    pub friends: Vec<Friend>,
    /// Newest last.
    pub mail: Vec<Mail>,
    pub call: Option<Call>,
    next_mail: f64,
    next_call: f64,
    /// Places that have sent their welcome, and when.
    welcomed: Vec<(u64, f64)>,
    told: Vec<u64>,
    /// Counts up with everything new, for the sound and the badge.
    pub rings: u32,
}
impl Default for Book {
    fn default() -> Self {
        Book { friends: vec![], mail: vec![], call: None, next_mail: 150.0, next_call: 420.0, welcomed: vec![], told: vec![], rings: 0 }
    }
}

impl Book {
    pub fn find(&self, seed: u64) -> Option<&Friend> {
        self.friends.iter().find(|f| f.seed == seed)
    }
    pub fn find_mut(&mut self, seed: u64) -> Option<&mut Friend> {
        self.friends.iter_mut().find(|f| f.seed == seed)
    }
    /// Contacts with an address, those with news first.
    pub fn listed(&self) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.friends.len()).filter(|i| self.friends[*i].known).collect();
        let last = |i: usize| self.friends[i].chat.last().map_or(self.friends[i].met, |l| l.at);
        v.sort_by(|a, b| (self.friends[*b].unread > 0).cmp(&(self.friends[*a].unread > 0)).then(last(*b).total_cmp(&last(*a))));
        v
    }
    pub fn unread_mail(&self) -> usize {
        self.mail.iter().filter(|m| !m.read).count()
    }
    pub fn unread_chat(&self) -> usize {
        self.friends.iter().filter(|f| f.known).map(|f| f.unread as usize).sum()
    }
    pub fn unread(&self) -> usize {
        self.unread_mail() + self.unread_chat()
    }
    pub fn post(&mut self, sort: Sort, at: f64, from: impl Into<String>, title: impl Into<String>, text: impl Into<String>, who: Option<u64>) {
        self.mail.push(Mail { sort, at, from: from.into(), title: title.into(), text: text.into(), read: false, who });
        self.rings += 1;
        if self.mail.len() > LETTERS {
            self.mail.remove(0);
        }
    }
    /// Nobody writes or calls by themselves any more.
    pub fn hush(&mut self) {
        (self.next_mail, self.next_call) = (f64::MAX, f64::MAX);
    }
    /// The entry for somebody, made at the first meeting.
    pub fn meet(&mut self, p: &Person, star: usize, place: &str, now: f64) -> &mut Friend {
        if let Some(i) = self.friends.iter().position(|f| f.seed == p.seed) {
            return &mut self.friends[i];
        }
        if self.friends.len() >= MOST {
            // Forget the stranger that was met first, or whoever matters least
            let i = (0..self.friends.len()).min_by_key(|i| { let f = &self.friends[*i]; (f.known, f.bond.abs(), f.met as i64) }).unwrap_or(0);
            self.friends.remove(i);
        }
        self.friends.push(Friend { seed: p.seed, faction: p.faction, role: p.role, star, place: place.into(), bond: 0, known: false, met: now, chat: vec![], unread: 0, favour: None, due: vec![], lent: -1.0e9 });
        self.friends.last_mut().expect("just added")
    }
    pub fn like(&mut self, seed: u64, by: i32) {
        if let Some(f) = self.find_mut(seed) {
            f.bond = (f.bond + by).clamp(-100, 100);
        }
    }

    /// One line per contact, thread line and letter for the saved game.
    pub fn encode(&self, star: impl Fn(usize) -> String) -> Vec<(&'static str, String)> {
        let clean = |s: &str| s.replace(['|', '\n', '='], " ");
        let mut v = vec![];
        for f in &self.friends {
            let w = f.favour.map_or(String::new(), |w| format!("{}:{}:{}:{:.0}:{}", GOODS[w.good].key, w.units, w.pay, w.until, w.taken as u8));
            let due: Vec<String> = f.due.iter().map(|d| format!("{:.0}:{}", d.0, d.1 as u8)).collect();
            v.push(("friend", format!("{:x}|{}|{}|{}|{}|{}|{}|{:.0}|{}|{:.0}|{w}|{}", f.seed, f.faction as u8, f.role as u8, star(f.star), clean(&f.place), f.bond, f.known as u8, f.met, f.unread, f.lent.max(-1.0e9), due.join(","))));
            for l in &f.chat {
                v.push(("line", format!("{:x}|{}|{:.0}|{}|{}", f.seed, l.mine as u8, l.at, l.state, clean(&l.text))));
            }
        }
        for m in &self.mail {
            v.push(("mail", format!("{}|{:.0}|{}|{:x}|{}|{}|{}", m.sort as u8, m.at, m.read as u8, m.who.unwrap_or(0), clean(&m.from), clean(&m.title), clean(&m.text))));
        }
        v
    }
    /// Reads what `encode` wrote. Whatever cannot be read is left out.
    pub fn decode<'a>(lines: impl Iterator<Item = (&'a str, &'a str)>, now: f64, star: impl Fn(&str) -> Option<usize>) -> Book {
        let mut b = Book { next_mail: now + 150.0, next_call: now + 300.0, ..Book::default() };
        for (key, value) in lines {
            let f: Vec<&str> = value.split('|').collect();
            let num = |i: usize| f.get(i).and_then(|t| t.parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(0.0);
            let seed = |i: usize| f.get(i).and_then(|t| u64::from_str_radix(t, 16).ok());
            match key {
                "friend" if f.len() >= 12 && b.friends.len() < MOST => {
                    let (Some(seed), Some(star), Some(faction), Some(role)) = (seed(0), star(f[3]), Faction::ALL.get(num(1) as usize), Role::ALL.get(num(2) as usize)) else { continue };
                    let favour = (|| { let mut p = f[10].split(':'); let good = economy::good_index(p.next()?)?; Some(Favour { good, units: p.next()?.parse().ok()?, pay: p.next()?.parse().ok()?, until: p.next()?.parse().ok()?, taken: p.next()? == "1" }) })();
                    let due = f[11].split(',').filter_map(|d| d.split_once(':')).filter_map(|(t, s)| Some((t.parse().ok()?, *Say::ALL.get(s.parse::<usize>().ok()?)?))).collect();
                    b.friends.push(Friend { seed, faction: *faction, role: *role, star, place: f[4].into(), bond: (num(5) as i32).clamp(-100, 100), known: f[6] == "1", met: num(7), chat: vec![], unread: num(8) as u32, favour, due, lent: num(9) });
                }
                "line" if f.len() >= 5 => {
                    let line = Line { mine: f[1] == "1", at: num(2), state: num(3) as u8, text: f[4].into() };
                    if let Some(x) = seed(0).and_then(|s| b.find_mut(s)) { x.chat.push(line) }
                }
                "mail" if f.len() >= 7 && b.mail.len() < LETTERS => {
                    let Some(sort) = Sort::ALL.get(num(0) as usize) else { continue };
                    b.mail.push(Mail { sort: *sort, at: num(1), read: f[2] == "1", who: seed(3).filter(|s| *s != 0), from: f[4].into(), title: f[5].into(), text: f[6].into() });
                }
                _ => {}
            }
        }
        b
    }
}

/// Whether somebody gives their address to the pilot.
pub fn trusts(m: &Mind, bond: i32, r: &mut Rng) -> bool {
    let base = match m.temper { Temper::Chatterbox | Temper::Nosy | Temper::Machine | Temper::Cheerful => 0.95, Temper::ShowOff | Temper::Joker | Temper::Polite => 0.70, Temper::Worrier | Temper::Dreamer => 0.5, Temper::Shy | Temper::Stoic => 0.35, Temper::Grump | Temper::HotHead => 0.2 };
    bond > -10 && (bond >= 20 || r.unit() < base + bond as f32 * 0.03)
}

impl Game {
    pub fn presence_of(&self, f: &Friend) -> Presence {
        if self.deck.as_ref().is_some_and(|d| d.folk.iter().any(|p| p.seed == f.seed)) { Presence::Nearby } else { presence(f.faction, f.seed, self.time) }
    }
    pub fn address_of(&self, f: &Friend) -> String {
        address(&f.who(), &self.galaxy.stars[f.star].name)
    }
    /// What happened on the deck becomes part of the pilot's life.
    pub(crate) fn remember(&mut self, deeds: Vec<Deed>) {
        let (now, here) = (self.time, self.here);
        let place = self.dock_station().map(|b| b.name.clone()).or_else(|| self.land.as_ref().map(|_| self.sys.bodies[self.nearest_world().0].name.clone())).unwrap_or_else(|| self.sys.bodies[0].name.clone());
        for d in deeds {
            let (p, by) = match &d {
                Deed::Met(p) => (p, 1),
                Deed::Helped(p) => (p, 14),
                Deed::Address(p) => (p, 3),
                Deed::Upset(p, by) => (p, -*by),
            };
            let f = self.book.meet(p, here, &place, now);
            f.bond = (f.bond + by).clamp(-100, 100);
            if matches!(d, Deed::Address(_)) && !f.known {
                f.known = true;
                let m = f.mind();
                let mut r = Rng(derive(f.seed, 0x1ADD));
                let first = r.pick(&["So this works. Hello!", "This is me. Write when you like.", "Now you have my address, too.", "Testing, testing. Is this the pilot?"]);
                f.write(false, now, m.voice(first));
                self.book.rings += 1;
                self.say(format!("New contact: {}", p.name));
            }
        }
    }

    /// Writes to somebody. They answer when they are there.
    pub fn send_note(&mut self, seed: u64, say: Say) {
        let now = self.time;
        let mut r = Rng(self.rng.next());
        if say == Say::Gift {
            if self.credits < 100 {
                self.say("Not enough credits for a gift");
                return;
            }
            self.credits -= 100;
        }
        let Some(f) = self.book.find_mut(seed) else { return };
        f.write(true, now, say.text(&mut r));
        let there = presence(f.faction, f.seed, now) == Presence::Online;
        // The talkative answer fast, the silent take their time
        let wait = r.range(2.5, 6.0) + (1.0 - f.mind().chatter) * r.range(0.0, 9.0);
        let at = if there { now } else { back(f, now) } + wait as f64;
        f.due.push((at, say));
    }

    /// What they answer, and what comes of it.
    fn answer_note(&mut self, seed: u64, say: Say, aloud: bool) -> String {
        let mut r = Rng(self.rng.next());
        let Some(f) = self.book.find(seed).cloned() else { return String::new() };
        let (m, now) = (f.mind(), self.time);
        let home = self.galaxy.stars[f.star].name.clone();
        let (mut like, mut favour, mut lent) = (0, f.favour, f.lent);
        let cold = f.bond <= -10;
        let text: String = match say {
            Say::Sorry => {
                like = if f.bond < 0 { 6 + (m.warmth * 8.0) as i32 } else { 0 };
                if f.bond < 0 { r.pick(&["Hm. Apology accepted. This time.", "All right. Let us forget it.", "That was not easy, was it? Fine."]).into() } else { r.pick(&["Sorry for what? We are fine.", "There is nothing to forgive."]).into() }
            }
            Say::Gift => {
                like = 5;
                if cold { "You think that you can buy me? ...I keep it, though.".into() } else { format!("For me? Thank you! I will spend it on {}.", m.loves) }
            }
            _ if cold => r.pick(&["I have nothing to say to you.", "Why do you write to me?", "Leave me alone."]).into(),
            Say::Hello => {
                like = r.chance(0.35 + m.warmth * 0.5) as i32;
                self.life_of(&f, &m, &mut r)
            }
            Say::News => {
                let star = &self.galaxy.stars[f.star];
                let mut v = economy::news(&star.name, star.seed, now);
                if f.star == self.here || v.is_empty() { v.extend(crate::social::rumours(self)) }
                if v.is_empty() { "Nothing. It is so quiet that I hear the lamps.".into() } else { v[r.below(v.len().min(6))].clone() }
            }
            Say::Work => match favour.filter(|w| w.until > now) {
                Some(w) => format!("I still wait for {} of {}. Bring it to {}, {home}. I pay {} cr.", tonnes(w.units), GOODS[w.good].name.to_lowercase(), f.place, w.pay),
                None if f.bond >= 5 || r.chance(0.5) => {
                    let w = wish(&mut r, now, f.bond);
                    favour = Some(Favour { taken: true, ..w });
                    format!("Yes! I need {} of {}. Bring it to {}, {home}, and I pay {} cr.", tonnes(w.units), GOODS[w.good].name.to_lowercase(), f.place, w.pay)
                }
                None => "Not for somebody I hardly know. Ask me again some day.".into(),
            },
            Say::Where => format!("{} {}, {home}. {}", r.pick(&["At home:", "Where I always am:", "I am at"]), f.place, if f.star == self.here { "The same sky as you! Come and visit." } else { r.pick(&["Come and visit when you pass by.", "The coffee is on me if you ever come here.", "It is a long way from where you are."]) }),
            Say::Joke => {
                like = m.joke();
                if like < 0 { r.pick(&["Do I look like I laugh?", "No.", "You woke me up for that?"]).into() } else if like == 0 { r.pick(&["I see. A joke.", "Is that dangerous?", "Noted."]).into() } else { r.pick(&["Ha! I have to tell that at the bar.", "That is terrible. Another one!", "I laughed so loudly that the neighbour knocked."]).into() }
            }
            Say::Help => {
                let need = self.credits < 4_000 || self.fuel < self.me().spec().fuel * 0.15;
                if f.bond < 30 {
                    "I would like to, but we do not know each other that well.".into()
                } else if now - f.lent < 7_200.0 {
                    "I helped you not long ago. I am not a bank.".into()
                } else if !need {
                    "From what I hear, you are richer than I am.".into()
                } else {
                    let sum = 400 + f.bond as i64 * 25;
                    self.credits += sum;
                    lent = now;
                    like = -6;
                    format!("Of course. I sent you {sum} cr. Pay me back with a visit.")
                }
            }
        };
        if let Some(x) = self.book.find_mut(seed) {
            (x.favour, x.lent) = (favour, lent);
            // Small talk alone does not make a friend for life
            x.bond = (x.bond + if like == 1 && x.bond >= 40 { 0 } else { like }).clamp(-100, 100);
        }
        if aloud || !text.contains(" cr") { m.voice(&text) } else { text }
    }
    /// A sentence or two about their day.
    fn life_of(&self, f: &Friend, m: &Mind, r: &mut Rng) -> String {
        use Temper::*;
        let day = r.pick(match m.temper {
            HotHead => &["They closed my lock again. I closed their office.", "Do not ask. I am still angry about breakfast."][..],
            Grump => &["Old, tired and right, as always.", "It could be worse. It will be."],
            Chatterbox => &["Where do I start? The lift, the soup, the neighbour, the soup of the neighbour...", "Wonderful! Terrible! Wait until you hear about Tuesday!"],
            Shy => &["Fine. Thank you for asking. Nobody asks.", "Good. I think. And... you?"],
            Cheerful => &["Splendid! I sang the whole shift, and only two people complained.", "Best day of the week, and yesterday was one, too!"],
            Nosy => &["Good, but tell me about you! Where are you? With whom?", "I know something about the harbourmaster. I cannot say it. Ask me twice."],
            Polite => &["Very well, thank you. I hope that you are, too.", "Quite well. How kind of you to write."],
            Dreamer => &["I watched the dock lights and forgot my shift.", "I think I saw a comet. It may have been a lamp."],
            ShowOff => &["Excellent, naturally. They want me on the poster.", "Busy. Everybody wants a piece of me."],
            Worrier => &["The pumps sound odd. Do your pumps sound odd?", "I slept badly. Is it true about the pirates?"],
            Joker => &["I am so good that I should be illegal in three systems.", "Under pressure. One bar, as usual."],
            Stoic => &["Well.", "No complaints."],
            Machine => &["All values within tolerance. I appreciate the query.", "I have counted 4 012 rivets. It was a good day."],
        });
        let more = match r.below(4) {
            0 => format!(" There were {} here again.", if m.hates.starts_with("people") { "people in every door".into() } else { m.hates.to_string() }),
            1 => format!(" At least there is {}.", m.loves),
            2 if f.favour.is_none() => " I may need somebody with a ship soon.".into(),
            _ => String::new(),
        };
        format!("{day}{more}")
    }

    /// Whether the pilot can hand over what a contact asked for: they are at that place and have it in the hold.
    pub fn can_hand_over(&self, seed: u64) -> bool {
        let Some(f) = self.book.find(seed) else { return false };
        let there = f.star == self.here && self.dock_station().is_some_and(|b| b.name == f.place);
        there && f.favour.is_some_and(|w| w.until > self.time && self.cargo[w.good] >= w.units)
    }
    pub fn hand_over(&mut self, seed: u64) {
        if !self.can_hand_over(seed) {
            return;
        }
        let now = self.time;
        let Some(f) = self.book.find_mut(seed) else { return };
        let Some(w) = f.favour.take() else { return };
        f.bond = (f.bond + 15).min(100);
        let m = f.mind();
        f.write(false, now, m.voice("It arrived! You are the best. The money is on its way."));
        let name = f.who().name;
        self.cargo[w.good] -= w.units;
        self.credits += w.pay;
        self.book.rings += 1;
        self.say(format!("{name} pays {} cr", w.pay));
    }

    // --- Calls ---

    pub fn dial(&mut self, seed: u64) {
        if self.book.call.as_ref().is_some_and(|c| c.state != State::Over) {
            return;
        }
        let mut r = Rng(self.rng.next());
        let Some(f) = self.book.find(seed) else { return };
        let m = f.mind();
        let there = self.presence_of(f) != Presence::Away(0.0) && !matches!(self.presence_of(f), Presence::Away(_));
        let likes = match m.temper { Temper::Shy => 0.45, Temper::Stoic | Temper::Grump => 0.65, _ => 0.9 } + f.bond as f32 * 0.01;
        let picks = (there && f.bond > -25 && r.unit() < likes).then(|| r.range(1.6, 4.5));
        self.book.call = Some(Call { who: seed, incoming: false, state: State::Ringing, age: 0.0, time: 0.0, words: String::new(), picks, asked: 0 });
    }
    /// The pilot takes a call.
    pub fn take_call(&mut self) {
        let Some((who, r)) = self.book.call.as_ref().filter(|c| c.incoming && c.state == State::Ringing).map(|c| (c.who, self.rng.next())) else { return };
        self.connect(who, r);
    }
    fn connect(&mut self, who: u64, seed: u64) {
        let mut r = Rng(seed);
        let Some(f) = self.book.find(who) else { return };
        let (m, bond) = (f.mind(), f.bond);
        let incoming = self.book.call.as_ref().is_some_and(|c| c.incoming);
        let words = if incoming {
            // They have a reason to call
            let text = if f.favour.is_some() || r.chance(0.35) { self.answer_note(who, Say::Work, true) } else if r.chance(0.5) { format!("I thought you should know: {}", self.answer_note(who, Say::News, false)) } else { self.answer_note(who, Say::Hello, true) };
            format!("{} {text}", r.pick(&["Hello, it is me.", "There you are!", "Do you have a moment?"]))
        } else {
            m.greets(Some(bond), &mut r).unwrap_or("Yes?").to_string()
        };
        self.book.like(who, 1);
        if let Some(c) = &mut self.book.call {
            (c.state, c.age, c.words) = (State::Talking, 0.0, words);
        }
    }
    /// Asks or tells something in a call.
    pub fn call_say(&mut self, say: Say) {
        let Some((who, asked)) = self.book.call.as_ref().filter(|c| c.state == State::Talking).map(|c| (c.who, c.asked)) else { return };
        if say == Say::Gift {
            if self.credits < 100 {
                self.say("Not enough credits for a gift");
                return;
            }
            self.credits -= 100;
        }
        let mut words = self.answer_note(who, say, true);
        let m = self.book.find(who).map(|f| f.mind());
        // Whoever dislikes talking ends the call soon; others cannot stop
        if let Some(m) = m {
            let most = 2 + (m.chatter * 8.0) as u32;
            if asked >= most {
                words = format!("{words} I have to go now. {}", m.parts(&mut Rng(self.rng.next())));
                self.end_call(words);
                return;
            }
        }
        if let Some(c) = &mut self.book.call {
            (c.words, c.age) = (words, 0.0);
            c.asked += 1;
        }
    }
    pub fn end_talk(&mut self) {
        let Some(c) = &self.book.call else { return };
        match (c.state, c.incoming) {
            (State::Over, _) => self.book.call = None,
            (State::Ringing, true) => {
                self.book.like(c.who, -1);
                self.end_call("Call declined".into());
            }
            _ => self.end_call("Call ended".into()),
        }
    }
    fn end_call(&mut self, words: String) {
        if let Some(c) = &mut self.book.call {
            (c.state, c.age, c.words) = (State::Over, 0.0, words);
        }
    }
    fn call_step(&mut self, dt: f32) {
        let now = self.time;
        let seed = self.rng.0 ^ now.to_bits();
        let Some(c) = &mut self.book.call else { return };
        c.age += dt;
        let who = c.who;
        match c.state {
            State::Talking => c.time += dt,
            State::Over if c.age > 5.0 => self.book.call = None,
            State::Ringing if c.incoming && c.age > 16.0 => {
                self.book.call = None;
                if let Some(name) = self.book.find(who).map(|f| f.who().name) {
                    self.book.post(Sort::Missed, now, name.clone(), "Missed call", format!("{name} tried to reach you. Call back when you have a moment."), Some(who));
                }
            }
            State::Ringing if !c.incoming => match c.picks {
                Some(t) if c.age > t => self.connect(who, seed),
                None if c.age > 7.0 => {
                    let Some(f) = self.book.find(who) else { return };
                    let words = match self.presence_of(f) {
                        Presence::Away(t) => format!("Offline. Last seen {}", ago(now - t)),
                        _ if f.bond <= -25 => "Call declined".into(),
                        _ => "No answer. Perhaps a message is better".into(),
                    };
                    self.end_call(words);
                }
                _ => {}
            },
            _ => {}
        }
    }

    // --- What arrives by itself ---

    /// Answers, letters and calls that are due.
    pub(crate) fn book_step(&mut self, dt: f32) {
        let now = self.time;
        self.call_step(dt);
        for i in 0..self.book.friends.len() {
            let f = &mut self.book.friends[i];
            if f.chat.last().is_some_and(|l| l.mine && l.state < 2) && presence(f.faction, f.seed, now) == Presence::Online {
                // Delivered at once, read a moment later
                for l in f.chat.iter_mut().filter(|l| l.mine && l.state < 2) { l.state = if now - l.at > 2.0 { 2 } else { 1 } }
            }
            if f.favour.is_some_and(|w| w.until < now) {
                let w = f.favour.take().filter(|w| w.taken);
                if w.is_some() {
                    f.bond = (f.bond - 5).max(-100);
                    f.write(false, now, "Never mind the delivery. I found somebody else.");
                    self.book.rings += 1;
                    continue;
                }
            }
            if let Some(k) = f.due.iter().position(|d| d.0 <= now) {
                let (seed, (_, say)) = (f.seed, f.due.remove(k));
                for l in f.chat.iter_mut() { if l.mine { l.state = 2 } }
                let text = self.answer_note(seed, say, false);
                if let Some(f) = self.book.find_mut(seed) { f.write(false, now, text) }
                self.book.rings += 1;
            }
        }
        // Nobody disturbs the pilot in a fight, in a story or on a fast journey
        let calm = self.incident.is_none() && self.life.story.is_none() && !matches!(self.mode, Mode::Dead(_) | Mode::Hyper { .. } | Mode::Descent { .. }) && self.me().quiet > 8.0;
        if !calm {
            return;
        }
        if now > self.book.next_mail {
            let mut r = Rng(self.rng.next());
            self.book.next_mail = now + r.range(200.0, 420.0) as f64;
            self.write_letter(&mut r);
        }
        if now > self.book.next_call {
            let mut r = Rng(self.rng.next());
            self.book.next_call = now + r.range(420.0, 900.0) as f64;
            let meets = self.deck.as_ref().is_some_and(|d| d.social.meeting.is_some());
            let list: Vec<u64> = self.book.friends.iter().filter(|f| f.known && f.bond >= 12 && presence(f.faction, f.seed, now) == Presence::Online && r.unit() < 0.25 + f.mind().chatter).map(|f| f.seed).collect();
            if !list.is_empty() && self.book.call.is_none() && !meets && !matches!(self.mode, Mode::Cruise) {
                self.book.call = Some(Call::from(r.pick(&list)));
                self.book.rings += 1;
            }
        }
    }
    /// A friend writes, or the news service does.
    pub(crate) fn write_letter(&mut self, r: &mut Rng) {
        let now = self.time;
        let list: Vec<usize> = (0..self.book.friends.len()).filter(|i| { let f = &self.book.friends[*i]; f.known && (f.bond >= 8 || f.bond < -30) }).collect();
        if !list.is_empty() && r.chance(0.65) {
            let f = self.book.friends[r.pick(&list)].clone();
            let (m, name, seed) = (f.mind(), f.who().name, f.seed);
            let home = self.galaxy.stars[f.star].name.clone();
            if f.bond < 0 {
                self.book.post(Sort::Letter, now, name, "I have not forgotten", m.voice(r.pick(&["People here know your face now. I made sure of it.", "You owe me an apology. I can wait."])), Some(seed));
            } else if f.favour.is_none() && r.chance(0.35) {
                let w = wish(r, now, f.bond);
                if let Some(x) = self.book.find_mut(seed) { x.favour = Some(w) }
                self.book.post(Sort::Favour, now, name, "Could you bring me something?", format!("Hello! I need {} of {} here at {}, {home}. If you come this way in the next {:.0} minutes, I pay {} cr. Take it on and I will wait for you.", tonnes(w.units), GOODS[w.good].name.to_lowercase(), f.place, (w.until - now) / 60.0, w.pay), Some(seed));
            } else {
                let star = &self.galaxy.stars[f.star];
                match economy::news(&star.name, star.seed, now).into_iter().next().filter(|_| r.chance(0.6)) {
                    Some(n) => self.book.post(Sort::Tip, now, name, format!("Something for a trader, from {home}"), format!("{n} I thought that you might earn something with it."), Some(seed)),
                    None => {
                        let text = self.life_of(&f, &m, r);
                        self.book.post(Sort::Letter, now, name, r.pick(&["A few lines from me", "How is life out there?", "Greetings"]), m.voice(&format!("{text} {}", r.pick(&["When do you visit?", "Write back if you like.", "Fly safe."]))), Some(seed));
                    }
                }
            }
            return;
        }
        // The wire reports what really happens around here
        let near: Vec<usize> = std::iter::once(self.here).chain(self.galaxy.around(self.here, 40.0)).filter(|i| self.galaxy.stars[*i].stations > 0).take(24).collect();
        let mut v: Vec<(String, u64)> = near.iter().flat_map(|i| { let s = &self.galaxy.stars[*i]; economy::news(&s.name, s.seed, now).into_iter().take(1).map(|n| { let k = n.bytes().fold(3, |a, b| derive(a, b as u64)); (n, k) }) }).collect();
        v.retain(|n| !self.book.told.contains(&n.1));
        if v.is_empty() {
            return;
        }
        let (text, key) = v.swap_remove(r.below(v.len()));
        self.book.told.push(key);
        let n = self.book.told.len().saturating_sub(40);
        self.book.told.drain(..n);
        let title = text.split(['.', ':']).next().unwrap_or("News").to_string();
        self.book.post(Sort::News, now, "Orbix Wire", title, text, None);
    }
    /// The harbourmaster of a new place says hello, with a list of what counts there.
    pub(crate) fn welcome_mail(&mut self) {
        let Some(b) = self.dock_station() else { return };
        let (seed, name, faction, now) = (b.seed, b.name.clone(), b.faction, self.time);
        if self.book.welcomed.iter().any(|w| w.0 == seed && now - w.1 < 3_600.0) {
            return;
        }
        let master = self.harbourmaster(b);
        let star = self.galaxy.stars[self.here].clone();
        let mut text = format!("Welcome to {name}, a place of the {}.", faction.people());
        if let Some((good, _, profit, to)) = self.best_run() {
            if let Some(t) = self.sys.bodies.get(to).filter(|_| profit > 0) { text += &format!(" Our traders recommend {} for {}.", GOODS[good].name.to_lowercase(), t.name) }
        }
        if let Some(n) = economy::news(&star.name, star.seed, now).into_iter().next() { text += &format!(" News: {n}") }
        let danger = match star.danger { 0 => " The system is quiet.", 1 => " Keep an eye on your scanner.", _ => " Pirates are about: do not fly alone." };
        text += danger;
        self.book.welcomed.retain(|w| w.0 != seed);
        self.book.welcomed.push((seed, now));
        self.book.post(Sort::Harbour, now, master.title(), format!("Welcome to {name}"), text, None);
    }
}

/// "a tonne", "3 tonnes".
fn tonnes(n: u32) -> String {
    if n == 1 { "one tonne".into() } else { format!("{n} tonnes") }
}
/// Something ordinary that everybody can buy somewhere.
fn wish(r: &mut Rng, now: f64, bond: i32) -> Favour {
    let key = r.pick(&["food", "water", "medicine", "textiles", "polymers", "metals", "machinery", "oxygen"]);
    let good = economy::good_index(key).unwrap_or(0);
    let units = 1 + r.below(4) as u32;
    let pay = (GOODS[good].base * units as f64 * (1.7 + bond.max(0) as f64 * 0.006)) as i64 + 180;
    Favour { good, units, pay: pay / 10 * 10, until: now + r.range(2_400.0, 5_400.0) as f64, taken: false }
}
