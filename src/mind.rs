//! What somebody is like. Every human and every augmented person has a temper, a habit of speech and something they love, all
//! of it made from their seed, so that they are the same person at every meeting. Machines keep their calm. Rules only.

use crate::kinds::Faction;
use crate::rng::{derive, Rng};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Temper { HotHead, Grump, Chatterbox, Shy, Cheerful, Nosy, Polite, Dreamer, ShowOff, Worrier, Joker, Stoic, Machine }

/// How they feel about somebody who stands in their way; each step has its own words.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fret { Asks, Annoyed, Angry }

/// Name, seconds of patience, warmth, talkativeness, speed on foot, chance to be reachable.
type Row = (&'static str, f32, f32, f32, f32, f32);
const TABLE: [Row; 13] = [
    ("Hot-headed", 1.0, 0.30, 0.45, 1.22, 0.55),
    ("Grumpy", 1.8, 0.15, 0.25, 0.92, 0.45),
    ("Talks too much", 4.5, 0.75, 1.00, 0.95, 0.80),
    ("Shy", 6.0, 0.45, 0.10, 1.05, 0.50),
    ("Cheerful", 5.0, 0.95, 0.65, 1.08, 0.70),
    ("Nosy", 3.5, 0.60, 0.80, 1.00, 0.75),
    ("Polite", 5.5, 0.70, 0.40, 0.97, 0.60),
    ("Dreamer", 7.0, 0.65, 0.35, 0.80, 0.35),
    ("Show-off", 2.2, 0.40, 0.75, 1.12, 0.65),
    ("Worrier", 2.8, 0.50, 0.55, 1.18, 0.70),
    ("Joker", 4.0, 0.80, 0.70, 1.02, 0.65),
    ("Stoic", 6.5, 0.35, 0.05, 0.95, 0.40),
    ("Calm machine", 12.0, 0.50, 0.30, 1.00, 0.85),
];

impl Temper {
    pub const ALL: [Temper; 13] = [Temper::HotHead, Temper::Grump, Temper::Chatterbox, Temper::Shy, Temper::Cheerful, Temper::Nosy, Temper::Polite, Temper::Dreamer, Temper::ShowOff, Temper::Worrier, Temper::Joker, Temper::Stoic, Temper::Machine];
    pub fn name(self) -> &'static str {
        TABLE[self as usize].0
    }
}

/// Things that people love. A gift or a joke about them counts twice.
const LOVES: [&str; 20] = ["old Earth music", "hot soup", "slow trains", "card games", "real tomatoes", "comets", "wrestling matches", "paper books", "night shifts", "cats", "engine noise", "chess by mail", "spicy noodles", "long walks", "red dwarfs", "bad films", "knitting", "deep sea stories", "fast ships", "quiet mornings"];
const HATES: [&str; 14] = ["queues", "cold coffee", "whistling", "forms", "tourists", "alarms", "loud boots", "raisins", "small talk", "elevator music", "people who stand in doors", "pirates", "early meetings", "dust"];
/// Little habits of speech: before the sentence, or after it.
const HABITS: [(&str, &str); 14] = [("", ""), ("Well, ", ""), ("", ", you know"), ("Listen. ", ""), ("", ", right"), ("Hm. ", ""), ("Honestly, ", ""), ("", ", friend"), ("Look, ", ""), ("", ", as my mother says"), ("Ah. ", ""), ("", ""), ("So, ", ""), ("", ", if you ask me")];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mind {
    pub temper: Temper,
    /// Seconds that they wait before they say something.
    pub patience: f32,
    /// How quickly they grow fond of somebody, and how much they talk, 0 to 1.
    pub warmth: f32,
    pub chatter: f32,
    /// Factor on their speed on foot.
    pub pace: f32,
    /// Share of the day in which they answer messages.
    pub online: f32,
    pub loves: &'static str,
    pub hates: &'static str,
    habit: usize,
}

impl Mind {
    pub fn of(faction: Faction, seed: u64) -> Mind {
        let mut r = Rng(derive(seed, 0x317D));
        let temper = if faction == Faction::Synthetic { Temper::Machine } else { Temper::ALL[r.below(12)] };
        let t = TABLE[temper as usize];
        let habit = if faction == Faction::Synthetic { 0 } else { r.below(HABITS.len()) };
        Mind { temper, patience: t.1 * r.range(0.75, 1.3), warmth: (t.2 + r.range(-0.12, 0.12)).clamp(0.05, 1.0), chatter: (t.3 + r.range(-0.1, 0.1)).clamp(0.0, 1.0), pace: t.4 * r.range(0.93, 1.08), online: (t.5 + r.range(-0.12, 0.12)).clamp(0.2, 0.95), loves: r.pick(&LOVES), hates: r.pick(&HATES), habit }
    }
    /// Two short sentences for the card of a contact.
    pub fn about(&self) -> String {
        format!("{}. Loves {}, cannot stand {}.", self.temper.name(), self.loves, self.hates)
    }
    /// The same sentence in their own way of speaking.
    pub fn voice(&self, s: &str) -> String {
        let (a, b) = HABITS[self.habit];
        if s.len() < 6 || s.contains('|') {
            return s.to_string();
        }
        let mut t = String::new();
        if a.is_empty() {
            t += s;
        } else {
            t += a;
            // "Well, the" but "Well, I" and "Well, Earth": only words that are surely no names lose their capital
            let first = s.split([' ', ',', '.', '\'']).next().unwrap_or("");
            let small = a.ends_with(", ") && ["The", "A", "An", "It", "My", "You", "We", "They", "This", "That", "There", "No", "Yes", "Not", "What", "Somebody", "Nobody", "People", "Everything", "Good", "Do", "Did", "Have", "If", "At", "In", "Some", "Never", "One", "Your"].contains(&first);
            if small { t += &s[..1].to_lowercase(); t += &s[1..]; } else { t += s; }
        }
        if !b.is_empty() {
            // The habit goes to the end of the last sentence, in front of its mark
            if let Some(end) = t.char_indices().next_back().filter(|(_, c)| matches!(c, '.' | '!' | '?')).map(|c| c.0) {
                if t.len() < 110 && !t.ends_with("...") { t.insert_str(end, b); }
            }
        }
        t
    }
    /// When somebody has blocked the way for `t` seconds; None while they still wait quietly.
    pub fn fret(&self, t: f32) -> Option<Fret> {
        let p = self.patience;
        if self.temper == Temper::Machine {
            // Machines ask twice and never shout
            return (t > p * 0.25).then_some(if t > p { Fret::Annoyed } else { Fret::Asks });
        }
        if t > p * 2.0 + 1.6 { Some(Fret::Angry) } else if t > p + 0.8 { Some(Fret::Annoyed) } else if t > p * 0.4 { Some(Fret::Asks) } else { None }
    }
    /// What they say when the pilot does not move.
    pub fn blocked(&self, how: Fret, r: &mut Rng) -> &'static str {
        use Temper::*;
        let list: &[&'static str] = match (how, self.temper) {
            (_, Machine) if how == Fret::Asks => &["Obstacle detected. Please move.", "Request: one metre to the left.", "Pilot, you occupy my path."],
            (_, Machine) => &["Request repeated. I have all day. Literally.", "Rerouting. No offence taken.", "Statement: you are a door that does not open."],
            (Fret::Asks, HotHead) => &["Move!", "Hey! I walk here!", "Out of the way!"],
            (Fret::Asks, Grump) => &["You are in my way.", "Doors are for walking through.", "Typical. Pilots."],
            (Fret::Asks, Chatterbox) => &["Oh, hello, are you waiting too? I was just going there.", "Excuse me, I would love to talk, but I have to get past.", "Funny, we both picked the same spot, did we not?"],
            (Fret::Asks, Shy) => &["Um... may I...?", "Sorry... could you...", "Excuse me. Sorry."],
            (Fret::Asks, Cheerful) => &["Whoops! After you!", "Shall we dance? No? Then let me through!", "Hello, wall! Oh, you are a pilot!"],
            (Fret::Asks, Nosy) => &["What are you looking at? May I see, too?", "Are you waiting for somebody? Who?", "Is something happening here?"],
            (Fret::Asks, Polite) => &["Excuse me, please.", "Pardon me, may I pass?", "Would you be so kind?"],
            (Fret::Asks, Dreamer) => &["Oh. You are not a pillar.", "Hm? Is this the end of the corridor?", "I was somewhere else. May I pass?"],
            (Fret::Asks, ShowOff) => &["Make way, important person coming.", "Do you know who I am?", "Step aside, I have a schedule."],
            (Fret::Asks, Worrier) => &["Please, I am late already!", "Is something wrong? Why do you stop?", "I really need to get through. Really."],
            (Fret::Asks, Joker) => &["Is this the queue for nothing?", "I did not know they put up a statue.", "Knock knock."],
            (Fret::Asks, Stoic) => &["Excuse me.", "Passing.", "Your left, please."],
            (Fret::Annoyed, HotHead) => &["Are you deaf? Move!", "I count to three!", "What is your problem?"],
            (Fret::Annoyed, Grump) => &["I am too old to walk around you.", "Were you raised in an airlock?", "Unbelievable."],
            (Fret::Annoyed, Chatterbox) => &["So, as I said, I need to pass, and my cousin waits, and the soup gets cold...", "You are not much of a talker, are you? Or a mover?"],
            (Fret::Annoyed, Shy) => &["I... I will just wait here, then.", "Please?"],
            (Fret::Annoyed, Cheerful) => &["Come on, big smile, small step!", "You win! Now let me win, too!"],
            (Fret::Annoyed, Nosy) => &["Now I want to know what is behind you.", "You hide something, do you not?"],
            (Fret::Annoyed, Polite) => &["I must insist.", "With respect, you are blocking the way."],
            (Fret::Annoyed, Dreamer) => &["You would make a good tree.", "All right, but trees do not wear boots."],
            (Fret::Annoyed, ShowOff) => &["I will mention this to the governor.", "People pay to be this close to me."],
            (Fret::Annoyed, Worrier) => &["They will fire me. I know it. They will fire me.", "Is the door broken? Is that why? Are we locked in?"],
            (Fret::Annoyed, Joker) => &["Best statue so far. Does it take coins?", "I have seen moons move faster."],
            (Fret::Annoyed, Stoic) => &["I can wait. You cannot stand there for ever.", "Move, please."],
            (Fret::Angry, HotHead) => &["That is it! Out of my way!", "You want trouble? You found it!", "I have thrown bigger pilots out of smaller doors!"],
            (Fret::Angry, Shy | Dreamer) => &["That was not nice.", "Fine. I go the other way."],
            (Fret::Angry, Cheerful | Joker | Chatterbox) => &["All right, that stopped being funny.", "Wow. Rude.", "And I was having such a good day."],
            (Fret::Angry, Polite | Stoic) => &["You have no manners at all.", "I will remember your face, pilot."],
            (Fret::Angry, _) => &["Security! This pilot is a door!", "Enough! Move your boots!", "I will remember this!"],
        };
        r.pick(list)
    }
    /// A greeting in their own manner. `known`: how fond they are of the pilot, if they have met.
    pub fn greets(&self, known: Option<i32>, r: &mut Rng) -> Option<&'static str> {
        use Temper::*;
        if let Some(b) = known {
            return Some(r.pick(match b {
                ..=-15 => &["You again.", "I still remember the last time.", "Keep your distance, pilot."][..],
                -14..=9 => &["We have met, have we not?", "Oh, the pilot. Hello.", "Back again?"],
                10..=39 => &["Good to see you again!", "Look who is back!", "Hello! I hoped to see you."],
                _ => &["My favourite pilot!", "There you are! Tell me everything!", "Old friend! Sit down, stay a while."],
            }));
        }
        let list: &[&'static str] = match self.temper {
            HotHead => &["What?", "Make it quick.", "Do I owe you money?"],
            Grump => &["Hmpf.", "What is it now?", "If you sell something: no."],
            Chatterbox => &["Oh good, somebody to talk to! Where do I begin?", "Hello, hello! Did you hear? No? Sit down, this takes a while.", "A pilot! I once knew a pilot. Two, in fact. Three, if you count my uncle."],
            Shy => &["Oh... hello.", "Um. Hi.", "Did you... mean me?"],
            Cheerful => &["Hello! What a day!", "Welcome, welcome! Isn't it bright today?", "Hi there! Love the boots!"],
            Nosy => &["Where do you come from? What do you carry? How much was the ship?", "I saw you arrive. Who was that on the radio?", "You have not been here before. Or have you?"],
            Polite => &["Good day to you, Commander.", "A pleasure. How may I help?", "Welcome. I hope that your journey was kind."],
            Dreamer => &["Do you ever listen to the pipes? They sing.", "Oh. I was at sea just now. In my head.", "Hello. Is it still today?"],
            ShowOff => &["You may have heard of me.", "Lucky you. I have a minute.", "They named a drink after me, did you know?"],
            Worrier => &["Is it safe out there? Is it safe in here?", "You did lock your ship, did you?", "Did you hear that sound? No? Then it is starting again."],
            Joker => &["Two pilots walk into an airlock. The second one should have looked.", "Welcome! The air is free today. Tomorrow we shall see.", "Careful, the floor is on the floor again."],
            Stoic => &["Commander.", "Yes.", "Speak."],
            Machine => return None,
        };
        Some(r.pick(list))
    }
    /// What the talkative and the curious add before they let somebody go. `n` counts how often they did it already.
    pub fn one_more(&self, n: usize, r: &mut Rng) -> Option<&'static str> {
        let most = if self.chatter > 0.88 { 3 } else if self.chatter > 0.72 { 1 } else { 0 };
        (n < most).then(|| r.pick(if self.temper == Temper::Nosy {
            &["Wait. One question: what is in your hold?", "And where do you go next? And why?", "Before you go: is it true what they say about your ship?", "Hold on. Who paid for that jacket?"][..]
        } else {
            &["Oh, and one more thing! My neighbour, you do not know my neighbour, but listen...", "Before you go! Did I tell you about the lift? It was stuck. For an hour! With me in it!", "Yes, yes, only a second. So the doctor says to me, and I say to the doctor...", "Wait, the best part comes now! Where was I? It does not matter, I start again.", "You are such a good listener! As I said to my sister..."]
        }))
    }
    /// Goodbye, or a comment on the pilot's silence.
    pub fn parts(&self, r: &mut Rng) -> &'static str {
        use Temper::*;
        r.pick(match self.temper {
            HotHead => &["Finally.", "Yes, yes. Go."][..],
            Grump => &["Close the door behind you.", "Hmpf."],
            Chatterbox => &["Come back soon, I have only just begun!", "Call me! No, really, call me!"],
            Shy => &["Bye... that was nice.", "Goodbye. Sorry. Goodbye."],
            Cheerful => &["Fly like the wind! There is none, fly anyway!", "See you! Take care!"],
            Nosy => &["You will tell me the rest next time.", "Write to me who it was!"],
            Polite => &["It was a pleasure. Safe flight.", "My regards to your crew."],
            Dreamer => &["Say hello to the comets.", "Goodbye. Or good night. One of them."],
            ShowOff => &["You may tell people that we met.", "No autographs today."],
            Worrier => &["Check the seals. Twice. Promise me.", "Be careful. Please be careful."],
            Joker => &["Do not do anything that I would have to laugh about.", "Mind the gap. It is very big out there."],
            Stoic => &["Farewell.", "Go well."],
            Machine => &["End of conversation. It was adequate.", "Goodbye. I have saved this moment."],
        })
    }
    /// What they think of a gift, a joke, a favour: factor on how much it counts.
    pub fn joke(&self) -> i32 {
        use Temper::*;
        match self.temper { Joker | Cheerful => 4, Chatterbox | Dreamer | Nosy => 3, HotHead | Grump => -2, Stoic | Worrier => 0, _ => 1 }
    }
}
