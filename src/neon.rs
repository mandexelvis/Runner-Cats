//! Musik der Neonstadt: treibender Synthesizer in e-Moll.

use crate::synth::*;

const BPM: f32 = 132.0;
const BEAT: f32 = 60.0 / BPM;
const BARS: usize = 32;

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
pub fn ground() -> Vec<[f32; 2]> {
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
pub fn run() -> Vec<[f32; 2]> {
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
pub fn clash() -> Vec<[f32; 2]> {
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
