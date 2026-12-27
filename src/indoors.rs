//! The insides of the buildings of a town, floor by floor, and the halls where machines work. A building gets its use, its
//! plan and its rooms from its number, so that it looks the same at every visit. Rules only; drawing is in `hall.rs`.

use crate::deck::{Deck, Desk, Room, Site, Tile, Use};
use crate::kinds::Faction;
use crate::plan::{Build, Nook, Want};
use crate::rng::{derive, Rng};
use crate::shape::{Block, Shape};
use macroquad::math::{vec2, Vec2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// What a building is there for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum House { Flats, Shops, Arcade, Offices, Factory, Works, Refinery, Farm, Clinic, Lab, Depot }

impl House {
    pub const ALL: [House; 11] = [House::Flats, House::Shops, House::Arcade, House::Offices, House::Factory, House::Works, House::Refinery, House::Farm, House::Clinic, House::Lab, House::Depot];
    pub fn of(id: u64) -> House {
        use House::*;
        let mut r = Rng(derive(id, 0x40));
        r.pick(&[Flats, Flats, Flats, Shops, Shops, Arcade, Offices, Factory, Factory, Works, Works, Refinery, Farm, Farm, Clinic, Lab, Depot])
    }
    pub fn name(self) -> &'static str {
        ["Flats", "Shops", "Arcade", "Offices", "Factory", "Robot works", "Refinery", "Vertical farm", "Clinic", "Laboratory", "Depot"][self as usize]
    }
    pub fn icon(self) -> &'static str {
        self.rooms(0, &mut Rng(1)).0.unwrap_or([Room::Homes, Room::Market, Room::Arcade, Room::Office, Room::Factory, Room::Assembly, Room::Refinery, Room::Farm, Room::Sickbay, Room::Lab, Room::Hold][self as usize]).icon()
    }
    /// How many floors the building has.
    pub fn floors(self, id: u64) -> u8 {
        let most = match self { House::Flats | House::Offices => 9, House::Farm => 6, House::Shops | House::Clinic | House::Lab => 4, _ => 2 };
        1 + (derive(id, 0x41) % most) as u8
    }
    /// The great hall of a floor, if there is one, and the smaller rooms.
    fn rooms(self, floor: u8, r: &mut Rng) -> (Option<Room>, Vec<Room>) {
        use Room::*;
        let up = floor > 0;
        let mut some = |list: &[Room], n: usize| -> Vec<Room> { (0..n).map(|_| r.pick(list)).collect() };
        match self {
            House::Flats if up => (None, some(&[Homes, Homes, Homes, Quarters, Cafe], 6)),
            House::Flats => (None, [vec![Cafe, Office], some(&[Homes, Homes, Garden, Market], 4)].concat()),
            House::Shops => (None, [vec![Market, Cafe], some(&[Market, Market, Cafe, Lounge, Arcade, Services], 4)].concat()),
            House::Arcade if up => (None, [vec![Arcade, Lounge], some(&[Cafe, Arcade, Office], 3)].concat()),
            House::Arcade => (Some(Arcade), some(&[Cafe, Lounge, Office], 3)),
            House::Offices => (None, [vec![Office, Missions], some(&[Office, Office, Mess, Lab, Cafe], 4)].concat()),
            House::Factory if up => (Some(Assembly), some(&[Office, Mess, Quarters, Lab], 3)),
            House::Factory => (Some(Factory), some(&[Hold, Mess, Office, Air], 3)),
            House::Works => (Some(Assembly), some(&[Hold, Lab, Mess, Outfitting], 3)),
            House::Refinery => (Some(Refinery), some(&[Hold, Air, Office, Mess], 3)),
            House::Farm => (Some(Farm), some(&[Hold, Lab, Air, Cafe], 3)),
            House::Clinic => (None, [vec![Sickbay, Office], some(&[Sickbay, Sickbay, Lab, Cafe], 4)].concat()),
            House::Lab => (None, [vec![Lab, Lab], some(&[Lab, Office, Farm, Mess, Lab], 4)].concat()),
            House::Depot => (Some(Hold), some(&[Office, Mess, Services], 3)),
        }
    }
}

impl Deck {
    /// One floor of a building. The way out and the lift are at the ends of its corridor.
    pub fn house(id: u64, kind: House, floor: u8, faction: Faction) -> Deck {
        (0..12).find_map(|k| house(id, kind, floor, faction, k)).expect("a house has room for its rooms")
    }
}

fn house(id: u64, kind: House, floor: u8, faction: Faction, turn: u64) -> Option<Deck> {
    let seed = derive(id, 0x100 + floor as u64);
    let mut b = Build::new(Site::House { id, kind, floor }, faction, seed);
    b.d.mix = 0.5;
    b.door = 2.2;
    let mut r = Rng(derive(seed, 0x50 + turn));
    let (great, mut small) = kind.rooms(floor, &mut Rng(derive(seed, 0x51)));
    let hall = b.zone(Room::Hall, vec2(0.0, -4.0));
    let floor_of = |room: Room| if matches!(room, Room::Garden | Room::Homes | Room::Cafe | Room::Lounge | Room::Arcade) { Tile::Lounge } else { Tile::Floor };
    let want = |room, wide, deep| Want { room, wide, deep, floor: floor_of(room), pod: false };
    let mut lanes = vec![];
    // Corridors through a building of some 26 metres
    let long = 22.0;
    let round = great.is_none() && r.chance(0.38);
    let end = if round {
        // Rooms around a court, with a gallery in between
        let c = vec2(0.0, -13.0);
        let sides = if faction == Faction::Synthetic { 6 } else { r.pick(&[0, 0, 8]) };
        let lane = b.lane(Shape::ring(c, 3.9, 6.6, sides, PI / 2.0), hall, false);
        b.slab(Shape::ring(c, 0.0, 4.1, sides, PI / 2.0), Tile::Lounge, hall, false);
        let stem = b.line(vec2(0.0, 0.0), vec2(0.0, -7.2), 3.0, hall, false);
        lanes.extend([lane, stem]);
        b.keep.push(Block::way(vec2(0.0, 0.0), c + vec2(0.0, 4.2), 2.4));
        let n = small.len().min(5);
        for (i, room) in small.drain(..n).enumerate() {
            let a = PI / 2.0 + TAU * (i as f32 + 1.0) / (n as f32 + 1.0);
            (0..14).find_map(|k| {
                let off = (k / 2) as f32 * 0.05 * if k % 2 == 0 { 1.0 } else { -1.0 };
                // A ring begins at its own angle
                let s = match b.shape(lane) { Shape::Arc { a0, a1, .. } => (a + off - a0).rem_euclid(TAU) / (a1 - a0), _ => 0.5 };
                b.attach(lane, s, 1.0, want(room, 7.6, 6.0))
            });
        }
        if r.chance(0.5) { b.put("fountain", c, 0.0); } else { b.put("tree", c, 0.0); }
        let at = c + Vec2::from_angle(-FRAC_PI_2) * 5.2;
        at
    } else {
        let lane = b.line(vec2(0.0, 0.0), vec2(0.0, -long), 3.4, hall, false);
        lanes.push(lane);
        let side = if r.chance(0.5) { 1.0 } else { -1.0 };
        if let Some(room) = great {
            let w = want(room, 20.0, 15.5);
            [0.5, 0.47, 0.53, 0.44, 0.56].into_iter().find_map(|s| b.attach(lane, s, side, w))?;
        }
        for k in [side, -side] {
            if great.is_some() && k == side { continue }
            let mut x = 0.9;
            while !small.is_empty() {
                let wide = r.range(6.2, 8.8).min(long - 0.9 - x);
                if wide < 5.6 { break }
                let room = small[0];
                let deep = if great.is_some() { 6.4 } else { r.range(7.6, 9.6) };
                if b.attach(lane, (x + wide * 0.5) / long, k, want(room, wide, deep)).is_some() { small.remove(0); }
                x += wide + 1.3;
            }
        }
        vec2(0.0, -long + 1.1)
    };
    if b.d.zones.len() < 4 {
        return None;
    }
    let door = vec2(0.0, -0.9);
    b.keep.push(Block::new(door, vec2(1.6, 1.2), 0.0));
    b.keep.push(Block::new(end, vec2(1.3, 1.1), 0.0));
    let floors = kind.floors(id);
    let (title, verb) = if floor == 0 { ("Front door", "Go outside") } else { ("Stairs", "Down to the street") };
    b.d.desks.push(Desk { what: Use::Outside, pos: door + vec2(0.0, 0.4), spot: door, title, verb, person: None });
    if floors > 1 {
        b.d.desks.push(Desk { what: Use::Lift, pos: end, spot: end, title: "Lift", verb: if floor + 1 < floors { "One floor up" } else { "To the ground floor" }, person: None });
    }
    for z in 1..b.d.zones.len() {
        b.furnish(z);
    }
    for l in lanes {
        let s = b.slab_of(l);
        b.rim(s, &["plant1", "sofa", "board", "plant2", "terminal"], 4.4);
    }
    b.finish();
    // Games of the arcade that the pilot can play, too
    let toys: Vec<Vec2> = b.d.seats.iter().filter(|s| s.at == "terminal" && b.d.zones[s.zone].room == Room::Arcade).map(|s| s.way).take(4).collect();
    for p in toys {
        if b.d.desks.iter().all(|d| d.spot.distance(p) > 2.0) {
            b.d.desks.push(Desk { what: Use::Play, pos: p, spot: p, title: "Arcade machine", verb: "Play", person: None });
        }
    }
    b.d.pos = door + vec2(0.0, -0.4);
    b.d.face = -FRAC_PI_2;
    b.d.crowd = 9 + r.below(7);
    b.d.connected().ok()?;
    crate::social::fill(&mut b.d);
    Some(b.d)
}

impl Build {
    /// Puts something down even beside or above other things, as long as it stands on the floor and in nobody's way.
    fn lay(&mut self, n: Nook, kind: &'static str, x: f32, y: f32, turn: f32) -> bool {
        let (pos, turn) = (n.at(x, y), n.turn(turn));
        let b = Block::new(pos, crate::deck::half(kind), turn);
        if b.corners().iter().any(|p| !self.d.open(*p)) || self.keep.iter().any(|k| k.meets(&b, 0.0)) {
            return false;
        }
        self.place(kind, pos, turn);
        true
    }
    /// A conveyor along the room from `x0` to `x1`.
    fn conveyor(&mut self, n: Nook, x0: f32, x1: f32, y: f32) -> Vec<f32> {
        let k = ((x1 - x0) / 3.0).floor().max(0.0) as i32;
        let first = (x0 + x1) * 0.5 - (k - 1) as f32 * 1.5;
        (0..k).map(|i| first + i as f32 * 3.0).filter(|x| self.lay(n, "belt", *x, y, 0.0)).collect()
    }
    /// Halls full of machines. `false` for every other room.
    pub(crate) fn works(&mut self, room: Room, n: Nook) -> bool {
        let (w, h) = (n.w * 0.5, n.h);
        let q = FRAC_PI_2;
        match room {
            Room::Factory if w > 6.0 && h > 9.0 => {
                let y = (h * 0.45 - 1.6).max(4.4);
                let line = self.conveyor(n, -w + 1.2, w - 2.6, y);
                // Presses stand over the belt, robots beside it
                for (i, x) in line.iter().enumerate() {
                    if i % 3 == 1 { self.lay(n, "press", *x, y, 0.0); }
                }
                self.side(n, "furnace", -1.0, 1.9, 0.0);
                self.side(n, "vat", 1.0, 1.9, 0.0);
                for (i, x) in line.iter().enumerate() {
                    if i % 3 != 1 && self.put("armbase", n.at(*x, y + 1.75), n.turn(0.0)) { self.put("crate1", n.at(*x, y + 4.1), n.turn(0.0)); }
                }
                self.side(n, "jig", 1.0, h - 3.6, 0.0);
                self.side(n, "crate2", -1.0, h - 2.6, 0.0);
                self.side(n, "container", -1.0, h - 5.6, 0.0);
                self.side(n, "terminal", -1.0, h - 1.4, q);
            }
            Room::Assembly if w > 6.0 && h > 8.0 => {
                self.conveyor(n, -w + 1.0, w - 1.0, 1.2);
                for side in [-1.0, 1.0] {
                    let (x, y) = (side * (w * 0.5 + 0.6), (h * 0.5).max(5.4));
                    if self.put("jig", n.at(x, y), n.turn(0.0)) {
                        for (dx, dy) in [(-1.2, -2.7), (1.2, 2.7), (3.4, 0.0), (-3.4, 0.0)] { self.put("armbase", n.at(x + dx, y + dy), n.turn(0.0)); }
                    }
                    self.side(n, "crate1", side, h - 1.4, 0.0);
                    self.side(n, "rack", side, h - 3.4, -q * side);
                }
            }
            Room::Refinery if w > 6.0 && h > 8.0 => {
                for i in 0..3 { self.put("column", n.at(-w + 2.0 + i as f32 * 3.5, 1.9), n.turn(0.0)); }
                self.side(n, "vat", 1.0, 2.2, 0.0);
                self.side(n, "furnace", -1.0, h * 0.5 + 1.0, 0.0);
                self.side(n, "vat", 1.0, h * 0.5 + 0.9, 0.0);
                self.put("vat", n.at(w - 6.6, 2.2), n.turn(0.0));
                self.side(n, "pump", -1.0, h - 1.4, 0.0);
                self.side(n, "barrels", 1.0, h - 1.3, 0.0);
                self.put("terminal", n.at(-w * 0.45, h * 0.5 + 1.0), n.turn(0.0));
            }
            Room::Farm => {
                // Racks in rows, with an aisle in the middle and between them
                let mut y = 1.3;
                while y < h - 1.6 {
                    let mut x = 3.2;
                    while x < w - 1.6 {
                        for side in [-1.0, 1.0] { self.put("hydro", n.at(side * x, y), n.turn(0.0)); }
                        x += 4.0;
                    }
                    y += 3.1;
                }
                self.side(n, "pump", -1.0, h - 1.0, 0.0);
                self.side(n, "barrels", 1.0, h - 1.0, 0.0);
            }
            _ => return false,
        }
        true
    }
}
