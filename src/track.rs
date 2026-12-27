//! Streckenbau: Welten, Waffen, Tore und die Abfolge der Ereignisse.
//!
//! Der Bauplan rechnet mit, wie stark ein ordentlich gespieltes Rudel an jeder
//! Stelle wäre (`par`), und bemisst Hunde, Kisten und Bosse daran.

use crate::util::Rng;

pub const LEVELS_PER_AREA: usize = 5;
pub const LEVELS: usize = Area::ALL.len() * LEVELS_PER_AREA;
/// Halbe Fahrbahnbreite.
pub const HALF: f32 = 4.6;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Area {
    Neon,
    Harbor,
    Fair,
    Fortress,
    Cave,
    Clouds,
    Sea,
    Station,
    Lava,
    Meadow,
    Christmas,
    Shelter,
    Nightmare,
    Graveyard,
}

impl Area {
    pub const ALL: [Area; 14] = [
        Area::Neon,
        Area::Harbor,
        Area::Fair,
        Area::Fortress,
        Area::Cave,
        Area::Clouds,
        Area::Sea,
        Area::Station,
        Area::Lava,
        Area::Meadow,
        Area::Christmas,
        Area::Shelter,
        Area::Nightmare,
        Area::Graveyard,
    ];

    /// Nummer des ersten Levels dieser Welt.
    pub fn first_level(self) -> usize {
        self as usize * LEVELS_PER_AREA
    }

    /// Ab der Höhle rollt den Katzen etwas entgegen.
    fn has_rollers(self) -> bool {
        self as usize >= Area::Cave as usize
    }

    /// Die Welt `steps` Stationen weiter, am Ende wieder von vorn.
    pub fn ahead(self, steps: usize) -> Area {
        Area::ALL[(self as usize + steps) % Area::ALL.len()]
    }

    pub fn name(self) -> &'static str {
        match self {
            Area::Neon => "Neonstadt",
            Area::Harbor => "Nebelhafen",
            Area::Fair => "Rummelplatz",
            Area::Fortress => "Zwingerfestung",
            Area::Cave => "Tropfsteinhöhle",
            Area::Clouds => "In den Wolken",
            Area::Sea => "Unter Wasser",
            Area::Station => "Weltraumstation",
            Area::Lava => "Lavaplanet",
            Area::Meadow => "Idyllische Wiese",
            Area::Christmas => "Weihnachtsmarkt",
            Area::Shelter => "Horror-Tierheim",
            Area::Nightmare => "Albtraum",
            Area::Graveyard => "Friedhof",
        }
    }

    pub fn boss(self) -> BossKind {
        match self {
            Area::Neon => BossKind::Bruno,
            Area::Harbor => BossKind::Robot,
            Area::Fair => BossKind::Poodle,
            Area::Fortress => BossKind::Cerberus,
            Area::Cave => BossKind::Miner,
            Area::Clouds => BossKind::Thunder,
            Area::Sea => BossKind::Admiral,
            Area::Station => BossKind::Sputnik,
            Area::Lava => BossKind::Magma,
            Area::Meadow => BossKind::Dachshund,
            Area::Christmas => BossKind::Santa,
            Area::Shelter => BossKind::Doctor,
            Area::Nightmare => BossKind::Nightmare,
            Area::Graveyard => BossKind::Baron,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Weapon {
    Yarn,
    Bones,
    Laser,
    Rocket,
    Storm,
}

impl Weapon {
    pub const ALL: [Weapon; 5] = [Weapon::Yarn, Weapon::Bones, Weapon::Laser, Weapon::Rocket, Weapon::Storm];

    pub fn name(self) -> &'static str {
        match self {
            Weapon::Yarn => "Wollknäuel-Werfer",
            Weapon::Bones => "Gräten-Gatling",
            Weapon::Laser => "Laserpointer",
            Weapon::Rocket => "Thunfisch-Raketen",
            Weapon::Storm => "Fellblitz",
        }
    }

    /// Schüsse je Sekunde und Katze.
    pub fn rate(self) -> f32 {
        match self {
            Weapon::Yarn => 2.4,
            Weapon::Bones => 5.2,
            Weapon::Laser => 2.4,
            Weapon::Rocket => 1.0,
            Weapon::Storm => 1.8,
        }
    }

    pub fn damage(self) -> f32 {
        match self {
            Weapon::Yarn => 1.0,
            Weapon::Bones => 0.66,
            Weapon::Laser => 1.2,
            Weapon::Rocket => 2.2,
            Weapon::Storm => 1.35,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            Weapon::Laser => 62.0,
            Weapon::Rocket => 27.0,
            _ => 40.0,
        }
    }

    /// Übliche Wirkung einschließlich Durchschlag, Explosion und Überspringen.
    pub fn strength(self) -> f32 {
        let bonus = match self {
            Weapon::Yarn | Weapon::Bones => 1.0,
            Weapon::Laser => 1.4,
            Weapon::Rocket => 1.9,
            Weapon::Storm => 1.7,
        };
        self.rate() * self.damage() * bonus
    }

    /// Leuchtfarbe, bewusst über 1 hinaus, damit sie überstrahlt.
    pub fn color(self) -> [f32; 3] {
        match self {
            Weapon::Yarn => [1.0, 0.25, 0.75],
            Weapon::Bones => [1.0, 0.8, 0.35],
            Weapon::Laser => [1.0, 0.12, 0.1],
            Weapon::Rocket => [1.0, 0.45, 0.1],
            Weapon::Storm => [0.35, 0.65, 1.0],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    Add(f32),
    Mul(i32),
    Div(i32),
    Weapon(Weapon),
    Drone,
    Rate,
    Power,
    Shield(i32),
}

impl Op {
    pub fn good(self) -> bool {
        match self {
            Op::Add(v) => v.round() >= 0.0,
            Op::Div(_) => false,
            _ => true,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Breed {
    Pug,
    Shepherd,
    Greyhound,
    Bulldog,
    Doberman,
}

impl Breed {
    pub const ALL: [Breed; 5] = [Breed::Pug, Breed::Shepherd, Breed::Greyhound, Breed::Bulldog, Breed::Doberman];

    pub fn health(self) -> f32 {
        match self {
            Breed::Pug => 2.0,
            Breed::Shepherd => 5.0,
            Breed::Greyhound => 3.0,
            Breed::Bulldog => 34.0,
            Breed::Doberman => 13.0,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            Breed::Pug => 2.6,
            Breed::Shepherd => 3.4,
            Breed::Greyhound => 7.5,
            Breed::Bulldog => 1.5,
            Breed::Doberman => 4.4,
        }
    }

    pub fn radius(self) -> f32 {
        match self {
            Breed::Pug => 0.42,
            Breed::Shepherd => 0.5,
            Breed::Greyhound => 0.45,
            Breed::Bulldog => 1.0,
            Breed::Doberman => 0.6,
        }
    }

    /// Wie viele Katzen ein Biss kostet.
    pub fn bite(self) -> i32 {
        match self {
            Breed::Bulldog => 4,
            Breed::Doberman => 2,
            _ => 1,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BossKind {
    /// Rudelführer am Ende gewöhnlicher Level.
    Alpha,
    Bruno,
    Robot,
    Poodle,
    Cerberus,
    Miner,
    Thunder,
    Admiral,
    Sputnik,
    Magma,
    Dachshund,
    Santa,
    Doctor,
    Nightmare,
    Baron,
}

impl BossKind {
    pub fn name(self) -> &'static str {
        match self {
            BossKind::Alpha => "Rudelführer",
            BossKind::Bruno => "Bulldozer Bruno",
            BossKind::Robot => "Killerwaldi",
            BossKind::Poodle => "Madame Pudel",
            BossKind::Cerberus => "Zerberus",
            BossKind::Miner => "Grubenhund Gustav",
            BossKind::Thunder => "Donnerdogge",
            BossKind::Admiral => "Admiral Seehund",
            BossKind::Sputnik => "Kommandant Sputnik",
            BossKind::Magma => "Magmastiff",
            BossKind::Dachshund => "Waldi der Endlose",
            BossKind::Santa => "Knecht Wuffrecht",
            BossKind::Doctor => "Doktor Maulkorb",
            BossKind::Nightmare => "Nachtmops",
            BossKind::Baron => "Baron Knochen",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Prize {
    Cats(i32),
    Weapon(Weapon),
    Drone,
    Shield(i32),
    Fish(i32),
}

#[derive(Clone, Debug)]
pub enum What {
    /// `gain` ist der Zuwachs eines Zahlentors je Schadenspunkt.
    Gates { ops: [Op; 2], gain: f32 },
    Pack { breed: Breed, n: usize, health: f32, x: f32, spread: f32 },
    Crate { x: f32, health: f32, prize: Prize },
    Vacuum { x: f32, speed: f32 },
    Saw { x: f32, spin: f32 },
    /// Rollt dem Rudel entgegen: Felsbrocken, Schneebälle, Kürbisse.
    Roller { x: f32, speed: f32 },
    Fish { x: f32, sway: f32, n: usize },
    Boss { kind: BossKind, health: f32 },
    /// Nur im Endlosmodus: Hier beginnt die nächste Welt.
    Travel(Area),
}

#[derive(Clone, Debug)]
pub struct Event {
    pub z: f32,
    pub what: What,
}

/// Baut die Strecke abschnittsweise.
#[derive(Clone)]
pub struct Generator {
    rng: Rng,
    pub z: f32,
    par: f32,
    strength: f32,
    boost: f32,
    drones: f32,
    weapon: Weapon,
    level: usize,
    area: Area,
    difficulty: f32,
    segment: usize,
    last_kind: usize,
}

const SEGMENT: f32 = 40.0;

impl Generator {
    pub fn new(depth: f32, area: Area, seed: u64) -> Generator {
        let l = depth;
        // Nach der Stadt steigt die Härte flacher, denn die Ausrüstung ist bald ausgereizt.
        let hard = l.min(20.0) + (l - 20.0).max(0.0) * 0.4;
        Generator {
            rng: Rng(seed),
            z: 26.0,
            par: 5.0 + l * 0.6,
            strength: 1.0 + hard * 0.045,
            boost: 1.0,
            drones: 0.0,
            weapon: Weapon::Yarn,
            level: depth as usize,
            area,
            difficulty: 0.6 + hard * 0.026,
            segment: 0,
            last_kind: 9,
        }
    }

    /// Erwarteter Schaden je Sekunde.
    fn power(&self) -> f32 {
        self.par * self.weapon.strength() * self.strength * self.boost * (1.0 + self.drones * 0.1)
    }

    fn other_weapon(&mut self) -> Weapon {
        let known = (2 + self.level / 2).min(5);
        loop {
            let w = Weapon::ALL[1 + self.rng.below(known.max(3) - 1)];
            if w != self.weapon {
                return w;
            }
        }
    }

    fn gates(&mut self, out: &mut Vec<Event>) {
        let base = (self.par * self.rng.range(0.28, 0.42) + 2.0).round();
        let roll = self.rng.next();
        let (good, value) = if self.segment == 0 {
            (Op::Add(base + 2.0), base + 2.0)
        } else if roll < 0.14 && self.par < 220.0 {
            (Op::Mul(2), self.par * 0.7)
        } else if roll < 0.34 {
            let w = self.other_weapon();
            if w.strength() > self.weapon.strength() {
                self.weapon = w;
            }
            (Op::Weapon(w), 0.0)
        } else if roll < 0.46 && self.drones < 3.0 {
            self.drones += 1.0;
            (Op::Drone, 0.0)
        } else if roll < 0.56 {
            self.boost *= 1.12;
            (Op::Rate, 0.0)
        } else if roll < 0.66 {
            self.boost *= 1.12;
            (Op::Power, 0.0)
        } else {
            (Op::Add(base), base * 1.35)
        };
        let other = match self.rng.below(5) {
            0 => Op::Div(2),
            1 => Op::Add(-(base * 0.8).round()),
            2 => Op::Shield((self.par * 0.2) as i32 + 4),
            3 => Op::Add((base * 0.5).round()),
            _ => Op::Add(-(base * 0.35).round()),
        };
        let gain = base * 0.75 / (self.power() * 4.0);
        let ops = if self.rng.chance(0.5) { [good, other] } else { [other, good] };
        out.push(Event { z: self.z, what: What::Gates { ops, gain } });
        self.par = (self.par + value).min(700.0);
    }

    fn pack(&mut self, out: &mut Vec<Event>, z: f32, share: f32, x: f32, spread: f32) {
        let choices: &[Breed] = match self.level + self.segment / 6 {
            0 => &[Breed::Pug, Breed::Pug, Breed::Shepherd],
            1..=2 => &[Breed::Pug, Breed::Shepherd, Breed::Greyhound],
            3..=5 => &[Breed::Pug, Breed::Shepherd, Breed::Greyhound, Breed::Bulldog],
            _ => &[Breed::Pug, Breed::Shepherd, Breed::Greyhound, Breed::Bulldog, Breed::Doberman, Breed::Doberman],
        };
        let breed = choices[self.rng.below(choices.len())];
        // Die ersten Begegnungen sind zum Warmwerden da.
        let ease_in = [0.5, 0.75].get(self.segment).copied().unwrap_or(1.0);
        let budget = self.power() * 3.3 * self.difficulty * share * ease_in;
        let most = if breed == Breed::Bulldog { 7.0 } else { 46.0 * share.sqrt().min(1.0) };
        let n = (budget / breed.health()).round().clamp(if breed == Breed::Bulldog { 1.0 } else { 4.0 }, most);
        let health = (budget / n).clamp(breed.health() * 0.6, 1.0e6);
        out.push(Event { z, what: What::Pack { breed, n: n as usize, health, x, spread } });
        // Ein Teil der Hunde kommt durch.
        self.par = (self.par - n * breed.bite() as f32 * 0.07 * self.difficulty).max(4.0);
    }

    fn crate_at(&mut self, out: &mut Vec<Event>, z: f32, x: f32) {
        let prize = match self.rng.below(6) {
            0 | 1 => Prize::Cats((self.par * 0.2).round() as i32 + 3),
            2 => Prize::Weapon(self.other_weapon()),
            3 => Prize::Drone,
            4 => Prize::Shield((self.par * 0.25) as i32 + 5),
            _ => Prize::Fish(12 + self.level as i32 * 2),
        };
        if let Prize::Cats(n) = prize {
            self.par += n as f32 * 0.5;
        }
        out.push(Event { z, what: What::Crate { x, health: self.power() * 1.5 * self.difficulty, prize } });
    }

    fn encounter(&mut self, out: &mut Vec<Event>) {
        let z = self.z + 20.0;
        let mut kind = self.rng.below(if self.level == 0 && self.segment < 3 { 3 } else if self.area.has_rollers() { 8 } else { 7 });
        if kind == self.last_kind {
            kind = 0;
        }
        self.last_kind = kind;
        let side = self.rng.sign();
        match kind {
            0 | 1 => {
                let x = self.rng.range(-1.6, 1.6);
                self.pack(out, z, 1.0, x, 2.8);
            }
            2 => {
                self.pack(out, z, 0.7, side * 2.2, 1.9);
                self.crate_at(out, z - 4.0, -side * 2.4);
            }
            3 => {
                self.pack(out, z - 4.0, 0.55, side * 2.4, 1.8);
                self.pack(out, z + 8.0, 0.55, -side * 2.4, 1.8);
            }
            4 => {
                let speed = self.rng.range(2.2, 3.0) + self.level as f32 * 0.07;
                out.push(Event { z: z - 6.0, what: What::Vacuum { x: side * 3.0, speed } });
                if self.level > 3 {
                    out.push(Event { z: z + 2.0, what: What::Vacuum { x: -side * 3.0, speed } });
                }
                self.pack(out, z + 8.0, 0.6, 0.0, 3.0);
                self.par *= 0.94;
            }
            5 => {
                out.push(Event { z: z - 5.0, what: What::Saw { x: side * 2.7, spin: 2.0 + self.level as f32 * 0.04 } });
                self.crate_at(out, z + 5.0, side * 2.4);
                self.pack(out, z + 7.0, 0.5, -side * 2.0, 1.8);
                self.par *= 0.96;
            }
            7 => {
                let speed = self.rng.range(4.0, 5.5);
                for (i, s) in [side, -side, side].into_iter().enumerate() {
                    out.push(Event { z: z + i as f32 * 9.0, what: What::Roller { x: s * 2.5, speed } });
                }
                self.pack(out, z + 6.0, 0.55, 0.0, 3.0);
                self.par *= 0.95;
            }
            _ => {
                self.crate_at(out, z - 5.0, side * 2.4);
                self.crate_at(out, z - 5.0, -side * 2.4);
                self.pack(out, z + 7.0, 0.8, 0.0, 3.2);
            }
        }
        let sway = self.rng.range(-1.0, 1.0);
        out.push(Event { z: self.z + 6.0, what: What::Fish { x: self.rng.range(-3.0, 3.0), sway, n: 7 } });
    }

    pub fn segment(&mut self, out: &mut Vec<Event>) {
        self.gates(out);
        self.encounter(out);
        self.z += SEGMENT;
        self.segment += 1;
    }

    pub fn boss(&mut self, out: &mut Vec<Event>, kind: BossKind) {
        self.gates(out);
        self.z += 34.0;
        let seconds = match kind {
            BossKind::Alpha => 9.0,
            // Seine Sturmläufe kosten schon genug Katzen.
            BossKind::Dachshund => 9.0,
            _ if self.level >= 20 => 13.0,
            _ => 17.0,
        };
        out.push(Event { z: self.z, what: What::Boss { kind, health: self.power() * seconds * (self.difficulty + 0.1) } });
        self.z += 36.0;
    }

    /// Endlosmodus: acht Abschnitte, ein Boss, dann die nächste Welt.
    pub fn endless_round(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        for _ in 0..8 {
            self.segment(&mut out);
            self.difficulty += 0.022;
        }
        self.boss(&mut out, self.area.boss());
        self.area = self.area.ahead(1);
        out.push(Event { z: self.z - 14.0, what: What::Travel(self.area) });
        self.level += 2;
        out.sort_by(|a, b| a.z.total_cmp(&b.z));
        out
    }
}

pub fn area_of(level: usize) -> Area {
    Area::ALL[(level / LEVELS_PER_AREA).min(Area::ALL.len() - 1)]
}

/// Wie weit fortgeschritten ein Level für die Härte zählt. Nach der Stadt geht es langsamer voran,
/// denn die Ausrüstung ist bald ausgereizt.
pub fn depth(level: usize) -> f32 {
    let l = level as f32;
    l.min(20.0) + (l - 20.0).max(0.0) * 0.6
}

pub fn boss_of(level: usize) -> BossKind {
    if level % LEVELS_PER_AREA == LEVELS_PER_AREA - 1 { area_of(level).boss() } else { BossKind::Alpha }
}

/// Fester Bauplan eines Levels: gleiche Nummer, gleiche Strecke.
pub fn level_events(level: usize) -> Vec<Event> {
    // Diese Strecken waren so ungünstig gewürfelt, dass selbst volle Ausrüstung kaum half.
    let salt = match level + 1 {
        52 | 60 => 1,
        56 | 63 | 65 => 2,
        51 => 3,
        _ => 0,
    };
    let mut generator = Generator::new(depth(level), area_of(level), 0xCA75 + level as u64 * 7919 + salt * 104_729);
    let mut out = Vec::new();
    for _ in 0..(6 + level / 4).min(12) {
        generator.segment(&mut out);
    }
    generator.boss(&mut out, boss_of(level));
    out.sort_by(|a, b| a.z.total_cmp(&b.z));
    out
}

/// Im Advent und bis Dreikönig beginnt der Endloslauf auf dem Weihnachtsmarkt.
pub fn endless_start(unix_seconds: f64) -> Area {
    let (month, day) = month_and_day((unix_seconds / 86_400.0).floor() as i64);
    if month == 12 || (month == 1 && day <= 6) { Area::Christmas } else { Area::Neon }
}

/// Monat und Tag aus den Tagen seit dem 1. 1. 1970; das Rechenjahr beginnt im März.
pub fn month_and_day(days: i64) -> (i64, i64) {
    let z = days + 719_468;
    let of_era = z.rem_euclid(146_097);
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    (if shifted < 10 { shifted + 3 } else { shifted - 9 }, day)
}
