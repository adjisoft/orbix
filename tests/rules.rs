use macroquad::math::{dvec2, vec2, DVec2, Vec2};
use orbix::economy::GOODS;
use orbix::fit::{Fit, Kind as Part, Module};
use orbix::galaxy::{self, low_orbit, system, Galaxy, KNOWN};
use orbix::game::{Game, Input, Mode, Target};
use orbix::kinds::{Faction, Grade, Hull, Tech};
use orbix::people::Person;
use orbix::perf::{summary, Level};
use orbix::ship::{Ctrl, Ship, Team};
use orbix::arms::{Arm, Armor, Kit, Side, Vehicle};
use orbix::voyage::{Trouble, PACES};
use orbix::{art, atlas, physics, save, sky, soil};

const DT: f32 = 1.0 / 60.0;

fn fly(g: &mut Game, input: Input, seconds: f32, stop: impl Fn(&Game) -> bool) -> bool {
    for _ in 0..(seconds / DT) as usize {
        g.update(&input, DT);
        if stop(g) {
            return true;
        }
    }
    false
}
fn throttle(t: f32) -> Input {
    Input { ctrl: Ctrl { throttle: t, ..Ctrl::default() }, ..Input::default() }
}

#[test]
fn galaxy_is_stable_and_connected() {
    let (a, b) = (Galaxy::new(), Galaxy::new());
    assert!((2800..6000).contains(&a.stars.len()), "{} stars", a.stars.len());
    assert!(a.stars.iter().zip(&b.stars).all(|(x, y)| x.name == y.name && x.pos == y.pos && x.stations == y.stations));
    let mut names: Vec<_> = a.stars.iter().map(|s| &s.name).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), a.stars.len());
    // The shortest legs must reach nearly everything, the longest legs everything
    let ranges = || Hull::ALL.iter().flat_map(|h| Faction::ALL.map(|f| Fit::stock(*h, f, Grade::E, Tech::T1).spec().range));
    for (range, share) in [(ranges().fold(99.0, f32::min), 0.95), (ranges().fold(0.0, f32::max), 1.0)] {
        let mut seen = vec![false; a.stars.len()];
        let mut todo = vec![0];
        seen[0] = true;
        while let Some(i) = todo.pop() {
            for j in a.around(i, range) {
                if !seen[j] {
                    seen[j] = true;
                    todo.push(j);
                }
            }
        }
        let n = seen.iter().filter(|s| **s).count() as f32;
        assert!(n >= a.stars.len() as f32 * share, "range {range} reaches {n}");
    }
}

#[test]
fn the_sky_is_the_real_one() {
    let g = Galaxy::new();
    let star = |n: &str| g.stars.iter().find(|s| s.name == n).unwrap_or_else(|| panic!("{n} is missing"));
    for (name, con, ly, slack) in [("Alpha Centauri", "Cen", 4.3, 0.1), ("Sirius", "CMa", 8.6, 0.1), ("Vega", "Lyr", 25.0, 0.5), ("Polaris", "UMi", 433.0, 30.0), ("Betelgeuse", "Ori", 498.0, 60.0), ("Antares", "Sco", 554.0, 60.0), ("Sagittarius A*", "Sgr", 26_700.0, 500.0)] {
        let s = star(name);
        assert_eq!(s.con, con);
        assert!((s.ly - ly).abs() < slack, "{name}: {}", s.ly);
    }
    assert_eq!(g.figures.len(), 88);
    assert!(g.stars[1..].iter().all(|s| g.figure(s.con).is_some()));
    for f in &g.figures {
        assert!(g.stars.iter().any(|s| s.con == f.con), "{} has no star", f.name);
    }
    for (name, _) in KNOWN {
        assert!(g.stars.iter().any(|s| s.name == name || s.mates.iter().any(|m| m.0 == name)), "{name}");
    }
}

#[test]
fn the_solar_system_is_in_order() {
    let g = Galaxy::new();
    let v = system(&g.stars[0]);
    let find = |n: &str| v.bodies.iter().find(|b| b.name == n).unwrap_or_else(|| panic!("{n} is missing"));
    let order = ["Mercury", "Venus", "Earth", "Mars", "Ceres", "Jupiter", "Saturn", "Uranus", "Neptune", "Pluto"].map(|n| find(n).orbit);
    assert!(order.is_sorted(), "{order:?}");
    for (moon, host) in [("Moon", "Earth"), ("Phobos", "Mars"), ("Io", "Jupiter"), ("Europa", "Jupiter"), ("Ganymede", "Jupiter"), ("Callisto", "Jupiter"), ("Titan", "Saturn"), ("Triton", "Neptune"), ("Gagarin Station", "Earth"), ("Armstrong Dock", "Moon")] {
        assert_eq!(v.bodies[find(moon).parent].name, host);
    }
    assert!(find("Triton").period < 0.0, "Triton runs backwards");
    let belt = v.belts[0];
    assert!(belt.0 > find("Mars").orbit && belt.1 < find("Jupiter").orbit);
}

#[test]
fn bodies_orbit_without_colliding() {
    let g = Galaxy::new();
    for s in &g.stars {
        let mut v = system(s);
        assert!(v.bodies[0].is_star());
        assert_eq!(v.bodies.iter().filter(|b| b.is_station()).count(), s.stations, "{}", s.name);
        let first: Vec<_> = v.bodies.iter().map(|b| b.pos).collect();
        for t in [0.0, 777.0, 54_321.0] {
            v.turn(t);
            for (i, a) in v.bodies.iter().enumerate() {
                assert!(i == 0 || a.parent < i);
                assert!((a.pos.distance(v.bodies[a.parent].pos) - a.orbit).abs() < a.orbit * 1e-6 + 0.01);
                // A land station turns with its world and stands on it
                if a.is_ground() {
                    assert!((a.pos.distance(v.bodies[a.parent].pos) - v.bodies[a.parent].radius).abs() < 1.0e4, "{}", a.name);
                    continue;
                }
                for b in v.bodies[i + 1..].iter().filter(|b| !b.is_ground()) {
                    assert!(a.pos.distance(b.pos) > a.radius + b.radius, "{} hits {} at {t}", a.name, b.name);
                }
            }
        }
        assert!(v.bodies.iter().zip(&first).skip(1).all(|(b, p)| b.pos != *p), "something stands still in {}", s.name);
    }
}

#[test]
fn everything_has_a_picture() {
    let g = Galaxy::new();
    let drawn = |n: &str| atlas::CELLS.iter().any(|c| c.0 == n) || sky::jpeg(n).is_some();
    let mut missing: Vec<&str> = vec![];
    missing.extend(g.stars.iter().map(|s| s.back).filter(|n| !drawn(n)));
    for s in &g.stars {
        for b in system(s).bodies {
            let look = if let galaxy::Kind::Station(_, port) = b.kind { orbix::render::port_look(port, b.faction) } else { b.look };
            missing.extend([Some(look), b.ring].into_iter().flatten().filter(|n| !drawn(n)));
        }
    }
    missing.extend(["bg_milkyway", "bg_orion", "bg_carina", "bg_veil", "bg_dark", "bg_core", "map", "wr_wind", "quark", "shade", "air", "corona", "hole_stellar", "hole_super", "neutron", "asteroid1", "asteroid6"].into_iter().filter(|n| !drawn(n)));
    missing.extend(GOODS.iter().map(|g| g.key).chain(Part::ALL.map(Part::icon)).chain(["orrery", "land", "dock", "comms", "warp", "scan", "dig", "rover", "launch", "fit", "crew", "commander", "mission", "news", "faction_human", "faction_augmented", "faction_synthetic", "fire", "boost", "target", "cruise", "jump", "drop", "assist", "map", "system", "close", "market", "services", "shipyard", "undock", "star", "planet", "moon", "station", "music", "fuel", "hull", "danger"]).filter(|n| !atlas::ICONS.contains(n)));
    missing.sort();
    missing.dedup();
    assert!(missing.is_empty(), "{missing:?}");
    for h in Hull::ALL {
        assert!(Faction::ALL.iter().all(|f| drawn(&format!("{}_{}", h.key(), f.key()))), "{h:?}");
    }
    assert!(atlas::ENGINES.iter().all(|e| !e.is_empty()));
    let (n, px) = art::picture("earth", 256).expect("earth");
    assert_eq!((n, px.len(), px[3]), (256, 256 * 256 * 4, 0));
}

#[test]
fn flight_feels_the_same_at_any_frame_rate() {
    let run = |hz: f32| {
        let mut g = Game::new();
        g.undock();
        g.ships.truncate(1);
        g.ships[0].angle = 0.0;
        g.ships[0].vel = Default::default();
        let start = g.me().pos;
        for _ in 0..(3.0 * hz) as usize {
            g.update(&throttle(1.0), 1.0 / hz);
            g.ships.truncate(1);
        }
        g.me().pos.distance(start)
    };
    let (slow, fast) = (run(30.0), run(120.0));
    assert!((slow - fast).abs() < fast * 0.02, "{slow} against {fast}");
}

#[test]
fn without_assist_the_ship_drifts() {
    let mut s = Ship::new(1, Fit::first(Faction::Human), Team::Player, Default::default(), 0.0);
    for _ in 0..180 {
        s.fly(&Ctrl { throttle: 1.0, ..Ctrl::default() }, Vec2::ZERO, DT);
    }
    s.assist = false;
    let v = s.vel;
    for _ in 0..60 {
        s.fly(&Ctrl { turn: 1.0, ..Ctrl::default() }, Vec2::ZERO, DT);
    }
    assert!((s.vel - v).length() < 0.01);
    assert!(s.angle.abs() > 0.5);
    s.assist = true;
    for _ in 0..400 {
        s.fly(&Ctrl::default(), Vec2::ZERO, DT);
    }
    assert!(s.vel.length() < 1.0);
}

#[test]
fn power_always_sums_to_six() {
    let mut s = Ship::new(1, Fit::first(Faction::Human), Team::Player, Default::default(), 0.0);
    for i in [0, 0, 0, 1, 2, 2, 2, 2, 1, 0, 1, 1, 1] {
        s.shift_power(i);
        assert_eq!(s.pips.iter().sum::<u8>(), 6);
        assert!(s.pips.iter().all(|p| *p <= 4));
    }
}

#[test]
fn bench_scene_keeps_its_ship_count() {
    let mut g = Game::bench(40);
    fly(&mut g, Input::default(), 20.0, |_| false);
    assert_eq!(g.ships.len(), 40);
    assert!(g.ships.iter().all(|s| s.pos.is_finite()));
    assert!(g.events.iter().any(|e| matches!(e, orbix::game::Event::Boom { .. })), "nothing was destroyed");
}

#[test]
fn quality_follows_ram() {
    // Typical MemTotal of phones with 3, 4, 6, 8 and 12 GB
    for (mb, l) in [(2790, Level::Low), (3720, Level::Mid), (5600, Level::Mid), (7500, Level::High), (11300, Level::High)] {
        assert_eq!(Level::for_ram(mb), l);
    }
    let mut t = vec![0.01; 99];
    t.push(0.1);
    let (avg, low) = summary(&t);
    assert!((avg - 100.0 / 1.09).abs() < 0.1 && (low - 10.0).abs() < 0.1);
}

/// The player puts the phone down right after a jump: the ship must stay whole.
#[test]
fn unattended_arrival_is_safe() {
    // Every kind of star comes up in the sample, together with the special ones
    let stars = Galaxy::new().stars;
    let rare = |s: &galaxy::Star| matches!(s.class, galaxy::Class::O | galaxy::Class::WolfRayet) || s.class.is_compact();
    for start in (0..stars.len()).filter(|i| i % 11 == 0 || rare(&stars[*i])) {
        for aimed in [true, false] {
            let mut g = Game::new();
            g.place(start, None);
            if !aimed || g.sys.bodies.iter().any(|b| b.is_station()) {
                g.target = None;
            }
            fly(&mut g, throttle(0.0), 60.0, |g| { g.mode != Mode::Normal });
            assert_eq!(g.mode, Mode::Normal, "{}", g.galaxy.stars[start].name);
            assert_eq!(g.me().hull, g.me().spec().hull, "{}", g.galaxy.stars[start].name);
        }
    }
}

// --- Physics ---

#[test]
fn orbits_follow_kepler() {
    let o = physics::orbit(1000.0, dvec2(10.0, 0.0), dvec2(0.0, 10.0));
    assert!(o.shape < 1e-9 && (o.low - 10.0).abs() < 1e-9 && (o.high - 10.0).abs() < 1e-9);
    let o = physics::orbit(1000.0, dvec2(10.0, 0.0), dvec2(0.0, 12.0));
    assert!((o.low - 10.0).abs() < 1e-9 && o.high > 20.0 && o.toward.abs() < 1e-9);
    assert!(physics::orbit(1000.0, dvec2(10.0, 0.0), dvec2(0.0, 15.0)).high.is_infinite());
    // T² grows with a³ for all planets, and for the moons of each planet
    let v = system(&Galaxy::new().stars[0]);
    for host in ["Sol", "Jupiter"] {
        let i = v.bodies.iter().position(|b| b.name == host).unwrap();
        let k: Vec<f64> = v.bodies.iter().skip(1).filter(|b| b.parent == i).map(|b| b.period.powi(2) / b.orbit.powi(3)).collect();
        assert!(k.len() > 3 && k.iter().all(|x| (x / k[0] - 1.0).abs() < 1e-9));
    }
}

#[test]
fn surface_gravity_is_the_real_one() {
    let g = Game::new();
    for (name, real) in [("Earth", 9.81), ("Mars", 3.7), ("Moon", 1.62), ("Jupiter", 24.8)] {
        let b = g.sys.bodies.iter().find(|b| b.name == name).unwrap();
        let pull = physics::pull(b.gm, b.radius, dvec2(b.radius, 0.0)).length();
        assert!((pull - real).abs() < real * 0.05, "{name}: {pull}");
    }
}

#[test]
fn small_black_holes_tear_and_large_ones_swallow() {
    let g = Galaxy::new();
    let hole = |n: &str| system(g.stars.iter().find(|s| s.name == n).unwrap()).bodies.remove(0);
    let (small, large) = (hole("Gaia BH1"), hole("Sagittarius A*"));
    assert!(physics::tide(&small, small.radius, 36.0) > 1e9);
    assert!(physics::tide(&large, large.radius, 36.0) < 1.0);
    for b in [&small, &large] {
        assert!(physics::clock_rate(b, b.radius) < 1e-6 && (physics::clock_rate(b, b.radius * 9.0) - (8.0f64 / 9.0).sqrt()).abs() < 1e-3);
    }
    let fall = |n: &str| {
        let mut g = Game::new();
        let i = g.galaxy.stars.iter().position(|s| s.name == n).unwrap();
        g.place(i, None);
        let r = g.sys.bodies[0].radius;
        g.put(dvec2(r * 4.5, 0.0));
        g.ships[0].assist = false;
        // Against the orbit, so that it really falls
        g.ships[0].vel = (-g.relative(0).1).as_vec2();
        assert!(fly(&mut g, throttle(0.0), 2400.0, |g| matches!(g.mode, Mode::Dead(_))));
        g.message.0
    };
    assert!(fall("Gaia BH1").contains("tidal"));
    assert!(fall("Sagittarius A*").contains("event horizon"));
}

#[test]
fn quark_stars_depend_on_the_pilot() {
    let found = (0..400).map(|p| Game::start(p)).filter(|g| g.galaxy.stars.iter().any(|s| s.name == "HESS J1731-347" && s.class == galaxy::Class::Quark)).count();
    assert!((100..180).contains(&found), "{found} of 400, expected about 140");
    let mut g = Game::start(77);
    g.credits = 5;
    let b = save::decode(&save::encode(&g)).unwrap();
    assert!(b.pilot == 77 && b.galaxy.stars.iter().zip(&g.galaxy.stars).all(|(x, y)| x.class == y.class));
}

#[test]
fn the_catalogue_is_complete() {
    let g = Galaxy::new();
    let has = |n: &str| g.stars.iter().any(|s| s.name == n || s.designation == n || s.note.contains(&format!("{n},")) || s.note.ends_with(n));
    // Every Messier object that belongs to the Milky Way; 54 is in another galaxy, 73 is not an object
    let others = [31, 32, 33, 49, 51, 54, 58, 59, 60, 61, 63, 64, 65, 66, 73, 74, 77, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 94, 95, 96, 98, 99, 100, 101, 102, 104, 105, 106, 108, 109, 110];
    let missing: Vec<u32> = (1..=110).filter(|n| !others.contains(n) && !has(&format!("Messier {n}"))).collect();
    assert!(missing.is_empty(), "{missing:?}");
    let made: Vec<_> = g.stars.iter().filter(|s| s.made).collect();
    for start in ["HIP ", "HD ", "TYC ", "2MASS ", "PSR ", "WR ", "WD ", "MAXI "] {
        assert!(made.iter().any(|s| s.name.starts_with(start)), "{start}");
    }
    use galaxy::Class::*;
    for c in [WolfRayet, Pulsar, Magnetar, Neutron, BlackHole, Supermassive] {
        assert!(g.stars.iter().any(|s| s.class == c), "{c:?}");
    }
}

/// The ship of a new pilot, alone in space above a world of the Solar System.
fn above(name: &str, times: f64) -> (Game, usize) {
    let mut g = Game::new();
    g.undock();
    let i = body(&g, name);
    let (at, r) = (g.sys.bodies[i].pos, g.sys.bodies[i].radius);
    // On the side away from the stations
    let port = g.sys.bodies.iter().find(|p| p.is_station() && p.parent == i).map_or(DVec2::X, |p| (p.pos - at).normalize());
    g.put(at - port * r * times);
    (g, i)
}
fn body(g: &Game, name: &str) -> usize {
    g.sys.bodies.iter().position(|b| b.name == name).unwrap_or_else(|| panic!("{name} is missing"))
}
fn star(g: &Game, name: &str) -> usize {
    g.galaxy.stars.iter().position(|s| s.name == name).unwrap_or_else(|| panic!("{name} is missing"))
}

/// Answers whatever stops the journey, the careful way, and clears the ship of raiders.
fn settle(g: &mut Game) {
    if let Some(e) = &g.incident {
        let careful = match e.kind { Trouble::Rocks => 2, Trouble::Raiders => 3, Trouble::Signal => 2, _ => 0 };
        if e.end.is_none() { g.decide(careful) }
        g.close_incident();
    }
    if let Some(d) = &mut g.deck {
        d.fray.fighters.clear();
    }
    (g.life.story, g.life.tale) = (None, None);
}
/// Leaves for a body and waits until the ship is there. Whatever happens on the way gets a careful answer.
fn travel(g: &mut Game, to: usize) -> bool {
    (g.route, g.course) = (None, None);
    g.target = Some(Target::Body(to));
    g.engage();
    if !fly(g, throttle(0.0), 6.0, |g| g.mode == Mode::Cruise) {
        return false;
    }
    let limit = 60 * 60 * 5;
    for _ in 0..limit {
        settle(g);
        if g.voyage.as_ref().is_some_and(|v| v.pace != 3) {
            g.wait();
        }
        g.update(&throttle(0.0), DT);
        if g.mode == Mode::Normal {
            return true;
        }
    }
    false
}

/// Undock, travel to every other station and dock, in orbit and on the ground.
fn tour_of_stations(part: usize) {
    let all = Galaxy::new().stars.len();
    for start in (0..40).chain((40..all).step_by(29)).filter(|i| i % 4 == part) {
        let mut g = Game::new();
        g.place(start, None);
        let ports: Vec<usize> = (0..g.sys.bodies.len()).filter(|i| g.sys.bodies[*i].is_port()).collect();
        for p in ports {
            let name = format!("{}, {}", g.sys.bodies[p].name, g.galaxy.stars[start].name);
            let ground = g.sys.bodies[p].is_ground();
            let world = g.sys.bodies[p].parent;
            if !(ground && { g.site = Some((world, g.sys.bodies[p].region)); g.landable() == Some(world) }) {
                assert!(travel(&mut g, p), "never reached {name}: {:?}, {}", g.mode, g.message.0);
                assert!(g.notice.as_ref().is_some_and(|n| n.title.starts_with("Arrived")), "nobody says that {name} is reached");
            }
            g.ships.truncate(1);
            if ground {
                assert_eq!((g.landable(), g.landing_region(world)), (Some(world), g.sys.bodies[p].region), "{name}");
                g.request_land();
            } else {
                assert_eq!(g.station_near(), Some(p), "{name}: {}", g.message.0);
                g.request_dock();
            }
            assert!(fly(&mut g, throttle(0.0), 60.0, |g| g.mode == Mode::Docked(p)), "could not dock at {name}: {}", g.message.0);
            g.undock();
            g.ships.truncate(1);
            assert_eq!(g.mode, Mode::Normal, "{name}: {}", g.message.0);
        }
    }
}
#[test]
fn can_dock_everywhere_a() { tour_of_stations(0) }
#[test]
fn can_dock_everywhere_b() { tour_of_stations(1) }
#[test]
fn can_dock_everywhere_c() { tour_of_stations(2) }
#[test]
fn can_dock_everywhere_d() { tour_of_stations(3) }

#[test]
fn multi_jump_route_reaches_its_goal() {
    let mut g = Game::new();
    let far = star(&g, "Betelgeuse");
    let hops = g.plot(far).expect("a route");
    assert!(hops > 2);
    g.undock();
    for _ in 0..hops {
        g.fuel = g.me().spec().fuel;
        g.ships.truncate(1);
        g.engage();
        assert!(fly(&mut g, throttle(0.3), 20.0, |g| matches!(g.mode, Mode::Hyper { .. })), "{:?}", g.message);
        assert!(fly(&mut g, throttle(0.3), 6.0, |g| g.mode == Mode::Normal));
    }
    assert_eq!((g.here, g.route, g.course, g.jumps as usize), (far, None, None, hops));
}

#[test]
fn stars_refuel_the_ship() {
    let mut g = Game::new();
    g.place(0, None);
    g.fuel = 1.0;
    g.ships[0].pos = g.sys.bodies[0].pos + dvec2(g.sys.bodies[0].radius * 4.0, 0.0);
    // With the star as target, the autopilot circles it until the tank is full, without harm
    g.target = Some(Target::Body(0));
    assert!(fly(&mut g, throttle(1.0), 60.0, |g| g.fuel >= g.me().spec().fuel), "{}", g.fuel);
    assert_eq!(g.me().hull, g.me().spec().hull);
}

#[test]
fn trade_pays_but_never_on_the_spot() {
    let mut g = Game::new();
    g.credits = 1_000_000;
    let hold = g.me().spec().cargo;
    let Mode::Docked(port) = g.mode else { panic!() };
    let good = (0..GOODS.len()).find(|i| GOODS[*i].bulk == 1 && g.market(port).unwrap().quote(*i).buy.is_some()).expect("something to buy");
    assert_eq!(g.buy(good, u32::MAX), hold);
    assert_eq!(g.buy(good, 1), 0);
    assert_eq!(g.sell(good, u32::MAX), hold);
    assert!(g.credits < 1_000_000);
    g.credits = 2_500;
    let (_, units, profit, _) = g.best_run().expect("a trade inside the Solar System");
    assert!(units > 0 && (200..60_000).contains(&profit), "{profit}");
    g.credits = 0;
    assert_eq!(g.buy(good, 1), 0);
    assert!(g.buy_ship(Fit::stock(Hull::Frigate, Faction::Human, Grade::E, Tech::T1)).is_err());
}

#[test]
fn pirates_fight_and_pay() {
    let (mut g, _) = above("Mars", 3.0);
    g.ships.truncate(1);
    let at = g.me().pos;
    g.spawn(Hull::Fighter, Team::Pirate, at, 500.0);
    g.ships[1].ai.called = true;
    let full = g.me().shield;
    assert!(fly(&mut g, throttle(0.0), 25.0, |g| g.me().shield < full), "the pirate does not attack");
    // A pirate shot down by the player pays a reward
    let before = g.credits;
    g.ships[1].hull = 0.0;
    g.ships[1].marked = true;
    g.update(&throttle(0.0), DT);
    assert!(g.credits > before && g.kills == 1 && g.ships.len() == 1);
}

/// A pilot who only turns to the enemy and shoots should survive the pirates of a calm region most of the time.
#[test]
fn the_first_ship_can_win_a_fair_fight() {
    let (mut won, mut long, mut hurt) = (0, 0.0, 0.0);
    for seed in 0..40 {
        let (mut g, _) = above("Mars", 3.0);
        g.rng = orbix::rng::Rng(seed * 77 + 5);
        g.ships.truncate(1);
        let at = g.me().pos;
        g.spawn(if seed % 2 == 0 { Hull::Fighter } else { Hull::Sloop }, Team::Pirate, at, 1200.0);
        g.ships[1].ai.called = true;
        let mut t = 0.0;
        while t < 180.0 && g.ships.len() > 1 && !matches!(g.mode, Mode::Dead(_)) {
            g.target = Some(Target::Ship(g.ships[1].id));
            let goal = orbix::game::aim_at(g.me(), &g.ships[1], g.me().spec().guns[0].speed);
            let near = g.ships[1].pos.distance(g.me().pos) < 1000.0;
            let c = Ctrl { aim: Some(goal), throttle: if near { 0.45 } else { 1.0 }, fire: near, ..Ctrl::default() };
            g.update(&Input { ctrl: c, push: 1.0, steering: true }, DT);
            t += DT;
        }
        won += u32::from(g.ships.len() == 1 && !matches!(g.mode, Mode::Dead(_)));
        long += t / 40.0;
        hurt += (1.0 - g.me().hull / g.me().spec().hull).clamp(0.0, 1.0) / 40.0;
    }
    // Aiming is perfect here, unlike that of a thumb on glass, so the pirates must leave marks
    assert!(won >= 30 && (8.0..100.0).contains(&long) && hurt > 0.05, "won {won} of 40, {long:.0} s each, damage {hurt:.2}");
}

#[test]
fn death_returns_to_last_station() {
    let mut g = Game::new();
    let home = g.home;
    g.credits = 10_000;
    g.undock();
    g.cargo[0] = 4;
    g.ships[0].hull = -1.0;
    assert!(fly(&mut g, throttle(0.0), 6.0, |g| matches!(g.mode, Mode::Docked(_))));
    assert_eq!((g.mode, g.cargo_used()), (Mode::Docked(home.1), 0));
    assert!(g.credits < 10_000 && g.me().hull > 0.0);
}

#[test]
fn save_round_trip_and_damage() {
    let mut g = Game::start(5);
    g.credits = 400_000;
    let m = g.board_here().into_iter().find(|m| m.space().0 <= 3).expect("a mission");
    g.accept(m).unwrap();
    let hand = g.life.crew.free(g.me().class())[0];
    g.hire(Person::new(12, Faction::Augmented, hand)).unwrap();
    g.stow("water", 2);
    let slot = g.me().fit.slots.iter().position(|s| s.is_some_and(|m| m.kind == Part::Reactor)).unwrap();
    g.install(slot, Module::new(Part::Reactor, Grade::B, Tech::T2)).unwrap();
    g.buy(1, 1);
    g.life.note("A line with = and more");
    g.life.surveyed.push((0, 3));
    g.life.standing.change(Faction::Synthetic, -30);
    g.fuel = 3.5;
    g.ships[0].hull = 41.0;
    let text = save::encode(&g);
    let b = save::decode(&text).expect("readable");
    assert_eq!(save::encode(&b), text);
    assert_eq!((b.life.missions.len(), b.life.crew.officers.len(), b.life.surveyed.len()), (1, 1, 1));
    assert_eq!((b.me().spec().accel, b.dock_station().unwrap().name.as_str()), (g.me().spec().accel, "Gagarin Station"));
    for bad in ["", "v=4\nsystem=99999", &text.replace("cargo=water:", "cargo=water:9"), &text.replace("fit=2:", "fit=77:"), &text.replace("|Sol\n", "|Nowhere\n")] {
        assert!(save::decode(bad).is_none(), "{bad}");
    }
    // What is unreadable but not vital is dropped
    let hurt = save::decode(&text.replace("hull=", "hull=NaN").replace("missions=", "missions=x|")).expect("still playable");
    assert!(hurt.me().hull > 0.0 && hurt.life.missions.is_empty());
    // Pilots of older versions begin again on Earth with the value of their ship
    let old = save::decode("v=3\npilot=77\nclock=5\nsystem=Vega\ndock=-1\nhome=3,Vega\nship=1\nhull=41\nfuel=2\ncredits=4321\nbounty=9\nkills=3\njumps=2\ncargo=0,0,5").expect("old save");
    assert_eq!((old.credits, old.kills, old.pilot, old.dock_station().unwrap().name.as_str()), (52_321, 3, 77, "Gagarin Station"));
}

// --- Orbits and engines ---

#[test]
fn a_round_orbit_closes_at_any_speed_of_time() {
    for warp in [0, 2] {
        let (mut g, i) = above("Moon", 1.2);
        g.ships[0].assist = false;
        g.ships.truncate(1);
        g.warp = warp;
        let b = &g.sys.bodies[i];
        let (r, gm) = (b.radius * 1.2, b.gm);
        let period = std::f64::consts::TAU * (r.powi(3) / gm).sqrt();
        let energy = |g: &Game| { let (p, v) = g.relative(i); v.length_squared() * 0.5 - gm / p.length() };
        let (e, start, clock) = (energy(&g), g.relative(i).0, g.clock);
        // A whole turn at a hundredfold speed, a tenth of one in normal time
        let part = if warp == 0 { 0.1 } else { 1.0 };
        while g.clock - clock < period * part {
            g.ships.truncate(1);
            g.update(&throttle(0.0), 0.1);
            let far = g.relative(i).0.length() / r;
            assert!((0.98..1.02).contains(&far), "radius {far}");
            assert_eq!(g.warp, warp, "{}", g.message.0);
        }
        assert!((energy(&g) - e).abs() < e.abs() * 0.01);
        assert_eq!(g.relative(i).0.distance(start) < r * 0.1, warp > 0);
    }
}

#[test]
fn engines_obey_newton_and_tsiolkovsky() {
    let push = |load: f32| {
        let mut s = Ship::new(1, Fit::stock(Hull::Freighter, Faction::Human, Grade::E, Tech::T1), Team::Player, DVec2::ZERO, 0.0);
        (s.assist, s.load) = (false, load);
        (0..60).for_each(|_| { s.fly(&Ctrl { throttle: 1.0, ..Ctrl::default() }, Vec2::ZERO, DT); });
        s.vel.x * s.mass()
    };
    // The same force gives the same momentum, whatever the ship carries
    assert!((push(160.0) - push(1600.0)).abs() < push(160.0) * 0.001);
    // Without assist there is no top speed, and burning fuel matches the rocket equation
    let (mut g, _) = above("Sol", 90.0);
    g.ships.truncate(1);
    g.ships[0].assist = false;
    let (mass, fuel) = (g.me().spec().mass as f64 + g.fuel as f64, g.fuel as f64);
    let speed = |g: &Game| g.me().vel.as_dvec2() + g.anchor.vel;
    let from = speed(&g);
    fly(&mut g, throttle(1.0), 30.0, |_| false);
    let v = speed(&g).distance(from);
    let rocket = physics::EXHAUST * (mass / (mass - (fuel - g.fuel as f64))).ln();
    assert!(v > 2500.0 && (v - rocket).abs() < v * 0.03, "{v} against {rocket}");
}

#[test]
fn falling_into_the_air_heats_and_kills() {
    let (mut g, i) = above("Earth", 1.02);
    g.ships.truncate(1);
    g.ships[0].assist = false;
    let down = -g.relative(i).0.normalize();
    g.ships[0].vel = (down * 6000.0).as_vec2();
    let mut hot = 0.0f32;
    let mut hurt = false;
    for _ in 0..3600 {
        g.update(&throttle(0.0), DT);
        hot = hot.max(g.me().plasma);
        hurt |= matches!(g.mode, Mode::Dead(_)) || g.me().hull < g.me().spec().hull;
        if hurt { break }
    }
    assert!(hurt && hot > 0.3, "plasma {hot}, {:?}", g.mode);
}

// --- Life ---

#[test]
fn every_class_of_ship_can_be_bought_and_flown() {
    for h in Hull::ALL {
        let mut g = Game::new();
        g.credits = 900_000_000_000;
        g.buy_ship(Fit::stock(h, Faction::ALL[h as usize % 3], Grade::C, Tech::T2)).unwrap();
        assert!(g.me().class() == h && g.fuel == g.me().spec().fuel);
        g.undock();
        g.ships.truncate(1);
        let from = g.me().pos - g.anchor.pos;
        fly(&mut g, throttle(1.0), 20.0, |g| { let _ = g; false });
        assert!((g.me().pos - g.anchor.pos).distance(from) > 100.0 && g.me().hull > 0.0, "{h:?}");
        g.ships.truncate(1);
        g.request_dock();
        assert!(fly(&mut g, throttle(0.0), 90.0, |g| matches!(g.mode, Mode::Docked(_))), "{h:?}: {}", g.message.0);
    }
}

#[test]
fn explorers_land_walk_and_return() {
    let mut worlds = 0;
    for name in ["Moon", "Mars", "Titan", "Io", "Europa", "Venus", "Earth"] {
        let mut g = Game::new();
        g.undock();
        let i = body(&g, name);
        let far = low_orbit(&g.sys.bodies[i]) / g.sys.bodies[i].radius;
        let p = g.sys.bodies[i].pos;
        g.put(p + dvec2(0.0, 1.0) * g.sys.bodies[i].radius * far);
        g.ships.truncate(1);
        assert_eq!(g.landable(), Some(i), "{name}");
        // Where nobody has built a station yet
        let wild = (0..g.regions_of(i).len()).find(|r| g.gate_of(i, *r).is_none()).unwrap_or_else(|| panic!("{name} is full"));
        g.site = Some((i, wild));
        g.request_land();
        assert!(fly(&mut g, throttle(0.0), 30.0, |g| g.mode == Mode::Surface(i)), "{name}");
        let from = g.land.as_ref().unwrap().pos;
        let walk = Input { ctrl: Ctrl { aim: Some(0.3), ..Ctrl::default() }, push: 1.0, steering: true };
        fly(&mut g, walk, 20.0, |_| false);
        let l = g.land.as_mut().expect("still on the ground");
        assert!(l.pos.distance(from) > 15.0 && l.health > 0.5, "{name}: {}", l.pos);
        assert!(!l.at_ship());
        // The same place always holds the same things
        let (a, b) = (l.things(vec2(-200.0, -200.0), vec2(200.0, 200.0)), l.things(vec2(-200.0, -200.0), vec2(200.0, 200.0)));
        assert!(!a.is_empty() && a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| x.id == y.id && x.pos == y.pos));
        l.pos = from;
        g.launch();
        assert_eq!(g.mode, Mode::Normal, "{name}");
        assert!(g.me().hull == g.me().spec().hull);
        worlds += 1;
    }
    assert_eq!(worlds, 7);
}

#[test]
fn soils_exist_for_every_world() {
    use galaxy::World::*;
    // Every soil once: decoding a picture takes long
    let mut names = std::collections::BTreeSet::new();
    for w in [Rock, Desert, Lava, Ice, Ocean, Terra] {
        for look in ["", "mars", "venus", "titan", "io", "earth"] {
            (0..12).for_each(|seed| names.extend(orbix::land::biome(w, look, seed).soils));
        }
    }
    for s in names {
        assert!(soil::picture(s).is_some() || soil::picture(&format!("{s}.jpg")).is_some() || art::soil(s, 64).is_some(), "{s}");
    }
}

#[test]
fn people_answer_the_radio() {
    let mut g = Game::new();
    g.undock();
    g.ships.truncate(1);
    g.target = None;
    g.hail();
    assert!(g.life.talk.is_some(), "the station does not answer");
    for _ in 0..12 {
        let open = g.replies().iter().rposition(|r| r.1);
        let Some(i) = open else { break };
        g.reply(i);
        if g.life.talk.as_ref().is_none_or(|t| t.over()) { break }
    }
    g.hang_up();
    assert!(g.life.talk.is_none() && !g.life.log.messages.is_empty());
}

/// Hours of flying, landing and talking with random answers must never break the game.
fn long_life(seed: u64) {
    let mut r = orbix::rng::Rng(seed);
    let mut g = Game::start(seed);
    g.credits = 300_000;
    let mut stories = 0;
    for round in 0..260 {
        match g.mode {
            Mode::Docked(_) => {
                g.refuel();
                g.repair();
                g.sell_data();
                if let Some(p) = g.applicants().into_iter().next() { let _ = g.hire(p); }
                if let Some(m) = g.board_here().into_iter().nth(r.below(4)) { let _ = g.accept(m); }
                let ships = g.ships_for_sale();
                if !ships.is_empty() && r.chance(0.3) { let _ = g.buy_ship(ships[r.below(ships.len())].clone()); }
                g.undock();
            }
            Mode::Surface(_) => {
                for _ in 0..4 { g.sound(); g.work(); fly(&mut g, Input { ctrl: Ctrl { aim: Some(r.angle()), ..Ctrl::default() }, push: 1.0, steering: true }, 6.0, |g| g.land.is_none()); }
                if r.chance(0.3) { let _ = g.set_off(r.below(6)); }
                if let Some(l) = &mut g.land { l.pos = vec2(3.0, 15.0); g.launch(); }
            }
            Mode::Normal => match r.below(6) {
                0 => g.request_dock(),
                1 => g.request_land(),
                2 => { g.hail(); while let Some(i) = g.replies().iter().rposition(|x| x.1).filter(|_| g.life.talk.as_ref().is_some_and(|t| !t.over())) { g.reply(i); } g.hang_up(); }
                3 => { let n = g.galaxy.stars.len(); g.plot(r.below(n.min(60))); g.engage(); }
                _ => { let n = g.sys.bodies.len(); g.target = Some(Target::Body(r.below(n))); g.engage(); }
            },
            Mode::Cruise => {
                if let Some(e) = &g.incident {
                    if e.end.is_none() { let n = e.choices.len(); g.decide(r.below(n)); }
                    if g.incident.as_ref().is_some_and(|e| e.end.is_some()) { g.close_incident(); }
                }
                if r.chance(0.3) { g.all_hands(); }
                if r.chance(0.5) { g.hurry_up() } else { g.wait() }
                for _ in 0..20 { g.strike_out(); fly(&mut g, Input { ctrl: Ctrl { aim: Some(r.angle()), ..Ctrl::default() }, push: 1.0, steering: true }, 0.4, |_| false); }
            }
            _ => {}
        }
        fly(&mut g, throttle(0.9), 15.0, |g| g.life.story.is_some());
        g.life.tale = None;
        if g.life.story.is_some() {
            stories += 1;
            let n = g.life.story.as_ref().unwrap().event.choices.len();
            for i in (0..n).rev() { if g.life.story.as_ref().is_some_and(|s| s.end.is_none()) { g.answer(i); } }
            assert!(g.life.story.as_ref().is_none_or(|s| s.end.is_some()), "no way out of a story");
            g.close_story();
        }
        assert!(g.me().pos.is_finite() && g.me().vel.is_finite() && g.fuel.is_finite() && g.credits >= 0, "round {round}: {:?}", g.mode);
        assert!(g.cargo_used() <= g.me().spec().cargo.max(g.cargo_used().min(40)));
        if round % 20 == 0 {
            let text = save::encode(&g);
            let b = save::decode(&text).unwrap_or_else(|| panic!("unreadable: {text}"));
            assert_eq!(b.life.missions.len(), g.life.missions.len());
        }
    }
    println!("{stories} stories, {} jumps, {} landings, {} credits", g.jumps, g.life.landings, g.credits);
    assert!(stories > 3 && g.jumps + g.life.landings > 0);
}
#[test]
fn long_lives_a() { (1..4).for_each(long_life) }
#[test]
fn long_lives_b() { (11..14).for_each(long_life) }

fn every_room_of(port: orbix::galaxy::Port) {
    use orbix::deck::{Deck, Site};
    use orbix::galaxy::Port;
    use orbix::people::Role;
    let mut wrong = vec![];
    for seed in 0..14u64 {
        for hull in [Hull::Drone, Hull::Fighter, Hull::Sloop, Hull::Freighter, Hull::Titan] {
            let f = Faction::ALL[seed as usize % 3];
            let boss = Person::new(seed, f, Role::Harbourmaster);
            let mut d = Deck::station(Site::Station { system: 0, body: seed as usize, hull }, seed * 977, f, port, boss, (hull, Faction::ALL[(seed as usize + 1) % 3]), 20);
            assert_eq!(d.desks.len(), 9 + usize::from(port.travels() || port == Port::Ground));
            wrong.extend(d.connected().err());
            assert!(d.folk.len() > 15, "{port:?} {seed} is empty");
            // People never walk through walls, nor over the ship in the hangar
            for n in 0..if seed % 3 == 0 { 600 } else { 0 } {
                d.step(Vec2::new(0.3, 0.1), 0.05);
                let bad = |p: Vec2| !d.open(p) || d.ship.is_some_and(|s| (p.x - s.pos.x).abs() < s.long * 0.4 && s.reach(p.x).is_some_and(|(up, down)| p.y > s.pos.y - up && p.y < s.pos.y + down));
                if let Some(f) = d.folk.iter().find(|f| bad(f.pos)).filter(|_| n % 10 == 0) {
                    wrong.push(format!("{port:?} {seed} {hull:?}: somebody stands in a wall or on the ship at {}, {:?}, step {n}", f.pos, (f.pose, f.role, f.steps, f.moving, f.face)));
                    break;
                }
            }
            if !d.free(d.pos) {
                wrong.push(format!("{port:?} {seed} {hull:?}: the pilot stands in something at {}", d.pos));
            }
        }
    }
    assert!(wrong.is_empty(), "{} problems: {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
}
#[test]
fn every_room_of_a_ring() { every_room_of(orbix::galaxy::Port::Ring) }
#[test]
fn every_room_of_a_cylinder() { every_room_of(orbix::galaxy::Port::Cylinder) }
#[test]
fn every_room_of_an_outpost() { every_room_of(orbix::galaxy::Port::Outpost) }
#[test]
fn every_room_of_a_refinery() { every_room_of(orbix::galaxy::Port::Refinery) }
#[test]
fn every_room_of_a_carrier() { every_room_of(orbix::galaxy::Port::Capital) }
#[test]
fn every_room_of_a_titan() { every_room_of(orbix::galaxy::Port::Titan) }
#[test]
fn every_room_on_the_ground() { every_room_of(orbix::galaxy::Port::Ground) }

#[test]
fn every_room_of_every_ship() {
    use orbix::deck::{outline, Deck, rooms_of};
    use orbix::people::Crew;
    let mut wrong = vec![];
    for hull in Hull::ALL {
        for f in Faction::ALL {
            let d = Deck::own(hull, f, &Crew::new(5, f, hull));
            wrong.extend(d.connected().err());
            // Saved damage counts on this order
            assert_eq!(d.zones.iter().map(|z| z.room).collect::<Vec<_>>(), rooms_of(hull, f));
            // Every floor lies inside the true outline of the hull
            let long = d.long * 1.04;
            for s in &d.slabs {
                for i in 0..=8 {
                    for p in [s.shape.point(i as f32 / 8.0, 0.0), s.shape.point(i as f32 / 8.0, 1.0)] {
                        let Some((a, b)) = outline(hull, f, 0.5 - p.x / long) else { panic!("{hull:?} {f:?}: a floor beyond the bow or stern") };
                        if p.y < -a * long * 0.5 || p.y > b * long * 0.5 {
                            wrong.push(format!("{hull:?} {f:?}: a floor sticks out of the hull at {p}"));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} problems: {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
}

#[test]
fn carriers_travel_and_take_the_pilot_along() {
    let g = Galaxy::new();
    let reach = 29.1;
    for c in &g.carriers {
        assert!(c.route.iter().all(|s| g.stars[*s].stations > 0));
        for e in 0..c.route.len() as u64 {
            let (a, b) = (c.stop(e), c.stop(e + 1));
            assert!(a == b || g.distance(a, b) <= reach, "{} jumps too far", c.name);
            assert_eq!(g.system(a, e).bodies.iter().filter(|b| b.name == c.name).count(), 1);
        }
        // Nothing that was there before gets another number
        let s = c.stop(0);
        let (plain, full) = (system(&g.stars[s]), g.system(s, 0));
        assert!(plain.bodies.iter().zip(&full.bodies).all(|(a, b)| a.name == b.name));
    }
    let mut g = Game::new();
    g.credits = 500_000;
    let i = g.sys.bodies.iter().position(|b| b.is_carrier()).expect("the first carrier is at Sol");
    let (name, home) = (g.sys.bodies[i].name.clone(), g.home);
    g.undock();
    g.put(g.sys.bodies[i].pos + dvec2(0.0, 9000.0));
    g.request_dock();
    assert!(fly(&mut g, Input::default(), 200.0, |g| matches!(g.mode, Mode::Docked(_))), "cannot dock");
    assert_eq!((g.dock_station().map(|b| b.name.clone()), g.home), (Some(name.clone()), home));
    let food = 0;
    assert!(g.buy(food, 2) > 0 || g.market(i).is_some());
    for _ in 0..3 {
        let to = g.passage().expect("a carrier takes passengers").0;
        g.ride();
        assert_eq!((g.here, g.dock_station().map(|b| b.name.clone())), (to, Some(name.clone())));
        let copy = save::decode(&save::encode(&g)).expect("save");
        assert_eq!((copy.here, copy.mode, copy.epoch, copy.home), (g.here, g.mode, g.epoch, g.home));
        assert_eq!(copy.cargo, g.cargo);
    }
}

#[test]
fn the_own_ship_flies_on_while_the_pilot_walks() {
    let mut g = Game::new();
    g.undock();
    g.rise();
    assert!(g.deck.is_some(), "even a sloop has rooms");
    g.take_helm();
    g.ships[0].refit(Fit::stock(Hull::Capital, Faction::Human, Grade::B, Tech::T1));
    g.tune();
    g.put(g.me().pos + dvec2(0.0, 30_000.0));
    g.ships[0].quiet = 99.0;
    g.rise();
    let start = g.deck.as_ref().expect("deck").pos;
    let mut input = throttle(0.5);
    (input.ctrl.aim, input.push, input.steering) = (Some(3.1), 1.0, true);
    let angle = g.me().angle;
    fly(&mut g, input, 2.0, |_| false);
    assert!(g.deck.as_ref().expect("still on board").pos.distance(start) > 3.0);
    assert!((g.me().angle - angle).abs() < 0.01 && g.me().vel.length() > 1.0);
    g.take_helm();
    assert!(g.deck.is_none());
}

// --- Journeys, the ship as a place, and the ground ---

/// Under way from Gagarin Station to Mars.
fn under_way() -> Game {
    let mut g = Game::new();
    g.undock();
    g.ships.truncate(1);
    g.target = Some(Target::Body(body(&g, "Mars")));
    g.engage();
    assert!(fly(&mut g, throttle(0.0), 6.0, |g| g.mode == Mode::Cruise), "{}", g.message.0);
    g
}

#[test]
fn waiting_shortens_a_journey_and_the_arrival_is_announced() {
    let run = |pace: usize| {
        let mut g = under_way();
        let (from, eta) = (g.me().pos, g.eta());
        let mut seconds = 0.0;
        while g.mode == Mode::Cruise && seconds < 400.0 {
            settle(&mut g);
            if let Some(v) = &mut g.voyage { v.pace = pace; }
            g.update(&throttle(0.0), DT);
            seconds += DT;
        }
        let mars = body(&g, "Mars");
        assert_eq!((g.mode, g.nearest_world().0), (Mode::Normal, mars));
        assert!(g.landable() == Some(mars) && g.me().pos.distance(from) > 1.0e10);
        assert_eq!(g.notice.as_ref().map(|n| n.title.as_str()), Some("Arrived at Mars"));
        // The banner goes away on its own
        fly(&mut g, throttle(0.0), 8.0, |_| false);
        assert!(g.notice.is_none());
        (seconds, eta)
    };
    let ((slow, eta), (fast, _)) = (run(0), run(3));
    assert!((20.0..140.0).contains(&slow) && slow > eta * 0.9, "{slow} s, promised {eta} s");
    assert!(fast < slow / PACES[3] as f32 * 4.0 + 1.0, "{fast} s when waiting, {slow} s otherwise");
}

#[test]
fn an_incident_stops_time_until_it_is_answered() {
    let mut g = under_way();
    g.wait();
    g.happen(Some(Trouble::Rocks));
    let done = g.voyage.as_ref().unwrap().done;
    fly(&mut g, throttle(1.0), 5.0, |_| false);
    assert_eq!(g.voyage.as_ref().unwrap().done, done);
    g.decide(99);
    assert!(g.incident.as_ref().is_some_and(|e| e.end.is_none()), "a wrong number must not close it");
    g.decide(2);
    g.close_incident();
    fly(&mut g, throttle(1.0), 1.0, |_| false);
    assert!(g.voyage.as_ref().unwrap().done > done);
}

#[test]
fn every_answer_to_every_incident_has_an_end() {
    for hull in [Hull::Drone, Hull::Fighter, Hull::Sloop, Hull::Cruiser, Hull::Titan] {
        for kind in Trouble::ALL {
            for choice in 0..4 {
                for seed in 0..6u64 {
                    let mut g = Game::start(seed * 31 + 7);
                    g.credits = 900_000_000_000;
                    g.buy_ship(Fit::stock(hull, Faction::Human, Grade::C, Tech::T1)).unwrap();
                    g.undock();
                    g.target = Some(Target::Body(body(&g, "Mars")));
                    g.engage();
                    assert!(fly(&mut g, throttle(0.0), 6.0, |g| g.mode == Mode::Cruise));
                    g.happen(Some(kind));
                    if choice >= g.incident.as_ref().unwrap().choices.len() { continue }
                    g.decide(choice);
                    match &g.incident {
                        Some(e) => assert!(e.end.as_ref().is_some_and(|t| t.len() > 10), "{kind:?} {choice}"),
                        None => assert_eq!(g.mode, Mode::Normal, "{kind:?} {choice}"),
                    }
                    g.close_incident();
                    fly(&mut g, throttle(0.0), 3.0, |_| false);
                    assert!(g.me().hull > 0.0 && !matches!(g.mode, Mode::Dead(_)), "{hull:?} {kind:?} {choice}: {:?}", g.mode);
                    assert!(g.wounds.iter().all(|w| [w.wear, w.fire, w.breach].iter().all(|v| (0.0..=1.0).contains(v))));
                }
            }
        }
    }
}

#[test]
fn the_crew_puts_out_fires_and_mends_the_ship() {
    use orbix::deck::Room;
    for hull in [Hull::Sloop, Hull::Frigate, Hull::Titan] {
        let mut g = Game::new();
        g.credits = 900_000_000_000;
        g.buy_ship(Fit::stock(hull, Faction::Synthetic, Grade::C, Tech::T1)).unwrap();
        g.undock();
        g.ships.truncate(1);
        g.target = Some(Target::Body(body(&g, "Neptune")));
        g.engage();
        assert!(fly(&mut g, throttle(0.0), 6.0, |g| g.mode == Mode::Cruise));
        let whole = g.drive();
        let zone = g.deck.as_ref().unwrap().zones.iter().position(|z| z.room == Room::Engines).expect("a reactor room");
        g.wounds[zone] = orbix::deck::Wound { wear: 0.6, fire: 0.5, breach: 0.0 };
        assert!(g.drive() < whole * 0.8, "a broken reactor slows the ship down");
        assert!(g.send_crew(zone).is_some(), "{hull:?}: nobody goes");
        let mended = (0..90 * 60).any(|_| {
            settle(&mut g);
            g.update(&throttle(0.0), DT);
            !g.wounds[zone].any()
        });
        assert!(mended, "{hull:?}: {:?} after ninety seconds", g.wounds[zone]);
        assert!((g.drive() - whole).abs() < 0.01);
    }
}

#[test]
fn raiders_on_board_can_be_beaten() {
    let (mut won, mut hurt) = (0, 0.0f32);
    for seed in 0..8u64 {
        let mut g = Game::start(seed + 3);
        g.credits = 50_000;
        g.buy_arm(Arm::Saber).unwrap();
        g.wear(Armor::Combat).unwrap();
        g.undock();
        g.target = Some(Target::Body(body(&g, "Mars")));
        g.engage();
        assert!(fly(&mut g, throttle(0.0), 6.0, |g| g.mode == Mode::Cruise));
        g.happen(Some(Trouble::Raiders));
        g.decide(2);
        g.close_incident();
        assert!(g.deck.as_ref().unwrap().fray.foes() > 0);
        g.wait();
        assert_eq!(g.voyage.as_ref().unwrap().pace, 0, "nobody waits while raiders are on board");
        for _ in 0..60 * 60 {
            g.strike_out();
            // Through the corridors to the next one, then straight at them
            let d = g.deck.as_mut().unwrap();
            let foe = d.fray.nearest_foe(d.pos, 99.0).map(|i| d.fray.fighters[i].pos);
            let near = foe.filter(|p| p.distance(d.pos) < 3.0 || d.zone(*p) == d.zone(d.pos));
            if let Some(z) = foe.filter(|_| near.is_none() && d.path.is_empty()).and_then(|p| d.zone(p)) { d.walk_to(z) }
            let way = near.map(|p| (p - d.pos).to_angle());
            g.update(&Input { ctrl: Ctrl { aim: way, ..Ctrl::default() }, push: way.map_or(0.0, |_| 1.0), steering: way.is_some() }, DT);
            if g.deck.as_ref().is_none_or(|d| d.fray.foes() == 0) { break }
        }
        let d = g.deck.as_ref().expect("still on board");
        assert_eq!(d.fray.foes(), 0, "the fight does not end: {:?}, pilot at {} with {}", d.fray.fighters, d.pos, d.health);
        won += usize::from(g.notice.as_ref().is_some_and(|n| n.title.contains("yours again")));
        hurt = hurt.max(1.0 - d.health);
    }
    assert!(won >= 5, "won {won} of 8");
    assert!(hurt > 0.0, "raiders never hit");
}

#[test]
fn worlds_have_regions() {
    let g = Galaxy::new();
    let sol = system(&g.stars[0]);
    let of = |n: &str| orbix::regions::regions(&g.stars[0], sol.bodies.iter().find(|b| b.name == n).unwrap(), true);
    let earth = of("Earth");
    for n in ["New York", "California", "Shenzhen", "Jakarta"] {
        assert!(earth.iter().any(|r| r.name == n && r.people > 0.0 && r.port.is_some()), "{n}");
    }
    assert!(of("Jupiter").is_empty() && of("Neptune").is_empty());
    let (mut wild, mut settled) = (0, 0);
    for (n, s) in g.stars.iter().enumerate().filter(|(n, _)| n % 7 == 0) {
        let v = system(s);
        for (i, b) in v.bodies.iter().enumerate().filter(|(_, b)| b.world().is_some()) {
            let home = galaxy::inhabited(s, &v.bodies, i);
            let all = orbix::regions::regions(s, b, home);
            assert_eq!(all.is_empty(), !b.has_ground(), "{} of star {n}", b.name);
            let mut names: Vec<_> = all.iter().map(|r| &r.name).collect();
            names.sort();
            names.dedup();
            assert_eq!(names.len(), all.len(), "two regions of {} share a name", b.name);
            for (k, r) in all.iter().enumerate() {
                assert!(r.lat.abs() <= 90.0 && r.lon.abs() <= 180.0 && r.rich.iter().all(|v| (0.0..1.0).contains(v)), "{r:?}");
                assert!(home || r.people == 0.0 && r.port.is_none(), "people on unknown {}", b.name);
                let port = v.bodies.iter().filter(|p| p.is_ground() && p.parent == i && p.region == k).count();
                assert_eq!(port, usize::from(r.port.is_some()), "{}, {}", r.name, b.name);
            }
            if home { settled += 1 } else { wild += 1 }
        }
    }
    assert!(wild > 300 && settled > 20, "{wild} unknown worlds, {settled} known");
}

/// Towns of every kind: buildings of all shapes, none on a street, none on another one.
#[test]
fn towns_have_streets_and_shapes() {
    let g = Game::new();
    let port = g.sys.bodies.iter().position(|b| b.name == "New York Spaceport").expect("the port");
    let mut plans = std::collections::HashSet::new();
    for site in 0..24u64 {
        let mut biome = g.below(g.sys.bodies[port].parent).expect("a world");
        biome.town = true;
        biome.water = None;
        let l = orbix::land::Land::new(0, site * 7919, biome, 1.0, 100.0);
        plans.insert((l.plan.avenues > 0, l.plan.straight));
        let all = l.houses(Vec2::splat(-420.0), Vec2::splat(420.0));
        assert!(all.len() > 120, "{:?}: only {} houses", l.plan, all.len());
        assert!((0..12).all(|k| all.iter().any(|h| h.look == k)), "a shape is missing");
        for (i, h) in all.iter().enumerate() {
            assert!(h.pos.length() > 60.0);
            assert!(l.plan.street(h.pos) > 19.0, "{:?}: a house at {} is {} from a street", l.plan, h.pos, l.plan.street(h.pos));
            for o in &all[..i] {
                assert!(h.pos.distance(o.pos) > 29.0, "{:?}: houses at {} and {}", l.plan, h.pos, o.pos);
            }
        }
        // The same houses come back whatever part one looks at
        let part = l.houses(Vec2::splat(80.0), Vec2::splat(200.0));
        assert!(part.iter().all(|h| all.iter().any(|o| o.id == h.id && o.pos == h.pos)));
    }
    assert_eq!(plans.len(), 3, "{plans:?}");
}

#[test]
fn a_land_station_opens_to_the_town() {
    let mut g = Game::new();
    g.undock();
    let port = g.sys.bodies.iter().position(|b| b.name == "New York Spaceport").expect("the port");
    let earth = body(&g, "Earth");
    g.site = Some((earth, g.sys.bodies[port].region));
    g.put(g.sys.bodies[earth].pos + dvec2(0.0, low_orbit(&g.sys.bodies[earth])));
    g.ships.truncate(1);
    g.request_land();
    assert!(fly(&mut g, throttle(0.0), 30.0, |g| g.mode == Mode::Docked(port)), "{:?}: {}", g.mode, g.message.0);
    assert!(g.market(port).is_some());
    g.go_out();
    assert_eq!(g.mode, Mode::Surface(earth));
    let l = g.land.as_ref().unwrap();
    assert!(l.biome.town && l.gate == Some(port) && l.danger == 0);
    assert!(!l.houses(Vec2::splat(-300.0), Vec2::splat(300.0)).is_empty(), "a city without houses");
    // Walls stop the pilot
    let house = l.houses(Vec2::splat(-300.0), Vec2::splat(300.0)).into_iter().find(|h| h.look < 4).expect("a square house");
    let way = Vec2::from_angle(house.turn);
    g.land.as_mut().unwrap().pos = house.pos - way * (house.size * 0.5 + 6.0);
    let on = Input { ctrl: Ctrl { aim: Some(house.turn), ..Ctrl::default() }, push: 1.0, steering: true };
    fly(&mut g, on, 12.0, |_| false);
    let l = g.land.as_mut().unwrap();
    let d = l.pos - house.pos;
    assert!(d.dot(way).abs().max(d.dot(way.perp()).abs()) > house.size * 0.40, "the pilot walked into a house");
    g.launch();
    assert_eq!(g.mode, Mode::Surface(earth), "too far from the gate");
    // The gate leads back in, also from its own door
    g.land.as_mut().unwrap().pos = orbix::land::GATE + vec2(0.0, 11.0);
    g.launch();
    assert_eq!(g.mode, Mode::Docked(port));
    // A drive to a place without a station ends on open ground, one with a station inside it
    let all = g.regions_of(earth);
    let to = |n: &str| all.iter().position(|r| r.name == n).unwrap();
    for (name, inside) in [("Sahara", false), ("London", true)] {
        assert!(g.set_off(to(name)).is_ok(), "{name}");
        assert_eq!(g.mode, Mode::Trek(earth));
        assert!(fly(&mut g, throttle(0.0), 120.0, |g| !matches!(g.mode, Mode::Trek(_))), "never reached {name}");
        assert_eq!(matches!(g.mode, Mode::Docked(_)), inside, "{name}: {:?}", g.mode);
        assert_eq!(g.notice.as_ref().unwrap().title, format!("Arrived at {name}"));
    }
}

#[test]
fn vehicles_differ_in_water_and_speed() {
    let mut far = vec![];
    for v in Vehicle::ALL {
        let mut g = Game::new();
        g.credits = 1_000_000;
        g.drive_with(v).unwrap();
        g.undock();
        let earth = body(&g, "Earth");
        let sea = g.regions_of(earth).iter().position(|r| r.name == "Amazon").unwrap();
        g.site = Some((earth, sea));
        g.put(g.sys.bodies[earth].pos + dvec2(0.0, low_orbit(&g.sys.bodies[earth])));
        g.ships.truncate(1);
        g.request_land();
        assert!(fly(&mut g, throttle(0.0), 30.0, |g| g.mode == Mode::Surface(earth)));
        let l = g.land.as_mut().unwrap();
        l.pos = l.rover;
        g.board();
        assert!(!g.land.as_ref().unwrap().on_foot);
        let mut deep = -9.0f32;
        let mut top = 0.0f32;
        for k in 0..24 {
            let drive = Input { ctrl: Ctrl { aim: Some(k as f32 * 0.26), ..Ctrl::default() }, push: 1.0, steering: true };
            fly(&mut g, drive, 5.0, |_| false);
            let l = g.land.as_ref().unwrap();
            (deep, top) = (deep.max(l.depth(l.pos)), top.max(l.vel.length()));
            assert!(v.floats() || deep < 0.6, "{v:?} stands {deep} m deep");
        }
        far.push((v, top));
        assert!(top > v.speed() * 0.6, "{v:?} reaches only {top}");
    }
    assert!(far.iter().find(|f| f.0 == Vehicle::Bike).unwrap().1 > far.iter().find(|f| f.0 == Vehicle::Crawler).unwrap().1, "{far:?}");
}

#[test]
fn exploring_a_region_gives_data_to_sell() {
    let mut g = Game::new();
    let start = (1..g.galaxy.stars.len()).find(|i| {
        let v = system(&g.galaxy.stars[*i]);
        (0..v.bodies.len()).any(|b| v.bodies[b].has_ground() && !galaxy::inhabited(&g.galaxy.stars[*i], &v.bodies, b))
    }).expect("an unknown world");
    g.place(start, None);
    let i = (0..g.sys.bodies.len()).find(|b| g.sys.bodies[*b].has_ground() && !g.known(*b)).unwrap();
    assert!(!g.known(i));
    g.site = Some((i, 1));
    g.put(g.sys.bodies[i].pos + dvec2(0.0, low_orbit(&g.sys.bodies[i])));
    g.ships.truncate(1);
    g.request_land();
    assert!(fly(&mut g, throttle(0.0), 30.0, |g| g.mode == Mode::Surface(i)));
    let before = g.life.data.len();
    let mut finds = 0;
    for t in g.land.as_ref().unwrap().specials(Vec2::splat(-900.0), Vec2::splat(900.0)) {
        if !matches!(t.what, orbix::land::What::Vein | orbix::land::What::Lode | orbix::land::What::Growth) { continue }
        let l = g.land.as_mut().unwrap();
        (l.pos, l.vel, l.air, l.health) = (t.pos + vec2(t.size * 0.5 + 1.0, 0.0), Vec2::ZERO, l.air_max, 1.0);
        g.work();
        if g.land.as_ref().unwrap().work.is_none() { continue }
        assert!(fly(&mut g, Input::default(), 40.0, |g| g.land.as_ref().is_some_and(|l| l.work.is_none())));
        g.life.tale = None;
        finds += 1;
        if finds == 8 { break }
    }
    assert!(finds >= 5, "only {finds} finds within a kilometre");
    let n = g.life.fields.get(&(start, i, 1)).copied().expect("something was learned");
    assert!(n.iter().map(|v| *v as usize).sum::<usize>() >= 5, "{n:?}");
    assert!(g.life.data.len() > before && g.life.data.iter().all(|d| d.value > 0));
    let copy = save::decode(&save::encode(&g));
    assert!(copy.is_none_or(|c| c.life.fields == g.life.fields));
}

#[test]
fn equipment_and_damage_are_saved_and_old_saves_still_open() {
    let mut g = Game::new();
    g.credits = 1_000_000;
    for a in Arm::ALL { let _ = g.buy_arm(a); }
    assert!(g.buy_arm(Arm::Saber).is_err() && g.kit.arms.len() == 5);
    g.wear(Armor::Powered).unwrap();
    g.drive_with(Vehicle::Skiff).unwrap();
    let rest = g.credits;
    // What is owned costs nothing the second time
    g.wear(Armor::Suit).unwrap();
    g.wear(Armor::Powered).unwrap();
    assert_eq!(g.credits, rest);
    g.undock();
    g.rise();
    g.take_helm();
    g.wounds[0] = orbix::deck::Wound { wear: 0.5, fire: 0.25, breach: 0.75 };
    g.life.fields.insert((0, 3, 2), [1, 2, 3]);
    let text = save::encode(&g);
    let b = save::decode(&text).expect("readable");
    assert_eq!((&b.kit, &b.life.fields), (&g.kit, &g.life.fields));
    assert_eq!((b.wounds[0].wear, b.wounds[0].fire, b.wounds[0].breach), (0.5, 0.25, 0.75));
    // A save of 0.4.0 has none of these lines
    let old: String = text.lines().filter(|l| !["kit=", "rooms=", "fields="].iter().any(|k| l.starts_with(k))).map(|l| format!("{l}\n")).collect();
    let o = save::decode(&old).expect("a save of 0.4.0");
    assert!(o.kit == Kit::default() && o.life.fields.is_empty() && o.credits == g.credits);
    // Nonsense in the new lines costs the equipment, not the save
    let bad = text.replace("kit=", "kit=9|");
    assert!(save::decode(&bad).is_some());
}

#[test]
fn armour_and_weapons_matter() {
    use orbix::arms::{raider, Field, Fray};
    struct Open;
    impl Field for Open {
        fn free(&self, _: Vec2) -> bool { true }
        fn open(&self, _: Vec2) -> bool { true }
    }
    for arm in Arm::ALL {
        let mut r = orbix::rng::Rng(5);
        let mut f = Fray::default();
        f.fighters.push(raider(vec2(arm.reach() * 0.6, 0.0), Faction::Human, 0, &mut r));
        assert_eq!(f.fighters[0].side, Side::Foe);
        let mut at = Vec2::ZERO;
        let down = (0..60 * 40).any(|_| {
            // Whoever carries a blade has to go to them
            let to = f.fighters[0].pos - at;
            if arm.is_blade() && to.length() > arm.reach() * 0.6 { at += to.normalize() * 4.0 * DT }
            f.attack(&Open, at, to.to_angle(), arm, &mut r);
            f.step(&Open, at, to.to_angle(), arm, &mut r, DT);
            f.foes() == 0
        });
        assert!(down, "{arm:?} never wins");
    }
    assert!(Armor::ALL.windows(2).all(|a| a[0].stops() < a[1].stops() && a[0].price() < a[1].price()));
}

/// Minutes in a station: people sit, work, walk and talk to each other, and some of them need help.
#[test]
fn people_live_their_own_lives() {
    use orbix::deck::{Deck, Site};
    use orbix::galaxy::Port;
    use orbix::people::Role;
    use orbix::social::{Ask, NEAR};
    let g = Game::new();
    let (mut kinds, mut plays, mut thanks) = ([0; 4], 0, 0);
    for (seed, port) in [(1u64, Port::Ring), (2, Port::Capital), (3, Port::Outpost)] {
        let f = Faction::ALL[seed as usize % 3];
        let mut d = Deck::station(Site::Station { system: 0, body: 1, hull: Hull::Sloop }, seed, f, port, Person::new(seed, f, Role::Harbourmaster), (Hull::Sloop, f), 24);
        d.social.rumours = orbix::social::rumours(&g);
        d.social.names = orbix::social::names(&g, "Test Station");
        let hall = d.zones.iter().position(|z| z.room == orbix::deck::Room::Hall).expect("a hall");
        d.pos = d.zones[hall].hub;
        let (mut said, mut pairs, mut last) = (std::collections::HashSet::new(), 0, String::new());
        for n in 0..(300.0 / 0.05) as usize {
            d.step(Vec2::ZERO, 0.05);
            for b in &d.social.bubbles {
                assert!(!b.text.contains(['{', '}', '|']) && b.text.len() < 170, "{}", b.text);
                assert!(b.who < d.folk.len());
                if said.insert(b.text.clone()) && d.social.busy(b.who) && last != b.text { pairs += 1; last = b.text.clone() }
            }
            let now = d.busy_people();
            (0..4).for_each(|k| kinds[k] = kinds[k].max(now[k]));
            if n % 40 == 0 {
                if let Some(who) = d.social.need() {
                    plays += 1;
                    d.address(who);
                    assert!(d.social.meeting.as_ref().unwrap().help.is_some());
                    d.ask(Ask::Help);
                    d.ask(Ask::Bye);
                    assert!(d.social.need().is_none());
                }
            }
        }
        thanks += d.social.thanks;
        assert!(said.len() > 30 && pairs > 20, "{port:?}: only {} lines, {pairs} in talks", said.len());
        // Everybody has an answer to everything
        let near = (0..d.folk.len()).min_by(|a, b| d.folk[*a].pos.distance(d.pos).total_cmp(&d.folk[*b].pos.distance(d.pos))).unwrap();
        let to = d.folk[near].pos;
        d.pos = to + Vec2::new(NEAR * 0.5, 0.0);
        d.address(near);
        for what in [Ask::Rumour, Ask::About, Ask::Rumour, Ask::Rumour, Ask::Help] {
            d.ask(what);
            let words = &d.social.meeting.as_ref().expect("still talking").words;
            assert!(words.len() > 8 && !words.contains('{'), "{words}");
        }
        d.ask(Ask::Bye);
        assert!(d.social.meeting.is_none());
    }
    assert!(kinds[0] > 3 && kinds[1] > 1 && kinds[3] > 0, "nobody sits, works or talks: {kinds:?}");
    assert!(plays > 0 && thanks > 0, "{plays} calls for help, {thanks} credits");
}

#[test]
fn rumours_are_true() {
    let mut g = Game::new();
    for name in ["Sol", "Barnard's Star", "Sirius"] {
        let Some(i) = g.galaxy.stars.iter().position(|s| s.name.contains(name)) else { continue };
        g.here = i;
        let list = orbix::social::rumours(&g);
        assert!(list.len() >= 5, "{name}: {list:?}");
        assert!(list.iter().all(|t| !t.contains('{') && t.len() < 190), "{list:?}");
        // Dangerous stars that people warn of are dangerous
        for t in list.iter().filter_map(|t| t.strip_prefix("Stay away from ")) {
            assert!(g.galaxy.stars.iter().any(|s| s.danger >= 2 && t.starts_with(&s.name)), "{t}");
        }
    }
}
