//! Draws the plans of many stations and ships as pictures for the eye: `cargo test --release --test plans -- --ignored`.
//! They land in `target/plans`.

use orbix::deck::{outline, Deck, Room, Site};
use orbix::galaxy::Port;
use orbix::kinds::{Faction, Hull};
use orbix::people::{Crew, Person, Role};
use orbix::shape::Shape;
use std::fmt::Write;

fn picture(d: &Deck, name: &str, near: bool) {
    let b = if near { d.part(0, d.pos) } else { d.bounds };
    let m = b.w.max(b.h) * 0.03;
    let mut s = format!("<svg xmlns='http://www.w3.org/2000/svg' width='900' height='{:.0}' viewBox='{} {} {} {}'><rect x='-9999' y='-9999' width='19999' height='19999' fill='#0a1018'/>", 900.0 * (b.h + 2.0 * m) / (b.w + 2.0 * m), b.x - m, b.y - m, b.w + 2.0 * m, b.h + 2.0 * m);
    if let Site::Own(h, f) = d.site {
        let long = d.long * 1.04;
        let side = |k: f32| (0..=126).map(|i| i as f32 / 126.0).filter_map(|i| outline(h, f, i).map(|(a, b)| format!("{:.2},{:.2} ", (0.5 - i) * long, if k < 0.0 { -a } else { b } * long * 0.5))).collect::<Vec<_>>();
        let mut p = side(-1.0);
        p.extend(side(1.0).into_iter().rev());
        let _ = write!(s, "<polygon points='{}' fill='#1b2836'/>", p.concat());
    }
    for f in &d.slabs {
        let mut p = String::new();
        let n = match f.shape { Shape::Quad(_) => 1, _ => 96 };
        for i in 0..=n { let q = f.shape.point(i as f32 / n as f32, 0.0); let _ = write!(p, "{:.2},{:.2} ", q.x, q.y); }
        for i in (0..=n).rev() { let q = f.shape.point(i as f32 / n as f32, 1.0); let _ = write!(p, "{:.2},{:.2} ", q.x, q.y); }
        let c = match d.zones[f.zone].room { Room::Hall => "#5b7890", Room::Line => "#c08840", Room::Plaza => "#7a8a60", Room::Hangar => "#50607a", Room::Garden | Room::Farm => "#3f7a4a", Room::Homes | Room::Quarters => "#8a6048", _ => "#36506a" };
        let _ = write!(s, "<polygon points='{p}' fill='{c}' fill-opacity='.8'/>");
    }
    for e in &d.edges {
        let _ = write!(s, "<path d='M{:.2} {:.2}L{:.2} {:.2}' stroke='{}' stroke-width='{}'/>", e.a.x, e.a.y, e.b.x, e.b.y, if e.glass { "#6cf" } else { "#dde" }, b.w.max(b.h) * 0.0016);
    }
    if near || b.w < 400.0 {
        for p in &d.props {
            let c = p.block().corners().map(|c| format!("{:.2},{:.2} ", c.x, c.y)).concat();
            let _ = write!(s, "<polygon points='{c}' fill='#e8b060'/>");
        }
        for p in &d.seats { let _ = write!(s, "<circle cx='{}' cy='{}' r='.22' fill='#fff'/>", p.pos.x, p.pos.y); }
        for p in &d.folk { let _ = write!(s, "<circle cx='{}' cy='{}' r='.4' fill='#4ff'/>", p.pos.x, p.pos.y); }
        for p in &d.desks { let _ = write!(s, "<circle cx='{}' cy='{}' r='.6' fill='#f44'/>", p.spot.x, p.spot.y); }
        for z in &d.zones { let _ = write!(s, "<text x='{}' y='{}' font-size='{}' fill='#fff' text-anchor='middle'>{}</text>", z.area.center().x, z.area.center().y, b.w.max(b.h) * 0.013, z.room.name()); }
    }
    s += "</svg>";
    std::fs::create_dir_all("target/plans").unwrap();
    std::fs::write(format!("target/plans/{name}.svg"), s).unwrap();
}

#[test]
#[ignore]
fn draw_the_stations() {
    let ports = [Port::Ring, Port::Cylinder, Port::Outpost, Port::Refinery, Port::Capital, Port::Titan, Port::Ground];
    for (n, port) in ports.into_iter().enumerate() {
        for seed in 0..4u64 {
            let f = Faction::ALL[(seed as usize + n) % 3];
            let hull = if seed == 3 { Hull::Cruiser } else { Hull::Sloop };
            let t = std::time::Instant::now();
            let d = Deck::station(Site::Station { system: 0, body: seed as usize, hull }, seed * 977 + n as u64 * 31, f, port, Person::new(1, f, Role::Harbourmaster), (hull, Faction::Human), 20);
            println!("{port:?} {seed} {f:?} {:?}: {:?}, slabs {}, edges {}, props {}, seats {}, nodes {}, folk {}, {:?}", orbix::plan::form(port, f, seed * 977 + n as u64 * 31), t.elapsed(), d.slabs.len(), d.edges.len(), d.props.len(), d.seats.len(), d.paths_len(), d.folk.len(), d.connected());
            picture(&d, &format!("s{n}{seed}_near"), true);
            picture(&d, &format!("s{n}{seed}_far"), false);
        }
    }
}

#[test]
#[ignore]
fn draw_the_ships() {
    for h in Hull::ALL {
        for f in Faction::ALL {
            let t = std::time::Instant::now();
            let d = Deck::own(h, f, &Crew::new(5, f, h));
            println!("{h:?} {f:?}: {:?}, props {}, nodes {}, {:?}", t.elapsed(), d.props.len(), d.paths_len(), d.connected());
            picture(&d, &format!("o{}{}", h as usize, f as usize), false);
        }
    }
}

/// One station of the tests, for a closer look: `ONE=2,9,1` stands for port, seed and class of the ship.
#[test]
#[ignore]
fn draw_one_station() {
    let ports = [Port::Ring, Port::Cylinder, Port::Outpost, Port::Refinery, Port::Capital, Port::Titan, Port::Ground];
    let v: Vec<u64> = std::env::var("ONE").unwrap_or("2,9,1".into()).split(',').filter_map(|n| n.parse().ok()).collect();
    let (port, seed, hull) = (ports[v[0] as usize], v[1], Hull::ALL[v[2] as usize]);
    let f = Faction::ALL[seed as usize % 3];
    let d = Deck::station(Site::Station { system: 0, body: seed as usize, hull }, seed * 977, f, port, Person::new(seed, f, Role::Harbourmaster), (hull, Faction::ALL[(seed as usize + 1) % 3]), 20);
    println!("{:?}", d.connected());
    // Parts of the net of ways that nothing connects with the rest
    let (mut seen, mut parts) = (vec![0; d.nodes.len()], 0);
    for i in 0..seen.len() {
        if seen[i] == 0 {
            parts += 1;
            let (mut todo, mut n) = (vec![i], 0);
            while let Some(k) = todo.pop() {
                if seen[k] == 0 {
                    (seen[k], n) = (parts, n + 1);
                    todo.extend(d.nodes[k].links.iter().map(|l| l.0 as usize));
                }
            }
            println!("part of {n} at {} in {:?}", d.nodes[i].pos, d.zone(d.nodes[i].pos).map(|z| d.zones[z].room));
        }
    }
    if parts > 1 && std::env::var("NODES").is_ok() {
        let near: Vec<usize> = (0..seen.len()).filter(|i| d.nodes[*i].pos.length() < 34.0).collect();
        for i in near { println!("{} part {} free {} links {:?}", d.nodes[i].pos, seen[i], d.free(d.nodes[i].pos), d.nodes[i].links.iter().map(|l| d.nodes[l.0 as usize].pos.round()).collect::<Vec<_>>()); }
        for p in d.props.iter().filter(|p| p.pos.length() < 34.0) { println!("{} {}", p.kind, p.pos); }
    }
    picture(&d, "one", true);
}

/// How long the game waits for a station, and what a second of life in it costs.
#[test]
#[ignore]
fn time_the_stations() {
    let (mut worst, mut all, mut n, mut life) = (0.0f32, 0.0, 0, 0.0);
    for port in [Port::Ring, Port::Cylinder, Port::Outpost, Port::Refinery, Port::Capital, Port::Titan, Port::Ground] {
        for seed in 0..12u64 {
            let f = Faction::ALL[seed as usize % 3];
            let hull = Hull::ALL[seed as usize % 10];
            let t = std::time::Instant::now();
            let mut d = Deck::station(Site::Station { system: 0, body: 1, hull }, seed * 977, f, port, Person::new(seed, f, Role::Harbourmaster), (hull, f), 30);
            let s = t.elapsed().as_secs_f32();
            (worst, all, n) = (worst.max(s), all + s, n + 1);
            let t = std::time::Instant::now();
            (0..600).for_each(|_| d.step(macroquad::math::Vec2::ZERO, 1.0 / 60.0));
            life += t.elapsed().as_secs_f32() / 10.0;
        }
    }
    println!("mean {:.0} ms, worst {:.0} ms; a second of life {:.1} ms", all / n as f32 * 1000.0, worst * 1000.0, life / n as f32 * 1000.0);
}

/// More stations than the ordinary tests have time for, with every class of ship: `PART=0` to 3.
#[test]
#[ignore]
fn walk_many_stations() {
    let part: u64 = std::env::var("PART").ok().and_then(|p| p.parse().ok()).unwrap_or(0);
    let (mut bad, mut n) = (vec![], 0);
    for port in [Port::Ring, Port::Cylinder, Port::Outpost, Port::Refinery, Port::Capital, Port::Titan, Port::Ground] {
        for seed in (100..220u64).filter(|s| s % 4 == part) {
            let (f, hull) = (Faction::ALL[(seed / 4) as usize % 3], Hull::ALL[(seed / 4) as usize % 10]);
            let d = Deck::station(Site::Station { system: 0, body: seed as usize, hull }, seed * 977, f, port, Person::new(seed, f, Role::Harbourmaster), (hull, Faction::ALL[(seed / 12) as usize % 3]), 5);
            n += 1;
            if let Err(e) = d.connected() { bad.push(format!("{port:?} {seed}: {e}")) }
        }
    }
    println!("{n} stations");
    assert!(bad.is_empty(), "{bad:#?}");
}
