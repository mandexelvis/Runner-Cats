//! Musik und Geräusche, vollständig im Programm erzeugt.
//!
//! Die Musik besteht aus drei gleich langen Spuren (Fläche, Lauf, Boss), die
//! gleichzeitig laufen und je nach Lage überblendet werden.
use std::{collections::HashMap, f32::consts::TAU, sync::mpsc::Receiver, thread};

use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume};



const RATE: f32 = 44_100.0;
const BPM: f32 = 132.0;
const BEAT: f32 = 60.0 / BPM;
const BARS: usize = 32;


fn hz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// Sägezahn mit geglätteter Kante, damit er nicht klirrt.
fn saw(phase: f32, step: f32) -> f32 {
    let mut v = 2.0 * phase - 1.0;
    if phase < step {
        let t = phase / step;
        v -= t + t - t * t - 1.0;
    } else if phase > 1.0 - step {
        let t = (phase - 1.0) / step;
        v -= t * t + t + t + 1.0;
    }
    v
}

#[derive(Clone, Copy)]
struct Patch {
    /// Verstimmung der drei Sägezähne in Halbtönen.
    detune: f32,
    sub: f32,
    cutoff: f32,
    sweep: f32,
    sweep_time: f32,
    resonance: f32,
    attack: f32,
    release: f32,
    /// Ausklingen während des Haltens; 0 hält den Ton.
    decay: f32,
    drive: f32,
    width: f32,
}

struct Mix {
    dry: Vec<[f32; 2]>,
    send: Vec<[f32; 2]>,
}

impl Mix {
    fn new(seconds: f32) -> Self {
        let size = (seconds * RATE) as usize;
        Mix { dry: vec![[0.0; 2]; size], send: vec![[0.0; 2]; size] }
    }

    #[allow(clippy::too_many_arguments)]
    fn voice(&mut self, start: f32, length: f32, note: f32, volume: f32, pan: f32, wet: f32, p: Patch) {
        let size = self.dry.len();
        let first = (start * RATE) as usize;
        let count = ((length + p.release) * RATE) as usize;
        let steps = [-p.detune, 0.0, p.detune].map(|d| hz(note + d) / RATE);
        let mut phases = [0.13, 0.57, 0.81];
        let mut sub = 0.0f32;
        let (mut low, mut band) = ([0.0f32; 2], [0.0f32; 2]);
        for i in 0..count {
            let t = i as f32 / RATE;
            let mut envelope = (t / p.attack).min(1.0);
            if p.decay > 0.0 {
                envelope *= (-t / p.decay).exp();
            }
            if t > length {
                envelope *= (1.0 - (t - length) / p.release).max(0.0);
            }
            let mut side = [0.0f32; 2];
            for (n, phase) in phases.iter_mut().enumerate() {
                let v = saw(*phase, steps[n]);
                let place = (n as f32 - 1.0) * p.width;
                side[0] += v * (0.5 - place * 0.5);
                side[1] += v * (0.5 + place * 0.5);
                *phase = (*phase + steps[n]).fract();
            }
            sub = (sub + steps[1] * 0.5).fract();
            let bottom = (sub * TAU).sin() * p.sub;
            let cutoff = (p.cutoff + p.sweep * (-t / p.sweep_time).exp()).clamp(40.0, 9000.0);
            let f = 2.0 * (std::f32::consts::PI * cutoff / RATE).sin();
            let at = (first + i) % size;
            for c in 0..2 {
                // Zwei Durchläufe halten das Filter auch weit offen stabil.
                for _ in 0..2 {
                    low[c] += f * 0.5 * band[c];
                    let high = side[c] - low[c] - p.resonance * band[c];
                    band[c] += f * 0.5 * high;
                }
                let v = ((low[c] + bottom) * p.drive).tanh() / p.drive.max(1.0).sqrt() * envelope * volume;
                let v = v * if c == 0 { 1.0 - pan.max(0.0) } else { 1.0 + pan.min(0.0) };
                self.dry[at][c] += v;
                self.send[at][c] += v * wet;
            }
        }
    }

    fn hit(&mut self, start: f32, length: f32, pan: f32, wet: f32, mut wave: impl FnMut(f32) -> f32) {
        let size = self.dry.len();
        let first = (start * RATE) as usize;
        let count = (length * RATE) as usize;
        for i in 0..count {
            let end = ((count - i) as f32 / 200.0).min(1.0);
            let v = wave(i as f32 / RATE) * end;
            let at = (first + i) % size;
            let pair = [v * (1.0 - pan.max(0.0)), v * (1.0 + pan.min(0.0))];
            for c in 0..2 {
                self.dry[at][c] += pair[c];
                self.send[at][c] += pair[c] * wet;
            }
        }
    }

    fn kick(&mut self, start: f32, volume: f32) {
        self.hit(start, 0.38, 0.0, 0.02, |t| {
            let phase = 46.0 * t + 11.0 * (1.0 - (-t * 26.0).exp()) / 2.6;
            ((TAU * phase).sin() * (-t * 9.0).exp() * 1.4).tanh() * volume + (1.0 - (t * 300.0).min(1.0)) * volume * 0.3
        });
    }

    fn snare(&mut self, start: f32, volume: f32, seed: u32) {
        let mut noise = Noise(seed | 1);
        let mut last = 0.0;
        self.hit(start, 0.3, 0.0, 0.32, |t| {
            let n = noise.next();
            let bright = n - last * 0.6;
            last = n;
            (bright * 0.5 * (-t * 15.0).exp() + (TAU * 188.0 * t).sin() * (-t * 24.0).exp() * 0.7) * volume
        });
    }

    fn hat(&mut self, start: f32, volume: f32, open: bool, pan: f32, seed: u32) {
        let mut noise = Noise(seed.wrapping_mul(7919) | 1);
        let mut last = 0.0;
        self.hit(start, if open { 0.22 } else { 0.06 }, pan, 0.05, |t| {
            let n = noise.next();
            let high = n - last;
            last = n;
            high * 0.5 * volume * (-t * if open { 15.0 } else { 70.0 }).exp()
        });
    }

    /// Glocke mit metallischem Oberton.
    fn bell(&mut self, start: f32, note: f32, volume: f32, pan: f32) {
        let f = hz(note);
        self.hit(start, 2.4, pan, 0.8, |t| {
            let wobble = (TAU * f * 2.76 * t).sin() * 1.3 * (-t * 5.0).exp();
            (TAU * f * t + wobble).sin() * volume * (-t * 2.1).exp() * (t * 400.0).min(1.0)
        });
    }

    /// Echo und Hall; zweimal durchlaufen, damit die Schleife nahtlos schließt.
    fn finish(mut self, echo: f32) -> Vec<[f32; 2]> {
        let size = self.dry.len();
        let delay = [(echo * RATE) as usize, (echo * 1.5 * RATE) as usize];
        let mut lines = [vec![0.0f32; delay[0]], vec![0.0f32; delay[1]]];
        let mut at = [0usize; 2];
        let comb = [1557usize, 1617, 1491, 1422, 1277, 1356];
        let mut combs: Vec<[Vec<f32>; 2]> = comb.iter().map(|&n| [vec![0.0; n], vec![0.0; n + 23]]).collect();
        let mut damp = [[0.0f32; 2]; 6];
        let mut pass = [[vec![0.0f32; 556], vec![0.0f32; 579]], [vec![0.0f32; 341], vec![0.0f32; 364]]];
        for round in 0..2 {
            for i in 0..size {
                let mut wet = [0.0f32; 2];
                for c in 0..2 {
                    let echoed = lines[c][at[c]];
                    lines[c][at[c]] = self.send[i][c] + echoed * 0.42;
                    at[c] = (at[c] + 1) % delay[c];
                    let input = self.send[i][c] + echoed * 0.6;
                    let mut sum = 0.0;
                    for (k, pair) in combs.iter_mut().enumerate() {
                        let n = pair[c].len();
                        let slot = &mut pair[c][i % n];
                        let out = *slot;
                        damp[k][c] = out * 0.62 + damp[k][c] * 0.38;
                        *slot = input + damp[k][c] * 0.84;
                        sum += out;
                    }
                    let mut v = sum * 0.075;
                    for stage in &mut pass {
                        let n = stage[c].len();
                        let slot = &mut stage[c][i % n];
                        let out = *slot - v * 0.5;
                        *slot = v + out * 0.5;
                        v = out;
                    }
                    wet[c] = v + echoed * 0.45;
                }
                if round == 1 {
                    for c in 0..2 {
                        self.dry[i][c] = ((self.dry[i][c] + wet[c]) * 0.9).tanh();
                    }
                }
            }
        }
        self.dry
    }
}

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
    Warn,
    Win,
    Lose,
    Click,
    Buy,
    Shield,
}

const CUES: [Cue; 24] = [
    Cue::Yarn, Cue::Bones, Cue::Laser, Cue::Rocket, Cue::Storm, Cue::Hit, Cue::Bark, Cue::Yelp, Cue::Meow, Cue::Hiss, Cue::Good, Cue::Bad,
    Cue::Power, Cue::Break, Cue::Blast, Cue::Fish, Cue::Rage, Cue::Roar, Cue::Warn, Cue::Win, Cue::Lose, Cue::Click, Cue::Buy, Cue::Shield,
];

/// Akkorde je zwei Takte: Grundton und Dreiklang (MIDI), e-Moll.
const CHORDS: [(f32, [f32; 3]); 8] = [
    (40.0, [64.0, 67.0, 71.0]),
    (36.0, [64.0, 67.0, 72.0]),
    (38.0, [62.0, 66.0, 69.0]),
    (35.0, [62.0, 66.0, 71.0]),
    (40.0, [64.0, 67.0, 71.0]),
    (43.0, [62.0, 67.0, 71.0]),
    (33.0, [60.0, 64.0, 69.0]),
    (35.0, [63.0, 66.0, 71.0]),
];

/// Hauptmelodie über 16 Takte: Beginn in Vierteln, Dauer, Ton.
const THEME: [(f32, f32, f32); 34] = [
    (0.0, 0.75, 76.0), (0.75, 0.75, 79.0), (1.5, 1.5, 83.0), (3.5, 0.5, 81.0), (4.0, 1.5, 79.0), (5.5, 0.5, 78.0), (6.0, 1.75, 76.0),
    (8.0, 0.75, 76.0), (8.75, 0.75, 79.0), (9.5, 2.0, 84.0), (12.0, 1.0, 83.0), (13.0, 1.0, 79.0), (14.0, 1.75, 76.0),
    (16.0, 0.75, 78.0), (16.75, 0.75, 81.0), (17.5, 2.0, 86.0), (20.0, 1.5, 85.0), (21.5, 0.5, 81.0), (22.0, 1.75, 78.0),
    (24.0, 3.0, 83.0), (27.5, 0.5, 81.0), (28.0, 1.5, 78.0), (29.5, 2.0, 74.0),
    (32.0, 1.5, 88.0), (33.5, 1.5, 86.0), (35.0, 1.0, 83.0), (36.0, 3.0, 79.0),
    (40.0, 1.5, 86.0), (41.5, 1.5, 83.0), (43.0, 1.0, 79.0), (44.0, 3.0, 74.0),
    (48.0, 4.0, 81.0), (52.0, 3.5, 84.0), (56.0, 7.0, 87.0),
];

fn length() -> f32 {
    BARS as f32 * 4.0 * BEAT
}

fn chord(bar: usize) -> (f32, [f32; 3]) {
    CHORDS[bar / 2 % 8]
}

/// Fläche und Glocken, läuft immer mit.
fn ground() -> Vec<[f32; 2]> {
    let mut m = Mix::new(length());
    let pad = Patch { detune: 0.12, sub: 0.1, cutoff: 640.0, sweep: 700.0, sweep_time: 1.2, resonance: 0.8, attack: 0.5, release: 1.2, decay: 0.0, drive: 1.0, width: 0.95 };
    let deep = Patch { detune: 0.05, sub: 1.1, cutoff: 150.0, sweep: 90.0, sweep_time: 0.6, resonance: 0.8, attack: 0.04, release: 0.5, decay: 0.0, drive: 1.5, width: 0.2 };
    for bar in (0..BARS).step_by(2) {
        let start = bar as f32 * 4.0 * BEAT;
        let (root, notes) = chord(bar);
        for note in notes {
            m.voice(start, 8.0 * BEAT, note - 12.0, 0.075, 0.0, 0.6, pad);
        }
        m.voice(start, 7.0 * BEAT, root - 12.0, 0.17, 0.0, 0.05, deep);
        for (i, step) in [0.0f32, 1.5, 3.0, 4.5, 6.0, 7.0].into_iter().enumerate() {
            m.bell(start + step * BEAT, notes[(i + bar / 2) % 3] + 12.0, 0.035, if i % 2 == 0 { -0.5 } else { 0.5 });
        }
    }
    m.finish(BEAT * 0.75)
}

/// Lauf: treibender Bass, gerades Schlagzeug, Leitmelodie.
fn run() -> Vec<[f32; 2]> {
    let mut m = Mix::new(length());
    let bass = Patch { detune: 0.1, sub: 0.7, cutoff: 260.0, sweep: 1500.0, sweep_time: 0.06, resonance: 0.4, attack: 0.003, release: 0.03, decay: 0.24, drive: 2.6, width: 0.35 };
    let pluck = Patch { detune: 0.06, sub: 0.0, cutoff: 800.0, sweep: 3400.0, sweep_time: 0.06, resonance: 0.4, attack: 0.003, release: 0.08, decay: 0.15, drive: 1.2, width: 0.7 };
    let lead = Patch { detune: 0.1, sub: 0.15, cutoff: 2200.0, sweep: 1600.0, sweep_time: 0.25, resonance: 0.5, attack: 0.012, release: 0.22, decay: 2.4, drive: 1.8, width: 0.7 };
    for bar in 0..BARS {
        let start = bar as f32 * 4.0 * BEAT;
        let (root, notes) = chord(bar);
        for beat in 0..4 {
            m.kick(start + beat as f32 * BEAT, 0.5);
            m.hat(start + (beat as f32 + 0.5) * BEAT, 0.2, true, 0.15, (bar * 4 + beat) as u32 + 9);
        }
        m.snare(start + BEAT, 0.33, bar as u32 + 3);
        m.snare(start + 3.0 * BEAT, 0.33, bar as u32 + 77);
        if bar % 8 == 7 {
            for k in 0..8 {
                m.snare(start + (2.0 + k as f32 * 0.25) * BEAT, 0.08 + k as f32 * 0.03, (bar * 8 + k) as u32 + 500);
            }
        }
        for step in 0..16 {
            m.hat(start + step as f32 * BEAT / 4.0, if step % 2 == 0 { 0.07 } else { 0.045 }, false, -0.25, (bar * 16 + step) as u32 + 200);
            if step % 4 != 0 {
                let jump = if step % 8 == 6 { 12.0 } else if step == 15 { 7.0 } else { 0.0 };
                m.voice(start + step as f32 * BEAT / 4.0, BEAT * 0.2, root + jump, 0.25, 0.0, 0.03, bass);
            }
        }
        if bar % 8 >= 4 || bar >= 16 {
            for step in 0..16 {
                let note = [notes[0], notes[1], notes[2], notes[0] + 12.0][[0, 1, 2, 3, 2, 1, 0, 2][step % 8]];
                m.voice(start + step as f32 * BEAT / 4.0, 0.07, note + 12.0, 0.04, if step % 2 == 0 { -0.6 } else { 0.6 }, 0.6, pluck);
            }
        }
    }
    for (beat, long, note) in THEME {
        m.voice((64.0 + beat) * BEAT, long * BEAT * 0.93, note, 0.095, 0.0, 0.5, lead);
        if beat < 32.0 {
            m.voice(beat * BEAT, long * BEAT * 0.93, note - 12.0, 0.07, 0.0, 0.55, Patch { cutoff: 1200.0, ..lead });
        }
    }
    m.finish(BEAT * 0.75)
}

/// Boss: verzerrte Akkordschläge, doppelte Trommeln, Halbton-Reibung.
fn clash() -> Vec<[f32; 2]> {
    let mut m = Mix::new(length());
    let bass = Patch { detune: 0.15, sub: 0.7, cutoff: 420.0, sweep: 2100.0, sweep_time: 0.07, resonance: 0.32, attack: 0.003, release: 0.03, decay: 0.32, drive: 4.5, width: 0.5 };
    let stab = Patch { detune: 0.18, sub: 0.2, cutoff: 900.0, sweep: 3800.0, sweep_time: 0.14, resonance: 0.45, attack: 0.004, release: 0.2, decay: 0.35, drive: 2.6, width: 1.0 };
    let siren = Patch { detune: 0.2, sub: 0.2, cutoff: 2400.0, sweep: 900.0, sweep_time: 0.4, resonance: 0.4, attack: 0.03, release: 0.3, decay: 3.0, drive: 3.0, width: 0.8 };
    for bar in 0..BARS {
        let start = bar as f32 * 4.0 * BEAT;
        let (root, notes) = chord(bar);
        for beat in [0.0, 0.75, 1.5, 2.0, 2.75, 3.5] {
            m.kick(start + beat * BEAT, 0.5);
        }
        m.snare(start + BEAT, 0.42, bar as u32 + 31);
        m.snare(start + 3.0 * BEAT, 0.42, bar as u32 + 131);
        if bar % 4 == 3 {
            for k in 0..6 {
                m.snare(start + (2.5 + k as f32 * 0.25) * BEAT, 0.14 + k as f32 * 0.05, (bar * 7 + k) as u32 + 900);
            }
        }
        for step in 0..16 {
            m.hat(start + step as f32 * BEAT / 4.0, if step % 4 == 2 { 0.2 } else { 0.08 }, step % 4 == 2, 0.2, (bar * 16 + step) as u32 + 4000);
            if ![0, 3, 6, 8, 11, 14].contains(&step) {
                let jump = [0.0, 0.0, 1.0, 0.0, 12.0, 0.0, 0.0, 10.0][step % 8];
                m.voice(start + step as f32 * BEAT / 4.0, BEAT * 0.21, root + jump, 0.23, 0.0, 0.03, bass);
            }
        }
        for beat in [0.0, 0.75, 1.5, 2.75] {
            for note in notes {
                m.voice(start + beat * BEAT, 0.14, note, 0.048, 0.0, 0.45, stab);
            }
        }
        if bar % 4 == 0 {
            m.voice(start, 6.0 * BEAT, root + 36.0, 0.05, -0.3, 0.6, siren);
            m.voice(start + 6.0 * BEAT, 2.0 * BEAT, root + 37.0, 0.05, 0.3, 0.6, siren);
        }
    }
    for (beat, long, note) in THEME {
        m.voice((64.0 + beat) * BEAT, long * BEAT * 0.9, note, 0.075, 0.0, 0.5, siren);
    }
    m.finish(BEAT * 0.5)
}

fn wav(samples: &[[f32; 2]]) -> Vec<u8> {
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

/// Stimme aus Sägezahn und zwei wandernden Formanten: miaut, bellt und knurrt.
struct Voice {
    phase: f32,
    bands: [[f32; 2]; 3],
}

impl Voice {
    fn new() -> Voice {
        Voice { phase: 0.0, bands: [[0.0; 2]; 3] }
    }

    fn next(&mut self, pitch: f32, formants: [f32; 3], breath: f32) -> f32 {
        let step = pitch / RATE;
        self.phase = (self.phase + step).fract();
        let source = saw(self.phase, step) * 0.7 + breath;
        let mut sum = 0.0;
        for (i, f) in formants.into_iter().enumerate() {
            let k = 2.0 * (std::f32::consts::PI * f / RATE).sin();
            let [low, band] = &mut self.bands[i];
            *low += k * *band;
            let high = source - *low - 0.16 * *band;
            *band += k * high;
            sum += *band * [0.5, 0.35, 0.15][i];
        }
        sum
    }
}

fn effect(cue: Cue) -> Vec<[f32; 2]> {
    let seconds = match cue {
        Cue::Win | Cue::Lose => 2.6,
        Cue::Roar | Cue::Rage | Cue::Blast => 1.7,
        Cue::Warn | Cue::Power | Cue::Good | Cue::Bad | Cue::Break | Cue::Meow | Cue::Buy | Cue::Hiss => 0.8,
        Cue::Yarn | Cue::Bones | Cue::Laser | Cue::Hit | Cue::Click => 0.18,
        _ => 0.45,
    };
    let mut noise = Noise(cue as u32 * 977 + 13);
    let (mut slow, mut slower) = (0.0f32, 0.0f32);
    let mut voice = Voice::new();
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
            Cue::Warn => square(740.0, t) * if t < 0.13 || (0.2..0.33).contains(&t) { 0.16 } else { 0.0 },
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
    Music(usize, Vec<u8>),
    Effect(Cue, Vec<u8>),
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
    incoming: Option<Receiver<Ready>>,
    music: [Option<Sound>; 3],
    started: bool,
    effects: HashMap<Cue, Sound>,
    last: HashMap<Cue, f64>,
    levels: [f32; 3],
    pub music_volume: f32,
    pub sound_volume: f32,
}

impl Audio {
    /// Erzeugt alles nebenläufig, damit das Fenster sofort reagiert.
    pub fn new() -> Audio {
        let (send, receive) = std::sync::mpsc::channel();
        for (i, track) in [ground as fn() -> Vec<[f32; 2]>, run, clash].into_iter().enumerate() {
            let send = send.clone();
            thread::spawn(move || send.send(Ready::Music(i, wav(&track()))));
        }
        thread::spawn(move || {
            for cue in CUES {
                if send.send(Ready::Effect(cue, wav(&effect(cue)))).is_err() {
                    return;
                }
            }
        });
        Audio {
            incoming: Some(receive),
            music: [None, None, None],
            started: false,
            effects: HashMap::new(),
            last: HashMap::new(),
            levels: [0.0; 3],
            music_volume: 0.5,
            sound_volume: 0.7,
        }
    }

    pub async fn update(&mut self, mood: Mood, dt: f32) {
        // Höchstens ein Stück je Bild laden, damit nichts stockt.
        match self.incoming.as_ref().map(|i| i.try_recv()) {
            Some(Ok(Ready::Music(i, bytes))) => self.music[i] = load_sound_from_bytes(&bytes).await.ok(),
            Some(Ok(Ready::Effect(cue, bytes))) => {
                if let Ok(sound) = load_sound_from_bytes(&bytes).await {
                    self.effects.insert(cue, sound);
                }
            }
            Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => self.incoming = None,
            _ => {}
        }
        if !self.started && self.music.iter().all(Option::is_some) {
            self.started = true;
            for sound in self.music.iter().flatten() {
                play_sound(sound, PlaySoundParams { looped: true, volume: 0.0 });
            }
        }
        let goal = match mood {
            Mood::Menu => [0.85, 0.28, 0.0],
            Mood::Run => [0.45, 0.72, 0.0],
            Mood::Boss => [0.25, 0.0, 0.78],
            Mood::Over => [0.8, 0.0, 0.0],
        };
        for i in 0..3 {
            self.levels[i] += (goal[i] - self.levels[i]) * (1.0 - (-dt * 2.0).exp());
            if let Some(sound) = self.music[i].as_ref().filter(|_| self.started) {
                set_sound_volume(sound, self.levels[i] * self.music_volume);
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
            _ => 0.7,
        };
        if let Some(sound) = self.effects.get(&cue) {
            play_sound(sound, PlaySoundParams { looped: false, volume: loudness * self.sound_volume });
        }
    }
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
    fn ground_track_is_clean() {
        check("Fläche", &ground());
    }

    #[test]
    fn run_track_is_clean() {
        check("Lauf", &run());
    }

    #[test]
    fn boss_track_is_clean() {
        check("Boss", &clash());
    }

    #[test]
    fn effects_are_clean() {
        for cue in CUES {
            check(&format!("{cue:?}"), &effect(cue));
        }
    }
}
