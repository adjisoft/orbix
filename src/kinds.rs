//! Words that every part of the game shares: factions, grades of equipment, ship classes. No logic beyond small tables.

/// Who built it and who flies it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Faction { Human, Augmented, Synthetic }

impl Faction {
    pub const ALL: [Faction; 3] = [Faction::Human, Faction::Augmented, Faction::Synthetic];
    pub fn name(self) -> &'static str {
        ["Terran Concord", "Meridian Covenant", "Axiom"][self as usize]
    }
    pub fn people(self) -> &'static str {
        ["Human", "Half human, half AI", "Full AI"][self as usize]
    }
    /// Part of file names, such as `fighter_human.png`.
    pub fn key(self) -> &'static str {
        ["human", "augmented", "synthetic"][self as usize]
    }
    pub fn color(self) -> [f32; 3] {
        [[0.38, 0.88, 0.84], [1.0, 0.71, 0.32], [0.74, 0.52, 1.0]][self as usize]
    }
}

/// Quality of ships, modules and weapons. U is unidentified: found, never sold.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Grade { E, D, C, B, A, S, SS, U }

impl Grade {
    pub const ALL: [Grade; 8] = [Grade::E, Grade::D, Grade::C, Grade::B, Grade::A, Grade::S, Grade::SS, Grade::U];
    pub fn name(self) -> &'static str {
        ["E", "D", "C", "B", "A", "S", "SS", "U"][self as usize]
    }
    pub fn color(self) -> [f32; 3] {
        [[0.62, 0.66, 0.70], [0.72, 0.80, 0.84], [0.42, 0.84, 0.52], [0.35, 0.68, 1.0], [0.72, 0.50, 1.0], [1.0, 0.72, 0.28], [1.0, 0.40, 0.32], [0.95, 0.30, 0.85]][self as usize]
    }
}

/// Level of technology, 1 to 3.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Tech { T1, T2, T3 }

impl Tech {
    pub const ALL: [Tech; 3] = [Tech::T1, Tech::T2, Tech::T3];
    pub fn name(self) -> &'static str {
        ["T1", "T2", "T3"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Hull { Drone, Fighter, Sloop, Freighter, Frigate, Destroyer, Cruiser, Battleship, Capital, Titan }

impl Hull {
    pub const ALL: [Hull; 10] = [Hull::Drone, Hull::Fighter, Hull::Sloop, Hull::Freighter, Hull::Frigate, Hull::Destroyer, Hull::Cruiser, Hull::Battleship, Hull::Capital, Hull::Titan];
    pub fn name(self) -> &'static str {
        ["Drone", "Fighter", "Sloop", "Freighter", "Frigate", "Destroyer", "Cruiser", "Battleship", "Capital ship", "Titan"][self as usize]
    }
    /// Part of file names, such as `fighter_human.png`.
    pub fn key(self) -> &'static str {
        ["drone", "fighter", "sloop", "freighter", "frigate", "destroyer", "cruiser", "battleship", "capital", "titan"][self as usize]
    }
    /// True length, metres.
    pub fn length(self) -> f32 {
        [6.0, 18.0, 36.0, 140.0, 180.0, 320.0, 560.0, 1100.0, 2200.0, 5200.0][self as usize]
    }
}
