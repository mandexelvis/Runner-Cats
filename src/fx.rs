//! Funken, Rauch, Trümmer und davonfliegende Figuren.

use crate::gfx::*;
use crate::models::Models;
use crate::track::Breed;
use crate::util::Rng;
use macroquad::math::{Mat3, Mat4, Quat, Vec3, vec3};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Glow,
    /// Langgezogen in Flugrichtung.
    Spark,
    Smoke,
    /// Flacher Ring am Boden.
    Ring,
    Shard,
}

#[derive(Clone, Copy)]
pub struct Particle {
    pub kind: Kind,
    /// `z` in Laufrichtung wie im Spielablauf.
    pub pos: Vec3,
    pub vel: Vec3,
    pub age: f32,
    pub life: f32,
    pub from: f32,
    pub to: f32,
    pub color: [f32; 3],
    pub power: f32,
    pub fall: f32,
    pub drag: f32,
    seed: f32,
}

impl Particle {
    pub fn new(kind: Kind, pos: Vec3, color: [f32; 3]) -> Particle {
        Particle { kind, pos, vel: Vec3::ZERO, age: 0.0, life: 0.4, from: 0.3, to: 0.0, color, power: 2.0, fall: 0.0, drag: 0.0, seed: 0.0 }
    }

    pub fn vel(mut self, v: Vec3) -> Particle {
        self.vel = v;
        self
    }

    pub fn life(mut self, life: f32) -> Particle {
        self.life = life;
        self
    }

    pub fn size(mut self, from: f32, to: f32) -> Particle {
        (self.from, self.to) = (from, to);
        self
    }

    pub fn power(mut self, power: f32) -> Particle {
        self.power = power;
        self
    }

    pub fn fall(mut self, fall: f32, drag: f32) -> Particle {
        (self.fall, self.drag) = (fall, drag);
        self
    }
}

#[derive(Clone, Copy)]
pub enum Figure {
    Dog(Breed, f32),
    Cat(usize),
}

/// Besiegte Figur, die durch die Luft wirbelt und zu Funken zerfällt.
pub struct Tumble {
    pub figure: Figure,
    pub pos: Vec3,
    pub vel: Vec3,
    pub spin: Vec3,
    pub age: f32,
    pub life: f32,
}

pub struct Bolt {
    pub from: Vec3,
    pub to: Vec3,
    pub age: f32,
}

pub struct Burst {
    pub pos: Vec3,
    pub color: [f32; 3],
    pub radius: f32,
    pub power: f32,
    pub age: f32,
    pub life: f32,
}

#[derive(Default)]
pub struct Fx {
    pub particles: Vec<Particle>,
    pub tumbles: Vec<Tumble>,
    pub bolts: Vec<Bolt>,
    pub bursts: Vec<Burst>,
}

const MOST: usize = 2600;

impl Fx {
    pub fn add(&mut self, rng: &mut Rng, mut p: Particle) {
        if self.particles.len() < MOST {
            p.seed = rng.next();
            self.particles.push(p);
        }
    }

    pub fn light(&mut self, pos: Vec3, color: [f32; 3], radius: f32, power: f32, life: f32) {
        if self.bursts.len() < 40 {
            self.bursts.push(Burst { pos, color, radius, power, age: 0.0, life });
        }
    }

    pub fn sparks(&mut self, rng: &mut Rng, pos: Vec3, color: [f32; 3], n: usize, speed: f32) {
        for _ in 0..n {
            let d = vec3(rng.range(-1.0, 1.0), rng.range(-0.1, 1.2), rng.range(-1.0, 1.0)) * speed * rng.range(0.4, 1.0);
            let life = rng.range(0.2, 0.55);
            self.add(rng, Particle::new(Kind::Spark, pos, color).vel(d).life(life).size(0.05, 0.01).power(6.0).fall(14.0, 1.5));
        }
    }

    pub fn explode(&mut self, rng: &mut Rng, pos: Vec3, radius: f32, color: [f32; 3]) {
        self.light(pos + Vec3::Y * 0.8, color, radius * 5.0, 5.0, 0.35);
        self.add(rng, Particle::new(Kind::Glow, pos + Vec3::Y * 0.4, [1.0, 0.9, 0.7]).life(0.16).size(radius * 1.2, radius * 2.2).power(5.0));
        self.add(rng, Particle::new(Kind::Ring, pos + Vec3::Y * 0.06, color).life(0.4).size(radius * 0.3, radius * 2.0).power(3.0));
        for _ in 0..(5.0 * radius) as usize + 2 {
            let d = vec3(rng.range(-1.0, 1.0), rng.range(0.2, 1.5), rng.range(-1.0, 1.0)) * radius * 1.7;
            let life = rng.range(0.25, 0.5);
            self.add(rng, Particle::new(Kind::Glow, pos + d * 0.15 + Vec3::Y * 0.3, color).vel(d).life(life).size(radius * 0.55, radius * 0.2).power(2.6).fall(-1.0, 3.0));
            let life = rng.range(0.6, 1.3);
            self.add(rng, Particle::new(Kind::Smoke, pos + d * 0.2 + Vec3::Y * 0.3, [0.24, 0.21, 0.22]).vel(d * 0.6).life(life).size(radius * 0.4, radius * 1.1).power(0.0).fall(-1.2, 2.0));
        }
        self.sparks(rng, pos + Vec3::Y * 0.3, [1.0, 0.6, 0.2], (8.0 * radius) as usize, 7.0);
    }

    pub fn shards(&mut self, rng: &mut Rng, pos: Vec3, color: [f32; 3], n: usize) {
        for _ in 0..n {
            let d = vec3(rng.range(-3.5, 3.5), rng.range(2.0, 7.0), rng.range(-2.0, 6.0));
            let (life, size) = (rng.range(0.7, 1.3), rng.range(0.5, 1.4));
            self.add(rng, Particle::new(Kind::Shard, pos, color).vel(d).life(life).size(size, size * 0.5).power(0.0).fall(17.0, 0.3));
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.particles.retain_mut(|p| {
            p.age += dt;
            p.vel.y -= p.fall * dt;
            p.vel *= (-p.drag * dt).exp();
            p.pos += p.vel * dt;
            if p.pos.y < 0.03 && p.vel.y < 0.0 && p.kind != Kind::Ring {
                p.pos.y = 0.03;
                p.vel = vec3(p.vel.x * 0.6, -p.vel.y * 0.35, p.vel.z * 0.6);
            }
            p.age < p.life
        });
        self.tumbles.retain_mut(|t| {
            t.age += dt;
            t.vel.y -= 16.0 * dt;
            t.pos += t.vel * dt;
            if t.pos.y < 0.15 && t.vel.y < 0.0 {
                t.pos.y = 0.15;
                t.vel = vec3(t.vel.x * 0.5, -t.vel.y * 0.3, t.vel.z * 0.5);
                t.spin *= 0.5;
            }
            t.age < t.life
        });
        self.bolts.retain_mut(|b| {
            b.age += dt;
            b.age < 0.13
        });
        self.bursts.retain_mut(|b| {
            b.age += dt;
            b.age < b.life
        });
    }

    pub fn draw(&self, scene: &mut Scene, models: &Models, camera: &Camera, dist: f32, time: f32) {
        let (right, up) = camera.axes();
        let forward = right.cross(up);
        let place = |p: Vec3| vec3(p.x, p.y, dist - p.z);
        for p in &self.particles {
            let t = p.age / p.life;
            let size = p.from + (p.to - p.from) * (1.0 - (1.0 - t) * (1.0 - t));
            let pos = place(p.pos);
            let fade = 1.0 - t;
            let facing = |w: f32, h: f32| Mat4::from_translation(pos) * Mat4::from_mat3(Mat3::from_cols(right * w, up * h, forward));
            match p.kind {
                Kind::Glow => scene.add_glow(models.quad, Instance::new(facing(size, size)).tint(p.color).glow(p.power * fade).material(GLOW)),
                Kind::Spark => {
                    let v = vec3(p.vel.x, p.vel.y, -p.vel.z);
                    let along = v.normalize_or_zero();
                    let side = along.cross((pos - camera.eye).normalize_or_zero()).normalize_or_zero();
                    let m = Mat4::from_translation(pos) * Mat4::from_mat3(Mat3::from_cols(side * size, along * (0.06 + v.length() * 0.028), forward));
                    scene.add_glow(models.quad, Instance::new(m).tint(p.color).glow(p.power * fade).material(STREAK));
                }
                Kind::Smoke => {
                    let alpha = (t * 6.0).min(1.0) * fade * 0.55;
                    scene.add_blend(2, models.quad, Instance::new(facing(size, size)).tint(p.color).alpha(alpha).glow(p.power).flash(p.seed).material(SMOKE));
                }
                Kind::Ring => {
                    let m = Mat4::from_translation(pos) * Mat4::from_scale(vec3(size, 1.0, size));
                    scene.add_glow(models.flat, Instance::new(m).tint(p.color).glow(p.power * fade).material(RING));
                }
                Kind::Shard => {
                    let turn = Quat::from_euler(macroquad::math::EulerRot::XYZ, p.seed * 9.0 + time * 7.0, p.seed * 23.0, time * 5.0 + p.seed);
                    let m = Mat4::from_scale_rotation_translation(Vec3::splat(size * fade.min(0.3) / 0.3), turn, pos);
                    scene.add(models.shard, Instance::new(m).tint(p.color));
                }
            }
        }
        for b in &self.bolts {
            // Gezackter Blitz
            let (from, to) = (place(b.from), place(b.to));
            let mut last = from;
            for i in 1..=5 {
                let t = i as f32 / 5.0;
                let jag = if i < 5 { vec3((t * 91.0 + time * 130.0).sin(), (t * 57.0 + time * 170.0).cos(), (t * 33.0 + time * 90.0).sin()) * 0.22 } else { Vec3::ZERO };
                let next = from.lerp(to, t) + jag;
                let along = (next - last) * 0.5;
                let side = along.cross((last - camera.eye).normalize_or_zero()).normalize_or_zero() * 0.1;
                let m = Mat4::from_translation((next + last) * 0.5) * Mat4::from_mat3(Mat3::from_cols(side, along, forward));
                scene.add_glow(models.quad, Instance::new(m).tint([0.45, 0.7, 1.0]).glow(9.0 * (1.0 - b.age / 0.13)).material(STREAK));
                last = next;
            }
        }
        for b in &self.bursts {
            let fade = 1.0 - b.age / b.life;
            scene.light(place(b.pos), b.radius, b.color, b.power * fade);
        }
    }
}
