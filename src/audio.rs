//! Geräusche und die Überblendung der Musik; alles entsteht im Programm.

use crate::music::{self, LAYERS};
use crate::synth::*;
use crate::track::{Area, BossKind};
use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume};
use std::{collections::HashMap, f32::consts::TAU, sync::mpsc, thread};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Cue {
    Yarn,
    Bones,
    Laser,
    Rocket,
    Storm,
    Hit,
    Bark,
    Yelp,
    Meow,
    Hiss,
    Good,
    Bad,
    Power,
    Break,
    Blast,
    Fish,
    Rage,
    Roar,
    /// Stimme eines Bosses, bevor er angreift.
    Growl(BossKind),
    Charge,
    Howl,
    Throw,
    Beam,
    Wave,
    Roll,
    Vanish,
    /// Einschlag eines Bossangriffs.
    Slam,
    Win,
    Lose,
    Click,
    Buy,
    Shield,
}

/// Alle Geräusche in der Reihenfolge, in der sie entstehen: Häufiges zuerst.
fn cues() -> Vec<Cue> {
    use Cue::*;
    let mut list = vec![
        Click, Yarn, Bones, Laser, Rocket, Storm, Hit, Bark, Yelp, Meow, Hiss, Good, Bad, Power, Break, Blast, Fish, Rage, Buy, Shield, Roar, Charge, Howl, Throw, Beam, Wave,
        Roll, Vanish, Slam, Win, Lose,
    ];
    list.push(Growl(BossKind::Alpha));
    list.extend(Area::ALL.map(|a| Growl(a.boss())));
    list
}

/// Tonhöhe, Rauheit und Beigabe der Bossstimmen.
fn throat(kind: BossKind) -> (f32, f32, Extra) {
    match kind {
        BossKind::Alpha => (105.0, 0.35, Extra::None),
        BossKind::Bruno => (62.0, 0.5, Extra::Engine),
        BossKind::Robot => (88.0, 0.2, Extra::Robot),
        BossKind::Poodle => (235.0, 0.2, Extra::None),
        BossKind::Cerberus => (68.0, 0.5, Extra::Chorus),
        BossKind::Miner => (74.0, 0.45, Extra::Stones),
        BossKind::Thunder => (80.0, 0.4, Extra::Thunder),
        BossKind::Admiral => (96.0, 0.25, Extra::Bubbles),
        BossKind::Sputnik => (122.0, 0.2, Extra::Radio),
        BossKind::Magma => (54.0, 0.6, Extra::Thunder),
        BossKind::Dachshund => (175.0, 0.3, Extra::None),
        BossKind::Santa => (84.0, 0.3, Extra::Sleigh),
        BossKind::Doctor => (118.0, 0.45, Extra::Radio),
        BossKind::Nightmare => (58.0, 0.35, Extra::Chorus),
        BossKind::Baron => (92.0, 0.3, Extra::Rattle),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Extra {
    None,
    Engine,
    Robot,
    Chorus,
    Stones,
    Thunder,
    Bubbles,
    Radio,
    Sleigh,
    Rattle,
}

pub fn wav(samples: &[[f32; 2]]) -> Vec<u8> {
    let size = samples.len() as u32 * 4;
    let rate = RATE as u32;
    let mut out = Vec::with_capacity(size as usize + 44);
    out.extend(b"RIFF");
    out.extend((size + 36).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * 4).to_le_bytes());
    out.extend(4u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    for pair in samples {
        for v in pair {
            out.extend(((v.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes());
        }
    }
    out
}

fn effect(cue: Cue) -> Vec<[f32; 2]> {
    let seconds = match cue {
        Cue::Win | Cue::Lose => 2.6,
        Cue::Roar | Cue::Rage | Cue::Blast => 1.7,
        Cue::Growl(_) => 1.1,
        Cue::Charge | Cue::Throw | Cue::Vanish | Cue::Slam => 1.4,
        Cue::Howl | Cue::Beam => 1.7,
        Cue::Roll => 2.2,
        Cue::Wave => 3.0,
        Cue::Power | Cue::Good | Cue::Bad | Cue::Break | Cue::Meow | Cue::Buy | Cue::Hiss => 0.8,
        Cue::Yarn | Cue::Bones | Cue::Laser | Cue::Hit | Cue::Click => 0.18,
        _ => 0.45,
    };
    let seed = cues().iter().position(|c| *c == cue).unwrap_or(0) as u32;
    let mut noise = Noise(seed * 977 + 13);
    let (mut slow, mut slower) = (0.0f32, 0.0f32);
    let mut voice = Voice::new();
    let mut choir = [Voice::new(), Voice::new()];
    // Mitlaufende Phase für Töne mit freiem Verlauf
    let mut turn = 0.0f32;
    let sine = |f: f32, t: f32| (TAU * f * t).sin();
    let square = |f: f32, t: f32| (sine(f, t) * 6.0).tanh();
    let fall = |t: f32, k: f32| (-t * k).exp();
    // Gleitender Ton mit richtiger Phase
    let slide = |from: f32, to: f32, k: f32, t: f32| (TAU * (to * t + (from - to) * (1.0 - (-t * k).exp()) / k)).sin();
    let mut out: Vec<f32> = Vec::with_capacity((seconds * RATE) as usize);
    for i in 0..(seconds * RATE) as usize {
        let t = i as f32 / RATE;
        let n = noise.next();
        slow += (n - slow) * 0.16;
        slower += (n - slower) * 0.03;
        let notes = |list: &[(f32, f32)], k: f32| -> f32 {
            list.iter().filter(|(s, _)| t >= *s).map(|(s, f)| (sine(*f, t - s) + 0.35 * sine(*f * 2.0, t - s) + 0.15 * sine(*f * 3.0, t - s)) * fall(t - s, k)).sum()
        };
        out.push(match cue {
            Cue::Yarn => slide(620.0, 190.0, 30.0, t) * fall(t, 28.0) * 0.5 + slow * fall(t, 60.0) * 0.5,
            Cue::Bones => (n * fall(t, 75.0) * 0.6 + slide(420.0, 120.0, 45.0, t) * fall(t, 38.0) * 0.6).tanh() * 0.7,
            Cue::Laser => slide(2600.0, 420.0, 26.0, t) * fall(t, 20.0) * 0.35 + square(slide(1.0, 0.0, 9.0, t) * 90.0 + 700.0, t) * fall(t, 42.0) * 0.1,
            Cue::Rocket => ((n - slow) * (t * 30.0).min(1.0) * fall(t, 8.0) * 0.4 + slower * fall(t, 9.0) * 2.4).tanh() * 0.7,
            Cue::Storm => (square(118.0, t) * 0.35 + n * 0.5) * if ((t * 331.0).sin() + (t * 773.0).sin()) > -0.2 { 1.0 } else { 0.15 } * fall(t, 9.0) * 0.6,
            Cue::Hit => slow * fall(t, 55.0) * 0.9 + sine(170.0, t) * fall(t, 48.0) * 0.4,
            Cue::Bark => {
                let envelope = (t * 90.0).min(1.0) * fall((t - 0.05).max(0.0), 17.0);
                voice.next(250.0 * fall(t, 3.5) + 60.0, [640.0, 1250.0, 2500.0], slow * 0.8) * envelope * 1.3
            }
            Cue::Yelp => {
                let envelope = (t * 60.0).min(1.0) * fall((t - 0.06).max(0.0), 12.0);
                voice.next(760.0 * fall(t, 3.8) + 160.0, [900.0, 1900.0, 3000.0], slow * 0.2) * envelope * 0.8
            }
            Cue::Meow => {
                // mi - a - u: Die Formanten wandern von hell über offen nach dunkel.
                let k = t / seconds;
                let pitch = 520.0 + 260.0 * (k * std::f32::consts::PI).sin() - 170.0 * k + 9.0 * sine(6.0, t);
                let open = (k * std::f32::consts::PI).sin();
                let envelope = (t * 14.0).min(1.0) * ((1.0 - k) * 3.5).min(1.0);
                voice.next(pitch, [380.0 + 620.0 * open, 2300.0 - 1250.0 * k, 3100.0], slow * 0.1) * envelope * 0.75
            }
            Cue::Hiss => (n - slow) * (t * 16.0).min(1.0) * fall((t - 0.2).max(0.0), 7.0) * 0.4,
            Cue::Good => notes(&[(0.0, 659.3), (0.06, 987.8), (0.12, 1318.5)], 9.0) * 0.24,
            Cue::Bad => (square(196.0 - t * 90.0, t) * 0.25 + square(207.0 - t * 95.0, t) * 0.25) * fall(t, 4.5),
            Cue::Power => notes(&[(0.0, 329.6), (0.07, 493.9), (0.14, 659.3), (0.21, 987.8), (0.28, 1318.5)], 7.0) * 0.2 + (n - slow) * fall(t, 9.0) * 0.12,
            Cue::Break => (slow * fall(t, 9.0) * 1.4 + slower * fall(t, 6.0) * 2.4 + n * fall(t, 34.0) * 0.6).tanh() * 0.8,
            Cue::Blast => (slower * fall(t, 3.2) * 6.0 + n * fall(t, 21.0) * 0.8 + slide(130.0, 34.0, 9.0, t) * fall(t, 3.6) * 1.1).tanh() * 0.9,
            Cue::Fish => notes(&[(0.0, 1174.7), (0.05, 1760.0)], 17.0) * 0.17,
            Cue::Rage => {
                let growl = voice.next(90.0 + 150.0 * (t / seconds), [500.0 + 500.0 * t, 1500.0, 2800.0], slow) * 0.6;
                (growl + slide(80.0, 760.0, 1.6, t) * 0.25 + slower * 1.4) * (t * 7.0).min(1.0) * (1.0 - t / seconds).sqrt()
            }
            Cue::Roar => {
                let shake = 1.0 + 0.35 * sine(27.0, t);
                let envelope = (t * 8.0).min(1.0) * (1.0 - t / seconds).max(0.0).sqrt();
                (voice.next(74.0 + 34.0 * fall(t, 1.6), [420.0, 900.0, 2100.0], slow * 1.2) * shake * 1.7 + slower * 1.6).tanh() * envelope * 0.95
            }
            Cue::Growl(kind) => {
                let (base, rough, extra) = throat(kind);
                let k = t / seconds;
                // Ansetzen, aufbäumen, abfallen
                let pitch = base * (0.85 + 0.55 * (k * 2.6).min(1.0) - 0.5 * k);
                let shake = 1.0 + rough * sine(23.0 + base * 0.06, t) + rough * 0.6 * sine(41.0, t);
                let envelope = (t * 16.0).min(1.0) * ((1.0 - k) * 2.2).min(1.0);
                let open = 0.6 + 0.6 * (k * std::f32::consts::PI).sin();
                let formants = [430.0 * open + base, 980.0 * open + base, 2300.0];
                let mut v = voice.next(pitch, formants, slow * (0.5 + rough)) * shake * 1.8;
                match extra {
                    Extra::None => {}
                    Extra::Engine => v += saw((38.0 * t + 12.0 * t * t).fract(), 0.002) * 0.45,
                    Extra::Robot => v = v * (0.35 + 0.9 * square(61.0, t)) + square(180.0 + 90.0 * (t * 9.0).floor().rem_euclid(3.0), t) * 0.14,
                    Extra::Chorus => {
                        v += choir[0].next(pitch * 0.76, formants, slow * 0.5) * shake * 1.2;
                        v += choir[1].next(pitch * 1.43, formants, slow * 0.3) * 0.9;
                    }
                    Extra::Stones => v += slower * 5.0 * sine(13.0, t).max(0.0).powi(4),
                    Extra::Thunder => v += slower * 5.5 * fall(t, 1.6) + n * fall(t, 30.0) * 0.5,
                    Extra::Bubbles => {
                        turn += (240.0 + 420.0 * (t * 9.0).fract()) / RATE;
                        v = v * (0.65 + 0.35 * sine(17.0, t)) + (TAU * turn).sin() * (1.0 - (t * 9.0).fract()) * 0.35;
                    }
                    Extra::Radio => v = ((v * 3.5).tanh() * 0.6 + n * 0.09) * if (t * 13.0).fract() < 0.86 { 1.0 } else { 0.25 },
                    Extra::Sleigh => v += (sine(4180.0, t) + sine(5370.0, t)) * fall((t * 5.5).fract() / 5.5, 22.0) * 0.22,
                    Extra::Rattle => v += (sine(1350.0, t) + sine(2120.0, t) * 0.7) * fall((t * 15.0).fract() / 15.0, 95.0) * 0.6,
                }
                v.tanh() * envelope * 0.95
            }
            Cue::Charge => {
                // Zweimal scharren, dann stürmt es heran
                let scratch = |at: f32| if t > at { (n - slow) * ((t - at) * 40.0).min(1.0) * fall(t - at, 11.0) } else { 0.0 };
                let rush = ((t - 0.5) / 0.75).clamp(0.0, 1.0);
                let hooves = fall((t * (7.0 + 6.0 * rush)).fract() * 0.1, 34.0) * sine(62.0, t);
                let v = (scratch(0.0) + scratch(0.24)) * 0.55 + (slower * 5.0 + hooves * 0.9 + slow * 0.8) * rush * rush;
                v.tanh() * ((seconds - t) * 7.0).min(1.0) * 0.95
            }
            Cue::Howl => {
                let k = t / seconds;
                let pitch = 210.0 + 250.0 * (1.0 - fall(t, 3.6)) - 130.0 * (k - 0.6).max(0.0) * 2.5 + 7.0 * sine(5.6, t);
                let envelope = (t * 9.0).min(1.0) * ((1.0 - k) * 2.6).min(1.0);
                let formants = [520.0, 1050.0, 2600.0];
                let far = if t > 0.35 { choir[0].next(pitch * 1.26, formants, slow * 0.2) * 0.45 } else { 0.0 };
                (voice.next(pitch, formants, slow * 0.25) + far + choir[1].next(pitch * 0.995, formants, 0.0) * 0.4) * envelope * 0.62
            }
            Cue::Throw => {
                // Ächzender Wurf, dann pfeift es von oben herab
                let grunt = voice.next(130.0 * fall(t, 2.5) + 50.0, [560.0, 1100.0, 2300.0], slow) * fall(t, 7.0) * 1.5;
                let drop = ((t - 0.18) / 1.05).clamp(0.0, 1.0);
                turn += (1650.0 - 1150.0 * drop) / RATE;
                let whistle = ((TAU * turn).sin() + 0.3 * (TAU * turn * 2.0).sin()) * (drop * 4.0).min(1.0) * (0.25 + 0.75 * drop) * 0.26;
                (grunt + whistle + slow * drop * drop * 0.9).tanh() * ((seconds - t) * 12.0).min(1.0) * 0.9
            }
            Cue::Beam => {
                // Lädt hörbar auf; die Entladung ist der Einschlag selbst (`Slam`)
                let k = (t / 1.2).min(1.0);
                turn += (70.0 + 420.0 * k * k) / RATE;
                let hum = saw(turn.fract(), 0.012) * 0.45 + saw((turn * 1.503).fract(), 0.016) * 0.3;
                let flicker = 0.7 + 0.3 * square(9.0 + 22.0 * k, t);
                let load = (hum * flicker + (n - slow) * 0.22 * k) * (0.15 + 0.85 * k) * ((seconds - t) * 5.0).min(1.0);
                (load * 1.3).tanh() * 0.75
            }
            Cue::Wave => {
                // Anlauf, dann drei Brecher im Takt der Einschläge (1,3 / 2,05 / 2,8 s)
                let k = ((t + 0.2) / 0.75).fract();
                let nth = ((t + 0.2) / 0.75).floor();
                let swell = k * k * (1.0 - k).powf(0.25) * 1.6;
                let tone = sine(52.0 + 9.0 * nth, t) * swell * 0.8;
                ((slower * 6.5 + slow * 0.9 * k) * swell + tone).tanh() * (0.4 + 0.2 * nth).min(1.0) * ((seconds - t) * 9.0).min(1.0) * 0.95
            }
            Cue::Roll => {
                let k = t / seconds;
                turn += (4.0 + 7.0 * k) / RATE;
                let bump = (1.0 - turn.fract()).powi(3);
                let rumble = slower * (4.0 + 5.0 * bump) + sine(44.0, t) * (0.35 + 0.6 * bump) + slow * bump * 0.8;
                rumble.tanh() * (t * 5.0).min(1.0) * (0.45 + 0.55 * k) * ((1.0 - k) * 5.0).min(1.0) * 0.95
            }
            Cue::Vanish => {
                // Rückwärts klingendes Flüstern
                let k = t / seconds;
                let breath = voice.next(1.0, [700.0 + 900.0 * k, 1700.0 - 500.0 * k, 3200.0], (n - slow) * 1.4);
                let shimmer = (sine(622.3, t) + sine(659.3, t) + sine(932.3, t)) * 0.1;
                (breath + shimmer * (0.6 + 0.4 * sine(7.0, t))) * k * k * ((1.0 - k) * 16.0).min(1.0) * 1.3
            }
            Cue::Slam => (slower * fall(t, 3.4) * 8.0 + slide(105.0, 27.0, 7.0, t) * fall(t, 3.0) * 1.5 + n * fall(t, 26.0) + slow * fall(t, 8.0) * 1.2).tanh() * 0.95,
            Cue::Win => notes(&[(0.0, 659.3), (0.14, 784.0), (0.28, 987.8), (0.42, 1318.5), (0.8, 1174.7), (0.95, 1318.5)], 2.6) * 0.2 + notes(&[(0.42, 329.6), (0.42, 493.9), (0.95, 329.6)], 1.8) * 0.16,
            Cue::Lose => notes(&[(0.0, 493.9), (0.3, 466.2), (0.6, 440.0), (0.9, 329.6)], 2.4) * 0.22 + slower * fall(t, 2.0) * 1.2,
            Cue::Click => notes(&[(0.0, 740.0), (0.03, 1108.7)], 34.0) * 0.2,
            Cue::Buy => notes(&[(0.0, 880.0), (0.08, 1108.7), (0.16, 1318.5), (0.24, 1760.0)], 11.0) * 0.2,
            Cue::Shield => notes(&[(0.0, 1480.0), (0.02, 2217.0)], 13.0) * 0.18,
        });
    }
    let total = out.len();
    out.iter().enumerate().map(|(i, v)| [v.tanh() * ((total - i) as f32 / 500.0).min(1.0); 2]).collect()
}

enum Ready {
    Music(Area, usize, Vec<u8>),
    Effect(Cue, Vec<u8>),
}

/// Die drei Spuren einer Welt.
struct Band {
    area: Area,
    layers: [Option<Sound>; LAYERS],
    levels: [f32; LAYERS],
    started: bool,
}

/// Lage der Musik.
#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    Menu,
    Run,
    Boss,
    Over,
}

pub struct Audio {
    sender: mpsc::Sender<Ready>,
    incoming: mpsc::Receiver<Ready>,
    /// Zuletzt gewünschte Welten; ältere werden freigegeben.
    bands: Vec<Band>,
    /// Welt, deren Musik gerade zu hören ist.
    current: Option<Area>,
    effects: HashMap<Cue, Sound>,
    last: HashMap<Cue, f64>,
    pub music_volume: f32,
    pub sound_volume: f32,
}

/// Mehr Welten zugleich lohnen den Speicher nicht: Eine belegt gut 60 MB.
const MOST_BANDS: usize = 3;

impl Audio {
    /// Erzeugt alles nebenläufig, damit das Fenster sofort reagiert.
    pub fn new() -> Audio {
        let (sender, incoming) = mpsc::channel();
        let send = sender.clone();
        thread::spawn(move || {
            for cue in cues() {
                if send.send(Ready::Effect(cue, wav(&effect(cue)))).is_err() {
                    return;
                }
            }
        });
        Audio { sender, incoming, bands: Vec::new(), current: None, effects: HashMap::new(), last: HashMap::new(), music_volume: 0.5, sound_volume: 0.7 }
    }

    /// Stellt die Musik einer Welt bereit, ohne sie schon zu spielen.
    pub fn prepare(&mut self, area: Area) {
        if self.bands.iter().any(|b| b.area == area) {
            return;
        }
        if self.bands.len() >= MOST_BANDS {
            if let Some(old) = self.bands.iter().position(|b| Some(b.area) != self.current) {
                self.bands.remove(old);
            }
        }
        self.bands.push(Band { area, layers: [const { None }; LAYERS], levels: [0.0; LAYERS], started: false });
        for layer in 0..LAYERS {
            let send = self.sender.clone();
            thread::spawn(move || send.send(Ready::Music(area, layer, wav(&music::track(area, layer)))));
        }
    }

    pub async fn update(&mut self, area: Area, mood: Mood, dt: f32) {
        self.prepare(area);
        // Höchstens ein Stück je Bild laden, damit nichts stockt.
        match self.incoming.try_recv() {
            Ok(Ready::Music(area, layer, bytes)) => {
                if let Some(band) = self.bands.iter_mut().find(|b| b.area == area) {
                    band.layers[layer] = load_sound_from_bytes(&bytes).await.ok();
                }
            }
            Ok(Ready::Effect(cue, bytes)) => {
                if let Ok(sound) = load_sound_from_bytes(&bytes).await {
                    self.effects.insert(cue, sound);
                }
            }
            Err(_) => {}
        }
        // Die alte Welt klingt weiter, bis die neue vollständig ist.
        if self.bands.iter().any(|b| b.area == area && b.layers.iter().all(Option::is_some)) {
            self.current = Some(area);
        }
        let goal = match mood {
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
                    play_sound(sound, PlaySoundParams { looped: true, volume: 0.0 });
                }
            }
            for (i, sound) in band.layers.iter().enumerate() {
                let goal = if on { goal[i] } else { 0.0 };
                band.levels[i] += (goal - band.levels[i]) * (1.0 - (-dt * 2.0).exp());
                if let Some(sound) = sound.as_ref().filter(|_| band.started) {
                    set_sound_volume(sound, band.levels[i] * self.music_volume);
                }
            }
        }
    }

    pub fn play(&mut self, cue: Cue, now: f64) {
        // Hunderte Schüsse je Sekunde verschmelzen zu einer Salve.
        let pause = match cue {
            Cue::Yarn | Cue::Laser | Cue::Storm => 0.085,
            Cue::Bones => 0.06,
            Cue::Rocket | Cue::Blast => 0.13,
            Cue::Hit => 0.05,
            Cue::Bark | Cue::Yelp => 0.16,
            Cue::Meow | Cue::Hiss => 0.35,
            Cue::Slam => 0.12,
            _ => 0.05,
        };
        if self.last.get(&cue).is_some_and(|t| now - t < pause) {
            return;
        }
        self.last.insert(cue, now);
        let loudness = match cue {
            Cue::Yarn | Cue::Bones | Cue::Laser => 0.2,
            Cue::Storm | Cue::Rocket => 0.24,
            Cue::Hit => 0.16,
            Cue::Yelp => 0.22,
            Cue::Bark => 0.35,
            Cue::Fish => 0.45,
            Cue::Blast => 0.5,
            Cue::Growl(_) => 0.6,
            Cue::Charge | Cue::Howl | Cue::Wave | Cue::Roll | Cue::Slam => 0.75,
            Cue::Beam | Cue::Throw => 0.6,
            _ => 0.7,
        };
        if let Some(sound) = self.effects.get(&cue) {
            play_sound(sound, PlaySoundParams { looped: false, volume: loudness * self.sound_volume });
        }
    }
}

/// Schreibt alle Stücke und Geräusche als WAV: `--listen <Ordner>`.
pub fn export(folder: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let tracks = Area::ALL.into_iter().flat_map(|a| (0..LAYERS).map(move |l| (a, l)));
    thread::scope(|scope| {
        let work: Vec<_> = tracks
            .map(|(area, layer)| {
                let name = format!("{folder}/{:02}_{}_{}.wav", area as usize + 1, format!("{area:?}").to_lowercase(), ["ground", "run", "boss"][layer]);
                scope.spawn(move || std::fs::write(name, wav(&music::track(area, layer))))
            })
            .collect();
        work.into_iter().try_for_each(|w| w.join().expect("Klangerzeugung"))
    })?;
    for cue in cues() {
        let name = format!("{cue:?}").to_lowercase().replace(['(', ')'], "_");
        std::fs::write(format!("{folder}/fx_{}.wav", name.trim_end_matches('_')), wav(&effect(cue)))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(name: &str, samples: &[[f32; 2]]) {
        let peak = samples.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs()));
        let power = (samples.iter().flatten().map(|v| v * v).sum::<f32>() / samples.len() as f32 / 2.0).sqrt();
        println!("{name}: Spitze {peak:.2}, Effektivwert {power:.3}");
        assert!(samples.iter().flatten().all(|v| v.is_finite()), "{name}: ungültige Werte");
        assert!(peak > 0.05 && peak <= 1.3, "{name}: Spitze {peak}");
        assert!(power < 0.5, "{name}: übersteuert, Effektivwert {power}");
    }

    #[test]
    fn effects_are_clean() {
        for cue in cues() {
            check(&format!("{cue:?}"), &effect(cue));
        }
    }
}
