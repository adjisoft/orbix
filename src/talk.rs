//! What people say to each other and to the pilot. Lines of a conversation are separated by `|`, and two speakers take turns.
//! Names in braces are filled in by `social.rs`: {station}, {star}, {world}, {ship}, {pilot}.

/// Greetings for the pilot, by faction of the speaker.
pub const GREETS: [&[&str]; 3] = [
    &["Morning, Commander.", "Hello there.", "Mind the step.", "Nice {ship} you came with.", "Welcome to {station}.", "Good to see a new face.", "Fly safe out there.", "You look like you need a coffee.", "Evening. Or is it morning?", "Commander.", "Watch out, wet floor.", "Are you the pilot of that {ship}?", "Safe landing?", "Hey. Lost?", "Lovely day, for a vacuum."],
    &["Your pulse is steady. Good.", "Be well, whole one.", "I heard you before I saw you.", "Welcome, traveller.", "The left arm is new. Do you like it?", "May your parts outlast you.", "You walk like a pilot.", "Peace on your joints.", "{station} breathes with you.", "Ah, the {ship}. I felt it dock.", "Greetings from the Covenant."],
    &["Greeting: hello.", "Pilot recognised.", "You are within tolerance today.", "Hello. This is a voluntary hello.", "Your {ship} is parked 4 cm off centre.", "I have counted you.", "Good cycle, pilot.", "Statement: welcome to {station}.", "You blink a lot. It is charming.", "Path cleared for you.", "Temperature: pleasant. For you."],
];

/// What the crew says when the commander walks by.
pub const CREW_GREETS: &[&str] = &["Commander.", "All quiet here, Commander.", "She runs well today.", "Coffee is ready in the mess.", "Nothing to report. I like it that way.", "Commander on deck.", "Did you sleep at all?", "I tightened that bolt again.", "Everything green.", "One more filter and I am done.", "Good to see you down here.", "The hum is normal. I checked."];

/// Talk between two people anywhere.
pub const SMALL: &[&str] = &[
    "Did you hear that noise last night?|That was the ring turning.|It never did that before.|It always does that. You just moved closer.",
    "How is the new job?|I count bolts.|All day?|There are a lot of bolts.",
    "I had fresh tomatoes yesterday.|Real ones?|Three of them. I still think about it.",
    "You look tired.|My neighbour learns the trumpet.|In a cabin?|In the shower. For the echo.",
    "My daughter wants to be a pilot.|And what do you say?|I say eat your algae first.",
    "They changed the lamps again.|I like them.|You like everything.|I like you, too. See?",
    "Did you pay the air tax?|I hold my breath on Mondays.",
    "I found a sock in the filter.|Only one?|It is always only one.",
    "Have you ever been to {world}?|Never. I only see it from the window.|Same here. Eleven years.",
    "What is for lunch?|Yellow.|Again?|Yesterday was a different yellow.",
    "I am leaving {star} next month.|You said that last year.|Last year I had no suitcase.",
    "Somebody painted a cat on lock four.|I know. The guards feed it.|It is a painting.|They still feed it.",
    "How is your back?|Old.|And the rest?|Also old, but it complains less.",
    "The gravity feels heavier today.|You had two desserts.|That is what I said. Heavier.",
    "I dreamt of rain.|What does it do?|It falls down. Everywhere. For free.",
    "You still owe me for the card game.|I thought that was a lesson.|Yes. It cost you fifty.",
    "Have you seen the new doctor?|Not yet. I am healthy.|So is everybody. That is suspicious.",
    "Why are you smiling?|My package arrived.|From home?|From home. It smells of soap.",
    "Is this the way to the hangar?|Everything here is the way to the hangar.|Why?|It is a circle, my friend.",
    "I wrote a poem.|Oh no.|It is short.|Then quickly, please.",
    "The tram was full again.|Walk.|It is a kilometre and a half.|That is what legs are for.",
    "Look, that is the pilot of the {ship}.|Quiet. Pilots have good ears.",
    "They say the harbourmaster never sleeps.|I saw them sleep.|Where?|At their desk. With open eyes.",
    "Can you keep a secret?|No.|Good, then it is not my fault.",
    "I miss the wind.|Stand under the vent.|It is not the same.|Close your eyes. Now it is.",
    "Third lock drill this week.|Better a drill than the real thing.|I was in the shower.",
    "What do you want for your birthday?|A window.|You have a window.|One with something in it.",
    "My plant has a flower.|After four years?|I cried a little.|I would have, too.",
];
/// Between machines, or a machine and a person.
pub const SYNTHETIC: &[&str] = &[
    "Query: do you dream?|I defragment.|Is it pleasant?|There are sheep.",
    "I calculated your birthday.|I have none.|I assigned you one. It is today.|I am not equipped for this. Thank you.",
    "The humans call that one Bolt.|Why?|There was an incident at dinner.",
    "Your left servo is loud.|It is a feature.|It is a bearing.",
    "How many doors have you opened?|Four hundred thousand and six.|And closed?|Four hundred thousand and five.|We should talk about that.",
    "I tried humour today.|Result?|One person left the room. Quickly.|That is a kind of success.",
    "Do you envy them their sleep?|I envy them their soup.",
    "I have a new voice.|It is the same voice.|It is two hertz lower. I feel powerful.",
];
pub const AUGMENTED: &[&str] = &[
    "New eyes?|Old eyes, new lenses. I see the heat of your hands.|And?|You are nervous.",
    "The clinic has a sale.|On what?|Knees. Two for one.|One should never need three.",
    "I remember every face in this hall.|That must be hard.|Only on Mondays.",
    "Does it still hurt?|Only when it rains.|It never rains here.|Exactly.",
    "I replaced my heart last spring.|And do you still love me?|It came with a warranty.",
];
/// Talk that belongs to a kind of place, by name of the room.
pub const PLACES: &[(&str, &[&str])] = &[
    ("Hangar", &["Who parked that {ship}?|Somebody in a hurry.|Somebody with insurance, I hope.", "Hand me the wrench.|Which one?|The big one.|They are all the big one.", "This hull has seen things.|So have you.|I got a better paint job.", "Is the crane fixed?|It lifts.|Does it also lower?|One thing at a time.", "Fuel line is clean.|You checked?|I looked at it with confidence."]),
    ("Market", &["These prices are a crime.|Then call the guards.|They shop here.", "Is that fish?|It is called fish.|That was not my question.", "I sell cheap, I sell honest.|Which one today?", "Everything rises except my pay."]),
    ("Crew lounge", &["One more round?|I fly in the morning.|It is always morning somewhere.", "I was offered a job on a {ship}.|And?|They wanted me to bring my own chair.", "I once flew through a pulsar beam.|You did not.|I flew near somebody who did.", "To the ones who did not come back.|To them.|And to the ones who still owe us money."]),
    ("Cafe", &["Is this seat free?|It is now.", "They call this coffee.|It is brown and it is hot.|So is an engine.", "The cake is from {world}.|Is it fresh?|It was, when it left.", "Try the blue one.|What is in it?|Nobody asks twice."]),
    ("Garden", &["Careful, that one is older than the station.|The tree?|The bench.", "I come here to breathe.|You can breathe anywhere.|Not like this.", "Do the birds bother you?|There are no birds.|Then who took my bread?", "Smell that. Real earth.|It is from asteroid dust.|Do not ruin it."]),
    ("Farm", &["The beans are taller than you.|Everything is taller than me.", "Forty tonnes this month.|Of what?|Hope. And cabbage.", "Purple light all day. I dream in purple.|I dream in cabbage."]),
    ("Homes", &["Your door squeaks.|That is my cat.|You have a cat?|I have a door.", "Can you turn the music down?|It is not music. It is the pump.", "Dinner at seven?|What do you cook?|I open things."]),
    ("Observatory", &["Which one is home?|The small one. No, left of that.|They are all small.", "That light is older than our species.|And it still looks better than me.", "I count them when I cannot sleep.|How far did you get?|I sleep very well."]),
    ("Shipyard", &["She is beautiful.|She is four hundred thousand credits.|Beautiful things are.", "Only one owner before you.|What happened to them?|They bought a better one. Probably.", "Kick the landing gear.|Why?|Everybody does."]),
    ("Outfitting", &["It fits.|You used a hammer.|It fits now.", "Two bolts are left over.|Spares.|From inside the engine?|Generous spares."]),
    ("Mission office", &["What pays well?|What is dangerous.|What pays well and is safe?|My job.", "They want volunteers.|For what?|That is why they want volunteers."]),
    ("Mess", &["Is there any left?|There is always some left. That is the problem.", "Who cooked?|Why?|I want to know whom to forgive.", "Pass the salt.|That is the salt.|Then what did I just eat?"]),
    ("Reactor", &["Is it supposed to glow?|Yes.|That much?|Ask me something else.", "Temperature is stable.|You sound surprised.|I am always surprised."]),
    ("Bridge", &["Contact on the left.|That is a smudge.|Smudge confirmed.", "How long until we arrive?|Same as last time you asked, minus a minute."]),
];
/// Crew among themselves.
pub const CREW: &[&str] = &[
    "Did the Commander say where we go next?|Somewhere far.|That narrows it down.",
    "I can fix it.|You said that about the kettle.|The kettle was old.",
    "Who took my mug?|The one with the crack?|So it was you.",
    "Three more trips and I buy a farm.|You hate soil.|I hate vacuum more.",
    "You fight well.|I hid well.|That is half of it.",
    "Do you trust the new filter?|I trust nothing that whistles.",
    "Cards after the shift?|You cheat.|I practise.",
    "The hull sang last night.|It does that near {star}.|I liked the tune.",
    "Do you write home?|Every week.|And?|They write back that they moved.",
    "What was that jolt?|Dust.|Big dust.|Everything is dust, if you wait.",
];
/// Customers and the people behind the counters, by page of the station.
pub const COUNTER: [&[&str]; 8] = [
    &["How much for the grain?|Same as yesterday, plus a bit.|Why the bit?|Because you came back.", "I ordered twelve crates.|Here are eleven.|And the twelfth?|A story for another day.", "Do you take old credits?|I take all credits."],
    &["It makes a sound like krrk.|Before or after you pay?|Before.|Then it is the engine.", "Fill her up, please.|Regular or expensive?|What is the difference?|The price."],
    &["Is this one fast?|It is fast for its weight.|And its weight?|Not fast.", "I am only looking.|That is how it begins."],
    &["Can you make it louder?|The engine?|The horn.", "Will this shield hold?|Longer than your nerves."],
    &["The usual.|You have never been here.|I like to feel at home.", "Water, please.|Hard day?|Long life."],
    &["Is there anything without pirates?|There is a filing job.|What about the pirates?|They file complaints.", "I want something heroic.|Can you carry sixty tonnes of soap?"],
    &["I have a form.|Which one?|All of them.|Then you are missing one.", "My permit is only a day late.|A day of which planet?"],
    &["Is it loaded?|Everything here is loaded. So is the price.", "Do you have something small?|For defence?|For my handbag."],
];
/// Stories without a grain of data in them. They are told as such.
pub const LEGENDS: &[&str] = &[
    "They say there is a station that turns the other way, and whoever docks there comes back a day younger.",
    "An old gunner told me that you can hear your own voice on the band near a black hole. From tomorrow.",
    "My uncle swears that a freighter without a crew still pays its docking fees. On time, every month.",
    "Never whistle in a hangar. The last one who did had to pay for the glass.",
    "Somebody buys up every left glove in this sector. Nobody knows why. The price is good, though.",
    "There is a pilot who has not landed for thirty years. They throw the post out of the lock.",
    "If you drop a coin into the fountain, it goes straight into the air budget. That is why we can breathe.",
    "Machines have a word for us. They never say it aloud, but they smile when they think it.",
    "Between two stars there is a buoy that asks you how you are. Nobody ever put it there.",
    "I knew a trader who sold the same crate nine times. It was empty. The crate was very good.",
];
/// What people say about their work and their life when asked. {home} is where they come from.
pub const ABOUT: &[&str] = &[
    "I come from {home}. It was smaller, and it smelled better.",
    "I work double shifts here. One for the money, one because the lock is always broken.",
    "Born at {home}. I have been on my way back for nine years.",
    "I repair things that nobody notices until they stop. Air, mostly.",
    "I wait for a ship that should have come on Tuesday. Not this Tuesday.",
    "I keep the books. If you ever wonder where the money goes: I wonder, too.",
    "I teach children to walk in the ring. They fall sideways. It is very funny.",
    "At {home} they told me that {station} had an ocean. It has a fountain.",
    "I drive the tram. Very fast, very straight, very far. Then back.",
    "I am retired. I look out of windows now. Somebody has to.",
];
pub const BYES: &[&str] = &["Safe flight.", "See you around.", "Take care out there.", "Until next time.", "Clear skies.", "Mind the lock."];

/// A little play in public. Every line begins with the number of its speaker.
pub struct Scene { pub cast: usize,
    /// Which of them carries a weapon, if any, and which lies on the floor.
    pub guard: Option<usize>, pub fallen: Option<usize>,
    pub lines: &'static [(usize, &'static str)],
    /// What the pilot can do about it: words on the button, what they say then, and the reward.
    pub help: Option<(&'static str, &'static str, i64)> }

const fn scene(cast: usize, guard: Option<usize>, fallen: Option<usize>, lines: &'static [(usize, &'static str)], help: Option<(&'static str, &'static str, i64)>) -> Scene {
    Scene { cast, guard, fallen, lines, help }
}
pub const SCENES: &[Scene] = &[
    scene(2, None, None, &[(0, "Is that... no."), (1, "It is!"), (0, "Six years! You said six months!"), (1, "The navigator was bad at maths."), (0, "Come here, you idiot.")], None),
    scene(2, Some(1), None, &[(1, "Papers, please."), (0, "They are in my other jacket."), (1, "And where is the jacket?"), (0, "On {world}."), (1, "Then we have a long talk ahead.")], Some(("Vouch for them", "Thank you, Commander. I owe you a jacket.", 60))),
    scene(3, None, None, &[(0, "This next one is about a small moon."), (1, "Not again."), (0, "Oh, little moon, you turn so slow..."), (2, "I like it."), (1, "You like everything that is free."), (0, "...and I turn with you!")], Some(("Applaud", "See? Somebody here has taste!", 0))),
    scene(3, None, None, &[(0, "Passengers for the shuttle to {world}, this way."), (1, "Is there a window seat?"), (0, "They are all window seats. It is a tube of glass."), (2, "I would like to change my mind.")], None),
    scene(2, None, Some(1), &[(0, "Help! Is there a doctor?"), (0, "They just fell over."), (1, "I am fine. The floor is nice."), (0, "You are not fine, you are horizontal.")], Some(("Give first aid", "Low sugar. You have good hands, Commander. Take this.", 120))),
    scene(3, None, None, &[(0, "Three stars. I win."), (1, "That is not a star, that is a stain."), (2, "It was a star yesterday."), (0, "Pay up."), (1, "I want a new deck.")], Some(("Judge the card", "Fine. It is a stain. The pilot has spoken.", 25))),
    scene(2, None, None, &[(0, "My crate! It rolled away."), (1, "I saw it. It had places to be."), (0, "There were eggs in it."), (1, "Past tense is right.")], Some(("Look for the crate", "You found it! Two are still whole. Here, for your trouble.", 80))),
    scene(2, None, None, &[(0, "Finest hull wax in the sector!"), (1, "I do not have a hull."), (0, "It also works on boots."), (1, "I do not..."), (0, "And on bread!")], None),
    scene(3, None, None, &[(0, "And here you see the oldest pipe of {station}."), (1, "What does it carry?"), (0, "History."), (2, "It is dripping history."), (0, "Please do not touch the history.")], None),
    scene(2, None, None, &[(0, "I am unit nine. I cannot find unit eight."), (1, "Where did you see it last?"), (0, "In front of unit ten."), (1, "That is... correct."), (0, "It is not helpful, however.")], Some(("Point the way", "Thank you. Unit eight was behind me. As it should not be.", 40))),
    scene(3, Some(2), None, &[(0, "You pushed in front of me!"), (1, "There was no queue."), (0, "I was the queue!"), (2, "Do I have to come over?"), (1, "No, officer."), (0, "...No, officer.")], Some(("Calm them down", "All right, all right. After you, then.", 50))),
    scene(2, None, None, &[(0, "Will you marry me?"), (1, "Here? Beside the bin?"), (0, "It is where we met."), (1, "Yes. Yes, you fool.")], Some(("Congratulate", "Thank you! You are the first to know. After the bin.", 0))),
    scene(3, None, None, &[(0, "Pressure is dropping behind this panel."), (1, "Hand me the foam."), (2, "That is the cheese."), (1, "Hand me the cheese, then."), (0, "It holds. I will never write this down.")], Some(("Hold the panel", "Got it. You would make a decent plumber.", 90))),
    scene(2, None, None, &[(0, "I lost my grandmother."), (1, "I am so sorry."), (0, "No, she was here a moment ago. She is fast."), (1, "Is that her on the tram?"), (0, "Grandma!")], None),
    scene(2, None, None, &[(0, "Sign here to save the station whale."), (1, "We have a whale?"), (0, "Not any more. That is the point."), (1, "...Where do I sign?")], Some(("Sign", "The whale thanks you. Wherever it is.", 0))),
    scene(4, None, None, &[(0, "Class, hold hands."), (1, "Is it true that the floor can open?"), (0, "No."), (2, "My brother says it can."), (3, "I want to go home."), (0, "So do I, dear. So do I.")], None),
];
