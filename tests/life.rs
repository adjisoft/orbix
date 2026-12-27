//! Rules of version 0.7 about people: their character, messages and calls, towns, buildings, and the games on the devices.

use macroquad::math::{vec2, Vec2};
use orbix::arcade::{flip, slide, Arcade, Hand, Kind, Play};
use orbix::city::{Light, Way, CARS};
use orbix::contacts::{presence, Presence, Say, Sort, State, SLOT};
use orbix::deck::{Deck, Room, Use};
use orbix::game::{Game, Input, Mode};
use orbix::indoors::House;
use orbix::kinds::{Faction, Hull};
use orbix::land::{terrain, Land};
use orbix::mind::{Fret, Mind, Temper};
use orbix::people::{Person, Role};
use orbix::rng::Rng;
use orbix::save;
use orbix::social::Ask;

const DT: f32 = 1.0 / 30.0;

/// On foot in a town.
fn town(world: &str, name: &str, pilot: u64) -> Game {
    let mut g = Game::start(pilot);
    let i = g.sys.bodies.iter().position(|b| b.name == world).expect(world);
    let r = g.regions_of(i).iter().position(|r| r.name == name).expect(name);
    g.site = Some((i, r));
    let b = g.sys.bodies[i].clone();
    let place = g.regions_of(i)[r].clone();
    let mut l = Land::new(i, 977 * pilot, terrain(b.world().unwrap(), b.look, b.seed, Some(&place)), 1.0, 900.0);
    l.region = r;
    l.park(Hull::Sloop, Faction::Human, 36.0);
    assert!(l.biome.town, "{name} is no town");
    // In front of a house, at the kerb
    let h = l.houses(Vec2::splat(-240.0), Vec2::splat(240.0)).into_iter().min_by(|a, b| a.pos.length().total_cmp(&b.pos.length())).expect("a house");
    let (door, out) = l.door(&h);
    l.pos = door + out * 1.2;
    l.populate(Faction::Human);
    g.land = Some(Box::new(l));
    g.mode = Mode::Surface(i);
    g
}
/// A contact of the pilot who has given their address.
fn friend(g: &mut Game, seed: u64, faction: Faction) {
    let now = g.time;
    g.book.meet(&Person::new(seed, faction, Role::Trader), 0, "Gagarin Station", now).known = true;
}

#[test]
fn everybody_has_a_character() {
    let mut seen = std::collections::HashSet::new();
    for seed in 0..600u64 {
        for f in [Faction::Human, Faction::Augmented] {
            let m = Mind::of(f, seed * 7919 + 13);
            assert_eq!(m, Mind::of(f, seed * 7919 + 13), "somebody changes their character");
            assert_ne!(m.temper, Temper::Machine);
            seen.insert(m.temper as u8);
            // First they ask, then they get annoyed, then angry; never the other way round
            let steps: Vec<Fret> = (0..600).filter_map(|n| m.fret(n as f32 * 0.05)).collect();
            assert!(steps.windows(2).all(|w| w[0] as u8 <= w[1] as u8));
            assert_eq!((steps[0], *steps.last().unwrap()), (Fret::Asks, Fret::Angry), "{:?}", m.temper);
        }
        let m = Mind::of(Faction::Synthetic, seed);
        assert_eq!(m.temper, Temper::Machine);
        assert!((0..2000).all(|n| m.fret(n as f32 * 0.1) != Some(Fret::Angry)), "a machine shouts");
    }
    assert_eq!(seen.len(), 12, "some tempers never occur");
}

#[test]
fn people_are_online_and_offline() {
    for f in Faction::ALL {
        let (mut there, mut all) = (0, 0);
        for seed in 1..40u64 {
            for n in 0..60 {
                let now = 50_000.0 + n as f64 * 97.0;
                all += 1;
                match presence(f, seed, now) {
                    Presence::Online => there += 1,
                    Presence::Away(last) => {
                        assert!(last <= now && last > now - 41.0 * SLOT, "last seen {} s ago", now - last);
                        assert_eq!(presence(f, seed, last - 1.0), Presence::Online, "last seen while away");
                    }
                    Presence::Nearby => panic!("nearby without a deck"),
                }
            }
        }
        let share = there as f32 / all as f32;
        assert!(share > 0.4 && share < 0.95, "{f:?}: {share}");
    }
}

#[test]
fn notes_are_answered_when_somebody_is_there() {
    let (mut fast, mut slow) = (0, 0);
    for seed in 1..26u64 {
        let mut g = Game::start(seed);
        g.book.hush();
        friend(&mut g, seed * 31, Faction::ALL[seed as usize % 3]);
        let there = g.presence_of(&g.book.friends[0]) == Presence::Online;
        g.send_note(seed * 31, Say::Hello);
        assert_eq!((g.book.friends[0].chat.len(), g.book.friends[0].chat[0].mine), (1, true));
        for _ in 0..(20.0 / DT) as usize { g.update(&Input::default(), DT) }
        let soon = g.book.friends[0].chat.iter().any(|l| !l.mine);
        assert_eq!(soon, there, "seed {seed}: online {there}, answered {soon}");
        if there { fast += 1; assert!(g.book.unread_chat() > 0); continue }
        // They read it when they come back
        slow += 1;
        for _ in 0..61 {
            if g.book.friends[0].chat.iter().any(|l| !l.mine) { break }
            g.time += SLOT;
            for _ in 0..(1.0 / DT) as usize { g.update(&Input::default(), DT) }
        }
        assert!(g.book.friends[0].chat.iter().any(|l| !l.mine), "seed {seed}: never answered");
    }
    assert!(fast > 5 && slow > 3, "{fast} online, {slow} away");
}

#[test]
fn contacts_survive_a_saved_game() {
    let mut g = Game::start(9);
    g.book.hush();
    for n in 0..5 {
        friend(&mut g, 100 + n, Faction::ALL[n as usize % 3]);
        g.send_note(100 + n, Say::ALL[n as usize]);
        g.book.like(100 + n, n as i32 * 20 - 30);
    }
    g.book.post(Sort::News, g.time, "Harbour | office", "A = title", "Two\nlines", None);
    let text = save::encode(&g);
    let b = save::decode(&text).expect("readable");
    assert_eq!(save::encode(&b), text);
    assert_eq!((b.book.friends.len(), b.book.mail.len()), (g.book.friends.len(), g.book.mail.len()));
    assert_eq!(b.book.friends.iter().map(|f| (f.seed, f.bond, f.chat.len())).collect::<Vec<_>>(), g.book.friends.iter().map(|f| (f.seed, f.bond, f.chat.len())).collect::<Vec<_>>());
    // A game from before there were contacts
    let old: String = text.lines().filter(|l| !["friend=", "line=", "mail="].iter().any(|k| l.starts_with(k))).map(|l| format!("{l}\n")).collect();
    assert!(save::decode(&old).expect("old games still load").book.friends.is_empty());
}

#[test]
fn calls_ring_are_answered_and_end() {
    let (mut taken, mut missed) = (0, 0);
    for seed in 1..40u64 {
        let mut g = Game::start(seed);
        g.book.hush();
        friend(&mut g, seed * 17, Faction::ALL[seed as usize % 3]);
        g.dial(seed * 17);
        assert_eq!(g.book.call.as_ref().map(|c| c.state), Some(State::Ringing));
        for _ in 0..(40.0 / DT) as usize {
            g.update(&Input::default(), DT);
            if g.book.call.as_ref().is_none_or(|c| c.state != State::Ringing) { break }
        }
        match g.book.call.as_ref().map(|c| c.state) {
            Some(State::Talking) => {
                taken += 1;
                assert!(!g.book.call.as_ref().unwrap().words.is_empty());
                for _ in 0..14 { g.call_say(Say::Joke) }
                assert!(g.book.call.as_ref().is_none_or(|c| c.state == State::Over), "a call without an end");
            }
            Some(State::Ringing) => panic!("it rings for ever"),
            _ => missed += 1,
        }
    }
    assert!(taken > 5 && missed > 5, "{taken} taken, {missed} missed");
}

#[test]
fn the_puzzles_are_sound() {
    let mut on = [false; 25];
    flip(&mut on, 12);
    assert_eq!(on.iter().filter(|x| **x).count(), 5);
    flip(&mut on, 12);
    assert_eq!(on, [false; 25]);
    flip(&mut on, 0);
    assert_eq!(on.iter().filter(|x| **x).count(), 3);

    let mut c = [0u8; 16];
    c[..4].copy_from_slice(&[1, 1, 2, 2]);
    assert_eq!(slide(&mut c, vec2(-1.0, 0.0)), Some(4 + 8));
    assert_eq!(c[..4], [2, 3, 0, 0], "an element fused twice in one push");
    assert_eq!(slide(&mut c, vec2(-1.0, 0.0)), None);
    assert_eq!(slide(&mut c, vec2(1.0, 0.0)), Some(0));
    assert_eq!(c[..4], [0, 0, 2, 3]);
    assert_eq!(slide(&mut c, vec2(0.0, 1.0)), Some(0));
    assert_eq!(c[12..], [0, 0, 2, 3]);
}

#[test]
fn every_game_can_be_played() {
    for kind in Kind::ALL {
        let (mut best, mut ends) = (0, 0);
        for seed in 1..14u64 {
            let mut a = Arcade::new(kind, seed);
            let mut r = Rng(seed);
            let mut hand = Hand::default();
            for n in 0..60 * 240 {
                if n % 12 == 0 {
                    let way = r.pick(&[vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, 1.0), vec2(0.0, -1.0)]);
                    hand = Hand { swipe: Some(way), at: Some(vec2(r.unit(), r.unit())), tap: Some(vec2(r.unit(), r.unit()) * 0.99) };
                    // Somebody who looks at the screen
                    match &a.play {
                        Play::Breaker { ball, .. } if seed % 2 == 0 => hand.at = Some(*ball / 100.0),
                        Play::Tether { body, food, .. } => {
                            let d = vec2((food.0 - body[0].0) as f32, (food.1 - body[0].1) as f32);
                            hand.swipe = Some(if d.x != 0.0 { vec2(d.x, 0.0) } else { d });
                        }
                        Play::Swarm { drones, .. } => hand.at = drones.first().map(|d| *d / 100.0),
                        _ => {}
                    }
                }
                a.step(&hand, 1.0 / 60.0);
                (hand.swipe, hand.tap) = (None, None);
                assert!(a.level < 200 && a.age.is_finite());
                if a.over { ends += 1; break }
            }
            best = best.max(a.score);
        }
        // A random hand never solves the relays nor lands: those two are only stepped here
        let skill = matches!(kind, Kind::Circuit | Kind::Touchdown);
        assert!(best > 0 || skill, "{kind:?} gives no points");
        assert!(ends > 0 || kind == Kind::Circuit, "{kind:?} never ends");
    }
}

#[test]
fn relays_can_always_be_solved() {
    // By chasing the lights: what the first four rows leave behind decides about the first row
    for seed in 0..30u64 {
        let mut a = Arcade::new(Kind::Circuit, seed);
        let Play::Circuit { on, .. } = a.play else { panic!() };
        let solution = (0..32u32).find_map(|first| {
            let (mut now, mut taps) = (on, vec![]);
            for x in 0..5 { if first >> x & 1 == 1 { flip(&mut now, x); taps.push(x) } }
            for i in 5..25 { if now[i - 5] { flip(&mut now, i); taps.push(i) } }
            now.iter().all(|x| !x).then_some(taps)
        }).expect("cannot be solved");
        for i in solution {
            a.step(&Hand { tap: Some(vec2((i % 5) as f32 + 0.5, (i / 5) as f32 + 0.5) / 5.0), ..Hand::default() }, DT);
        }
        assert!(a.level == 2 && a.score > 0, "seed {seed}");
    }
}

#[test]
fn a_landing_succeeds_with_care() {
    let mut landed = 0;
    for seed in 1..30u64 {
        let mut a = Arcade::new(Kind::Touchdown, seed);
        for _ in 0..60 * 60 {
            let Play::Touchdown { pos, vel, turn, pad, .. } = &a.play else { panic!() };
            // Lean towards the pad, level out above it, brake below a certain speed
            let far = pad - pos.x;
            let lean = ((far * 0.12 - vel.x) * 0.10).clamp(-0.35, 0.35);
            let fast = if far.abs() > 4.0 && pos.y > 45.0 { 0.5 } else { 4.5 };
            let at = if turn - lean > 0.05 { 0.1 } else if turn - lean < -0.05 { 0.9 } else if vel.y > fast { 0.5 } else { -9.0 };
            let hand = Hand { at: (at > 0.0).then_some(vec2(at, 0.5)), ..Hand::default() };
            a.step(&hand, 1.0 / 60.0);
            if a.over || a.level > 1 { break }
        }
        landed += usize::from(a.level > 1);
    }
    assert!(landed > 8, "only {landed} of 29 landings");
}

#[test]
fn traffic_keeps_to_the_streets() {
    for (world, name, pilot) in [("Earth", "Tokyo", 1), ("Earth", "London", 2), ("Earth", "Jakarta", 3)] {
        let mut g = town(world, name, pilot);
        let start = g.land.as_ref().unwrap().pos;
        let (mut driven, mut last) = (0.0, vec![]);
        for n in 0..(90.0 / DT) as usize {
            g.update(&Input::default(), DT);
            let l = g.land.as_ref().unwrap();
            let c = l.city.as_ref().expect("nobody lives here");
            assert!(c.cars.len() > 25 && c.walkers.len() > 35, "{name}: {} cars, {} people", c.cars.len(), c.walkers.len());
            let now: Vec<Vec2> = c.cars.iter().map(|c| c.pos).collect();
            driven += now.iter().zip(&last).map(|(a, b): (&Vec2, &Vec2)| a.distance(*b)).filter(|d| *d < 2.0).sum::<f32>();
            last = now;
            if n % 10 > 0 { continue }
            for k in &c.cars {
                assert!(l.plan.street(k.pos) < 6.0, "{name}: a car {} m beside the street, step {n}: {k:?}", l.plan.street(k.pos));
                let d = l.pos - k.pos;
                let u = Vec2::from_angle(k.face);
                assert!(d.dot(u).abs() > CARS[k.look].1 - 0.1 || d.dot(u.perp()).abs() > CARS[k.look].2 - 0.1, "{name}: a car drives over the pilot");
            }
            let near = l.houses(l.pos - 90.0, l.pos + 90.0);
            for w in c.walkers.iter().filter(|w| w.f.pos.distance(l.pos) < 60.0) {
                assert!(near.iter().all(|h| h.pos.distance(w.f.pos) > 12.6), "{name}: somebody walks through a house at {}", w.f.pos);
            }
        }
        assert!(g.land.as_ref().unwrap().pos.distance(start) < 3.0, "{name}: the pilot was carried away");
        assert!(driven > 3000.0, "{name}: the traffic stands still, {driven} m");
    }
}

#[test]
fn cars_wait_for_the_pilot_and_for_red() {
    // In the middle of the street: whoever comes must stop
    let mut g = town("Earth", "London", 4);
    let (mut honks, mut reds, mut ran) = (0, 0, 0);
    let lane = { let c = &g.land.as_ref().unwrap().city.as_ref().unwrap(); c.cars[0].pos };
    g.land.as_mut().unwrap().pos = lane;
    g.land.as_mut().unwrap().populate(Faction::Human);
    for _ in 0..(120.0 / DT) as usize {
        let before: Vec<(Vec2, Way, f32, f32)> = g.land.as_ref().unwrap().city.as_ref().unwrap().cars.iter().map(|c| (c.pos, c.way, c.s, c.dir)).collect();
        g.update(&Input::default(), DT);
        let l = g.land.as_ref().unwrap();
        let c = l.city.as_ref().unwrap();
        for (k, old) in c.cars.iter().zip(&before) {
            if k.horn < DT { honks += 1 }
            // Whoever stands well before the line at red has not passed it a moment later
            let Some(n) = c.net.next(old.1, old.2, old.3) else { continue };
            let (light, since) = c.net.light(old.1, &n, c.time);
            if light == Light::Stop && since > 0.5 && n.metres > 9.0 + CARS[k.look].1 {
                reds += 1;
                if k.way == old.1 && k.pos.distance(old.0) < 2.0 && c.net.next(k.way, k.s, k.dir).is_some_and(|m| m.metres > n.metres + 5.0) { ran += 1 }
            }
        }
    }
    assert!(honks > 0, "nobody uses the horn");
    assert!(reds > 200 && ran == 0, "{ran} of {reds} at red");
}

#[test]
fn the_street_can_be_crossed() {
    // Straight across, again and again, without looking at the lights
    let (mut quick, mut all) = (0, 0);
    for pilot in 1..7u64 {
        let mut g = town("Earth", ["Tokyo", "London", "Jakarta"][pilot as usize % 3], pilot);
        for turn in 0..4 {
            let l = g.land.as_mut().unwrap();
            let c = l.city.as_ref().unwrap();
            let Some(k) = c.cars.iter().filter(|k| c.net.next(k.way, k.s, 1.0).is_some_and(|n| n.metres > 16.0) && c.net.next(k.way, k.s, -1.0).is_some_and(|n| n.metres > 16.0)).nth(turn) else { continue };
            let (mid, u) = (c.net.place(k.way, k.s, 0.0), c.net.heading(k.way, k.s).0.perp());
            l.pos = mid - u * 5.4;
            let mut i = Input::default();
            (i.steering, i.push, i.ctrl.aim) = (true, 1.0, Some(u.to_angle()));
            all += 1;
            for _ in 0..(25.0 / DT) as usize {
                g.update(&i, DT);
                if (g.land.as_ref().unwrap().pos - mid).dot(u) > 4.0 { quick += 1; break }
            }
        }
    }
    assert!(all > 12 && quick * 10 >= all * 9, "only {quick} of {all} crossings within 25 s");
}

#[test]
fn people_in_towns_talk_and_give_addresses() {
    let mut known = 0;
    for pilot in 1..9u64 {
        let mut g = town("Earth", "Tokyo", pilot);
        g.book.hush();
        for _ in 0..30 { g.update(&Input::default(), DT) }
        let l = g.land.as_mut().unwrap();
        let c = l.city.as_mut().unwrap();
        let who = c.walkers.iter().position(|w| !w.cart).unwrap();
        l.pos = c.walkers[who].f.pos + vec2(1.1, 0.0);
        assert!(c.neighbour(l.pos).is_some());
        c.address(who);
        let seed = c.walkers[who].f.seed;
        for a in [Ask::About, Ask::Address] {
            c.ask(a);
            assert!(!c.social.meeting.as_ref().unwrap().words.is_empty(), "{a:?} without an answer");
        }
        for _ in 0..3 { g.update(&Input::default(), DT) }
        let f = g.book.find(seed).expect("met, but not remembered");
        known += usize::from(f.known);
        // Some always have one more thing to say
        for _ in 0..5 { g.land.as_mut().unwrap().city.as_mut().unwrap().ask(Ask::Bye) }
        assert!(g.land.as_ref().unwrap().city.as_ref().unwrap().social.meeting.is_none());
    }
    assert!(known > 0, "nobody gives their address");
}

#[test]
fn blocked_people_complain() {
    // The pilot stands on the pavement for a while, where people want to pass
    let mut g = town("Earth", "Tokyo", 6);
    g.book.hush();
    for turn in 0..12 {
        for _ in 0..15 { g.update(&Input::default(), DT) }
        let l = g.land.as_mut().unwrap();
        let c = l.city.as_mut().unwrap();
        let Some(w) = c.walkers.iter().filter(|w| w.f.moving && !w.cart).nth(turn) else { continue };
        l.pos = w.f.pos + Vec2::from_angle(w.f.face) * 1.2;
        let seed = w.f.seed;
        for _ in 0..(12.0 / DT) as usize {
            // The pilot steps in front of them again and again
            let l = g.land.as_mut().unwrap();
            if let Some(w) = l.city.as_ref().unwrap().walkers.iter().find(|w| w.f.seed == seed) { l.pos = w.f.pos + Vec2::from_angle(w.f.face) * 0.75 }
            g.update(&Input::default(), DT);
        }
    }
    assert!(g.book.friends.iter().any(|f| f.bond < 0), "nobody minds");
}

/// Every floor of many houses: rooms, doors, machines, and a way to all of them.
fn floors(kinds: &[House]) {
    for &kind in kinds {
        for id in 0..26u64 {
            let (id, f) = (id * 0x9E37 + 5, Faction::ALL[id as usize % 3]);
            let most = kind.floors(id);
            assert!((1..=9).contains(&most));
            for floor in 0..most.min(3) {
                let d = Deck::house(id, kind, floor, f);
                assert_eq!(d.connected(), Ok(()), "{kind:?} {id} floor {floor} {f:?}");
                assert!(d.zones.len() >= 4 && d.zones.iter().all(|z| !d.title(z.room).is_empty()));
                assert!(d.free(d.pos), "{kind:?} {id}: the pilot stands in something");
                assert!(d.desks.iter().any(|k| k.what == Use::Lift) == (most > 1), "{kind:?} {id}: {most} floors");
                let hall = match kind { House::Factory if floor == 0 => Some(Room::Factory), House::Factory | House::Works => Some(Room::Assembly), House::Refinery => Some(Room::Refinery), House::Farm => Some(Room::Farm), _ => None };
                if let Some(room) = hall {
                    let zone = d.zones.iter().position(|z| z.room == room).unwrap_or_else(|| panic!("{kind:?} {id} without {room:?}"));
                    let there = d.props.iter().filter(|p| d.zone(p.pos) == Some(zone)).count();
                    assert!(there > 5, "{kind:?} {id}: only {there} machines");
                }
                assert_ne!(d.title(Room::Office), "Harbourmaster");
            }
        }
    }
}
#[test]
fn every_floor_of_the_homes() { floors(&House::ALL[..4]) }
#[test]
fn every_floor_of_the_industry() { floors(&House::ALL[4..8]) }
#[test]
fn every_floor_of_the_rest() { floors(&House::ALL[8..]) }

#[test]
fn one_can_enter_a_house_and_leave_it() {
    let mut g = town("Earth", "London", 7);
    let before = g.land.as_ref().unwrap().pos;
    assert!(g.land.as_ref().unwrap().doorstep().is_some(), "no door here");
    g.enter();
    let d = g.deck.as_ref().expect("inside");
    let (id, kind) = match d.site { orbix::deck::Site::House { id, kind, .. } => (id, kind), s => panic!("{s:?}") };
    for _ in 0..30 { g.update(&Input::default(), DT) }
    for n in 1..=kind.floors(id) {
        if kind.floors(id) < 2 { break }
        g.lift();
        let orbix::deck::Site::House { floor, .. } = g.deck.as_ref().unwrap().site else { panic!() };
        assert_eq!(floor, n % kind.floors(id));
        assert!(g.deck.as_ref().unwrap().free(g.deck.as_ref().unwrap().pos));
    }
    g.go_out();
    assert!(g.deck.is_none() && matches!(g.mode, Mode::Surface(_)));
    assert!(g.land.as_ref().unwrap().pos.distance(before) < 4.0);
}

#[test]
fn the_town_makes_room_for_a_guest() {
    // Pushed out of every car and every person, wherever the pilot stands
    let g = town("Earth", "Tokyo", 8);
    let c = g.land.as_ref().unwrap().city.as_ref().unwrap();
    for k in &c.cars {
        let p = k.pos + vec2(0.3, 0.2);
        let q = p + c.push(p, 0.4);
        let d = q - k.pos;
        let u = Vec2::from_angle(k.face);
        assert!(d.dot(u).abs() > CARS[k.look].1 || d.dot(u.perp()).abs() > CARS[k.look].2, "still inside a car");
    }
}

/// What a frame in a town costs on the processor: `cargo test --release --test life -- --ignored --nocapture`.
#[test]
#[ignore]
fn time_a_town() {
    for name in ["Tokyo", "London", "Jakarta"] {
        let t = std::time::Instant::now();
        let mut g = town("Earth", name, 3);
        let start = t.elapsed();
        let mut worst = 0.0f32;
        let t = std::time::Instant::now();
        for n in 0..3600 {
            let mut i = Input::default();
            (i.steering, i.push, i.ctrl.aim) = (true, 1.0, Some(n as f32 * 0.002));
            let k = std::time::Instant::now();
            g.update(&i, 1.0 / 60.0);
            worst = worst.max(k.elapsed().as_secs_f32());
        }
        println!("{name}: start {start:?}, mean {:.2} ms, worst {:.2} ms", t.elapsed().as_secs_f32() / 3.6, worst * 1000.0);
    }
}

#[test]
fn walkers_in_towns_get_on() {
    for (world, name, pilot) in [("Earth", "London", 7u64), ("Earth", "Tokyo", 6), ("Earth", "Jakarta", 3)] {
        let mut g = town(world, name, pilot);
        let (mut steps, mut inside, mut knots, mut most) = (0, 0, 0, 0);
        let mut still: std::collections::HashMap<u64, (u32, Vec2)> = Default::default();
        for n in 0..(240.0 / DT) as usize {
            g.update(&Input::default(), DT);
            if n % 15 != 0 { continue }
            let c = g.land.as_ref().unwrap().city.as_ref().unwrap();
            for (i, w) in c.walkers.iter().enumerate().filter(|w| !w.1.cart) {
                steps += 1;
                let near = |far: f32| c.walkers.iter().enumerate().filter(|(j, o)| *j != i && !o.cart && o.f.pos.distance(w.f.pos) < far).count();
                if near(0.4) > 0 { inside += 1 }
                let k = near(1.3);
                most = most.max(k);
                if k >= 5 { knots += 1 }
                let s = still.entry(w.f.seed).or_insert((0, w.f.pos));
                if w.f.moving && w.f.pos.distance(s.1) < 0.8 { s.0 += 1 } else { *s = (0, w.f.pos) }
                assert!(s.0 < 20, "{name}: somebody walks on the spot at {}", w.f.pos);
            }
        }
        println!("{name}: {steps} steps, inside {inside}, knots {knots}, most {most}");
        assert!(inside * 500 < steps && knots * 500 < steps, "{name}: people in each other");
    }
}
