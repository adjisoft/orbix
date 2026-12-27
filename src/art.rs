//! Pictures: unpacks the drawn atlas and planets, and paints the few soft glows that need no artist.
//! Every colour is multiplied by its alpha, so that one material can draw both normal and glowing things.

use crate::atlas::CELLS;
use crate::rng::fbm;
use macroquad::math::{vec2, Rect, Vec2};

pub const ATLAS: usize = 2048;
pub const GLOW: Rect = Rect { x: 0.0, y: 0.0, w: 128.0, h: 128.0 };
pub const STREAK: Rect = Rect { x: 128.0, y: 0.0, w: 128.0, h: 32.0 };
pub const DOT: Rect = Rect { x: 128.0, y: 32.0, w: 64.0, h: 64.0 };
pub const FLAME: Rect = Rect { x: 256.0, y: 0.0, w: 64.0, h: 128.0 };
pub const SMOKE: Rect = Rect { x: 320.0, y: 0.0, w: 128.0, h: 128.0 };
pub const RING: Rect = Rect { x: 448.0, y: 0.0, w: 128.0, h: 128.0 };

/// Radius of a drawn disc within its picture.
pub const DISC: f32 = 0.96;
/// Where the edge of the planet lies in the `air` picture.
pub const AIR: f32 = 0.80;
/// Where the edge of the star lies in the `corona` picture.
pub const CORONA: f32 = 0.40;

pub fn cell(name: &str) -> Rect {
    CELLS.iter().find(|c| c.0 == name).map_or(DOT, |c| Rect::new(c.1 as f32, c.2 as f32, c.3 as f32, c.4 as f32))
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Paints one white cell; `f` gets a point within -1 to 1 and returns the brightness.
fn paint(px: &mut [u8], r: Rect, f: impl Fn(Vec2) -> f32) {
    let (w, h) = (r.w as usize, r.h as usize);
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let v = f(vec2((x as f32 + 0.5) / r.w, (y as f32 + 0.5) / r.h) * 2.0 - 1.0);
            let at = ((r.y as usize + y) * ATLAS + r.x as usize + x) * 4;
            px[at..at + 4].fill((v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
        }
    }
}

fn decode(bytes: &[u8]) -> (usize, Vec<u8>) {
    // The pictures are part of the program, so a failure here is a mistake in the build
    let i = image::load_from_memory(bytes).expect("embedded picture").into_rgba8();
    (i.width() as usize, i.into_raw())
}

/// Halves a picture until it is no wider than `max`.
fn shrink(mut n: usize, mut px: Vec<u8>, max: usize) -> (usize, Vec<u8>) {
    while n > max {
        let half = n / 2;
        let high = px.len() / 4 / n / 2;
        let mut out = vec![0u8; half * high * 4];
        for y in 0..high {
            for x in 0..half {
                for k in 0..4 {
                    let at = |dx: usize, dy: usize| px[((y * 2 + dy) * n + x * 2 + dx) * 4 + k] as u32;
                    out[(y * half + x) * 4 + k] = ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8;
                }
            }
        }
        (n, px) = (half, out);
    }
    (n, px)
}

/// The atlas, at most `max` pixels wide.
pub fn atlas(max: usize) -> (usize, Vec<u8>) {
    let (n, mut px) = decode(include_bytes!("../assets/atlas.png"));
    soak(&mut px);
    paint(&mut px, GLOW, |p| { let k = (1.0 - p.length()).max(0.0); k * k * (0.35 + 0.65 * k * k) });
    paint(&mut px, DOT, |p| smooth(0.92, 0.80, p.length()));
    paint(&mut px, STREAK, |p| (1.0 - p.x.abs()).max(0.0).powf(0.6) * (1.0 - p.y.abs()).max(0.0).powf(1.6));
    paint(&mut px, FLAME, |p| {
        // The nozzle is at the top
        let t = (p.y + 1.0) * 0.5;
        let half = 0.75 * (1.0 - t).powf(0.7);
        ((1.0 - p.x.abs() / half.max(0.001)).max(0.0) * (1.0 - t) * smooth(0.0, 0.06, t)).powf(0.8)
    });
    paint(&mut px, SMOKE, |p| smooth(1.0, 0.1, p.length()) * (fbm(p.x * 3.0 + 5.0, p.y * 3.0 + 5.0, 4, 3) * 1.9 - 0.45));
    paint(&mut px, RING, |p| { let r = p.length(); smooth(0.70, 0.94, r) * smooth(0.99, 0.94, r) });
    shrink(n, px, max)
}

/// Multiplies the colours by their alpha.
fn soak(px: &mut [u8]) {
    for p in px.chunks_exact_mut(4) {
        let a = p[3] as u32;
        for v in &mut p[..3] {
            *v = ((*v as u32 * a + 127) / 255) as u8;
        }
    }
}

/// White icons with plain alpha, 64 pixels each, sixteen in a row.
pub fn icons() -> (usize, Vec<u8>) {
    let (n, mut px) = decode(include_bytes!("../assets/icons.png"));
    // White everywhere, or empty pixels would darken the edges
    px.chunks_exact_mut(4).for_each(|p| p[..3].fill(255));
    (n, px)
}

/// Pictures that glow: they are twice as large as a planet, lie on black and are added as light.
pub fn glows(name: &str) -> bool {
    matches!(name, "hole_stellar" | "hole_super" | "pulsar" | "magnetar" | "quark" | "wr_wind")
}

/// A planet, star or background from `assets/sky`. Discs are cut out along their edge.
pub fn picture(name: &str, max: usize) -> Option<(usize, Vec<u8>)> {
    let (n, mut px) = decode(crate::sky::jpeg(name)?);
    if name.starts_with("port_") {
        soak(&mut px);
        return Some(shrink(n, px, max));
    }
    let (n, mut px) = shrink(n, px, max);
    if !name.starts_with("bg_") && !glows(name) && name != "map" && name != "galaxy" {
        let (mid, r) = (n as f32 * 0.5, n as f32 * 0.5 * DISC);
        for y in 0..n {
            for x in 0..n {
                let a = (r - vec2(x as f32 + 0.5 - mid, y as f32 + 0.5 - mid).length() + 0.5).clamp(0.0, 1.0);
                if a < 1.0 {
                    let at = (y * n + x) * 4;
                    for v in &mut px[at..at + 4] {
                        *v = (*v as f32 * a) as u8;
                    }
                }
            }
        }
    }
    Some((n, px))
}

/// Coasts of the Earth, twice as wide as high: white, with the land in the alpha channel.
pub fn earth() -> (usize, Vec<u8>) {
    decode(include_bytes!("../assets/earth.png"))
}

/// Something that lies on the ground, within the sheet of `things`.
pub fn thing(name: &str) -> Option<Rect> {
    crate::soil::THINGS.iter().find(|c| c.0 == name).map(|c| Rect::new(c.1 as f32, c.2 as f32, c.3 as f32, c.3 as f32))
}
pub fn things(max: usize) -> (usize, Vec<u8>) {
    let (n, mut px) = decode(include_bytes!("../assets/things.png"));
    soak(&mut px);
    shrink(n, px, max)
}
/// A building, within the sheet of `town`.
pub fn home(look: usize) -> Rect {
    let name = format!("house{}", look % crate::soil::HOMES.len() + 1);
    crate::soil::HOMES.iter().find(|c| c.0 == name).map_or(Rect::default(), |c| Rect::new(c.1 as f32, c.2 as f32, c.3 as f32, c.3 as f32))
}
pub fn town(max: usize) -> (usize, Vec<u8>) {
    let (n, mut px) = decode(include_bytes!("../assets/town.png"));
    soak(&mut px);
    shrink(n, px, max)
}
/// A kind of ground, with its height where other pictures keep their transparency.
pub fn soil(name: &str, max: usize) -> Option<(usize, Vec<u8>)> {
    let (n, px) = decode(crate::soil::picture(&format!("soil_{name}"))?);
    let (n, mut px) = shrink(n, px, max);
    let (m, high) = decode(crate::soil::picture(&format!("height_{name}"))?);
    for y in 0..n {
        for x in 0..n {
            px[(y * n + x) * 4 + 3] = high[(y * m / n * m + x * m / n) * 4];
        }
    }
    Some((n, px))
}
/// Mist, clouds, flakes, water and shore.
pub fn weather(name: &str, max: usize) -> Option<(usize, Vec<u8>)> {
    let (n, mut px) = decode(crate::soil::picture(name)?);
    soak(&mut px);
    Some(shrink(n, px, max))
}

/// Furniture and people inside stations: place within the sheet of `props`, and size in metres.
pub fn prop(name: &str) -> Option<(Rect, Vec2)> {
    crate::decks::PROPS.iter().find(|c| c.0 == name).map(|c| {
        let (w, h) = (c.3 as f32, c.4 as f32);
        (Rect::new(c.1 as f32, c.2 as f32, w, h), vec2(c.5, c.5 * h / w))
    })
}
/// Twice as wide as high.
pub fn props(max: usize) -> (usize, Vec<u8>) {
    let (n, mut px) = decode(include_bytes!("../assets/deck.png"));
    soak(&mut px);
    shrink(n, px, max)
}
/// A whole ship for the hangar, with its nose up.
pub fn hull(name: &str, max: usize) -> Option<(usize, Vec<u8>)> {
    let (n, mut px) = decode(crate::decks::hull(name)?);
    let (m, shape) = decode(crate::decks::hull(&format!("{name}_shape"))?);
    for y in 0..n {
        for x in 0..n {
            // Between the points of the shape, which is half as fine
            let (fx, fy) = ((x as f32 + 0.5) * m as f32 / n as f32 - 0.5, (y as f32 + 0.5) * m as f32 / n as f32 - 0.5);
            let (ix, iy) = (fx.max(0.0) as usize, fy.max(0.0) as usize);
            let (kx, ky) = ((fx - ix as f32).clamp(0.0, 1.0), (fy - iy as f32).clamp(0.0, 1.0));
            let at = |dx: usize, dy: usize| shape[((iy + dy).min(m - 1) * m + (ix + dx).min(m - 1)) * 4] as f32;
            let a = (at(0, 0) * (1.0 - kx) + at(1, 0) * kx) * (1.0 - ky) + (at(0, 1) * (1.0 - kx) + at(1, 1) * kx) * ky;
            // JPEG leaves a little noise around the ship
            let a = ((a - 10.0) * 255.0 / 236.0).clamp(0.0, 255.0) as u8;
            let i = (y * n + x) * 4;
            px[i + 3] = a;
            for v in &mut px[i..i + 3] {
                *v = (*v).min(a);
            }
        }
    }
    Some(shrink(n, px, max))
}
pub fn floor(name: &str, max: usize) -> Option<(usize, Vec<u8>)> {
    let (n, px) = decode(crate::decks::floor(name)?);
    Some(shrink(n, px, max))
}
/// Vehicles, street furniture and machines, in a sheet as large as that of `props`.
pub fn piece(name: &str) -> Option<(Rect, Vec2)> {
    crate::decks::CITY.iter().find(|c| c.0 == name).map(|c| {
        let (w, h) = (c.3 as f32, c.4 as f32);
        (Rect::new(c.1 as f32, c.2 as f32, w, h), vec2(c.5, c.5 * h / w))
    })
}
pub fn city(max: usize) -> (usize, Vec<u8>) {
    let (n, mut px) = decode(include_bytes!("../assets/city.png"));
    soak(&mut px);
    shrink(n, px, max)
}
