//! Picture quality by RAM, frame meter, and a benchmark for comparing phones.

use crate::game::Game;

#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Level { Low, Mid, High }

#[derive(Clone, Copy, Debug)]
pub struct Quality {
    pub level: Level,
    /// Height of the world picture in pixels. Smaller than the screen means that it is enlarged.
    pub height: f32,
    /// Widest atlas and planet pictures.
    pub atlas: usize,
    pub planet: usize,
    pub particles: usize,
    pub stars: f32,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Low, Level::Mid, Level::High];
    pub fn name(self) -> &'static str {
        ["Low", "Medium", "High"][self as usize]
    }
    pub fn quality(self) -> Quality {
        match self {
            Level::Low => Quality { level: self, height: 540.0, atlas: 1024, planet: 256, particles: 160, stars: 0.5 },
            Level::Mid => Quality { level: self, height: 720.0, atlas: 2048, planet: 256, particles: 400, stars: 0.8 },
            Level::High => Quality { level: self, height: 1440.0, atlas: 2048, planet: 512, particles: 900, stars: 1.0 },
        }
    }
    pub fn lower(self) -> Option<Level> {
        match self {
            Level::Low => None,
            Level::Mid => Some(Level::Low),
            Level::High => Some(Level::Mid),
        }
    }
    /// A "3 GB" phone reports about 2.7 to 2.9 GB, because the hardware keeps a part for itself.
    pub fn for_ram(mb: u32) -> Level {
        match mb {
            0..=3300 => Level::Low,
            3301..=6600 => Level::Mid,
            _ => Level::High,
        }
    }
}

fn proc_mb(path: &str, key: &str) -> u32 {
    std::fs::read_to_string(path).ok()
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix(key)?.split_whitespace().next()?.parse::<u32>().ok()))
        .unwrap_or(0) / 1024
}
pub fn ram_mb() -> u32 {
    proc_mb("/proc/meminfo", "MemTotal:")
}
pub fn used_mb() -> u32 {
    proc_mb("/proc/self/status", "VmRSS:")
}
fn peak_mb() -> u32 {
    proc_mb("/proc/self/status", "VmHWM:")
}
pub fn device() -> String {
    std::env::var("ORBIX_DEVICE").unwrap_or_else(|_| "Computer".into())
}

/// Average FPS, and FPS of the slowest 1% of frames.
pub fn summary(times: &[f32]) -> (f32, f32) {
    if times.is_empty() {
        return (0.0, 0.0);
    }
    let mut t = times.to_vec();
    t.sort_by(|a, b| b.total_cmp(a));
    let worst = &t[..t.len().div_ceil(100)];
    (t.len() as f32 / t.iter().sum::<f32>(), worst.len() as f32 / worst.iter().sum::<f32>())
}

pub struct Meter { times: [f32; 120], at: usize, pub cpu: f32, pub used: u32, slow: f32 }

impl Default for Meter {
    fn default() -> Self {
        Meter { times: [1.0 / 60.0; 120], at: 0, cpu: 0.0, used: 0, slow: 0.0 }
    }
}

impl Meter {
    /// `cpu` is the working time of the previous frame, without waiting for the screen.
    pub fn tick(&mut self, dt: f32, cpu: f32) {
        self.times[self.at % 120] = dt.clamp(0.0001, 1.0);
        self.cpu += (cpu * 1000.0 - self.cpu) * 0.05;
        if self.at % 120 == 0 {
            self.used = used_mb();
        }
        self.at += 1;
    }
    pub fn fps(&self) -> (f32, f32) {
        summary(&self.times)
    }
    /// `true` when the game has stuttered for four seconds in a row and quality should go down.
    pub fn struggling(&mut self, dt: f32) -> bool {
        self.slow = if self.fps().0 < 45.0 { self.slow + dt.min(0.1) } else { 0.0 };
        let yes = self.slow > 4.0;
        if yes {
            self.slow = 0.0;
        }
        yes
    }
}

/// Benchmark stages: name and number of ships.
pub const STAGES: [(&str, usize); 3] = [("Calm", 8), ("Battle", 40), ("Stress", 150)];
const WARMUP: f32 = 1.5;
const LENGTH: f32 = 10.0;

pub struct Bench { pub game: Game, pub stage: usize, pub clock: f32, times: Vec<f32>, cpu: f32, rows: Vec<String>, lows: Vec<f32> }

impl Default for Bench {
    fn default() -> Self {
        Bench { game: Game::bench(STAGES[0].1), stage: 0, clock: 0.0, times: vec![], cpu: 0.0, rows: vec![], lows: vec![] }
    }
}

impl Bench {
    pub fn at(stage: usize) -> Bench {
        Bench { game: Game::bench(STAGES[stage].1), stage, ..Bench::default() }
    }
    /// `true` when all stages are done.
    pub fn tick(&mut self, dt: f32, cpu: f32) -> bool {
        self.clock += dt;
        if self.clock > WARMUP {
            self.times.push(dt.max(0.0001));
            self.cpu += cpu;
        }
        if self.clock < WARMUP + LENGTH {
            return false;
        }
        let (avg, low) = summary(&self.times);
        let (name, ships) = STAGES[self.stage];
        self.rows.push(format!("{name}, {ships} ships: {avg:.0} FPS, lowest {low:.0}, CPU {:.1} ms", self.cpu / self.times.len().max(1) as f32 * 1000.0));
        self.lows.push(low);
        self.times.clear();
        (self.cpu, self.clock) = (0.0, 0.0);
        self.stage += 1;
        match STAGES.get(self.stage) {
            Some(s) => {
                self.game = Game::bench(s.1);
                false
            }
            None => true,
        }
    }
    pub fn progress(&self) -> f32 {
        (self.stage as f32 + self.clock / (WARMUP + LENGTH)) / STAGES.len() as f32
    }
    pub fn report(&self, screen: (f32, f32), world: (f32, f32), level: Level, gpu: &str) -> Report {
        let mut lines = vec![
            format!("Orbix {} phone test", env!("CARGO_PKG_VERSION")),
            device(),
            format!("RAM {} MB, GPU {gpu}", ram_mb()),
            format!("Screen {:.0}x{:.0}, world {:.0}x{:.0}, quality {}", screen.0, screen.1, world.0, world.1, level.name()),
        ];
        lines.extend(self.rows.iter().cloned());
        lines.push(format!("Peak memory {} MB", peak_mb()));
        // Ordinary fights are much smaller than the Battle stage, so that stage decides
        let low = self.lows.get(1).copied().unwrap_or(0.0);
        let verdict = if low >= 50.0 { "Smooth" } else if low >= 28.0 { "Playable" } else if level > Level::Low { "Slow, lower the quality" } else { "Slow, needs optimising" };
        Report { lines, verdict }
    }
}

pub struct Report { pub lines: Vec<String>, pub verdict: &'static str }

impl Report {
    pub fn text(&self) -> String {
        format!("{}\nResult: {}", self.lines.join("\n"), self.verdict)
    }
}
