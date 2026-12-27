//! Spielt die Musik in einem eigenen Faden mit eigener Tonausgabe. Erzeugen und Laden dauert
//! je Spur bis zu einer Zehntelsekunde und mehr; hier hält das kein Bild auf.

use crate::audio::{Mood, wav};
use crate::music::{self, LAYERS};
use crate::track::Area;
use quad_snd::{AudioContext, PlaySoundParams, Sound};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

/// Was das Spiel gerade hören will.
#[derive(Clone, Copy, PartialEq)]
pub struct Wish {
    pub area: Area,
    /// Welt, die voraussichtlich folgt und schon vorbereitet wird.
    pub next: Option<Area>,
    pub mood: Mood,
    pub volume: f32,
}

pub struct Jukebox {
    wish: Arc<Mutex<Option<Wish>>>,
}

/// Die drei Spuren einer Welt.
struct Band {
    area: Area,
    layers: [Option<Sound>; LAYERS],
    levels: [f32; LAYERS],
    started: bool,
}

impl Band {
    fn ready(&self) -> bool {
        self.layers.iter().all(Option::is_some)
    }

    fn delete(self, context: &AudioContext) {
        for sound in self.layers.iter().flatten() {
            sound.delete(context);
        }
    }
}

/// Mehr Welten zugleich lohnen den Speicher nicht: Eine belegt gut 60 MB.
const MOST_BANDS: usize = 3;

impl Jukebox {
    pub fn new() -> Jukebox {
        let wish = Arc::new(Mutex::new(None));
        let shared = Arc::downgrade(&wish);
        thread::spawn(move || {
            let mut player = None;
            let mut last = Instant::now();
            // Endet, sobald das Spiel den Musikspieler fallen lässt.
            while let Some(shared) = shared.upgrade() {
                let wish: Option<Wish> = shared.lock().map_or(None, |w| *w);
                drop(shared);
                let dt = last.elapsed().as_secs_f32().min(0.1);
                last = Instant::now();
                // Ohne Lautstärke wird nichts erzeugt und nichts im Speicher gehalten.
                match wish.filter(|w| w.volume > 0.0) {
                    Some(wish) => player.get_or_insert_with(Player::new).update(&wish, dt),
                    None => {
                        if let Some(player) = &mut player {
                            player.clear();
                        }
                    }
                }
                thread::sleep(Duration::from_millis(15));
            }
        });
        Jukebox { wish }
    }

    pub fn set(&self, wish: Wish) {
        if let Ok(mut shared) = self.wish.lock() {
            *shared = Some(wish);
        }
    }
}

struct Player {
    context: AudioContext,
    sender: mpsc::Sender<(Area, usize, Vec<u8>)>,
    incoming: mpsc::Receiver<(Area, usize, Vec<u8>)>,
    /// Zuletzt gewünschte Welten; ältere werden freigegeben.
    bands: Vec<Band>,
    /// Welt, deren Musik gerade zu hören ist.
    current: Option<Area>,
}

impl Player {
    fn new() -> Player {
        let (sender, incoming) = mpsc::channel();
        Player { context: AudioContext::new(), sender, incoming, bands: Vec::new(), current: None }
    }

    fn clear(&mut self) {
        for band in self.bands.drain(..) {
            band.delete(&self.context);
        }
        self.current = None;
    }

    fn prepare(&mut self, area: Area, wanted: [Option<Area>; 2]) {
        if self.bands.iter().any(|b| b.area == area) {
            return;
        }
        if self.bands.len() >= MOST_BANDS {
            if let Some(old) = self.bands.iter().position(|b| Some(b.area) != self.current && !wanted.contains(&Some(b.area))) {
                self.bands.remove(old).delete(&self.context);
            }
        }
        self.bands.push(Band { area, layers: [const { None }; LAYERS], levels: [0.0; LAYERS], started: false });
        for layer in 0..LAYERS {
            let send = self.sender.clone();
            thread::spawn(move || send.send((area, layer, wav(&music::track(area, layer)))));
        }
    }

    fn update(&mut self, wish: &Wish, dt: f32) {
        let wanted = [Some(wish.area), wish.next];
        for area in wanted.into_iter().flatten() {
            self.prepare(area, wanted);
        }
        if let Ok((area, layer, bytes)) = self.incoming.try_recv() {
            // Nach Stummschalten und Wiedereinschalten kann eine Spur doppelt eintreffen.
            if let Some(slot) = self.bands.iter_mut().find(|b| b.area == area).map(|b| &mut b.layers[layer]).filter(|s| s.is_none()) {
                *slot = Some(Sound::load(&self.context, &bytes));
            }
        }
        // Die alte Welt klingt weiter, bis die neue vollständig ist.
        if self.bands.iter().any(|b| b.area == wish.area && b.ready()) {
            self.current = Some(wish.area);
        }
        let goal = match wish.mood {
            Mood::Menu => [0.85, 0.28, 0.0],
            Mood::Run => [0.45, 0.72, 0.0],
            Mood::Boss => [0.25, 0.0, 0.78],
            Mood::Over => [0.8, 0.0, 0.0],
        };
        for band in &mut self.bands {
            let on = Some(band.area) == self.current;
            if on && !band.started {
                band.started = true;
                for sound in band.layers.iter().flatten() {
                    sound.play(&self.context, PlaySoundParams { looped: true, volume: 0.0 });
                }
            }
            for (i, sound) in band.layers.iter().enumerate() {
                let goal = if on { goal[i] } else { 0.0 };
                band.levels[i] += (goal - band.levels[i]) * (1.0 - (-dt * 2.0).exp());
                if let Some(sound) = sound.as_ref().filter(|_| band.started) {
                    sound.set_volume(&self.context, band.levels[i] * wish.volume);
                }
            }
        }
    }
}
