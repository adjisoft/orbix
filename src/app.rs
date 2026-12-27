//! Main loop: joins the game, the pictures and the screens.

use crate::game::{Event, Game, Input, Mode};
use crate::hud::{self, Action, Controls};
use crate::menu::{self, After, Go, Map, Pick, ShipView, Station, SystemView};
use crate::music::{self, Cue, Track};
use crate::perf::{self, Bench, Level, Meter, Report};
use crate::render::Render;
use crate::save;
use crate::tour::Tour;
use crate::ui::*;
use crate::world::{ground_below, PlanView, WorldView};
use macroquad::miniquad;
use macroquad::prelude::*;

pub fn config() -> Conf {
    // ORBIX_SIZE=2400x1080 imitates a phone screen when checking on a computer
    let size = std::env::var("ORBIX_SIZE").ok().and_then(|s| s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))));
    let (window_width, window_height) = size.unwrap_or((1280, 720));
    Conf { window_title: "Orbix".into(), window_width, window_height, fullscreen: cfg!(target_os = "android"), ..Default::default() }
}

pub enum Screen { Title, Confirm, Credits, Play, System(SystemView), Galaxy(Box<Map>), World(Box<WorldView>), Plan(PlanView), Ship(ShipView), Bench(Box<Bench>), Report(Report) }

fn gpu_name() -> String {
    // SAFETY: the GL context is active while `run` runs; the result is a static string of the driver
    unsafe {
        let p = miniquad::gl::glGetString(0x1F01);
        if p.is_null() { "?".into() } else { std::ffi::CStr::from_ptr(p.cast()).to_string_lossy().chars().take(48).collect() }
    }
}

/// Changes whenever something worth keeping happened in a dock.
fn mark(g: &Game) -> (i64, usize, usize, usize, i64) {
    (g.credits, g.life.missions.len(), g.life.crew.officers.len(), g.life.spares.len(), g.bounty)
}

/// Settings: picture quality (`None` picks it by RAM) and whether music plays.
fn load_settings() -> (Option<Level>, bool) {
    let s = std::fs::read_to_string(save::dir().join("orbix.set")).unwrap_or_default();
    (Level::ALL.into_iter().find(|l| s.lines().next() == Some(l.name())), !s.contains("music off"))
}
fn store_settings(l: Option<Level>, music: bool) {
    let s = format!("{}\nmusic {}\n", l.map_or("Auto", Level::name), if music { "on" } else { "off" });
    if let Err(e) = std::fs::write(save::dir().join("orbix.set"), s) {
        error!("Settings were not saved: {}", e);
    }
}

pub async fn run() {
    simulate_mouse_with_touch(false);
    // Two frames, so that the name really shows before the pictures are unpacked
    for _ in 0..2 {
        clear_background(Color::new(0.02, 0.04, 0.07, 1.0));
        draw_text("ORBIX", 40.0, screen_height() - 40.0, 40.0, AMBER);
        next_frame().await;
    }
    let gpu = gpu_name();
    let mut tour = Tour::from_env();
    let (mut choice, mut tunes) = load_settings();
    let mut calm = 99.0;
    let mut level = choice.unwrap_or(Level::for_ram(perf::ram_mb()));
    let mut ui = Ui::new();
    let mut render = Render::new(level.quality());
    let loaded = save::load();
    let mut saved = loaded.is_some();
    let mut game = loaded.unwrap_or_else(|| Game::start(if tour.is_some() { 1 } else { miniquad::date::now().to_bits() }));
    let mut screen = Screen::Title;
    let mut controls = Controls::default();
    controls.gear = crate::device::Gear::load();
    controls.gear.quiet = tour.is_some();
    controls.throttle = 1.0;
    let mut station = Station::default();
    let mut meter = Meter::default();
    let mut stats = false;
    let mut cpu = 0.0;
    let mut later = Action::None;

    loop {
        let real = get_frame_time();
        let began = miniquad::date::now();
        // Time must not leap after the app was paused
        let dt = real.min(0.1);
        meter.tick(real, cpu);
        ui.begin();
        if let Some(t) = &mut tour {
            t.drive(&mut game, &mut screen, &mut stats, &mut station, &mut controls);
        }

        let mut next = None;
        render.aside = if matches!(screen, Screen::Title | Screen::Confirm | Screen::Credits) { 0.22 } else { 0.0 };
        match &mut screen {
            Screen::Play => {
                let was = game.mode;
                let docked = menu::docked(&game);
                // A page of the station covers everything else
                let panel = docked && station.open;
                if !panel && ui.tapped(fps_place(&ui)) || is_key_pressed(KeyCode::F3) {
                    stats = !stats;
                }
                let mut asked = Action::None;
                // The world waits for the answer to a story
                let waits = game.life.story.is_some() || game.life.tale.is_some() || game.incident.is_some();
                render.near = controls.near;
                if panel {
                    game.update(&Input::default(), dt);
                } else if !waits {
                    let (mut input, action) = controls.read(&mut ui, &mut game, &render);
                    if let Some(t) = &tour {
                        t.pilot(&mut input);
                    }
                    game.update(&input, dt);
                    if !menu::docked(&game) || matches!(was, Mode::Docked(a) if game.mode != Mode::Docked(a)) {
                        station.open = false;
                    }
                    asked = action;
                }
                // The computer may have been asked in the last frame
                let action = if asked == Action::None { std::mem::replace(&mut later, Action::None) } else { asked };
                {
                    match action {
                        Action::Nav => next = Some(Screen::System(SystemView::new(&game))),
                        Action::Map => next = Some(Screen::Galaxy(Box::new(Map::new(&game)))),
                        Action::Ship => next = Some(Screen::Ship(ShipView::default())),
                        Action::Page(i) => next = Some(Screen::Ship(ShipView::at(i))),
                        Action::Panel(i) => station.show(i),
                        Action::World => match ground_below(&game) {
                            Some(i) => next = Some(Screen::World(Box::new(WorldView::new(&game, i)))),
                            None => game.say("No world with solid ground is known here"),
                        },
                        Action::Plan => next = Some(Screen::Plan(PlanView::new(&game))),
                        Action::None => {}
                    }
                }
                // The throttle follows the new way of flying
                match (was, game.mode) {
                    (Mode::Cruise | Mode::Roam | Mode::Docked(_) | Mode::Surface(_) | Mode::Trek(_), Mode::Normal) => controls.throttle = 0.5,
                    (a, b @ (Mode::Cruise | Mode::Roam)) if a != b => controls.throttle = 1.0,
                    _ => {}
                }
                let events = std::mem::take(&mut game.events);
                if game.deck.is_none() {
                    controls.room = None;
                }
                if events.iter().any(|e| matches!(e, Event::Choose)) {
                    next = Some(Screen::System(SystemView::new(&game)));
                }
                if let Some(c) = events.iter().rev().find_map(|e| match e { Event::Alarm => Some(Cue::Alarm), Event::Chime => Some(Cue::Chime), _ => None }) {
                    music::ring(c);
                }
                if events.iter().any(|e| matches!(e, Event::Arrived | Event::Dropped)) {
                    render.snap();
                }
                if events.iter().any(|e| matches!(e, Event::Save)) {
                    saved = true;
                    if tour.is_none() {
                        if let Err(e) = save::store(&game) {
                            game.say(format!("Could not save: {e}"));
                        }
                    }
                }
                render.world(&game, &events, if waits { 0.0 } else { dt });
                if menu::docked(&game) && station.open {
                    let before = mark(&game);
                    next = go(station.draw(&mut ui, &mut game, &render), &game, false);
                    if mark(&game) != before {
                        game.events.push(Event::Save);
                    }
                } else {
                    hud::draw(&mut ui, &mut game, &render, &controls);
                    if game.mode == Mode::Normal && !waits && !controls.gear.open {
                        hud::radio(&mut ui, &mut game);
                    }
                    if !waits && matches!(game.mode, Mode::Dead(_) | Mode::Hyper { .. } | Mode::Descent { .. }) { controls.gear.open = false }
                    if !waits { later = controls.device(&mut ui, &mut game, dt) }
                }
                if !hud::story(&mut ui, &mut game) && !hud::incident(&mut ui, &mut game) {
                    hud::banner(&mut ui, &mut game);
                }
                if choice.is_none() && tour.is_none() && meter.struggling(real) {
                    if let Some(l) = level.lower() {
                        level = l;
                        render.quality = l.quality();
                        game.say(format!("Picture quality lowered to {} for smoother play", l.name()));
                    }
                }
            }
            Screen::Title | Screen::Confirm | Screen::Credits => {
                render.world(&game, &[], dt);
                if matches!(screen, Screen::Credits) {
                    if menu::credits(&mut ui) {
                        next = Some(Screen::Title);
                    }
                } else if matches!(screen, Screen::Confirm) {
                    match menu::confirm(&mut ui, "Erase your progress and start over?", "Erase") {
                        Some(true) => {
                            // Every pilot meets a slightly different Galaxy
                            game = Game::start(miniquad::date::now().to_bits());
                            next = Some(Screen::Play);
                        }
                        Some(false) => next = Some(Screen::Title),
                        None => {}
                    }
                } else {
                    match menu::title(&mut ui, saved, choice.is_none(), level, tunes) {
                        Pick::Play => next = Some(Screen::Play),
                        Pick::Reset => next = Some(Screen::Confirm),
                        Pick::Bench => next = Some(Screen::Bench(Box::default())),
                        Pick::Quality => {
                            choice = match choice {
                                None => Some(Level::Low),
                                Some(Level::Low) => Some(Level::Mid),
                                Some(Level::Mid) => Some(Level::High),
                                Some(Level::High) => None,
                            };
                            level = choice.unwrap_or(Level::for_ram(perf::ram_mb()));
                            render.quality = level.quality();
                            store_settings(choice, tunes);
                        }
                        Pick::Music => {
                            tunes = !tunes;
                            store_settings(choice, tunes);
                        }
                        Pick::Credits => next = Some(Screen::Credits),
                        Pick::None => {}
                    }
                }
            }
            Screen::System(view) => {
                render.world(&game, &[], 0.0);
                next = go(view.draw(&mut ui, &mut game, &mut render), &game, true);
            }
            Screen::Galaxy(map) => {
                clear_background(BLACK);
                next = go(map.draw(&mut ui, &mut game, &render), &game, true);
            }
            Screen::World(view) => {
                render.world(&game, &[], 0.0);
                next = go(view.draw(&mut ui, &mut game, &mut render), &game, true);
            }
            Screen::Plan(view) => {
                render.world(&game, &[], 0.0);
                next = go(view.draw(&mut ui, &mut game), &game, true);
            }
            Screen::Ship(view) => {
                render.world(&game, &[], 0.0);
                if view.draw(&mut ui, &mut game, &render) {
                    next = Some(Screen::Play);
                }
            }
            Screen::Bench(b) => {
                b.game.update(&Input::default(), dt);
                let events = std::mem::take(&mut b.game.events);
                render.world(&b.game, &events, dt);
                let (name, ships) = perf::STAGES[b.stage];
                ui.panel(Rect::new(ui.pad, 10.0, 260.0, 62.0));
                ui.text(&format!("{}: {} ships", name, ships), ui.pad + 14.0, 28.0, 18.0, INK, Align::Left);
                ui.text(&format!("{:.0} FPS, quality {}", meter.fps().0, level.name()), ui.pad + 14.0, 48.0, 14.0, DIM, Align::Left);
                ui.bar(Rect::new(ui.pad + 14.0, 60.0, 232.0, 4.0), b.progress(), AMBER);
                if b.tick(real, cpu) {
                    let r = b.report((screen_width(), screen_height()), render.size.into(), level, &gpu);
                    if let Err(e) = std::fs::write(save::dir().join("orbix-test.txt"), r.text()) {
                        error!("Test report was not saved: {}", e);
                    }
                    next = Some(Screen::Report(r));
                }
            }
            Screen::Report(r) => {
                render.world(&game, &[], dt);
                match menu::report(&mut ui, r) {
                    // On Android, MainActivity opens the share sheet as well
                    After::Share => miniquad::window::clipboard_set(&r.text()),
                    After::Close => next = Some(Screen::Title),
                    After::Stay => {}
                }
            }
        }
        music::play(match &screen {
            _ if !tunes => Track::Off,
            Screen::Play | Screen::System(_) | Screen::Galaxy(_) | Screen::Ship(_) | Screen::World(_) | Screen::Plan(_) => music::choose(&game, &mut calm, dt),
            Screen::Bench(_) => Track::Combat,
            _ => Track::Title,
        });
        if matches!(screen, Screen::Play) && (stats || !(menu::docked(&game) && station.open)) {
            draw_meter(&ui, &meter, &render, level, &gpu, stats);
        }
        if let Some(s) = next {
            screen = s;
        }
        cpu = (miniquad::date::now() - began) as f32;
        if tour.as_mut().is_some_and(|t| t.shoot(render.loading() || ui.faces.busy(), &screen)) {
            break;
        }
        next_frame().await;
    }
}

/// Where a screen leads. A map that is closed returns to the flight or to the dock.
fn go(to: Go, g: &Game, map: bool) -> Option<Screen> {
    match to {
        Go::Stay => None,
        Go::Close => map.then_some(Screen::Play),
        Go::Galaxy => Some(Screen::Galaxy(Box::new(Map::new(g)))),
        Go::World(i) => Some(Screen::World(Box::new(WorldView::new(g, i)))),
        Go::Plan => Some(Screen::Plan(PlanView::new(g))),
        Go::System(i) => Some(Screen::System(SystemView::of(g, i))),
    }
}

/// The frame rate stands small in the lower left corner, and opens the meter.
fn fps_place(ui: &Ui) -> Rect {
    Rect::new(ui.pad - 8.0, ui.h - 24.0, 54.0, 24.0)
}

fn draw_meter(ui: &Ui, m: &Meter, r: &Render, level: Level, gpu: &str, open: bool) {
    let (avg, low) = m.fps();
    let place = fps_place(ui);
    let (x, y) = (place.x + 8.0, ui.h - 9.0);
    if !open {
        ui.text(&format!("{avg:.0} FPS"), x, y, 10.0, if avg < 28.0 { ALERT } else { fade(DIM, 0.8) }, Align::Left);
        return;
    }
    let rows = [
        format!("{avg:.0} FPS, lowest {low:.0}"),
        format!("CPU {:.1} ms, memory {} MB", m.cpu, m.used),
        format!("{:.0}x{:.0} to {:.0}x{:.0}, {}", r.size.x, r.size.y, screen_width(), screen_height(), level.name()),
        gpu.to_string(),
    ];
    let w = rows.iter().map(|s| ui.width(s, 13.0)).fold(0.0, f32::max) + 20.0;
    let left = ui.pad;
    ui.panel(Rect::new(left, 62.0, w, 72.0));
    for (i, s) in rows.iter().enumerate() {
        ui.text(s, left + 10.0, 73.0 + i as f32 * 16.5, 13.0, INK, Align::Left);
    }
    ui.text("Close", x, y, 11.0, AMBER, Align::Left);
}
