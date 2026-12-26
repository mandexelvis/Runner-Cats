//! Klangbausteine: Sägezahnstimmen, Trommeln, Glocken, Hall und Tierstimmen.

use std::f32::consts::TAU;

pub const RATE: f32 = 44_100.0;

pub fn hz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

pub struct Noise(pub u32);

impl Noise {
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// Sägezahn mit geglätteter Kante, damit er nicht klirrt.
pub fn saw(phase: f32, step: f32) -> f32 {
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
pub struct Patch {
    /// Verstimmung der drei Sägezähne in Halbtönen.
    pub detune: f32,
    pub sub: f32,
    pub cutoff: f32,
    pub sweep: f32,
    pub sweep_time: f32,
    pub resonance: f32,
    pub attack: f32,
    pub release: f32,
    /// Ausklingen während des Haltens; 0 hält den Ton.
    pub decay: f32,
    pub drive: f32,
    pub width: f32,
}

pub struct Mix {
    pub dry: Vec<[f32; 2]>,
    pub send: Vec<[f32; 2]>,
}

impl Mix {
    pub fn new(seconds: f32) -> Self {
        let size = (seconds * RATE) as usize;
        Mix { dry: vec![[0.0; 2]; size], send: vec![[0.0; 2]; size] }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn voice(&mut self, start: f32, length: f32, note: f32, volume: f32, pan: f32, wet: f32, p: Patch) {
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

    pub fn hit(&mut self, start: f32, length: f32, pan: f32, wet: f32, mut wave: impl FnMut(f32) -> f32) {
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

    pub fn kick(&mut self, start: f32, volume: f32) {
        self.hit(start, 0.38, 0.0, 0.02, |t| {
            let phase = 46.0 * t + 11.0 * (1.0 - (-t * 26.0).exp()) / 2.6;
            ((TAU * phase).sin() * (-t * 9.0).exp() * 1.4).tanh() * volume + (1.0 - (t * 300.0).min(1.0)) * volume * 0.3
        });
    }

    pub fn snare(&mut self, start: f32, volume: f32, seed: u32) {
        let mut noise = Noise(seed | 1);
        let mut last = 0.0;
        self.hit(start, 0.3, 0.0, 0.32, |t| {
            let n = noise.next();
            let bright = n - last * 0.6;
            last = n;
            (bright * 0.5 * (-t * 15.0).exp() + (TAU * 188.0 * t).sin() * (-t * 24.0).exp() * 0.7) * volume
        });
    }

    pub fn hat(&mut self, start: f32, volume: f32, open: bool, pan: f32, seed: u32) {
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
    pub fn bell(&mut self, start: f32, note: f32, volume: f32, pan: f32) {
        let f = hz(note);
        self.hit(start, 2.4, pan, 0.8, |t| {
            let wobble = (TAU * f * 2.76 * t).sin() * 1.3 * (-t * 5.0).exp();
            (TAU * f * t + wobble).sin() * volume * (-t * 2.1).exp() * (t * 400.0).min(1.0)
        });
    }

    /// Echo und Hall; zweimal durchlaufen, damit die Schleife nahtlos schließt.
    pub fn finish(mut self, echo: f32) -> Vec<[f32; 2]> {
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

/// Stimme aus Sägezahn und zwei wandernden Formanten: miaut, bellt und knurrt.
pub struct Voice {
    phase: f32,
    bands: [[f32; 2]; 3],
}

impl Voice {
    pub fn new() -> Voice {
        Voice { phase: 0.0, bands: [[0.0; 2]; 3] }
    }

    pub fn next(&mut self, pitch: f32, formants: [f32; 3], breath: f32) -> f32 {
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
