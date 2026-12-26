//! Faces of people on the screen. They are mixed on another thread when somebody first appears, and kept for a while.

use crate::people::Person;
use crate::portrait::{compose, talk, Parts};
use crate::render::upload;
use crate::ui::{fade, Align, Ui, BACK, DIM, TEAL};
use macroquad::prelude::*;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

const SIZE: usize = 224;
/// About 1 MB per person on the graphics chip.
const KEEP: usize = 16;

type Key = (u64, u8, u8);
type Mixed = (Key, [Vec<u8>; 3]);

#[derive(Default)]
pub struct Faces {
    work: Option<(Sender<Person>, Receiver<Mixed>)>,
    asked: Vec<Key>,
    /// Quiet, speaking and with closed eyes. The one used last is at the end.
    ready: Vec<(Key, [Texture2D; 3])>,
}

fn key(p: &Person) -> Key {
    (p.seed, p.faction as u8, p.role as u8)
}

impl Faces {
    fn ask(&mut self, p: &Person) {
        if self.asked.contains(&key(p)) {
            return;
        }
        let sent = self.work.as_ref().is_some_and(|w| w.0.send(p.clone()).is_ok());
        if !sent {
            let (tx, inbox) = channel::<Person>();
            let (outbox, rx) = channel();
            std::thread::spawn(move || {
                // The parts take 16 MB, so they go away when nobody new appears for a while
                let mut parts = None;
                while let Ok(p) = inbox.recv_timeout(Duration::from_secs(25)) {
                    let parts = parts.get_or_insert_with(Parts::load);
                    let faces = [compose(parts, &p, SIZE), talk(parts, &p, SIZE, true, false), talk(parts, &p, SIZE, false, true)];
                    if outbox.send((key(&p), faces)).is_err() {
                        break;
                    }
                }
            });
            let _ = tx.send(p.clone());
            // Whoever was lost with the old worker will be asked for again
            self.asked.clear();
            self.work = Some((tx, rx));
        }
        self.asked.push(key(p));
    }
    pub fn busy(&self) -> bool {
        !self.asked.is_empty()
    }
    fn collect(&mut self) {
        while let Some((k, px)) = self.work.as_ref().and_then(|w| w.1.try_recv().ok()) {
            self.asked.retain(|a| *a != k);
            if self.ready.len() >= KEEP {
                self.ready.remove(0);
            }
            self.ready.push((k, px.map(|p| upload(SIZE, &p))));
        }
    }
    fn get(&mut self, p: &Person) -> Option<[Texture2D; 3]> {
        self.collect();
        match self.ready.iter().position(|r| r.0 == key(p)) {
            Some(i) => {
                let r = self.ready.remove(i);
                let t = r.1.clone();
                self.ready.push(r);
                Some(t)
            }
            None => {
                self.ask(p);
                None
            }
        }
    }
}

/// A person in a frame of their colours. `speaks` moves the mouth.
pub fn face(ui: &mut Ui, p: &Person, at: Rect, speaks: bool) {
    let c = p.faction.color();
    let color = Color::new(c[0], c[1], c[2], 1.0);
    let pictures = ui.faces.get(p);
    ui.fill(at, Color { a: 1.0, ..BACK });
    match pictures {
        Some(t) => {
            let time = get_time() + (p.seed & 1023) as f64 * 0.013;
            let i = if speaks && (time * 7.0).sin() + (time * 11.3).sin() > 0.15 { 1 } else if time % 4.3 < 0.13 { 2 } else { 0 };
            draw_texture_ex(&t[i], at.x * ui.s, at.y * ui.s, WHITE, DrawTextureParams { dest_size: Some(vec2(at.w, at.h) * ui.s), ..Default::default() });
        }
        None => {
            ui.icon("comms", vec2(at.x + at.w * 0.5, at.y + at.h * 0.5), at.w * 0.4, fade(color, 0.5));
            if at.w > 70.0 {
                ui.text("Receiving", at.x + at.w * 0.5, at.y + at.h * 0.82, 10.0, DIM, Align::Center);
            }
        }
    }
    ui.frame(at, fade(if speaks { color } else { TEAL }, 0.6));
}
