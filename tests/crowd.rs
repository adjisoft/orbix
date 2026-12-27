//! People on foot must get where they want to go, also when many of them want to pass the same corner.

use macroquad::math::Vec2;
use orbix::deck::{Deck, Pose, Site};
use orbix::galaxy::Port;
use orbix::indoors::House;
use orbix::game::{Game, Input, Mode};
use orbix::kinds::{Faction, Grade, Hull, Tech};
use orbix::fit::Fit;
use orbix::people::{Person, Role};

const DT: f32 = 1.0 / 60.0;

/// What went wrong while the pilot stood still for some minutes.
#[derive(Default, Debug)]
struct Tally { steps: usize, stuck: usize, knots: usize, most: usize, walled: usize, inside: usize, twitch: usize }

fn watch(d: &mut Deck, minutes: f32) -> Tally {
    let mut t = Tally::default();
    // Which way they look, and how far they have turned in half a second
    let mut turns = vec![(0.0f32, 0.0f32); d.folk.len()];
    let mut trail: Vec<Vec<(Vec2, bool, u8)>> = vec![vec![]; d.folk.len()];
    for n in 0..(minutes * 3600.0) as usize {
        d.step(Vec2::ZERO, DT);
        for (f, (face, sum)) in d.folk.iter().zip(&mut turns) {
            if f.moving { *sum += orbix::ship::wrap(f.face - *face).abs() }
            *face = f.face;
        }
        if n % 30 != 0 { continue }
        for (i, f) in d.folk.iter().enumerate() { trail[i].push((((f.pos * 10.0).round() / 10.0), f.moving, d.folk.iter().filter(|o| o.pos.distance(f.pos) < 1.4).count() as u8 - 1)) }
        let near: Vec<usize> = (0..d.folk.len()).filter(|i| { let f = &d.folk[*i]; f.pos.distance(d.pos) < 38.0 && f.pose != Pose::Lie && f.pace < 6.0 }).collect();
        for &i in &near {
            let f = &d.folk[i];
            t.steps += 1;
            if turns[i].1 > 3.0 { t.twitch += 1 }
            // Many people on their way in one place, who press against each other
            let knot = near.iter().filter(|j| d.folk[**j].moving && d.folk[**j].pos.distance(f.pos) < 1.3).count();
            if knot >= 5 { t.knots += 1 }
            t.most = t.most.max(knot);
            t.inside += near.iter().filter(|j| **j > i && d.folk[**j].pos.distance(f.pos) < 0.42).count();
            if f.moving && !d.free(f.pos) { t.walled += 1 }
        }
        for t in &mut turns { t.1 = 0.0 }
        if n % 480 == 0 && n > 0 {
            for (i, way) in trail.iter().enumerate() {
                // Eight seconds of steps, and still in the same place
                let last = &way[way.len() - 16..];
                let (a, b) = last.iter().fold((last[0].0, last[0].0), |(a, b), p| (a.min(p.0), b.max(p.0)));
                if last.iter().all(|p| p.1) && a.distance(b) < 1.2 && d.folk[i].pos.distance(d.pos) < 38.0 {
                    t.stuck += 1;
                    println!("{:?} {}", d.folk[i].role, last.iter().map(|(p, _, k)| format!("{:.1},{:.1} {k}  ", p.x, p.y)).collect::<String>());
                }
            }
        }
    }
    t
}

#[test]
fn nobody_circles_around_a_corner() {
    let mut all = vec![];
    for (seed, port, crowd) in [(4u64, Port::Ring, 36), (6, Port::Ground, 30), (11, Port::Outpost, 24)] {
        let f = Faction::ALL[seed as usize % 3];
        let mut d = Deck::station(Site::Station { system: 0, body: 1, hull: Hull::Sloop }, seed, f, port, Person::new(seed, f, Role::Harbourmaster), (Hull::Sloop, f), crowd);
        d.pos = d.zones[1].hub;
        all.push((format!("{port:?}"), watch(&mut d, 4.0)));
    }
    let mut g = Game::start(5);
    g.bench = false;
    for _ in 0..3 { g.update(&Input::default(), DT); }
    let mut d = g.deck.take().expect("a deck");
    let list: Vec<usize> = (0..d.zones.len()).filter(|z| ["Plaza", "Farm", "Factory"].contains(&d.title(d.zones[*z].room))).collect();
    for (z, off) in list.into_iter().take(4).flat_map(|z| [(z, 0.0), (z, 1.5)]) {
        // Right on a point of the net, and beside it
        d.pos = d.zones[z].hub + Vec2::splat(off);
        let name = format!("Gagarin {} {off}", d.title(d.zones[z].room));
        all.push((name, watch(&mut d, 4.0)));
    }
    settle(&all);
}

/// Nobody walks on the spot, no knots of people, nobody inside a wall or in somebody else.
fn settle(all: &[(String, Tally)]) {
    for (name, t) in all {
        println!("{name}: {t:?}");
        assert!(t.steps > 200, "{name}: nobody there");
        assert_eq!(t.stuck, 0, "{name}: people walk on the spot");
        assert!(t.twitch * 50 < t.steps, "{name}: people cannot make up their minds: {t:?}");
        assert!(t.knots * 500 < t.steps && t.most < 7, "{name}: people press together: {t:?}");
        assert!((t.walled + t.inside) * 500 < t.steps, "{name}: people in walls or in each other: {t:?}");
    }
}

#[test]
fn nobody_gets_stuck_in_a_house() {
    let mut all = vec![];
    for (n, kind) in House::ALL.into_iter().enumerate() {
        for id in [5u64, 77] {
            let mut d = Deck::house(id * 0x9E37, kind, 0, Faction::ALL[n % 3]);
            all.push((format!("{kind:?} {id}"), watch(&mut d, 3.0)));
        }
    }
    settle(&all);
}

#[test]
fn nobody_gets_stuck_on_board() {
    for pilot in 1..5 {
        let mut g = Game::start(pilot);
        g.mode = Mode::Normal;
        g.rise();
        let mut still = vec![(0, Vec2::ZERO); g.deck.as_ref().expect("on board").folk.len()];
        for n in 0..(4.0 / DT) as usize * 60 {
            g.update(&Input::default(), DT);
            let Some(d) = g.deck.as_ref() else { break };
            if n % 30 != 0 { continue }
            for (s, f) in still.iter_mut().zip(&d.folk) {
                if f.moving && f.pos.distance(s.1) < 0.8 { s.0 += 1 } else { *s = (0, f.pos) }
                assert!(s.0 < 16, "{} walks on the spot at {}", f.name, f.pos);
            }
        }
    }
}

/// A fire in any room of any ship: somebody of the crew gets there.
#[test]
fn the_crew_reaches_every_room() {
    let mut late = vec![];
    for hull in Hull::ALL {
        let mut g = Game::start(3);
        g.credits = 900_000_000_000;
        if g.buy_ship(Fit::stock(hull, Faction::Human, Grade::C, Tech::T1)).is_err() { continue }
        g.mode = Mode::Normal;
        g.ships.truncate(1);
        g.rise();
        let n = g.deck.as_ref().expect("on board").zones.len();
        if g.deck.as_ref().is_some_and(|d| d.folk.is_empty()) { continue }
        // Not the pilot, who would lend a hand where they stand
        for zone in (0..n).filter(|z| g.deck.as_ref().and_then(|d| d.zone(d.pos)) != Some(*z)).collect::<Vec<_>>() {
            for w in &mut g.wounds { *w = Default::default() }
            g.wounds[zone].wear = 0.2;
            g.send_crew(zone);
            let took = (0..(200.0 / DT) as usize).position(|_| { g.ships.truncate(1); g.update(&Input::default(), DT); !g.wounds[zone].any() });
            let (long, took) = (g.deck.as_ref().map_or(0.0, |d| d.bounds.w), took.map_or(999.0, |n| n as f32 * DT));
            if took > 60.0 { println!("{hull:?} {zone}: {took:.0} s, {long:.0} m") }
            // On foot or by tram, and a little time for the work
            if took > 60.0 + long * 0.06 {
                let d = g.deck.as_ref().expect("still on board");
                late.push(format!("{hull:?} {}: {:?}", d.title(d.zones[zone].room), d.folk.iter().map(|f| (f.job, d.zone(f.pos), f.moving)).take(4).collect::<Vec<_>>()));
            }
        }
    }
    assert!(late.is_empty(), "{} rooms nobody gets to:\n{}", late.len(), late.join("\n"));
}
