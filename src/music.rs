//! Which music should be playing. Java asks for it four times a second and fades between the tracks (see MainActivity).
//! Android streams the files, so even long tracks cost almost no memory. On a computer the game is silent.

use crate::game::{hostile, Game, Mode};
use crate::ship::Team;
use std::sync::atomic::{AtomicI32, Ordering};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Track { Off = -1, Title = 0, Cruise = 1, Station = 2, Combat = 3 }

/// Short sounds over the music: something needs attention, or something has arrived.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cue { Chime = 1, Alarm = 2 }

/// The kind of the last sound in the lowest two bits, and above them how many there have been, so that Java hears each once.
static RUNG: AtomicI32 = AtomicI32::new(0);

pub fn ring(c: Cue) {
    let n = (RUNG.load(Ordering::Relaxed) >> 2).wrapping_add(1) & 0xFFFF;
    RUNG.store(n << 2 | c as i32, Ordering::Relaxed);
}

static WANTED: AtomicI32 = AtomicI32::new(Track::Off as i32);

pub fn play(t: Track) {
    WANTED.store(t as i32, Ordering::Relaxed);
}

/// Music for the situation. `calm` counts the seconds since the last danger, so that it does not flicker.
pub fn choose(g: &Game, calm: &mut f32, dt: f32) -> Track {
    let me = g.me();
    let hand = g.deck.as_ref().is_some_and(|d| d.fray.foes() > 0) || g.land.as_ref().is_some_and(|l| l.fray.foes() > 0);
    let danger = hand || g.mode == Mode::Normal && (me.quiet < 3.0 || g.ships[1..].iter().any(|s| hostile(s.team, Team::Player, g.bounty > 0) && s.pos.distance(me.pos) < 9000.0));
    *calm = if danger { 0.0 } else { *calm + dt };
    match g.mode {
        Mode::Docked(_) => Track::Station,
        Mode::Normal | Mode::Cruise | Mode::Roam | Mode::Surface(_) if *calm < 6.0 => Track::Combat,
        _ => Track::Cruise,
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_com_orbix_game_MainActivity_cue(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void) -> i32 {
    RUNG.load(Ordering::Relaxed)
}
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_com_orbix_game_MainActivity_track(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void) -> i32 {
    WANTED.load(Ordering::Relaxed)
}
