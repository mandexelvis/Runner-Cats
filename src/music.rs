//! Eigene Musik für jede Welt. Eine Welt besteht aus drei gleich langen Spuren
//! (Fläche, Lauf, Boss), die gleichzeitig laufen und je nach Lage überblendet werden.
//!
//! Melodien stehen als Text: Ton, Punkt, Dauer in Achteln; `r` ist eine Pause, `|` der Taktstrich.

use crate::neon;
use crate::synth::*;
use crate::track::Area;
use std::f32::consts::TAU;

pub type Samples = Vec<[f32; 2]>;
pub const LAYERS: usize = 3;

#[derive(Clone, Copy, PartialEq)]
enum Timbre {
    Lead,
    Soft,
    Brass,
    Bell,
    MusicBox,
    Marimba,
    Bones,
    Flute,
    Organ,
    Harp,
}

#[derive(Clone, Copy, PartialEq)]
enum Drum {
    Kick,
    Snare,
    Clap,
    Hat,
    Open,
    Tom,
    Shaker,
    Sleigh,
    Clank,
    Block,
}

/// Stimmungsgeräusch, das ab und zu in der Fläche auftaucht.
#[derive(Clone, Copy)]
enum Air {
    Foghorn,
    Crowd,
    Anvil,
    Drips,
    Wind,
    Bubbles,
    Beeps,
    Rumble,
    Birds,
    Sleighs,
    Creaks,
    Heartbeat,
    Howls,
}

struct Style {
    bpm: f32,
    /// Viertel je Takt; das Raster hat vier Schritte je Viertel.
    beats: usize,
    /// Ein Akkord je Takt, zweimal acht Takte.
    chords: &'static str,
    theme: &'static str,
    lead: Timbre,
    /// Zweite Stimme der Wiederholung.
    second: Timbre,
    arp: Timbre,
    /// Ziffern sind Akkordtöne, 3 ist die Oktave.
    arp_steps: &'static str,
    /// `x` Grundton, `o` Oktave, `f` Quinte.
    bass: &'static str,
    bass_cut: f32,
    drums: &'static [(Drum, f32, &'static str)],
    pad_cut: f32,
    air: Air,
}

fn style(area: Area) -> Style {
    use Timbre::*;
    match area {
        // Schleppender Dub mit Nebelhorn
        Area::Neon | Area::Harbor => Style {
            bpm: 98.0,
            beats: 4,
            chords: "Dm Dm Bb Bb Gm Gm A A | Dm C Bb A Gm F A A",
            theme: "D5.3 F5.1 E5.2 D5.2 | A4.6 r.2 | D5.3 F5.1 G5.2 F5.2 | D5.6 r.2 | G5.3 Bb5.1 A5.2 G5.2 | D5.6 r.2 | C#5.3 E5.1 G5.2 E5.2 | A4.8 |
                    F5.4 A5.4 | G5.3 E5.1 C5.4 | D5.3 F5.1 Bb5.4 | A5.6 G5.2 | Bb5.4 G5.4 | A5.4 F5.4 | E5.2 G5.2 C#5.2 E5.2 | A4.8",
            lead: Brass,
            second: Lead,
            arp: Soft,
            arp_steps: "..0...2...1...2.",
            bass: "x..x..x...o.x...",
            bass_cut: 340.0,
            drums: &[(Drum::Kick, 0.55, "x.......x.x....."), (Drum::Snare, 0.36, "....x.......x..x"), (Drum::Hat, 0.12, "x.xxx.xxx.xxx.xx"), (Drum::Clank, 0.1, "..........x.....")],
            pad_cut: 480.0,
            air: Air::Foghorn,
        },
        // Verrückter Zirkuswalzer auf der Drehorgel
        Area::Fair => Style {
            bpm: 176.0,
            beats: 3,
            chords: "Am Am E E E E Am Am | Dm Am E Am Dm Am E Am",
            theme: "A5.2 G#5.1 A5.1 C6.2 | B5.2 A5.2 E5.2 | G#5.2 F5.1 G#5.1 B5.2 | A5.2 G#5.2 E5.2 | D6.2 C6.1 D6.1 E6.2 | D6.2 B5.2 G#5.2 | C6.2 B5.2 A5.2 | A5.4 r.2 |
                    F5.2 A5.2 D6.2 | C6.4 A5.2 | B5.2 G#5.2 E5.2 | A5.4 E5.2 | F5.1 G5.1 A5.2 D6.2 | E6.4 C6.2 | B5.2 D6.2 G#5.2 | A5.6",
            lead: Organ,
            second: Bell,
            arp: Organ,
            arp_steps: "....0...2...",
            bass: "x...........",
            bass_cut: 420.0,
            drums: &[(Drum::Kick, 0.5, "x..........."), (Drum::Snare, 0.16, "....x...x..."), (Drum::Open, 0.12, "....x...x..."), (Drum::Block, 0.14, "x.....x...x.")],
            pad_cut: 700.0,
            air: Air::Crowd,
        },
        // Marsch der Zwingerwache
        Area::Fortress => Style {
            bpm: 140.0,
            beats: 4,
            chords: "Em F Em F Em Dm C B | Am Em F C Am B Em Em",
            theme: "E5.4 B5.4 | C6.3 B5.1 A5.4 | G5.3 F#5.1 E5.4 | F5.4 A5.4 | E5.4 B5.4 | D6.3 C6.1 A5.4 | G5.2 A5.2 C6.4 | B5.8 |
                    C6.4 A5.4 | B5.3 G5.1 E5.4 | A5.3 C6.1 F5.4 | G5.4 E5.4 | A5.2 B5.2 C6.2 E6.2 | D#6.4 B5.4 | E6.8 | E5.4 r.4",
            lead: Brass,
            second: Organ,
            arp: Soft,
            arp_steps: "0.0.1.1.2.2.1.1.",
            bass: "x.xxx.xxx.xxx.xx",
            bass_cut: 520.0,
            drums: &[(Drum::Kick, 0.5, "x...x...x...x..."), (Drum::Snare, 0.3, "x..xx.x.x..xx.xx"), (Drum::Tom, 0.32, "x.....x.....x.x."), (Drum::Clank, 0.16, "....x.......x...")],
            pad_cut: 560.0,
            air: Air::Anvil,
        },
        // Marimba im Tropfenrhythmus
        Area::Cave => Style {
            bpm: 110.0,
            beats: 4,
            chords: "Am G Am Em F G Am Am | F G C Am F G E E",
            theme: "A4.2 C5.1 D5.1 E5.2 r.2 | G5.2 E5.1 D5.1 B4.4 | A4.2 C5.1 D5.1 E5.2 A5.2 | G5.2 E5.2 B4.4 | C5.2 F5.1 A5.1 G5.2 F5.2 | D5.2 G5.1 B5.1 A5.2 G5.2 | E5.3 D5.1 C5.2 D5.2 | A4.6 r.2 |
                    A5.4 C6.4 | B5.2 A5.2 G5.4 | E5.2 G5.2 C6.4 | A5.6 r.2 | F5.2 A5.2 C6.2 A5.2 | G5.2 B5.2 D6.4 | E6.2 D6.2 B5.2 G#5.2 | E5.8",
            lead: Marimba,
            second: Flute,
            arp: Marimba,
            arp_steps: "0..2..1..0.2.1..",
            bass: "x.....x..x..o...",
            bass_cut: 260.0,
            drums: &[(Drum::Kick, 0.5, "x.....x...x....."), (Drum::Tom, 0.3, "...x....x....x.x"), (Drum::Shaker, 0.13, "x.x.x.x.x.x.x.x."), (Drum::Block, 0.2, "....x.......x...")],
            pad_cut: 420.0,
            air: Air::Drips,
        },
        // Harfen und Glocken über den Wolken
        Area::Clouds => Style {
            bpm: 122.0,
            beats: 4,
            chords: "D A Bm G D A G A | G A F#m Bm G A D D",
            theme: "F#5.4 A5.4 | E5.3 F#5.1 E5.2 C#5.2 | D5.4 F#5.4 | B5.6 A5.2 | F#5.4 A5.4 | C#6.3 B5.1 A5.4 | B5.2 A5.2 G5.2 D5.2 | E5.8 |
                    G5.2 B5.2 D6.4 | C#6.2 A5.2 E5.4 | F#5.2 A5.2 C#6.4 | B5.6 F#5.2 | G5.2 B5.2 D6.2 E6.2 | C#6.4 E6.4 | D6.8 | A5.4 r.4",
            lead: Flute,
            second: Soft,
            arp: Harp,
            arp_steps: "0.1.2.3.2.1.2.1.",
            bass: "x.......x.....f.",
            bass_cut: 300.0,
            drums: &[(Drum::Kick, 0.45, "x...x...x...x..."), (Drum::Clap, 0.22, "....x.......x..."), (Drum::Open, 0.12, "..x...x...x...x."), (Drum::Shaker, 0.09, "xxxxxxxxxxxxxxxx")],
            pad_cut: 1300.0,
            air: Air::Wind,
        },
        // Gluckernde Tiefsee
        Area::Sea => Style {
            bpm: 102.0,
            beats: 4,
            chords: "F G Am G F G Em Am | Dm G C F Dm E Am Am",
            theme: "C5.2 F5.2 A5.4 | B5.3 A5.1 G5.4 | C6.3 B5.1 A5.2 E5.2 | G5.8 | A5.2 C6.2 F5.4 | D6.3 B5.1 G5.4 | B5.2 G5.2 E5.4 | A5.8 |
                    F5.3 A5.1 D6.4 | B5.4 G5.4 | E5.3 G5.1 C6.4 | A5.8 | D6.2 C6.2 A5.2 F5.2 | E5.2 G#5.2 B5.4 | C6.3 B5.1 A5.4 | A5.4 r.4",
            lead: Soft,
            second: Bell,
            arp: Harp,
            arp_steps: "0..1..2..3..2.1.",
            bass: "x.....x.o.....f.",
            bass_cut: 220.0,
            drums: &[(Drum::Kick, 0.5, "x......x..x....."), (Drum::Clap, 0.16, "....x.......x..."), (Drum::Block, 0.16, "..x..x....x..x.."), (Drum::Shaker, 0.1, "..x...x...x...x.")],
            pad_cut: 520.0,
            air: Air::Bubbles,
        },
        // Synthwave im Orbit
        Area::Station => Style {
            bpm: 128.0,
            beats: 4,
            chords: "Cm Cm Ab Ab Eb Eb Bb Bb | Fm Cm Ab Bb Fm Cm G G",
            theme: "G5.6 Eb5.2 | C5.4 D5.2 Eb5.2 | C5.6 Eb5.2 | Ab5.8 | G5.6 Bb5.2 | Eb6.4 D6.2 Bb5.2 | F5.6 D5.2 | Bb5.8 |
                    Ab5.4 C6.4 | G5.4 Eb5.4 | C6.3 Bb5.1 Ab5.4 | F5.4 Bb5.4 | C6.4 Ab5.4 | Eb6.4 C6.4 | D6.3 C6.1 B5.4 | G5.8",
            lead: Lead,
            second: Soft,
            arp: Soft,
            arp_steps: "0123210301232103",
            bass: "x.x.x.x.x.x.x.o.",
            bass_cut: 700.0,
            drums: &[(Drum::Kick, 0.55, "x...x...x...x..."), (Drum::Snare, 0.4, "....x.......x..."), (Drum::Hat, 0.12, "x.x.x.x.x.x.x.x."), (Drum::Open, 0.16, "..............x.")],
            pad_cut: 900.0,
            air: Air::Beeps,
        },
        // Trommeln am Krater
        Area::Lava => Style {
            bpm: 146.0,
            beats: 4,
            chords: "F#m G F#m G F#m E D C# | Bm F#m G F#m Bm A C# C#",
            theme: "F#5.2 C#5.1 F#5.1 A5.4 | G5.2 D5.1 G5.1 B5.4 | F#5.2 A5.2 C#6.2 A5.2 | B5.2 G5.2 D5.4 | C#6.3 B5.1 A5.4 | B5.3 G#5.1 E5.4 | A5.2 F#5.2 D5.4 | C#5.4 F5.4 |
                    D6.4 B5.4 | C#6.4 A5.4 | B5.3 D6.1 G5.4 | A5.3 C#6.1 F#5.4 | D6.2 C#6.2 B5.2 F#5.2 | E6.4 C#6.4 | F6.4 C#6.4 | G#5.8",
            lead: Brass,
            second: Lead,
            arp: Marimba,
            arp_steps: "0.00.0.01.11.1.2",
            bass: "x..x..x.x..x..x.",
            bass_cut: 600.0,
            drums: &[(Drum::Kick, 0.5, "x..x..x.x..x..x."), (Drum::Tom, 0.42, "x.xx.xx.x.xx.xxx"), (Drum::Clank, 0.14, "....x.......x..."), (Drum::Snare, 0.26, "....x.......x...")],
            pad_cut: 500.0,
            air: Air::Rumble,
        },
        // Flötentanz im Grünen
        Area::Meadow => Style {
            bpm: 118.0,
            beats: 4,
            chords: "G C G D G C D G | Em C G D Em C D D",
            theme: "D5.1 E5.1 G5.2 G5.2 B5.2 | C6.2 A5.2 E5.4 | D5.1 E5.1 G5.2 B5.2 D6.2 | A5.6 r.2 | B5.1 A5.1 G5.2 D5.2 G5.2 | E5.2 G5.2 C6.4 | B5.2 A5.2 F#5.2 A5.2 | G5.6 r.2 |
                    E5.2 G5.2 B5.4 | C6.2 B5.2 G5.4 | D6.2 B5.2 G5.4 | A5.4 F#5.4 | G5.2 B5.2 E6.4 | D6.2 C6.2 G5.4 | F#5.2 A5.2 D6.4 | C6.2 A5.2 F#5.2 D5.2",
            lead: Flute,
            second: Harp,
            arp: Harp,
            arp_steps: "..0...1...2...1.",
            bass: "x.......f.......",
            bass_cut: 260.0,
            drums: &[(Drum::Kick, 0.42, "x.......x......."), (Drum::Clap, 0.2, "....x.......x..."), (Drum::Shaker, 0.13, "x.xxx.xxx.xxx.xx"), (Drum::Block, 0.13, "..x..x..x.....x.")],
            pad_cut: 1000.0,
            air: Air::Birds,
        },
        // „Jingle Bells“ (James Lord Pierpont, 1857, gemeinfrei)
        Area::Christmas => Style {
            bpm: 184.0,
            beats: 4,
            chords: "G G G G C G A D | G G G G C G D G",
            theme: "B5.2 B5.2 B5.4 | B5.2 B5.2 B5.4 | B5.2 D6.2 G5.3 A5.1 | B5.8 | C6.2 C6.2 C6.3 C6.1 | C6.2 B5.2 B5.3 B5.1 | B5.2 A5.2 A5.2 B5.2 | A5.4 D6.4 |
                    B5.2 B5.2 B5.4 | B5.2 B5.2 B5.4 | B5.2 D6.2 G5.3 A5.1 | B5.8 | C6.2 C6.2 C6.3 C6.1 | C6.2 B5.2 B5.2 B5.2 | D6.2 D6.2 C6.2 A5.2 | G5.8",
            lead: Bell,
            second: Brass,
            arp: Harp,
            arp_steps: "....0.......2...",
            bass: "x.......f.......",
            bass_cut: 340.0,
            drums: &[(Drum::Sleigh, 0.3, "x...x...x...x..."), (Drum::Kick, 0.42, "x.......x......."), (Drum::Snare, 0.18, "....x.......x..."), (Drum::Sleigh, 0.14, "..x...x...x...x.")],
            pad_cut: 900.0,
            air: Air::Sleighs,
        },
        // Industrielles Grauen
        Area::Shelter => Style {
            bpm: 90.0,
            beats: 4,
            chords: "Am Am F F Am Am E E | Dm Bdim Am F Dm Bb E E",
            theme: "A4.4 Bb4.4 | A4.6 E5.2 | F5.4 E5.4 | C5.8 | A4.4 Eb5.4 | E5.6 C5.2 | B4.3 D5.1 G#4.4 | E5.8 |
                    F5.4 D5.4 | F5.2 D5.2 B4.4 | E5.4 C5.4 | A4.6 C5.2 | F5.4 A5.4 | Bb5.3 A5.1 F5.4 | G#5.4 E5.4 | E5.8",
            lead: Organ,
            second: Soft,
            arp: MusicBox,
            arp_steps: "0.....1.....2...",
            bass: "x..x....x..x..x.",
            bass_cut: 480.0,
            drums: &[(Drum::Kick, 0.6, "x..x......x....."), (Drum::Clank, 0.3, "....x.......x..."), (Drum::Hat, 0.12, "x.xxx.x.x.xxx.xx"), (Drum::Snare, 0.3, "............x...")],
            pad_cut: 330.0,
            air: Air::Creaks,
        },
        // Verstimmte Spieldose
        Area::Nightmare => Style {
            bpm: 138.0,
            beats: 3,
            chords: "Em Em Cm Cm Em Em B B | Am Fm Em Cm Am Bb B B",
            theme: "B5.2 G5.2 E5.2 | F#5.2 G5.2 B5.2 | C6.2 G5.2 Eb5.2 | D5.2 Eb5.2 G5.2 | B5.2 G5.2 E5.2 | A5.2 B5.2 E6.2 | D#6.2 B5.2 F#5.2 | B5.6 |
                    C6.4 A5.2 | Ab5.4 F5.2 | G5.2 B5.2 E6.2 | Eb6.4 C6.2 | E6.2 C6.2 A5.2 | D6.2 Bb5.2 F5.2 | D#6.2 F#5.2 A5.2 | B5.6",
            lead: MusicBox,
            second: Organ,
            arp: MusicBox,
            arp_steps: "0...1...2...",
            bass: "x.....x.....",
            bass_cut: 400.0,
            drums: &[(Drum::Kick, 0.55, "x.x........."), (Drum::Block, 0.2, "x.....x....."), (Drum::Snare, 0.18, "........x..."), (Drum::Shaker, 0.12, "..x..x..x..x")],
            pad_cut: 380.0,
            air: Air::Heartbeat,
        },
        // Totentanz auf Knochen
        Area::Graveyard => Style {
            bpm: 130.0,
            beats: 4,
            chords: "Dm C Dm Dm Gm Dm A Dm | Bb F Gm Dm Gm Dm A A",
            theme: "F5.2 E5.2 F5.2 D5.2 | E5.2 C5.2 E5.4 | D5.2 F5.2 A5.2 D6.2 | D5.6 r.2 | G5.2 Bb5.2 D6.2 Bb5.2 | A5.2 F5.2 D5.4 | C#5.2 E5.2 G5.2 E5.2 | D5.8 |
                    D6.4 Bb5.4 | C6.3 A5.1 F5.4 | Bb5.3 A5.1 G5.4 | A5.4 F5.4 | D6.2 C6.2 Bb5.2 G5.2 | F6.2 D6.2 A5.4 | C#6.4 E6.4 | A5.8",
            lead: Bones,
            second: Organ,
            arp: Bones,
            arp_steps: "0.2.1.2.0.2.1.3.",
            bass: "x...f...x...f...",
            bass_cut: 380.0,
            drums: &[(Drum::Kick, 0.48, "x.......x......."), (Drum::Block, 0.26, "x..x..x.x..x..xx"), (Drum::Snare, 0.2, "....x.......x..."), (Drum::Shaker, 0.1, "..x...x...x...x.")],
            pad_cut: 400.0,
            air: Air::Howls,
        },
    }
}

/// `C#5` wird zur MIDI-Nummer 73.
fn pitch(name: &str) -> f32 {
    let mut chars = name.chars();
    let base = match chars.next() {
        Some('C') => 0,
        Some('D') => 2,
        Some('E') => 4,
        Some('F') => 5,
        Some('G') => 7,
        Some('A') => 9,
        Some('B') => 11,
        _ => panic!("Ton {name}"),
    };
    let rest = chars.as_str();
    let (shift, octave) = if let Some(o) = rest.strip_prefix('#') { (1, o) } else if let Some(o) = rest.strip_prefix('b') { (-1, o) } else { (0, rest) };
    let octave: i32 = octave.parse().unwrap_or_else(|_| panic!("Oktave {name}"));
    (12 * (octave + 1) + base + shift) as f32
}

/// Grundton im Bass und Dreiklang zwischen e' und dis''.
fn chord(name: &str) -> (f32, [f32; 3]) {
    let long = if name[1..].starts_with(['#', 'b']) { 2 } else { 1 };
    let root = pitch(&format!("{}2", &name[..long]));
    let steps = match &name[long..] {
        "" => [0.0, 4.0, 7.0],
        "m" => [0.0, 3.0, 7.0],
        "dim" => [0.0, 3.0, 6.0],
        kind => panic!("Akkord {kind}"),
    };
    let mut notes = steps.map(|s| (root + s - 4.0).rem_euclid(12.0) + 64.0);
    notes.sort_by(f32::total_cmp);
    // Unter e verschwindet der Bass auf kleinen Lautsprechern.
    (if root < 40.0 { root } else { root - 12.0 }.max(31.0), notes)
}

struct Note {
    /// Beginn und Dauer in Achteln.
    start: f32,
    long: f32,
    pitch: Option<f32>,
}

fn melody(text: &str) -> Vec<Vec<Note>> {
    let mut start = 0.0;
    text.split('|')
        .map(|bar| {
            bar.split_whitespace()
                .map(|token| {
                    let (name, long) = token.split_once('.').unwrap_or_else(|| panic!("Note {token}"));
                    let long: f32 = long.parse().unwrap_or_else(|_| panic!("Dauer {token}"));
                    let note = Note { start, long, pitch: (name != "r").then(|| pitch(name)) };
                    start += long;
                    note
                })
                .collect()
        })
        .collect()
}

fn sine(f: f32, t: f32) -> f32 {
    (TAU * f * t).sin()
}

const LEAD: Patch = Patch { detune: 0.1, sub: 0.15, cutoff: 2200.0, sweep: 1600.0, sweep_time: 0.25, resonance: 0.5, attack: 0.012, release: 0.22, decay: 2.4, drive: 1.8, width: 0.7 };
const SOFT: Patch = Patch { detune: 0.08, sub: 0.2, cutoff: 900.0, sweep: 900.0, sweep_time: 0.12, resonance: 0.7, attack: 0.02, release: 0.3, decay: 0.9, drive: 1.0, width: 0.8 };
const BRASS: Patch = Patch { detune: 0.07, sub: 0.35, cutoff: 700.0, sweep: 1700.0, sweep_time: 0.35, resonance: 0.75, attack: 0.045, release: 0.16, decay: 0.0, drive: 1.7, width: 0.5 };

impl Timbre {
    /// Gleicht die Lautheit der Instrumente an.
    fn gain(self) -> f32 {
        match self {
            Timbre::Lead => 0.095,
            Timbre::Soft => 0.12,
            Timbre::Brass => 0.12,
            Timbre::Bell => 0.13,
            Timbre::MusicBox => 0.17,
            Timbre::Marimba => 0.26,
            Timbre::Bones => 0.22,
            Timbre::Flute => 0.13,
            Timbre::Organ => 0.075,
            Timbre::Harp => 0.2,
        }
    }

    fn play(self, m: &mut Mix, start: f32, length: f32, note: f32, volume: f32, pan: f32) {
        let v = volume * self.gain();
        let f = hz(note);
        let held = |t: f32, attack: f32, release: f32| (t / attack).min(1.0) * ((length + release - t) / release).clamp(0.0, 1.0);
        match self {
            Timbre::Lead => m.voice(start, length, note, v, pan, 0.5, LEAD),
            Timbre::Soft => m.voice(start, length, note, v, pan, 0.6, SOFT),
            Timbre::Brass => m.voice(start, length, note, v, pan, 0.4, BRASS),
            Timbre::Bell => m.bell(start, note, v, pan),
            Timbre::MusicBox => {
                // Leicht verstimmt und zittrig, wie ein altes Spielwerk
                let off = f * (1.0 + 0.006 * (note * 12.9 + start * 3.1).sin());
                m.hit(start, 1.6, pan, 0.7, |t| {
                    let ping = sine(off * 6.27, t) * (-t * 14.0).exp() * 0.25 + sine(off * 2.0, t) * (-t * 5.0).exp() * 0.3;
                    (sine(off, t) * (1.0 + 0.12 * sine(5.3, t)) + ping) * v * (-t * 3.2).exp() * (t * 900.0).min(1.0)
                });
            }
            Timbre::Marimba => m.hit(start, 0.8, pan, 0.4, |t| {
                (sine(f, t) + sine(f * 3.93, t) * 0.4 * (-t * 22.0).exp() + sine(f * 9.2, t) * 0.12 * (-t * 60.0).exp()) * v * (-t * 7.5).exp() * (t * 700.0).min(1.0)
            }),
            Timbre::Bones => m.hit(start, 0.45, pan, 0.35, |t| {
                (sine(f, t) * 0.8 + sine(f * 3.0, t) * 0.5 * (-t * 18.0).exp() + sine(f * 6.1, t) * 0.35 * (-t * 45.0).exp()) * v * (-t * 14.0).exp() * (t * 1500.0).min(1.0)
            }),
            Timbre::Flute => {
                let mut noise = Noise((start * 1000.0) as u32 * 31 + 7);
                let mut air = 0.0;
                m.hit(start, length + 0.14, pan, 0.6, |t| {
                    air += (noise.next() - air) * 0.35;
                    let phase = TAU * f * t + 0.09 * f / 100.0 * (TAU * 5.2 * t).sin() * ((t - 0.15) * 4.0).clamp(0.0, 1.0);
                    (phase.sin() + 0.22 * (phase * 2.0).sin() + 0.07 * (phase * 3.0).sin() + air * 0.16) * v * held(t, 0.05, 0.14)
                });
            }
            Timbre::Organ => m.hit(start, length + 0.06, pan, 0.45, |t| {
                let shake = 1.0 + 0.1 * sine(6.4, t);
                (sine(f * 0.5, t) * 0.6 + sine(f, t) + sine(f * 2.0, t) * 0.7 + sine(f * 3.0, t) * 0.4 + sine(f * 4.0, t) * 0.35 + sine(f * 6.0, t) * 0.15) * shake * v * held(t, 0.012, 0.06)
            }),
            Timbre::Harp => {
                // Gezupfte Saite: ein Rauschstoß, der im Kreis läuft und dabei weicher wird
                let mut noise = Noise(note as u32 * 131 + (start * 100.0) as u32 + 3);
                let size = (RATE / f) as usize;
                let mut string: Vec<f32> = (0..size).map(|_| noise.next()).collect();
                let mut at = 0;
                m.hit(start, 1.8, pan, 0.55, |_| {
                    let next = (at + 1) % size;
                    let out = string[at];
                    string[at] = (string[at] + string[next]) * 0.498;
                    at = next;
                    out * v
                });
            }
        }
    }
}

impl Drum {
    fn play(self, m: &mut Mix, start: f32, volume: f32, seed: u32) {
        let mut noise = Noise(seed.wrapping_mul(7919) | 1);
        match self {
            Drum::Kick => m.kick(start, volume),
            Drum::Snare => m.snare(start, volume, seed),
            Drum::Hat => m.hat(start, volume, false, -0.25, seed),
            Drum::Open => m.hat(start, volume, true, 0.2, seed),
            Drum::Clap => m.hit(start, 0.25, 0.1, 0.4, |t| {
                let bursts = if t < 0.03 { (1.0 - (t % 0.01) * 80.0).max(0.0) } else { (-(t - 0.03) * 22.0).exp() };
                noise.next() * bursts * volume * 0.7
            }),
            Drum::Tom => {
                let f = [82.0, 98.0, 116.0][seed as usize % 3];
                m.hit(start, 0.5, [-0.4, 0.0, 0.4][seed as usize % 3], 0.3, |t| {
                    (TAU * (f * t + 2.2 * (1.0 - (-t * 18.0).exp()))).sin() * (-t * 8.0).exp() * volume + noise.next() * (-t * 90.0).exp() * volume * 0.3
                });
            }
            Drum::Shaker => m.hit(start, 0.09, 0.35, 0.1, |t| noise.next() * (t * 60.0).min(1.0) * (-t * 45.0).exp() * volume),
            Drum::Sleigh => m.hit(start, 0.3, 0.25, 0.3, |t| {
                let ring = sine(4180.0, t) + sine(5370.0, t) + sine(6890.0, t) * 0.7;
                (ring * 0.3 + noise.next() * 0.25) * (-t * 13.0).exp() * volume
            }),
            Drum::Clank => m.hit(start, 0.7, -0.3, 0.6, |t| {
                (sine(417.0, t) + sine(683.0, t) + sine(1129.0, t) * 0.8 + sine(1861.0, t) * 0.5) * (-t * 8.0).exp() * volume * 0.5 + noise.next() * (-t * 70.0).exp() * volume
            }),
            Drum::Block => {
                let f = [780.0, 1040.0][seed as usize % 2];
                m.hit(start, 0.12, 0.3, 0.3, |t| (sine(f, t) + 0.5 * sine(f * 2.4, t)) * (-t * 42.0).exp() * volume);
            }
        }
    }
}

impl Air {
    fn play(self, m: &mut Mix, start: f32, seed: u32) {
        let mut noise = Noise(seed.wrapping_mul(104_729) | 1);
        let (mut a, mut b) = (0.0f32, 0.0f32);
        let pan = noise.next() * 0.6;
        let arch = |t: f32, long: f32| (t / long * std::f32::consts::PI).sin().max(0.0);
        match self {
            Air::Foghorn => m.hit(start, 3.2, pan, 0.8, |t| {
                ((sine(73.4, t) + sine(110.0, t) * 0.7 + sine(146.8, t) * 0.4) * 1.6).tanh() * (t * 3.0).min(1.0) * ((3.2 - t) * 1.4).min(1.0) * 0.11
            }),
            Air::Crowd => m.hit(start, 3.0, pan, 0.6, |t| {
                a += (noise.next() - a) * 0.12;
                a * arch(t, 3.0) * (0.7 + 0.3 * sine(7.0, t)) * 0.16
            }),
            Air::Anvil => Drum::Clank.play(m, start, 0.22, seed),
            Air::Drips => {
                for i in 0..5 {
                    let f = 900.0 + 700.0 * (noise.next() + 1.0);
                    let at = start + i as f32 * 0.37 + noise.next() * 0.12 + 0.12;
                    m.hit(at, 0.25, noise.next() * 0.8, 1.0, |t| (TAU * (f * t + f * 1.5 * t * t)).sin() * (-t * 24.0).exp() * 0.09);
                }
            }
            Air::Wind => m.hit(start, 4.5, pan, 0.5, |t| {
                let k = 0.03 + 0.05 * arch(t, 4.5);
                a += (noise.next() - a) * k;
                a * arch(t, 4.5) * 0.4
            }),
            Air::Bubbles => {
                for i in 0..9 {
                    let f = 260.0 + 260.0 * (noise.next() + 1.0);
                    let at = start + i as f32 * 0.13 + noise.next() * 0.05 + 0.05;
                    m.hit(at, 0.13, noise.next() * 0.7, 0.6, |t| (TAU * (f * t + f * 5.0 * t * t)).sin() * arch(t, 0.13) * 0.09);
                }
            }
            Air::Beeps => {
                for i in 0..6 {
                    let f = [1046.5, 1568.0, 1244.5, 2093.0][(seed as usize + i * 3) % 4];
                    m.hit(start + i as f32 * 0.117, 0.07, pan, 0.8, |t| sine(f, t) * arch(t, 0.07) * 0.05);
                }
            }
            Air::Rumble => m.hit(start, 4.0, pan, 0.3, |t| {
                a += (noise.next() - a) * 0.018;
                b += (a - b) * 0.05;
                (b * 9.0).tanh() * arch(t, 4.0) * 0.28
            }),
            Air::Birds => {
                for i in 0..7 {
                    let f = 2400.0 + 500.0 * noise.next();
                    let at = start + i as f32 * 0.16 + if i > 3 { 0.4 } else { 0.0 };
                    let bend = 6.0 * noise.next();
                    m.hit(at, 0.11, pan, 0.5, |t| (TAU * (f * t + f * bend * 0.5 * t * t)).sin() * arch(t, 0.11) * 0.05);
                }
            }
            Air::Sleighs => {
                for i in 0..8 {
                    Drum::Sleigh.play(m, start + i as f32 * 0.163, 0.1, seed + i);
                }
            }
            Air::Creaks => m.hit(start, 1.7, pan, 0.9, |t| {
                // Rostige Tür: ruckelnde Reibung mit steigendem Ton
                let f = 210.0 + 130.0 * t + 30.0 * sine(3.1, t);
                a = (a + (24.0 + 30.0 * t) / RATE).fract();
                saw((f * t).fract(), f / RATE) * (-a * 5.0).exp() * arch(t, 1.7) * 0.1
            }),
            Air::Heartbeat => {
                for i in 0..4 {
                    m.kick(start + i as f32 * 1.0, 0.3);
                    m.kick(start + i as f32 * 1.0 + 0.24, 0.2);
                }
            }
            Air::Howls => m.hit(start, 2.8, pan, 1.0, |t| {
                let f = 300.0 + 190.0 * (1.0 - (-t * 2.2).exp()) - 90.0 * (t - 1.6).max(0.0) + 5.0 * sine(5.5, t);
                a += f / RATE;
                ((TAU * a).sin() + 0.25 * (TAU * a * 2.0).sin()) * arch(t, 2.8) * 0.07
            }),
        }
    }
}

/// Feste Bauteile eines Stücks, in Sekunden umgerechnet.
struct Score {
    s: Style,
    chords: Vec<(f32, [f32; 3])>,
    melody: Vec<Note>,
    step: f32,
    bar: f32,
}

/// Die Form läuft zweimal: erst schlicht, dann mit zweiter Stimme.
const ROUNDS: usize = 2;

impl Score {
    fn new(area: Area) -> Score {
        let s = style(area);
        let step = 60.0 / s.bpm / 4.0;
        Score {
            chords: s.chords.split_whitespace().filter(|c| *c != "|").map(chord).collect(),
            melody: melody(s.theme).into_iter().flatten().collect(),
            step,
            bar: step * 4.0 * s.beats as f32,
            s,
        }
    }

    fn bars(&self) -> usize {
        self.chords.len() * ROUNDS
    }

    fn mix(&self) -> Mix {
        Mix::new(self.bars() as f32 * self.bar)
    }

    fn sing(&self, m: &mut Mix, round: usize, timbre: Timbre, shift: f32, volume: f32, pan: f32) {
        let begin = (round * self.chords.len()) as f32 * self.bar;
        for n in &self.melody {
            if let Some(p) = n.pitch {
                timbre.play(m, begin + n.start * self.step * 2.0, n.long * self.step * 1.86, p + shift, volume, pan);
            }
        }
    }

    fn drums(&self, m: &mut Mix, bar: usize, loud: f32) {
        for (k, (drum, volume, pattern)) in self.s.drums.iter().enumerate() {
            for (i, _) in pattern.char_indices().filter(|(_, c)| *c == 'x') {
                drum.play(m, bar as f32 * self.bar + i as f32 * self.step, volume * loud, (bar * 97 + i * 7 + k * 13) as u32 + 1);
            }
        }
    }

    fn ground(&self) -> Samples {
        let mut m = self.mix();
        let pad = Patch { detune: 0.12, sub: 0.1, cutoff: self.s.pad_cut, sweep: self.s.pad_cut, sweep_time: 1.2, resonance: 0.8, attack: 0.35, release: 0.8, decay: 0.0, drive: 1.0, width: 0.95 };
        let deep = Patch { detune: 0.05, sub: 1.1, cutoff: 150.0, sweep: 90.0, sweep_time: 0.6, resonance: 0.8, attack: 0.04, release: 0.3, decay: 0.0, drive: 1.5, width: 0.2 };
        for bar in 0..self.bars() {
            let start = bar as f32 * self.bar;
            let (root, notes) = self.chords[bar % self.chords.len()];
            for note in notes {
                m.voice(start, self.bar, note - 12.0, 0.07, 0.0, 0.6, pad);
            }
            m.voice(start, self.bar * 0.9, root, 0.13, 0.0, 0.05, deep);
            for (i, c) in self.s.arp_steps.char_indices() {
                if let Some(d) = c.to_digit(10) {
                    let note = if d == 3 { notes[0] + 12.0 } else { notes[d as usize] };
                    self.s.arp.play(&mut m, start + i as f32 * self.step, self.step * 1.6, note, 0.5, if i % 4 < 2 { -0.45 } else { 0.45 });
                }
            }
            if bar % 4 == 1 {
                self.s.air.play(&mut m, start + self.bar * 0.3, bar as u32 * 5 + 3);
            }
        }
        m.finish(self.step * 3.0)
    }

    fn run(&self) -> Samples {
        let mut m = self.mix();
        let bass = Patch { detune: 0.08, sub: 0.8, cutoff: self.s.bass_cut, sweep: self.s.bass_cut * 3.0, sweep_time: 0.07, resonance: 0.45, attack: 0.004, release: 0.05, decay: 0.38, drive: 2.0, width: 0.3 };
        for bar in 0..self.bars() {
            let start = bar as f32 * self.bar;
            let (root, notes) = self.chords[bar % self.chords.len()];
            self.drums(&mut m, bar, 1.0);
            for (i, c) in self.s.bass.char_indices() {
                let jump = match c {
                    'x' => 0.0,
                    'o' => 12.0,
                    'f' => 7.0,
                    _ => continue,
                };
                m.voice(start + i as f32 * self.step, self.step * 1.7, root + jump, 0.24, 0.0, 0.03, bass);
            }
            if bar % 8 == 7 {
                // Überleitung
                for k in 0..4 {
                    Drum::Tom.play(&mut m, start + self.bar - (4 - k) as f32 * self.step, 0.3, 2 - k.min(2) as u32);
                }
            }
            if bar >= self.chords.len() {
                for i in (2..self.s.beats * 4).step_by(4) {
                    self.s.arp.play(&mut m, start + i as f32 * self.step, self.step * 1.5, notes[i / 4 % 3] + 12.0, 0.4, if i % 8 == 2 { -0.6 } else { 0.6 });
                }
            }
        }
        self.sing(&mut m, 0, self.s.lead, 0.0, 1.0, 0.0);
        self.sing(&mut m, 1, self.s.lead, 0.0, 0.85, -0.2);
        self.sing(&mut m, 1, self.s.second, -12.0, 0.8, 0.25);
        m.finish(self.step * 3.0)
    }

    /// Dieselbe Welt in Aufruhr: verzerrter Bass, Akkordschläge, doppelte Trommeln.
    fn clash(&self) -> Samples {
        let mut m = self.mix();
        let bass = Patch { detune: 0.15, sub: 0.7, cutoff: 420.0, sweep: 2000.0, sweep_time: 0.07, resonance: 0.34, attack: 0.003, release: 0.03, decay: 0.32, drive: 4.0, width: 0.5 };
        let stab = Patch { detune: 0.18, sub: 0.2, cutoff: 900.0, sweep: 3400.0, sweep_time: 0.14, resonance: 0.45, attack: 0.004, release: 0.2, decay: 0.35, drive: 2.6, width: 1.0 };
        let steps = self.s.beats * 4;
        // Schnelle Stücke bekommen Achtel, langsame Sechzehntel.
        let pulse = if self.s.bpm > 160.0 { 2 } else { 1 };
        for bar in 0..self.bars() {
            let start = bar as f32 * self.bar;
            let at = |i: usize| start + i as f32 * self.step;
            let (root, notes) = self.chords[bar % self.chords.len()];
            self.drums(&mut m, bar, 0.7);
            for i in (0..steps).step_by(pulse) {
                let seed = (bar * steps + i) as u32 + 4000;
                if i % 8 == 0 || i % 8 == 3 * pulse {
                    m.kick(at(i), 0.45);
                } else {
                    let jump = [0.0, 0.0, 1.0, 0.0, 12.0, 0.0, 0.0, 10.0][i % 8];
                    m.voice(at(i), self.step * pulse as f32 * 0.85, root + jump, 0.19, 0.0, 0.03, bass);
                }
                m.hat(at(i), if i % 4 == 2 { 0.17 } else { 0.06 }, i % 4 == 2, 0.2, seed);
            }
            for beat in (1..self.s.beats).step_by(2) {
                m.snare(at(beat * 4), 0.36, (bar * 4 + beat) as u32 + 31);
            }
            for i in [0, 3, 6] {
                for note in notes {
                    m.voice(at(i), 0.13, note, 0.045, 0.0, 0.45, stab);
                }
            }
            if bar % 4 == 3 {
                for k in 0..4 {
                    m.snare(at(steps - 4 + k), 0.16 + k as f32 * 0.06, (bar * 7 + k) as u32 + 900);
                }
            }
        }
        // Das Thema bleibt erkennbar, nur grimmiger und eine Oktave tiefer gedoppelt.
        self.sing(&mut m, 0, self.s.lead, 0.0, 0.8, 0.0);
        self.sing(&mut m, 0, Timbre::Brass, -12.0, 0.8, 0.0);
        self.sing(&mut m, 1, Timbre::Lead, 0.0, 0.85, -0.15);
        self.sing(&mut m, 1, Timbre::Brass, -12.0, 0.9, 0.15);
        m.finish(self.step * 2.0)
    }
}

/// Bringt jede Spur auf dieselbe Lautheit; Spitzen werden weich begrenzt.
fn level(mut samples: Samples, goal: f32) -> Samples {
    let power = (samples.iter().flatten().map(|v| v * v).sum::<f32>() / samples.len() as f32 / 2.0).sqrt();
    let gain = goal / power.max(1e-4);
    for v in samples.iter_mut().flatten() {
        let x = *v * gain;
        *v = if x.abs() > 0.6 { x.signum() * (0.6 + 0.35 * ((x.abs() - 0.6) / 0.35).tanh()) } else { x };
    }
    samples
}

/// Spur 0 Fläche, 1 Lauf, 2 Boss.
pub fn track(area: Area, layer: usize) -> Samples {
    let samples = match (area, layer) {
        (Area::Neon, 0) => neon::ground(),
        (Area::Neon, 1) => neon::run(),
        (Area::Neon, _) => neon::clash(),
        (_, 0) => Score::new(area).ground(),
        (_, 1) => Score::new(area).run(),
        _ => Score::new(area).clash(),
    };
    level(samples, [0.1, 0.15, 0.17][layer])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_fill_every_bar() {
        for area in Area::ALL {
            let s = style(area);
            let score = Score::new(area);
            assert_eq!(score.chords.len(), 16, "{area:?}");
            let bars = melody(s.theme);
            assert_eq!(bars.len(), 16, "{area:?}");
            for (i, bar) in bars.iter().enumerate() {
                assert_eq!(bar.iter().map(|n| n.long).sum::<f32>(), s.beats as f32 * 2.0, "{area:?} Takt {}", i + 1);
            }
            for pattern in s.drums.iter().map(|d| d.2).chain([s.bass, s.arp_steps]) {
                assert_eq!(pattern.len(), s.beats * 4, "{area:?}: {pattern}");
            }
        }
    }

    /// Lange Töne müssen meist im Akkord liegen, sonst klingt es falsch.
    #[test]
    fn melodies_fit_their_chords() {
        for area in Area::ALL {
            let s = style(area);
            let score = Score::new(area);
            let (mut inside, mut all) = (0.0, 0.0);
            for n in &score.melody {
                let Some(p) = n.pitch else { continue };
                let bar = (n.start / (s.beats as f32 * 2.0)) as usize;
                let fits = score.chords[bar].1.iter().any(|c| (c - p).rem_euclid(12.0) == 0.0);
                all += n.long;
                inside += if fits { n.long } else { 0.0 };
            }
            println!("{area:?}: {:.0} % der Melodie im Akkord", inside / all * 100.0);
            assert!(inside / all > 0.5, "{area:?}");
        }
    }

    #[test]
    fn every_world_has_clean_music() {
        std::thread::scope(|scope| {
            for area in Area::ALL {
                scope.spawn(move || {
                    let started = std::time::Instant::now();
                    let layers: Vec<Samples> = (0..LAYERS).map(|l| track(area, l)).collect();
                    assert!(layers.iter().all(|l| l.len() == layers[0].len()), "{area:?}: Spuren verschieden lang");
                    for (l, samples) in layers.iter().enumerate() {
                        let peak = samples.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs()));
                        assert!(samples.iter().flatten().all(|v| v.is_finite()), "{area:?} {l}: ungültig");
                        assert!(peak > 0.15 && peak <= 0.96, "{area:?} {l}: Spitze {peak}");
                        // Keine Lücke: jede halbe Sekunde ist etwas zu hören, und die Schleife schließt ohne Knacks.
                        for part in samples.chunks_exact(RATE as usize / 2) {
                            let power = (part.iter().flatten().map(|v| v * v).sum::<f32>() / part.len() as f32 / 2.0).sqrt();
                            assert!(power > 0.004, "{area:?} {l}: Stille");
                        }
                        let jump = (samples[0][0] - samples[samples.len() - 1][0]).abs();
                        assert!(jump < 0.35, "{area:?} {l}: Knacks {jump}");
                    }
                    println!("{area:?}: {:.0} s Musik in {:.1} s", layers[0].len() as f32 / RATE, started.elapsed().as_secs_f32());
                });
            }
        });
    }
}
