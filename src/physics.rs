//! The laws of nature, as pure formulas in metres, seconds and real masses.

use crate::galaxy::{Body, Kind, World, HORIZON};
use macroquad::math::DVec2;
use std::f64::consts::TAU;

/// Speed at which a fusion engine throws out its exhaust, metres per second.
pub const EXHAUST: f64 = 3.0e6;
/// One Earth gravity.
pub const G: f64 = 9.81;
/// Tidal pull that a hull withstands, m/s² between nose and tail.
pub const TIDE_LIMIT: f64 = 500.0;

/// Pull of one body at `at` (relative to its centre). Inside a body only the mass below counts.
pub fn pull(gm: f64, radius: f64, at: DVec2) -> DVec2 {
    let r = at.length().max(1.0);
    -at * gm / r.max(radius).powi(3)
}

/// Tsiolkovsky: speed that `fuel` tonnes can still give to a ship of `mass` tonnes (fuel included), metres per second.
pub fn delta_v(mass: f64, fuel: f64) -> f64 {
    EXHAUST * (mass / (mass - fuel).max(0.1)).ln()
}

/// Density of the air at height `h` above the surface, compared with the ground.
pub fn air(b: &Body, h: f64) -> f64 {
    let (Kind::Planet(w) | Kind::Moon(w)) = b.kind else { return 0.0 };
    let ground = match w {
        World::Ocean | World::Terra | World::Lava => 1.0,
        World::Gas | World::HotJupiter | World::MiniNeptune => 1.6,
        World::Desert => if b.look == "mars" { 0.05 } else if b.look == "venus" { 3.0 } else { 0.7 },
        World::Rock | World::Ice => 0.0,
    };
    // Small worlds cannot hold on to their air. Titan can, because it is cold.
    if ground == 0.0 || b.look == "io" || matches!(b.kind, Kind::Moon(_)) && b.look != "titan" {
        return 0.0;
    }
    // Height over which the air gets 2.7 times thinner. It stays with the ground pressure for roughly ten of them.
    let thick = if is_gas(b) { b.radius * 0.0006 } else if b.look == "titan" { 21_000.0 } else if b.look == "mars" { 11_100.0 } else if b.look == "venus" { 15_900.0 } else { 8_500.0 };
    if h > thick * 18.0 { 0.0 } else { ground * (-h.max(0.0) / thick).exp() }
}

/// Giant planets have no ground to stand on.
pub fn is_gas(b: &Body) -> bool {
    matches!(b.kind, Kind::Planet(World::Gas | World::HotJupiter | World::MiniNeptune))
}

/// Difference in pull between the nose and the tail of a ship of this length, m/s². It falls with the cube of the
/// distance: Sagittarius A* lets a ship in whole, a small black hole does not.
pub fn tide(b: &Body, r: f64, length: f64) -> f64 {
    2.0 * b.gm * length / r.max(b.radius).powi(3)
}

/// How fast a clock on board runs compared with one far away (Schwarzschild).
pub fn clock_rate(b: &Body, r: f64) -> f64 {
    let Kind::Star(c) = b.kind else { return 1.0 };
    if !c.is_compact() { 1.0 } else { (1.0 - HORIZON * b.mass / r).max(0.0).sqrt() }
}

/// Angle of the Einstein ring: how far a mass bends the light of the stars behind it, radians.
pub fn einstein(b: &Body, r: f64) -> f64 {
    (2.0 * HORIZON * b.mass / r.max(1.0)).sqrt().min(1.2)
}

/// How many times longer the ship is drawn: spaghettification.
pub fn stretch(tide: f64) -> f32 {
    1.0 + 0.20 * (1.0 + (tide / TIDE_LIMIT).powi(2)).ln().min(12.0) as f32
}

/// Direction of the beam of a pulsar at time `t`. The real ones turn too fast to be seen.
pub fn beam(b: &Body, t: f64) -> f64 {
    (t * 0.8 + (b.seed & 255) as f64) % TAU
}

/// The free path around one body.
#[derive(Clone, Copy, Debug)]
pub struct Orbit {
    /// Lowest and highest distance from the centre; the highest is infinite on an escape path.
    pub low: f64,
    pub high: f64,
    pub shape: f64,
    /// Direction of the lowest point.
    pub toward: f64,
    pub period: f64,
    /// Half of the width of the ellipse at the centre, `a(1 - e²)`.
    pub param: f64,
}

/// Path of a coasting ship from its place and velocity relative to a body.
pub fn orbit(gm: f64, at: DVec2, vel: DVec2) -> Orbit {
    let r = at.length().max(1.0);
    let energy = vel.length_squared() * 0.5 - gm / r;
    let spin = at.perp_dot(vel);
    let e = (at * (vel.length_squared() - gm / r) - vel * at.dot(vel)) / gm;
    let (shape, param) = (e.length(), spin * spin / gm);
    let a = -gm / (2.0 * energy);
    let closed = energy < 0.0;
    Orbit { low: param / (1.0 + shape), high: if closed { a * (1.0 + shape) } else { f64::INFINITY }, shape, toward: e.y.atan2(e.x), period: if closed { TAU * (a.powi(3) / gm).sqrt() } else { f64::INFINITY }, param }
}
