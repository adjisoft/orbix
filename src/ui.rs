//! Interface toolkit: text, icons, buttons, panels and fingers. Units are fixed: the screen is always 400 high.

use crate::art;
use crate::atlas::ICONS;
use macroquad::prelude::*;

pub const INK: Color = Color::new(0.86, 0.95, 0.96, 1.0);
pub const DIM: Color = Color::new(0.52, 0.66, 0.71, 1.0);
pub const TEAL: Color = Color::new(0.38, 0.88, 0.84, 1.0);
pub const AMBER: Color = Color::new(1.0, 0.71, 0.32, 1.0);
pub const ALERT: Color = Color::new(1.0, 0.42, 0.34, 1.0);
pub const BACK: Color = Color::new(0.03, 0.07, 0.10, 0.78);

/// Letters of a fixed width are wider than others: every size is a little smaller than asked for.
const LETTERS: f32 = 0.88;

pub fn fade(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align { Left, Center, Right }

#[derive(Clone, Copy, Debug)]
pub struct Finger { pub id: u64, pub pos: Vec2, pub down: bool, pub up: bool }

pub struct Ui {
    font: Font,
    icons: Texture2D,
    pub s: f32,
    pub w: f32,
    pub h: f32,
    /// Safe distance from the edge: camera hole and rounded corners.
    pub pad: f32,
    pub fingers: Vec<Finger>,
    /// New taps of this frame that no button has used yet.
    pub taps: Vec<Vec2>,
    pub faces: crate::faces::Faces,
}

impl Ui {
    pub fn new() -> Ui {
        let mut font = load_ttf_font_from_bytes(include_bytes!("../assets/ShareTechMono-Regular.ttf")).expect("built-in font");
        font.set_filter(FilterMode::Linear);
        let (n, px) = art::icons();
        Ui { font, icons: crate::render::upload(n, &px), s: 1.0, w: 800.0, h: 400.0, pad: 14.0, fingers: vec![], taps: vec![], faces: Default::default() }
    }

    pub fn begin(&mut self) {
        self.h = 400.0;
        self.s = screen_height() / self.h;
        self.w = screen_width() / self.s;
        // Long screens nearly always have a camera hole on a short side
        self.pad = if self.w / self.h > 1.9 { 34.0 } else { 14.0 };
        self.fingers = touches().into_iter().map(|t| Finger {
            id: t.id, pos: t.position / self.s, down: t.phase == TouchPhase::Started, up: matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled),
        }).collect();
        if !cfg!(target_os = "android") && self.fingers.is_empty() {
            let (down, up) = (is_mouse_button_pressed(MouseButton::Left), is_mouse_button_released(MouseButton::Left));
            if down || up || is_mouse_button_down(MouseButton::Left) {
                self.fingers.push(Finger { id: u64::MAX, pos: Vec2::from(mouse_position()) / self.s, down, up });
            }
        }
        self.taps = self.fingers.iter().filter(|f| f.down).map(|f| f.pos).collect();
    }

    /// Takes a tap inside `r`, if there is one.
    pub fn tapped(&mut self, r: Rect) -> bool {
        let hit = self.taps.iter().position(|p| r.contains(*p));
        hit.map(|i| self.taps.swap_remove(i)).is_some()
    }
    pub fn tapped_circle(&mut self, c: Vec2, r: f32) -> bool {
        let hit = self.taps.iter().position(|p| p.distance(c) < r);
        hit.map(|i| self.taps.swap_remove(i)).is_some()
    }

    /// Takes a tap on a slice of a ring.
    pub fn on_slice(&mut self, c: Vec2, (near, far): (f32, f32), (a, b): (f32, f32)) -> bool {
        let hit = self.taps.iter().position(|p| {
            let d = *p - c;
            (near..far).contains(&d.length()) && (d.to_angle() - a).rem_euclid(std::f32::consts::TAU) < b - a
        });
        hit.map(|i| self.taps.swap_remove(i)).is_some()
    }

    pub fn width(&self, t: &str, size: f32) -> f32 {
        measure_text(t, Some(&self.font), (size * LETTERS * self.s).round() as u16, 1.0).width / self.s
    }
    /// `y` is the middle of the letters.
    pub fn text(&self, t: &str, x: f32, y: f32, size: f32, color: Color, align: Align) {
        let x = match align {
            Align::Left => x,
            Align::Center => x - self.width(t, size) * 0.5,
            Align::Right => x - self.width(t, size),
        };
        let p = TextParams { font: Some(&self.font), font_size: (size * LETTERS * self.s).round() as u16, color, ..Default::default() };
        draw_text_ex(t, (x * self.s).round(), ((y + size * 0.30) * self.s).round(), p);
    }

    pub fn fill(&self, r: Rect, c: Color) {
        draw_rectangle(r.x * self.s, r.y * self.s, r.w * self.s, r.h * self.s, c);
    }
    pub fn frame(&self, r: Rect, c: Color) {
        draw_rectangle_lines(r.x * self.s, r.y * self.s, r.w * self.s, r.h * self.s, 2.0 * self.s, c);
    }
    /// A plate with two cut corners, the shape of every panel and button.
    pub fn plate(&self, r: Rect, cut: f32, c: Color) {
        let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.w, r.y + r.h);
        self.polygon(&[vec2(x0 + cut, y0), vec2(x1, y0), vec2(x1, y1 - cut), vec2(x1 - cut, y1), vec2(x0, y1), vec2(x0, y0 + cut)], c);
    }
    pub fn rim(&self, r: Rect, cut: f32, w: f32, c: Color) {
        let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.w, r.y + r.h);
        let p = [vec2(x0 + cut, y0), vec2(x1, y0), vec2(x1, y1 - cut), vec2(x1 - cut, y1), vec2(x0, y1), vec2(x0, y0 + cut)];
        for i in 0..p.len() {
            self.line(p[i], p[(i + 1) % p.len()], w, c);
        }
    }
    /// A plate with round corners, the shape of everything that one can hold in the hand.
    pub fn round(&self, r: Rect, turn: f32, c: Color) {
        let k = turn.min(r.w * 0.5).min(r.h * 0.5);
        let mut p = Vec::with_capacity(32);
        for (n, m) in [vec2(r.x + r.w - k, r.y + k), vec2(r.x + r.w - k, r.y + r.h - k), vec2(r.x + k, r.y + r.h - k), vec2(r.x + k, r.y + k)].into_iter().enumerate() {
            for i in 0..=6 { p.push(m + Vec2::from_angle((n as f32 - 1.0 + i as f32 / 6.0) * std::f32::consts::FRAC_PI_2) * k) }
        }
        self.polygon(&p, c);
    }
    /// Any shape without dents.
    fn polygon(&self, p: &[Vec2], c: Color) {
        let vertices = p.iter().map(|p| Vertex::new2((*p * self.s).extend(0.0), Vec2::ZERO, c)).collect();
        let indices = (1..p.len() as u16 - 1).flat_map(|i| [0, i, i + 1]).collect();
        draw_mesh(&Mesh { vertices, indices, texture: None });
    }
    /// Part of a ring from angle `a` to `b`, in radians, clockwise from the right.
    pub fn arc(&self, c: Vec2, r: f32, wide: f32, a: f32, b: f32, color: Color) {
        let n = ((b - a).abs() * r * 0.16).ceil().clamp(2.0, 72.0) as u16;
        let (mut vertices, mut indices) = (Vec::with_capacity(n as usize * 2 + 2), Vec::with_capacity(n as usize * 6));
        for i in 0..=n {
            let d = Vec2::from_angle(a + (b - a) * i as f32 / n as f32);
            for far in [r - wide * 0.5, r + wide * 0.5] {
                vertices.push(Vertex::new2(((c + d * far) * self.s).extend(0.0), Vec2::ZERO, color));
            }
            if i < n {
                let k = i * 2;
                indices.extend([k, k + 1, k + 2, k + 2, k + 1, k + 3]);
            }
        }
        draw_mesh(&Mesh { vertices, indices, texture: None });
    }
    /// A gauge bent around a point: a dim track in short pieces, and the filled part from `a` towards `b`.
    pub fn dial(&self, c: Vec2, r: f32, wide: f32, (a, b): (f32, f32), k: f32, color: Color) {
        self.arc(c, r, wide, a, b, fade(color, 0.17));
        let k = k.clamp(0.0, 1.0);
        if k > 0.004 {
            self.arc(c, r, wide, a, a + (b - a) * k, fade(color, 0.92));
        }
        // Marks at every quarter
        for i in 0..=4 {
            let d = Vec2::from_angle(a + (b - a) * i as f32 * 0.25);
            self.line(c + d * (r - wide * 0.5 - 1.0), c + d * (r + wide * 0.5 + 1.0), 0.8, fade(color, 0.5));
        }
    }
    /// A slice of a ring that works as a button. The look only; see `on_slice`.
    #[allow(clippy::too_many_arguments)]
    pub fn slice(&self, c: Vec2, (near, far): (f32, f32), (a, b): (f32, f32), icon: &str, label: &str, color: Color, on: bool, ready: f32) {
        let (mid, wide) = ((near + far) * 0.5, far - near);
        // The gap has the same width everywhere
        let gap = 1.6 / mid;
        let (a, b) = (a + gap, b - gap);
        self.arc(c, mid, wide, a, b, fade(BACK, 0.62));
        self.arc(c, mid, wide, a, b, fade(color, if on { 0.34 } else { 0.10 }));
        self.arc(c, far, 1.3, a, b, fade(color, 0.75));
        self.arc(c, near, 0.8, a, b, fade(color, 0.35));
        if ready > 0.0 {
            self.arc(c, far - 2.6, 2.6, a, a + (b - a) * ready.min(1.0), color);
        }
        let p = c + Vec2::from_angle((a + b) * 0.5) * mid;
        let pic = wide * if label.is_empty() { 0.56 } else { 0.44 };
        self.icon(icon, p - vec2(0.0, if label.is_empty() { 0.0 } else { wide * 0.13 }), pic, INK);
        if !label.is_empty() {
            // Wide enough for the word, never wider than the slice
            let room = ((b - a) * mid).max(wide) * 0.94;
            let size = (wide * 0.27).clamp(8.0, 11.5);
            self.text(label, p.x, p.y + wide * 0.26, size * (room / self.width(label, size)).min(1.0), fade(INK, 0.9), Align::Center);
        }
    }

    pub fn line(&self, a: Vec2, b: Vec2, w: f32, c: Color) {
        draw_line(a.x * self.s, a.y * self.s, b.x * self.s, b.y * self.s, w * self.s, c);
    }
    pub fn disc(&self, c: Vec2, r: f32, color: Color) {
        draw_poly(c.x * self.s, c.y * self.s, 40, r * self.s, 0.0, color);
    }
    pub fn circle(&self, c: Vec2, r: f32, w: f32, color: Color) {
        draw_poly_lines(c.x * self.s, c.y * self.s, 40, r * self.s, 0.0, w * self.s, color);
    }
    pub fn triangle(&self, a: Vec2, b: Vec2, c: Vec2, color: Color) {
        draw_triangle(a * self.s, b * self.s, c * self.s, color);
    }

    pub fn panel(&self, r: Rect) {
        self.plate(r, 10.0, BACK);
        self.rim(r, 10.0, 1.0, fade(TEAL, 0.30));
        // Bright marks at the cut corners
        self.line(vec2(r.x, r.y + 10.0), vec2(r.x + 10.0, r.y), 2.0, TEAL);
        self.line(vec2(r.x + r.w, r.y + r.h - 10.0), vec2(r.x + r.w - 10.0, r.y + r.h), 2.0, TEAL);
        self.line(vec2(r.x + 10.0, r.y), vec2(r.x + 34.0, r.y), 1.6, fade(TEAL, 0.8));
        self.line(vec2(r.x + r.w - 10.0, r.y + r.h), vec2(r.x + r.w - 34.0, r.y + r.h), 1.6, fade(TEAL, 0.8));
    }

    pub fn bar(&self, r: Rect, k: f32, c: Color) {
        self.fill(r, fade(c, 0.16));
        self.fill(Rect::new(r.x, r.y, r.w * k.clamp(0.0, 1.0), r.h), c);
    }

    pub fn button(&mut self, r: Rect, label: &str, on: bool, enabled: bool) -> bool {
        let c = if !enabled { fade(DIM, 0.45) } else if on { AMBER } else { TEAL };
        let cut = (r.h * 0.22).min(8.0);
        self.plate(r, cut, fade(c, if on { 0.24 } else { 0.11 }));
        self.rim(r, cut, 1.0, fade(c, 0.65));
        let size = (r.h * 0.5).min(15.0);
        // Long labels shrink to stay inside the button
        let size = size * ((r.w - 8.0) / self.width(label, size)).min(1.0);
        self.text(label, r.x + r.w * 0.5, r.y + r.h * 0.5, size, if enabled { INK } else { fade(DIM, 0.7) }, Align::Center);
        // Taps on a disabled button are still taken, so that they do not reach what lies below
        self.tapped(r) && enabled
    }

    /// Button with an icon in front of its label.
    pub fn icon_button(&mut self, r: Rect, icon: &str, label: &str, on: bool, enabled: bool) -> bool {
        let hit = self.button(r, "", on, enabled);
        let ink = if enabled { INK } else { fade(DIM, 0.7) };
        let mut size = (r.h * 0.48).min(15.0);
        let pic = r.h.min(36.0) * 0.56;
        size *= ((r.w - pic - 16.0) / self.width(label, size)).min(1.0);
        let left = r.x + (r.w - pic - 6.0 - self.width(label, size)) * 0.5;
        self.icon(icon, vec2(left + pic * 0.5, r.y + r.h * 0.5), pic, if on { AMBER } else { ink });
        self.text(label, left + pic + 6.0, r.y + r.h * 0.5, size, ink, Align::Left);
        hit
    }

    pub fn icon(&self, name: &str, c: Vec2, size: f32, color: Color) {
        let Some(i) = ICONS.iter().position(|n| *n == name) else { return };
        let side = size * self.s;
        let from = Rect::new((i % 16) as f32 * 64.0, (i / 16) as f32 * 64.0, 64.0, 64.0);
        draw_texture_ex(&self.icons, c.x * self.s - side * 0.5, c.y * self.s - side * 0.5, color, DrawTextureParams { dest_size: Some(vec2(side, side)), source: Some(from), ..Default::default() });
    }

    /// Text over several lines. Returns the middle of the line that would come next.
    pub fn wrap(&self, t: &str, x: f32, mut y: f32, w: f32, size: f32, color: Color) -> f32 {
        let mut line = String::new();
        for word in t.split_whitespace() {
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && self.width(&longer, size) > w {
                self.text(&line, x, y, size, color, Align::Left);
                y += size * 1.25;
                line = word.to_string();
            } else {
                line = longer;
            }
        }
        self.text(&line, x, y, size, color, Align::Left);
        y + size * 1.25
    }

    /// Round button for a thumb. `ready` fills an arc along its edge.
    pub fn knob(&self, c: Vec2, r: f32, icon: &str, label: &str, color: Color, held: bool, ready: f32) {
        self.disc(c, r, fade(BACK, 0.6));
        self.disc(c, r, fade(color, if held { 0.42 } else { 0.15 }));
        self.circle(c, r, 1.2, fade(color, 0.35));
        let n = (32.0 * ready.clamp(0.0, 1.0)) as i32;
        let at = |i: i32| c + Vec2::from_angle(i as f32 / 32.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2) * r;
        for i in 0..n {
            self.line(at(i), at(i + 1), 2.0, color);
        }
        self.icon(icon, c - vec2(0.0, r * 0.16), r * 0.95, INK);
        let size = 11.0f32.min(r * 0.42);
        self.text(label, c.x, c.y + r * 0.56, size * ((r * 1.45) / self.width(label, size)).min(1.0), fade(INK, 0.85), Align::Center);
    }
}

impl Default for Ui {
    fn default() -> Self {
        Ui::new()
    }
}

/// Number with commas between the thousands.
pub fn thousands(n: i64) -> String {
    let d = n.abs().to_string();
    let mut s = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i) % 3 == 0 {
            s.push(',');
        }
        s.push(c);
    }
    if n < 0 { format!("-{s}") } else { s }
}

/// Metres and kilometres nearby, astronomical units between planets.
pub fn distance(d: f64) -> String {
    let km = d / 1000.0;
    if d < 1000.0 { format!("{d:.0} m") } else if km < 100.0 { format!("{km:.1} km") } else if km < 7_500_000.0 { format!("{} km", thousands(km.round() as i64)) } else {
        let au = d / crate::galaxy::AU;
        if au < 10.0 { format!("{au:.2} AU") } else { format!("{} AU", thousands(au.round() as i64)) }
    }
}

/// Speed in ordinary flight and in supercruise.
pub fn speed(v: f64) -> String {
    let c = v / 299_792_458.0;
    if v < 10_000.0 { format!("{v:.0} m/s") } else if c < 0.1 { format!("{} km/s", thousands((v / 1000.0).round() as i64)) } else { format!("{c:.1} c") }
}

/// Light years with a sensible number of digits.
pub fn light_years(ly: f32) -> String {
    if ly < 100.0 { format!("{ly:.1} ly") } else { format!("{} ly", thousands(ly.round() as i64)) }
}
