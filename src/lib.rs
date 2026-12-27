//! Orbix: a 2D space sim. Trade, fight and explore the real Milky Way.

pub mod app;
pub mod arcade;
pub mod arms;
pub mod art;
pub mod atlas;
pub mod career;
pub mod city;
pub mod comms;
pub mod contacts;
pub mod deck;
pub mod decks;
pub mod device;
pub mod economy;
pub mod events;
pub mod faces;
pub mod fight;
pub mod fit;
pub mod galaxy;
pub mod game;
pub mod ground;
pub mod hall;
pub mod hud;
pub mod indoors;
pub mod kinds;
pub mod land;
pub mod machines;
pub mod menu;
pub mod mind;
pub mod missions;
pub mod music;
pub mod people;
pub mod perf;
pub mod physics;
pub mod plan;
pub mod port;
pub mod portrait;
pub mod portrait_parts;
pub mod radio;
pub mod regions;
pub mod render;
pub mod rng;
pub mod roam;
pub mod save;
pub mod shape;
pub mod ship;
pub mod sky;
pub mod social;
pub mod soil;
pub mod streets;
pub mod tour;
pub mod talk;
pub mod ui;
pub mod voyage;
pub mod world;

pub fn start() {
    macroquad::Window::from_config(app::config(), app::run());
}

/// Called by miniquad from Java on Android.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn quad_main() {
    start();
}
