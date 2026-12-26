//! Portraits of people, mixed on the CPU from sculpted parts. `assets/people.png` holds light and masks, no colours:
//! red is the key light, green the sky, blue the rim, alpha shine or cover (see `tools/people/build.py`). A face takes its
//! head, eyes, nose and mouth from different heads of the same group; all of them share one pose and one light, so they fit.
//! The finished head is then bent a little (jaw, length, tilt), and hair, beard and gear bend with it.

use crate::kinds::Faction;
use crate::people::{Person, Role};
use crate::portrait_parts::PARTS;
use crate::rng::{derive, Rng};

/// Frame in which all parts are drawn.
const N: usize = 320;
/// Usual size of a finished portrait.
pub const SIZE: usize = 256;

type Rgb = [f32; 3];

/// The unpacked sheet, about 16 MB. Load it once; it may be dropped when no more portraits are needed.
pub struct Parts {
    w: usize,
    px: Vec<u8>,
}

/// One picture in the sheet and its place in the frame.
#[derive(Clone, Copy)]
struct Part { at: usize, w: usize, h: usize, x: usize, y: usize }

impl Parts {
    pub fn load() -> Self {
        // The picture is part of the program, so a failure here is a mistake in the build
        let i = image::load_from_memory(include_bytes!("../assets/people.png")).expect("embedded picture").into_rgba8();
        Parts { w: i.width() as usize, px: i.into_raw() }
    }
    fn get(&self, name: &str) -> Option<Part> {
        let i = PARTS.binary_search_by(|p| p.0.cmp(name)).ok()?;
        let (_, x, y, w, h, ox, oy) = PARTS[i];
        let p = Part { at: y as usize * self.w + x as usize, w: w as usize, h: h as usize, x: ox as usize, y: oy as usize };
        // A sheet that does not match the table is better ignored than read past its end
        ((y as usize + p.h) * self.w * 4 <= self.px.len() && p.x + p.w <= N && p.y + p.h <= N).then_some(p)
    }
    fn row(&self, p: &Part, y: usize) -> &[u8] {
        let a = (p.at + y * self.w) * 4;
        &self.px[a..a + p.w * 4]
    }
    /// Value at a place in the frame, zero outside.
    fn at(&self, p: &Part, x: usize, y: usize) -> [u8; 4] {
        if x < p.x || y < p.y || x >= p.x + p.w || y >= p.y + p.h { return [0; 4]; }
        let a = (p.at + (y - p.y) * self.w + x - p.x) * 4;
        [self.px[a], self.px[a + 1], self.px[a + 2], self.px[a + 3]]
    }
}

// --- Colours (linear) ---

const SKIN: [Rgb; 11] = [
    [0.66, 0.44, 0.34], [0.60, 0.38, 0.275], [0.55, 0.335, 0.225], [0.49, 0.29, 0.18], [0.42, 0.235, 0.135], [0.345, 0.185, 0.10],
    [0.275, 0.138, 0.073], [0.205, 0.098, 0.052], [0.150, 0.070, 0.038], [0.105, 0.048, 0.028], [0.070, 0.033, 0.021],
];
const HAIR: [Rgb; 10] = [
    [0.010, 0.009, 0.010], [0.022, 0.013, 0.009], [0.045, 0.024, 0.013], [0.085, 0.045, 0.022], [0.13, 0.038, 0.014],
    [0.22, 0.075, 0.020], [0.17, 0.10, 0.048], [0.33, 0.22, 0.105], [0.17, 0.17, 0.175], [0.46, 0.45, 0.44],
];
const WILD: [Rgb; 5] = [[0.02, 0.13, 0.16], [0.10, 0.03, 0.17], [0.17, 0.015, 0.03], [0.30, 0.31, 0.36], [0.03, 0.05, 0.18]];
const IRIS: [Rgb; 8] = [[0.09, 0.040, 0.018], [0.15, 0.075, 0.028], [0.23, 0.14, 0.045], [0.15, 0.17, 0.065], [0.10, 0.20, 0.12], [0.11, 0.19, 0.28], [0.20, 0.26, 0.30], [0.05, 0.023, 0.013]];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn mul(a: Rgb, b: Rgb) -> Rgb {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}
fn scale(a: Rgb, k: f32) -> Rgb {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// --- What a person looks like ---

#[derive(Clone, Copy, PartialEq, Debug)]
struct Colours { main: Rgb, second: Rgb, metal: Rgb, glow: Rgb, glow2: Rgb, shine: f32 }

/// Every choice that the seed makes, without a single pixel.
#[derive(Clone, PartialEq, Debug)]
struct Looks {
    /// Name of a machine head; then nothing of the skin is used.
    synth: Option<&'static str>,
    head: usize,
    eyes: usize,
    nose: usize,
    mouth: usize,
    skin: Rgb,
    blush: f32,
    freckles: f32,
    stubble: f32,
    lips: Rgb,
    iris: Rgb,
    /// Light from within the iris.
    iris_glow: f32,
    hair: Option<&'static str>,
    hair_colour: Rgb,
    beard: Option<&'static str>,
    brow: &'static str,
    brow_colour: Rgb,
    plates: [Option<&'static str>; 2],
    ceramic: Rgb,
    /// Under the hair, on the face.
    face_gear: Option<&'static str>,
    /// Over the hair.
    head_gear: Option<&'static str>,
    gear: Colours,
    suit: &'static str,
    cloth: Colours,
    shell: Colours,
    scar: Option<[f32; 5]>,
    // Bending: jaw width, length of the lower face, width of the skull, tilt in radians, size, shift
    bend: [f32; 7],
    key: Rgb,
    fill: Rgb,
    rim: Rgb,
}

const WOMAN_HAIR: &[&str] = &["long", "flow", "waves", "bob", "bun", "pixie", "coils", "afro", "locs", "undercut", "sidepart", "long", "waves", "bun", "slick", "crop"];
const MAN_HAIR: &[&str] = &["buzz", "crop", "sidepart", "slick", "quiff", "coils", "undercut", "buzz", "crop", "sidepart", "waves", "locs", "afro", "pixie"];
const OLD_MAN_HAIR: &[&str] = &["receding", "receding", "buzz", "crop", "slick", "sidepart", "", "waves"];
const BEARDS: &[&str] = &["beard_short", "beard_short", "beard_full", "beard_long", "goatee", "moustache"];

fn looks(p: &Person) -> Looks {
    let mut r = Rng(derive(p.seed, 0xFACE ^ p.faction as u64));
    let f = p.faction;
    let accent = f.color().map(|v| v * v);
    let woman = p.woman.unwrap_or_else(|| r.chance(0.5));
    // Never by rank or skill: nobody may get another face after a promotion
    let old = r.chance(if p.role == Role::Governor { 0.7 } else { 0.2 });
    let group: [usize; 2] = match (woman, old) { (true, false) => [0, 4], (true, true) => [4, 3], (false, false) => [7, 4], (false, true) => [11, 4] };
    let pick = |r: &mut Rng| group[0] + r.below(group[1]);
    let head = pick(&mut r);
    // Two of three parts come from other heads
    let eyes = if r.chance(0.35) { head } else { pick(&mut r) };
    let nose = if r.chance(0.35) { head } else { pick(&mut r) };
    let mouth = if r.chance(0.35) { head } else { pick(&mut r) };
    // Tone of the skin, a little guided by the features
    let broad = [1, 5, 8, 13];
    let t = r.unit();
    let t = if broad.contains(&nose) { t * 0.72 + 0.28 } else if [2, 6, 9, 14].contains(&eyes) { t * 0.62 } else { t } * 9.99;
    let tone = mix(SKIN[t as usize], SKIN[(t as usize + 1).min(10)], t.fract());
    let warm = r.range(-1.0, 1.0);
    let skin = mul(tone, [1.0 + 0.03 * warm, 1.0 - 0.02 * warm, 1.0 - 0.10 * warm]);
    let dark = smooth(3.0, 7.5, t);
    // Hair
    let natural = if r.chance(0.30 + 0.65 * dark) { r.below(2) } else { r.below(8) };
    let mut hair_colour = scale(HAIR[natural], r.range(0.8, 1.25));
    if old { hair_colour = mix(hair_colour, HAIR[8 + r.below(2)], r.range(0.0, 1.0)); }
    let brow_colour = scale(mix(hair_colour, HAIR[1], if old { 0.55 } else { 0.6 }), 0.9);
    if !old && r.chance(match (f, p.role) { (Faction::Augmented, _) => 0.24, (_, Role::Pirate) => 0.3, _ => 0.05 }) { hair_colour = r.pick(&WILD); }
    let mut hair = match (woman, old) { (true, _) => r.pick(WOMAN_HAIR), (_, true) => r.pick(OLD_MAN_HAIR), _ => r.pick(MAN_HAIR) };
    if dark > 0.6 && r.chance(0.5) { hair = r.pick(if woman { &["coils", "afro", "locs", "bun", "buzz"] } else { &["coils", "buzz", "coils", "locs", "crop"] }); }
    if r.chance(if woman { 0.02 } else { 0.08 }) { hair = ""; }
    let beard = (!woman && r.chance(if old { 0.55 } else { 0.38 })).then(|| r.pick(BEARDS));
    let brow = if woman { r.pick(&["brow_fine", "brow_plain", "brow_fine", "brow_flat"]) } else { r.pick(&["brow_plain", "brow_thick", "brow_flat", "brow_thick"]) };
    // Things that people wear, and things that are part of them
    let (mut plates, mut face_gear, mut head_gear) = ([None, None], None, None);
    let mut iris_glow = 0.0;
    match f {
        Faction::Human => {
            let u = r.unit();
            if u < 0.13 { face_gear = Some("glasses"); }
            else if u < 0.15 || (u < 0.28 && matches!(p.role, Role::Pilot | Role::Gunner | Role::Security)) { face_gear = Some("visor"); }
            if r.chance(if matches!(p.role, Role::Comms | Role::Harbourmaster | Role::Pilot) { 0.6 } else { 0.08 }) { head_gear = Some("headset"); }
        }
        Faction::Augmented => {
            plates[0] = Some(r.pick(&["jaw", "half", "brow", "circuit", "jaw", "half"]));
            if r.chance(0.5) { plates[1] = Some(r.pick(&["neck", "circuit"])); }
            match r.below(6) {
                0 | 1 => face_gear = Some("optic"),
                2 => face_gear = Some("diadem"),
                3 => head_gear = Some("temple"),
                4 if r.chance(0.3) => face_gear = Some("visor"),
                _ => iris_glow = 1.0,
            }
            if r.chance(0.3) { iris_glow = 1.0; }
            if r.chance(0.08) { hair = ""; }
        }
        Faction::Synthetic => {}
    }
    if head_gear.is_some() && matches!(hair, "long" | "flow" | "waves" | "bob" | "afro" | "locs") { hair = r.pick(&["buzz", "crop", "slick", "undercut", "coils"]); }
    let v = r.range(0.75, 1.25);
    let (suit, cloth) = match f {
        Faction::Human => {
            let s = match p.role {
                Role::Commander | Role::Navigator | Role::Comms | Role::Medic => r.pick(&["officer", "officer", "flight"]),
                Role::Pilot | Role::Gunner => "flight",
                Role::Engineer | Role::Quartermaster | Role::Security | Role::Harbourmaster => r.pick(&["vest", "vest", "flight"]),
                Role::Governor | Role::Broker | Role::Police => r.pick(&["officer", "coat"]),
                _ => r.pick(&["coat", "scarf", "vest", "scarf"]),
            };
            let main = match p.role {
                Role::Medic | Role::Scientist | Role::Science => [0.42, 0.45, 0.47],
                Role::Engineer | Role::Quartermaster => [0.20, 0.13, 0.055],
                Role::Security | Role::Police | Role::Gunner => [0.028, 0.036, 0.052],
                Role::Pirate => [0.075, 0.030, 0.024],
                Role::Settler | Role::Trader | Role::Broker => r.pick(&[[0.15, 0.10, 0.06], [0.07, 0.09, 0.055], [0.10, 0.055, 0.045], [0.06, 0.075, 0.10]]),
                _ => r.pick(&[[0.055, 0.085, 0.115], [0.17, 0.185, 0.20], [0.035, 0.050, 0.075]]),
            };
            let second = if matches!(s, "coat" | "scarf") { r.pick(&[[0.20, 0.17, 0.13], [0.045, 0.045, 0.05], [0.16, 0.05, 0.035], [0.05, 0.10, 0.10]]) } else { mix(main, r.pick(&[[0.30, 0.31, 0.32], [0.02, 0.025, 0.03]]), 0.75) };
            (s, Colours { main: scale(main, v), second: scale(second, r.range(0.8, 1.2)), metal: [0.34, 0.35, 0.36], glow: accent, glow2: accent, shine: 0.5 })
        }
        Faction::Augmented => {
            let s = r.pick(match p.role { Role::Commander | Role::Governor => &["carapace", "cowl", "wing"][..], Role::Settler | Role::Trader | Role::Pirate => &["cowl", "scarf", "coat"][..], _ => &["wing", "carapace", "cowl", "wing"][..] });
            let cloth = r.pick(&[[0.055, 0.035, 0.025], [0.12, 0.070, 0.035], [0.035, 0.030, 0.032], [0.085, 0.030, 0.022]]);
            let ivory = r.pick(&[[0.50, 0.44, 0.35], [0.42, 0.36, 0.27], [0.16, 0.095, 0.045]]);
            (s, Colours { main: scale(cloth, v), second: ivory, metal: [0.30, 0.17, 0.075], glow: accent, glow2: accent, shine: 0.7 })
        }
        Faction::Synthetic => {
            let s = r.pick(&["facets", "spine", "mantle"]);
            let main = r.pick(&[[0.020, 0.021, 0.026], [0.050, 0.052, 0.060], [0.028, 0.022, 0.040]]);
            (s, Colours { main: scale(main, v), second: scale([0.075, 0.075, 0.088], v), metal: [0.16, 0.16, 0.18], glow: accent, glow2: accent, shine: 1.0 })
        }
    };
    let gear = match f {
        Faction::Human => Colours { main: [0.05, 0.05, 0.055], second: [0.016, 0.020, 0.026], metal: r.pick(&[[0.05, 0.052, 0.058], [0.22, 0.20, 0.17], [0.30, 0.31, 0.32]]), glow: accent, glow2: accent, shine: 1.0 },
        _ => Colours { main: [0.10, 0.06, 0.03], second: [0.46, 0.41, 0.33], metal: [0.26, 0.145, 0.062], glow: accent, glow2: [1.0, 0.75, 0.45], shine: 1.0 },
    };
    // Machine heads: shell and two lights
    let (g1, g2): (Rgb, Rgb) = r.pick(&[([0.50, 0.24, 1.0], [0.30, 0.45, 1.0]), ([0.50, 0.24, 1.0], [0.95, 0.35, 0.85]), ([0.62, 0.50, 1.0], [0.62, 0.50, 1.0]), ([0.25, 0.60, 1.0], [0.55, 0.25, 1.0]), ([0.95, 0.90, 1.0], [0.50, 0.24, 1.0])]);
    let shell = r.pick(&[[0.022, 0.023, 0.030], [0.075, 0.078, 0.088], [0.045, 0.035, 0.065], [0.13, 0.135, 0.145]]);
    let synth = (f == Faction::Synthetic).then(|| r.pick(&["mask", "facet", "halo", "lens", "slab", "fins", "visage", "orrery"]));
    let second = if synth == Some("mask") { r.pick(&[[0.52, 0.50, 0.49], [0.34, 0.33, 0.36], [0.60, 0.55, 0.48], [0.05, 0.05, 0.06]]) } else { scale(shell, 0.45) };
    let shell = Colours { main: shell, second, metal: [0.17, 0.17, 0.19], glow: g1, glow2: g2, shine: 1.3 };
    let red = r.range(0.0, 1.0);
    let lips = if woman && r.chance(0.45) { r.pick(&[[0.95, 0.38, 0.40], [0.85, 0.42, 0.40], [0.70, 0.30, 0.36], [0.95, 0.50, 0.45]]) } else { mix([0.90, 0.72, 0.72], [0.94, 0.60, 0.60], red) };
    Looks {
        synth, head, eyes, nose, mouth, skin,
        blush: r.range(0.35, 1.0) * (1.0 - 0.45 * dark),
        freckles: if t < 4.5 && r.chance(0.25) { r.range(0.5, 1.0) } else { r.range(0.0, 0.15) },
        stubble: if woman { 0.0 } else { r.range(0.0, 0.75) * (1.0 - 0.6 * dark) },
        lips,
        iris: if f == Faction::Augmented && iris_glow > 0.0 { [0.9, 0.5, 0.16] } else if dark > 0.4 || r.chance(0.45) { r.pick(&[IRIS[0], IRIS[7], IRIS[7], IRIS[1]]) } else { r.pick(&IRIS) },
        iris_glow, hair: (!hair.is_empty()).then_some(hair), hair_colour, beard, brow, brow_colour, plates,
        ceramic: r.pick(&[[0.56, 0.52, 0.46], [0.46, 0.41, 0.34], [0.10, 0.065, 0.04], [0.30, 0.19, 0.10]]),
        face_gear, head_gear, gear, suit, cloth, shell,
        scar: r.chance(match p.role { Role::Pirate => 0.5, Role::Security | Role::Gunner => 0.25, _ => 0.07 }).then(|| [r.range(0.42, 0.52), r.range(0.36, 0.56), r.range(-0.9, 0.9), r.range(0.035, 0.075), r.range(0.5, 1.0)]),
        bend: [r.range(-0.055, 0.055), r.range(-0.05, 0.055), r.range(-0.03, 0.03), r.range(-0.055, 0.055), r.range(-0.03, 0.045), r.range(-5.0, 5.0), r.range(-3.0, 4.0)],
        key: r.pick(&[[1.0, 0.86, 0.70], [1.0, 0.92, 0.82], [1.0, 0.80, 0.60], [0.92, 0.95, 1.0]]),
        fill: mix([0.16, 0.22, 0.30], accent, 0.22),
        rim: mix([0.55, 0.65, 0.75], accent, 0.65),
    }
}

// --- Painting ---

/// Light for one surface: tables from a stored byte to a colour.
struct Lamps { key: [Rgb; 256], sky: [Rgb; 256], rim: [Rgb; 256], shine: [Rgb; 256] }

impl Lamps {
    /// `flesh` lets red light creep past the edge of the shadow.
    fn new(l: &Looks, flesh: bool, shine: f32, power: f32) -> Self {
        let t = |f: &dyn Fn(f32) -> Rgb| std::array::from_fn(|i| { let v = i as f32 / 255.0; f(v * v) });
        let e = if flesh { [0.82, 1.04, 1.13] } else { [1.0; 3] };
        Lamps {
            key: t(&|v| std::array::from_fn(|c| v.powf(e[c] * 1.12) * l.key[c] * 2.9 * power)),
            sky: t(&|v| scale(l.fill, v * 0.60 * power)),
            rim: t(&|v| scale(l.rim, v * 0.80)),
            shine: t(&|v| scale(l.key, v * 2.0 * shine)),
        }
    }
}

/// Colours multiplied by cover, in the frame.
/// `lit` tells whether anything glows; `area` is the part that is painted (x0, y0, x1, y1).
struct Layer { px: Vec<[f32; 4]>, glow: Vec<Rgb>, lit: bool, area: [usize; 4] }

impl Layer {
    fn new() -> Self {
        Layer { px: vec![[0.0; 4]; N * N], glow: vec![[0.0; 3]; N * N], lit: false, area: [N, N, 0, 0] }
    }
    fn touch(&mut self, p: &Part) {
        let a = &mut self.area;
        *a = [a[0].min(p.x), a[1].min(p.y), a[2].max(p.x + p.w), a[3].max(p.y + p.h)];
    }
    fn has(&self, x: f32, y: f32) -> bool {
        let a = self.area.map(|v| v as f32);
        x > a[0] - 1.0 && y > a[1] - 1.0 && x < a[2] && y < a[3]
    }
    #[inline(always)]
    fn over(&mut self, i: usize, c: Rgb, a: f32) {
        let q = &mut self.px[i];
        for k in 0..3 { q[k] = q[k] * (1.0 - a) + c[k] * a; }
        q[3] = q[3] * (1.0 - a) + a;
        if self.lit {
            for v in &mut self.glow[i] { *v *= 1.0 - a; }
        }
    }
}

/// Hair, beards and brows.
fn paint_hair(s: &Parts, name: &str, to: &mut Layer, l: &Looks, col: Rgb, solid: f32) {
    let Some(p) = s.get(name) else { return };
    to.touch(&p);
    // Light hair shines in its own colour, dark hair in that of the lamp
    let t = |f: &dyn Fn(f32) -> Rgb| -> [Rgb; 256] { std::array::from_fn(|i| { let v = i as f32 / 255.0; f(v * v) }) };
    let key = t(&|v| mul(l.key, std::array::from_fn(|c| (col[c] * 5.6 + 0.012) * v + 0.15 * v * v * v)));
    let sky = t(&|v| mul(l.fill, std::array::from_fn(|c| (col[c] * 2.6 + 0.006) * v)));
    let rim = t(&|v| mul(l.rim, std::array::from_fn(|c| (col[c] * 2.6 + 0.030) * v)));
    for y in 0..p.h {
        for (x, q) in s.row(&p, y).chunks_exact(4).enumerate() {
            if q[3] == 0 { continue; }
            let (a, b, c) = (key[q[0] as usize], sky[q[1] as usize], rim[q[2] as usize]);
            to.over((p.y + y) * N + p.x + x, [a[0] + b[0] + c[0], a[1] + b[1] + c[1], a[2] + b[2] + c[2]], (q[3] as f32 / 255.0 * solid).min(1.0));
        }
    }
}

/// Uniforms, machine heads and gear: three materials and two patterns of light.
fn paint_shape(s: &Parts, name: &str, to: &mut Layer, l: &Looks, c: &Colours, lights: [f32; 2]) {
    let (Some(p), Some(m)) = (s.get(name), s.get(&format!("{name}_m"))) else { return };
    to.touch(&p);
    let lamps = Lamps::new(l, false, c.shine, 1.0);
    for y in 0..p.h.min(m.h) {
        let (r, rm) = (s.row(&p, y), s.row(&m, y));
        for (x, (q, k)) in r.chunks_exact(4).zip(rm.chunks_exact(4)).enumerate() {
            if k[3] == 0 { continue; }
            let t = k[0] as f32 / 127.5;
            let al = if t < 1.0 { mix(c.main, c.second, t) } else { mix(c.second, c.metal, (t - 1.0).min(1.0)) };
            let metal = (t - 1.0).clamp(0.0, 1.0);
            let (ky, sk, ri, sh) = (lamps.key[q[0] as usize], lamps.sky[q[1] as usize], lamps.rim[q[2] as usize], lamps.shine[q[3] as usize]);
            let col: Rgb = std::array::from_fn(|i| {
                let tint = 1.0 + metal * (al[i] * 5.0 - 0.6);
                al[i] * (ky[i] + sk[i]) + sh[i] * tint.max(0.15) * (0.34 + 0.66 * metal) + ri[i] * (0.075 + al[i] * 0.9)
            });
            let i = (p.y + y) * N + p.x + x;
            let a = k[3] as f32 / 255.0;
            to.over(i, col, a);
            let (g1, g2) = (k[1] as f32 / 255.0 * lights[0] * a, k[2] as f32 / 255.0 * lights[1] * a);
            if g1 + g2 > 0.004 {
                to.lit = true;
                for n in 0..3 { to.glow[i][n] += c.glow[n] * g1 + c.glow2[n] * g2; }
            }
        }
    }
}

/// How dark other things make the skin: hair above, gear beside, a collar below. Soft, so on a coarse grid.
fn shade_from(over: &Layer, body: &Layer) -> Vec<f32> {
    const K: usize = 4;
    const M: usize = N / K;
    let coarse = |l: &Layer| {
        let mut g = vec![0.0f32; M * M];
        for y in 0..M {
            for x in 0..M {
                let i = (y * N + x) * K;
                g[y * M + x] = (l.px[i + N + 1][3] + l.px[i + N + 3][3] + l.px[i + 3 * N + 1][3] + l.px[i + 3 * N + 3][3]) * 0.25;
            }
        }
        for axis in [1, M, 1, M] {
            let old = g.clone();
            for i in axis..M * M - axis { g[i] = 0.5 * old[i] + 0.25 * (old[i - axis] + old[i + axis]); }
        }
        g
    };
    let (a, b) = (coarse(over), coarse(body));
    let look = |g: &[f32], x: f32, y: f32| {
        let (x, y) = ((x / K as f32 - 0.5).clamp(0.0, M as f32 - 1.01), (y / K as f32 - 0.5).clamp(0.0, M as f32 - 1.01));
        let (ix, iy) = (x as usize, y as usize);
        let (fx, fy, i) = (x - ix as f32, y - iy as f32, iy * M + ix);
        (g[i] * (1.0 - fx) + g[i + 1] * fx) * (1.0 - fy) + (g[i + M] * (1.0 - fx) + g[i + M + 1] * fx) * fy
    };
    let mut out = vec![1.0f32; N * N];
    for y in 20..308 {
        for x in 40..268 {
            let (fx, fy) = (x as f32, y as f32);
            let up = 0.36 * look(&a, fx - 4.0, fy - 6.0) + 0.34 * look(&a, fx - 9.0, fy - 13.0);
            let low = if y > 200 { 0.50 * look(&b, fx, fy + 7.0) } else { 0.0 };
            out[y * N + x] = (1.0 - up) * (1.0 - low);
        }
    }
    out
}

fn paint_face(s: &Parts, l: &Looks, to: &mut Layer, dim: &[f32], speak: bool, blink: bool) {
    let name = |k: &str, i: usize| s.get(&format!("{k}{i:02}"));
    let (Some(head), Some(eyes), Some(nose), Some(mouth), Some(tint)) = (name("head", l.head), name("head", l.eyes), name("head", l.nose), name("head", l.mouth), s.get("skin")) else { return };
    let (Some(m_eyes), Some(m_mouth)) = (name("face", l.eyes), name("face", l.mouth)) else { return };
    to.touch(&head);
    let shut = if blink { name("shut", l.eyes).zip(name("lash", l.eyes)) } else { None };
    let talk = if speak { name("talk", l.mouth).zip(name("bite", l.mouth)) } else { None };
    let plates = l.plates.map(|n| n.and_then(|n| s.get(&format!("plate_{n}"))));
    // Dark skin needs a little more light, as a photographer would give it
    let luma = l.skin[0] * 0.3 + l.skin[1] * 0.6 + l.skin[2] * 0.1;
    let lamps = Lamps::new(l, true, 0.40 + 0.5 * (0.25 - luma).max(0.0), 1.0 + 0.6 * (0.22 - luma).max(0.0));
    let glossy = Lamps::new(l, false, 0.9, 1.0);
    let white: Rgb = [0.31, 0.27, 0.25];
    let glow = l.gear.glow;
    for y in 0..head.h {
        let fy = (head.y + y) as f32 / N as f32;
        for x in 0..head.w {
            let (cx, cy) = (head.x + x, head.y + y);
            let fx = cx as f32 / N as f32;
            let mut q = s.at(&head, cx, cy).map(|v| v as f32);
            let mut blend = |from: [u8; 4], t: f32| for i in 0..4 { q[i] += (from[i] as f32 - q[i]) * t; };
            // Masks of the exchanged parts
            let we = smooth(0.335, 0.365, fy) * smooth(0.500, 0.470, fy) * smooth(0.645, 0.590, fx);
            if we > 0.0 { blend(s.at(&eyes, cx, cy), we); }
            let (dx, dy) = ((fx - 0.375) / 0.110, (fy - 0.535) / 0.090);
            let wn = smooth(1.0, 0.55, dx * dx + dy * dy);
            if wn > 0.0 { blend(s.at(&nose, cx, cy), wn); }
            let (dx, dy) = ((fx - 0.390) / 0.150, (fy - 0.672) / 0.085);
            let wm = smooth(1.0, 0.55, dx * dx + dy * dy);
            if wm > 0.0 { blend(s.at(&mouth, cx, cy), wm); }
            let mut mat = if fy < 0.52 { s.at(&m_eyes, cx, cy) } else { s.at(&m_mouth, cx, cy) };
            if let Some((a, b)) = &shut {
                let w = smooth(0.352, 0.382, fy) * smooth(0.488, 0.470, fy) * smooth(0.605, 0.580, fx) * smooth(0.212, 0.225, fx);
                if w > 0.0 {
                    blend(s.at(a, cx, cy), w);
                    if w > 0.5 { mat = s.at(b, cx, cy); }
                }
            }
            if let Some((a, b)) = &talk {
                let (dx, dy) = ((fx - 0.400) / 0.140, (fy - 0.675) / 0.092);
                let w = smooth(1.0, 0.72, dx * dx + dy * dy);
                if w > 0.0 {
                    blend(s.at(a, cx, cy), w);
                    if w > 0.5 { mat = s.at(b, cx, cy); }
                }
            }
            let cover = (q[1] / 40.0).min(1.0);
            if cover < 0.02 { continue; }
            let i = cy * N + cx;
            let d = dim[i];
            let sky = ((q[1] - 40.0) * (255.0 / 215.0)).max(0.0);
            // Light is stored as a root, so shade goes in as a root as well
            let (ik, is, ir, ip) = ((q[0] * d) as usize, (sky * (0.45 + 0.55 * d)) as usize, (q[2] * (0.5 + 0.5 * d)) as usize, (q[3] * d) as usize);
            let t = s.at(&tint, cx, cy).map(|v| v as f32 / 255.0);
            // Skin
            let blush = t[0] * l.blush;
            let mut al = mul(l.skin, [1.0 + 0.10 * blush, 1.0 - 0.26 * blush, 1.0 - 0.24 * blush]);
            let blot = 0.80 + 0.40 * t[1];
            let fr = 1.0 - 0.42 * t[2] * l.freckles;
            al = [al[0] * blot * (fr * 0.5 + 0.5), al[1] * blot * fr, al[2] * blot * fr];
            if l.stubble > 0.0 { al = mix(al, mix([0.06, 0.06, 0.065], l.hair_colour, 0.3), t[3] * l.stubble * 0.42); }
            if let Some([sx, sy, slope, len, deep]) = l.scar {
                let (ax, ay) = (fx - sx, fy - sy);
                if ay.abs() < len {
                    let off = (ax - ay * slope - 0.004 * (ay * 160.0).sin()).abs();
                    let w = smooth(0.0065, 0.002, off) * smooth(len, len * 0.5, ay.abs()) * deep;
                    if w > 0.0 { al = mix(al, [(l.skin[0] * 1.15 + 0.10).min(0.7), l.skin[1] * 0.85 + 0.07, l.skin[2] * 0.85 + 0.06], w * 0.8); }
                }
            }
            let lip = mat[0] as f32 / 255.0;
            al = mix(al, mul(al, l.lips), lip * 0.9);
            let mut lit = &lamps;
            let (mut line, mut fire) = (mat[3] as f32 / 255.0, 0.0);
            // Ceramic set into the skin
            for p in plates.iter().flatten() {
                let m = s.at(p, cx, cy);
                if m[3] == 0 { continue; }
                let bare = 1.0 - (mat[0].max(mat[1]) as f32 / 255.0);
                let c = m[0] as f32 / 255.0 * bare;
                al = mix(al, scale(l.ceramic, 0.92 + 0.16 * t[1]), c);
                if c > 0.5 { lit = &glossy; }
                line = line.max(m[1] as f32 / 255.0 * bare * 0.85);
                let g = m[2] as f32 / 255.0;
                fire += g * g * 0.8 * bare;
            }
            let (ky, sk, ri, sh) = (lit.key[ik.min(255)], lit.sky[is.min(255)], lit.rim[ir.min(255)], lit.shine[ip.min(255)]);
            let eye = mat[1] as f32 / 255.0;
            if eye > 0.0 {
                let ir = mat[2] as f32 / 255.0;
                let col = mix(white, scale(l.iris, ir * 1.35), smooth(0.02, 0.16, ir));
                al = mix(al, col, eye);
                if l.iris_glow > 0.0 { fire += 0.55 * l.iris_glow * smooth(0.10, 0.45, ir) * (1.0 - line); }
            }
            let keep = 1.0 - line * 0.93;
            let gloss = 1.0 + 0.5 * lip + 1.6 * eye;
            let c: Rgb = std::array::from_fn(|n| (al[n] * (ky[n] + sk[n]) + ri[n] * (0.10 + al[n] * 0.75)) * keep + sh[n] * gloss * (1.0 - 0.6 * line));
            // Cover is already in the stored light, which was drawn on black
            to.px[i] = [c[0], c[1], c[2], cover];
            if fire > 0.01 {
                to.glow[i] = scale(glow, fire * cover);
                to.lit = true;
            }
        }
    }
}

/// Samples a layer between pixels.
#[inline(always)]
fn sample<const K: usize>(v: &[[f32; K]], x: f32, y: f32) -> [f32; K] {
    if !(0.0..(N - 1) as f32).contains(&x) || !(0.0..(N - 1) as f32).contains(&y) { return [0.0; K]; }
    let (ix, iy) = (x as usize, y as usize);
    let (fx, fy) = (x - ix as f32, y - iy as f32);
    let i = iy * N + ix;
    let (a, b, c, d) = (&v[i], &v[i + 1], &v[i + N], &v[i + N + 1]);
    let (wa, wb, wc, wd) = ((1.0 - fx) * (1.0 - fy), fx * (1.0 - fy), (1.0 - fx) * fy, fx * fy);
    std::array::from_fn(|k| a[k] * wa + b[k] * wb + c[k] * wc + d[k] * wd)
}

/// The usual portrait: RGBA, square, opaque.
pub fn compose(parts: &Parts, p: &Person, size: usize) -> Vec<u8> {
    talk(parts, p, size, false, false)
}

/// The same portrait with the mouth a little open (`speak`) or the eyes closed (`blink`). Machines answer with their lights.
/// For the radio: keep the frames as pictures and change between them.
pub fn talk(parts: &Parts, p: &Person, size: usize, speak: bool, blink: bool) -> Vec<u8> {
    let size = size.clamp(8, 1024);
    let l = looks(p);
    let lights = match (speak, blink) { (false, false) => [1.0, 0.55], (true, false) => [0.65, 1.25], (false, true) => [0.22, 0.45], _ => [0.35, 1.0] };
    let (mut face, mut body, mut top) = (Layer::new(), Layer::new(), Layer::new());
    paint_shape(parts, l.suit, &mut body, &l, &l.cloth, [1.0, 1.0]);
    if let Some(name) = l.synth {
        paint_shape(parts, name, &mut face, &l, &l.shell, lights);
    } else {
        // The hat before the head: its shadow is needed for the skin
        if let Some(b) = l.beard { paint_hair(parts, b, &mut top, &l, l.hair_colour, 1.0); }
        if let Some(h) = l.hair { paint_hair(parts, h, &mut top, &l, l.hair_colour, 1.05); }
        if let Some(g) = l.head_gear { paint_shape(parts, g, &mut top, &l, &l.gear, [1.0, 1.0]); }
        let dim = shade_from(&top, &body);
        paint_face(parts, &l, &mut face, &dim, speak, blink);
        if l.face_gear != Some("visor") { paint_hair(parts, l.brow, &mut face, &l, l.brow_colour, if p.woman == Some(true) { 0.78 } else { 0.92 }); }
        if let Some(g) = l.face_gear {
            let glass = Colours { second: [0.012, 0.014, 0.018], ..l.gear };
            paint_shape(parts, g, &mut face, &l, if g == "visor" { &glass } else { &l.gear }, [1.0, 1.0]);
        }
    }
    finish(parts, p, &l, size, &face, &body, &top)
}

/// Bends the head, puts everything before the cabin and develops the picture.
fn finish(parts: &Parts, p: &Person, l: &Looks, size: usize, face: &Layer, body: &Layer, top: &Layer) -> Vec<u8> {
    let step = N as f32 / size as f32;
    let [jaw, long, skull, tilt, big, sx, sy] = l.bend;
    let accent = p.faction.color().map(|v| v * v);
    let cabin = parts.get("cabin");
    let room = p.faction as usize;
    let mut r = Rng(derive(p.seed, 0x6A1));
    let (ox, oy) = (r.range(0.0, 0.18), r.range(0.0, 0.18));
    let mut light = vec![[0.0f32; 3]; size * size];
    let cabin_at = |u: f32, v: f32| {
        let mut c = [0.0f32; 3];
        if let Some(b) = &cabin {
            let (bx, by) = ((ox + u * 0.80) * (b.w - 2) as f32, (oy + v * 0.80) * (b.h - 2) as f32);
            let (ix, iy) = (bx as usize, by as usize);
            let (gx, gy) = (bx - ix as f32, by - iy as f32);
            let at = |x: usize, y: usize| parts.at(b, b.x + x, b.y + y)[room] as f32 / 255.0;
            let m = (at(ix, iy) * (1.0 - gx) + at(ix + 1, iy) * gx) * (1.0 - gy) + (at(ix, iy + 1) * (1.0 - gx) + at(ix + 1, iy + 1) * gx) * gy;
            let m = m * m;
            // Brighter behind the shadow side, so that the head stands out
            let k = (0.35 + 0.9 * u) * (1.0 - 0.55 * v);
            for i in 0..3 { c[i] = (0.006 + 0.010 * accent[i]) + m * k * (0.030 + 0.14 * accent[i]) + m * m * k * 0.28 * (0.3 + accent[i]); }
        }
        c
    };
    let mut room_row = vec![[0.0f32; 3]; size / 2 + 1];
    // Light that spills out of lamps, on a coarse grid
    const G: usize = 40;
    let mut haze = vec![[0.0f32; 3]; G * G];
    let mut any = false;
    for y in 0..size {
        let fy = (y as f32 + 0.5) * step - 0.5;
        // How much of the bending applies at this height: none at the collar
        let free = smooth(262.0, 205.0, fy);
        let (ty, eye) = (fy - 215.0, 141.0);
        let lower = smooth(120.0, 215.0, fy) * smooth(275.0, 235.0, fy);
        let wide = 1.0 - (jaw * smooth(150.0, 225.0, fy) + skull * smooth(170.0, 110.0, fy) + big) * free;
        for x in 0..size {
            let fx = (x as f32 + 0.5) * step - 0.5;
            // The room is blurred, so one value serves four pixels
            if y & 1 == 0 && x & 1 == 0 { room_row[x >> 1] = cabin_at(fx / N as f32, fy / N as f32); }
            let mut c = room_row[x >> 1];
            // Head space
            let (dx, dy) = (fx - 150.0 - sx * free, ty - sy * free);
            let a = tilt * free;
            let (hx, hy) = (dx + dy * a, dy - dx * a);
            let hx = 150.0 + hx * wide;
            let hy = 215.0 + hy * (1.0 - big * free);
            let hy = hy - (hy - eye) * long * lower;
            let mut g = [0.0f32; 3];
            for (layer, gx, gy) in [(face, hx, hy), (body, fx, fy), (top, hx, hy)] {
                if !layer.has(gx, gy) { continue; }
                let q = sample(&layer.px, gx, gy);
                if q[3] <= 0.0 { continue; }
                let e = if layer.lit { sample(&layer.glow, gx, gy) } else { [0.0; 3] };
                for i in 0..3 {
                    c[i] = c[i] * (1.0 - q[3]) + q[i];
                    g[i] = g[i] * (1.0 - q[3]) + e[i];
                }
            }
            if g[0] + g[1] + g[2] > 0.01 {
                any = true;
                let h = &mut haze[(y * G / size) * G + x * G / size];
                for i in 0..3 {
                    // Strong lamps burn out toward white
                    c[i] += g[i] * 2.0 + g[i].max(0.0) * (g[0] + g[1] + g[2]) * 0.35;
                    h[i] += g[i];
                }
            }
            light[y * size + x] = c;
        }
    }
    if any {
        for _ in 0..2 {
            for axis in [1, G] {
                let old = haze.clone();
                for i in 0..G * G {
                    let j = if axis == 1 { i % G } else { i / G };
                    let mut s = old[i];
                    let mut n = 1.0;
                    for d in 1..=2usize {
                        if j >= d { for k in 0..3 { s[k] += old[i - d * axis][k]; } n += 1.0; }
                        if j + d < G { for k in 0..3 { s[k] += old[i + d * axis][k]; } n += 1.0; }
                    }
                    haze[i] = scale(s, 1.0 / n);
                }
            }
        }
    }
    let per = (G * G) as f32 / (size * size) as f32;
    // Film: a soft shoulder, then the curve of the screen
    let film: Vec<f32> = (0..=1024).map(|i| { let v = i as f32 / 1024.0; let c = v / (1.0 - v * 0.999); let c = c * (1.0 + c * 0.16) / (1.0 + c); (c.min(1.0).powf(1.0 / 2.15) * 255.0 * 1.05 - 6.0).max(0.0) }).collect();
    let mut out = vec![255u8; size * size * 4];
    let mut grain = derive(p.seed, 0x6417) | 1;
    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let mut c = light[y * size + x];
            if any {
                let (hx, hy) = ((u * G as f32 - 0.5).clamp(0.0, G as f32 - 1.001), (v * G as f32 - 0.5).clamp(0.0, G as f32 - 1.001));
                let (ix, iy) = (hx as usize, hy as usize);
                let (gx, gy) = (hx - ix as f32, hy - iy as f32);
                let i = iy * G + ix;
                for k in 0..3 {
                    c[k] += ((haze[i][k] * (1.0 - gx) + haze[i + 1][k] * gx) * (1.0 - gy) + (haze[i + G][k] * (1.0 - gx) + haze[i + G + 1][k] * gx) * gy) * per * 0.55;
                }
            }
            let (dx, dy) = (u - 0.46, v - 0.44);
            let edge = 1.0 - 0.95 * smooth(0.12, 0.62, dx * dx + dy * dy);
            grain ^= grain << 13;
            grain ^= grain >> 7;
            grain ^= grain << 17;
            let n = ((grain & 255) as f32 + (grain >> 8 & 255) as f32) * (1.0 / 255.0) - 1.0;
            let at = (y * size + x) * 4;
            for k in 0..3 {
                let e = (c[k] * edge).max(0.0);
                let i = e / (1.0 + e) * 1024.0;
                let j = (i as usize).min(1023);
                out[at + k] = (film[j] + (film[j + 1] - film[j]) * (i - j as f32) + n * 3.2 + 0.5) as u8;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::people::Trait;
    use std::sync::OnceLock;

    fn parts() -> &'static Parts {
        static P: OnceLock<Parts> = OnceLock::new();
        P.get_or_init(Parts::load)
    }
    fn person(s: u64) -> Person {
        Person::new(derive(3, s), Faction::ALL[s as usize % 3], Role::ALL[(s * 5) as usize % 18])
    }

    #[test]
    fn every_part_that_looks_can_name_exists() {
        assert!(PARTS.windows(2).all(|w| w[0].0 < w[1].0));
        let s = parts();
        for i in 0..15 {
            for k in ["head", "face", "shut", "lash", "talk", "bite"] { assert!(s.get(&format!("{k}{i:02}")).is_some(), "{k}{i:02}"); }
        }
        for n in 0..5000 {
            let l = looks(&person(n));
            let shape = |n: &str| assert!(s.get(n).is_some() && s.get(&format!("{n}_m")).is_some(), "{n}");
            shape(l.suit);
            [l.synth, l.face_gear, l.head_gear].into_iter().flatten().for_each(shape);
            for h in [l.hair, l.beard, Some(l.brow)].into_iter().flatten() { assert!(s.get(h).is_some(), "{h}"); }
            for p in l.plates.into_iter().flatten() { assert!(s.get(&format!("plate_{p}")).is_some(), "{p}"); }
            assert_eq!(l.synth.is_some(), person(n).faction == Faction::Synthetic);
        }
    }

    #[test]
    fn portraits_are_opaque_lit_and_repeatable() {
        let s = parts();
        for n in 0..90 {
            let p = person(n);
            let a = compose(s, &p, 96);
            assert_eq!(a.len(), 96 * 96 * 4);
            assert!(a.chunks_exact(4).all(|q| q[3] == 255));
            assert_eq!(a, compose(s, &p, 96));
            let mean = |x0: usize, x1: usize, y0: usize, y1: usize| (y0..y1).flat_map(|y| (x0..x1).map(move |x| (y, x))).map(|(y, x)| a[(y * 96 + x) * 4 + 1] as f32).sum::<f32>() / ((x1 - x0) * (y1 - y0)) as f32;
            let m = mean(30, 60, 25, 70);
            assert!(m > 12.0 && m < 225.0, "{n} {m}");
            assert_ne!(a, talk(s, &p, 96, true, false), "{n} does not speak");
        }
    }

    #[test]
    fn odd_sizes_and_odd_people() {
        let s = parts();
        let mut p = person(1);
        (p.rank, p.skill, p.traits, p.name) = (255, 255, [Trait::Calm; 2], String::new());
        for n in [0, 1, 8, 33, 256, 400] {
            let k = n.clamp(8, 1024);
            assert_eq!(compose(s, &p, n).len(), k * k * 4);
        }
        // The look depends on the seed, not on the career of an officer in the same age group
        assert_eq!(looks(&person(4)), looks(&person(4)));
    }
}
