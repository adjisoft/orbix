//! Rules of version 0.7: solid things, cities, flying by hand, devices, games and people with a character.

use macroquad::math::{vec2, Vec2};
use orbix::game::{Game, Input, Mode};
use orbix::kinds::{Faction, Hull};
use orbix::land::{terrain, Land, What, WADE};
use orbix::regions::Ground;

const DT: f32 = 1.0 / 60.0;

fn towards(way: Vec2) -> Input {
    let mut i = Input::default();
    (i.steering, i.push, i.ctrl.aim) = (true, 1.0, Some(way.to_angle()));
    i
}
fn body(g: &Game, name: &str) -> usize {
    g.sys.bodies.iter().position(|b| b.name == name).unwrap_or_else(|| panic!("no {name}"))
}
/// A landing on open ground.
fn ashore(world: &str, region: usize, pilot: u64) -> Game {
    let mut g = Game::start(pilot);
    let i = body(&g, world);
    g.site = Some((i, region));
    let b = g.sys.bodies[i].clone();
    let place = g.regions_of(i)[region].clone();
    let mut l = Land::new(i, pilot * 977, terrain(b.world().unwrap(), b.look, b.seed, Some(&place)), 0.5, 900.0);
    l.region = region;
    l.park(Hull::Sloop, Faction::Human, 36.0);
    g.land = Some(Box::new(l));
    g.mode = Mode::Surface(i);
    g
}

#[test]
fn nothing_invisible_stops_a_rover() {
    // Whenever the rover stands still under full power, something that is drawn must be the reason
    for (world, pilot) in [("Titan", 3), ("Mars", 4), ("Earth", 5), ("Moon", 6)] {
        for way in 0..4 {
            let mut g = ashore(world, 1, pilot + way * 10);
            g.board();
            let a = way as f32 * 1.6 + 0.4;
            let mut stuck = 0.0;
            for _ in 0..(25.0 / DT) as usize {
                let before = g.land.as_ref().unwrap().pos;
                g.update(&towards(Vec2::from_angle(a)), DT);
                let Some(l) = &mut g.land else { break };
                (l.air, l.health) = (l.air_max, 1.0);
                l.fray.fighters.clear();
                if l.pos.distance(before) > 0.02 {
                    stuck = 0.0;
                    continue;
                }
                stuck += DT;
                if stuck > 0.5 {
                    // A thing within reach of the wheels, the ship, or a shore that is marked by deep water
                    let near = l.things(l.pos - 60.0, l.pos + 60.0).iter().any(|t| t.pos.distance(l.pos) < t.canvas() * 0.5 + 3.5 && !matches!(t.what, What::Plant | What::Crater));
                    let shore = (0..16).any(|k| l.depth(l.pos + Vec2::from_angle(k as f32 * 0.393) * 3.0) > WADE);
                    let ship = l.pos.length() < 24.0;
                    assert!(near || shore || ship, "{world}: stopped at {} for no reason", l.pos);
                }
            }
        }
    }
}

#[test]
fn a_rover_gets_away_from_a_shore() {
    let mut tried = 0;
    for pilot in 1..60 {
        let mut g = ashore("Earth", 0, pilot);
        let l = g.land.as_mut().unwrap();
        // The nearest lake
        let Some(p) = (0..400).map(|k| Vec2::from_angle(k as f32 * 0.7) * (40.0 + k as f32)).find(|p| l.depth(*p) > 0.6) else { continue };
        (l.on_foot, l.pos) = (false, vec2(0.0, 26.0));
        let from = (0..200).map(|k| p + (vec2(0.0, 26.0) - p).normalize() * k as f32).find(|q| l.depth(*q) < 0.0).unwrap();
        l.pos = from;
        for _ in 0..240 { g.update(&towards(p - from), DT) }
        let at = g.land.as_ref().unwrap().pos;
        assert!(g.land.as_ref().unwrap().depth(at) < WADE + 0.05);
        for _ in 0..240 { g.update(&towards(from - p), DT) }
        let l = g.land.as_ref().unwrap();
        assert!(l.pos.distance(at) > 5.0, "still at the shore after four seconds: {at} {}", l.pos);
        tried += 1;
        if tried > 5 { return }
    }
    assert!(tried > 0);
}

#[test]
fn nobody_walks_through_the_ship_outside() {
    for hull in [Hull::Fighter, Hull::Sloop, Hull::Freighter] {
        for f in Faction::ALL {
            let mut g = ashore("Mars", 0, 9);
            let l = g.land.as_mut().unwrap();
            let long = hull.length();
            (l.pos, l.rover) = (vec2(3.0, 15.0), vec2(-7.0, 18.0));
            l.park(hull, f, long);
            assert!(l.at_ship() && l.pos.distance(l.rover) < 60.0);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let from = Vec2::from_angle(a) * 40.0;
                g.land.as_mut().unwrap().pos = from;
                for _ in 0..600 {
                    g.update(&towards(-Vec2::from_angle(a)), DT);
                    let l = g.land.as_mut().unwrap();
                    l.air = l.air_max;
                    let wide = if long <= 60.0 { l.pos.length() > 0.8 } else { l.pos.length() > 2.0 };
                    assert!(wide, "{hull:?} {f:?}: inside the hull at {}", l.pos);
                }
            }
        }
    }
}

#[test]
fn the_road_between_regions_is_free() {
    let mut g = Game::start(5);
    let i = body(&g, "Earth");
    let all = g.regions_of(i);
    for (n, r) in all.iter().enumerate() {
        g.mode = Mode::Surface(i);
        g.land = None;
        g.site = Some((i, usize::from(n == 0)));
        if g.set_off(n).is_err() { continue }
        let l = &g.trek.as_ref().unwrap().scene;
        for x in -40..60 {
            let p = vec2(x as f32 * 12.0, 0.0);
            for t in l.things(p - 30.0, p + 30.0) {
                if t.what == What::House { assert!(t.pos.y.abs() > t.size * 0.42 + 3.0, "{}: a house on the road at {}", r.name, t.pos) }
            }
            assert!(l.depth(p) < WADE);
        }
        assert!(r.ground != Ground::Desert || l.biome.water.is_none());
    }
}

#[test]
fn people_do_not_walk_through_each_other() {
    use orbix::deck::{Deck, Site};
    use orbix::galaxy::Port;
    use orbix::people::{Person, Role};
    for (seed, port) in [(4u64, Port::Ring), (6, Port::Ground)] {
        let f = Faction::ALL[seed as usize % 3];
        let mut d = Deck::station(Site::Station { system: 0, body: 1, hull: Hull::Sloop }, seed, f, port, Person::new(seed, f, Role::Harbourmaster), (Hull::Sloop, f), 30);
        d.pos = d.zones[1].hub;
        let (mut inside, mut pairs, mut steps) = (0, 0, 0);
        for n in 0..(80.0 / DT) as usize {
            d.step(Vec2::from_angle(n as f32 * 0.006) * if n % 900 < 700 { 1.0 } else { 0.0 }, DT);
            assert!(d.free(d.pos), "the pilot stands in something at {}", d.pos);
            for (i, a) in d.folk.iter().enumerate().filter(|a| a.1.pos.distance(d.pos) < 25.0 && a.1.pose == orbix::deck::Pose::Stand && a.1.pace < 6.0) {
                steps += 1;
                if a.pos.distance(d.pos) < 0.45 { inside += 1 }
                pairs += d.folk[i + 1..].iter().filter(|b| b.pose == orbix::deck::Pose::Stand && b.pace < 6.0 && b.pos.distance(a.pos) < 0.42).count();
            }
        }
        assert!(inside * 200 < steps, "{port:?}: the pilot stood inside somebody {inside} times of {steps}");
        assert!(pairs * 100 < steps, "{port:?}: people stood inside each other {pairs} times of {steps}");
    }
}

#[test]
fn the_parked_ship_is_solid_up_to_its_engines() {
    use orbix::deck::Moored;
    for hull in [Hull::Drone, Hull::Fighter, Hull::Sloop] {
        for f in Faction::ALL {
            let m = Moored { pos: Vec2::ZERO, long: hull.length(), hull, faction: f };
            for (x, y, _) in orbix::render::nozzles(hull, f) {
                // The nozzle lies at the end of the engine: a little before it is metal
                let p = vec2(y, -x) * hull.length() * 0.52 - vec2(hull.length() * 0.05, 0.0);
                let (up, down) = m.reach(p.x).expect("within the ship");
                assert!(p.y > -up - 0.3 && p.y < down + 0.3, "{hull:?} {f:?}: an engine at {p} sticks out of {up} {down}");
            }
        }
    }
}

fn gas(t: f32, aim: Option<f32>) -> Input {
    let mut i = Input::default();
    (i.ctrl.throttle, i.ctrl.aim, i.steering) = (t, aim, aim.is_some());
    i
}

#[test]
fn free_flight_goes_anywhere_and_ends_anywhere() {
    let mut g = Game::start(3);
    g.undock();
    g.ships.truncate(1);
    g.roam();
    assert_eq!(g.mode, Mode::Roam);
    let moon = body(&g, "Moon");
    let first = g.sys.bodies[moon].pos.distance(g.me().pos);
    let (mut signals, mut quickest) = (0, 0.0f64);
    let mut seconds = 0.0;
    while g.mode == Mode::Roam && seconds < 120.0 {
        let way = (g.sys.bodies[moon].pos - g.me().pos).to_angle() as f32;
        g.update(&gas(1.0, Some(way)), DT);
        (g.life.story, g.life.tale) = (None, None);
        seconds += DT;
        quickest = quickest.max(g.cruise);
        if let Some(r) = &g.roaming { signals = signals.max(r.signals.len()) }
        for b in g.sys.bodies.iter().filter(|b| !b.is_port()) {
            assert!(b.pos.distance(g.me().pos) > b.radius, "inside {}", b.name);
        }
        if g.haven_near() == Some(moon) { break }
    }
    assert!(seconds > 8.0 && seconds < 90.0, "to the Moon in {seconds} s from {first}");
    assert!(quickest > 1.0e6, "{quickest}");
    g.roam_stop();
    assert_eq!(g.mode, Mode::Normal);
    assert!(g.sys.bodies[moon].pos.distance(g.me().pos) < g.sys.bodies[moon].radius * 2.0);

    // Out into the emptiness and back: signals turn up, and each of them leads to something
    let mut found = 0;
    for turn in 0..6 {
        g.ships.truncate(1);
        g.drift.clear();
        (g.bounty, g.charge) = (0, None);
        g.ships[0].hull = g.me().spec().hull;
        if g.mode != Mode::Normal { break }
        g.roam();
        for n in 0..(70.0 / DT) as usize {
            g.update(&gas(1.0, Some(turn as f32)), DT);
            (g.life.story, g.life.tale) = (None, None);
            if n % 30 == 0 && g.signal_near().is_some() { break }
        }
        let near = g.signal_near();
        let (notes, ships) = (g.life.data.len(), g.ships.len());
        g.roam_stop();
        assert_eq!(g.mode, Mode::Normal);
        if near.is_some() {
            found += 1;
            assert!(g.ships.len() > ships || !g.drift.is_empty() || g.life.data.len() > notes, "a signal with nothing behind it");
        }
    }
    assert!(found > 2, "only {found} signals in six flights");
}

#[test]
fn free_flight_carries_the_ship_along() {
    // Without power the ship stays where it is, seen from the world below
    let mut g = Game::start(3);
    g.undock();
    g.roam();
    let earth = body(&g, "Earth");
    let at = g.me().pos - g.sys.bodies[earth].pos;
    for _ in 0..600 { g.update(&gas(0.0, None), DT) }
    let now = g.me().pos - g.sys.bodies[earth].pos;
    assert!(at.distance(now) < 40_000.0, "drifted {} m", at.distance(now));
}
