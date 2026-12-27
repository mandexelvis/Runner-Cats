//! Schwierigkeitsstufen und was sie am Spiel ändern.

use crate::track::depth;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
    Brutal,
}

pub struct Rules {
    /// Anteil des Schadens, der hinter einem Tor übrig bleibt.
    pub behind_gate: f32,
    /// Faktor auf das Leben von Hunden und Kisten.
    pub health: f32,
    /// Faktor auf das Leben der Bosse. Er sinkt sogar, weil das Rudel geschwächt ankommt
    /// und die Kämpfe sonst minutenlang dauern.
    pub boss: f32,
    /// Faktor auf die Katzen, die ein Biss kostet.
    pub bite: f32,
    /// Faktor auf die Pause zwischen zwei Bossangriffen.
    pub pause: f32,
    /// Faktor auf gesammelte Fische.
    pub fish: f32,
    /// Zusätzlicher Schaden je Niederlage im selben Level, damit niemand ewig festhängt.
    pub spite: f32,
}

impl Rules {
    /// Faktor auf das Leben der Hunde in einem Level (ab 0), `None` im Endlosmodus.
    /// Am Anfang fehlt noch Ausrüstung, spät ist sie ausgereizt: Dort zählt der Aufschlag nur teilweise.
    pub fn health_at(&self, level: Option<usize>) -> f32 {
        let share = level.map_or(0.6, |l| {
            let l = depth(l);
            (0.35 + l * 0.13).min(1.0) - ((l - 18.0) / 12.0).clamp(0.0, 1.0) * 0.75
        });
        1.0 + (self.health - 1.0) * share
    }
}

impl Difficulty {
    pub const ALL: [Difficulty; 4] = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard, Difficulty::Brutal];

    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Easy => "Gemütlich",
            Difficulty::Normal => "Normal",
            Difficulty::Hard => "Schwer",
            Difficulty::Brutal => "Krallenhart",
        }
    }

    pub fn rules(self) -> Rules {
        match self {
            Difficulty::Easy => Rules { behind_gate: 0.75, health: 1.0, boss: 1.0, bite: 1.0, pause: 1.1, fish: 1.0, spite: 0.15 },
            Difficulty::Normal => Rules { behind_gate: 0.5, health: 1.8, boss: 0.9, bite: 1.0, pause: 1.0, fish: 1.1, spite: 0.12 },
            Difficulty::Hard => Rules { behind_gate: 0.4, health: 2.4, boss: 0.85, bite: 1.25, pause: 0.9, fish: 1.35, spite: 0.08 },
            Difficulty::Brutal => Rules { behind_gate: 0.3, health: 2.8, boss: 0.8, bite: 1.4, pause: 0.85, fish: 1.7, spite: 0.05 },
        }
    }

    /// Kurze Erklärung für das Menü, aus den Regeln abgeleitet.
    pub fn summary(self) -> String {
        let r = self.rules();
        let percent = |v: f32| (v * 100.0).round() as i32;
        format!("Hunde: bis {} % Leben   Schaden hinter Toren: {} %   Fische: {} %", percent(r.health), percent(r.behind_gate), percent(r.fish))
    }
}
