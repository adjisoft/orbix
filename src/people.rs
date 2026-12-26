//! People: names, ranks, characters and the crew of a ship. Pure rules; the faces are in `portrait.rs`.
//! Everything about a person follows from a seed, but names are saved in full, so that longer lists never rename a friend.

use crate::kinds::{Faction, Grade, Hull};
use crate::rng::{derive, Rng};

// --- Names ---

const WOMEN: &[&str] = &["Abena", "Adaeze", "Aiko", "Aisha", "Alba", "Alina", "Amara", "Amina", "Anahi", "Ananya", "Anika", "Annika", "Anwen", "Astrid", "Aylin", "Beatriz", "Bianca", "Brigid", "Camila", "Carmen", "Chiara", "Chloe", "Clara", "Daniela", "Daria", "Dewi", "Dilara", "Elena", "Elif", "Elin", "Elisa", "Esra", "Eva", "Fatima", "Femke", "Fiona", "Freya", "Gabriela", "Greta", "Hana", "Hanna", "Helga", "Ilse", "Imani", "Ines", "Ingrid", "Irina", "Isla", "Ivana", "Jamila", "Jana", "Jasmin", "Johanna", "Kalinda", "Karin", "Katya", "Keiko", "Kirsten", "Lakshmi", "Lan", "Laila", "Leilani", "Lena", "Linnea", "Lucia", "Magda", "Malia", "Mara", "Marisol", "Marta", "Mei", "Mina", "Miriam", "Nadia", "Naima", "Naomi", "Nayeli", "Niamh", "Ngozi", "Nilufar", "Noor", "Olga", "Paloma", "Petra", "Pilar", "Priya", "Putri", "Rania", "Rosa", "Runa", "Sana", "Sanna", "Saoirse", "Sari", "Selma", "Shirin", "Signe", "Sofia", "Soraya", "Sunniva", "Tamar", "Thandiwe", "Tuyet", "Ulla", "Valentina", "Vera", "Wanjiru", "Wren", "Xiomara", "Yara", "Yasmin", "Yuki", "Zahra", "Zainab", "Zofia", "Zuri"];
const MEN: &[&str] = &["Aaron", "Adebayo", "Agus", "Ahmed", "Akira", "Alejandro", "Amir", "Anders", "Andrei", "Anton", "Arjun", "Aroha", "Arvid", "Bao", "Bayu", "Bjorn", "Bogdan", "Bram", "Budi", "Callum", "Carlos", "Cheng", "Daichi", "Dante", "Darius", "David", "Dmitri", "Edwin", "Eero", "Emil", "Emre", "Enzo", "Erik", "Esteban", "Farid", "Felix", "Filip", "Finn", "Gareth", "Goran", "Gustav", "Hamza", "Hans", "Haruto", "Hassan", "Henrik", "Hugo", "Ibrahim", "Idris", "Igor", "Ivan", "Jabari", "Jakob", "Javier", "Jin", "Joao", "Joon", "Jorge", "Karim", "Kaveh", "Kenji", "Kofi", "Kwame", "Lars", "Leon", "Levi", "Lorenzo", "Luca", "Magnus", "Malik", "Marek", "Mateo", "Matthias", "Miguel", "Mikhail", "Milan", "Mohan", "Nasir", "Nikolai", "Nils", "Oisin", "Olav", "Omar", "Oskar", "Owen", "Pablo", "Pavel", "Pedro", "Rafael", "Rahul", "Rashid", "Ravi", "Reza", "Rizal", "Ruben", "Samir", "Sanjay", "Sefa", "Sergei", "Simon", "Stefan", "Sven", "Taavi", "Tariq", "Tendai", "Tevita", "Theo", "Thiago", "Tomas", "Tuan", "Umar", "Viktor", "Vincent", "Vikram", "Wei", "Willem", "Yusuf", "Zoran"];
const ANY: &[&str] = &["Alexis", "Ariel", "Ash", "Avery", "Blake", "Casey", "Charlie", "Dara", "Eden", "Ellis", "Emery", "Ezra", "Hikari", "Indra", "Jamie", "Jules", "Kai", "Keala", "Kim", "Lee", "Marlowe", "Min", "Morgan", "Nima", "Noa", "Quinn", "Remy", "Robin", "Rowan", "Sage", "Sam", "Sasha", "Shay", "Sol", "Tal", "Tatum", "Tri", "Yael"];
const FAMILY: &[&str] = &["Abara", "Abebe", "Achterberg", "Adeyemi", "Aguilar", "Ahlberg", "Akhtar", "Alder", "Almeida", "Amadi", "Andrade", "Antonov", "Aoki", "Arslan", "Asante", "Aydin", "Bakker", "Balogun", "Banerjee", "Baran", "Barros", "Batista", "Bauer", "Becker", "Bekele", "Bergstrom", "Bianchi", "Boateng", "Borg", "Brandt", "Bui", "Cabrera", "Campos", "Cardoso", "Castillo", "Chandra", "Chaudhry", "Chavez", "Chen", "Choi", "Coelho", "Conti", "Cortez", "Costa", "Dahl", "Danso", "Darwish", "Demir", "Desai", "Diallo", "Diaz", "Dimitrov", "Dogan", "Doyle", "Drummond", "Duarte", "Egede", "Eklund", "Endo", "Engel", "Espinoza", "Falk", "Farah", "Farrokh", "Fernando", "Ferreira", "Fischer", "Flores", "Fonseca", "Fujita", "Gallagher", "Gallo", "Garrido", "Gebre", "Ghosh", "Greco", "Gruber", "Gunawan", "Gupta", "Haddad", "Hakim", "Halloran", "Hansen", "Hashimoto", "Haugen", "Hernandez", "Hoang", "Hoffmann", "Holm", "Horvat", "Huang", "Hussain", "Ibarra", "Ito", "Iyer", "Jansen", "Jensen", "Jovanovic", "Juarez", "Kamau", "Kapoor", "Karlsen", "Kaya", "Keita", "Khalil", "Kimura", "Kiplagat", "Kivela", "Koch", "Kovacs", "Kowalski", "Kozlov", "Kruger", "Kumar", "Kurz", "Laine", "Larsen", "Leclair", "Lemaire", "Lestari", "Lindqvist", "Lombardi", "Lund", "Maddox", "Mahlangu", "Mansour", "Mark", "Marchetti", "Marin", "Matsuda", "Merrick", "Medina", "Mendoza", "Mensah", "Moana", "Molina", "Mori", "Moreau", "Mwangi", "Naidoo", "Nakagawa", "Nasser", "Navarro", "Ndiaye", "Nguyen", "Nieminen", "Nkosi", "Novak", "Nowak", "Obi", "Ochoa", "Ogawa", "Okafor", "Okonkwo", "Olsen", "Onyango", "Orlov", "Ortega", "Osei", "Ozturk", "Pacheco", "Park", "Patel", "Pereira", "Petrov", "Pham", "Popescu", "Prasetyo", "Quispe", "Rahman", "Ramirez", "Rao", "Reddy", "Reyes", "Richter", "Rinaldi", "Rojas", "Romano", "Rossi", "Saito", "Salazar", "Santoso", "Sato", "Schmidt", "Sengupta", "Serrano", "Shah", "Sharma", "Silva", "Siregar", "Sokolov", "Solberg", "Sorensen", "Suzuki", "Szabo", "Takeda", "Tamm", "Tanaka", "Tavares", "Teixeira", "Tesfaye", "Thorsen", "Torres", "Toure", "Tran", "Tupou", "Ueda", "Valdez", "Vargas", "Vasquez", "Vega", "Verma", "Virtanen", "Vogel", "Volkov", "Vos", "Wagner", "Walsh", "Weber", "Wibowo", "Wijaya", "Winter", "Wu", "Yamada", "Yilmaz", "Zamora", "Zhang", "Zhou", "Zielinski"];

/// Short second halves for the Meridian Covenant.
const GRAFT: &[&str] = &["Kest", "Vael", "Oru", "Sarn", "Tiren", "Moq", "Ilex", "Dace", "Harrow", "Quill", "Nacre", "Pell", "Rook", "Siv", "Tarn", "Umbra", "Vesk", "Wick", "Yarrow", "Zell", "Brass", "Cairn", "Ember", "Fell", "Gild", "Hale", "Ivor", "Loom", "Marrow", "Onyx"];
const CONCEPT: &[&str] = &["Null", "Second", "Quiet", "Even", "Prior", "Lesser", "Closed", "Open", "Exact", "Distant", "Inner", "Seventh", "Cold", "Parallel", "Patient", "Hollow", "Last", "Constant", "Silent", "Bright", "Remote", "Recursive", "Still", "Narrow", "Common", "Absent", "Primary", "Slow", "Final", "Radial"];
const FORM: &[&str] = &["Meridian", "Lattice", "Remainder", "Horizon", "Axiom", "Vector", "Theorem", "Cadence", "Aperture", "Residue", "Tangent", "Ordinal", "Signal", "Harmonic", "Vertex", "Integer", "Threshold", "Orbit", "Fraction", "Echo", "Interval", "Spiral", "Proof", "Prism", "Sequence", "Manifold", "Gradient", "Zenith", "Limit", "Pattern"];
const CORE: &[&str] = &["KHEPRI", "ORRIN", "TESSER", "VANTA", "SOLEN", "AXON", "HALCYON", "IONA", "CINDER", "MIRA", "NOCT", "OBEX", "PYLON", "QUARN", "RHO", "SABLE", "TALOS", "ULTIMA", "VIREN", "XENTH", "YSOLD", "ZERIN", "CAELUM", "DELTAR", "EIDON", "FERRO", "GNOMON", "LUMEN", "KELDA", "ARGENT"];
const CALLS: &[&str] = &["Kestrel", "Lantern", "Copper", "Drift", "Juniper", "Static", "Anvil", "Sparrow", "Tinder", "Marble", "Bishop", "Comet", "Dusty", "Echo", "Flint", "Gravel", "Harbor", "Icebox", "Jackdaw", "Keel", "Ladder", "Magpie", "Needle", "Otter", "Pepper", "Quartz", "Ratchet", "Sable", "Teapot", "Umber", "Velvet", "Whistle", "Yonder", "Zigzag", "Beacon", "Clover", "Domino", "Ember", "Falcon", "Ginger", "Heron", "Inkwell", "Jigsaw", "Knuckle", "Lucky", "Mongoose", "Nettle", "Oxide", "Pilgrim", "Rook", "Socket", "Thunder", "Uncle", "Vesper", "Walnut", "Bramble", "Cobalt", "Dagger", "Fiddle", "Mercury"];

const HOMES: [&[&str]; 3] = [
    &["Tranquility, Luna", "Shackleton Rim, Luna", "Valles, Mars", "Hellas Basin, Mars", "Ceres Deep", "Vesta Yards", "Pallas Lock", "the Ganymede shelf", "Callisto North", "a farm ring over Earth", "the Titan shore", "the Oberon docks", "a mining tug in the Main Belt", "the Triton relay", "the Atlantic platforms, Earth", "the Phobos elevator"],
    &["Meridian Reach", "the Ivory Cloisters", "Kestrel Garden", "the Amber Terraces", "Low Vael", "the Bronze Stair", "Sarn Hollow", "a graft clinic at Oru Gate", "the Choir Docks", "Nacre Bay", "the Orchard Wheel", "Lantern Deep"],
    &["Foundry Nine", "the First Lattice", "Archive Zero", "a dark array near a red dwarf", "Assembly Plane Four", "the Cold Stacks", "Null Harbour", "the Prime Index", "a listening post between stars", "the Glass Foundry", "Shard Eleven", "the Quiet Yard"],
];

// --- Roles and ranks ---

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Role { Commander, Pilot, Engineer, Gunner, Navigator, Medic, Quartermaster, Science, Comms, Security, Governor, Harbourmaster, Trader, Broker, Pirate, Police, Scientist, Settler }

impl Role {
    pub const ALL: [Role; 18] = [Role::Commander, Role::Pilot, Role::Engineer, Role::Gunner, Role::Navigator, Role::Medic, Role::Quartermaster, Role::Science, Role::Comms, Role::Security, Role::Governor, Role::Harbourmaster, Role::Trader, Role::Broker, Role::Pirate, Role::Police, Role::Scientist, Role::Settler];
    /// Officers who can be hired.
    pub const CREW: [Role; 9] = [Role::Pilot, Role::Engineer, Role::Gunner, Role::Navigator, Role::Medic, Role::Quartermaster, Role::Science, Role::Comms, Role::Security];

    pub fn name(self) -> &'static str {
        ["Commander", "Pilot", "Engineer", "Gunner", "Navigator", "Medic", "Quartermaster", "Science officer", "Comms officer", "Security chief", "Governor", "Harbourmaster", "Trader", "Broker", "Pirate", "Police officer", "Scientist", "Settler"][self as usize]
    }
    /// What the post is good for, one line for menus.
    pub fn duty(self) -> &'static str {
        ["Leads the ship. Helps a little with everything.", "Gets more thrust and faster turns out of the ship.", "Repairs the ship and keeps the engines strong.", "Makes weapons hit harder and reload faster.", "Finds longer jumps that need less fuel.", "Keeps the crew fit, so repairs and flying go better.", "Gets better prices and wastes less fuel.", "Reads scans better and plans jumps.", "Listens for signals and makes friends in port.", "Drills the crew for battle.",
            "Governs a colony.", "Runs a harbour.", "Buys and sells goods.", "Finds buyers, sellers and work.", "Lives from other people's cargo.", "Keeps the law.", "Studies the unknown.", "Builds a home on a new world."][self as usize]
    }
    pub fn is_crew(self) -> bool {
        (self as usize) <= Role::Security as usize
    }
    fn bonus(self) -> Bonus {
        let z = Bonus::default();
        match self {
            Role::Commander => Bonus { thrust: 0.02, turn: 0.02, shield: 0.03, damage: 0.03, reload: 0.02, repair: 0.02, trade: 0.03, ..z },
            Role::Pilot => Bonus { thrust: 0.07, turn: 0.12, ..z },
            Role::Engineer => Bonus { repair: 0.12, thrust: 0.04, shield: 0.04, ..z },
            Role::Gunner => Bonus { damage: 0.10, reload: 0.10, ..z },
            Role::Navigator => Bonus { jump: 0.09, jump_fuel: 0.12, fuel: 0.03, ..z },
            Role::Medic => Bonus { repair: 0.06, turn: 0.04, reload: 0.03, ..z },
            Role::Quartermaster => Bonus { trade: 0.10, fuel: 0.07, ..z },
            Role::Science => Bonus { scan: 0.12, jump: 0.04, jump_fuel: 0.04, ..z },
            Role::Comms => Bonus { scan: 0.07, trade: 0.05, ..z },
            Role::Security => Bonus { shield: 0.07, damage: 0.05, ..z },
            _ => z,
        }
    }
}

/// Highest value of `Person::rank`.
pub const TOP_RANK: u8 = 5;

fn rank_title(faction: Faction, role: Role, rank: u8) -> &'static str {
    let r = rank.min(TOP_RANK) as usize;
    match (role, faction) {
        (Role::Governor, Faction::Human) => "Governor",
        (Role::Governor, Faction::Augmented) => "Steward",
        (Role::Governor, Faction::Synthetic) => "Custodian",
        (Role::Harbourmaster, Faction::Synthetic) => "Port Mind",
        (Role::Harbourmaster, _) => "Harbourmaster",
        (Role::Trader, Faction::Synthetic) => "Exchange",
        (Role::Trader, _) => "Trader",
        (Role::Broker, Faction::Synthetic) => "Ledger",
        (Role::Broker, _) => "Broker",
        (Role::Pirate, _) => ["Raider", "Raider", "Reaver", "Boss", "Captain", "Warlord"][r],
        (Role::Police, Faction::Synthetic) => "Sentinel",
        (Role::Police, _) => ["Constable", "Sgt.", "Sgt.", "Inspector", "Marshal", "Marshal"][r],
        (Role::Scientist, Faction::Synthetic) => "Analyst",
        (Role::Scientist, _) => ["Dr.", "Dr.", "Dr.", "Prof.", "Prof.", "Prof."][r],
        (Role::Settler, Faction::Synthetic) => "Unit",
        (Role::Settler, _) => ["Settler", "Settler", "Settler", "Elder", "Elder", "Elder"][r],
        (Role::Medic, Faction::Human) => "Dr.",
        (_, Faction::Human) => ["Ens.", "Lt.", "Lt. Cmdr.", "Cmdr.", "Capt.", "Adm."][r],
        (_, Faction::Augmented) => ["Adept", "Lt.", "Prefect", "Cmdr.", "Archon", "High Archon"][r],
        (_, Faction::Synthetic) => ["Unit", "Node", "Vector", "Arbiter", "Prime", "Axiarch"][r],
    }
}

// --- Effects ---

/// What people change on a ship, as fractions: 0.05 is five percent better. `fuel` and `jump_fuel` are shares saved.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Bonus {
    pub thrust: f32,
    pub turn: f32,
    pub shield: f32,
    pub damage: f32,
    pub reload: f32,
    /// Share of fuel saved in normal flight.
    pub fuel: f32,
    pub repair: f32,
    pub scan: f32,
    /// Better prices, both ways.
    pub trade: f32,
    /// Longer jumps.
    pub jump: f32,
    /// Share of fuel saved per jump, 0 to 0.3 for a crew.
    pub jump_fuel: f32,
}

impl Bonus {
    pub const NAMES: [&'static str; 11] = ["Thrust", "Turning", "Shield", "Damage", "Reload", "Fuel saved", "Repair", "Scan", "Trade", "Jump range", "Jump fuel saved"];

    pub fn values(&self) -> [f32; 11] {
        [self.thrust, self.turn, self.shield, self.damage, self.reload, self.fuel, self.repair, self.scan, self.trade, self.jump, self.jump_fuel]
    }
    pub fn from_values(v: [f32; 11]) -> Self {
        Bonus { thrust: v[0], turn: v[1], shield: v[2], damage: v[3], reload: v[4], fuel: v[5], repair: v[6], scan: v[7], trade: v[8], jump: v[9], jump_fuel: v[10] }
    }
    /// Adds `other` times `k`.
    pub fn plus(&self, other: &Bonus, k: f32) -> Self {
        let (mut a, b) = (self.values(), other.values());
        a.iter_mut().zip(b).for_each(|(a, b)| *a += b * k);
        Self::from_values(a)
    }
    /// Readable parts that are not zero, such as `("Reload", 0.05)`.
    pub fn parts(&self) -> Vec<(&'static str, f32)> {
        Self::NAMES.iter().copied().zip(self.values()).filter(|p| p.1.abs() >= 0.0005).collect()
    }
    /// One line for menus: "+6% Reload, -2% Trade".
    pub fn text(&self) -> String {
        self.parts().iter().map(|(n, v)| {
            let p = v * 100.0;
            if (p - p.round()).abs() < 0.05 { format!("{:+.0}% {n}", p) } else { format!("{:+.1}% {n}", p) }
        }).collect::<Vec<_>>().join(", ")
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Trait { SteadyHands, Reckless, Frugal, Tinkerer, SharpEye, Haggler, Calm, Restless, Stargazer, HardHeaded, NightOwl, Drillmaster, Careful, HotTempered, Patient, Generous, OldHand, Curious, Quiet, Perfectionist, Scavenger, Daredevil }

impl Trait {
    pub const ALL: [Trait; 22] = [Trait::SteadyHands, Trait::Reckless, Trait::Frugal, Trait::Tinkerer, Trait::SharpEye, Trait::Haggler, Trait::Calm, Trait::Restless, Trait::Stargazer, Trait::HardHeaded, Trait::NightOwl, Trait::Drillmaster, Trait::Careful, Trait::HotTempered, Trait::Patient, Trait::Generous, Trait::OldHand, Trait::Curious, Trait::Quiet, Trait::Perfectionist, Trait::Scavenger, Trait::Daredevil];

    pub fn name(self) -> &'static str {
        ["Steady hands", "Reckless", "Frugal", "Tinkerer", "Sharp eye", "Haggler", "Calm", "Restless", "Stargazer", "Hard-headed", "Night owl", "Drillmaster", "Careful", "Hot-tempered", "Patient", "Generous", "Old hand", "Curious", "Quiet", "Perfectionist", "Scavenger", "Daredevil"][self as usize]
    }
    /// Completes a sentence that begins with "They".
    pub fn text(self) -> &'static str {
        ["never miss a switch, even under fire", "push the engines past the red line", "count every litre of fuel", "take machines apart for fun", "spot a contact before the sensors do", "never pay the first price", "speak slower when alarms go off", "hate to stand still", "know the sky by heart", "refuse to leave a fight early",
            "do their best work while others sleep", "run gun drills twice a day", "check everything three times", "answer insults with cannons", "wait for the right moment", "tip dockhands and overpay for tea", "have seen most problems before", "follow every strange signal", "say little and hear much", "do a job again until it is right", "find useful parts in any wreck", "fly closer to things than anybody should"][self as usize]
    }
    pub fn bonus(self) -> Bonus {
        let z = Bonus::default();
        match self {
            Trait::SteadyHands => Bonus { reload: 0.03, turn: 0.01, ..z },
            Trait::Reckless => Bonus { thrust: 0.05, shield: -0.03, ..z },
            Trait::Frugal => Bonus { fuel: 0.05, jump_fuel: 0.02, thrust: -0.01, ..z },
            Trait::Tinkerer => Bonus { repair: 0.05, fuel: -0.01, ..z },
            Trait::SharpEye => Bonus { scan: 0.03, damage: 0.02, ..z },
            Trait::Haggler => Bonus { trade: 0.05, ..z },
            Trait::Calm => Bonus { shield: 0.03, reload: 0.01, ..z },
            Trait::Restless => Bonus { turn: 0.04, repair: -0.02, ..z },
            Trait::Stargazer => Bonus { jump: 0.03, jump_fuel: 0.02, ..z },
            Trait::HardHeaded => Bonus { shield: 0.05, turn: -0.02, ..z },
            Trait::NightOwl => Bonus { scan: 0.03, repair: 0.01, ..z },
            Trait::Drillmaster => Bonus { reload: 0.05, trade: -0.01, ..z },
            Trait::Careful => Bonus { repair: 0.03, shield: 0.02, thrust: -0.02, ..z },
            Trait::HotTempered => Bonus { damage: 0.06, trade: -0.04, ..z },
            Trait::Patient => Bonus { scan: 0.02, jump_fuel: 0.03, ..z },
            Trait::Generous => Bonus { trade: -0.03, repair: 0.03, shield: 0.02, ..z },
            Trait::OldHand => Bonus { thrust: 0.01, turn: 0.01, repair: 0.01, fuel: 0.02, ..z },
            Trait::Curious => Bonus { scan: 0.05, fuel: -0.01, ..z },
            Trait::Quiet => Bonus { scan: 0.02, trade: 0.01, ..z },
            Trait::Perfectionist => Bonus { repair: 0.04, damage: 0.02, reload: -0.02, ..z },
            Trait::Scavenger => Bonus { repair: 0.02, trade: 0.03, ..z },
            Trait::Daredevil => Bonus { turn: 0.06, thrust: 0.02, shield: -0.04, ..z },
        }
    }
}

// --- One person ---

#[derive(Clone, PartialEq, Debug)]
pub struct Person {
    pub name: String,
    /// Radio name.
    pub call: String,
    pub faction: Faction,
    pub role: Role,
    /// Decides the face and the voice.
    pub seed: u64,
    /// 0 to `TOP_RANK`.
    pub rank: u8,
    /// 1 to 10.
    pub skill: u8,
    /// Points toward the next level of skill.
    pub xp: u16,
    pub traits: [Trait; 2],
    /// Only for the portrait and the choice of names. Texts always say "they".
    pub woman: Option<bool>,
    pub home: String,
}

fn new_name(rng: &mut Rng, faction: Faction, woman: Option<bool>) -> String {
    let first = |r: &mut Rng| match woman {
        Some(true) => r.pick(WOMEN),
        Some(false) => r.pick(MEN),
        None => r.pick(ANY),
    };
    match faction {
        Faction::Human => format!("{} {}", first(rng), rng.pick(FAMILY)),
        Faction::Augmented => match rng.below(4) {
            0 => format!("{} {}", first(rng), rng.pick(FAMILY)) + &format!("-{}", 2 + rng.below(8)),
            1 => format!("{} {} {}", first(rng), rng.pick(GRAFT), rng.pick(&["II", "III", "IV", "V", "VI", "VII"])),
            _ => format!("{} {}-{}", first(rng), rng.pick(GRAFT), 1 + rng.below(19)),
        },
        Faction::Synthetic => match rng.below(5) {
            0 | 1 => format!("{} {}", rng.pick(CONCEPT), rng.pick(FORM)),
            2 | 3 => format!("{}-{:02}", rng.pick(CORE), 1 + rng.below(99)),
            _ => format!("{} of {}", rng.pick(FORM), ["Two", "Three", "Five", "Seven", "Eleven", "Many"][rng.below(6)]),
        },
    }
}

impl Person {
    pub fn new(seed: u64, faction: Faction, role: Role) -> Self {
        let mut rng = Rng(derive(seed, 0x9E09_1E00 + role as u64 * 8 + faction as u64));
        let woman = match (faction, rng.unit()) {
            (Faction::Synthetic, _) => None,
            (_, u) if u < 0.46 => Some(true),
            (_, u) if u < 0.92 => Some(false),
            _ => None,
        };
        let name = new_name(&mut rng, faction, woman);
        let call = match faction {
            Faction::Human => rng.pick(CALLS).to_string(),
            Faction::Augmented => format!("{} {}", rng.pick(CALLS), 2 + rng.below(8)),
            Faction::Synthetic => format!("{}{}-{}", (b'A' + rng.below(26) as u8) as char, (b'A' + rng.below(26) as u8) as char, 10 + rng.below(90)),
        };
        // Two throws, so that masters and beginners are both rare
        let skill = 1 + (rng.range(0.0, 5.0) + rng.range(0.0, 4.99)) as u8;
        let rank = match role {
            Role::Commander => 3,
            _ => ((skill as f32 / 10.0) * 3.0 + rng.range(-0.6, 0.9)).round().clamp(0.0, 3.0) as u8,
        };
        let a = rng.below(Trait::ALL.len());
        let b = (a + 1 + rng.below(Trait::ALL.len() - 1)) % Trait::ALL.len();
        let home = rng.pick(HOMES[faction as usize]).to_string();
        Person { name, call, faction, role, seed, rank, skill: skill.clamp(1, 10), xp: 0, traits: [Trait::ALL[a], Trait::ALL[b]], woman, home }
    }

    /// The rank alone: "Cmdr."
    pub fn rank_title(&self) -> &'static str {
        rank_title(self.faction, self.role, self.rank)
    }
    /// Rank and full name: "Cmdr. Vincent Mark".
    pub fn title(&self) -> String {
        format!("{} {}", self.rank_title(), self.name)
    }
    /// Rank and last name, for short lines on the radio: "Cmdr. Mark".
    pub fn short(&self) -> String {
        let last = if self.faction == Faction::Human { self.name.split(' ').next_back().unwrap_or(&self.name) } else { &self.name };
        format!("{} {last}", self.rank_title())
    }
    /// A name chosen by the player; signs that would break a save are dropped. Empty names are refused.
    pub fn rename(&mut self, name: &str) -> bool {
        let n: String = clean(name).split_whitespace().collect::<Vec<_>>().join(" ").chars().take(28).collect();
        let ok = !n.trim().is_empty();
        if ok { self.name = n.trim().to_string(); }
        ok
    }
    /// Skill as a grade, E to SS.
    pub fn grade(&self) -> Grade {
        [Grade::E, Grade::E, Grade::D, Grade::D, Grade::C, Grade::C, Grade::B, Grade::A, Grade::S, Grade::SS][self.skill.clamp(1, 10) as usize - 1]
    }
    /// Role times skill plus character.
    pub fn bonus(&self) -> Bonus {
        let k = 0.25 + 0.075 * self.skill.clamp(1, 10) as f32;
        let b = Bonus::default().plus(&self.role.bonus(), k);
        // A character counts on a ship only for people who work there
        if self.role.is_crew() { self.traits.iter().fold(b, |b, t| b.plus(&t.bonus(), 0.8)) } else { b }
    }
    /// Credits per hour of play.
    pub fn salary(&self) -> i64 {
        let s = [90, 110, 140, 180, 220, 290, 360, 600, 1_000, 1_800][self.skill.clamp(1, 10) as usize - 1];
        s * (10 + self.rank.min(TOP_RANK) as i64) / 10
    }
    /// One payment to sign on.
    pub fn fee(&self) -> i64 {
        self.salary() * 8
    }
    /// Points needed for the next level of skill, or None at the top.
    pub fn next_level(&self) -> Option<u16> {
        (self.skill < 10).then_some(20 * self.skill.max(1) as u16)
    }
    /// Adds experience, or takes some away; true when the skill rose. A level is never lost.
    pub fn learn(&mut self, points: i32) -> bool {
        let mut x = (self.xp as i32).saturating_add(points).max(0);
        let before = self.skill;
        while let Some(need) = self.next_level() {
            if x < need as i32 { break; }
            x -= need as i32;
            self.skill += 1;
        }
        self.xp = if self.skill >= 10 { 0 } else { x as u16 };
        self.skill > before
    }

    pub fn encode(&self) -> String {
        let w = match self.woman { None => 0, Some(true) => 1, Some(false) => 2 };
        format!("{},{},{:x},{},{},{},{},{},{},{},{},{}", self.faction as u8, self.role as u8, self.seed, self.rank, self.skill, self.xp, self.traits[0] as u8, self.traits[1] as u8, w, clean(&self.name), clean(&self.call), clean(&self.home).replace(", ", "~ ").replace(',', "~"))
    }
    pub fn decode(s: &str) -> Option<Self> {
        let f: Vec<&str> = s.split(',').collect();
        if f.len() != 12 || f[9].trim().is_empty() { return None; }
        let n = |i: usize| f[i].parse::<usize>().ok();
        Some(Person {
            faction: *Faction::ALL.get(n(0)?)?,
            role: *Role::ALL.get(n(1)?)?,
            seed: u64::from_str_radix(f[2], 16).ok()?,
            rank: n(3)?.min(TOP_RANK as usize) as u8,
            skill: n(4)?.clamp(1, 10) as u8,
            xp: n(5)?.min(1000) as u16,
            traits: [*Trait::ALL.get(n(6)?)?, *Trait::ALL.get(n(7)?)?],
            woman: match n(8)? { 0 => None, 1 => Some(true), 2 => Some(false), _ => return None },
            name: f[9].into(),
            call: f[10].into(),
            home: f[11].replace('~', ","),
        })
    }
}

/// Without the signs that separate fields in a save.
fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control() && !matches!(c, '=' | ';' | '|' | '~')).collect::<String>().replace(',', if s.contains(", ") { "," } else { "" })
}

/// Two or three plain sentences about somebody.
pub fn bio(p: &Person) -> String {
    let mut rng = Rng(derive(p.seed, 0xB10));
    let years = 2 + p.skill as usize * 2 + rng.below(5);
    let origin = match p.faction {
        Faction::Human => format!("{} grew up {} {}", p.name, if p.home.starts_with("a ") || p.home.starts_with("the ") { "on" } else { "in" }, p.home),
        Faction::Augmented => format!("{} took their first implants at {}", p.name, p.home),
        Faction::Synthetic => format!("{} first came online at {}", p.name, p.home),
    };
    let work: &[&str] = match p.role {
        Role::Commander => &["has led crews for {} years", "has held a command for {} years"],
        Role::Pilot => &["has flown for {} years", "has {} years at the controls"],
        Role::Engineer => &["has kept reactors alive for {} years", "has repaired ships for {} years"],
        Role::Gunner => &["has served weapons for {} years", "has {} years of gunnery behind them"],
        Role::Navigator => &["has plotted jumps for {} years", "has drawn star charts for {} years"],
        Role::Medic => &["has patched up crews for {} years", "has worked in sick bays for {} years"],
        Role::Quartermaster => &["has run cargo holds for {} years", "has kept the books of ships for {} years"],
        Role::Science => &["has studied strange signals for {} years", "has run ship laboratories for {} years"],
        Role::Comms => &["has listened to the radio for {} years", "has spoken for ships for {} years"],
        Role::Security => &["has guarded airlocks for {} years", "has trained boarding teams for {} years"],
        Role::Governor => &["has run this colony for {} years", "has held office for {} years"],
        Role::Harbourmaster => &["has guided ships home for {} years", "has run docks for {} years"],
        Role::Trader => &["has traded between the stars for {} years", "has moved goods for {} years"],
        Role::Broker => &["has made deals for {} years", "has known everybody in port for {} years"],
        Role::Pirate => &["has been wanted for {} years", "has robbed freighters for {} years"],
        Role::Police => &["has patrolled these lanes for {} years", "has worn the badge for {} years"],
        Role::Scientist => &["has published on dead stars for {} years", "has led field stations for {} years"],
        Role::Settler => &["has worked new ground for {} years", "has built shelters for {} years"],
    };
    let work = rng.pick(work).replace("{}", &years.to_string());
    let [a, b] = p.traits;
    let both = if rng.chance(0.5) { format!("They {}, and they {}.", a.text(), b.text()) } else { format!("They {}. On the radio they answer to \"{}\".", a.text(), p.call) };
    format!("{origin} and {work}. {both}")
}

// --- A crew ---

#[derive(Clone, PartialEq, Debug)]
pub struct Crew {
    /// The person in the chair. A drone has a remote operator instead.
    pub commander: Person,
    pub officers: Vec<Person>,
}

/// Posts for officers on a ship of this class, the commander not counted.
pub fn posts(hull: Hull) -> &'static [Role] {
    use Role::*;
    match hull {
        Hull::Drone => &[],
        Hull::Fighter => &[Engineer],
        Hull::Sloop => &[Engineer, Navigator],
        Hull::Freighter => &[Pilot, Engineer, Quartermaster],
        Hull::Frigate => &[Pilot, Engineer, Gunner, Navigator],
        Hull::Destroyer => &[Pilot, Engineer, Gunner, Navigator, Medic],
        Hull::Cruiser => &[Pilot, Engineer, Gunner, Navigator, Medic, Security],
        Hull::Battleship => &[Pilot, Engineer, Gunner, Navigator, Medic, Security, Comms],
        Hull::Capital => &[Pilot, Engineer, Gunner, Navigator, Medic, Security, Comms, Science],
        Hull::Titan => &[Pilot, Engineer, Gunner, Navigator, Medic, Security, Comms, Science, Quartermaster, Engineer],
    }
}

/// Rank of the commander of such a ship.
fn command_rank(hull: Hull) -> u8 {
    [1, 3, 3, 3, 3, 3, 4, 4, 5, 5][hull as usize]
}

impl Crew {
    /// A full crew, somebody at every post.
    pub fn new(seed: u64, faction: Faction, hull: Hull) -> Self {
        let mut commander = Person::new(derive(seed, 0xC0), faction, Role::Commander);
        commander.rank = command_rank(hull);
        let mut officers: Vec<Person> = Vec::new();
        for (i, &role) in posts(hull).iter().enumerate() {
            let mut p = Person::new(derive(seed, 0xC1 + i as u64), faction, role);
            // Nobody shares a name with somebody else on board
            for n in 1..9 {
                if p.name != commander.name && officers.iter().all(|o| o.name != p.name) { break; }
                p = Person::new(derive(seed, 0xC1 + i as u64 + n * 64), faction, role);
            }
            p.rank = p.rank.min(commander.rank.saturating_sub(1));
            officers.push(p);
        }
        Crew { commander, officers }
    }
    /// The commander alone, for a player who starts small.
    pub fn alone(commander: Person) -> Self {
        Crew { commander, officers: Vec::new() }
    }

    /// Everybody together. A second officer at the same post adds half as much.
    pub fn bonus(&self) -> Bonus {
        let mut b = self.commander.bonus();
        for (i, p) in self.officers.iter().enumerate() {
            let second = self.officers[..i].iter().any(|o| o.role == p.role);
            b = b.plus(&p.bonus(), if second { 0.5 } else { 1.0 });
        }
        let mut v = b.values();
        v.iter_mut().for_each(|x| *x = x.clamp(-0.2, 0.4));
        let mut b = Bonus::from_values(v);
        // Fuel can be saved, not made
        b.jump_fuel = b.jump_fuel.clamp(0.0, 0.3);
        b.fuel = b.fuel.clamp(-0.1, 0.3);
        b
    }
    /// Credits per hour of play for the officers. The commander takes what is left.
    pub fn salary(&self) -> i64 {
        self.officers.iter().map(Person::salary).sum()
    }
    /// Posts without anybody, on a ship of this class.
    pub fn free(&self, hull: Hull) -> Vec<Role> {
        let mut left = posts(hull).to_vec();
        for o in &self.officers {
            if let Some(i) = left.iter().position(|r| *r == o.role) { left.remove(i); }
        }
        left
    }
    /// Takes somebody on board; gives them back when there is no free post for them.
    pub fn hire(&mut self, p: Person, hull: Hull) -> Result<(), Person> {
        if self.free(hull).contains(&p.role) {
            self.officers.push(p);
            Ok(())
        } else {
            Err(p)
        }
    }
    pub fn dismiss(&mut self, i: usize) -> Option<Person> {
        (i < self.officers.len()).then(|| self.officers.remove(i))
    }
    pub fn officer(&self, role: Role) -> Option<&Person> {
        if role == Role::Commander { Some(&self.commander) } else { self.officers.iter().find(|o| o.role == role) }
    }
    /// Commander first, then the officers.
    pub fn everybody(&self) -> impl Iterator<Item = &Person> {
        std::iter::once(&self.commander).chain(self.officers.iter())
    }
    /// Officers who have no post on another ship, taken off the list. Call this after a change of ship.
    pub fn fit_to(&mut self, hull: Hull) -> Vec<Person> {
        let all = std::mem::take(&mut self.officers);
        self.commander.rank = self.commander.rank.max(command_rank(hull));
        all.into_iter().filter_map(|p| self.hire(p, hull).err()).collect()
    }

    pub fn encode(&self) -> String {
        self.everybody().map(Person::encode).collect::<Vec<_>>().join(";")
    }
    pub fn decode(s: &str) -> Option<Self> {
        let mut all = s.split(';').map(Person::decode).collect::<Option<Vec<_>>>()?;
        if all.len() > 11 || all[0].role != Role::Commander { return None; }
        let commander = all.remove(0);
        Some(Crew { commander, officers: all })
    }
}

/// People who look for work in a port; the same seed (place and day) gives the same people.
pub fn candidates(seed: u64, faction: Faction, count: usize) -> Vec<Person> {
    let mut rng = Rng(derive(seed, 0xCA4D));
    (0..count.min(24)).map(|i| {
        let role = Role::CREW[(rng.below(3) + i * 4) % Role::CREW.len()];
        // Most are locals
        let f = if rng.chance(0.75) { faction } else { rng.pick(&Faction::ALL) };
        Person::new(derive(seed, 0x4000 + i as u64), f, role)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn lists_are_long_and_clean() {
        assert!(WOMEN.len() + MEN.len() + ANY.len() >= 200 && FAMILY.len() >= 200, "{} {}", WOMEN.len() + MEN.len() + ANY.len(), FAMILY.len());
        for l in [WOMEN, MEN, ANY, FAMILY, GRAFT, CONCEPT, FORM, CORE, CALLS] {
            assert_eq!(l.iter().collect::<HashSet<_>>().len(), l.len(), "double in {}", l[0]);
        }
        assert!(MEN.contains(&"Vincent") && FAMILY.contains(&"Mark"));
    }

    #[test]
    fn everybody_is_whole() {
        let mut names = HashSet::new();
        for s in 0..6000u64 {
            let (f, r) = (Faction::ALL[s as usize % 3], Role::ALL[(s / 3) as usize % 18]);
            let p = Person::new(derive(1, s), f, r);
            assert_eq!(p, Person::new(derive(1, s), f, r));
            assert_ne!(p.traits[0], p.traits[1]);
            assert!((1..=10).contains(&p.skill) && p.rank <= TOP_RANK);
            assert!(p.title().len() < 48 && p.name.len() >= 3, "{}", p.title());
            assert_eq!(Person::decode(&p.encode()).as_ref(), Some(&p), "{}", p.encode());
            assert!(!p.encode().contains(['\n', '=', ';']));
            for v in p.bonus().values() { assert!((-0.10..=0.24).contains(&v)); }
            let b = bio(&p);
            assert!(b.ends_with('.') || b.ends_with("\"."));
            assert!(!b.contains("{}") && !b.contains("  ") && b.len() < 330, "{b}");
            assert!(p.salary() > 0);
            names.insert(p.name);
        }
        assert!(names.len() > 4200, "{}", names.len());
    }

    #[test]
    fn titles_follow_the_example() {
        let mut p = Person::new(5, Faction::Human, Role::Commander);
        assert!(p.rename("  Vincent   Mark "));
        assert_eq!(p.title(), "Cmdr. Vincent Mark");
        assert_eq!(p.short(), "Cmdr. Mark");
        assert!(!p.rename(" =; "));
        assert!(p.rename("A=b;c,d\n"));
        assert_eq!(p.name, "Abcd");
        assert_eq!(Person::decode(&p.encode()), Some(p));
    }

    #[test]
    fn crews_fit_their_ships() {
        for h in Hull::ALL {
            for f in Faction::ALL {
                for s in 0..40 {
                    let c = Crew::new(s, f, h);
                    assert_eq!(c.officers.len(), posts(h).len());
                    assert!(c.free(h).is_empty());
                    assert_eq!(c.everybody().map(|p| &p.name).collect::<HashSet<_>>().len(), c.officers.len() + 1);
                    assert_eq!(Crew::decode(&c.encode()), Some(c.clone()));
                    let b = c.bonus();
                    assert!((0.0..=0.3).contains(&b.jump_fuel));
                    for v in b.values() { assert!((-0.2..=0.4).contains(&v)); }
                    assert!(!c.encode().contains(['\n', '=']));
                }
            }
        }
        assert_eq!(posts(Hull::Drone).len(), 0);
        assert_eq!(posts(Hull::Titan).len(), 10);
        assert!(Hull::ALL.windows(2).all(|w| posts(w[0]).len() <= posts(w[1]).len()));
        assert!(Crew::new(3, Faction::Human, Hull::Titan).salary() > Crew::new(3, Faction::Human, Hull::Sloop).salary());
    }

    #[test]
    fn hiring_and_leaving() {
        let mut c = Crew::alone(Person::new(1, Faction::Human, Role::Commander));
        assert_eq!(c.salary(), 0);
        let nav = Person::new(2, Faction::Synthetic, Role::Navigator);
        assert!(c.hire(nav.clone(), Hull::Fighter).is_err());
        let before = c.bonus().jump_fuel;
        assert!(c.hire(nav.clone(), Hull::Sloop).is_ok());
        assert!(c.hire(nav, Hull::Sloop).is_err());
        assert!(c.bonus().jump_fuel >= before);
        assert_eq!(c.free(Hull::Sloop), vec![Role::Engineer]);
        assert_eq!(c.fit_to(Hull::Fighter).len(), 1);
        assert!(c.dismiss(0).is_none());
        assert!(candidates(9, Faction::Augmented, 6).iter().all(|p| Role::CREW.contains(&p.role)));
    }

    #[test]
    fn learning() {
        let mut p = Person::new(8, Faction::Human, Role::Gunner);
        p.skill = 1;
        assert!(!p.learn(5) && !p.learn(-50) && p.xp == 0);
        assert!(p.learn(20) && p.skill == 2);
        assert!(p.learn(i32::MAX) && p.skill == 10 && p.next_level().is_none() && !p.learn(500));
    }

    #[test]
    fn broken_saves_are_refused() {
        let good = Crew::new(4, Faction::Augmented, Hull::Frigate).encode();
        for cut in 0..good.len() {
            if good.is_char_boundary(cut) { let _ = Crew::decode(&good[..cut]); }
        }
        for bad in ["", ";", ",,,,,,,,,,,", "9,0,1,1,1,1,1,1,1,a,b,c", "0,99,1,1,1,1,1,1,1,a,b,c", "0,0,zz,1,1,1,1,1,1,a,b,c", "0,1,1,1,1,1,1,1,1,a,b,c"] {
            assert!(Crew::decode(bad).is_none(), "{bad}");
        }
    }
}
