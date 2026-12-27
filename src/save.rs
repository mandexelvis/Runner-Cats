//! Einstellungen, Fortschritt und Ausrüstung unter %APPDATA%\RunnerCats.

use crate::difficulty::Difficulty;
use crate::sim::Loadout;
use crate::track::{LEVELS, LEVELS_PER_AREA};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::{fs, io};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music: f32,
    pub sound: f32,
    pub fullscreen: bool,
    pub shadows: bool,
    pub reflections: bool,
    pub shake: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { music: 0.5, sound: 0.7, fullscreen: false, shadows: true, reflections: true, shake: true }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Upgrade {
    Cats,
    Power,
    Rate,
    Nose,
    Catnip,
    Drone,
}

impl Upgrade {
    pub const ALL: [Upgrade; 6] = [Upgrade::Cats, Upgrade::Power, Upgrade::Rate, Upgrade::Nose, Upgrade::Catnip, Upgrade::Drone];

    pub fn name(self) -> &'static str {
        match self {
            Upgrade::Cats => "Startrudel",
            Upgrade::Power => "Scharfe Krallen",
            Upgrade::Rate => "Flinke Pfoten",
            Upgrade::Nose => "Fischnase",
            Upgrade::Catnip => "Katzenminze",
            Upgrade::Drone => "Startdrohne",
        }
    }

    pub fn effect(self, step: usize) -> String {
        let s = step as i32;
        match self {
            Upgrade::Cats => format!("{} Katzen zu Beginn", 5 + 2 * s),
            Upgrade::Power => format!("+{} % Schaden", 8 * s),
            Upgrade::Rate => format!("+{} % Feuerrate", 6 * s),
            Upgrade::Nose => format!("+{} % Fische", 10 * s),
            Upgrade::Catnip => format!("+{} % Aufladung und Dauer", 8 * s),
            Upgrade::Drone => format!("{s} {} zu Beginn", if s == 1 { "Drohne" } else { "Drohnen" }),
        }
    }

    pub fn most(self) -> usize {
        if self == Upgrade::Drone { 2 } else { 15 }
    }

    pub fn cost(self, step: usize) -> i32 {
        let (base, growth) = match self {
            Upgrade::Cats => (30.0, 1.27f32),
            Upgrade::Power | Upgrade::Rate => (40.0, 1.27),
            Upgrade::Nose | Upgrade::Catnip => (35.0, 1.3),
            Upgrade::Drone => (300.0, 3.0),
        };
        ((base * growth.powi(step as i32) / 5.0).round() * 5.0) as i32
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub fish: i32,
    /// Sterne je Level, 0 heißt noch nicht geschafft.
    pub stars: Vec<u8>,
    pub upgrades: [usize; 6],
    pub difficulty: Difficulty,
    /// Beste Strecke im Endlosmodus in Metern, je Schwierigkeitsstufe.
    pub records: [i32; 4],
    /// Zuletzt verlorenes Level und die Niederlagen dort in Folge.
    pub stuck: (usize, u32),
    /// Rekord aus der Zeit vor den Stufen, siehe `migrate`.
    #[serde(skip_serializing)]
    pub best: i32,
    pub best_kills: u32,
}

impl Progress {
    /// Übernimmt Stände älterer Fassungen. Deren Regeln entsprachen am ehesten der leichtesten Stufe.
    pub fn migrate(mut self) -> Progress {
        self.widen();
        self.records[Difficulty::Easy as usize] = self.records[Difficulty::Easy as usize].max(self.best);
        self.best = 0;
        self
    }

    /// Früher gab es 50 Level: Da hatten die Welten ab der Höhle nur drei Level, das dritte mit dem Boss.
    /// In besiegten Welten zählen die neuen Level mit einem Stern als geschafft, damit niemand zurückfällt.
    fn widen(&mut self) {
        const CITY: usize = 20;
        const OLD_LEVELS: usize = 50;
        if self.stars.len() > OLD_LEVELS {
            return;
        }
        let moved = |old: usize| match old.checked_sub(CITY) {
            Some(n) => CITY + n / 3 * LEVELS_PER_AREA + if n % 3 == 2 { LEVELS_PER_AREA - 1 } else { n % 3 },
            None => old,
        };
        let old = std::mem::take(&mut self.stars);
        if old.is_empty() {
            return;
        }
        self.stars.resize(LEVELS, 0);
        for (i, stars) in old.into_iter().enumerate() {
            let level = moved(i);
            self.stars[level] = stars;
            if i >= CITY && (i - CITY) % 3 == 2 && stars > 0 {
                self.stars[level - 2..level].fill(1);
            }
        }
        self.stuck.0 = moved(self.stuck.0);
    }

    pub fn record(&mut self) -> &mut i32 {
        &mut self.records[self.difficulty as usize]
    }

    pub fn stars_of(&self, level: usize) -> u8 {
        self.stars.get(level).copied().unwrap_or(0)
    }

    /// Erstes noch nicht geschafftes Level.
    pub fn open_level(&self) -> usize {
        (0..LEVELS).find(|l| self.stars_of(*l) == 0).unwrap_or(LEVELS - 1)
    }

    pub fn unlocked(&self, level: usize) -> bool {
        level == 0 || self.stars_of(level - 1) > 0
    }

    pub fn fail(&mut self, level: usize) {
        self.stuck = (level, if self.stuck.0 == level { self.stuck.1 + 1 } else { 1 });
    }

    /// Schadensbonus „Trotz“ nach Niederlagen im selben Level.
    pub fn spite(&self, level: usize) -> f32 {
        if self.stuck.0 == level { (self.stuck.1 as f32 * self.difficulty.rules().spite).min(1.5) } else { 0.0 }
    }

    pub fn complete(&mut self, level: usize, stars: u8) {
        if self.stuck.0 == level {
            self.stuck.1 = 0;
        }
        self.stars.resize(LEVELS, 0);
        self.stars[level] = self.stars[level].max(stars);
    }

    pub fn step(&self, upgrade: Upgrade) -> usize {
        self.upgrades[upgrade as usize].min(upgrade.most())
    }

    pub fn affordable(&self, upgrade: Upgrade) -> bool {
        let step = self.step(upgrade);
        step < upgrade.most() && self.fish >= upgrade.cost(step)
    }

    pub fn buy(&mut self, upgrade: Upgrade) -> bool {
        if !self.affordable(upgrade) {
            return false;
        }
        self.fish -= upgrade.cost(self.step(upgrade));
        self.upgrades[upgrade as usize] += 1;
        true
    }

    /// Ausrüstung für ein Level, im Endlosmodus `None`.
    pub fn loadout(&self, level: Option<usize>) -> Loadout {
        let s = |u| self.step(u) as f32;
        let spite = level.map_or(0.0, |l| self.spite(l));
        Loadout {
            cats: 5 + 2 * self.step(Upgrade::Cats) as i32,
            power: (1.0 + 0.08 * s(Upgrade::Power)) * (1.0 + spite),
            rate: 1.0 + 0.06 * s(Upgrade::Rate),
            fish: (1.0 + 0.1 * s(Upgrade::Nose)) * self.difficulty.rules().fish,
            catnip: 1.0 + 0.08 * s(Upgrade::Catnip),
            drones: self.step(Upgrade::Drone),
            difficulty: self.difficulty,
        }
    }
}

pub fn folder() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    base.join("RunnerCats")
}

/// Legt die Lizenztexte der eingebauten Bibliotheken ab, damit sie auch der einzelnen EXE beiliegen.
pub fn write_licenses() -> io::Result<PathBuf> {
    fs::create_dir_all(folder())?;
    let path = folder().join("THIRD-PARTY-LICENSES.txt");
    fs::write(&path, include_str!("../THIRD-PARTY-LICENSES.txt"))?;
    Ok(path)
}

fn load<T: Default + for<'a> Deserialize<'a>>(name: &str) -> T {
    let path = folder().join(name);
    let Ok(text) = fs::read_to_string(&path) else { return T::default() };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        // Unlesbares beiseitelegen statt beim nächsten Speichern zu überschreiben.
        let _ = fs::rename(&path, path.with_extension("defekt"));
        T::default()
    })
}

/// Erst vollständig schreiben, dann austauschen: Ein Absturz zerstört keinen Spielstand.
fn store<T: Serialize>(name: &str, value: &T) {
    let write = || -> io::Result<()> {
        fs::create_dir_all(folder())?;
        let path = folder().join(name);
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, serde_json::to_string_pretty(value).map_err(io::Error::other)?)?;
        fs::rename(&temporary, path)
    };
    if let Err(e) = write() {
        eprintln!("{name} nicht gespeichert: {e}");
    }
}

pub fn load_settings() -> Settings {
    load("settings.json")
}

pub fn store_settings(settings: &Settings) {
    store("settings.json", settings);
}

pub fn load_progress() -> Progress {
    load::<Progress>("progress.json").migrate()
}

pub fn store_progress(progress: &Progress) {
    store("progress.json", progress);
}
