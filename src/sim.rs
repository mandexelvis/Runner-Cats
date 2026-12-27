//! Spielablauf ohne jede Grafik: Rudel, Hunde, Geschosse, Tore und Bosse.
//! `x` läuft quer zur Fahrbahn, `z` wächst in Laufrichtung.

use crate::difficulty::Difficulty;
use crate::track::*;
use crate::util::{Rng, ease};

/// So viele Katzen werden einzeln geführt; größere Rudel schießen entsprechend stärker.
pub const MAX_VISIBLE: usize = 70;
pub const MAX_CATS: i32 = 999;
const VIEW: f32 = 78.0;
const RANGE: f32 = 36.0;
const RUN_SPEED: f32 = 7.2;
const BOSS_GAP: f32 = 16.0;
pub const RAGE_TIME: f32 = 6.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Loadout {
    pub cats: i32,
    pub power: f32,
    pub rate: f32,
    pub fish: f32,
    pub catnip: f32,
    pub drones: usize,
    pub difficulty: Difficulty,
}

impl Loadout {
    pub fn basic() -> Loadout {
        Loadout { cats: 5, power: 1.0, rate: 1.0, fish: 1.0, catnip: 1.0, drones: 0, difficulty: Difficulty::Normal }
    }
}

pub struct Cat {
    pub x: f32,
    pub z: f32,
    pub vx: f32,
    pub phase: f32,
    pub coat: usize,
    pub size: f32,
    /// Rückstoß, klingt nach jedem Schuss ab.
    pub kick: f32,
    wait: f32,
}

pub struct Drone {
    pub x: f32,
    pub z: f32,
    pub aim: f32,
    wait: f32,
}

pub struct Dog {
    pub breed: Breed,
    pub x: f32,
    pub z: f32,
    pub vx: f32,
    pub health: f32,
    pub full: f32,
    pub phase: f32,
    pub flash: f32,
    pub size: f32,
    pub awake: f32,
    bite_wait: f32,
}

pub struct Shot {
    pub x: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub weapon: Weapon,
    pub damage: f32,
    pub left: f32,
    pub drone: bool,
    /// Durch ein Tor geflogen und dadurch geschwächt.
    dulled: bool,
    pierce: i32,
    last: usize,
}

pub struct GatePair {
    pub z: f32,
    pub ops: [Op; 2],
    pub gain: f32,
    pub pulse: [f32; 2],
    limit: f32,
}

pub struct Crate {
    pub x: f32,
    pub z: f32,
    pub health: f32,
    pub full: f32,
    pub prize: Prize,
    pub flash: f32,
    wait: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum HazardKind {
    Vacuum,
    Saw,
    Roller,
}

pub struct Hazard {
    pub kind: HazardKind,
    pub x: f32,
    pub z: f32,
    pub speed: f32,
    pub angle: f32,
}

/// Halbe Länge des Sägebalkens.
pub const SAW: f32 = 1.7;
pub const ROLLER: f32 = 0.95;

pub struct Fish {
    pub x: f32,
    pub z: f32,
    pub taken: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    Circle(f32),
    /// Ganze Bahn mit halber Breite.
    Lane(f32),
}

pub struct Zone {
    pub x: f32,
    pub z: f32,
    pub shape: Shape,
    pub left: f32,
    pub total: f32,
    pub dash: bool,
}

pub struct Boss {
    pub kind: BossKind,
    pub x: f32,
    pub z: f32,
    pub health: f32,
    pub full: f32,
    pub flash: f32,
    pub phase: f32,
    /// 0 bis 1: Vorstoß zum Rudel und zurück.
    pub dash: f32,
    /// Restzeit, in der er durchscheinend und unverwundbar ist.
    pub veil: f32,
    /// Klingt nach einem Wurf oder Ruf ab.
    pub act: f32,
    goal: f32,
    wait: f32,
    turn: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Attack {
    /// Sturmlauf auf einer Bahn.
    Charge,
    /// Ruft eine Meute.
    Pack,
    /// Wirft Knochen aufs Rudel.
    Throw,
    /// Strahlen auf zwei von drei Bahnen.
    Beams,
    /// Alle drei Bahnen nacheinander.
    Wave,
    /// Felsen, Schneebälle und Ähnliches.
    Roll,
    /// Unverwundbar hinter einer Meute.
    Vanish,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Run,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Shot { x: f32, z: f32, weapon: Weapon, drone: bool },
    Hit { x: f32, z: f32, weapon: Weapon },
    Blast { x: f32, z: f32, radius: f32 },
    Bolt { from: (f32, f32), to: (f32, f32) },
    Kill { breed: Breed, x: f32, z: f32, size: f32 },
    Bite { x: f32, z: f32 },
    CatLost { x: f32, z: f32, coat: usize },
    ShieldHit { x: f32, z: f32 },
    GateHit { x: f32, z: f32, good: bool },
    Gate { op: Op, x: f32, z: f32, before: i32, after: i32 },
    CrateHit { x: f32, z: f32 },
    CrateOpen { x: f32, z: f32, prize: Option<Prize> },
    Fish { x: f32, z: f32 },
    Rage,
    BossSeen(BossKind),
    BossAct { kind: BossKind, attack: Attack },
    Slam { x: f32, z: f32, radius: f32 },
    BossDown { kind: BossKind, x: f32, z: f32 },
    Travel(Area),
    Lost,
}

#[derive(Clone, Copy, Default)]
pub struct Input {
    /// Gewünschte Stelle quer zur Fahrbahn.
    pub goal: f32,
    pub rage: bool,
}

pub struct World {
    /// `None` im Endlosmodus.
    pub level: Option<usize>,
    pub area: Area,
    pub time: f32,
    pub dist: f32,
    pub length: f32,
    pub x: f32,
    pub speed: f32,
    pub count: i32,
    pub most: i32,
    pub cats: Vec<Cat>,
    pub drones: Vec<Drone>,
    pub weapon: Weapon,
    pub rate: f32,
    pub power: f32,
    pub shield: i32,
    pub meter: f32,
    pub raging: f32,
    pub dogs: Vec<Dog>,
    pub shots: Vec<Shot>,
    pub gates: Vec<GatePair>,
    pub crates: Vec<Crate>,
    pub hazards: Vec<Hazard>,
    pub fishes: Vec<Fish>,
    pub zones: Vec<Zone>,
    pub boss: Option<Boss>,
    pub state: State,
    /// Zeit seit Sieg oder Niederlage.
    pub after: f32,
    pub kills: u32,
    pub fish: f32,
    pub events: Vec<Event>,
    pub loadout: Loadout,
    track: Vec<crate::track::Event>,
    next: usize,
    generator: Option<Generator>,
    round: usize,
    rng: Rng,
}

/// Platz der n-ten Katze im Rudel, von der Mitte nach außen.
fn slot(i: usize) -> (f32, f32) {
    let r = 0.37 * (i as f32 + 0.25).sqrt();
    let a = i as f32 * 2.399_963;
    (r * a.cos() * 0.86, r * a.sin() * 1.12)
}

impl World {
    pub fn new(level: Option<usize>, loadout: Loadout, seed: u64) -> World {
        World::starting(level, level.map_or(Area::Neon, area_of), loadout, seed)
    }

    /// Endlosmodus ab einer bestimmten Welt.
    pub fn endless(area: Area, loadout: Loadout, seed: u64) -> World {
        World::starting(None, area, loadout, seed)
    }

    fn starting(level: Option<usize>, area: Area, loadout: Loadout, seed: u64) -> World {
        let mut generator = None;
        let track = match level {
            Some(l) => level_events(l),
            None => {
                let mut g = Generator::new(0.0, area, seed);
                let first = g.endless_round();
                generator = Some(g);
                first
            }
        };
        let length = track.iter().find(|e| matches!(e.what, What::Boss { .. })).map_or(400.0, |e| e.z);
        let mut world = World {
            level,
            area,
            time: 0.0,
            dist: 0.0,
            length,
            x: 0.0,
            speed: RUN_SPEED,
            count: 0,
            most: 0,
            cats: Vec::new(),
            drones: Vec::new(),
            weapon: Weapon::Yarn,
            rate: loadout.rate,
            power: loadout.power,
            shield: 0,
            meter: 0.0,
            raging: 0.0,
            dogs: Vec::new(),
            shots: Vec::new(),
            gates: Vec::new(),
            crates: Vec::new(),
            hazards: Vec::new(),
            fishes: Vec::new(),
            zones: Vec::new(),
            boss: None,
            state: State::Run,
            after: 0.0,
            kills: 0,
            fish: 0.0,
            events: Vec::new(),
            loadout,
            track,
            next: 0,
            generator,
            round: 0,
            rng: Rng(seed ^ 0x51),
        };
        world.add_cats(loadout.cats);
        for _ in 0..loadout.drones {
            world.add_drone();
        }
        world
    }

    pub fn add_cats(&mut self, n: i32) {
        self.count = (self.count + n).clamp(0, MAX_CATS);
        self.most = self.most.max(self.count);
        while self.cats.len() < (self.count as usize).min(MAX_VISIBLE) {
            let (sx, sz) = slot(self.cats.len());
            let coat = self.rng.below(6);
            let cat = Cat {
                x: self.x + sx * 0.3,
                z: self.dist + sz * 0.3 - 0.5,
                vx: 0.0,
                phase: self.rng.range(0.0, 6.28),
                coat,
                size: self.rng.range(0.92, 1.08),
                kick: 0.0,
                wait: self.rng.range(0.0, 0.4),
            };
            self.cats.push(cat);
        }
    }

    pub fn add_drone(&mut self) {
        if self.drones.len() < 4 {
            self.drones.push(Drone { x: self.x, z: self.dist - 2.0, aim: 0.0, wait: 0.3 });
        } else {
            self.power *= 1.08;
        }
    }

    /// Wie viele Katzen eine sichtbare Katze vertritt.
    pub fn weight(&self) -> f32 {
        self.count as f32 / self.cats.len().max(1) as f32
    }

    /// Halbe Breite und Tiefe des Rudels.
    pub fn extent(&self) -> f32 {
        0.37 * (self.cats.len() as f32).sqrt()
    }

    fn lose(&mut self, n: i32, cat: Option<usize>, x: f32, z: f32) {
        if n <= 0 || self.count <= 0 || self.state != State::Run {
            return;
        }
        let blocked = n.min(self.shield);
        self.shield -= blocked;
        if blocked > 0 {
            self.events.push(Event::ShieldHit { x, z });
        }
        let n = n - blocked;
        if n == 0 {
            return;
        }
        self.count = (self.count - n).max(0);
        let shown = (self.count as usize).min(MAX_VISIBLE);
        let coat = cat.and_then(|i| self.cats.get(i)).map_or(0, |c| c.coat);
        self.events.push(Event::CatLost { x, z, coat });
        if self.cats.len() > shown {
            if let Some(i) = cat.filter(|i| *i < self.cats.len()) {
                self.cats.swap_remove(i);
            }
        }
        while self.cats.len() > shown {
            if let Some(c) = self.cats.pop() {
                self.events.push(Event::CatLost { x: c.x, z: c.z, coat: c.coat });
            }
        }
        if self.count == 0 {
            self.state = State::Lost;
            self.events.push(Event::Lost);
        }
    }

    pub fn prize(&mut self, prize: Prize) {
        match prize {
            Prize::Cats(n) => self.add_cats(n),
            Prize::Weapon(w) => self.take_weapon(w),
            Prize::Drone => self.add_drone(),
            Prize::Shield(n) => self.shield += n,
            Prize::Fish(n) => self.fish += n as f32 * self.loadout.fish,
        }
    }

    /// Dieselbe Waffe noch einmal macht sie stärker.
    fn take_weapon(&mut self, weapon: Weapon) {
        if self.weapon == weapon {
            self.power *= 1.15;
        }
        self.weapon = weapon;
    }

    fn pass_gate(&mut self, op: Op, z: f32) {
        let before = self.count;
        match op {
            Op::Add(v) => {
                let n = v.round() as i32;
                if n >= 0 {
                    self.add_cats(n);
                } else {
                    // Ein Tor allein löscht nie das ganze Rudel aus.
                    let n = (-n).min(self.count - 1);
                    self.drop_cats(n);
                }
            }
            Op::Mul(m) => self.add_cats(self.count * (m - 1)),
            Op::Div(d) => self.drop_cats(self.count - (self.count / d).max(1)),
            Op::Weapon(w) => self.take_weapon(w),
            Op::Drone => self.add_drone(),
            Op::Rate => self.rate *= 1.15,
            Op::Power => self.power *= 1.15,
            Op::Shield(n) => self.shield += n,
        }
        self.events.push(Event::Gate { op, x: self.x, z, before, after: self.count });
    }

    fn drop_cats(&mut self, n: i32) {
        self.count = (self.count - n).max(1);
        while self.cats.len() > (self.count as usize).min(MAX_VISIBLE) {
            if let Some(c) = self.cats.pop() {
                self.events.push(Event::CatLost { x: c.x, z: c.z, coat: c.coat });
            }
        }
    }

    fn spawn(&mut self, what: What, z: f32) {
        match what {
            What::Gates { ops, gain } => {
                let limit = ops.iter().map(|o| if let Op::Add(v) = o { v.abs() } else { 0.0 }).fold(0.0, f32::max) * 2.2 + 3.0;
                self.gates.push(GatePair { z, ops, gain, pulse: [0.0; 2], limit });
            }
            What::Pack { breed, n, health, x, spread } => {
                let columns = ((n as f32 * 0.9).sqrt().ceil() as usize).max(1);
                for i in 0..n {
                    let gap = (spread * 2.0 / columns as f32).max(breed.radius() * 1.7);
                    let column = (i % columns) as f32 - (columns.min(n) - 1) as f32 / 2.0;
                    let row = (i / columns) as f32;
                    let dog = Dog {
                        breed,
                        x: (x + column * gap + self.rng.range(-0.2, 0.2)).clamp(-HALF + 0.5, HALF - 0.5),
                        z: z + row * breed.radius() * 2.3 + self.rng.range(-0.25, 0.25),
                        vx: 0.0,
                        health,
                        full: health,
                        phase: self.rng.range(0.0, 6.28),
                        flash: 0.0,
                        size: self.rng.range(0.92, 1.1),
                        awake: 0.0,
                        bite_wait: 0.0,
                    };
                    self.dogs.push(dog);
                }
            }
            What::Crate { x, health, prize } => self.crates.push(Crate { x, z, health, full: health, prize, flash: 0.0, wait: 0.0 }),
            What::Vacuum { x, speed } => self.hazards.push(Hazard { kind: HazardKind::Vacuum, x, z, speed: -speed * x.signum(), angle: 0.0 }),
            What::Saw { x, spin } => self.hazards.push(Hazard { kind: HazardKind::Saw, x, z, speed: spin, angle: 0.0 }),
            What::Roller { x, speed } => self.hazards.push(Hazard { kind: HazardKind::Roller, x, z, speed, angle: 0.0 }),
            What::Fish { x, sway, n } => {
                for i in 0..n {
                    let x = (x + (i as f32 * 0.5).sin() * sway * 1.6).clamp(-HALF + 0.6, HALF - 0.6);
                    self.fishes.push(Fish { x, z: z + i as f32 * 1.3, taken: false });
                }
            }
            What::Boss { kind, health } => {
                self.boss = Some(Boss { kind, x: 0.0, z, health, full: health, flash: 0.0, phase: 0.0, dash: 0.0, veil: 0.0, act: 0.0, goal: 0.0, wait: 2.2, turn: 0 });
                self.events.push(Event::BossSeen(kind));
            }
            What::Travel(area) => {
                self.area = area;
                self.events.push(Event::Travel(area));
            }
        }
    }

    /// Setzt etwas an eine feste Stelle, für die Bildprüfung.
    pub fn place(&mut self, what: What, z: f32) {
        self.spawn(what, self.dist + z);
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        if self.state != State::Run {
            self.after += dt;
        }
        let fighting = self.boss.as_ref().is_some_and(|b| b.z - self.dist <= BOSS_GAP);
        let goal = match self.state {
            State::Lost => 0.0,
            State::Won => 0.0,
            State::Run if fighting => 0.0,
            State::Run => RUN_SPEED,
        };
        self.speed = ease(self.speed, goal, 5.0, dt);
        self.dist += self.speed * dt;

        while self.next < self.track.len() {
            // Der Wechsel der Welt passiert erst beim Rudel, alles andere in Sichtweite.
            let ahead = if matches!(self.track[self.next].what, What::Travel(_)) { 0.0 } else { VIEW };
            if self.track[self.next].z > self.dist + ahead {
                break;
            }
            let mut event = self.track[self.next].clone();
            self.next += 1;
            let rules = self.loadout.difficulty.rules();
            match &mut event.what {
                What::Pack { health, .. } | What::Crate { health, .. } => *health *= rules.health_at(self.level),
                What::Boss { health, .. } => *health *= rules.boss,
                _ => {}
            }
            self.spawn(event.what, event.z);
        }

        if input.rage && self.meter >= 100.0 && self.raging <= 0.0 && self.state == State::Run {
            self.raging = RAGE_TIME * self.loadout.catnip;
            self.meter = 0.0;
            self.events.push(Event::Rage);
        }
        self.raging = (self.raging - dt).max(0.0);

        self.move_cats(input, dt);
        self.move_shots(dt);
        self.move_dogs(dt);
        self.move_objects(dt);
        self.move_boss(dt);
        self.tidy();
    }

    fn move_cats(&mut self, input: &Input, dt: f32) {
        if self.state == State::Run {
            let limit = HALF - 0.7;
            let step = (input.goal.clamp(-limit, limit) - self.x) * (1.0 - (-13.0 * dt).exp());
            self.x += step.clamp(-15.0 * dt, 15.0 * dt);
        }
        let raging = self.raging > 0.0;
        let weight = self.weight();
        let wanted = self.weapon.rate() * self.rate * if raging { 2.0 } else { 1.0 };
        // Mehr Schüsse sieht niemand mehr; der Rest steckt im Schaden.
        let rate = wanted.min(7.0);
        let damage = self.weapon.damage() * self.power * weight * (wanted / rate) * if raging { 1.4 } else { 1.0 };
        let armed = self.state == State::Run && self.time > 0.6;
        for (i, cat) in self.cats.iter_mut().enumerate() {
            let (sx, sz) = slot(i);
            let gx = (self.x + sx).clamp(-HALF + 0.25, HALF - 0.25);
            let old = cat.x;
            cat.x = ease(cat.x, gx, 11.0 - (i as f32 * 0.07).min(4.0), dt);
            cat.z = ease(cat.z - self.dist, sz, 9.0, dt) + self.dist;
            cat.vx = (cat.x - old) / dt.max(1e-4);
            cat.phase += dt * (4.0 + self.speed * 1.6);
            cat.kick = (cat.kick - dt * 7.0).max(0.0);
            cat.wait -= dt;
            if armed && cat.wait <= 0.0 {
                cat.wait = (cat.wait + self.rng.range(0.85, 1.15) / rate).max(0.0);
                cat.kick = 1.0;
                let spread = if self.weapon == Weapon::Laser { 0.3 } else { 1.1 };
                let speed = self.weapon.speed();
                self.shots.push(Shot {
                    x: cat.x + 0.12,
                    z: cat.z + 0.5,
                    vx: self.rng.range(-spread, spread),
                    vz: speed,
                    weapon: self.weapon,
                    damage,
                    left: RANGE / speed,
                    drone: false,
                    dulled: false,
                    pierce: if self.weapon == Weapon::Laser { 2 } else { 0 },
                    last: usize::MAX,
                });
                self.events.push(Event::Shot { x: cat.x + 0.12, z: cat.z + 0.6, weapon: self.weapon, drone: false });
            }
        }
        let n = self.drones.len();
        for i in 0..n {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let gx = self.x + side * (1.9 + (i / 2) as f32 * 0.9) + (self.time * 1.3 + i as f32).sin() * 0.2;
            let gz = self.dist - 0.4 - (i / 2) as f32 * 1.2;
            let (dx, dz) = (self.drones[i].x, self.drones[i].z);
            let target = self
                .dogs
                .iter()
                .filter(|d| d.z > dz + 1.0 && d.z < dz + 27.0)
                .map(|d| (d.x, d.z))
                .chain(self.boss.iter().filter(|b| b.z < dz + 32.0).map(|b| (b.x, b.z)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let drone = &mut self.drones[i];
            drone.x = ease(dx, gx, 5.0, dt);
            drone.z = ease(dz - self.dist, gz - self.dist, 5.0, dt) + self.dist;
            drone.wait -= dt;
            if let Some((tx, tz)) = target.filter(|_| armed) {
                let (ax, az) = (tx - drone.x, tz - drone.z);
                drone.aim = ease(drone.aim, ax.atan2(az), 12.0, dt);
                if drone.wait <= 0.0 {
                    drone.wait = 0.22;
                    let long = (ax * ax + az * az).sqrt().max(0.1);
                    let damage = self.power * (0.8 + self.count as f32 * 0.055);
                    self.shots.push(Shot {
                        x: drone.x,
                        z: drone.z + 0.3,
                        vx: ax / long * 44.0,
                        vz: az / long * 44.0,
                        weapon: Weapon::Storm,
                        damage,
                        left: 0.8,
                        drone: true,
                        dulled: false,
                        pierce: 0,
                        last: usize::MAX,
                    });
                    self.events.push(Event::Shot { x: drone.x, z: drone.z + 0.3, weapon: Weapon::Storm, drone: true });
                }
            } else {
                drone.aim = ease(drone.aim, 0.0, 4.0, dt);
            }
        }
    }

    fn move_shots(&mut self, dt: f32) {
        let behind_gate = self.loadout.difficulty.rules().behind_gate;
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|s| {
            let from = s.z;
            s.x += s.vx * dt;
            s.z += s.vz * dt;
            s.left -= dt;
            if s.left <= 0.0 || s.x.abs() > HALF + 0.4 {
                return false;
            }
            // Schüsse fliegen durch jedes Tor; Zahlentore wachsen dabei.
            // Dahinter richten sie weniger an, auch wenn mehrere Tore im Weg stehen nur einmal.
            for gate in &mut self.gates {
                if from < gate.z && s.z >= gate.z && gate.z > self.dist {
                    let side = usize::from(s.x > 0.0);
                    if let Op::Add(v) = &mut gate.ops[side] {
                        *v = (*v + gate.gain * s.damage).min(gate.limit);
                        gate.pulse[side] = 1.0;
                        self.events.push(Event::GateHit { x: s.x, z: gate.z, good: *v >= 0.0 });
                    }
                    if !s.dulled {
                        s.dulled = true;
                        s.damage *= behind_gate;
                    }
                }
            }
            for c in &mut self.crates {
                if c.health > 0.0 && (s.x - c.x).abs() < 0.95 && s.z > c.z - 0.8 && from < c.z + 0.8 {
                    c.health -= s.damage;
                    c.flash = 1.0;
                    self.events.push(Event::CrateHit { x: s.x, z: c.z - 0.8 });
                    return false;
                }
            }
            if let Some(boss) = self.boss.as_mut().filter(|b| b.veil <= 0.0) {
                if (s.x - boss.x).abs() < 1.7 && s.z > boss.z - 1.4 && from < boss.z + 1.5 {
                    // Im Anmarsch halb gedeckt, sonst fällt er vor dem eigentlichen Kampf.
                    boss.health -= s.damage * if boss.z - self.dist > BOSS_GAP + 1.0 { 0.33 } else { 1.0 };
                    boss.flash = 1.0;
                    self.events.push(Event::Hit { x: s.x, z: boss.z - 1.4, weapon: s.weapon });
                    if s.weapon == Weapon::Rocket && self.rng.chance(0.15) {
                        self.events.push(Event::Blast { x: s.x, z: boss.z - 1.4, radius: 1.0 });
                    }
                    return false;
                }
            }
            let reach = |d: &Dog| d.breed.radius() * d.size + 0.16;
            let found = self.dogs.iter().enumerate().find(|(i, d)| {
                *i != s.last && d.health > 0.0 && (d.x - s.x).abs() < reach(d) && s.z > d.z - reach(d) && from < d.z + reach(d)
            });
            let Some((hit, _)) = found else { return true };
            let (hx, hz) = (self.dogs[hit].x, self.dogs[hit].z);
            self.dogs[hit].health -= s.damage;
            self.dogs[hit].flash = 1.0;
            self.events.push(Event::Hit { x: s.x, z: hz - 0.3, weapon: s.weapon });
            match s.weapon {
                Weapon::Rocket => {
                    self.events.push(Event::Blast { x: hx, z: hz, radius: 1.5 });
                    for (i, d) in self.dogs.iter_mut().enumerate() {
                        if i != hit && (d.x - hx).powi(2) + (d.z - hz).powi(2) < 2.4 {
                            d.health -= s.damage * 0.45;
                            d.flash = 1.0;
                        }
                    }
                }
                Weapon::Storm if !s.drone => {
                    let mut from = (hx, hz);
                    let mut last = hit;
                    for _ in 0..2 {
                        let near = self
                            .dogs
                            .iter()
                            .enumerate()
                            .filter(|(i, d)| *i != last && *i != hit && d.health > 0.0)
                            .map(|(i, d)| (i, (d.x - from.0).powi(2) + (d.z - from.1).powi(2)))
                            .filter(|(_, q)| *q < 6.5)
                            .min_by(|a, b| a.1.total_cmp(&b.1));
                        let Some((i, _)) = near else { break };
                        let d = &mut self.dogs[i];
                        d.health -= s.damage * 0.45;
                        d.flash = 1.0;
                        self.events.push(Event::Bolt { from, to: (d.x, d.z) });
                        from = (d.x, d.z);
                        last = i;
                    }
                }
                _ => {}
            }
            s.pierce -= 1;
            s.last = hit;
            s.pierce >= 0
        });
        self.shots = shots;
        self.collect_kills();
    }

    fn collect_kills(&mut self) {
        let mut i = 0;
        let mut gone = false;
        while i < self.dogs.len() {
            if self.dogs[i].health > 0.0 {
                i += 1;
                continue;
            }
            let d = self.dogs.swap_remove(i);
            gone = true;
            self.kills += 1;
            let value = if d.breed == Breed::Bulldog { 1.0 } else { 0.12 };
            self.fish += value * self.loadout.fish;
            if self.raging <= 0.0 {
                self.meter = (self.meter + if d.breed == Breed::Bulldog { 6.0 } else { 1.1 } * self.loadout.catnip).min(100.0);
            }
            self.events.push(Event::Kill { breed: d.breed, x: d.x, z: d.z, size: d.size });
        }
        if gone {
            // Die Nummern der Hunde haben sich verschoben.
            for s in &mut self.shots {
                s.last = usize::MAX;
            }
        }
    }

    fn nearest_cat(&self, x: f32, z: f32) -> Option<(usize, f32)> {
        self.cats
            .iter()
            .enumerate()
            .map(|(i, c)| (i, (c.x - x).powi(2) + (c.z - z).powi(2)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, q)| (i, q.sqrt()))
    }

    fn move_dogs(&mut self, dt: f32) {
        let edge = self.extent() * 1.2 + 2.0;
        // Einfaches Auseinanderschieben, damit keine Hunde ineinanderstecken.
        let spots: Vec<(f32, f32, f32)> = self.dogs.iter().map(|d| (d.x, d.z, d.breed.radius() * d.size)).collect();
        for (i, d) in self.dogs.iter_mut().enumerate() {
            let mut push = (0.0, 0.0);
            for (j, s) in spots.iter().enumerate() {
                let (dx, dz) = (d.x - s.0, d.z - s.1);
                let need = (spots[i].2 + s.2) * 0.85;
                if i == j || dx.abs() > need || dz.abs() > need {
                    continue;
                }
                let long = (dx * dx + dz * dz).sqrt().max(0.02);
                if long < need {
                    push.0 += dx / long * (need - long);
                    push.1 += dz / long * (need - long);
                }
            }
            let ahead = d.z - self.dist;
            d.awake = ease(d.awake, if ahead < 46.0 { 1.0 } else { 0.0 }, 3.0, dt);
            d.flash = (d.flash - dt * 8.0).max(0.0);
            d.bite_wait -= dt;
            let homing = if self.state == State::Run && ahead < 17.0 { ((self.x - d.x) * 0.7).clamp(-2.2, 2.2) } else { 0.0 };
            d.vx = ease(d.vx, homing, 4.0, dt);
            d.x = (d.x + (d.vx + push.0 * 7.0) * dt).clamp(-HALF + 0.35, HALF - 0.35);
            let pace = if self.state == State::Lost { 0.35 } else { 1.0 };
            d.z += (push.1 * 5.0 - d.breed.speed() * d.awake * pace) * dt;
            d.phase += dt * (3.0 + d.breed.speed() * 2.4) * d.awake.max(0.2);
        }
        if self.state != State::Run {
            return;
        }
        for i in 0..self.dogs.len() {
            let (x, z, radius, breed) = (self.dogs[i].x, self.dogs[i].z, spots[i].2, self.dogs[i].breed);
            if (z - self.dist).abs() > edge || self.dogs[i].bite_wait > 0.0 || self.dogs[i].health <= 0.0 {
                continue;
            }
            let Some((cat, far)) = self.nearest_cat(x, z) else { break };
            if far > radius + 0.32 {
                continue;
            }
            self.events.push(Event::Bite { x, z });
            // Je größer das Rudel, desto mehr Katzen erwischt ein Biss.
            let n = (breed.bite() as f32 * self.weight().sqrt() * self.loadout.difficulty.rules().bite).round() as i32;
            self.lose(if self.raging > 0.0 { (n / 2).max(1) } else { n }, Some(cat), x, z);
            if breed == Breed::Bulldog {
                let d = &mut self.dogs[i];
                d.bite_wait = 0.55;
                d.health -= d.full * 0.2;
                d.z += 0.5;
            } else {
                self.dogs[i].health = 0.0;
            }
        }
        self.collect_kills();
    }

    fn move_objects(&mut self, dt: f32) {
        // Tore
        let mut passed = None;
        for gate in &mut self.gates {
            for p in &mut gate.pulse {
                *p = (*p - dt * 6.0).max(0.0);
            }
            if gate.z <= self.dist && gate.z > self.dist - 3.0 && gate.gain >= 0.0 {
                gate.gain = -1.0;
                passed = Some((gate.ops[usize::from(self.x > 0.0)], gate.z));
            }
        }
        if let Some((op, z)) = passed.filter(|_| self.state == State::Run) {
            self.pass_gate(op, z);
        }

        // Kisten
        let mut opened = Vec::new();
        for i in 0..self.crates.len() {
            let c = &mut self.crates[i];
            c.flash = (c.flash - dt * 8.0).max(0.0);
            c.wait -= dt;
            if c.health <= 0.0 {
                opened.push((c.x, c.z, Some(c.prize)));
                continue;
            }
            let (x, z) = (c.x, c.z);
            if c.wait > 0.0 || (z - self.dist).abs() > 6.0 {
                continue;
            }
            let touched = self.cats.iter().position(|k| (k.x - x).abs() < 1.1 && (k.z - z).abs() < 1.0);
            if let Some(cat) = touched {
                self.crates[i].wait = 0.07;
                self.crates[i].health -= self.crates[i].full * 0.14;
                if self.crates[i].health <= 0.0 {
                    opened.push((x, z, None));
                }
                let (kx, kz) = (self.cats[cat].x, self.cats[cat].z);
                self.lose(self.weight().round() as i32, Some(cat), kx, kz);
            }
        }
        for (x, z, prize) in opened {
            self.events.push(Event::CrateOpen { x, z, prize });
            if let Some(prize) = prize.filter(|_| self.state == State::Run) {
                self.prize(prize);
            }
        }
        self.crates.retain(|c| c.health > 0.0);

        // Staubsauger, Sägen und Rollendes
        let fighting = self.boss.is_some();
        for i in 0..self.hazards.len() {
            let h = &mut self.hazards[i];
            match h.kind {
                HazardKind::Vacuum => {
                    h.x += h.speed * dt;
                    if h.x.abs() > HALF - 0.8 {
                        h.speed = -h.speed.abs() * h.x.signum();
                    }
                    h.angle += dt * 9.0;
                }
                HazardKind::Saw => h.angle += h.speed * dt,
                // Unterwegs setzt es sich erst in Sichtweite in Bewegung.
                HazardKind::Roller if fighting || h.z - self.dist < 38.0 => {
                    h.z -= h.speed * dt;
                    h.angle += h.speed / ROLLER * dt;
                }
                HazardKind::Roller => {}
            }
            let (hx, hz, angle, kind) = (h.x, h.z, h.angle, h.kind);
            if (hz - self.dist).abs() > 7.0 {
                continue;
            }
            let (s, c) = angle.sin_cos();
            let caught = self.cats.iter().position(|k| {
                let (dx, dz) = (k.x - hx, k.z - hz);
                match kind {
                    HazardKind::Vacuum => dx * dx + dz * dz < 0.72,
                    HazardKind::Roller => dx * dx + dz * dz < ROLLER * ROLLER,
                    HazardKind::Saw => {
                        let along = dx * c + dz * s;
                        let across = dz * c - dx * s;
                        along.abs() < SAW && across.abs() < 0.34
                    }
                }
            });
            if let Some(cat) = caught {
                let (kx, kz) = (self.cats[cat].x, self.cats[cat].z);
                self.lose(self.weight().round() as i32, Some(cat), kx, kz);
            }
        }

        // Fische
        let reach = self.extent() * 0.8 + 0.9;
        for f in &mut self.fishes {
            let (dx, dz) = (self.x - f.x, self.dist - f.z);
            if dx * dx + dz * dz < reach * reach {
                f.taken = true;
                self.fish += self.loadout.fish;
                self.events.push(Event::Fish { x: f.x, z: f.z });
            }
        }
    }

    fn move_boss(&mut self, dt: f32) {
        for zone in &mut self.zones {
            zone.left -= dt;
        }
        if let Some(b) = &mut self.boss {
            // Der Vorstoß beginnt kurz vor dem Einschlag.
            if b.dash > 0.0 {
                b.dash = (b.dash - dt * 1.15).max(0.0);
            } else if self.zones.iter().any(|z| z.dash && z.left < 0.34) {
                b.dash = 1.0;
            }
        }
        let ready: Vec<Zone> = {
            let (done, open) = std::mem::take(&mut self.zones).into_iter().partition(|z: &Zone| z.left <= 0.0);
            self.zones = open;
            done
        };
        for zone in ready {
            let radius = match zone.shape {
                Shape::Circle(r) | Shape::Lane(r) => r,
            };
            let z = if matches!(zone.shape, Shape::Lane(_)) { self.dist } else { zone.z };
            self.events.push(Event::Slam { x: zone.x, z, radius });
            let hit: Vec<(f32, f32)> = self
                .cats
                .iter()
                .filter(|c| match zone.shape {
                    Shape::Circle(r) => (c.x - zone.x).powi(2) + (c.z - zone.z).powi(2) < r * r,
                    Shape::Lane(r) => (c.x - zone.x).abs() < r,
                })
                .map(|c| (c.x, c.z))
                .collect();
            let weight = self.weight();
            for (x, z) in hit {
                if self.rng.chance(0.6) {
                    let cat = self.nearest_cat(x, z).map(|c| c.0);
                    self.lose(weight.round() as i32, cat, x, z);
                }
            }
        }

        let Some(mut b) = self.boss.take() else { return };
        b.flash = (b.flash - dt * 7.0).max(0.0);
        b.act = (b.act - dt * 1.4).max(0.0);
        b.veil = (b.veil - dt).max(0.0);
        b.phase += dt * 5.0;
        if b.health <= 0.0 {
            self.kills += 1;
            self.zones.clear();
            self.hazards.retain(|h| h.kind != HazardKind::Roller);
            let level = self.level.map_or((4 + self.round * 3) as f32, depth);
            self.fish += (if b.kind == BossKind::Alpha { 18.0 } else { 55.0 } + level * 4.0) * self.loadout.fish;
            self.events.push(Event::BossDown { kind: b.kind, x: b.x, z: b.z });
            for d in &mut self.dogs {
                d.health = 0.0;
            }
            self.collect_kills();
            if self.generator.is_some() {
                self.round += 1;
                if let Some(g) = &mut self.generator {
                    let more = g.endless_round();
                    self.length = more.iter().find(|e| matches!(e.what, What::Boss { .. })).map_or(self.length, |e| e.z);
                    self.track.drain(..self.next);
                    self.next = 0;
                    self.track.extend(more);
                }
            } else if self.state == State::Run {
                self.state = State::Won;
            }
            return;
        }
        let near = b.z - self.dist <= BOSS_GAP + 0.5;
        if near && self.state == State::Run {
            b.x = ease(b.x, b.goal, if b.dash > 0.0 { 9.0 } else { 1.6 }, dt);
            b.wait -= dt;
            if b.wait <= 0.0 {
                self.boss_turn(&mut b);
            }
        }
        self.boss = Some(b);
    }

    fn boss_turn(&mut self, b: &mut Boss) {
        let angry = b.health < b.full * 0.45;
        b.turn += 1;
        b.act = 1.0;
        let pace = if angry { 0.75 } else { 1.0 };
        let mut lane = |x: f32, half: f32, left: f32, dash: bool| {
            self.zones.push(Zone { x, z: self.dist, shape: Shape::Lane(half), left, total: left, dash });
        };
        use Attack::*;
        let order: &[Attack] = match b.kind {
            BossKind::Alpha => &[Charge, Pack],
            BossKind::Bruno => &[Charge, Pack, Charge, Throw],
            BossKind::Robot => &[Beams, Throw, Pack, Beams],
            BossKind::Poodle => &[Throw, Pack, Charge, Throw],
            BossKind::Cerberus => &[Throw, Beams, Charge, Pack],
            BossKind::Miner => &[Roll, Charge, Roll, Pack],
            BossKind::Thunder => &[Beams, Wave, Throw, Wave],
            BossKind::Admiral => &[Roll, Pack, Wave, Charge],
            BossKind::Sputnik => &[Throw, Wave, Beams, Throw],
            BossKind::Magma => &[Roll, Throw, Charge, Wave],
            BossKind::Dachshund => &[Charge, Pack, Roll, Pack],
            BossKind::Santa => &[Roll, Pack, Throw, Roll],
            BossKind::Doctor => &[Throw, Vanish, Beams, Pack],
            BossKind::Nightmare => &[Vanish, Wave, Throw, Beams],
            BossKind::Baron => &[Pack, Vanish, Roll, Wave, Beams],
        };
        let attack = order[b.turn % order.len()];
        self.events.push(Event::BossAct { kind: b.kind, attack });
        match attack {
            Attack::Charge => {
                b.goal = self.x.clamp(-2.9, 2.9);
                lane(b.goal, 1.45, 1.35 * pace, true);
                b.wait = 3.4 * pace;
            }
            Attack::Pack | Attack::Vanish => {
                if attack == Attack::Vanish {
                    b.veil = 2.4;
                }
                let breed = if matches!(b.kind, BossKind::Alpha | BossKind::Bruno | BossKind::Nightmare) { Breed::Pug } else { Breed::Shepherd };
                let n = 7 + (self.level.map_or(8, |l| depth(l) as usize) / 2).min(12) + if angry { 4 } else { 0 };
                let x = b.x;
                // Große Meuten bestehen aus schwächeren Hunden, sonst decken sie den Boss endlos.
                let health = (b.full * (0.17 / n as f32).min(0.012)).max(breed.health());
                b.goal = -b.x.signum() * self.rng.range(1.0, 2.6);
                self.spawn(What::Pack { breed, n, health, x, spread: 2.6 }, b.z + 1.5);
                b.wait = 3.0 * pace;
            }
            Attack::Throw => {
                let n = if angry { 5 } else { 3 };
                for i in 0..n {
                    let x = if i == 0 { self.x } else { self.rng.range(-HALF + 1.0, HALF - 1.0) };
                    let left = (1.25 + i as f32 * 0.24) * pace.max(0.85);
                    let z = self.dist + self.rng.range(-0.8, 0.8);
                    self.zones.push(Zone { x, z, shape: Shape::Circle(1.35), left, total: left, dash: false });
                }
                b.goal = self.rng.range(-2.6, 2.6);
                b.wait = 3.2 * pace;
            }
            Attack::Wave => {
                // Hinter der Welle ist es sicher: in die Bahn wechseln, die schon getroffen ist.
                let side = self.rng.sign();
                for i in 0..3 {
                    lane((i as f32 - 1.0) * side * HALF * 0.667, HALF * 0.333, (1.3 + i as f32 * 0.75) * pace.max(0.85), false);
                }
                b.goal = 0.0;
                b.wait = 4.4 * pace;
            }
            Attack::Roll => {
                let n = if angry { 4 } else { 3 };
                for i in 0..n {
                    let x = if i == 0 { self.x } else { (self.rng.below(3) as f32 - 1.0) * 2.9 };
                    self.spawn(What::Roller { x: x.clamp(-3.4, 3.4), speed: 9.5 }, b.z + i as f32 * 6.0);
                }
                b.goal = self.rng.range(-2.4, 2.4);
                b.wait = 4.0 * pace;
            }
            Attack::Beams => {
                let free = self.rng.below(3);
                for i in (0..3).filter(|i| *i != free) {
                    lane((i as f32 - 1.0) * HALF * 0.667, HALF * 0.333, 1.6 * pace, false);
                }
                b.goal = (free as f32 - 1.0) * 2.4;
                b.wait = 3.6 * pace;
            }
        }
        b.wait *= self.loadout.difficulty.rules().pause;
    }

    fn tidy(&mut self) {
        let behind = self.dist - 9.0;
        self.dogs.retain(|d| d.z > behind);
        self.gates.retain(|g| g.z > behind);
        self.crates.retain(|c| c.z > behind);
        self.hazards.retain(|h| h.z > behind);
        self.fishes.retain(|f| !f.taken && f.z > behind);
    }

    /// Fische am Ende eines Laufs, einschließlich Siegprämie.
    pub fn reward(&self) -> i32 {
        let bonus = match (self.state, self.level) {
            (State::Won, Some(level)) => 20.0 + depth(level) * 5.0 + (self.count as f32).sqrt() * 2.0,
            _ => 0.0,
        };
        (self.fish + bonus * self.loadout.fish).round() as i32
    }

    /// Ein bis drei Sterne danach, wie viel vom größten Rudel übrig ist.
    pub fn stars(&self) -> u8 {
        let kept = self.count as f32 / self.most.max(1) as f32;
        if kept > 0.75 { 3 } else if kept > 0.4 { 2 } else { 1 }
    }

    fn worth(&self, op: Op) -> f32 {
        let n = self.count as f32;
        match op {
            Op::Add(v) => v,
            Op::Mul(m) => n * (m - 1) as f32,
            Op::Div(d) => n / d as f32 - n,
            Op::Weapon(w) => n * (w.strength() / self.weapon.strength() - 1.0) + n * 0.02,
            Op::Drone => n * 0.12 + 2.0,
            Op::Rate | Op::Power => n * 0.15,
            Op::Shield(s) => s as f32 * 0.8,
        }
    }

    /// Einfacher Mitspieler für die Vorführung im Menü und die Tests.
    pub fn autopilot(&self) -> Input {
        let mut best = (f32::MIN, 0.0);
        let width = self.extent() * 0.8;
        for i in -7..=7 {
            let x = i as f32 * 0.55;
            let mut score = -(x - self.x).abs() * 0.12 - x.abs() * 0.04;
            for g in self.gates.iter().filter(|g| g.z > self.dist && g.z < self.dist + 24.0) {
                let side = usize::from(x > 0.0);
                if self.worth(g.ops[side]) > self.worth(g.ops[1 - side]) {
                    score += 12.0;
                }
                if x.abs() < 0.5 {
                    score -= 4.0;
                }
            }
            for z in &self.zones {
                let (Shape::Circle(r) | Shape::Lane(r)) = z.shape;
                let overlap = (r + width - (x - z.x).abs()).max(0.0);
                // Was gleich einschlägt, zählt mehr als das Übernächste.
                score -= overlap * (18.0 - z.left * 8.0).clamp(4.0, 16.0);
            }
            for h in self.hazards.iter().filter(|h| h.z > self.dist - 3.0 && h.z < self.dist + if h.kind == HazardKind::Roller { 17.0 } else { 11.0 }) {
                let there = match h.kind {
                    HazardKind::Vacuum => (h.x + h.speed * ((h.z - self.dist) / RUN_SPEED).max(0.0)).clamp(-HALF, HALF),
                    HazardKind::Saw | HazardKind::Roller => h.x,
                };
                let need = width + if h.kind == HazardKind::Saw { SAW } else { 0.9 };
                score -= (need - (x - there).abs()).max(0.0) * 9.0;
            }
            for c in self.crates.iter().filter(|c| c.z > self.dist) {
                let gap = c.z - self.dist;
                if gap < 6.0 {
                    score -= (width + 1.1 - (x - c.x).abs()).max(0.0) * 9.0;
                } else if gap < 32.0 && (x - c.x).abs() < 1.2 {
                    score += 1.5;
                }
            }
            for d in self.dogs.iter().filter(|d| d.z > self.dist && d.z < self.dist + 30.0) {
                if (d.x - x).abs() < 1.0 + width * 0.6 {
                    score += 0.35 * d.breed.bite() as f32;
                }
            }
            if let Some(b) = &self.boss {
                score -= (b.x - x).abs() * 1.2;
            }
            if score > best.0 {
                best = (score, x);
            }
        }
        Input { goal: best.1, rage: self.dogs.len() > 12 || self.boss.is_some() }
    }
}

#[cfg(test)]
impl GatePair {
    pub fn fixed(z: f32, ops: [Op; 2]) -> GatePair {
        GatePair { z, ops, gain: 0.0, pulse: [0.0; 2], limit: 1000.0 }
    }
}
