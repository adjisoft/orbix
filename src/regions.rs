//! Regions of worlds with solid ground: real places on the worlds of the Solar System, made-up names elsewhere. Some of
//! them have a station on the ground. A world is known when people live in its system; all others are for explorers.

use crate::economy::Trade;
use crate::galaxy::{Body, Star, World};
use crate::rng::{derive, Rng};

/// What the ground is like, which decides soils, buildings and what can be found.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ground { City, Coast, Plain, Desert, Ice, Forest, Mountain, Crater, Volcano, Sea }

impl Ground {
    pub fn name(self) -> &'static str {
        ["City", "Coast", "Plain", "Desert", "Ice", "Forest", "Mountains", "Crater", "Volcano", "Sea shore"][self as usize]
    }
    /// How likely life, minerals and metals are, compared with the average of the world.
    fn rich(self) -> [f32; 3] {
        match self {
            Ground::City => [0.3, 0.3, 0.3],
            Ground::Coast | Ground::Sea => [1.5, 0.8, 0.6],
            Ground::Plain => [1.0, 1.0, 0.9],
            Ground::Desert => [0.4, 1.3, 1.1],
            Ground::Ice => [0.6, 1.2, 0.6],
            Ground::Forest => [1.9, 0.5, 0.5],
            Ground::Mountain => [0.5, 1.4, 1.4],
            Ground::Crater => [0.4, 1.0, 1.7],
            Ground::Volcano => [0.4, 1.5, 1.6],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Region {
    pub name: String,
    /// Degrees, north and east positive.
    pub lat: f32, pub lon: f32,
    pub ground: Ground,
    pub people: f64,
    pub about: String,
    pub seed: u64,
    /// Chances of life, minerals and metals, 0 to 1.
    pub rich: [f32; 3],
    /// Name and trade of the station on the ground.
    pub port: Option<(String, Trade)>,
}

struct Place(&'static str, &'static str, f32, f32, Ground, f64, Option<Trade>, &'static str);

/// Real names and places. Future populations and what is said about the cities are inventions.
#[rustfmt::skip]
const PLACES: &[Place] = &[
    Place("Earth", "New York", 40.7, -74.0, Ground::City, 24.0, Some(Trade::Tourism), "Towers behind a sea wall. The council of the Terran Concord meets here."),
    Place("Earth", "California", 36.8, -119.8, Ground::Coast, 48.0, Some(Trade::Technology), "Launch rails run along the old coast road. Every second pilot learned to fly here."),
    Place("Earth", "Shenzhen", 22.5, 114.1, Ground::City, 31.0, Some(Trade::Industry), "Half of all ship computers come from here. People and AI share the workshops."),
    Place("Earth", "Jakarta", -6.2, 106.8, Ground::Sea, 35.0, Some(Trade::Colony), "The old town is a lagoon, the new one stands on stilts above it."),
    Place("Earth", "Tokyo", 35.7, 139.7, Ground::City, 33.0, Some(Trade::Technology), "The largest union of free AI on Earth has its hall here."),
    Place("Earth", "London", 51.5, -0.1, Ground::City, 12.0, Some(Trade::Tourism), "Insurance for every ship in the Concord is written behind the Thames barrier."),
    Place("Earth", "Lagos", 6.5, 3.4, Ground::City, 44.0, Some(Trade::Industry), "The youngest great city, and the busiest port for freight to orbit."),
    Place("Earth", "Sao Paulo", -23.6, -46.6, Ground::City, 27.0, Some(Trade::Agriculture), "Food for forty stations leaves from the fields around it."),
    Place("Earth", "Mumbai", 19.1, 72.9, Ground::City, 38.0, Some(Trade::Research), "Known for its medicine and for the longest queue at any spaceport."),
    Place("Earth", "Sydney", -33.9, 151.2, Ground::Coast, 9.0, Some(Trade::Military), "The Concord Navy trains its crews in the bay."),
    Place("Earth", "Sahara", 23.4, 12.0, Ground::Desert, 0.4, None, "Solar fields to the horizon, and nobody between them but machines."),
    Place("Earth", "Amazon", -3.5, -62.0, Ground::Forest, 1.1, None, "Replanted three times. Now it grows by itself again."),
    Place("Earth", "Himalaya", 28.0, 86.9, Ground::Mountain, 0.2, None, "Rovers are allowed up to the last snow. Beyond it one walks."),
    Place("Earth", "Antarctica", -78.5, 106.8, Ground::Ice, 0.01, None, "The oldest ice on Earth, and a few people who count its layers."),
    Place("Moon", "Sea of Tranquility", 0.7, 23.5, Ground::Plain, 0.6, Some(Trade::Tourism), "The first footprints lie under glass. The harbour stands well away from them."),
    Place("Moon", "Shackleton", -89.7, 0.0, Ground::Crater, 0.3, Some(Trade::Mining), "Ice from the shadows of this crater once filled the tanks of the first ships."),
    Place("Moon", "Tycho", -43.3, -11.2, Ground::Crater, 0.0, None, "Bright rays of ejected rock reach a quarter of the way around the Moon."),
    Place("Moon", "Copernicus", 9.6, -20.1, Ground::Crater, 0.0, None, "Terraces as wide as a valley go down to the floor."),
    Place("Moon", "Sea of Showers", 32.8, -15.6, Ground::Plain, 0.0, None, "Smooth lava, more than three billion years old."),
    Place("Mars", "Valles Marineris", -13.9, -59.2, Ground::Mountain, 2.4, Some(Trade::Colony), "The largest city of Mars hangs on the canyon wall, out of the wind."),
    Place("Mars", "Elysium Planitia", 4.5, 135.6, Ground::Plain, 1.2, Some(Trade::Industry), "Shipyards on flat ground, where landers have come down for centuries."),
    Place("Mars", "Olympus Mons", 18.7, -133.8, Ground::Volcano, 0.0, None, "Twenty-two kilometres high. Its slope is so gentle that one hardly notices."),
    Place("Mars", "Jezero Crater", 18.4, 77.6, Ground::Crater, 0.0, None, "An old river delta, searched for life grain by grain."),
    Place("Mars", "Hellas Planitia", -42.4, 70.5, Ground::Desert, 0.0, None, "The lowest ground on Mars. The air is thickest here, and so is the dust."),
    Place("Mars", "Planum Boreum", 88.0, 15.0, Ground::Ice, 0.0, None, "Layers of ice and dust, one for every change of the climate."),
    Place("Mercury", "Caloris Planitia", 31.5, 162.7, Ground::Crater, 0.1, Some(Trade::Refinery), "The basin holds the furnaces of the inner system. Work stops at noon."),
    Place("Mercury", "Prokofiev", 85.8, 62.9, Ground::Ice, 0.0, None, "Ice in a crater beside the Sun, kept by a shadow that never moves."),
    Place("Mercury", "Rembrandt", -32.9, 87.9, Ground::Crater, 0.0, None, "A basin seven hundred kilometres wide."),
    Place("Venus", "Maxwell Montes", 65.2, 3.3, Ground::Mountain, 0.0, None, "The highest mountains of Venus, and the coolest place on it. It still melts lead."),
    Place("Venus", "Aphrodite Terra", -5.8, 104.8, Ground::Volcano, 0.0, None, "Folded highlands as large as Africa."),
    Place("Venus", "Baltis Vallis", 37.3, 161.4, Ground::Plain, 0.0, None, "A channel longer than the Nile, cut by lava."),
    Place("Io", "Loki Patera", 13.0, 51.2, Ground::Volcano, 0.0, None, "A lake of lava two hundred kilometres across."),
    Place("Io", "Pele", -18.7, 104.7, Ground::Volcano, 0.0, None, "Its plume rises three hundred kilometres and falls as red snow."),
    Place("Io", "Boosaule Montes", -4.4, 89.5, Ground::Mountain, 0.0, None, "Mountains twice as high as Everest."),
    Place("Europa", "Conamara Chaos", 9.7, 87.3, Ground::Ice, 0.1, Some(Trade::Research), "The station rides on drifting ice. Below it lies an ocean."),
    Place("Europa", "Pwyll", -25.2, 88.6, Ground::Crater, 0.0, None, "A young crater. Clean ice from below lies all around it."),
    Place("Europa", "Thera Macula", -46.7, 178.8, Ground::Ice, 0.0, None, "Broken ice that has sunk, as if something warm waited below."),
    Place("Ganymede", "Galileo Regio", 35.6, -137.6, Ground::Ice, 0.4, Some(Trade::Mining), "Dark old ice, drilled for water that every ship in the outer system drinks."),
    Place("Ganymede", "Uruk Sulcus", 0.8, -160.3, Ground::Mountain, 0.0, None, "Grooves in the ice run side by side for hundreds of kilometres."),
    Place("Ganymede", "Osiris", -38.0, -166.4, Ground::Crater, 0.0, None, "The brightest crater of the moon."),
    Place("Callisto", "Valhalla", 14.7, -56.0, Ground::Crater, 0.2, Some(Trade::Colony), "Rings of an ancient impact, three thousand kilometres across. The town lies in the middle."),
    Place("Callisto", "Asgard", 32.2, -139.9, Ground::Crater, 0.0, None, "The second great basin. Nobody has built here."),
    Place("Titan", "Xanadu", -15.0, -100.0, Ground::Plain, 0.3, Some(Trade::Refinery), "Pumps lift methane from the rivers. The rain never tastes of water."),
    Place("Titan", "Kraken Mare", 68.0, 50.0, Ground::Sea, 0.0, None, "The largest sea of Titan, liquid methane as deep as a lake on Earth."),
    Place("Titan", "Shangri-La", -10.0, -165.0, Ground::Desert, 0.0, None, "Dark dunes. The probe Huygens still stands at their edge."),
    Place("Phobos", "Stickney", 1.0, -49.0, Ground::Crater, 0.0, None, "The impact that made this crater nearly broke the moon apart."),
    Place("Deimos", "Voltaire", 22.0, -3.5, Ground::Crater, 0.0, None, "One of two craters of Deimos that have a name."),
    Place("Titania", "Messina Chasma", -33.3, -25.0, Ground::Mountain, 0.0, None, "A canyon as long as the moon is wide."),
    Place("Titania", "Gertrude", -15.8, -72.9, Ground::Crater, 0.0, None, "The largest crater of the moon, with a dome of ice in the middle."),
    Place("Triton", "Cipango Planum", 11.5, 34.0, Ground::Ice, 0.0, None, "Smooth ice from a cold volcano."),
    Place("Triton", "Leviathan Patera", 17.0, 28.5, Ground::Volcano, 0.0, None, "It once erupted water, thick as lava."),
    Place("Pluto", "Sputnik Planitia", 25.0, 175.0, Ground::Ice, 0.02, Some(Trade::Research), "Nitrogen ice that slowly turns over. The huts are moved every ten years."),
    Place("Pluto", "Tenzing Montes", -15.0, 176.0, Ground::Mountain, 0.0, None, "Mountains of water ice, hard as rock at this cold."),
    Place("Ceres", "Occator", 19.8, -120.7, Ground::Crater, 0.4, Some(Trade::Mining), "Bright salt from a brine below. The capital of the belt lies on its rim."),
    Place("Ceres", "Ahuna Mons", -10.5, -43.8, Ground::Mountain, 0.0, None, "A lonely mountain that grew from salt water and mud."),
];

fn name(r: &mut Rng, g: Ground) -> String {
    let who = r.pick(&["Halden", "Ostrava", "Merian", "Tamsin", "Okoro", "Lindqvist", "Varga", "Sorrel", "Imber", "Calder", "Yusra", "Marrow", "Teodor", "Hestia", "Anselm", "Corvin", "Ishtar", "Brandt", "Noor", "Selkirk", "Wren", "Amaru", "Fenn", "Kestral", "Ruzicka", "Adeyemi", "Tarn", "Oriel"]);
    let what: &[&str] = match g {
        Ground::City => &["Landing", "Harbour", "Settlement", "Reach"],
        Ground::Coast | Ground::Sea => &["Coast", "Bay", "Shore", "Strand"],
        Ground::Plain => &["Plain", "Flats", "Steppe", "Expanse"],
        Ground::Desert => &["Desert", "Dunes", "Waste", "Erg"],
        Ground::Ice => &["Ice Field", "Glacier", "Shelf", "White"],
        Ground::Forest => &["Forest", "Wilds", "Thicket", "Garden"],
        Ground::Mountain => &["Mountains", "Ridge", "Highland", "Teeth"],
        Ground::Crater => &["Crater", "Basin", "Hollow", "Pit"],
        Ground::Volcano => &["Caldera", "Vents", "Slag Field", "Chimneys"],
    };
    format!("{who} {}", r.pick(what))
}

/// What a kind of world has to offer on average: life, minerals, metals.
fn worth(w: World) -> [f32; 3] {
    match w {
        World::Terra => [0.62, 0.35, 0.30],
        World::Ocean => [0.70, 0.22, 0.18],
        World::Desert => [0.12, 0.45, 0.42],
        World::Ice => [0.14, 0.50, 0.20],
        World::Lava => [0.03, 0.60, 0.62],
        World::Rock => [0.04, 0.42, 0.50],
        _ => [0.0; 3],
    }
}

/// The regions of a body, always the same. Empty for worlds without solid ground.
pub fn regions(star: &Star, b: &Body, inhabited: bool) -> Vec<Region> {
    let Some(w) = b.world().filter(|_| b.has_ground()) else { return vec![] };
    let mut r = Rng(derive(b.seed, 0x4E61));
    let base = worth(w);
    let rich = |g: Ground, r: &mut Rng| [0, 1, 2].map(|i| (base[i] * g.rich()[i] * r.range(0.6, 1.4)).clamp(0.0, 0.98));
    if star.con.is_empty() {
        let list: Vec<Region> = PLACES.iter().filter(|p| p.0 == b.name).map(|p| Region {
            name: p.1.into(), lat: p.2, lon: p.3, ground: p.4, people: p.5 * 1.0e6, about: p.7.into(), seed: r.next(), rich: rich(p.4, &mut r),
            port: p.6.map(|t| (format!("{} Spaceport", p.1), t)),
        }).collect();
        if !list.is_empty() {
            return list;
        }
    }
    let kinds: &[Ground] = match w {
        World::Terra => &[Ground::Coast, Ground::Plain, Ground::Forest, Ground::Mountain, Ground::Desert, Ground::Ice],
        World::Ocean => &[Ground::Sea, Ground::Coast, Ground::Sea, Ground::Forest, Ground::Volcano],
        World::Desert => &[Ground::Desert, Ground::Mountain, Ground::Crater, Ground::Desert, Ground::Plain],
        World::Ice => &[Ground::Ice, Ground::Mountain, Ground::Crater, Ground::Ice],
        World::Lava => &[Ground::Volcano, Ground::Volcano, Ground::Plain, Ground::Mountain],
        _ => &[Ground::Crater, Ground::Plain, Ground::Mountain, Ground::Crater],
    };
    let n = 4 + r.below(3) + usize::from(b.radius > 4.0e6);
    let turn = r.range(-180.0, 180.0);
    let mut used: Vec<String> = vec![];
    (0..n).map(|i| {
        let g = kinds[(i + r.below(2)) % kinds.len()];
        let lat = (r.range(-0.95, 0.95) as f64).asin().to_degrees() as f32;
        let lat = if g == Ground::Ice && w != World::Ice { 72.0 * lat.signum() } else { lat };
        // The first regions of an inhabited world are where people settled
        let settled = inhabited && i < if w == World::Terra { 2 } else { 1 } && w != World::Lava;
        let trade = settled.then(|| match w {
            World::Terra | World::Ocean => r.pick(&[Trade::Agriculture, Trade::Tourism, Trade::Colony, Trade::Technology]),
            World::Ice => r.pick(&[Trade::Research, Trade::Mining, Trade::Colony]),
            _ => r.pick(&[Trade::Mining, Trade::Refinery, Trade::Industry, Trade::Colony]),
        });
        let sort = if settled && w == World::Terra { Ground::City } else { g };
        let mut own = name(&mut r, sort);
        for k in 0..20 {
            if !used.contains(&own) { break }
            own = name(&mut Rng(derive(b.seed, 900 + 32 * i as u64 + k)), sort);
        }
        used.push(own.clone());
        let name = own;
        let people = if settled { 1.0e6 * f64::from(match w { World::Terra => r.range(0.2, 9.0), World::Ocean => r.range(0.1, 2.0), _ => r.range(0.004, 0.3) }) } else { 0.0 };
        Region {
            lat, lon: (turn + i as f32 * 360.0 / n as f32 + r.range(-18.0, 18.0) + 540.0).rem_euclid(360.0) - 180.0, ground: if settled && w == World::Terra { Ground::City } else { g }, people, seed: r.next(), rich: rich(g, &mut r),
            about: if settled { r.pick(&["Domes, a market and a landing field that is never empty.", "The first colony ship still stands here, as a school.", "People came for the ground and stayed for the quiet.", "Half of the town lies below the surface."]) } else { r.pick(&["Seen from orbit only.", "No tracks, no lights, no names on the old charts.", "Probes have passed here. None has stopped.", "Something in the ground reflects the radar."]) }.into(),
            port: trade.map(|t| (format!("{name} Spaceport"), t)), name,
        }
    }).collect()
}
