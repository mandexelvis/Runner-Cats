//! Übersetzt den Spielzustand in Bilder: Kamera, Licht, Figuren, Effekte.

use crate::fx::*;
use crate::gfx::*;
use crate::models::*;
use crate::scenery::{CHUNK, Scenery};
use crate::sim::{self, HazardKind, MAX_VISIBLE, Shape, State, World};
use crate::track::*;
use crate::util::{Rng, ease, smooth};
use macroquad::math::{Mat3, Mat4, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

pub const GOOD: [f32; 3] = [0.12, 0.62, 1.0];
pub const BAD: [f32; 3] = [1.0, 0.1, 0.09];
pub const GOLD: [f32; 3] = [1.0, 0.62, 0.12];
pub const MINT: [f32; 3] = [0.3, 1.0, 0.4];

/// Kurzer Text, der über der Strecke aufsteigt.
pub struct Popup {
    pub text: String,
    pub pos: Vec3,
    pub color: [f32; 3],
    pub size: f32,
    pub age: f32,
}

pub struct View {
    pub renderer: Renderer,
    pub models: Models,
    pub fx: Fx,
    pub camera: Camera,
    pub env: Environment,
    pub popups: Vec<Popup>,
    pub time: f32,
    /// Erschütterungen erlaubt.
    pub shaking: bool,
    scene: Scene,
    scenery: Vec<Scenery>,
    ground: MeshId,
    sky: MeshId,
    shake: f32,
    hurt: f32,
    flash: f32,
    rng: Rng,
    reach: f32,
    victory: f32,
}

fn environment(area: Area) -> Environment {
    let base = Environment {
        sun_dir: vec3(-0.5, 0.72, -0.48).normalize(),
        sun: [0.5, 0.62, 1.05],
        sky: [0.2, 0.22, 0.42],
        ground: [0.13, 0.07, 0.16],
        fog: [0.055, 0.03, 0.115],
        fog_start: 20.0,
        fog_end: 118.0,
        accent: [1.0, 0.12, 0.55],
        accent2: [0.1, 0.8, 1.0],
        area: area as usize as f32,
        time: 0.0,
        scroll: 0.0,
        bend: Vec2::ZERO,
        wet: 1.0,
        hurt: 0.0,
        rage: 0.0,
        flash: 0.0,
    };
    match area {
        Area::Neon => base,
        Area::Harbor => Environment {
            sun: [0.4, 0.68, 0.8],
            sky: [0.17, 0.27, 0.32],
            ground: [0.08, 0.1, 0.1],
            fog: [0.035, 0.085, 0.1],
            fog_start: 12.0,
            fog_end: 88.0,
            accent: [0.1, 0.85, 0.9],
            accent2: [1.0, 0.5, 0.1],
            wet: 0.85,
            ..base
        },
        Area::Fair => Environment {
            sun: [0.75, 0.55, 0.8],
            sky: [0.27, 0.18, 0.33],
            ground: [0.17, 0.08, 0.09],
            fog: [0.085, 0.028, 0.085],
            accent: [1.0, 0.5, 0.08],
            accent2: [1.0, 0.08, 0.3],
            wet: 0.45,
            ..base
        },
        Area::Fortress => Environment {
            sun: [1.0, 0.5, 0.32],
            sky: [0.3, 0.15, 0.13],
            ground: [0.3, 0.09, 0.03],
            fog: [0.13, 0.028, 0.012],
            fog_start: 18.0,
            fog_end: 105.0,
            accent: [1.0, 0.22, 0.04],
            accent2: [1.0, 0.6, 0.1],
            wet: 0.3,
            ..base
        },
        Area::Cave => Environment { sun: [0.3,0.42,0.62], sky: [0.2,0.24,0.36], ground: [0.14,0.1,0.2], fog: [0.022,0.03,0.062], fog_start: 14.0, fog_end: 86.0, accent: [0.1,0.75,1.0], accent2: [0.65,0.2,1.0], wet: 0.5, ..base },
        Area::Clouds => Environment { sun: [1.25,0.78,0.5], sky: [0.3,0.3,0.55], ground: [0.32,0.2,0.32], fog: [0.36,0.2,0.32], fog_start: 30.0, fog_end: 125.0, accent: [1.0,0.62,0.2], accent2: [1.0,0.45,0.7], wet: 0.1, ..base },
        Area::Sea => Environment { sun: [0.6,1.15,1.1], sky: [0.2,0.5,0.62], ground: [0.12,0.28,0.28], fog: [0.012,0.15,0.21], fog_start: 10.0, fog_end: 82.0, accent: [0.1,0.95,0.85], accent2: [1.0,0.4,0.5], wet: 0.0, ..base },
        Area::Station => Environment { sun: [1.15,1.15,1.25], sky: [0.24,0.28,0.4], ground: [0.12,0.14,0.2], fog: [0.014,0.018,0.042], fog_start: 40.0, fog_end: 150.0, accent: [0.15,0.7,1.0], accent2: [1.0,0.5,0.1], wet: 0.5, ..base },
        Area::Lava => Environment { sun: [1.25,0.62,0.32], sky: [0.36,0.2,0.18], ground: [0.55,0.16,0.04], fog: [0.2,0.055,0.018], fog_start: 18.0, fog_end: 118.0, accent: [1.0,0.35,0.05], accent2: [1.0,0.75,0.2], wet: 0.1, ..base },
        Area::Meadow => Environment { sun: [1.75,1.45,1.0], sky: [0.42,0.56,0.76], ground: [0.22,0.28,0.13], fog: [0.27,0.42,0.58], fog_start: 36.0, fog_end: 140.0, accent: [1.0,0.7,0.25], accent2: [0.5,1.0,0.4], wet: 0.0, ..base },
        Area::Christmas => Environment { sun: [0.62,0.72,1.1], sky: [0.3,0.34,0.55], ground: [0.24,0.2,0.26], fog: [0.045,0.06,0.13], fog_start: 20.0, fog_end: 112.0, accent: [1.0,0.55,0.15], accent2: [1.0,0.12,0.12], wet: 0.3, ..base },
        Area::Shelter => Environment { sun: [0.42,0.62,0.5], sky: [0.19,0.27,0.23], ground: [0.09,0.1,0.08], fog: [0.035,0.06,0.045], fog_start: 10.0, fog_end: 80.0, accent: [1.0,0.1,0.05], accent2: [0.5,1.0,0.35], wet: 0.8, ..base },
        Area::Nightmare => Environment { sun: [0.85,0.45,1.1], sky: [0.33,0.16,0.44], ground: [0.24,0.05,0.2], fog: [0.085,0.016,0.11], fog_start: 14.0, fog_end: 92.0, accent: [0.85,0.15,1.0], accent2: [1.0,0.1,0.3], wet: 0.4, ..base },
        Area::Graveyard => Environment { sun: [0.62,0.82,0.9], sky: [0.2,0.28,0.32], ground: [0.09,0.12,0.1], fog: [0.04,0.085,0.08], fog_start: 12.0, fog_end: 88.0, accent: [0.3,1.0,0.5], accent2: [1.0,0.5,0.12], wet: 0.3, ..base },
    }
}

fn color_of(prize: Prize) -> [f32; 3] {
    match prize {
        Prize::Cats(_) => GOOD,
        Prize::Weapon(w) => w.color(),
        Prize::Drone => [0.3, 0.75, 1.0],
        Prize::Shield(_) => [0.3, 1.0, 0.8],
        Prize::Fish(_) => GOLD,
    }
}

fn at(p: Vec3) -> Mat4 {
    Mat4::from_translation(p)
}

fn spin(y: f32) -> Mat4 {
    Mat4::from_rotation_y(y)
}

fn tip(x: f32) -> Mat4 {
    Mat4::from_rotation_x(x)
}

fn lean(z: f32) -> Mat4 {
    Mat4::from_rotation_z(z)
}

fn grow(s: f32) -> Mat4 {
    Mat4::from_scale(Vec3::splat(s))
}

/// Zustand einer Katze fürs Zeichnen.
struct CatPose {
    stride: f32,
    phase: f32,
    kick: f32,
    cheer: f32,
    gun: Option<Weapon>,
    dissolve: f32,
    glow: f32,
}

impl View {
    pub fn new() -> View {
        let mut renderer = Renderer::new();
        let models = Models::new(&mut renderer);
        let scenery = Area::ALL.into_iter().map(|a| Scenery::new(&mut renderer, a)).collect();
        let ground = renderer.add_mesh(&ground_mesh());
        let sky = renderer.add_mesh(&sky_mesh());
        View {
            renderer,
            models,
            fx: Fx::default(),
            camera: Camera { eye: vec3(0.0, 6.0, 9.0), target: vec3(0.0, 1.0, -8.0), fov: 52.0, roll: 0.0 },
            env: environment(Area::Neon),
            popups: Vec::new(),
            time: 0.0,
            shaking: true,
            scene: Scene::default(),
            scenery,
            ground,
            sky,
            shake: 0.0,
            hurt: 0.0,
            flash: 0.0,
            rng: Rng(99),
            reach: 1.0,
            victory: 0.0,
        }
    }

    /// Vor jedem neuen Lauf.
    pub fn reset(&mut self) {
        self.fx = Fx::default();
        self.popups.clear();
        (self.shake, self.hurt, self.flash, self.victory) = (0.0, 0.0, 0.0, 0.0);
    }

    pub fn popup(&mut self, text: String, pos: Vec3, color: [f32; 3], size: f32) {
        if self.popups.len() < 24 {
            self.popups.push(Popup { text, pos, color, size, age: 0.0 });
        }
    }

    fn shake_by(&mut self, amount: f32) {
        self.shake = (self.shake + amount).min(1.2);
    }

    /// Macht aus einem Ereignis des Spielablaufs Funken und Licht.
    pub fn show(&mut self, world: &World, event: &sim::Event) {
        use sim::Event;
        let rng = &mut self.rng;
        let fx = &mut self.fx;
        match *event {
            Event::Shot { x, z, weapon, drone } => {
                let (y, color) = if drone { (2.3, [0.3, 0.7, 1.0]) } else { (0.55, weapon.color()) };
                let p = vec3(x, y, z + 0.1);
                fx.add(rng, Particle::new(Kind::Glow, p, color).vel(vec3(0.0, 0.0, world.speed)).life(0.07).size(0.24, 0.42).power(3.4));
                if rng.chance(0.05) {
                    fx.light(p + vec3(0.0, 0.5, 1.0), color, 5.0, 1.6, 0.09);
                }
                if weapon == Weapon::Rocket && !drone {
                    fx.add(rng, Particle::new(Kind::Smoke, p, [0.4, 0.4, 0.45]).life(0.5).size(0.15, 0.5).power(0.0));
                }
            }
            // Am Boss schlägt alles an derselben Stelle ein; wenige Blitze genügen dort.
            Event::Hit { x, z, .. } if world.boss.as_ref().is_some_and(|b| (b.z - z - 1.4).abs() < 0.1 && (b.x - x).abs() < 1.8) && rng.chance(0.85) => {}
            Event::Hit { x, z, weapon } => {
                let p = vec3(x, 0.6, z);
                fx.add(rng, Particle::new(Kind::Glow, p, weapon.color()).life(0.1).size(0.3, 0.5).power(3.0));
                if rng.chance(0.4) {
                    fx.sparks(rng, p, weapon.color(), 2, 5.0);
                }
            }
            Event::Blast { x, z, radius } => {
                if fx.particles.len() < 1500 || rng.chance(0.3) {
                    fx.explode(rng, vec3(x, 0.2, z), radius * 0.62, [1.0, 0.42, 0.1]);
                }
                self.shake_by(0.035);
            }
            Event::Bolt { from, to } => fx.bolts.push(Bolt { from: vec3(from.0, 0.7, from.1), to: vec3(to.0, 0.7, to.1), age: 0.0 }),
            Event::Kill { breed, x, z, size } => {
                let away = vec3((x - world.x) * 0.6 + rng.range(-1.5, 1.5), rng.range(4.0, 7.0), rng.range(3.0, 8.0));
                let turn = vec3(rng.range(-9.0, 9.0), rng.range(-4.0, 4.0), rng.range(-7.0, 7.0));
                fx.tumbles.push(Tumble { figure: Figure::Dog(breed, size), pos: vec3(x, 0.4, z), vel: away, spin: turn, age: 0.0, life: rng.range(0.65, 0.95) });
                let p = vec3(x, 0.6, z);
                fx.sparks(rng, p, [1.0, 0.4, 0.12], 5, 6.0);
                fx.add(rng, Particle::new(Kind::Glow, p, [1.0, 0.45, 0.15]).life(0.2).size(0.5, 1.0).power(2.0));
                fx.add(rng, Particle::new(Kind::Smoke, p, [0.2, 0.16, 0.18]).vel(Vec3::Y).life(0.7).size(0.4, 0.9).power(0.0));
                if breed == Breed::Bulldog {
                    fx.explode(rng, p, 1.3, [1.0, 0.4, 0.1]);
                    self.shake_by(0.22);
                }
            }
            Event::Bite { x, z } => {
                fx.add(rng, Particle::new(Kind::Glow, vec3(x, 0.6, z), [1.0, 0.1, 0.1]).life(0.16).size(0.5, 0.9).power(3.0));
            }
            Event::CatLost { x, z, coat } => {
                let turn = vec3(rng.range(-6.0, 6.0), rng.range(-8.0, 8.0), rng.range(-6.0, 6.0));
                let vel = vec3(rng.range(-3.0, 3.0), rng.range(5.0, 8.0), rng.range(-2.0, 2.0));
                if fx.tumbles.len() < 90 {
                    fx.tumbles.push(Tumble { figure: Figure::Cat(coat), pos: vec3(x, 0.4, z), vel, spin: turn, age: 0.0, life: 0.8 });
                }
                fx.sparks(rng, vec3(x, 0.6, z), [0.3, 0.9, 1.0], 4, 4.0);
                self.hurt = (self.hurt + 0.13).min(0.75);
                self.shake_by(0.07);
            }
            Event::ShieldHit { x, z } => {
                fx.sparks(rng, vec3(x, 0.8, z), [0.3, 1.0, 0.8], 6, 5.0);
                fx.add(rng, Particle::new(Kind::Ring, vec3(x, 0.1, z), [0.3, 1.0, 0.8]).life(0.3).size(0.3, 1.3).power(3.0));
            }
            // Bei Dauerfeuer genügt jeder dritte Funke, sonst verschwindet das Tor im Licht.
            Event::GateHit { x, z, good } if rng.chance(0.35) => {
                let c = if good { GOOD } else { BAD };
                let y = 0.9 + rng.range(-0.3, 0.6);
                fx.add(rng, Particle::new(Kind::Glow, vec3(x, y, z - 0.1), c).life(0.12).size(0.2, 0.32).power(2.5));
            }
            Event::GateHit { .. } => {}
            Event::Gate { op, x, z, before, after } => {
                let color = if !op.good() { BAD } else if matches!(op, Op::Add(_) | Op::Mul(_)) { GOOD } else { GOLD };
                for i in 0..26 {
                    let a = i as f32 / 26.0 * TAU;
                    let v = vec3(a.cos() * 5.0, rng.range(1.0, 5.0), a.sin() * 5.0 + world.speed);
                    fx.add(rng, Particle::new(Kind::Spark, vec3(x, 0.8, z), color).vel(v).life(0.55).size(0.06, 0.02).power(7.0).fall(6.0, 1.5));
                }
                fx.add(rng, Particle::new(Kind::Ring, vec3(x, 0.08, z), color).vel(vec3(0.0, 0.0, world.speed)).life(0.5).size(0.6, 4.2).power(4.0));
                fx.light(vec3(x, 2.0, z + 1.0), color, 11.0, 4.0, 0.5);
                let text = match op {
                    Op::Weapon(w) => w.name().to_uppercase(),
                    Op::Drone => "DROHNE".into(),
                    Op::Rate => "FEUERRATE +15 %".into(),
                    Op::Power => "SCHADEN +15 %".into(),
                    Op::Shield(n) => format!("SCHILD +{n}"),
                    _ if after >= before => format!("+{}", after - before),
                    _ => format!("-{}", before - after),
                };
                self.popup(text, vec3(x, 2.6, z), color, if matches!(op, Op::Add(_) | Op::Mul(_) | Op::Div(_)) { 58.0 } else { 38.0 });
                if !op.good() {
                    self.shake_by(0.35);
                    self.hurt = 0.6;
                }
            }
            Event::CrateHit { x, z } => fx.sparks(rng, vec3(x, 0.9, z), [1.0, 0.7, 0.3], 2, 4.5),
            Event::CrateOpen { x, z, prize } => {
                fx.explode(rng, vec3(x, 0.6, z), 1.1, [1.0, 0.5, 0.15]);
                fx.shards(rng, vec3(x, 0.9, z), [0.24, 0.2, 0.17], 14);
                self.shake_by(0.2);
                if let Some(prize) = prize {
                    let text = match prize {
                        Prize::Cats(n) => format!("+{n} KATZEN"),
                        Prize::Weapon(w) => w.name().to_uppercase(),
                        Prize::Drone => "DROHNE".into(),
                        Prize::Shield(n) => format!("SCHILD +{n}"),
                        Prize::Fish(n) => format!("+{n} FISCHE"),
                    };
                    self.popup(text, vec3(x, 2.2, z), color_of(prize), 36.0);
                }
            }
            Event::Fish { x, z } => {
                fx.sparks(rng, vec3(x, 0.6, z), GOLD, 4, 3.5);
                fx.add(rng, Particle::new(Kind::Glow, vec3(x, 0.6, z), GOLD).vel(vec3(0.0, 2.0, world.speed)).life(0.25).size(0.5, 0.1).power(3.0));
            }
            Event::Rage => {
                let p = vec3(world.x, 0.1, world.dist);
                fx.add(rng, Particle::new(Kind::Ring, p, MINT).vel(vec3(0.0, 0.0, world.speed)).life(0.7).size(1.0, 9.0).power(6.0));
                fx.light(p + Vec3::Y * 2.0, MINT, 16.0, 6.0, 0.8);
                self.shake_by(0.4);
                self.popup("KATZENMINZE!".into(), vec3(world.x, 3.0, world.dist), MINT, 60.0);
            }
            Event::BossSeen(_) | Event::BossAct { .. } => {}
            Event::Slam { x, z, radius } => {
                for i in 0..4 {
                    let p = vec3(x + rng.range(-0.6, 0.6) * radius, 0.1, z + rng.range(-0.6, 0.6) * radius + i as f32 * 0.4 - 0.8);
                    fx.explode(rng, p, radius * 0.75, [1.0, 0.35, 0.08]);
                }
                fx.shards(rng, vec3(x, 0.2, z), [0.1, 0.1, 0.12], 10);
                self.shake_by(0.5);
            }
            Event::BossDown { x, z, .. } => {
                for _ in 0..9 {
                    let p = vec3(x + rng.range(-1.8, 1.8), rng.range(0.2, 2.6), z + rng.range(-1.8, 1.8));
                    let radius = rng.range(1.2, 2.4);
                    fx.explode(rng, p, radius, [1.0, 0.45, 0.12]);
                }
                fx.shards(rng, vec3(x, 1.4, z), [0.3, 0.28, 0.3], 40);
                fx.add(rng, Particle::new(Kind::Ring, vec3(x, 0.1, z), [1.0, 0.7, 0.3]).life(1.0).size(1.0, 16.0).power(6.0));
                self.shake_by(1.2);
                self.flash = 0.9;
            }
            Event::Travel(area) => {
                self.flash = 2.2;
                self.popup(area.name().to_uppercase(), vec3(world.x, 3.2, world.dist + 4.0), GOLD, 64.0);
            }
            Event::Lost => {
                self.hurt = 1.0;
                self.shake_by(0.8);
            }
        }
    }

    pub fn update(&mut self, world: &World, dt: f32) {
        self.time += dt;
        self.fx.update(dt);
        self.popups.retain_mut(|p| {
            p.age += dt;
            p.pos.y += dt * 1.1;
            p.pos.z += world.speed * dt;
            p.age < 1.35
        });
        self.shake = (self.shake - dt * 1.9).max(0.0);
        self.hurt = ease(self.hurt, if world.state == State::Lost { 0.35 } else { 0.0 }, 3.2, dt);
        self.flash = (self.flash - dt * 2.4).max(0.0);
        let fighting = world.boss.as_ref().is_some_and(|b| b.z - world.dist < 26.0);
        let wide = world.extent() + if fighting { 1.6 } else { 0.0 };
        self.reach = ease(self.reach, wide, 1.6, dt);
        self.victory = ease(self.victory, if world.state == State::Won { 1.0 } else { 0.0 }, 1.1, dt);

        let e = self.reach;
        let v = self.victory;
        let jolt = if self.shaking { self.shake * self.shake * 0.45 } else { 0.0 };
        let t = self.time * 31.0;
        let tremble = vec3((t * 1.3).sin(), (t * 1.7 + 1.0).sin(), (t * 1.1 + 2.0).sin()) * jolt;
        // Beim Sieg fährt die Kamera heran; das Rudel jubelt links neben der Abrechnung.
        let angle = v * 0.45;
        let radius = 8.4 + e * 1.0 - v * 1.0;
        let height = 5.6 + e * 0.95 - v * (2.9 + e * 0.6);
        let middle = world.x * 0.55;
        self.camera.eye = vec3(middle + angle.sin() * radius, height, angle.cos() * radius) + tremble;
        self.camera.target = vec3(world.x * 0.62 * (1.0 - v) + (world.x + 3.2) * v, 0.9, -8.0 * (1.0 - v)) + tremble * 0.6;
        self.camera.roll = tremble.x * 0.05;
        self.camera.fov = 52.0 + if world.raging > 0.0 { 3.5 } else { 0.0 };

        let mut env = environment(world.area);
        env.time = self.time % 600.0;
        env.scroll = world.dist;
        env.bend = vec2((world.dist * 0.0062).sin() * 0.0021, 0.0012) * (1.0 - v * 0.8);
        env.hurt = self.hurt;
        env.rage = smooth(0.0, 0.5, world.raging);
        env.flash = self.flash;
        self.env = env;
    }

    /// Umrechnung in die Bildwelt: vorn ist -Z, das Rudel steht im Ursprung.
    fn put(world: &World, x: f32, y: f32, z: f32) -> Vec3 {
        vec3(x, y, world.dist - z)
    }

    pub fn draw(&mut self, world: &World) {
        let mut scene = std::mem::take(&mut self.scene);
        scene.clear();
        self.backdrop(&mut scene, world);
        self.weather(&mut scene, world);
        self.cats(&mut scene, world);
        self.dogs(&mut scene, world);
        self.objects(&mut scene, world);
        self.shots(&mut scene, world);
        self.boss(&mut scene, world);
        self.tumbles(&mut scene, world);
        self.fx.draw(&mut scene, &self.models, &self.camera, world.dist, self.time);
        self.renderer.draw(&mut scene, &self.camera, &self.env);
        self.scene = scene;
    }

    fn backdrop(&self, scene: &mut Scene, world: &World) {
        scene.add_ground(self.ground, Instance::new(Mat4::IDENTITY));
        scene.add_far(self.sky, Instance::new(at(self.camera.eye)).material(SKY));
        let set = &self.scenery[world.area as usize];
        let (right, _) = self.camera.axes();
        let first = ((world.dist - 14.0) / CHUNK).floor() as i64;
        for i in first..first + 7 {
            let middle = (i as f32 + 0.5) * CHUNK;
            for side in [0u64, 1] {
                let mut pick = Rng((i as u64).wrapping_mul(31).wrapping_add(side * 7 + 5));
                let block = &set.blocks[pick.below(set.blocks.len())];
                let sign = if side == 0 { 1.0 } else { -1.0 };
                let p = Self::put(world, 0.0, 0.0, middle);
                scene.add_far(block.mesh, Instance::new(at(p) * Mat4::from_scale(vec3(sign, 1.0, 1.0))));
                for (mesh, q) in &block.signs {
                    let hum = if ((self.time * 13.0 + i as f32 * 3.0).sin() + (self.time * 31.0).sin()) > 1.86 { -0.5 } else { 0.0 };
                    scene.add_far(*mesh, Instance::new(at(p + vec3(q.x * sign, q.y, q.z))).glow(hum));
                }
                for l in &block.lamps {
                    let q = p + vec3(l.pos.x * sign, l.pos.y, l.pos.z);
                    if q.z < 8.0 && q.z > -46.0 {
                        scene.light(q, l.radius, l.color, 1.5);
                    }
                    if l.pos.y > 4.0 && q.z > -80.0 && q.z < 4.0 {
                        let m = at(q - Vec3::Y * 2.4) * Mat4::from_mat3(Mat3::from_cols(right * 2.1, Vec3::Y * 2.6, Vec3::Z));
                        scene.add_glow(self.models.quad, Instance::new(m).tint(l.color).glow(0.2).material(CONE));
                    }
                }
            }
            if i % 2 == 0 {
                let mesh = set.arches[(i / 2).rem_euclid(set.arches.len() as i64) as usize];
                scene.add_far(mesh, Instance::new(at(Self::put(world, 0.0, 0.0, middle + 5.0))));
            }
        }
        if let Some((mesh, spot, turn)) = set.landmark {
            // Wandert langsamer als die Strecke und bleibt so lange am Horizont.
            let z = spot.z + (world.dist * 0.05) % 22.0;
            scene.add_far(mesh, Instance::new(at(vec3(spot.x, spot.y, z)) * lean(self.time * turn)));
        }
        // Licht über dem Rudel und voraus, damit Freund und Feind gut lesbar bleiben
        scene.light(vec3(world.x * 0.8, 4.2, 3.2), 13.0, [0.75, 0.88, 1.0], 1.5);
        scene.light(vec3(0.0, 5.5, -13.0), 17.0, [1.0, 0.75, 0.62], 1.35);
        scene.light(vec3(0.0, 6.0, -27.0), 18.0, self.env.accent, 1.0);
    }

    fn weather(&self, scene: &mut Scene, world: &World) {
        let t = self.time;
        let (right, up) = self.camera.axes();
        let face = Mat3::from_cols(right, up, right.cross(up));
        let slide = world.dist;
        let quad = self.models.quad;
        let hash = |i: usize, k: f32| ((i as f32 * 127.1 + k * 311.7).sin() * 43_758.547).fract().abs();
        match world.area {
            Area::Neon | Area::Harbor | Area::Shelter => {
                let n = if world.area == Area::Harbor { 120 } else { 260 };
                for i in 0..n {
                    let depth = 34.0;
                    let z = 6.0 - (hash(i, 1.0) * depth - slide).rem_euclid(depth);
                    let y = 12.0 - (hash(i, 2.0) * 13.0 + t * (17.0 + hash(i, 4.0) * 5.0)).rem_euclid(13.0);
                    let p = vec3(hash(i, 3.0) * 26.0 - 13.0 + y * 0.12, y, z);
                    let m = at(p) * Mat4::from_mat3(Mat3::from_cols(right * 0.014, vec3(0.12, 1.0, 0.0) * 0.42, Vec3::Z));
                    scene.add_glow(quad, Instance::new(m).tint([0.55, 0.72, 1.0]).glow(0.55).material(STREAK));
                }
            }
            Area::Sea => {
                // Luftblasen
                for i in 0..90 {
                    let depth = 40.0;
                    let z = 6.0 - (hash(i, 1.0) * depth - slide).rem_euclid(depth);
                    let y = (hash(i, 2.0) * 13.0 + t * (1.0 + hash(i, 5.0) * 1.6)).rem_euclid(13.0);
                    let x = hash(i, 3.0) * 24.0 - 12.0 + (t * 1.6 + i as f32).sin() * 0.3;
                    let m = at(vec3(x, y, z)) * Mat4::from_mat3(face) * grow(0.06 + 0.14 * hash(i, 6.0));
                    scene.add_glow(quad, Instance::new(m).tint([0.5, 0.95, 1.0]).glow(0.7).material(RING));
                }
            }
            Area::Fair | Area::Fortress | Area::Cave | Area::Clouds | Area::Station | Area::Lava | Area::Meadow | Area::Christmas | Area::Nightmare | Area::Graveyard => {
                // Anzahl, Steigen je Sekunde, Größe, Leuchten und Farben der Schwebteilchen
                let (n, rise, size, power, colors): (usize, f32, f32, f32, [[f32; 3]; 3]) = match world.area {
                    Area::Fortress => (130, 1.6, 1.0, 5.0, [[1.0, 0.36, 0.08]; 3]),
                    Area::Lava => (190, 2.2, 1.0, 5.5, [[1.0, 0.36, 0.08], [1.0, 0.55, 0.1], [1.0, 0.2, 0.04]]),
                    Area::Cave => (60, 0.25, 0.9, 4.0, [[0.2, 0.8, 1.0], [0.7, 0.3, 1.0], [0.3, 1.0, 0.6]]),
                    Area::Clouds => (70, 0.3, 0.9, 2.6, [[1.0, 0.85, 0.5], [1.0, 1.0, 1.0], [1.0, 0.6, 0.8]]),
                    Area::Station => (50, 0.1, 0.5, 4.0, [[0.7, 0.85, 1.0]; 3]),
                    Area::Meadow => (60, 0.2, 0.8, 1.8, [[1.0, 1.0, 0.8], [1.0, 0.9, 0.4], [1.0, 1.0, 1.0]]),
                    Area::Christmas => (300, -1.7, 0.85, 1.5, [[0.85, 0.92, 1.0]; 3]),
                    Area::Nightmare => (110, 0.9, 1.1, 4.0, [[0.8, 0.2, 1.0], [1.0, 0.15, 0.35], [0.4, 0.2, 1.0]]),
                    Area::Graveyard => (45, 0.45, 1.9, 2.4, [[0.3, 1.0, 0.5], [0.4, 1.0, 0.8], [0.7, 1.0, 0.5]]),
                    _ => (70, 0.35, 1.0, 5.0, [[1.0, 0.75, 0.3], [1.0, 0.3, 0.5], [0.3, 0.8, 1.0]]),
                };
                for i in 0..n {
                    let depth = 40.0;
                    let z = 6.0 - (hash(i, 1.0) * depth - slide).rem_euclid(depth);
                    let y = (hash(i, 2.0) * 9.0 + t * rise * (0.6 + hash(i, 5.0))).rem_euclid(9.0);
                    let x = hash(i, 3.0) * 24.0 - 12.0 + (t * 0.7 + i as f32).sin() * 0.7;
                    let blink = 0.55 + 0.45 * (t * 3.0 + i as f32 * 1.7).sin();
                    let c = colors[i % 3];
                    let m = at(vec3(x, y, z)) * Mat4::from_mat3(face) * grow((0.055 + 0.04 * hash(i, 6.0)) * size);
                    scene.add_glow(quad, Instance::new(m).tint(c).glow(power * blink).material(GLOW));
                }
            }
        }
        // Bodennebel
        let thick = match world.area {
            Area::Harbor | Area::Graveyard => 0.4,
            Area::Nightmare | Area::Shelter => 0.28,
            Area::Meadow | Area::Station | Area::Sea => 0.0,
            _ => 0.17,
        };
        for i in 0..16 {
            let depth = 60.0;
            let z = 2.0 - (hash(i, 7.0) * depth - slide).rem_euclid(depth);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let x = side * (5.0 + hash(i, 8.0) * 7.0) + (t * 0.2 + i as f32).sin() * 1.5;
            let near = smooth(2.0, -6.0, z) * smooth(-58.0, -46.0, z);
            let m = at(vec3(x, 0.8, z)) * Mat4::from_mat3(face) * Mat4::from_scale(vec3(5.5, 1.7, 1.0));
            let c = self.env.fog.map(|c| (c * 2.4 + 0.03f32).powf(0.4545));
            scene.add_blend(1, quad, Instance::new(m).tint(c).alpha(thick * near).glow(0.8).flash(hash(i, 9.0)).material(SMOKE));
        }
    }

    fn cat(&self, scene: &mut Scene, base: Mat4, coat: usize, pose: &CatPose) {
        let rig = &self.models.cat;
        let (fur, pattern) = COATS[coat % COATS.len()];
        let swing = pose.phase.sin() * pose.stride;
        let hop = (pose.phase * 2.0).cos() * 0.09 * pose.stride + pose.cheer * (pose.phase * 1.2).sin().abs() * 0.7;
        let body = base * at(Vec3::Y * (0.06 + hop)) * tip(-0.2 * pose.stride - pose.kick * 0.03) * lean(swing * 0.06);
        let paint = |m: Mat4| Instance::new(m).tint(fur).dissolve(pose.dissolve).glow(pose.glow);
        scene.add(rig.body[pattern], paint(body));
        let nod = body * at(CAT_NECK) * tip(0.16 * pose.stride + hop * 0.3) * lean((pose.phase * 0.5).sin() * 0.05);
        scene.add(rig.head[pattern], paint(nod));
        for s in [-1.0f32, 1.0] {
            let hip = vec3(CAT_HIP.x * s, CAT_HIP.y, 0.0);
            scene.add(rig.leg[pattern], paint(body * at(hip) * tip(swing * s * 0.95 + 0.15 * pose.stride)));
        }
        let wag = (pose.phase * 0.5 + coat as f32).sin();
        scene.add(rig.tail[pattern], paint(body * at(CAT_TAIL) * spin(wag * 0.4) * tip(swing * 0.12)));
        let trim = pose.gun.map_or([0.2, 0.9, 1.0], |w| w.color());
        scene.add(rig.gear, Instance::new(body).tint(trim).dissolve(pose.dissolve));
        if let Some(w) = pose.gun {
            let raise = pose.cheer * (0.9 + 0.2 * (pose.phase * 1.2).sin());
            let m = body * at(CAT_SHOULDER + vec3(0.0, 0.0, pose.kick * 0.13)) * tip(0.2 * pose.stride + pose.kick * 0.05 + raise);
            scene.add(rig.guns[&w], Instance::new(m).tint(w.color()).dissolve(pose.dissolve));
        }
    }

    fn cats(&self, scene: &mut Scene, world: &World) {
        let raging = world.raging > 0.0;
        let stride = (world.speed / 7.2).clamp(0.15, 1.0);
        for c in &world.cats {
            let p = Self::put(world, c.x, 0.0, c.z);
            // Beim Sieg drehen sich alle zur Kamera.
            let turn = -(c.vx * 0.05).clamp(-0.5, 0.5) + self.victory * (PI + 0.35);
            let base = at(p) * spin(turn) * lean(-(c.vx * 0.025).clamp(-0.25, 0.25)) * grow(0.335 * c.size);
            let pose = CatPose {
                stride: if world.state == State::Won { stride * 0.3 } else { stride },
                phase: c.phase,
                kick: c.kick,
                cheer: self.victory,
                gun: Some(world.weapon),
                dissolve: 0.0,
                glow: 0.0,
            };
            self.cat(scene, base, c.coat, &pose);
        }
        if raging && !world.cats.is_empty() {
            for i in 0..10 {
                let a = self.time * 5.0 + i as f32 / 10.0 * TAU;
                let r = world.extent() + 0.7;
                let p = vec3(world.x + a.cos() * r, 0.3 + (self.time * 4.0 + i as f32).sin() * 0.25, a.sin() * r * 1.2);
                let (right, up) = self.camera.axes();
                let m = at(p) * Mat4::from_mat3(Mat3::from_cols(right * 0.4, up * 0.4, Vec3::Z));
                scene.add_glow(self.models.quad, Instance::new(m).tint(MINT).glow(2.4).material(GLOW));
            }
            scene.light(vec3(world.x, 1.8, 0.0), 9.0, MINT, 1.8);
        }
        if world.shield > 0 && !world.cats.is_empty() {
            let r = world.extent() + 0.95;
            let m = at(vec3(world.x, 0.2, 0.0)) * Mat4::from_scale(vec3(r, 1.9 + r * 0.1, r * 1.15));
            scene.add_glow(self.models.ball, Instance::new(m).tint([0.25, 0.95, 0.85]).alpha(0.7).material(BUBBLE));
        }
        for (i, d) in world.drones.iter().enumerate() {
            let y = 2.3 + (self.time * 2.4 + i as f32 * 1.9).sin() * 0.14;
            let base = at(Self::put(world, d.x, y, d.z)) * spin(-d.aim) * tip(-0.12);
            self.drone(scene, base);
        }
    }

    fn drone(&self, scene: &mut Scene, base: Mat4) {
        scene.add(self.models.drone, Instance::new(base));
        for (x, z) in [(-0.34f32, -0.34f32), (0.34, -0.34), (-0.34, 0.34), (0.34, 0.34)] {
            scene.add(self.models.rotor, Instance::new(base * at(vec3(x, 0.1, z)) * spin(self.time * 40.0 + x * 9.0)));
        }
    }

    /// Zeichnet jeden Hund und Boss; `gallop` 0 steht, 1 rennt.
    #[allow(clippy::too_many_arguments)]
    fn dog(&self, scene: &mut Scene, rig: &DogRig, base: Mat4, phase: f32, gallop: f32, bark: f32, flash: f32, dissolve: f32, hat: Option<MeshId>) {
        let paint = |m: Mat4| Instance::new(m).flash(flash).dissolve(dissolve);
        let hop = phase.sin() * 0.13 * gallop;
        let rock = phase.cos() * 0.1 * gallop;
        let body = base * at(Vec3::Y * (rig.hips[0].y + hop)) * tip(rock);
        scene.add(rig.body, paint(body));
        let trunk = body * at(Vec3::NEG_Y * rig.hips[0].y);
        if let Some(extra) = rig.extra {
            scene.add(extra, paint(trunk));
        }
        for (i, (p, yaw)) in rig.heads.iter().enumerate() {
            let own = (phase * 0.35 + i as f32 * 2.1).sin() * 0.08;
            let head = trunk * at(*p) * spin(*yaw + own) * tip(-rock * 1.3 + bark * 0.4 + own);
            scene.add(rig.head, paint(head));
            if let Some(hat) = hat {
                scene.add(hat, paint(head * grow(rig.head_size)));
            }
        }
        for (i, hip) in rig.hips.iter().enumerate() {
            for s in [-1.0f32, 1.0] {
                let beat = phase + if i == 0 { 0.0 } else { PI * 0.85 } + s * 0.28;
                let p = vec3(hip.x * s, hip.y, hip.z);
                scene.add(rig.leg, paint(trunk * at(p) * tip(beat.sin() * 0.85 * gallop)));
            }
        }
        scene.add(rig.tail, paint(trunk * at(rig.rump) * spin((phase * 1.3).sin() * 0.45)));
    }

    fn dogs(&self, scene: &mut Scene, world: &World) {
        let hat = self.models.hats.get(&world.area).copied();
        for d in &world.dogs {
            let rig = &self.models.dogs[&d.breed];
            let turn = PI + (d.vx * 0.12).clamp(-0.5, 0.5);
            let base = at(Self::put(world, d.x, 0.0, d.z)) * spin(turn) * grow(rig.scale * d.size);
            self.dog(scene, rig, base, d.phase, 0.25 + 0.75 * d.awake, 0.0, d.flash, 0.0, hat);
        }
    }

    fn boss(&self, scene: &mut Scene, world: &World) {
        let Some(b) = &world.boss else { return };
        let rig = &self.models.bosses[&b.kind];
        // Vorstoß bis ans Rudel und zurück
        let rush = (b.dash * PI).sin() * (b.z - world.dist - 1.0).max(0.0);
        let near = b.z - world.dist < 18.0;
        let gallop = if b.dash > 0.0 { 1.3 } else if near { 0.16 } else { 0.4 };
        let phase = b.phase * if b.dash > 0.0 { 3.2 } else { 1.0 };
        let p = Self::put(world, b.x, 0.0, b.z - rush);
        // Unverwundbar heißt durchscheinend.
        let veil = smooth(0.0, 0.35, b.veil) * (0.62 + 0.08 * (self.time * 9.0).sin());
        let rise = at(Vec3::Y * (b.act * PI).sin() * 0.4);
        let base = at(p) * rise * spin(PI) * tip((b.act * PI).sin() * 0.16) * grow(rig.scale);
        self.dog(scene, rig, base, phase, gallop, (b.act * PI).sin(), b.flash * 0.1, veil, rig.hat);
        scene.light(p + vec3(0.0, 3.6, 4.0), 11.0, [1.0, 0.5, 0.3], 1.7);
        if b.health < b.full * 0.45 {
            // Angeschlagen: Funken und Glut
            let (right, up) = self.camera.axes();
            for i in 0..6 {
                let t = (self.time * 0.9 + i as f32 / 6.0).fract();
                let q = p + vec3((i as f32 * 2.3).sin() * 1.3, 1.4 + t * 2.6, (i as f32 * 1.7).cos() * 0.9);
                let m = at(q) * Mat4::from_mat3(Mat3::from_cols(right, up, Vec3::Z)) * grow(0.7 + t * 0.7);
                scene.add_blend(2, self.models.quad, Instance::new(m).tint([0.2, 0.15, 0.15]).alpha(0.5 * (1.0 - t)).flash(i as f32 * 0.17).material(SMOKE));
                let m = at(q) * Mat4::from_mat3(Mat3::from_cols(right, up, Vec3::Z)) * grow(0.22 * (1.0 - t));
                scene.add_glow(self.models.quad, Instance::new(m).tint([1.0, 0.4, 0.1]).glow(4.0).material(GLOW));
            }
        }
    }

    /// Schwebendes Sinnbild für Waffen, Drohnen und andere Gewinne.
    fn emblem(&self, scene: &mut Scene, prize: Prize, p: Vec3, size: f32) {
        let turn = spin(self.time * 1.6);
        let bob = Vec3::Y * (self.time * 2.6 + p.x).sin() * 0.08;
        let icon = |scene: &mut Scene, i: Icon, c: [f32; 3]| {
            scene.add_far(self.models.icons[&i], Instance::new(at(p + bob) * grow(size)).tint(c));
        };
        match prize {
            Prize::Weapon(w) => {
                let m = at(p + bob) * spin(PI / 2.0 + (self.time * 1.4).sin() * 0.35) * grow(size * 1.35) * at(vec3(-0.46, 0.0, 0.5));
                scene.add_far(self.models.cat.guns[&w], Instance::new(m).tint(w.color()).glow(2.2));
            }
            Prize::Drone => {
                let m = at(p + bob) * turn * grow(size * 2.0);
                scene.add_far(self.models.drone, Instance::new(m).glow(3.0));
            }
            Prize::Shield(_) => icon(scene, Icon::Shield, [0.25, 1.0, 0.8]),
            Prize::Cats(_) => icon(scene, Icon::Cat, GOOD),
            Prize::Fish(_) => scene.add_far(self.models.fish, Instance::new(at(p + bob) * turn * grow(size * 1.2)).glow(0.6)),
        }
    }

    fn objects(&self, scene: &mut Scene, world: &World) {
        let m = &self.models;
        for g in &world.gates {
            let gone = g.z < world.dist;
            for (i, op) in g.ops.iter().enumerate() {
                let color = match op {
                    Op::Weapon(_) | Op::Drone | Op::Rate | Op::Power | Op::Shield(_) => GOLD,
                    _ if op.good() => GOOD,
                    _ => BAD,
                };
                let x = if i == 0 { -2.3 } else { 2.3 };
                let p = Self::put(world, x, 0.0, g.z);
                let pulse = g.pulse[i];
                scene.add(m.gate, Instance::new(at(p) * Mat4::from_scale(vec3(1.0, 1.0 + pulse * 0.02, 1.0))).tint(color));
                if gone {
                    continue;
                }
                let panel = at(p + Vec3::Y * 1.75) * Mat4::from_scale(vec3(1.95, 1.52, 1.0));
                scene.add_glow(m.panel, Instance::new(panel).tint(color).flash(pulse * 0.12).material(HOLO));
                if p.z > -34.0 {
                    scene.light(p + vec3(0.0, 1.6, 1.0), 6.5, color, 0.85);
                }
                let e = p + vec3(0.0, 1.8, 0.15);
                match op {
                    Op::Weapon(w) => self.emblem(scene, Prize::Weapon(*w), e, 0.95),
                    Op::Drone => self.emblem(scene, Prize::Drone, e, 0.95),
                    Op::Shield(n) => self.emblem(scene, Prize::Shield(*n), e, 1.0),
                    Op::Rate => scene.add_far(m.icons[&Icon::Rate], Instance::new(at(e)).tint(GOLD)),
                    Op::Power => scene.add_far(m.icons[&Icon::Power], Instance::new(at(e)).tint(GOLD)),
                    _ => {}
                }
            }
        }
        for c in &world.crates {
            let color = color_of(c.prize);
            let p = Self::put(world, c.x, 0.0, c.z);
            let wobble = c.flash * (self.time * 70.0).sin() * 0.03;
            scene.add(m.crate_box, Instance::new(at(p) * lean(wobble)).tint(color).flash(c.flash * 0.5));
            self.emblem(scene, c.prize, p + Vec3::Y * 2.35, 0.72);
            scene.light(p + vec3(0.0, 2.3, 0.8), 5.0, color, 1.2);
        }
        for h in &world.hazards {
            let p = Self::put(world, h.x, 0.0, h.z);
            match h.kind {
                HazardKind::Vacuum => {
                    scene.add(m.vacuum, Instance::new(at(p) * spin(-h.angle * 0.3) * lean((h.angle * 2.0).sin() * 0.02)));
                    for s in [-1.0f32, 1.0] {
                        scene.add(m.brush, Instance::new(at(p + vec3(s * 0.62, 0.1, 0.55)) * spin(h.angle * 2.0)));
                    }
                    let zone = at(p + Vec3::Y * 0.03) * grow(1.12);
                    scene.add_glow(m.flat, Instance::new(zone).tint([1.0, 0.1, 0.06]).glow(1.3).material(RING));
                    scene.light(p + Vec3::Y, 4.5, [1.0, 0.15, 0.08], 1.4);
                }
                HazardKind::Roller => {
                    let ball = at(p + Vec3::Y * (sim::ROLLER + (h.angle * 1.7).sin().abs() * 0.12)) * tip(h.angle) * grow(sim::ROLLER);
                    scene.add(m.rollers[&world.area], Instance::new(ball));
                    // Warnpfeil auf der Bahn, die es nimmt
                    let track = at(p + vec3(0.0, 0.03, 4.0)) * Mat4::from_scale(vec3(0.9, 1.0, 4.0));
                    scene.add_glow(m.flat, Instance::new(track).tint([1.0, 0.14, 0.06]).glow(0.8).material(STREAK));
                    scene.light(p + vec3(0.0, 2.2, 1.0), 5.0, [1.0, 0.4, 0.2], 1.2);
                }
                HazardKind::Saw => {
                    scene.add(m.saw_post, Instance::new(at(p)));
                    scene.add(m.saw_arm, Instance::new(at(p) * spin(h.angle)));
                    let zone = at(p + Vec3::Y * 0.03) * grow(sim::SAW + 0.35);
                    scene.add_glow(m.flat, Instance::new(zone).tint([1.0, 0.1, 0.06]).glow(1.0).material(RING));
                    scene.light(p + Vec3::Y, 5.0, [1.0, 0.15, 0.08], 1.4);
                }
            }
        }
        for f in &world.fishes {
            let p = Self::put(world, f.x, 0.55 + (self.time * 3.0 + f.z).sin() * 0.08, f.z);
            scene.add(m.fish, Instance::new(at(p) * spin(self.time * 2.4 + f.z * 0.4) * grow(0.72)));
        }
        for z in &world.zones {
            let fill = 1.0 - z.left / z.total;
            let (scale, center, round) = match z.shape {
                Shape::Circle(r) => (vec3(r, 1.0, r), Self::put(world, z.x, 0.05, z.z), 1.0),
                Shape::Lane(r) => (vec3(r, 1.0, 14.0), vec3(z.x, 0.05, -8.0), 0.0),
            };
            let i = Instance::new(at(center) * Mat4::from_scale(scale)).tint([1.0, 0.16, 0.08]).alpha(0.75).dissolve(round).flash(fill).material(ZONE);
            scene.add_blend(0, m.flat, i);
            if let Shape::Circle(_) = z.shape {
                // Anfliegender Knochen
                let y = z.left * 13.0;
                let q = center + vec3(z.left * 1.5, y, -z.left * 6.0);
                scene.add(m.fishbone, Instance::new(at(q) * spin(self.time * 9.0) * tip(self.time * 7.0) * grow(1.5)).tint([1.0, 0.45, 0.15]));
                scene.light(q, 5.0, [1.0, 0.4, 0.1], 1.4);
            } else if !z.dash && z.left < 0.16 {
                scene.add_glow(m.quad, Instance::new(at(vec3(z.x, 3.0, 0.0)) * Mat4::from_scale(vec3(1.7, 6.0, 1.0))).tint([1.0, 0.2, 0.1]).glow(3.0).material(STREAK));
            }
        }
    }

    fn shots(&self, scene: &mut Scene, world: &World) {
        let (right, up) = self.camera.axes();
        let face = Mat3::from_cols(right, up, right.cross(up));
        // Viele Geschosse leuchten einzeln schwächer, sonst wird das Bild weiß.
        let dim = 1.0 / (1.0 + world.shots.len() as f32 / 260.0);
        for s in &world.shots {
            let y = if s.drone { 0.7 + s.left.max(0.0) * 2.0 } else { 0.52 };
            let p = Self::put(world, s.x, y, s.z);
            let color = if s.drone { [0.3, 0.7, 1.0] } else { s.weapon.color() };
            let yaw = spin(-s.vx.atan2(s.vz));
            let halo = |scene: &mut Scene, size: f32, power: f32| {
                scene.add_glow(self.models.quad, Instance::new(at(p) * Mat4::from_mat3(face) * grow(size)).tint(color).glow(power * dim).material(GLOW));
            };
            let lit = |m: Mat4, power: f32| Instance::new(m).tint(color).glow(power * (0.4 + 0.6 * dim)).material(LAMP);
            if s.drone {
                scene.add_far(self.models.bolt, lit(at(p) * yaw * grow(0.6), 6.0));
                continue;
            }
            match s.weapon {
                Weapon::Yarn => {
                    let roll = tip(-self.time * 16.0 + s.x * 4.0);
                    scene.add(self.models.yarn, Instance::new(at(p) * roll).tint(color).glow(0.9));
                    halo(scene, 0.42, 1.0);
                }
                Weapon::Bones => {
                    scene.add_far(self.models.fishbone, Instance::new(at(p) * yaw * lean(self.time * 9.0 + s.x) * grow(0.42)).tint(color));
                    halo(scene, 0.3, 0.8);
                }
                Weapon::Laser => scene.add_far(self.models.bolt, lit(at(p) * yaw * Mat4::from_scale(vec3(0.75, 0.75, 1.7)), 9.0)),
                Weapon::Rocket => {
                    scene.add(self.models.rocket, Instance::new(at(p) * yaw * lean(self.time * 6.0)).glow(0.4));
                    halo(scene, 0.5, 1.6);
                }
                Weapon::Storm => {
                    let shiver = (self.time * 60.0 + s.x * 9.0).sin() * 0.3;
                    scene.add_far(self.models.bolt, lit(at(p) * yaw * spin(shiver), 7.0));
                    halo(scene, 0.45, 1.6);
                }
            }
        }
    }

    fn tumbles(&self, scene: &mut Scene, world: &World) {
        for t in &self.fx.tumbles {
            let k = t.age / t.life;
            let gone = smooth(0.25, 1.0, k);
            let turn = Mat4::from_euler(macroquad::math::EulerRot::XYZ, t.spin.x * t.age, t.spin.y * t.age, t.spin.z * t.age);
            let base = at(Self::put(world, t.pos.x, t.pos.y + 0.3, t.pos.z)) * turn * at(Vec3::NEG_Y * 0.4);
            match t.figure {
                Figure::Dog(breed, size) => {
                    let rig = &self.models.dogs[&breed];
                    self.dog(scene, rig, base * spin(PI) * grow(rig.scale * size), t.age * 14.0, 0.8, 0.5, (0.25 - k).max(0.0), gone.max(0.02), self.models.hats.get(&world.area).copied());
                }
                Figure::Cat(coat) => {
                    let pose = CatPose { stride: 0.8, phase: t.age * 16.0, kick: 0.0, cheer: 0.0, gun: None, dissolve: gone.max(0.02), glow: 0.5 };
                    self.cat(scene, base * grow(0.335), coat, &pose);
                }
            }
        }
    }

    pub fn screen(&self, p: Vec3, dist: f32, size: Vec2) -> Option<Vec2> {
        project(&self.camera, self.env.bend, vec3(p.x, p.y, dist - p.z), size)
    }
}

const _: () = assert!(MAX_VISIBLE < 200);

/// Umrechnung einer Leuchtfarbe für die Anzeige.
pub fn paint(c: [f32; 3]) -> macroquad::color::Color {
    let c = c.map(|v| v.max(0.0).min(1.0));
    macroquad::color::Color::new(c[0] * 0.8 + 0.2, c[1] * 0.8 + 0.2, c[2] * 0.8 + 0.2, 1.0)
}

