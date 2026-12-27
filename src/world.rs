//! Maps of what one walks and drives on: the regions of a world, and the rooms of a station or a ship. Also the armoury.

use crate::arms::{Arm, Armor, Vehicle};
use crate::deck::{Deck, Room, Site};
use crate::galaxy::World;
use crate::game::{Game, Mode, Target};
use crate::hud::{body_color, state};
use crate::land::apart;
use crate::menu::{fit, paint, Go, List};
use crate::regions::Region;
use crate::render::{upload, Render};
use crate::rng::derive;
use crate::ui::*;
use macroquad::prelude::*;

/// The buttons that lead from one kind of map to another.
fn tabs(ui: &mut Ui, g: &Game, right: f32, here: usize) -> Go {
    let mut go = Go::Stay;
    let world = ground_below(g).is_some();
    let list = [("map", "Galaxy", true), ("orrery", "System", true), ("region", "World", world), ("plan", "Rooms", true)];
    for (i, (icon, name, ok)) in list.into_iter().enumerate() {
        let r = Rect::new(right - (4 - i) as f32 * 82.0, 12.0, 78.0, 32.0);
        if ui.icon_button(r, icon, name, i == here, ok) && i != here {
            go = [Go::Galaxy, Go::System(g.here), Go::World(ground_below(g).unwrap_or(0)), Go::Plan][i];
        }
    }
    go
}
/// The world with regions that matters most right now.
pub fn ground_below(g: &Game) -> Option<usize> {
    let bodies = &g.sys.bodies;
    let solid = |i: usize| bodies[i].world().is_some().then_some(i);
    match g.mode {
        Mode::Surface(i) | Mode::Trek(i) => return Some(i),
        Mode::Descent { to, .. } => return Some(to),
        Mode::Docked(p) => {
            if let Some(i) = solid(bodies[p].parent) {
                return Some(i);
            }
        }
        _ => {}
    }
    if let Some(i) = g.landable() {
        return Some(i);
    }
    if let Some(Target::Body(i)) = g.target {
        if let Some(i) = solid(g.harbour_world(i)) {
            return Some(i);
        }
    }
    let me = g.me().pos;
    (0..bodies.len()).filter(|i| solid(*i).is_some()).min_by(|a, b| bodies[*a].pos.distance(me).total_cmp(&bodies[*b].pos.distance(me)))
}

// --- Regions of a world ---

pub struct WorldView { body: usize, chosen: usize, note: String, earth: Option<Texture2D> }

impl WorldView {
    pub fn new(g: &Game, body: usize) -> WorldView {
        let earth = (g.here == 0 && g.sys.bodies[body].name == "Earth").then(|| { let (n, px) = crate::art::earth(); upload(n, &px) });
        let chosen = standing(g, body).unwrap_or(g.landing_region(body));
        WorldView { body, chosen, note: String::new(), earth }
    }
    pub fn choose(mut self, region: usize) -> WorldView {
        self.chosen = region;
        self
    }
    pub fn draw(&mut self, ui: &mut Ui, g: &mut Game, r: &mut Render) -> Go {
        let p = ui.pad;
        let wide = 252.0;
        let b = g.sys.bodies[self.body].clone();
        let all = g.regions_of(self.body);
        self.chosen = self.chosen.min(all.len().saturating_sub(1));
        let known = g.known(self.body);
        ui.fill(Rect::new(0.0, 0.0, ui.w, ui.h), Color::new(0.01, 0.02, 0.04, 0.88));
        r.body(&b, vec2(p + 20.0, 28.0) * ui.s, 19.0 * ui.s);
        let field = ui.w - p - wide - 8.0;
        let room = field - p - 48.0 - 336.0;
        ui.text(&b.name, p + 46.0, 20.0, fit(ui, &b.name, 21.0, room), INK, Align::Left);
        let kind = if g.here == 0 || crate::galaxy::inhabited(&g.galaxy.stars[g.here], &g.sys.bodies, self.body) { "Known world" } else if known { "Surveyed world" } else { "Unknown world" };
        ui.text(kind, p + 46.0, 40.0, 12.0, if known { TEAL } else { AMBER }, Align::Left);
        let mut go = tabs(ui, g, field, 2);
        let Some(region) = all.get(self.chosen).cloned() else {
            ui.text("There is no ground to stand on", field * 0.5, ui.h * 0.5, 16.0, DIM, Align::Center);
            if ui.button(Rect::new(ui.w - p - 84.0, 12.0, 84.0, 32.0), "Close", false, true) || is_key_pressed(KeyCode::Escape) {
                go = Go::Close;
            }
            return go;
        };

        // The map: 360 by 180 degrees
        let w = (field - p).min((ui.h - 62.0 - 58.0) * 2.0);
        let map = Rect::new(p + (field - p - w) * 0.5, 58.0, w, w * 0.5);
        let at = |lat: f32, lon: f32| vec2(map.x + (lon + 180.0) / 360.0 * map.w, map.y + (90.0 - lat) / 180.0 * map.h);
        let tone = body_color(&b);
        ui.fill(map, Color::new(0.02, 0.06, 0.09, 1.0));
        if let Some(t) = &self.earth {
            draw_texture_ex(t, map.x * ui.s, map.y * ui.s, Color::new(0.42, 0.80, 0.78, 1.0), DrawTextureParams { dest_size: Some(vec2(map.w, map.h) * ui.s), source: Some(Rect::new(0.0, 0.0, 1024.0, 512.0)), ..Default::default() });
        } else if known && g.here != 0 {
            relief(ui, map, b.seed, tone, b.world() == Some(World::Terra) || b.world() == Some(World::Ocean));
        } else if known {
            ui.fill(map, fade(tone, 0.10));
        } else {
            // Nothing but noise until the survey is complete
            for i in 0..260u64 {
                let h = derive(b.seed ^ 0x5CA7, i + (get_time() * 6.0) as u64 * 1000);
                let u = |s: u32| (h >> s & 1023) as f32 / 1023.0;
                ui.fill(Rect::new(map.x + u(0) * (map.w - 6.0), map.y + u(10) * (map.h - 2.0), 2.0 + 4.0 * u(20), 1.2), fade(TEAL, 0.10 + 0.14 * u(30)));
            }
        }
        for i in 0..=12 {
            let x = map.x + map.w * i as f32 / 12.0;
            ui.line(vec2(x, map.y), vec2(x, map.y + map.h), if i == 6 { 1.2 } else { 0.7 }, fade(TEAL, if i % 6 == 0 { 0.30 } else { 0.14 }));
        }
        for i in 0..=6 {
            let y = map.y + map.h * i as f32 / 6.0;
            ui.line(vec2(map.x, y), vec2(map.x + map.w, y), if i == 3 { 1.2 } else { 0.7 }, fade(TEAL, if i % 3 == 0 { 0.30 } else { 0.14 }));
        }
        let on = standing(g, self.body);
        let mut taken: Vec<Rect> = vec![];
        let mut order: Vec<usize> = (0..all.len()).collect();
        order.sort_by_key(|i| (*i != self.chosen, all[*i].port.is_none(), *i));
        for i in order {
            let q = &all[i];
            let spot = at(q.lat, q.lon);
            let c = if i == self.chosen { AMBER } else if q.port.is_some() { INK } else { TEAL };
            if q.port.is_some() {
                ui.fill(Rect::new(spot.x - 3.6, spot.y - 3.6, 7.2, 7.2), fade(BACK, 0.9));
                ui.frame(Rect::new(spot.x - 3.6, spot.y - 3.6, 7.2, 7.2), c);
            }
            ui.disc(spot, 2.0, c);
            if i == self.chosen {
                ui.circle(spot, 8.0 + (get_time() as f32 * 3.0).sin(), 1.4, AMBER);
            }
            if on == Some(i) {
                ui.icon("commander", spot + vec2(0.0, -14.0), 13.0, INK);
            }
            let name = if known { q.name.clone() } else { format!("Region {}", i + 1) };
            let tw = ui.width(&name, 10.5);
            // Below, above, right or left of the mark, wherever there is room
            let place = [vec2(-tw * 0.5, 7.0), vec2(-tw * 0.5, -19.0), vec2(8.0, -6.0), vec2(-tw - 8.0, -6.0)].into_iter().map(|o| Rect::new(spot.x + o.x, spot.y + o.y, tw, 12.0)).find(|b| b.x > map.x && b.x + b.w < map.x + map.w && b.y + b.h < map.y + map.h && taken.iter().all(|t| !t.overlaps(b)));
            if let Some(b) = place {
                taken.push(b);
                ui.text(&name, b.x, b.y + 6.0, 10.5, c, Align::Left);
            }
        }
        let tap = ui.taps.iter().copied().find(|t| map.contains(*t));
        if let Some(t) = tap {
            if let Some((i, d)) = all.iter().enumerate().map(|(i, q)| (i, at(q.lat, q.lon).distance(t))).min_by(|a, b| a.1.total_cmp(&b.1)) {
                if d < 34.0 {
                    self.chosen = i;
                    self.note.clear();
                }
            }
        }
        // Vehicle, below the map
        let y = map.y + map.h + 8.0;
        let ride = g.kit.ride;
        let label = format!("{}, {:.0} km/h", ride.name(), ride.speed() * 3.6);
        let many = g.kit.vehicles.len() > 1;
        if ui.icon_button(Rect::new(map.x, y, 190.0, 30.0), ride.key(), &label, false, many) {
            let i = g.kit.vehicles.iter().position(|v| *v == ride).unwrap_or(0);
            g.kit.ride = g.kit.vehicles[(i + 1) % g.kit.vehicles.len()];
            if let Some(l) = g.land.as_mut().filter(|l| l.on_foot && l.gate.is_some()) {
                // Another one waits at the gate
                l.ride = g.kit.ride;
            }
        }
        let hint = if !self.note.is_empty() { self.note.clone() } else if many { "Tap to take another vehicle along".into() } else { "More vehicles are sold in the armoury of a station".into() };
        ui.text(&hint, map.x + 200.0, y + 15.0, fit(ui, &hint, 11.5, map.w - 200.0), if self.note.is_empty() { DIM } else { ALERT }, Align::Left);

        // Details
        let side = Rect::new(ui.w - p - wide, 8.0, wide, ui.h - 16.0);
        ui.fill(side, BACK);
        ui.panel(side);
        let (x, w) = (side.x + 14.0, wide - 28.0);
        let name = if known { region.name.clone() } else { format!("Unexplored region {}", self.chosen + 1) };
        ui.text(&name, x, 28.0, fit(ui, &name, 19.0, w), AMBER, Align::Left);
        let deg = |v: f32, a: &str, b: &str| format!("{:.1}° {}", v.abs(), if v >= 0.0 { a } else { b });
        ui.text(&format!("{}, {}   {}", deg(region.lat, "N", "S"), deg(region.lon, "E", "W"), region.ground.name()), x, 46.0, 11.5, DIM, Align::Left);
        let mut y = 66.0;
        if known {
            y = ui.wrap(&region.about, x, y, w, 12.5, INK) + 4.0;
            if region.people > 0.0 {
                let n = if region.people >= 1.0e6 { format!("{:.1} million", region.people / 1.0e6) } else { thousands(region.people as i64) };
                ui.text("People and AI", x, y, 12.0, DIM, Align::Left);
                ui.text(&n, x + w, y, 12.0, INK, Align::Right);
                y += 16.0;
            }
            if let Some((port, trade)) = &region.port {
                ui.text(port, x, y, fit(ui, port, 12.0, w * 0.62), TEAL, Align::Left);
                ui.text(trade.name(), x + w, y, 12.0, INK, Align::Right);
                y += 16.0;
            }
        } else {
            y = ui.wrap("Nobody has looked at this ground from close by. Stay in a low orbit until the survey is complete, or go down and see.", x, y, w, 12.5, INK) + 4.0;
        }
        let found = g.life.fields.get(&(g.here, self.body, self.chosen)).copied().unwrap_or_default();
        y += 2.0;
        ui.text("What can be found", x, y, 12.0, TEAL, Align::Left);
        ui.text("found", x + w, y, 10.0, DIM, Align::Right);
        for (i, (icon, n)) in [("bio_samples", "Life"), ("minerals", "Minerals"), ("metals", "Metals")].into_iter().enumerate() {
            y += 17.0;
            ui.icon(icon, vec2(x + 7.0, y), 13.0, INK);
            ui.text(n, x + 18.0, y, 12.0, DIM, Align::Left);
            if known {
                ui.bar(Rect::new(x + 80.0, y - 2.5, w - 114.0, 5.0), region.rich[i], [Color::new(0.45, 0.9, 0.5, 1.0), TEAL, AMBER][i]);
            } else {
                ui.text("unknown", x + 80.0, y, 11.0, fade(DIM, 0.7), Align::Left);
            }
            ui.text(&found[i].to_string(), x + w, y, 12.0, if found[i] > 0 { INK } else { DIM }, Align::Right);
        }
        y += 18.0;
        let sum: u32 = found.iter().map(|n| *n as u32).sum();
        let t = if sum >= 5 { "Ground survey complete".to_string() } else { format!("Ground survey: {sum} of 5 finds") };
        ui.text(&t, x, y, 11.5, if sum >= 5 { TEAL } else { DIM }, Align::Left);

        // What to do with it
        let go_here = Rect::new(x, ui.h - 58.0, w - 74.0, 38.0);
        let here = g.landable() == Some(self.body);
        if let Some(on) = on {
            if on == self.chosen {
                ui.button(go_here, "You are here", false, false);
            } else {
                let km = apart(&all[on], &all[self.chosen], b.radius);
                let t = format!("{} km, {:.0} s by {}. The ship follows on its own", thousands(km as i64), g.trek_time(km), ride.name().to_lowercase());
                ui.wrap(&t, x, ui.h - 90.0, w, 11.5, DIM);
                if ui.icon_button(go_here, ride.key(), "Drive there", true, true) {
                    match g.set_off(self.chosen) {
                        Ok(()) => go = Go::Close,
                        Err(e) => self.note = e.into(),
                    }
                }
            }
        } else if here && g.mode == Mode::Normal {
            if ui.icon_button(go_here, "land", "Land here", true, true) {
                g.land_at(self.body, self.chosen);
                go = Go::Close;
            }
        } else if g.mode == Mode::Normal {
            if ui.icon_button(go_here, "cruise", "Travel there", true, true) {
                g.land_at(self.body, self.chosen);
                go = Go::Close;
            }
        } else if ui.icon_button(go_here, "target", "Set course", true, !matches!(g.mode, Mode::Surface(_) | Mode::Trek(_))) {
            g.site = Some((self.body, self.chosen));
            g.target = Some(Target::Body(self.body));
            (g.route, g.course) = (None, None);
            g.path.clear();
            go = Go::Close;
        }
        if ui.button(Rect::new(x + w - 68.0, ui.h - 58.0, 68.0, 38.0), "Close", false, true) || is_key_pressed(KeyCode::Escape) {
            go = Go::Close;
        }
        go
    }
}

/// The region of this world where the pilot stands.
fn standing(g: &Game, body: usize) -> Option<usize> {
    match g.mode {
        Mode::Surface(i) if i == body => g.land.as_ref().map(|l| l.region),
        Mode::Docked(p) if g.sys.bodies[p].is_ground() && g.sys.bodies[p].parent == body => Some(g.sys.bodies[p].region),
        _ => None,
    }
}

/// High and low ground of a made-up world as the radar sees it, the same every time.
fn relief(ui: &Ui, map: Rect, seed: u64, tone: Color, sea: bool) {
    let u = |i: u64| (derive(seed, 900 + i) & 1023) as f32 / 1023.0 * std::f32::consts::TAU;
    let p: Vec<f32> = (0..8).map(u).collect();
    let (nx, ny) = (64, 32);
    let (w, h) = (map.w / nx as f32, map.h / ny as f32);
    for y in 0..ny {
        let lat = (y as f32 + 0.5) / ny as f32 * std::f32::consts::PI;
        for x in 0..nx {
            let lon = (x as f32 + 0.5) / nx as f32 * std::f32::consts::TAU;
            let k = lat.sin();
            let v = (lon * 2.0 + p[0] + 1.6 * (lat * 3.0 + p[1]).sin()).sin() * k + 0.8 * (lon * 3.0 + p[2] + 1.3 * (lat * 5.0 + p[3]).sin()).sin() * k + 0.5 * (lon * 7.0 + p[4]).sin() * (lat * 8.0 + p[5]).sin() + 0.4 * (lon * 11.0 + p[6] + (lat * 9.0 + p[7]).sin()).sin() * k;
            let a = if sea { if v > 0.25 { 0.30 + 0.10 * v } else { 0.05 } } else { 0.14 + 0.07 * v };
            ui.fill(Rect::new(map.x + x as f32 * w, map.y + y as f32 * h, w + 0.3, h + 0.3), fade(tone, a.clamp(0.03, 0.5)));
        }
    }
}

// --- Rooms ---

/// The plan of the station or ship around the pilot, or of the own ship during a flight.
#[derive(Default)]
pub struct PlanView { chosen: usize, whole: bool, list: List, ship: Option<Box<Deck>> }

impl PlanView {
    pub fn new(g: &Game) -> PlanView {
        let chosen = g.deck.as_ref().and_then(|d| d.zone(d.pos)).unwrap_or(2);
        PlanView { chosen, whole: false, list: List::default(), ship: g.deck.is_none().then(|| Box::new(g.own_deck())) }
    }
    /// With the whole station in view.
    pub fn all(self) -> PlanView {
        PlanView { whole: true, ..self }
    }
    pub fn draw(&mut self, ui: &mut Ui, g: &mut Game) -> Go {
        let p = ui.pad;
        ui.fill(Rect::new(0.0, 0.0, ui.w, ui.h), Color::new(0.01, 0.02, 0.04, 0.90));
        let wide = 236.0;
        let field = ui.w - p - wide - 8.0;
        let mut go = tabs(ui, g, field, 3);
        let aboard = g.deck.is_some();
        let Some(d) = g.deck.as_deref().or(self.ship.as_deref()) else { return Go::Close };
        let own = matches!(d.site, Site::Own(..));
        let name = match g.dock_station().filter(|_| !own) { Some(b) => b.name.clone(), None => format!("Your {}", g.me().class().name().to_lowercase()) };
        ui.text(&name, p, 20.0, fit(ui, &name, 21.0, field - p - 340.0), INK, Align::Left);
        let size = if own { let b = outline_beam(d) / crate::plan::larger(g.me().class()); format!("{} rooms, hull {:.0} by {:.0} m", d.zones.len(), g.me().class().length(), b) } else { format!("{} rooms, {} by {}", d.zones.len(), distance(d.bounds.w as f64), distance(d.bounds.h as f64)) };
        ui.text(&size, p, 41.0, 12.0, DIM, Align::Left);

        let area = Rect::new(p, 60.0, field - p, ui.h - 76.0);
        ui.fill(area, Color::new(0.02, 0.05, 0.08, 1.0));
        let zone = &d.zones[self.chosen.min(d.zones.len() - 1)];
        // Everything in its true size, or the rooms around the chosen one
        let hull = Rect::new(-d.long * 0.52, -outline_beam(d) * 0.52, d.long * 1.04, outline_beam(d) * 1.04);
        let all = if own { hull } else { d.bounds };
        let small = own && d.long < 330.0;
        let whole = self.whole || small;
        let view = if whole { all } else { d.part(zone.part, zone.hub) };
        let k = ((area.w - 24.0) / view.w).min((area.h - 24.0) / view.h);
        let mid = area.center();
        let at = |p: Vec2| mid + (p - view.center()) * k;
        let tone = paint(d.faction.color());
        let shown = |z: &crate::deck::Zone| whole || own || z.part == zone.part;
        if own {
            outline_of(ui, d, &at, area, fade(tone, 0.10));
        }
        for s in &d.slabs {
            let z = &d.zones[s.zone];
            if !shown(z) || !whole && (z.room == Room::Line || !s.bounds.overlaps(&view)) {
                continue;
            }
            let hurt = own && g.wounds.get(s.zone).is_some_and(|w| w.any());
            let c = if hurt { ALERT } else if s.zone == self.chosen { AMBER } else { tone };
            if s.shape.size().min_element() * k < 1.6 {
                for i in 0..24 {
                    ui.line(at(s.shape.point(i as f32 / 24.0, 0.5)), at(s.shape.point((i + 1) as f32 / 24.0, 0.5)), 1.6, fade(c, 0.55));
                }
            } else {
                crate::hud::floor(ui, &s.shape, &at, fade(c, if s.zone == self.chosen { 0.42 } else if z.room.open() { 0.34 } else { 0.22 }));
            }
        }
        // Icons over the rooms, as far as there is space for them
        let mut taken: Vec<Rect> = vec![];
        let mut order: Vec<usize> = (0..d.zones.len()).filter(|i| shown(&d.zones[*i])).collect();
        order.sort_by_key(|i| (*i != self.chosen, d.zones[*i].room.open(), *i));
        for i in order {
            let z = &d.zones[i];
            let q = at(if z.room.open() { z.hub } else { z.area.center() });
            if !area.contains(q) {
                continue;
            }
            let size = (z.area.w.min(z.area.h) * k * 0.45).clamp(9.0, 22.0);
            let b = Rect::new(q.x - size * 0.5, q.y - size * 0.5, size, size);
            if taken.iter().any(|t| t.overlaps(&b)) {
                continue;
            }
            taken.push(b);
            let label = !z.room.open() && ui.width(z.room.name(), 9.5) < z.area.w * k - 4.0 && z.area.h * k > 34.0;
            ui.icon(z.room.icon(), q - vec2(0.0, if label { 5.0 } else { 0.0 }), size, if i == self.chosen { AMBER } else { INK });
            if label {
                ui.text(z.room.name(), q.x, q.y + size * 0.5 + 4.0, 9.5, INK, Align::Center);
            }
        }
        let tapped = ui.taps.iter().copied().find(|t| area.contains(*t));
        let toggle = Rect::new(area.x + area.w - 112.0, area.y + area.h - 34.0, 106.0, 28.0);
        let mut tap = None;
        if let Some(t) = tapped.filter(|t| small || !toggle.contains(*t)) {
            let p = view.center() + (t - mid) / k;
            // The nearest room counts, because on the plan of a whole station they are tiny
            tap = d.zone(p).or_else(|| (0..d.zones.len()).filter(|i| shown(&d.zones[*i]) && at(d.zones[*i].hub).distance(t) < 26.0).min_by(|a, b| at(d.zones[*a].hub).distance(t).total_cmp(&at(d.zones[*b].hub).distance(t))));
        }
        for f in d.folk.iter().filter(|f| whole || view.contains(f.pos)) {
            ui.disc(at(f.pos), 1.8, if f.crew.is_some() { TEAL } else { fade(DIM, 0.8) });
        }
        for f in &d.fray.fighters {
            ui.disc(at(f.pos), 2.4, ALERT);
        }
        if aboard && area.contains(at(d.pos)) {
            ui.disc(at(d.pos), 3.0, INK);
            ui.circle(at(d.pos), 6.0, 1.2, AMBER);
        }
        // How long the rooms are, in metres
        let unit = [5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0f32].into_iter().find(|m| m * k > 46.0).unwrap_or(5000.0);
        let (x, y) = (area.x + 10.0, area.y + area.h - 12.0);
        ui.line(vec2(x, y), vec2(x + unit * k, y), 1.6, DIM);
        ui.text(&distance(unit as f64), x + unit * k + 6.0, y, 10.5, DIM, Align::Left);
        if !small && ui.button(toggle, if self.whole { "Near" } else if own { "Whole ship" } else { "Whole station" }, false, true) {
            self.whole = !self.whole;
        }

        // The same rooms as a list
        let side = Rect::new(ui.w - p - wide, 8.0, wide, ui.h - 16.0);
        ui.fill(side, BACK);
        ui.panel(side);
        const H: f32 = 27.0;
        let list = Rect::new(side.x + 10.0, 18.0, wide - 20.0, ui.h - 18.0 - 112.0);
        if let Some(q) = self.list.run(ui, list, d.zones.len() as f32 * H) {
            tap = Some((q.y / H) as usize);
        }
        for (i, z) in d.zones.iter().enumerate() {
            let Some((y, a)) = self.list.row(list, i as f32 * H, H) else { continue };
            if i == self.chosen {
                ui.fill(Rect::new(list.x, y, list.w - 6.0, H - 2.0), fade(AMBER, 0.18 * a));
            }
            ui.icon(z.room.icon(), vec2(list.x + 13.0, y + 12.0), 16.0, fade(INK, a));
            ui.text(z.room.name(), list.x + 28.0, y + 12.0, 13.0, fade(INK, a), Align::Left);
            if own {
                let (t, c) = state(g, i);
                ui.text(&t, list.x + list.w - 10.0, y + 12.0, fit(ui, &t, 10.0, 86.0), fade(c, a), Align::Right);
            }
        }
        let zone = d.zones[self.chosen.min(d.zones.len() - 1)].room;
        if let Some(i) = tap.filter(|i| *i < d.zones.len()) {
            self.chosen = i;
        }
        let (x, w) = (side.x + 12.0, wide - 24.0);
        ui.text(zone.name(), x, ui.h - 94.0, 15.0, AMBER, Align::Left);
        let half = (w - 6.0) * 0.5;
        if ui.button(Rect::new(x, ui.h - 80.0, if own { half } else { w }, 28.0), "Walk there", true, aboard) {
            if let Some(d) = &mut g.deck {
                d.walk_to(self.chosen);
            }
            go = Go::Close;
        }
        if own && ui.button(Rect::new(x + half + 6.0, ui.h - 80.0, half, 28.0), "Send crew", false, aboard) {
            if let Some(name) = g.send_crew(self.chosen) {
                g.say(format!("{name} is on the way"));
            }
            go = Go::Close;
        }
        if ui.button(Rect::new(x, ui.h - 46.0, w, 28.0), "Close", false, true) || is_key_pressed(KeyCode::Escape) {
            go = Go::Close;
        }
        go
    }
}

/// Full width of the hull around the rooms.
fn outline_beam(d: &Deck) -> f32 {
    let Site::Own(h, f) = d.site else { return 0.0 };
    (0..=63).filter_map(|i| crate::deck::outline(h, f, i as f32 / 63.0)).map(|(a, b)| (a + b) * d.long * 0.52).fold(0.0, f32::max)
}
fn outline_of(ui: &Ui, d: &Deck, at: &dyn Fn(Vec2) -> Vec2, area: Rect, c: Color) {
    let Site::Own(h, f) = d.site else { return };
    let long = d.long * 1.04;
    let side = |i: i32| crate::deck::outline(h, f, i as f32 / 63.0).map_or((0.0, 0.0), |(a, b)| (a * long * 0.5, b * long * 0.5));
    for i in 0..63 {
        let (x0, x1) = ((0.5 - i as f32 / 63.0) * long, (0.5 - (i + 1) as f32 / 63.0) * long);
        let ((a, b), (e, g)) = (side(i), side(i + 1));
        let keep = |p: Vec2| p.clamp(area.point(), area.point() + area.size());
        let q = [vec2(x0, -a), vec2(x1, -e), vec2(x1, g), vec2(x0, b)].map(|p| keep(at(p)));
        ui.triangle(q[0], q[1], q[2], c);
        ui.triangle(q[0], q[2], q[3], c);
    }
}

// --- Weapons, armour and vehicles ---

/// Three shelves. In a shop everything is for sale; on board one changes between what one owns.
pub fn armoury(ui: &mut Ui, g: &mut Game, a: Rect, shop: bool) {
    let w = (a.w - 16.0) / 3.0;
    let mut note = None;
    for (n, (icon, head)) in [("weapons", "Weapons"), ("mod_armor", "Armour"), ("rover", "Vehicles")].into_iter().enumerate() {
        let x = a.x + n as f32 * (w + 8.0);
        ui.icon(icon, vec2(x + 10.0, a.y + 9.0), 17.0, TEAL);
        ui.text(head, x + 24.0, a.y + 9.0, 14.0, TEAL, Align::Left);
        type Row = (&'static str, &'static str, String, i64, bool, bool, usize);
        let kit = g.kit.clone();
        let rows: Vec<Row> = match n {
            0 => Arm::ALL.iter().enumerate().map(|(i, v)| (v.key(), v.name(), format!("Harm {:.0}, {:.0} m, {:.1} per s", v.harm(), v.reach(), 1.0 / v.pause()), v.price(), kit.arms.contains(v), kit.arm() == *v, i)).collect(),
            1 => Armor::ALL.iter().enumerate().map(|(i, v)| (["commander", "crew", "mod_armor", "robots"][i], v.name(), format!("Stops {:.0}%, speed {:.0}%", v.stops() * 100.0, v.speed() * 100.0), v.price(), kit.armors.contains(v), kit.armor == *v, i)).collect(),
            _ => Vehicle::ALL.iter().enumerate().map(|(i, v)| (v.key(), v.name(), format!("{:.0} km/h, stops {:.0}%{}", v.speed() * 3.6, v.stops() * 100.0, if v.floats() { ", floats" } else if v.gun().is_some() { ", gun" } else { "" }), v.price(), kit.vehicles.contains(v), kit.ride == *v, i)).collect(),
        };
        let h = ((a.h - 24.0) / 5.0).min(56.0);
        for (icon, name, stats, price, owned, used, i) in rows {
            let y = a.y + 22.0 + i as f32 * h;
            ui.fill(Rect::new(x, y, w, h - 4.0), fade(if used { AMBER } else { TEAL }, if used { 0.12 } else { 0.05 }));
            let mid = y + (h - 4.0) * 0.5;
            ui.icon(icon, vec2(x + 19.0, mid), 25.0, if owned { INK } else { fade(DIM, 0.9) });
            let text = w - 38.0 - 76.0;
            ui.text(name, x + 37.0, mid - 9.0, fit(ui, name, 13.5, text), INK, Align::Left);
            ui.text(&stats, x + 37.0, mid + 8.0, fit(ui, &stats, 10.5, text), DIM, Align::Left);
            let (label, ok) = if used { ("In use".to_string(), false) } else if owned { ("Use".into(), true) } else if shop { (format!("{} cr", thousands(price)), price <= g.credits) } else { ("Not owned".into(), false) };
            if ui.button(Rect::new(x + w - 74.0, mid - 14.0, 70.0, 28.0), &label, !owned && ok, ok) {
                let done = match n {
                    0 if owned => { g.kit.hand = g.kit.arms.iter().position(|v| *v == Arm::ALL[i]).unwrap_or(0); Ok(()) }
                    0 => g.buy_arm(Arm::ALL[i]),
                    1 => g.wear(Armor::ALL[i]),
                    _ => g.drive_with(Vehicle::ALL[i]),
                };
                note = Some(match done { Ok(()) => [Arm::ALL.get(i).map(|v| v.about()), Armor::ALL.get(i).map(|v| v.about()), Vehicle::ALL.get(i).map(|v| v.about())][n].unwrap_or("").to_string(), Err(e) => e.to_string() });
            }
        }
    }
    if let Some(t) = note {
        g.say(t);
    }
    if g.message.1 > 0.0 {
        ui.text(&g.message.0, a.x + a.w, a.y + a.h - 8.0, fit(ui, &g.message.0, 12.0, w * 1.9), fade(AMBER, g.message.1.min(1.0)), Align::Right);
    }
}

/// Names of the regions, for tests and tours.
pub fn find(all: &[Region], name: &str) -> usize {
    all.iter().position(|r| r.name == name).unwrap_or(0)
}
