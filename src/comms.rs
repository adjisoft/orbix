//! Talking to ships and stations: a small dialogue machine, background radio, and the log. Pure rules, no drawing.
//!
//! `Talk::open` starts a conversation. The screen shows `line` and `options`; `choose` moves on and returns what was agreed
//! as `Deal`s for the game to carry out. Lines are put together from an opening, a core and an ending in the speech of each
//! people, so that they rarely repeat.

use crate::events::{good_name, Place};
use crate::kinds::{Faction, Hull};
use crate::rng::Rng;
use std::collections::VecDeque;

/// Longest line on the radio, characters.
pub const LINE: usize = 110;
/// Standing at which people share more than they must, and at which ports close.
const TRUST: i32 = 20;
const REFUSED: i32 = -50;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind { Station, Trader, Police, Pirate, Military, Wreck, Unknown }

impl Kind {
    pub const ALL: [Kind; 7] = [Kind::Station, Kind::Trader, Kind::Police, Kind::Pirate, Kind::Military, Kind::Wreck, Kind::Unknown];
}

#[derive(Clone, PartialEq, Debug)]
pub struct Contact {
    pub kind: Kind,
    pub faction: Faction,
    pub hull: Hull,
    /// Ship or station.
    pub name: String,
    pub person_name: String,
    /// Already shooting, or about to.
    pub hostile: bool,
    /// With the faction of the contact, -100 to 100.
    pub standing: i32,
    /// There is a price on the player's head here.
    pub wanted: bool,
    pub player_stronger: bool,
}

/// For the face on the screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood { Friendly, Calm, Wary, Angry, Afraid, Strange }

/// What the player does with an option.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act { Dock, PayFine, Board, News, Rumour, Fuel, Help, Trade, Accept, Haggle, Decline, Escort, Threaten, Allow, Refuse, Pay, GiveCargo, Plead, Fight, Peace, Wait, Rescue, Hail, Repeat, Numbers, Silence, Bye }

#[derive(Clone, PartialEq, Debug)]
pub struct Option_ {
    pub label: String,
    pub act: Act,
    /// Credits and tonnes of cargo that it takes. The screen closes the option when the player has less.
    pub cost: i64,
    pub cargo: u32,
}

/// What the game has to do after a choice. `End` comes last and once.
#[derive(Clone, PartialEq, Debug)]
pub enum Deal {
    /// Permission was given: start the normal docking request.
    RequestDocking,
    /// The player buys; `price` is for the whole amount.
    Trade { good: &'static str, amount: u32, price: i64 },
    PayToll(i64),
    /// Pays off the bounty, whatever it is.
    PayFine,
    /// The player drops this many tonnes of anything.
    GiveCargo(u32),
    /// The other side drops this.
    TakeCargo { good: &'static str, amount: u32 },
    /// Police or soldiers come to help the player.
    CallForHelp,
    HoldFire,
    Attack,
    News(String),
    Rumour(String),
    MissionBoard,
    /// Share of the tank. A gift from a passing ship is free; a station charges its usual price.
    Refuel { share: f32, free: bool },
    /// The other ship flies with the player for a while.
    JoinEscort,
    ScanRequest,
    /// Survivors come aboard from a wreck.
    Rescue,
    /// The player has committed a crime worth this much.
    Bounty(i64),
    End,
}

/// What a trader sells. Price for the whole amount.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Offer { pub good: &'static str, pub amount: u32, pub price: i64 }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Node { Main, Offer, Demand, Scan, Warned, Waiting, Wanted, Order, Standoff, Over }

/// One conversation.
#[derive(Clone, Debug)]
pub struct Talk {
    pub contact: Contact,
    /// The game may replace these before the first choice, to fit its markets and the wealth of the player.
    pub offer: Offer,
    pub toll: i64,
    /// Tonnes that a pirate accepts instead of the toll.
    pub share: u32,
    /// True stories from the economy and the map. They are told first; after that people make conversation.
    pub news: Vec<String>,
    pub rumours: Vec<String>,
    node: Node,
    mood: Mood,
    line: String,
    turns: u32,
    /// Haggling, pleading and asking for fuel work once.
    tried: Vec<Act>,
    said: Vec<String>,
}

/// Goods that each people likes to carry, with a usual price per tonne.
const LOADS: [&[(&str, i64)]; 3] = [
    &[("food", 140), ("machinery", 780), ("medicine", 950), ("textiles", 420), ("metals", 340), ("water", 60)],
    &[("medicine", 950), ("polymers", 280), ("oxygen", 90), ("helium3", 1300), ("luxury", 2900), ("textiles", 420)],
    &[("computers", 1900), ("robots", 2600), ("minerals", 210), ("superconductors", 5200), ("ship_parts", 3400), ("metals", 340)],
];

impl Talk {
    pub fn open(contact: Contact, seed: u64) -> Talk {
        let mut rng = Rng(seed);
        let c = &contact;
        let (good, base) = rng.pick(LOADS[c.faction as usize]);
        let amount = 1 + rng.below(3 + 2 * (c.hull >= Hull::Freighter) as usize) as u32;
        let price = tens(base as f32 * amount as f32 * rng.range(0.85, 1.12) * (1.0 - c.standing.clamp(-100, 100) as f32 * 0.001));
        let toll = tens(rng.range(150.0, 500.0) * (1.0 + 0.4 * c.hull as usize as f32));
        let node = match c.kind {
            Kind::Pirate if c.hostile => Node::Demand,
            Kind::Police if c.wanted || c.hostile => Node::Wanted,
            Kind::Police if rng.chance(0.4) => Node::Scan,
            Kind::Military if c.wanted || c.hostile => Node::Order,
            Kind::Trader if c.hostile => Node::Standoff,
            _ => Node::Main,
        };
        let mood = match c.kind {
            Kind::Unknown => Mood::Strange,
            Kind::Trader if c.hostile && c.player_stronger => Mood::Afraid,
            _ if c.hostile || c.wanted && matches!(c.kind, Kind::Police | Kind::Military) => Mood::Angry,
            Kind::Station if c.wanted => Mood::Wary,
            _ if c.standing >= TRUST => Mood::Friendly,
            _ if c.standing <= -TRUST || c.kind == Kind::Pirate => Mood::Wary,
            _ => Mood::Calm,
        };
        let share = 1 + rng.below(4) as u32;
        let mut t = Talk { contact, offer: Offer { good, amount, price }, toll, share, news: vec![], rumours: vec![], node, mood, line: String::new(), turns: 0, tried: vec![], said: vec![] };
        if t.contact.kind == Kind::Unknown {
            t.line = strange("", &mut rng);
        } else {
            let s = match (t.node, t.contact.kind) {
                (Node::Demand, _) => Say::Demand,
                (Node::Wanted, _) => Say::Wanted,
                (Node::Scan, _) => Say::Scan,
                (Node::Order, _) => Say::Order,
                (Node::Standoff, _) => Say::Brave,
                (_, Kind::Station) => Say::Station,
                (_, Kind::Trader) => Say::Trader,
                (_, Kind::Police) => Say::Police,
                (_, Kind::Pirate) => Say::Pirate,
                (_, Kind::Military) => Say::Military,
                _ => Say::Wreck,
            };
            t.say(s, &mut rng);
        }
        t
    }
    /// What the other side has just said.
    pub fn line(&self) -> &str {
        &self.line
    }
    pub fn mood(&self) -> Mood {
        self.mood
    }
    /// The channel is closed. `line` still holds the last words.
    pub fn over(&self) -> bool {
        self.node == Node::Over
    }
    /// Never empty before the end, and always with one option that costs nothing.
    pub fn options(&self) -> Vec<Option_> {
        let mut v = vec![];
        let mut add = |act: Act, label: &str| v.push(Option_ { label: label.into(), act, cost: 0, cargo: 0 });
        let c = &self.contact;
        let fresh = |a: Act| !self.tried.contains(&a);
        match self.node {
            Node::Over => {}
            Node::Main => {
                match c.kind {
                    Kind::Station => {
                        if fresh(Act::Dock) { add(Act::Dock, "Request docking"); }
                        if c.wanted { add(Act::PayFine, "Settle my bounty"); }
                        add(Act::Board, "Any work on the board?");
                        if fresh(Act::Fuel) { add(Act::Fuel, "Send a fuel drone"); }
                        add(Act::News, "What is the news?");
                        add(Act::Rumour, "Heard anything odd?");
                    }
                    Kind::Trader => {
                        if fresh(Act::Trade) { add(Act::Trade, "What are you selling?"); }
                        if fresh(Act::Fuel) { add(Act::Fuel, "Can you spare some fuel?"); }
                        add(Act::News, "What is the news?");
                        add(Act::Rumour, "Heard anything odd?");
                        if fresh(Act::Escort) { add(Act::Escort, "Shall we fly together?"); }
                        add(Act::Threaten, "Drop your cargo. Now.");
                    }
                    Kind::Police | Kind::Military => {
                        add(Act::News, "How are things out here?");
                        add(Act::Rumour, "Anything I should avoid?");
                        if fresh(Act::Help) { add(Act::Help, "I need help. Hostiles."); }
                        if fresh(Act::Escort) { add(Act::Escort, "Could you escort me?"); }
                    }
                    Kind::Pirate => {
                        add(Act::Rumour, "Heard anything odd?");
                        if fresh(Act::Trade) { add(Act::Trade, "Got anything to sell?"); }
                        add(Act::Threaten, "Leave this place. Now.");
                    }
                    Kind::Wreck => {
                        if fresh(Act::Hail) { add(Act::Hail, "What happened to you?"); }
                        if fresh(Act::Rumour) { add(Act::Rumour, "Send me your log"); }
                        add(Act::Rescue, "Hold on. I'm coming over.");
                        if fresh(Act::Help) { add(Act::Help, "I'll call the patrol"); }
                    }
                    Kind::Unknown => {
                        add(Act::Hail, "Who are you?");
                        add(Act::Repeat, "Send its signal back");
                        add(Act::Numbers, "Send prime numbers");
                        add(Act::Silence, "Listen, say nothing");
                    }
                }
                add(Act::Bye, "Close the channel");
            }
            Node::Offer => {
                add(Act::Accept, &format!("Deal, {} cr", self.offer.price));
                if fresh(Act::Haggle) { add(Act::Haggle, "That's too much"); }
                add(Act::Decline, "No, thank you");
            }
            Node::Demand => {
                add(Act::Pay, &format!("Pay {} cr", self.toll));
                add(Act::GiveCargo, &format!("Drop {} t of cargo", self.share));
                if fresh(Act::Plead) { add(Act::Plead, "Let us talk about this"); }
                add(Act::Threaten, "Look at my guns first");
                if fresh(Act::Help) { add(Act::Help, "Call for help"); }
                add(Act::Fight, "Come and get it");
            }
            Node::Scan => {
                add(Act::Allow, "Go ahead, scan me");
                add(Act::Refuse, "I'd rather not");
            }
            Node::Warned => {
                add(Act::Allow, "All right, scan me");
                add(Act::Refuse, "No. Final word.");
            }
            Node::Waiting => add(Act::Wait, "Hold still and wait"),
            Node::Wanted | Node::Order => {
                if c.wanted { add(Act::PayFine, "I'll pay the bounty"); }
                if self.node == Node::Order { add(Act::Peace, "Turning away now"); } else if fresh(Act::Plead) { add(Act::Plead, "There must be a mistake"); }
                add(Act::Refuse, "You'll have to catch me");
            }
            Node::Standoff => {
                if fresh(Act::Peace) { add(Act::Peace, "Cease fire. My mistake."); }
                add(Act::Threaten, "Drop your cargo. Now.");
                add(Act::Fight, "No more talk");
            }
        }
        for o in &mut v {
            match o.act {
                Act::Accept => o.cost = self.offer.price,
                Act::Pay => o.cost = self.toll,
                Act::GiveCargo => o.cargo = self.share,
                _ => {}
            }
        }
        v
    }
    /// Takes an option. An index that does not exist changes nothing.
    pub fn choose(&mut self, i: usize, rng: &mut Rng) -> Vec<Deal> {
        let Some(o) = self.options().into_iter().nth(i) else { return vec![] };
        self.turns += 1;
        if self.contact.kind == Kind::Unknown {
            return self.beyond(&o, rng);
        }
        let first = !self.tried.contains(&o.act);
        if first {
            self.tried.push(o.act);
        }
        let (kind, standing, strong) = (self.contact.kind, self.contact.standing, self.contact.player_stronger);
        let friendly = standing.clamp(-100, 100) as f32 / 200.0;
        let mut deals = vec![];
        match (self.node, o.act) {
            (_, Act::Bye) => return self.end(Say::Bye, deals, rng),
            (_, Act::Fight) => return self.fight(Say::PirateAttack, deals, rng),
            (_, Act::News) => {
                let t = self.story(false, rng);
                deals.push(Deal::News(t));
            }
            // Strangers get to hear about the weather
            (_, Act::Rumour) if kind != Kind::Wreck && standing < -TRUST => self.say(Say::NoNews, rng),
            (_, Act::Rumour) => {
                let t = self.story(true, rng);
                deals.push(Deal::Rumour(t));
            }
            (_, Act::Board) => {
                deals.push(Deal::MissionBoard);
                self.say(Say::Board, rng);
            }
            (_, Act::Dock) if self.contact.wanted || self.contact.hostile || standing <= REFUSED => {
                self.mood = Mood::Wary;
                self.say(Say::DockNo, rng);
            }
            (_, Act::Dock) => return self.end(Say::DockYes, vec![Deal::RequestDocking], rng),
            (Node::Wanted | Node::Order, Act::PayFine) => return self.end(Say::Paid, vec![Deal::PayFine, Deal::HoldFire], rng),
            (_, Act::PayFine) => {
                (self.contact.wanted, self.mood) = (false, Mood::Calm);
                // The way to the dock is open again
                self.tried.retain(|a| *a != Act::Dock);
                deals.push(Deal::PayFine);
                self.say(Say::Paid, rng);
            }
            (_, Act::Fuel) if kind == Kind::Station => {
                deals.push(Deal::Refuel { share: 1.0, free: false });
                self.say(Say::Fuel, rng);
            }
            (_, Act::Fuel) if rng.chance(0.65 + friendly) => {
                deals.push(Deal::Refuel { share: 0.2, free: true });
                self.say(Say::FuelGift, rng);
            }
            (_, Act::Fuel) => self.say(Say::FuelNo, rng),
            (Node::Demand, Act::Help) => {
                // Calling the patrol takes time, and pirates listen to the same band
                deals.push(Deal::CallForHelp);
                return self.fight(Say::PirateAttack, deals, rng);
            }
            (_, Act::Help) => {
                deals.push(Deal::CallForHelp);
                self.say(if kind == Kind::Wreck { Say::Thanks } else { Say::Help }, rng);
            }
            (_, Act::Trade) => {
                self.node = Node::Offer;
                if kind == Kind::Pirate {
                    self.offer.price = tens(self.offer.price as f32 * 0.8);
                }
                self.say(Say::Offer, rng);
            }
            (_, Act::Accept) => {
                self.node = Node::Main;
                let Offer { good, amount, price } = self.offer;
                deals.push(Deal::Trade { good, amount, price });
                self.say(Say::Sold, rng);
            }
            (_, Act::Haggle) if rng.chance(0.55 + friendly) => {
                self.offer.price = tens(self.offer.price as f32 * 0.87);
                self.say(Say::Cheaper, rng);
            }
            (_, Act::Haggle) => self.say(Say::Firm, rng),
            (_, Act::Decline) => {
                self.node = Node::Main;
                self.say(Say::NoSale, rng);
            }
            (_, Act::Escort) if rng.chance(0.35 + friendly) => return self.end(Say::Escort, vec![Deal::JoinEscort], rng),
            (_, Act::Escort) => self.say(Say::EscortNo, rng),
            (Node::Demand, Act::Threaten) if rng.chance(if strong { 0.75 } else { 0.12 }) => {
                self.mood = Mood::Afraid;
                return self.end(Say::BackDown, vec![Deal::HoldFire], rng);
            }
            (Node::Demand, Act::Threaten) => return self.fight(Say::Mock, deals, rng),
            (_, Act::Threaten) if kind == Kind::Pirate => {
                return if strong { self.end(Say::BackDown, vec![Deal::HoldFire], rng) } else { self.fight(Say::Mock, deals, rng) };
            }
            (_, Act::Threaten) => {
                deals.push(Deal::Bounty(250));
                if rng.chance(if strong { 0.7 } else { 0.15 }) {
                    let Offer { good, amount, .. } = self.offer;
                    self.mood = Mood::Afraid;
                    deals.push(Deal::TakeCargo { good, amount });
                    return self.end(Say::Scared, deals, rng);
                }
                return self.fight(Say::Brave, deals, rng);
            }
            (_, Act::Pay) => return self.end(Say::TollPaid, vec![Deal::PayToll(self.toll), Deal::HoldFire], rng),
            (_, Act::GiveCargo) => return self.end(Say::TollPaid, vec![Deal::GiveCargo(self.share), Deal::HoldFire], rng),
            (Node::Demand, Act::Plead) => {
                let luck = rng.unit() - friendly - if strong { 0.15 } else { 0.0 };
                if luck < 0.18 {
                    return self.end(Say::Spare, vec![Deal::HoldFire], rng);
                } else if luck < 0.6 {
                    (self.toll, self.share) = (tens(self.toll as f32 * 0.6), (self.share / 2).max(1));
                    self.say(Say::Less, rng);
                } else {
                    self.say(Say::NoMercy, rng);
                }
            }
            (_, Act::Plead) => self.say(Say::NoMistake, rng),
            (_, Act::Allow) => {
                (self.node, self.mood) = (Node::Waiting, Mood::Calm);
                deals.push(Deal::ScanRequest);
                self.say(Say::Scanning, rng);
            }
            (_, Act::Wait) => return self.end(Say::Clear, deals, rng),
            (Node::Scan, _) => {
                (self.node, self.mood) = (Node::Warned, Mood::Wary);
                self.say(Say::Warn, rng);
            }
            (Node::Warned | Node::Wanted | Node::Order, Act::Refuse) => return self.fight(Say::LawAttack, deals, rng),
            (Node::Order, _) => return self.end(Say::GoodGo, vec![Deal::HoldFire], rng),
            (_, Act::Peace) if rng.chance(if strong { 0.8 } else { 0.5 + friendly }) => return self.end(Say::Truce, vec![Deal::HoldFire], rng),
            (_, Act::Peace) => self.say(Say::NoMercy, rng),
            (_, Act::Hail) => self.say(Say::Fate, rng),
            (_, Act::Rescue) => return self.end(Say::Thanks, vec![Deal::Rescue], rng),
            _ => return self.end(Say::Bye, deals, rng),
        }
        // Nobody chats for ever
        if self.node == Node::Main && self.turns >= 10 {
            let last = std::mem::take(&mut self.line);
            deals = self.end(Say::Bye, deals, rng);
            // What was just told must still be read
            if deals.iter().any(|d| matches!(d, Deal::News(_) | Deal::Rumour(_))) {
                self.line = last;
            }
        }
        deals
    }
    /// The game reports what a scan has shown, while the player waits for it. A find turns the talk into an arrest.
    pub fn scanned(&mut self, illegal: bool, rng: &mut Rng) {
        if self.node != Node::Waiting {
            return;
        }
        if illegal {
            (self.node, self.mood, self.contact.wanted) = (Node::Wanted, Mood::Angry, true);
            self.say(Say::Found, rng);
        } else {
            self.node = Node::Main;
            self.say(Say::Clear, rng);
        }
    }

    fn end(&mut self, s: Say, mut deals: Vec<Deal>, rng: &mut Rng) -> Vec<Deal> {
        self.say(s, rng);
        self.node = Node::Over;
        deals.push(Deal::End);
        deals
    }
    fn fight(&mut self, s: Say, mut deals: Vec<Deal>, rng: &mut Rng) -> Vec<Deal> {
        self.mood = Mood::Angry;
        deals.push(Deal::Attack);
        self.end(s, deals, rng)
    }
    /// News or a rumour becomes the line itself.
    fn story(&mut self, odd: bool, rng: &mut Rng) -> String {
        let own = if odd { &mut self.rumours } else { &mut self.news };
        let t = if own.is_empty() { None } else { Some(cut(&own.remove(0))) };
        let t = t.unwrap_or_else(|| {
            let mut t = String::new();
            for _ in 0..12 {
                t = if odd { rumour(self.contact.faction, rng) } else { news(self.contact.faction, rng) };
                if !self.said.contains(&t) { break; }
            }
            t
        });
        self.said.push(t.clone());
        self.line = t.clone();
        t
    }
    fn say(&mut self, s: Say, rng: &mut Rng) {
        let c = &self.contact;
        let mut t = String::new();
        for _ in 0..12 {
            let pad = (1 + rng.below(40)).to_string();
            let side = rng.pick(&["port", "starboard", "north", "south", "lower", "upper"]);
            let price = self.offer.price.to_string();
            let (amount, toll, share) = (self.offer.amount.to_string(), self.toll.to_string(), self.share.to_string());
            t = speak(s, c.faction, matches!(self.mood, Mood::Friendly | Mood::Calm), &[("name", &c.person_name), ("ship", &c.name), ("pad", &pad), ("side", side), ("price", &price), ("good", good_name(self.offer.good)), ("amount", &amount), ("toll", &toll), ("share", &share)], rng);
            if !self.said.contains(&t) { break; }
        }
        self.said.push(t.clone());
        self.line = t;
    }
    /// The unidentified answer, but not the question.
    fn beyond(&mut self, o: &Option_, rng: &mut Rng) -> Vec<Deal> {
        self.line = strange(&o.label, rng);
        let mut deals = vec![];
        if o.act == Act::Bye || self.turns >= 7 {
            self.node = Node::Over;
            if self.contact.hostile { deals.push(if rng.chance(0.3) { Deal::HoldFire } else { Deal::Attack }); }
            deals.push(Deal::End);
        } else if rng.chance(match o.act { Act::Silence => 0.35, Act::Repeat => 0.2, _ => 0.08 }) {
            deals.push(Deal::Rumour(rng.pick(&[
                "A signal on the empty band. The gaps between the words last 41 seconds.",
                "It knew the name of my ship before I had said it.",
                "It sent a position. The position is where I was when I received it.",
                "It answered in my own voice, a little older.",
                "It counted backwards from 41 and stopped at 9.",
                "Its signal has no source. It is equally loud everywhere in the cabin.",
            ]).into()));
        }
        deals
    }
}

fn tens(v: f32) -> i64 {
    ((v / 10.0).round() as i64 * 10).max(10)
}

/// Shortens a text from outside to one radio line, at a space if there is one.
fn cut(t: &str) -> String {
    let t = t.trim();
    if t.chars().count() <= LINE {
        return t.into();
    }
    let s: String = t.chars().take(LINE - 3).collect();
    format!("{}...", s.rfind(' ').map_or(s.as_str(), |i| &s[..i]))
}

/// Puts opening, core and ending together and leaves out what does not fit on a phone.
fn speak(s: Say, f: Faction, warm: bool, names: &[(&str, &str)], rng: &mut Rng) -> String {
    let (tone, cores) = words(s);
    // Nobody is cordial to a person they distrust
    let tone = if tone == Tone::Warm && !warm { Tone::Plain } else { tone };
    let v = &VOICES[f as usize][tone as usize];
    let mut core = rng.pick(cores[f as usize]).to_string();
    for (k, n) in names {
        core = core.replace(&format!("{{{k}}}"), n);
    }
    let open = rng.pick(v.0);
    let tail = if rng.chance(0.55) { rng.pick(v.1) } else { "" };
    let fits = |t: &str| t.chars().count() <= LINE;
    let join = |a: &str, b: &str| if a.is_empty() || b.is_empty() { format!("{a}{b}") } else { format!("{a} {b}") };
    let (a, ab) = (join(open, &core), join(&join(open, &core), tail));
    if fits(&ab) { ab } else if fits(&a) { a } else { cut(&core) }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tone { Warm, Plain, Hard, Faint }

/// Openings and endings of each people, for a warm, a plain and a hard tone, and for a voice from a wreck.
type Voice = (&'static [&'static str], &'static [&'static str]);
#[rustfmt::skip]
const VOICES: [[Voice; 4]; 3] = [
    [
        (&["", "Hello there.", "Good to see you.", "Hey, Commander.", "Morning, or whatever it is.", "Ah, company.", "Well, hello."], &["Fly safe.", "Mind the paint.", "Take your time.", "Anything else?"]),
        (&["", "Copy.", "Right.", "All right.", "Understood.", "Okay, Commander.", "Listen."], &["That's all I've got.", "Over.", "Just so you know.", "No hurry."]),
        (&["", "Listen up.", "Hey, you.", "Last chance.", "No games.", "Look at your sensors."], &["Your move.", "I mean it.", "Don't be stupid.", "Clock's running."]),
        (&["", "...", "Hello?", "...is this on?"], &["...", "Please.", "It's so quiet here."]),
    ],
    [
        (&["", "We greet you.", "You are welcome with us.", "Our mornings are good.", "Both of us are pleased.", "Calms to you."], &["Our patiences are long.", "May your silences be good.", "We have times.", "You are heard."]),
        (&["", "We hear you.", "Your words are received.", "We have listened.", "One moment. Now.", "Noted, by both of us."], &["This is exact.", "Our certainties are high.", "We do not hurry.", "That is our word."]),
        (&["", "Be still.", "We say this once.", "You have made errors.", "We are not angry.", "Consider this well."], &["Our regrets are ready.", "We have counted your guns.", "It will be brief.", "Choose with cares."]),
        (&["", "...", "We speak softly.", "Is somebody there?"], &["...", "The darks are large.", "We wait."]),
    ],
    [
        (&["", "Greetings.", "Contact confirmed.", "Hello. This is a greeting.", "Your arrival is welcome.", "Good day, visitor."], &["This concludes the welcome.", "I am curious about you.", "Questions are permitted.", "Your ship is interesting."]),
        (&["", "Acknowledged.", "Statement follows.", "Your request was parsed.", "Processing complete.", "Answer:"], &["Confidence: high.", "End of statement.", "I have no further data.", "Please confirm."]),
        (&["", "Attention.", "This is a warning.", "Logic is against you.", "Compute your chances.", "Notice."], &["This is not a threat. It is arithmetic.", "Reply within ten seconds.", "I would regret the waste.", "No error is possible."]),
        (&["", "...", "Low power mode.", "Is this signal received?"], &["...", "Battery: 2 percent.", "Repeating soon."]),
    ],
];

/// Kinds of lines.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Say {
    Station, Trader, Police, Pirate, Military, Wreck, DockYes, DockNo, Board, Fuel, FuelGift, FuelNo, Help, NoNews, Bye, Offer, Sold, Cheaper, Firm, NoSale, Escort, EscortNo, Scared, Brave, Truce,
    Scan, Scanning, Clear, Found, Warn, Wanted, NoMistake, Paid, LawAttack, Demand, TollPaid, Less, NoMercy, Spare, BackDown, Mock, PirateAttack, Order, GoodGo, Fate, Thanks,
}
type Cores = [&'static [&'static str]; 3];

/// The heart of each kind of line, for Humans, the Augmented and Synthetics.
#[rustfmt::skip]
fn words(s: Say) -> (Tone, Cores) {
    use Tone::*;
    match s {
        Say::Station => (Warm, [
            &["{ship} control, {name} speaking. What do you need?", "This is {ship}. Coffee's hot, pads are cold.", "{ship} traffic here. You're on my screen.", "You've reached {ship}. State your business, please."],
            &["Here speak the voices of {ship}. What are your needs?", "{ship} sees you. Our doors are many.", "We are {name}, for {ship}. Your approaches are observed.", "This is {ship}. The traffics are light today."],
            &["This is {ship}. State your purpose.", "{ship} control, unit {name}. I am listening.", "You are in the space of {ship}. How can I assist?", "{ship} here. You are visitor 40,112 of this year."]]),
        Say::Trader => (Warm, [
            &["{name}, on the {ship}. Trading, or just lonely?", "This is the {ship}. Full hold, empty fridge.", "You're talking to the {ship}. What can I do for you?", "{ship} here. Nice to hear a voice that isn't mine."],
            &["We are {name}. The {ship} carries goods and patience.", "The {ship} hears you. We trade in fairnesses.", "We are the {ship}. Our holds are open to talks.", "Here is {name}, twice. What are your wishes?"],
            &["Merchant unit {name}, vessel {ship}. Do you wish to trade?", "This is the {ship}. I carry goods and one question for you.", "{ship} here. I exchange things for other things. It is a good job.", "I am {name}. Trade is the politest form of physics."]]),
        Say::Police => (Plain, [
            &["Patrol {ship}. Everything all right over there?", "Officer {name}, on patrol. Quiet shift so far.", "This is patrol {ship}. You're clean, just saying hello.", "{name}, system patrol. Keep your transponder on, please."],
            &["We are the watch, {name} and {name}. Your papers are in orders.", "Patrol {ship}. The peaces are kept here.", "The watch greets you. We see no faults.", "We are {name}. Our eyes are on these lanes."],
            &["Patrol unit {name}. You are not under suspicion at present.", "Vessel {ship}, law enforcement. Your record is short and tidy.", "I am the patrol. Crime here is down four percent.", "Patrol {ship}. State whether you are in difficulty."]]),
        Say::Pirate => (Plain, [
            &["Relax. I'm not working today.", "{ship} here. You saw nothing, I saw nothing.", "Guns are cold, friend. Keep yours that way.", "Name's {name}. You don't look rich enough to bother with."],
            &["Our hungers are small today. Speak.", "We are {name}. Today we only drift.", "The {ship} is at rest. Let us both have luck.", "We take nothing from you. For the presents."],
            &["I am off duty. Theft resumes tomorrow.", "This is the {ship}. You are below my threshold of interest.", "Unit {name}, independent. My weapons are idle.", "Your cargo has been appraised. I decline it."]]),
        Say::Military => (Plain, [
            &["Warship {ship}. State your business, Commander.", "{name}, commanding. Keep your distance and we'll get along.", "This is {ship}. You're close to a formation. Go ahead.", "Fleet channel. Make it short, please."],
            &["We are the shield, vessel {ship}. Speak.", "{name}, of the guard. Our watches are long. Be brief.", "The {ship} hears you. Keep your distances.", "We hold this place. What are your intents?"],
            &["Warship {ship}. You have thirty seconds of my attention.", "Defence unit {name}. Your course is tolerated.", "This vessel is armed. That is information, not a threat.", "{ship}, on station since 9,004 days. Report."]]),
        Say::Wreck => (Faint, [
            &["...anyone... this is the {ship}... power's nearly gone...", "Automatic message. {ship}. Hull open. Crew: unknown.", "Mayday, {ship}. Still {name} here. Only {name}.", "...hear me? It's cold on the {ship}. Please."],
            &["...the {ship}... one of us still speaks...", "We were {name}. We are now fewer.", "This is the {ship}. Our airs are thin. Our hopes also.", "Automatic voice of the {ship}. The other voices have stopped."],
            &["Vessel {ship}. Function at four percent. I would like more.", "Distress. I am {name}. Parts of me do not answer.", "This is the {ship}. I have been counting to stay awake.", "Beacon of {ship}. Repair estimate: 340 years, unaided."]]),
        Say::DockYes => (Plain, [
            &["You're cleared for pad {pad}. Come in on the {side} side, nice and slow.", "Pad {pad} is yours. Follow the {side} lights.", "Docking granted, pad {pad}. Approach from the {side} side.", "Pad {pad}, {side} side. Keep it under ninety, please."],
            &["Pad {pad} is open for you. The {side} lights are yours.", "We give you pad {pad}. Come by the {side} side, in calms.", "Your dockings are granted. Pad {pad}, {side} approach.", "Pad {pad} awaits. Let your speeds be small. {side} side."],
            &["Pad {pad} assigned. Approach vector: {side} side.", "Docking permitted. Pad {pad}. Maximum speed ninety.", "Pad {pad} is vacant and has been cleaned. Use the {side} side.", "Permission granted: pad {pad}, {side} corridor. Do not improvise."]]),
        Say::DockNo => (Hard, [
            &["Docking denied. You know why.", "No pad for you, not with that record.", "Request refused. Sort out your trouble first.", "The doors stay shut for you. Sorry. Not very sorry."],
            &["Our doors are closed to you. Mend your debts.", "No pads for you. The refusals are final today.", "We cannot let you in. Your names are on lists.", "Dockings are not given to you."],
            &["Request denied. Your file explains it in 14 pages.", "No pad is assigned to you. All pads agree.", "Docking refused. Restore your standing first.", "Access denied. The door has been informed."]]),
        Say::Board => (Plain, [
            &["Sending you the board. Somebody always needs something.", "Here's the list. The good ones go fast.", "Work? Plenty. Have a look.", "Board's coming through. Read the small print."],
            &["We send you the works that wait.", "Here are the wishes of many. Choose one.", "The board is yours. The pays are fair.", "These are our needs, in order of worries."],
            &["Task list transmitted. Sorted by urgency.", "Here are 1 or more problems. Please solve them.", "Contracts attached. Each has been checked for lies.", "Work exists. I am sending it."]]),
        Say::Fuel => (Plain, [
            &["Drone's on its way with the hose. Usual price.", "Fuel coming out to you. Hold still.", "One drone, one hose, full tank. Don't move.", "Sending fuel. Please don't smoke. Old joke."],
            &["A drone brings you fuels. Hold your place.", "The fuels are on their ways.", "We fill you. Stay in stillness.", "Our drone knows your valves. Trust it."],
            &["Fuel drone launched. Remain stationary.", "Refuelling scheduled for now.", "The drone is small and sincere. Do not shoot it.", "Fuel transfer approved at the standard rate."]]),
        Say::FuelGift => (Warm, [
            &["Sure, I can spare a bit. Pass it on some day.", "Been dry myself once. Here, take some.", "Bring your valve around. No charge.", "It isn't much, but it'll get you a jump."],
            &["Our tanks are more than full. Take a part.", "We share fuels, as one shares fires.", "A little of ours is now yours.", "Take it. Emptiness is for the spaces outside."],
            &["I have a surplus. You have a deficit. This is easy.", "Transfer approved. The cost is one kind thought.", "Take 20 percent. I calculated that I will not miss it.", "Helping you delays me by four minutes. Acceptable."]]),
        Say::FuelNo => (Plain, [
            &["Sorry, I'm running on fumes myself.", "Can't do it. I've got a long way home.", "No fuel to spare. Try a star, they're full of it.", "Wish I could. The boss counts every drop."],
            &["Our own tanks are thin. We are sorry, both.", "We cannot. Our ways are still long.", "There are no spare fuels with us.", "Not today. Seek a warm star."],
            &["Negative. My reserve is exactly sufficient.", "I decline. My route tolerates no loss.", "No surplus exists. I looked twice.", "Regrettably, no. Yellow stars are free of charge."]]),
        Say::Help => (Plain, [
            &["Hang on. Help is on the way.", "We're coming. Keep moving.", "Sending ships to you now. Stay alive.", "Got your position. Two minutes."],
            &["Our ships turn towards you. Hold.", "Helps are coming. Endure.", "We come. Keep your shields up.", "You are not alone. Count to ninety."],
            &["Assistance dispatched. Survive until it arrives.", "Help is 94 seconds away. I suggest evasion.", "Your problem is now our problem.", "Intercept calculated. Units are moving."]]),
        Say::NoNews => (Plain, [
            &["Not for your ears, Commander.", "Nothing I'd tell you.", "Weather's fine. That's all you get.", "Ask somebody who likes you."],
            &["We keep our knowings from you.", "There are things. You will not hear them.", "Our trusts in you are few.", "Ask us again when you are kinder."],
            &["That information requires better standing.", "I know several things. I decline to share them.", "Your file suggests silence.", "Access to gossip denied."]]),
        Say::Bye => (Plain, [
            &["Safe trip.", "See you around.", "{ship} out.", "Clear skies, Commander."],
            &["Go in quiets.", "Our ways part. It is good.", "The {ship} returns to silences.", "May your stars be near."],
            &["Conversation complete.", "Channel closing. It was adequate.", "Farewell. I will remember this exactly.", "{ship} ends transmission."]]),
        Say::Offer => (Plain, [
            &["I've got {amount} t of {good}. {price} credits for the lot.", "{amount} tonnes of {good}, {price} cr. Fair price, that.", "How about {good}? {amount} t, {price} credits.", "Tell you what: {amount} t of {good} for {price} cr."],
            &["We offer {amount} t of {good}. The price is {price} cr.", "{amount} t of {good}, for {price} credits. The qualities are good.", "Our {good} could be yours. {amount} t, {price} cr.", "For {price} cr we part from {amount} t of {good}."],
            &["Offer: {amount} t of {good}. Price: {price} cr.", "I propose {amount} t of {good} against {price} credits.", "Available: {good}, {amount} t. Cost: {price} cr. Defects: none.", "{price} cr buys {amount} t of {good}. I consider this fair."]]),
        Say::Sold => (Plain, [
            &["Done. Crates are coming over.", "Pleasure doing business.", "Sold. Open your hold.", "Deal. Don't drop it."],
            &["We are both content. All of us.", "The goods cross over. Care for them.", "So it is traded. Our thanks are yours.", "Open your holds. It comes."],
            &["Exchange complete. Both sides gained. Remarkable.", "Transfer begins. Please count along.", "Sold. I will miss it briefly.", "Agreement recorded. Open your cargo door."]]),
        Say::Cheaper => (Plain, [
            &["Fine. {price} credits, and that hurts.", "You drive a hard one. {price} cr.", "Because it's you: {price}.", "{price} cr, last word, and you owe me a beer."],
            &["We yield a little. {price} cr.", "One of us says {price}. The other sighs.", "Let it be {price} credits, for friendships.", "{price} cr. Our margins weep softly."],
            &["Counter-argument accepted. New price: {price} cr.", "Recalculated: {price} credits.", "I had expected this. {price} cr.", "Your objection has merit worth the difference. {price} cr."]]),
        Say::Firm => (Plain, [
            &["No can do. {price} credits, take it or leave it.", "I've got mouths to feed. {price}.", "{price} cr. I don't haggle before dinner.", "That is the friendly price already. {price}."],
            &["The price is the price. {price} cr.", "We cannot go lower. {price} cr, in all fairnesses.", "Both of us say no. {price} credits.", "It stays {price}. We are sorry, evenly."],
            &["Negative. {price} cr is already optimal.", "The number is correct. It is {price}.", "I do not haggle. I have tried it. {price} cr.", "Price confirmed: {price} credits."]]),
        Say::NoSale => (Plain, [
            &["No harm done. Somebody will want it.", "Suit yourself.", "Your loss, friend.", "Fair enough."],
            &["Then it stays with us. Good.", "We keep it. There are no hurts.", "As you wish. The next port is hungry.", "Not all talks are trades."],
            &["Refusal noted without resentment.", "Understood. The goods do not mind.", "Then nothing changes. That is also a result.", "Transaction cancelled."]]),
        Say::Escort => (Warm, [
            &["Two are safer than one. I'll stay on your wing.", "Sure, lead the way.", "I'm heading that way anyway. Let's go.", "Gladly. It's been a lonely run."],
            &["We fly with you. So we are three.", "Our ways can be one way, for a time.", "We take your left side. Lead.", "Together is good. Our courses are joined."],
            &["Formation improves survival by 31 percent. I agree.", "I will follow you. Please fly predictably.", "Joint course accepted.", "Company is inefficient. I would like to try it."]]),
        Say::EscortNo => (Plain, [
            &["Can't, I'm on a schedule.", "Sorry, wrong direction.", "Not this time. You'll be fine.", "I've got my own route to keep."],
            &["Our ways differ. We are sorry.", "We are promised elsewhere.", "Not today. Your roads are yours.", "We must refuse, kindly."],
            &["Our routes diverge. I checked for alternatives.", "Negative. I am expected elsewhere in 1,204 seconds.", "I decline. It is not personal.", "My schedule contains no gap of your size."]]),
        Say::Scared => (Plain, [
            &["Okay! Okay. It's yours. Don't shoot.", "Take it. Just let us go.", "Cargo's out. We've got families here.", "You win. Crates are floating. Please."],
            &["Take it. Our lives are more than goods.", "It is released. Let us leave in one piece. In two.", "We give it. Our fears are real.", "The goods are yours. The shames also."],
            &["Cargo released. I value continued existence.", "I comply. You have been recorded.", "Take it. Matter can be replaced.", "The crates are yours. The police have a copy of this."]]),
        Say::Brave => (Hard, [
            &["Not a chance. Patrol's already on the line.", "You picked the wrong ship today.", "I've been robbed by better people than you.", "Over my dead reactor."],
            &["We refuse. Others are listening.", "Our answers are no, and no.", "You will take nothing from us but shots.", "The watch has our voices already."],
            &["Refused. Your position has been sent to the patrol.", "Your demand contains an error: me.", "No. I am insured, and I am armed.", "Violence was your choice. I have noted the time."]]),
        Say::Truce => (Plain, [
            &["Fine. Weapons cold. Let's both go home.", "Truce, then. Keep your hands where I can see them.", "All right. Nobody saw anything.", "Good. I hate getting shot at."],
            &["Let there be peaces. We go.", "Our guns sleep. Let yours sleep too.", "It is forgiven, by one of us. The other needs time.", "So be it. Enough of fires."],
            &["Ceasefire accepted. This is more efficient.", "Weapons offline. Thank you for reconsidering.", "Agreed. The damage will be invoiced.", "Hostilities concluded. How did they begin?"]]),
        Say::Scan => (Plain, [
            &["Routine check. Hold still while we scan your hold.", "Officer {name}. Mind if we take a look inside?", "Spot check, Commander. It takes a minute.", "Patrol {ship}. We'd like to scan you, please."],
            &["We wish to see your holds. Permit it.", "A small looking, no more. Hold your place.", "The watch asks for your opennesses. We will scan.", "We look into every ninth ship. You are nine."],
            &["Inspection requested. Please remain stationary.", "You have been selected at random. I selected the randomness.", "Query: may I scan your cargo?", "A scan is required. It does not hurt."]]),
        Say::Scanning => (Plain, [
            &["Thanks. Scanning now, don't touch the engine.", "Good. Give it a minute.", "Hold her steady. Almost there.", "Appreciate it. Scan's running."],
            &["Our thanks. We look now.", "Be still. The looking begins.", "It is quick. We see much at once.", "Your trusts are noted. Scanning."],
            &["Scan in progress. You may think of something pleasant.", "Thank you. Reading your cargo now.", "Scanning. Please do not rearrange anything.", "Consent recorded. Analysis running."]]),
        Say::Clear => (Plain, [
            &["You're clean. On your way.", "Nothing to see. Thanks for your time.", "All good, Commander. Safe trip.", "Clean as a whistle. Off you go."],
            &["Your holds are honest. Go in peaces.", "We found no wrongs. You may leave.", "All is in orders. Our thanks.", "You are clear, and so are we."],
            &["Scan complete. No violations. Well done.", "You are lawful. Continue.", "Result: nothing. The best result.", "Inspection closed. You may proceed."]]),
        Say::Found => (Hard, [
            &["And what is that behind the second wall? You're in trouble.", "That cargo is illegal here. Engines off.", "You should have thrown that out earlier.", "Contraband. I really hoped you were clean."],
            &["We see things that may not be here. You owe.", "Your holds tell other stories than you.", "There are wrongs in your crates.", "This is forbidden among us. You are held."],
            &["Violation found. I am disappointed by 12 percent.", "Your cargo list and your cargo disagree.", "Prohibited goods detected. Comply.", "Illegal items confirmed. Explain, then pay."]]),
        Say::Warn => (Hard, [
            &["That wasn't really a question, Commander.", "People with nothing to hide don't say no.", "I'll ask once more. Hold still for the scan.", "Refuse again and I have to treat you as hostile."],
            &["Your refusals make shadows. We ask again.", "We will ask twice. This is twice.", "Do not make us enemies. Permit the scan.", "One no is a word. Two are a deed."],
            &["Refusal raises suspicion to 88 percent. Reconsider.", "Please choose again. Choose better.", "I must repeat the request. I may not repeat it twice.", "Non-compliance has a procedure. You would not enjoy it."]]),
        Say::Wanted => (Hard, [
            &["There's a price on your head. Cut your engines.", "Officer {name}. You're wanted here. Pay or be boarded.", "We've got your face on the wall, Commander.", "Patrol {ship}. You have an open bounty. Settle it."],
            &["Your debts are known to us. Settle them.", "We have your names and your deeds. Stop.", "The watch has sought you. Now you are found.", "You owe the peaces here. Pay, or be taken."],
            &["Identity confirmed. You are wanted. Submit.", "You have an unpaid bounty. This is the reminder.", "Your record contains crimes. Correct this.", "Stop. The law applies to you as well. I checked."]]),
        Say::NoMistake => (Hard, [
            &["Funny, they all say that. Pay up.", "The only mistake was coming here.", "Your ship, your number, your bounty.", "Tell it to the judge, or pay now."],
            &["There are no mistakes. We checked with both minds.", "The records are clear. You are you.", "We would like to believe you. We do not.", "Your denials change no numbers."],
            &["Error rate of this record: zero.", "I considered the possibility for a full second. No.", "The mistake was yours, and it is documented.", "Denial noted under 'denials'. Pay."]]),
        Say::Paid => (Plain, [
            &["That settles it. Stay out of trouble.", "Paid in full. You're free to go.", "Right, record's clean. Keep it that way.", "Thanks. Now I can take your picture down."],
            &["The debts are gone. Begin again.", "Your names are clean. Keep them so.", "It is settled, and we forget. Mostly.", "Paid. The peaces are whole again."],
            &["Payment received. You are now law-abiding.", "Balance: zero. A beautiful number.", "Your bounty has been deleted. Please do not refill it.", "Settled. My opinion of you has been updated."]]),
        Say::LawAttack => (Hard, [
            &["Have it your way. Weapons free.", "All units, target is running. Open fire.", "You had your chance.", "That's it. Take them down."],
            &["Then our words are over.", "We are sorry for what now follows.", "So you choose. We fire.", "The watch strikes. Remember that we asked."],
            &["Negotiation failed. Opening fire.", "Force authorised. Recording begins.", "Your decision has been processed. Firing.", "Compliance will now be produced."]]),
        Say::Demand => (Hard, [
            &["{toll} credits, or {share} tonnes of cargo. You choose.", "This lane costs {toll} cr today. Or {share} t from your hold.", "Nice ship. Keep it for {toll} credits.", "Pay {toll}, or drop {share} t. Then everybody goes home."],
            &["Our hungers are {toll} credits wide. Or {share} t.", "Give {toll} cr and keep your airs.", "We take {toll} cr, or {share} t of goods. Nothing more.", "You may pass for {toll} credits. We are fair thieves."],
            &["Transfer {toll} cr or release {share} t of cargo.", "Your ship is worth more than {toll} credits. Do the sum.", "I am stealing from you. The amount is {toll} cr.", "Options: {toll} cr, {share} t of cargo, or damage."]]),
        Say::TollPaid => (Plain, [
            &["Smart. You never saw us.", "Pleasure robbing you.", "See? Nobody got hurt.", "That'll do. Off you go."],
            &["Our hungers are quiet. Go.", "You are wise, and lighter.", "It is enough. We were never here.", "We thank you for your losses."],
            &["Payment accepted. Theft complete.", "You have chosen correctly. Leave.", "Thank you. Violence was the more expensive option.", "Amount verified. You may keep the rest."]]),
        Say::Less => (Hard, [
            &["All right, {toll} credits. I'm getting soft.", "Bad week, huh? Make it {toll}, or {share} t.", "Fine, {toll}. Don't tell the others.", "I like you. {toll} cr. That's how much I like you."],
            &["One of us has pities. {toll} cr.", "We can live with {toll}, or {share} t.", "Your words were good. {toll} credits, then.", "Less, then: {toll} cr. Our mercies end there."],
            &["Discount granted: {toll} cr.", "Your argument was worth something. New sum: {toll}.", "Revised demand: {toll} cr or {share} t.", "I accept {toll} credits. Speak less."]]),
        Say::NoMercy => (Hard, [
            &["Nice try. No.", "I've heard sadder ones today.", "Talking time's over.", "Save it for your diary."],
            &["Your words are pretty. They are not enough.", "We listened, twice. No.", "Our ears are full. Decide.", "No. Both of us say it."],
            &["Emotional appeal received. Effect: none.", "Your story has three errors. No.", "Declined. Decide now.", "Speech does not change the numbers."]]),
        Say::Spare => (Plain, [
            &["Ah, get out of here before I change my mind.", "You remind me of my sister. Go.", "Not worth the ammo. Fly on.", "Forget it. Today's your lucky day."],
            &["We let you go. Do not ask us why.", "One of us was once like you. Pass.", "Go. Our hands are tired of this.", "There are better hungers. Leave us."],
            &["Reclassified: not prey. Leave.", "I find that I do not want to. How odd. Go.", "You are released. This will confuse my records.", "Mercy costs me 40 credits. Accepted."]]),
        Say::BackDown => (Plain, [
            &["Whoa, easy. Wrong ship. We're leaving.", "Okay, okay. Big guns. Got it.", "Didn't see those. Have a nice day.", "Forget we called."],
            &["We see your strengths. We turn away.", "Our eyes were bigger than our guns. We go.", "Peaces. We were only asking.", "This hunt ends. Our bows."],
            &["Reassessment complete. I am leaving.", "Your weapons are a convincing argument.", "I withdraw the demand and myself.", "Odds updated. Goodbye."]]),
        Say::Mock => (Hard, [
            &["With that little thing? Boys, open fire.", "Oh, I'm shaking. Get them.", "Cute. Wrong answer.", "I've seen toasters with better guns."],
            &["You bark. We bite.", "Your threats are small. Our answers are not.", "We looked. We are not afraid.", "So you have chosen the hard ways."],
            &["Bluff detected. Firing.", "Your weapons were measured. I laughed. It was my first time.", "Threat level: decorative.", "That was arithmetic, done badly."]]),
        Say::PirateAttack => (Hard, [
            &["Your funeral. Light them up.", "Then we take it off the wreck.", "Wrong answer.", "Have it your way. Fire!"],
            &["Then we take what remains.", "So it will be fires.", "We had hoped for better from you.", "Your ends are near. We are sorry."],
            &["Proceeding to option three.", "Salvage begins shortly after you end.", "Then I will collect the pieces.", "You have selected damage."]]),
        Say::Order => (Hard, [
            &["You're not welcome here. Turn around.", "Restricted space for you. Leave now.", "Change course, or we change it for you.", "This is {ship}. You've got one minute to leave."],
            &["Go from here. We ask it only now.", "These spaces are closed to you. Turn.", "The guard does not want you near.", "Take your ways elsewhere. The {ship} watches."],
            &["You are inside a forbidden zone. Correct this.", "Leave. Every direction but this one is available.", "Withdraw. The {ship} has a firing solution.", "Your presence is an error. Remove it."]]),
        Say::GoodGo => (Plain, [
            &["Good choice. Keep going.", "We'll be watching until you're gone.", "Smart. Don't come back too soon.", "Copy. Holding fire."],
            &["It is well. Go further.", "Our guns lower. Your ways are open.", "You turn. We are glad, in part.", "Good. Let distances grow."],
            &["Course change confirmed. Weapons on standby.", "Correct. Continue being elsewhere.", "Compliance appreciated.", "You are becoming smaller. Good."]]),
        Say::Fate => (Faint, [
            &["Reactor went. Then the lights. Then it got quiet.", "Pirates. They took the cargo and the heating.", "Something hit us. The sensors say nothing did.", "I turned the key, same as every day. And bang."],
            &["We flew as many. Then there were fires.", "They came from the suns. We did not see them.", "Our engines slept and did not wake.", "One of us saw it. That one does not speak now."],
            &["Cause: impact. Cause of the impact: absent.", "I was attacked. I had prepared a speech for peace.", "A valve failed. It had been certified for 900 years.", "There are 11 seconds missing. After them I was like this."]]),
        Say::Thanks => (Faint, [
            &["Thank you. Oh, thank you.", "You're really there. Okay. Okay.", "I'll put the kettle on. If it still works.", "Hurry. And thanks."],
            &["Our thanks are more than our words.", "You come. Then we were not wrong to wait.", "We will hold. We have hopes again.", "Bring warmth. We have missed it."],
            &["Gratitude. The word is exact.", "I will stay awake until then.", "Help was improbable. Thank you for existing.", "I will leave a light on. I have one left."]]),
    }
}

// --- News and rumours ---

#[rustfmt::skip]
const NEWS: [(&[&str], &[&str], &[&str]); 3] = [
    (&["Dockworkers", "Freight crews", "The miners", "Two colonies", "Harbour clerks", "Local farmers"],
     &["want longer breaks", "found a lost cargo pod", "ask for more patrols", "opened a new workshop", "are short of spare parts", "counted a record harvest"],
     &["and got it in writing.", "for the third time this year.", "and nobody knows who pays.", "says the morning bulletin.", "after nine days of talks."]),
    (&["The clinics", "Our gardens", "Two thousand pairs", "The long ships", "The listeners", "Our youngest pilots"],
     &["report good healths", "have moved to warmer orbits", "ask for more silences", "share a new memory", "wait for medicines", "have learned an old song"],
     &["and we are glad, twice.", "since the last tides.", "so say our quiet voices.", "and there is no worry in it.", "It is only news."]),
    (&["Shipyard nine", "The archive", "A survey fleet", "The central foundry", "A maintenance unit", "The assembly of minds"],
     &["has finished ahead of time", "has corrected 41 errors", "requests more ore", "has discovered boredom", "has published a proof", "has voted on a colour"],
     &["Result: satisfactory.", "Causes are being studied.", "No action is required.", "Visitors are permitted.", "This is reported without opinion."]),
];

#[rustfmt::skip]
const RUMOURS: [(&[&str], &[&str]); 3] = [
    (&["A miner swears", "My cousin says", "They say", "Heard it at the bar:", "Don't laugh, but", "An old hand told me"],
     &["there's a light out there that keeps its distance.", "a ship came back with one more on board than it left with.", "somebody heard a tone on the empty band, every 41 seconds.", "there are doors standing in the open on some dead worlds.", "wrecks near black holes still answer the radio.", "a freighter was delivered twice, on two worlds, on one day.", "smugglers pile three flat stones where they bury things."]),
    (&["Our listeners say", "We have heard", "It is told in the long ships that", "One of us dreamt that", "The older halves whisper", "In the gardens they say"],
     &["there are shadows that fall towards the suns.", "some silences have edges.", "a third voice speaks in some pairs.", "lamps burn in the nebulae, in rows.", "a comet carried a straight line in its ices.", "the deep wells keep the voices of the lost ones.", "empty worlds have lights, when nobody looks."]),
    (&["Unverified:", "Probability 12 percent:", "A probe reports that", "I cannot explain why", "Three units agree that", "Filed under 'unlikely':"],
     &["one signal arrives from every direction at once.", "a rock is never quite where it is measured.", "the last census counted one ship too many.", "old guns still protect convoys that no longer exist.", "41 seconds are missing from several archives.", "some objects always show the same side.", "a retired mind has begun to dig, and will not say why."]),
];

fn news(f: Faction, rng: &mut Rng) -> String {
    let (who, what, end) = NEWS[f as usize];
    let (who, what, end) = (rng.pick(who), rng.pick(what), rng.pick(end));
    // An ending with a capital letter is a sentence of its own
    let gap = if end.starts_with(char::is_uppercase) { ". " } else if ["and", "says", "so"].iter().any(|w| end.starts_with(w)) { ", " } else { " " };
    cut(&format!("{who} {what}{gap}{end}"))
}

fn rumour(f: Faction, rng: &mut Rng) -> String {
    let (who, what) = RUMOURS[f as usize];
    cut(&format!("{} {}", rng.pick(who), rng.pick(what)))
}

/// Something that sounds like an answer.
fn strange(heard: &str, rng: &mut Rng) -> String {
    const A: [&str; 14] = ["we are the inside of the distance", "you were docked. you will be docked", "nine. nine. not yet", "the door is on your side", "you have been here longer than you know", "open is a kind of closed", "do not count. we count", "your light arrived before you", "there is one more of you", "hold. hold. held", "this is where you said it", "the quiet one is listening", "it was warm here", "you are heard in the wrong order"];
    const B: [&str; 12] = ["again", "41", "turn left", "not that one", "thank you for the shadow", "the number is correct", "you dropped this", "it does not hurt the ship", "later was better", "keep the small one", "we kept your place", "is this your voice"];
    let t = match rng.below(5) {
        // The player's own words, back to front
        0 if !heard.is_empty() => {
            let w: Vec<String> = heard.split_whitespace().rev().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()).collect();
            format!("{} ... {}", w.join(" "), rng.pick(&B))
        }
        1 => {
            let n: Vec<String> = (0..5 + rng.below(5)).map(|_| rng.pick(&["41", "41", "9", "11", "0", "40", "1"]).to_string()).collect();
            format!("{} ... {}", n.join(" "), rng.pick(&B))
        }
        2 => format!("{} ... {}", rng.pick(&B), rng.pick(&A)),
        3 => format!("{} ... ... {}", rng.pick(&A), rng.pick(&B)),
        _ => format!("... {} ...", rng.pick(&A)),
    };
    cut(&t)
}

// --- Background radio ---

#[rustfmt::skip]
const SHIPS: [(&[&str], &[&str]); 3] = [
    (&["Long", "Second", "Old", "Bright", "Northern", "Patient", "Lucky", "Morning"], &["Ferry", "Harvest", "Meridian", "Lantern", "Heron", "Promise", "Anchor", "Ellen"]),
    (&["Both", "Quiet", "Warm", "Shared", "Early", "Two", "Golden", "Gentle"], &["Tides", "Voices", "Gardens", "Hands", "Rivers", "Winters", "Seeds", "Returns"]),
    (&["Exact", "Prime", "Finite", "Lucid", "Open", "Seventh", "Stable", "Curious"], &["Vector", "Proof", "Interval", "Lattice", "Remainder", "Theorem", "Constant", "Question"]),
];

/// Who speaks: `#` becomes the name of a ship.
type Radio = &'static [(&'static str, &'static str)];

#[rustfmt::skip]
const BY_PLACE: [Radio; 9] = [
    &[("#", "Anybody else seeing dust on the main lane?"), ("Lane control", "Lane three is slow. Lane four is empty and just as long."), ("#", "Eleven hours to go. I have run out of songs."), ("#", "Whoever is behind me, you can overtake. I'm eating."),
      ("Lane control", "Keep two ship lengths apart. Your own, not the shorter one."), ("#", "My autopilot and I are no longer speaking."), ("Navigation service", "All beacons working. This is worth a message."), ("#", "Does anybody know a word with nine letters for 'nothing'?")],
    &[("Pad control", "Pad seven is free. Pad seven is not free. Wait."), ("Pad control", "Whoever parked across two pads, please come back."), ("#", "Requesting docking for the third time, with feeling."), ("Tug service", "Slow is smooth. Smooth is cheaper."),
      ("Harbour office", "Lost: one glove, left, size ten. Found: nine gloves, all right."), ("#", "Is the canteen still open? Asking for a crew of six."), ("Customs", "Have your lists ready. The real ones."), ("Pad control", "Welcome back. You still owe us a fender.")],
    &[("Weather service", "Storms on the night side. Pretty from above, less so below."), ("Orbit control", "You are eleven kilometres low. The planet has noticed."), ("#", "Best view on the whole route, and I am on washing-up duty."), ("Shuttle", "Going down with forty passengers and one goat."),
      ("Orbit control", "Old satellite crossing at nine degrees. It has right of way."), ("#", "Coming around the dark side. Talk to you in twenty."), ("Ground station", "We can see your lights from here. The children are waving."), ("Survey team", "Whatever lives in lake four has eaten the sensor. Send another.")],
    &[("Solar watch", "Quiet surface, small flares. Keep the shutters half closed."), ("#", "Scooping. If I stop talking, I am busy sweating."), ("Solar watch", "Large spot turning towards us. Expect static."), ("#", "Tank full, paint gone. Fair trade."),
      ("Star diver", "Deep pass in two minutes. Somebody tell my insurance."), ("#", "It is a dry heat, they said."), ("Solar watch", "Radiation above normal. So is our pay, for once.")],
    &[("Survey post", "Our clock is behind yours again. Happy birthday, if we missed it."), ("#", "I can see the back of my own ship. I need a new antenna there."), ("Survey post", "Do not follow the light. It is not going anywhere."), ("Unknown sender", "...is it still Tuesday up there..."),
      ("Survey post", "Tidal warning. If your feet feel long, climb."), ("#", "Something down there still has its lamp on."), ("Survey post", "We lost a probe today. We will be losing it for years.")],
    &[("Gas farmer", "Nets out from marker two to marker nine. Go around, please."), ("#", "I can't see my own bow. Horn every two minutes."), ("#", "That horn was not mine."), ("Gas farmer", "Good harvest today, and something heavy in net four."),
      ("Rescue post", "If you are lost in the gas: stop. We find things that stop."), ("#", "It is all pink out here. Nobody told me about the pink."), ("Unknown sender", "...one lamp, two lamps, three...")],
    &[("Traffic control", "Welcome. Please move away from the arrival point, others follow."), ("Traffic control", "New arrival, your transponder is upside down. Do not ask me how."), ("#", "Out of the tunnel with everything still attached. A good day."), ("#", "Is this the right system? Somebody say yes."),
      ("Traffic control", "Clock correction for new arrivals: plus three seconds."), ("Beacon", "You have arrived. You have arrived. You have arrived."), ("#", "I hate jumps. My ears arrive a minute after me.")],
    &[("Ground crew", "Dust in the coffee again. It adds body."), ("Research post", "Ground temperature stable. Mood falling."), ("Prospector", "Dug nine metres. Found a tenth."), ("Ground crew", "Rover two is stuck beside rover one. Sending rover three."),
      ("Weather mast", "Wind rising. Visibility: your own boots."), ("Prospector", "There were tracks here this morning. Mine, I hope."), ("Research post", "Who moved the flag? It was on the other hill.")],
    &[("#", "Is anybody out there? It's only for a chat."), ("Relay buoy", "Nine messages waiting. All of them are test messages."), ("#", "Nothing on the sensors, nothing behind it either."), ("Unknown sender", "...forty, forty-one. One. Two..."),
      ("#", "I have been drifting so long that I named the fuel gauge."), ("Relay buoy", "Signal received. Source: none."), ("#", "Lights off for a while. You should see the stars from here.")],
];

#[rustfmt::skip]
const BY_FACTION: [Radio; 3] = [
    &[("#", "Tell my wife I'll be late. She'll say she knows."), ("Concord news", "The Concord council has postponed the meeting about delays."), ("#", "Who has a spare valve? I can pay in tomatoes."), ("Patrol", "Nothing to report. Reporting it anyway."),
      ("#", "Three more runs and the ship is mine. The front half, at least."), ("Mechanic", "It isn't broken. It's resting."), ("#", "My granddad flew this lane with a paper map."), ("Patrol", "To the ship with the loud music: louder, please."),
      ("Radio Concord", "And now the weather, for those who still have some."), ("#", "Traded my last coffee for a filter. I regret everything.")],
    &[("#", "Our mornings are calm. We wish the same to yours."), ("Covenant voice", "The gardens of the long ships are in bloom. Visit them."), ("#", "We disagreed about the course. We have taken both, in turns."), ("Watch", "All lanes are at peace. Our thanks to everyone, twice."),
      ("Covenant voice", "Nine new pairs were joined today. May they be patient."), ("#", "We are looking for our left glove. One of us has hidden it."), ("Healer", "Drink waters. Sleep. This applies to all halves."), ("#", "Somebody is singing in our memories. It is not unpleasant."),
      ("Watch", "Your lights are beautiful. They are also not permitted. Our regrets."), ("#", "We have arrived. We will be glad about it shortly.")],
    &[("#", "I have calculated the shortest way. I took the prettier one."), ("Axiom relay", "All systems nominal. One system happy."), ("#", "Query to all: what is the purpose of hats?"), ("Patrol unit", "Lane secure. I counted everything in it. 8,114."),
      ("Axiom relay", "A correction to yesterday's correction: it was correct."), ("#", "I passed a comet and said hello. It did not reply. I will try again."), ("Foundry", "Batch 77 is perfect. We have kept one flaw for study."), ("#", "Requesting a second opinion. My own, from a backup."),
      ("Patrol unit", "You are exceeding the limit by 0.2 percent. I admire the precision."), ("#", "I have been silent for nine years. Good morning.")],
];

/// A line of background radio: who speaks, and what is said.
pub fn chatter(place: Place, faction: Faction, rng: &mut Rng) -> (String, String) {
    let f = faction as usize;
    let (who, text) = match rng.below(20) {
        0..=9 => rng.pick(BY_PLACE[place as usize]),
        10..=16 => rng.pick(BY_FACTION[f]),
        17 | 18 => return ("News relay".into(), news(faction, rng)),
        _ => ("#", rng.pick(&["Say again? You are breaking up.", "Wrong channel. Sorry.", "Copy that.", "Safe travels, everyone.", "Radio check. One, two."])),
    };
    let who = if who == "#" { format!("{} {}", rng.pick(SHIPS[f].0), rng.pick(SHIPS[f].1)) } else { who.to_string() };
    (who, text.into())
}

// --- The log ---

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Channel { Local, Direct, Faction, Emergency, Unknown }

impl Channel {
    pub const ALL: [Channel; 5] = [Channel::Local, Channel::Direct, Channel::Faction, Channel::Emergency, Channel::Unknown];
    pub fn name(self) -> &'static str {
        ["Local", "Direct", "Faction", "Emergency", "Unknown"][self as usize]
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Message { pub channel: Channel, pub time: f64, pub who: String, pub text: String }

/// The last messages, oldest first.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Log { pub messages: VecDeque<Message> }

impl Log {
    pub const KEEP: usize = 40;
    const SAVED: usize = 10;

    pub fn push(&mut self, channel: Channel, time: f64, who: impl Into<String>, text: impl Into<String>) {
        self.messages.push_back(Message { channel, time: if time.is_finite() { time } else { 0.0 }, who: who.into(), text: text.into() });
        while self.messages.len() > Self::KEEP {
            self.messages.pop_front();
        }
    }
    /// The last ten messages on one line.
    pub fn encode(&self) -> String {
        let skip = self.messages.len().saturating_sub(Self::SAVED);
        let v: Vec<String> = self.messages.iter().skip(skip).map(|m| format!("{}|{:.0}|{}|{}", m.channel as usize, m.time, escape(&m.who), escape(&m.text))).collect();
        v.join(";")
    }
    pub fn decode(s: &str) -> Option<Log> {
        let mut log = Log::default();
        for part in s.trim().split(';').filter(|p| !p.is_empty()) {
            let v: Vec<&str> = part.split('|').collect();
            let &[channel, time, who, text] = v.as_slice() else { return None };
            let time = time.parse::<f64>().ok().filter(|t| t.is_finite())?;
            log.push(*Channel::ALL.get(channel.parse::<usize>().ok()?)?, time, unescape(who)?, unescape(text)?);
        }
        Some(log)
    }
}

/// Hides the characters that the save file uses itself.
fn escape(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars() {
        if c.is_ascii_control() || matches!(c, '%' | '|' | ';' | '=') { s += &format!("%{:02x}", c as u32) } else { s.push(c) }
    }
    s
}
fn unescape(t: &str) -> Option<String> {
    let mut parts = t.split('%');
    let mut s = parts.next()?.to_string();
    for p in parts {
        let code = u8::from_str_radix(p.get(..2)?, 16).ok().filter(u8::is_ascii)?;
        s.push(code as char);
        s += &p[2..];
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const SAYS: [Say; 46] = {
        use Say::*;
        [Station, Trader, Police, Pirate, Military, Wreck, DockYes, DockNo, Board, Fuel, FuelGift, FuelNo, Help, NoNews, Bye, Offer, Sold, Cheaper, Firm, NoSale, Escort, EscortNo, Scared, Brave, Truce,
         Scan, Scanning, Clear, Found, Warn, Wanted, NoMistake, Paid, LawAttack, Demand, TollPaid, Less, NoMercy, Spare, BackDown, Mock, PirateAttack, Order, GoodGo, Fate, Thanks]
    };
    fn contacts() -> Vec<Contact> {
        let mut v = vec![];
        for kind in Kind::ALL {
            for faction in Faction::ALL {
                for bits in 0..8 {
                    for standing in [-80, -30, 0, 40] {
                        v.push(Contact { kind, faction, hull: Hull::ALL[bits], name: "Patience of the Seventh".into(), person_name: "Maximiliane Oyelaran-Voss".into(), hostile: bits & 1 > 0, standing, wanted: bits & 2 > 0, player_stronger: bits & 4 > 0 });
                    }
                }
            }
        }
        v
    }
    fn good(t: &str) {
        assert!(!t.is_empty() && t.chars().count() <= LINE && t.is_ascii(), "{} {t}", t.len());
        assert!(!t.contains(['{', '}', '\n']) && !t.contains("  ") && t.trim() == t, "{t}");
    }

    #[test]
    fn every_kind_of_line_has_many_forms() {
        let names = [("name", "Maximiliane Oyelaran-Voss"), ("ship", "Patience of the Seventh"), ("pad", "38"), ("side", "starboard"), ("price", "28000"), ("good", "superconductors"), ("amount", "7"), ("toll", "2300"), ("share", "4")];
        let mut all = HashSet::new();
        for s in SAYS {
            let (_, cores) = words(s);
            for f in Faction::ALL {
                assert!(cores[f as usize].len() >= 4);
                for c in cores[f as usize] {
                    let mut t = c.to_string();
                    names.iter().for_each(|(k, n)| t = t.replace(&format!("{{{k}}}"), n));
                    good(&t);
                    assert!(all.insert((f as usize, *c)), "twice: {c}");
                }
                let mut rng = Rng(7);
                let v: HashSet<String> = (0..400).map(|_| speak(s, f, true, &names, &mut rng)).collect();
                v.iter().for_each(|t| good(t));
                assert!(v.len() >= 12, "{s:?} {f:?}: {}", v.len());
            }
        }
        println!("{} cores", all.len());
        for f in Faction::ALL {
            let mut rng = Rng(5);
            for make in [news, rumour] {
                let v: HashSet<String> = (0..900).map(|_| make(f, &mut rng)).collect();
                v.iter().for_each(|t| good(t));
                assert!(v.len() >= 40);
            }
        }
        for _ in 0..3000 {
            good(&strange("Send its signal back", &mut Rng(all.len() as u64)));
        }
    }

    #[test]
    fn no_talk_gets_stuck() {
        let mut rng = Rng(11);
        let mut acts = HashSet::new();
        for (n, c) in contacts().into_iter().enumerate() {
            for round in 0..40 {
                let mut t = Talk::open(c.clone(), (n * 100 + round) as u64);
                let mut turns = 0;
                while !t.over() {
                    good(t.line());
                    let o = t.options();
                    assert!((1..=8).contains(&o.len()) && o.iter().any(|o| o.cost == 0 && o.cargo == 0), "{c:?}");
                    assert!(o.iter().all(|o| o.label.len() <= 34 && o.label.is_ascii()));
                    let i = rng.below(o.len());
                    acts.insert(format!("{:?}", o[i].act));
                    let offer = t.offer;
                    let deals = t.choose(i, &mut rng);
                    assert_eq!(deals.iter().filter(|d| **d == Deal::End).count(), t.over() as usize);
                    assert!(!t.over() || deals.last() == Some(&Deal::End));
                    for d in &deals {
                        match d {
                            Deal::Trade { price, amount, .. } => assert!(*price == offer.price && *price > 0 && *amount > 0),
                            Deal::News(s) | Deal::Rumour(s) => good(s),
                            Deal::PayToll(n) => assert_eq!(*n, o[i].cost),
                            _ => {}
                        }
                    }
                    if deals.contains(&Deal::ScanRequest) && rng.chance(0.6) { t.scanned(rng.chance(0.5), &mut rng); }
                    turns += 1;
                    assert!(turns < 40, "{c:?}");
                }
                good(t.line());
                assert!(t.options().is_empty() && t.choose(0, &mut rng).is_empty());
            }
        }
        assert_eq!(acts.len(), 27, "{acts:?}");
    }

    #[test]
    fn game_can_tell_its_own_stories() {
        let c = contacts().into_iter().find(|c| c.kind == Kind::Station && c.standing == 0).unwrap();
        let mut t = Talk::open(c, 1);
        t.news = vec!["Strike at the foundry. ".repeat(20)];
        let i = t.options().iter().position(|o| o.act == Act::News).unwrap();
        let d = t.choose(i, &mut Rng(1));
        assert!(matches!(&d[..], [Deal::News(s)] if s.starts_with("Strike at") && s == t.line() && s.len() <= LINE));
        assert!(t.choose(99, &mut Rng(1)).is_empty() && !t.over());
    }

    #[test]
    fn chatter_is_varied() {
        let mut texts: Vec<&str> = BY_PLACE.iter().chain(&BY_FACTION).flat_map(|v| v.iter().map(|l| l.1)).collect();
        let n = texts.len();
        texts.sort();
        texts.dedup();
        assert!(texts.len() == n && n >= 80, "{n}");
        texts.iter().for_each(|t| good(t));
        let mut rng = Rng(2);
        for p in Place::ALL {
            for f in Faction::ALL {
                for _ in 0..100 {
                    let (who, text) = chatter(p, f, &mut rng);
                    good(&who);
                    good(&text);
                    assert!(who.len() <= 24 && !who.contains('#'));
                }
            }
        }
    }

    #[test]
    fn log_keeps_the_last() {
        let mut log = Log::default();
        for i in 0..100 {
            log.push(Channel::ALL[i % 5], i as f64, "A;b|c", format!("{i} = 5%\nü"));
        }
        assert_eq!(log.messages.len(), Log::KEEP);
        let line = log.encode();
        assert!(!line.contains(['\n', '=']));
        let back = Log::decode(&line).unwrap();
        assert_eq!(back.messages, log.messages.range(30..).cloned().collect::<VecDeque<_>>());
        assert_eq!(Log::decode(""), Some(Log::default()));
        for s in ["x", "9|1|a|b", "0|NaN|a|b", "0|1|a|%", "0|1|a|%zz", "0|1|a|%ü", "0|1|a"] {
            assert!(Log::decode(s).is_none(), "{s}");
        }
    }

    /// Prints some conversations to read: `cargo test samples -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn samples() {
        let mut rng = Rng(41);
        for c in contacts().into_iter().step_by(23) {
            let mut t = Talk::open(Contact { name: "Long Ferry".into(), person_name: "Ada Ruiz".into(), ..c }, rng.next());
            println!("--- {:?} {:?} {:?}\n  < {}", t.contact.kind, t.contact.faction, t.mood(), t.line());
            while !t.over() {
                let o = t.options();
                let i = rng.below(o.len());
                let d = t.choose(i, &mut rng);
                println!("  > {}\n  < {}   {:?}", o[i].label, t.line(), d.iter().filter(|d| !matches!(d, Deal::News(_) | Deal::Rumour(_))).collect::<Vec<_>>());
            }
        }
    }
}
