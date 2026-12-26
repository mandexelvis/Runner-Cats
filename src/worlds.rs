//! Kulissen der Welten jenseits der Stadt: von der Höhle bis zum Friedhof.
//! Jeder Block ist 24 m lang und beschreibt die rechte Seite; Hohes steht mit Abstand zur Kamera.

use crate::gfx::Renderer;
use crate::mesh::*;
use crate::models::around;
use crate::scenery::{Block, Lamp, sign_mesh};
use crate::track::Area;
use crate::util::Rng;
use macroquad::math::{Mat4, Vec3, vec3};
use std::f32::consts::{PI, TAU};

fn glow(pos: Vec3, color: [f32; 3], radius: f32) -> Lamp {
    Lamp { pos, color, radius }
}

/// Kantiger Zapfen, für Felsen, Tropfsteine und Kristalle.
fn spike(b: &mut Builder, foot: Vec3, tip: Vec3, radius: f32, sides: u32, low: Color4, high: Color4) {
    b.tube_with(foot, tip, radius, radius * 0.04, sides, low, high);
}

fn boulder(b: &mut Builder, at: Vec3, size: f32, color: Color4, rng: &mut Rng) {
    let radii = vec3(size * rng.range(0.8, 1.3), size * rng.range(0.6, 1.0), size * rng.range(0.8, 1.3));
    let (p, q) = (rng.range(0.0, 6.0), rng.range(2.0, 4.0));
    b.ball_with(at, radii, 7, |u| shade(color, 0.75 + 0.25 * u.y + 0.2 * (u.x * q * 2.0 + p).sin() * (u.z * q + p).cos()));
}

fn crystals(b: &mut Builder, at: Vec3, size: f32, color: u32, rng: &mut Rng) {
    for i in 0..5 {
        let a = i as f32 * 1.4 + rng.range(0.0, 0.8);
        let out = vec3(a.cos(), 0.0, a.sin()) * if i == 0 { 0.05 } else { rng.range(0.35, 0.7) };
        let tall = size * if i == 0 { 1.5 } else { rng.range(0.6, 1.1) };
        let tip = at + (out + Vec3::Y).normalize() * tall;
        let middle = at + (tip - at) * 0.72 + out * size * 0.1;
        let foot = at + out * size * 0.3;
        b.tube_with(foot, middle, size * 0.13, size * 0.17, 6, lamp(color, 0.2), lamp(color, 1.0));
        spike(b, middle, tip + out * size * 0.1, size * 0.17, 6, lamp(color, 1.0), lamp(color, 2.2));
    }
}

fn cave(rng: &mut Rng, k: usize) -> (Builder, Vec<Lamp>) {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    let stone = hex(0x4a4452);
    for i in 0..9 {
        // Felswand, oben überhängend
        let z = -12.0 + i as f32 * 2.8;
        boulder(&mut b, vec3(11.5 + rng.range(-0.8, 0.8), 1.5, z), 3.4, stone, rng);
        boulder(&mut b, vec3(12.5 + rng.range(-0.8, 0.8), 6.5, z + 1.0), 3.9, shade(stone, 0.8), rng);
        boulder(&mut b, vec3(12.0 + rng.range(-1.0, 1.0), 12.0, z), 4.4, shade(stone, 0.62), rng);
    }
    for _ in 0..6 {
        let at = vec3(rng.range(5.9, 8.4), -0.1, rng.range(-11.0, 11.0));
        let tall = rng.range(0.9, 3.6);
        spike(&mut b, at, at + Vec3::Y * tall, tall * 0.24, 8, stone, hex(0x8c8294));
    }
    for _ in 0..7 {
        let at = vec3(rng.range(8.0, 11.0), 14.5, rng.range(-11.0, 11.0));
        spike(&mut b, at, at - Vec3::Y * rng.range(2.5, 6.0), 0.75, 8, shade(stone, 0.7), hex(0x9a90a4));
    }
    let hues = [(0x30d8ff, [0.12, 0.75, 1.0]), (0xb050ff, [0.6, 0.2, 1.0]), (0x40ffa0, [0.15, 1.0, 0.5])];
    for (i, z) in [-7.5f32, 0.5, 8.0].into_iter().enumerate() {
        let (color, light) = hues[(k + i) % 3];
        let at = vec3(6.5 + rng.range(-0.4, 0.8), -0.1, z);
        crystals(&mut b, at, rng.range(1.1, 1.8), color, rng);
        lamps.push(glow(at + vec3(-0.6, 1.6, 0.0), light, 8.5));
    }
    if k % 2 == 0 {
        // Stützwerk und Lore eines alten Stollens
        let wood = hex(0x5a3c22);
        for z in [-3.6f32, 3.6] {
            b.cuboid(vec3(6.0, 0.0, z - 0.2), vec3(6.4, 5.2, z + 0.2), wood);
            b.cuboid(vec3(8.6, 0.0, z - 0.2), vec3(9.0, 5.2, z + 0.2), wood);
            b.cuboid(vec3(5.6, 5.2, z - 0.24), vec3(9.4, 5.65, z + 0.24), shade(wood, 1.2));
        }
        b.cuboid(vec3(7.0, 0.5, -1.4), vec3(8.6, 1.6, 1.0), hex(0x5a4438));
        for i in 0..6 {
            b.ball(vec3(7.3 + (i % 3) as f32 * 0.45, 1.65, -1.0 + (i / 3) as f32), Vec3::splat(0.36), lamp(0xffc030, 0.25));
        }
        for z in [-1.0f32, 0.6] {
            b.tube(vec3(6.9, 0.35, z), vec3(8.7, 0.35, z), 0.34, 0.34, hex(0x24262c));
        }
    }
    (b, lamps)
}

fn puff(b: &mut Builder, at: Vec3, size: f32, color: u32, rng: &mut Rng) {
    for i in 0..7 {
        let a = i as f32 * 0.9;
        let d = if i == 0 { Vec3::ZERO } else { vec3(a.cos() * 1.0, rng.range(-0.15, 0.2), a.sin() * 0.8) * size };
        let s = size * if i == 0 { 1.0 } else { rng.range(0.5, 0.8) };
        b.ball_with(at + d, vec3(s, s * 0.72, s), 9, |u| mix(shade(hex(color), 0.66), hex(0xffffff), u.y * 0.5 + 0.5));
    }
}

fn clouds(rng: &mut Rng, k: usize) -> (Builder, Vec<Lamp>) {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    for i in 0..6 {
        let at = vec3(7.6 + rng.range(-0.3, 1.0), -0.3, -10.0 + i as f32 * 4.0);
        puff(&mut b, at, rng.range(1.1, 1.7), 0xd8c4e8, rng);
    }
    for _ in 0..4 {
        let at = vec3(rng.range(13.0, 27.0), rng.range(-1.0, 8.0), rng.range(-10.0, 10.0));
        puff(&mut b, at, rng.range(2.4, 4.0), 0xe8c8d8, rng);
    }
    let marble = hex(0xe8e2f0);
    let gold = lamp(0xffc850, 0.35);
    for z in [-8.0f32, 4.0] {
        // Säulen mit goldenen Ringen und Leuchtkugel
        b.tube_with(vec3(6.0, -0.2, z), vec3(6.0, 0.4, z), 0.55, 0.5, 14, marble, marble);
        b.tube_with(vec3(6.0, 0.4, z), vec3(6.0, 4.4, z), 0.32, 0.27, 14, marble, marble);
        b.tube_with(vec3(6.0, 4.4, z), vec3(6.0, 4.75, z), 0.3, 0.5, 14, gold, gold);
        b.ball(vec3(6.0, 5.1, z), Vec3::splat(0.32), lamp(0xffe8a0, 1.6));
        lamps.push(glow(vec3(5.5, 4.4, z), [1.0, 0.75, 0.35], 7.0));
    }
    match k {
        0 | 3 => {
            // Wolkenschloss
            let at = vec3(18.0, 1.5, 0.0);
            puff(&mut b, at - Vec3::Y, 4.4, 0xe0c8e8, rng);
            for (x, z, h) in [(-2.4f32, -2.0f32, 9.0f32), (2.2, -1.6, 12.0), (0.0, 2.4, 7.5)] {
                let p = at + vec3(x, 0.0, z);
                b.tube_with(p, p + Vec3::Y * h, 1.4, 1.25, 14, marble, marble);
                b.tube_with(p + Vec3::Y * h, p + Vec3::Y * (h + 3.6), 1.8, 0.0, 14, hex(0x7a5ad0), hex(0xc0a0ff));
                b.ball(p + Vec3::Y * (h + 3.7), Vec3::splat(0.22), gold);
                b.cuboid(p + vec3(-0.35, h - 2.0, 1.2), p + vec3(0.35, h - 0.8, 1.42), lamp(0xffd070, 0.7));
            }
        }
        1 | 4 => {
            // Heißluftballon mit Katzenohren
            let at = vec3(13.5, 9.5, rng.range(-3.0, 3.0));
            b.ball_with(at, vec3(2.6, 3.0, 2.6), 18, |u| {
                let stripe = ((u.z.atan2(u.x) / TAU * 10.0).floor() as i32).rem_euclid(2) == 0;
                hex(if stripe { 0xe85070 } else { 0xfff0d8 })
            });
            for s in [-1.0f32, 1.0] {
                b.tube_with(at + vec3(s * 1.3, 2.2, 0.0), at + vec3(s * 1.9, 3.9, 0.0), 0.75, 0.05, 10, hex(0xe85070), hex(0xe85070));
                b.tube(at + vec3(s * 0.7, -2.7, 0.0), at + vec3(s * 0.5, -4.2, 0.0), 0.03, 0.03, hex(0x7a5a3a));
            }
            b.block(at + vec3(0.0, -4.6, 0.0), vec3(1.3, 0.9, 1.3), 0.1, hex(0x9a6a38));
            b.ball(at + vec3(0.0, -3.4, 0.0), Vec3::splat(0.25), lamp(0xffa030, 3.0));
        }
        _ => {
            // Schwebende Insel
            let at = vec3(14.5, 5.0, 1.0);
            b.tube_with(at, at - Vec3::Y * 4.0, 3.2, 0.3, 9, hex(0x7a5a48), hex(0x4a3a3a));
            b.tube_with(at, at + Vec3::Y * 0.5, 3.3, 3.0, 12, hex(0x58a048), hex(0x70c058));
            tree(&mut b, at + vec3(0.4, 0.4, 0.0), 3.4, 0xf090b8);
        }
    }
    (b, lamps)
}

fn tree(b: &mut Builder, at: Vec3, tall: f32, leaves: u32) {
    let bark = hex(0x5c3f28);
    b.tube_with(at, at + Vec3::Y * tall * 0.6, tall * 0.07, tall * 0.045, 8, bark, bark);
    for (x, y, z, s) in [(0.0f32, 0.82f32, 0.0f32, 0.32f32), (0.24, 0.68, 0.08, 0.24), (-0.22, 0.7, -0.08, 0.25), (0.04, 0.66, 0.24, 0.23), (-0.02, 0.72, -0.24, 0.22)] {
        b.ball_with(at + vec3(x, y, z) * tall, vec3(s, s * 0.85, s) * tall, 9, |u| shade(hex(leaves), 0.8 + 0.25 * u.y));
    }
}

fn sea(rng: &mut Rng, k: usize) -> (Builder, Vec<Lamp>) {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    let rock = hex(0x3a5058);
    for i in 0..5 {
        let at = vec3(rng.range(10.0, 14.0), 0.0, -10.0 + i as f32 * 5.0);
        boulder(&mut b, at, rng.range(1.8, 3.6), rock, rng);
    }
    let corals = [0xff5a70, 0xff9a40, 0xe060d0, 0xffd050, 0x50e0c0];
    for i in 0..7 {
        // Korallenäste
        let at = vec3(rng.range(5.8, 9.0), 0.0, -11.0 + i as f32 * 3.4);
        let c = corals[rng.below(5)];
        for j in 0..6 {
            let a = j as f32 * 1.05 + rng.range(0.0, 0.5);
            let mid = at + vec3(a.cos() * 0.3, rng.range(0.4, 0.8), a.sin() * 0.3);
            let end = mid + vec3(a.cos() * 0.35, rng.range(0.4, 1.0), a.sin() * 0.35);
            b.tube_with(at, mid, 0.13, 0.1, 6, hex(c), hex(c));
            b.tube_with(mid, end, 0.1, 0.06, 6, hex(c), lamp(c, 0.35));
            b.ball_with(end, Vec3::splat(0.09), 5, |_| lamp(c, 0.8));
        }
    }
    for _ in 0..7 {
        // Seetang
        let mut p = vec3(rng.range(6.2, 12.0), 0.0, rng.range(-11.0, 11.0));
        let lean = rng.range(0.0, 6.0);
        for j in 0..9 {
            let q = p + vec3((lean + j as f32 * 0.9).sin() * 0.28, 0.75, (lean + j as f32 * 0.7).cos() * 0.18);
            let c = mix(hex(0x14483a), hex(0x4aa860), j as f32 / 9.0);
            b.tube_with(p, q, 0.15 - j as f32 * 0.013, 0.14 - j as f32 * 0.013, 5, c, c);
            p = q;
        }
    }
    for i in 0..3 {
        // Leuchtquallen
        let at = vec3(rng.range(6.6, 11.0), rng.range(3.4, 7.0), -8.0 + i as f32 * 8.0);
        let c = [0x60d0ff, 0xff80d0, 0xa080ff][(i + k) % 3];
        b.ball_with(at, vec3(0.62, 0.44, 0.62), 10, |u| lamp(c, 0.25 + 0.6 * u.y.max(0.0)));
        for (_, d) in around(6) {
            let p = at + vec3(d.x * 0.35, -0.2, d.y * 0.35);
            b.tube_with(p, p + vec3(d.x * 0.2, -1.5, d.y * 0.2), 0.045, 0.01, 4, lamp(c, 0.5), lamp(c, 0.1));
        }
        let c = hex(c);
        lamps.push(glow(at, [c[0] * c[0], c[1] * c[1], c[2]], 8.0));
    }
    match k {
        0 | 3 => {
            // Wrack
            let wood = hex(0x4a3828);
            b.with(Mat4::from_translation(vec3(16.0, 1.6, 0.0)) * Mat4::from_rotation_z(-0.35) * Mat4::from_rotation_x(0.12));
            b.ball_with(Vec3::ZERO, vec3(2.8, 3.0, 8.5), 14, |u| if u.y > 0.25 { hex(0x100c0a) } else { shade(wood, 0.8 + 0.3 * (u.y * 24.0).sin()) });
            for z in [-3.0f32, 2.6] {
                b.tube(vec3(0.0, 0.0, z), vec3(0.0, 10.0, z), 0.24, 0.16, wood);
                b.tube(vec3(-2.6, 7.0, z), vec3(2.6, 7.0, z), 0.13, 0.13, wood);
            }
            b.reset();
        }
        1 => {
            // Versunkene Säulen
            for i in 0..4 {
                let (z, h) = (-8.0 + i as f32 * 5.0, rng.range(2.4, 8.0));
                b.tube_with(vec3(10.5, 0.0, z), vec3(10.5, h, z), 0.75, 0.65, 12, hex(0x6a8a88), hex(0x8ab0a8));
                b.cuboid(vec3(9.5, h, z - 1.0), vec3(11.5, h + 0.5, z + 1.0), hex(0x7a9a94));
            }
        }
        _ => {
            // Schatztruhe
            b.block(vec3(7.0, 0.5, 2.0), vec3(1.1, 0.9, 1.7), 0.08, hex(0x6a4020));
            b.block(vec3(7.0, 1.0, 2.0), vec3(0.9, 0.24, 1.5), 0.1, lamp(0xffc030, 0.9));
            lamps.push(glow(vec3(6.4, 1.6, 2.0), [1.0, 0.65, 0.15], 6.0));
        }
    }
    (b, lamps)
}

fn station(rng: &mut Rng, k: usize) -> (Builder, Vec<Lamp>) {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    let (hull, dark) = (hex(0x8a94a6), hex(0x2a303c));
    for i in 0..4 {
        // Wandelemente mit Fenstern ins All dazwischen
        let z = -12.0 + i as f32 * 6.0;
        b.cuboid(vec3(7.4, -0.4, z), vec3(8.6, 1.9, z + 5.9), dark);
        b.cuboid(vec3(7.3, 1.9, z), vec3(8.7, 2.15, z + 6.0), hull);
        b.cuboid(vec3(7.34, 1.2, z + 0.6), vec3(7.4, 1.3, z + 5.3), lamp(0x30c8ff, 2.2));
        b.block(vec3(8.0, 4.2, z), vec3(1.1, 9.0, 0.7), 0.12, hull);
        b.block(vec3(7.42, 4.2, z), vec3(0.06, 6.0, 0.14), 0.02, lamp(0xffffff, 1.8));
        for j in 0..5 {
            let c = [0x40ff80, 0xffb030, 0xff4040][rng.below(3)];
            b.cuboid(vec3(7.33, 0.4, z + 1.0 + j as f32 * 0.7), vec3(7.4, 0.65, z + 1.3 + j as f32 * 0.7), lamp(c, 1.4));
        }
        if i % 2 == 0 {
            lamps.push(glow(vec3(6.8, 3.0, z), [0.55, 0.8, 1.0], 9.0));
        }
    }
    match k {
        0 | 3 => {
            // Sonnensegel
            let at = vec3(17.0, 8.0, 0.0);
            b.tube(at - Vec3::Z * 11.0, at + Vec3::Z * 11.0, 0.35, 0.35, hull);
            for i in 0..5 {
                let z = -9.0 + i as f32 * 4.4;
                for s in [-1.0f32, 1.0] {
                    b.cuboid(at + vec3(-0.08, s * 3.0 - 2.2, z - 1.9), at + vec3(0.08, s * 3.0 + 2.2, z + 1.9), hex(0x1c3a80));
                    for j in 0..4 {
                        let y = s * 3.0 - 1.7 + j as f32 * 1.1;
                        b.cuboid(at + vec3(-0.12, y, z - 1.9), at + vec3(0.12, y + 0.06, z + 1.9), hex(0x6a90d0));
                    }
                }
            }
        }
        1 => {
            // Angedocktes Raumschiff in Fischform
            let at = vec3(16.0, 6.0, 0.0);
            b.ball_with(at, vec3(2.0, 2.4, 6.5), 16, |u| shade(hull, 0.8 + 0.25 * u.y));
            for s in [-1.0f32, 1.0] {
                b.tube_with(at + Vec3::Z * 5.6, at + vec3(0.0, s * 3.2, 9.0), 1.0, 0.3, 8, hull, hex(0xd04040));
            }
            b.ball(at + vec3(-1.3, 0.9, -3.6), vec3(0.8, 0.8, 1.2), lamp(0x60e0ff, 0.9));
            b.tube_with(at + Vec3::Z * 6.0, at + Vec3::Z * 7.0, 0.8, 1.0, 12, dark, lamp(0xff8020, 2.6));
        }
        2 => {
            // Antennenschüssel
            let at = vec3(13.5, 0.0, 2.0);
            b.tube(at, at + Vec3::Y * 8.0, 0.5, 0.3, dark);
            b.tube_with(at + Vec3::Y * 8.0, at + vec3(-1.6, 9.6, 1.6), 0.3, 3.0, 20, hull, hull);
            b.ball(at + vec3(-2.4, 10.4, 2.4), Vec3::splat(0.25), lamp(0xff3020, 3.5));
        }
        _ => {
            // Tanks und Leitungen
            for z in [-6.0f32, -2.0, 6.0] {
                b.tube(vec3(12.0, 0.0, z), vec3(12.0, 6.0, z), 1.6, 1.6, hull);
                b.ball(vec3(12.0, 6.0, z), vec3(1.6, 0.9, 1.6), hull);
                b.tube_with(vec3(12.0, 3.0, z), vec3(12.0, 3.3, z), 1.65, 1.65, 18, lamp(0xffa030, 1.2), lamp(0xffa030, 1.2));
            }
        }
    }
    (b, lamps)
}

fn lava(rng: &mut Rng, k: usize) -> (Builder, Vec<Lamp>) {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    let basalt = hex(0x3a2c2c);
    for i in 0..11 {
        // Basaltsäulen in Stufen
        let at = vec3(rng.range(9.0, 11.5), -0.5, -11.5 + i as f32 * 2.2);
        let h = rng.range(1.5, 7.0);
        b.tube_with(at, at + Vec3::Y * h, 1.0, 1.0, 6, shade(basalt, 0.6), basalt);
        let at = at + vec3(2.6, 0.0, 0.9);
        b.tube_with(at, at + Vec3::Y * (h + rng.range(2.0, 6.0)), 1.4, 1.4, 6, shade(basalt, 0.5), shade(basalt, 0.8));
    }
    for z in [-8.0f32, 1.0, 8.5] {
        let at = vec3(6.8 + rng.range(-0.3, 0.6), -0.2, z);
        for _ in 0..4 {
            let lean = vec3(rng.range(-0.5, 0.5), rng.range(1.0, 2.6), rng.range(-0.5, 0.5));
            spike(&mut b, at + lean * vec3(0.8, 0.0, 0.8), at + lean * vec3(1.6, 1.0, 1.6), 0.42, 5, lamp(0xff4a08, 1.0), hex(0x1a1212));
        }
        lamps.push(glow(at + vec3(-0.5, 1.0, 0.0), [1.0, 0.3, 0.05], 8.0));
    }
    if k % 2 == 0 {
        // Lavafall aus einer Felsspalte
        let at = vec3(15.0, 0.0, rng.range(-4.0, 4.0));
        boulder(&mut b, at + vec3(3.0, 5.0, 0.0), 6.5, basalt, rng);
        for i in 0..5 {
            let z = -1.2 + i as f32 * 0.6;
            b.tube_with(at + vec3(-1.6, 9.0, z), at + vec3(-3.4, -0.3, z * 1.5), 0.3, 0.55, 6, lamp(0xffa020, 1.8), lamp(0xff3a04, 1.4));
        }
        lamps.push(glow(at + vec3(-4.0, 2.0, 0.0), [1.0, 0.38, 0.06], 12.0));
    } else {
        // Rippen eines Urviehs
        for i in 0..5 {
            let z = -6.0 + i as f32 * 2.4;
            let p = |t: f32| vec3(15.0 - (t * PI).sin() * 3.6, t * 7.0, z);
            for j in 0..6 {
                let t = j as f32 / 6.0;
                b.tube_with(p(t), p(t + 1.0 / 6.0), 0.34 - t * 0.22, 0.31 - t * 0.22, 7, hex(0xb0a090), hex(0xc8b8a4));
            }
        }
    }
    (b, lamps)
}

fn meadow(rng: &mut Rng, k: usize) -> (Builder, Vec<Lamp>) {
    let mut b = Builder::new();
    let greens = [0x4f9a3c, 0x62ac44, 0x3f8a40];
    for _ in 0..3 {
        // Sanfte Hügel
        let at = vec3(rng.range(20.0, 30.0), -2.5, rng.range(-10.0, 10.0));
        b.ball_with(at, vec3(9.0, rng.range(5.0, 8.0), 10.0), 14, |u| shade(hex(greens[0]), 0.75 + 0.35 * u.y));
    }
    for i in 0..3 {
        let at = vec3(rng.range(9.5, 15.0), 0.0, -9.0 + i as f32 * 8.0);
        tree(&mut b, at, rng.range(4.5, 7.5), greens[rng.below(3)]);
    }
    for _ in 0..46 {
        // Blumen und Grasbüschel
        let at = vec3(rng.range(5.3, 11.0), 0.0, rng.range(-12.0, 12.0));
        let h = rng.range(0.3, 0.6);
        b.tube_with(at, at + Vec3::Y * h, 0.03, 0.02, 4, hex(0x3c8a30), hex(0x3c8a30));
        let c = [0xffffff, 0xffd030, 0xff5060, 0x9a60ff, 0xff90c0][rng.below(5)];
        for (_, d) in around(5) {
            b.ball_with(at + vec3(d.x * 0.09, h, d.y * 0.09), vec3(0.075, 0.03, 0.075), 4, |_| hex(c));
        }
        b.ball_with(at + Vec3::Y * (h + 0.02), Vec3::splat(0.05), 4, |_| hex(0xffc020));
        for s in [-1.0f32, 0.0, 1.0] {
            let p = at + vec3(0.25 * s + 0.2, 0.0, 0.15);
            spike(&mut b, p, p + vec3(s * 0.12, 0.4, 0.0), 0.05, 4, hex(0x3a7a2c), hex(0x78bc50));
        }
    }
    // Weidezaun
    let wood = hex(0xb08a5a);
    for i in 0..8 {
        let z = -12.0 + i as f32 * 3.0;
        b.block(vec3(11.6, 0.6, z), vec3(0.2, 1.3, 0.2), 0.04, wood);
    }
    for y in [0.5f32, 0.95] {
        b.cuboid(vec3(11.55, y, -12.0), vec3(11.65, y + 0.14, 12.0), wood);
    }
    match k {
        0 | 3 => {
            // Windmühle
            let at = vec3(17.0, 0.0, -2.0);
            b.tube_with(at, at + Vec3::Y * 8.0, 2.4, 1.5, 12, hex(0xf0e6d4), hex(0xf8f0e0));
            b.tube_with(at + Vec3::Y * 8.0, at + Vec3::Y * 10.4, 1.9, 0.0, 12, hex(0xb04a38), hex(0xb04a38));
            let hub = at + vec3(0.0, 8.2, 2.0);
            for i in 0..4 {
                let a = i as f32 * PI / 2.0 + 0.4;
                let d = vec3(a.cos(), a.sin(), 0.0);
                b.tube(hub, hub + d * 5.0, 0.1, 0.07, hex(0x7a5a3a));
                let side = vec3(-d.y, d.x, 0.0) * 0.9;
                b.quad([hub + d * 1.2, hub + d * 1.2 + side, hub + d * 4.9 + side, hub + d * 4.9], Vec3::Z, hex(0xfff8ea));
            }
        }
        1 | 4 => {
            // Bauernhaus
            let (low, high) = (vec3(14.0, 0.0, -4.0), vec3(20.0, 4.0, 4.0));
            b.cuboid(low, high, hex(0xf4e8d0));
            for (a, c, n) in [(high.z + 0.5, low.y, Vec3::Z), (low.z - 0.5, low.y, Vec3::NEG_Z)] {
                b.quad([vec3(13.6, 3.8 + c, a), vec3(20.4, 3.8, a), vec3(17.0, 7.4, a), vec3(17.0, 7.4, a)], n, hex(0xd8c8a8));
            }
            for (x, n) in [(13.4f32, vec3(-0.7, 0.7, 0.0)), (20.6, vec3(0.7, 0.7, 0.0))] {
                b.quad([vec3(x, 3.6, -4.8), vec3(x, 3.6, 4.8), vec3(17.0, 7.6, 4.8), vec3(17.0, 7.6, -4.8)], n, hex(0xb8503c));
            }
            for z in [-2.4f32, 1.4] {
                b.cuboid(vec3(13.92, 1.4, z), vec3(14.0, 2.6, z + 1.1), hex(0x4a7090));
                b.cuboid(vec3(13.8, 1.1, z - 0.1), vec3(14.0, 1.4, z + 1.2), hex(0xe04858));
            }
        }
        _ => {
            for i in 0..3 {
                // Heuballen
                let at = vec3(9.6 + (i % 2) as f32 * 1.0, 0.8, -4.0 + i as f32 * 2.6);
                b.tube_with(at - Vec3::X * 0.8, at + Vec3::X * 0.8, 0.8, 0.8, 16, hex(0xe0bc58), hex(0xe0bc58));
            }
        }
    }
    (b, Vec::new())
}

fn fir(b: &mut Builder, at: Vec3, tall: f32, snow: bool) {
    b.tube(at, at + Vec3::Y * tall * 0.2, tall * 0.05, tall * 0.05, hex(0x4a3020));
    for i in 0..4 {
        let f = i as f32;
        let (y, r) = (tall * (0.14 + f * 0.2), tall * (0.29 - f * 0.06));
        b.tube_with(at + Vec3::Y * y, at + Vec3::Y * (y + tall * 0.32), r, 0.0, 10, hex(0x184a30), hex(0x2a6a44));
        if snow {
            b.tube_with(at + Vec3::Y * (y + tall * 0.11), at + Vec3::Y * (y + tall * 0.34), r * 0.68, 0.0, 10, hex(0xc0d0e8), hex(0xe8f0ff));
        }
    }
}

fn market(r: &mut Renderer, rng: &mut Rng, k: usize) -> Block {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    let mut signs = Vec::new();
    let texts = ["WURST", "STOLLEN", "FISCH", "TEE", "NUSS", "WOLLE", "KERZEN", "MIAU"];
    for i in 0..3 {
        // Holzbuden mit Schnee auf dem Dach
        let (x, z) = (7.2, -11.0 + i as f32 * 8.0);
        let wood = hex([0x6a4426, 0x7a4c28, 0x5a3a22][(i + k) % 3]);
        b.cuboid(vec3(x, 0.0, z), vec3(x + 3.2, 1.1, z + 5.4), wood);
        b.cuboid(vec3(x + 2.9, 0.0, z), vec3(x + 3.2, 3.2, z + 5.4), shade(wood, 0.7));
        b.cuboid(vec3(x + 2.7, 1.1, z + 0.2), vec3(x + 2.9, 3.0, z + 5.2), [0.55, 0.32, 0.12, 2.25]);
        for w in [z, z + 5.2] {
            b.cuboid(vec3(x, 1.1, w), vec3(x + 0.2, 3.1, w + 0.2), shade(wood, 1.2));
        }
        let roof = |b: &mut Builder, lift: f32, x0: f32, c: Color4| {
            b.quad([vec3(x0, 2.85 + lift, z - 0.4), vec3(x0, 2.85 + lift, z + 5.8), vec3(x + 1.7, 4.5 + lift, z + 5.8), vec3(x + 1.7, 4.5 + lift, z - 0.4)], vec3(-0.6, 0.8, 0.0), c);
            b.quad([vec3(x + 3.7, 2.85 + lift, z - 0.4), vec3(x + 3.7, 2.85 + lift, z + 5.8), vec3(x + 1.7, 4.5 + lift, z + 5.8), vec3(x + 1.7, 4.5 + lift, z - 0.4)], vec3(0.6, 0.8, 0.0), c);
        };
        roof(&mut b, 0.0, x - 0.7, shade(wood, 0.8));
        roof(&mut b, 0.17, x - 0.6, hex(0xc4d2ea));
        for end in [z + 5.6, z - 0.2] {
            b.quad([vec3(x, 3.0, end), vec3(x + 3.2, 3.0, end), vec3(x + 1.7, 4.4, end), vec3(x + 1.7, 4.4, end)], Vec3::Z, wood);
        }
        for j in 0..10 {
            // Lichterkette an der Traufe, Waren auf dem Tresen
            let w = z - 0.2 + j as f32 * 0.62;
            let c = [0xffd070, 0xff4040, 0x50e060, 0x50a0ff][j % 4];
            b.ball_with(vec3(x - 0.72, 2.76, w), Vec3::splat(0.09), 6, |_| lamp(c, 3.0));
            if j < 8 {
                b.ball_with(vec3(x + 0.4, 1.25, z + 0.5 + j as f32 * 0.6), Vec3::splat(0.18), 7, |_| hex([0xd03030, 0xe0a030, 0xa86a3a][(i + j) % 3]));
            }
        }
        lamps.push(glow(vec3(x - 0.4, 2.2, z + 2.7), [1.0, 0.55, 0.2], 8.5));
        if i != 1 {
            let text = texts[(k * 2 + i) % texts.len()];
            let size = 0.36;
            signs.push((sign_mesh(r, text, size, [0xffc040, 0xff5050, 0x60ff90][(i + k) % 3]), vec3(x - 0.35, 2.4 + text.len() as f32 * size * 2.05, z + 5.75)));
        }
    }
    for i in 0..4 {
        let at = vec3(rng.range(12.5, 20.0), 0.0, -9.0 + i as f32 * 6.0);
        fir(&mut b, at, rng.range(6.0, 10.0), true);
    }
    // Zuckerstange und Schneekatze am Wegrand
    let z = -2.4;
    for i in 0..9 {
        let c = hex(if i % 2 == 0 { 0xe02838 } else { 0xf4f4ff });
        b.tube_with(vec3(5.7, i as f32 * 0.3, z), vec3(5.7, (i + 1) as f32 * 0.3, z), 0.13, 0.13, 8, c, c);
    }
    for i in 0..6 {
        let p = |t: f32| vec3(6.1 - (t * PI).cos() * 0.4, 2.7 + (t * PI).sin() * 0.4, z);
        let c = hex(if i % 2 == 1 { 0xe02838 } else { 0xf4f4ff });
        b.tube_with(p(i as f32 / 6.0), p((i + 1) as f32 / 6.0), 0.13, 0.13, 8, c, c);
    }
    if k % 2 == 0 {
        let at = vec3(6.1, 0.0, 5.6);
        let snow = hex(0xd8e4f8);
        b.ball(at + Vec3::Y * 0.5, Vec3::splat(0.62), snow).ball(at + Vec3::Y * 1.35, Vec3::splat(0.44), snow);
        for s in [-1.0f32, 1.0] {
            spike(&mut b, at + vec3(s * 0.22, 1.6, 0.0), at + vec3(s * 0.32, 2.05, 0.0), 0.15, 6, snow, snow);
            b.ball(at + vec3(s * 0.15, 1.45, 0.38), Vec3::splat(0.06), hex(0x101010));
        }
        b.tube_with(at + vec3(0.0, 1.34, 0.4), at + vec3(0.0, 1.3, 0.85), 0.07, 0.0, 6, hex(0xff8020), hex(0xff8020));
        b.tube_with(at + Vec3::Y * 0.98, at + Vec3::Y * 1.1, 0.4, 0.4, 12, hex(0xc02030), hex(0xc02030));
    }
    Block { mesh: r.add_mesh(&b.finish()), signs, lamps }
}

fn shelter(r: &mut Renderer, rng: &mut Rng, k: usize) -> Block {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    let mut signs = Vec::new();
    let (wall, bar) = (hex(0x4c5850), hex(0x6a6e66));
    b.cuboid(vec3(10.2, -0.3, -12.0), vec3(12.0, 9.0, 12.0), wall);
    b.cuboid(vec3(10.1, 0.0, -12.0), vec3(10.2, 2.4, 12.0), hex(0x2c4a42));
    for i in 0..4 {
        // Zwinger mit Gittern; aus manchen leuchten Augen
        let z = -12.0 + i as f32 * 6.0;
        b.cuboid(vec3(6.9, 0.0, z), vec3(10.2, 3.4, z + 0.3), shade(wall, 0.7));
        b.cuboid(vec3(6.8, 3.4, z), vec3(10.3, 3.7, z + 6.0), shade(wall, 0.55));
        let open = rng.chance(0.3);
        for j in 0..12 {
            let w = z + 0.6 + j as f32 * 0.45;
            if open && (3..8).contains(&j) {
                // Verbogene Stäbe: hier ist einer ausgebrochen
                let bend = if j < 5 { -0.5 } else { 0.5 };
                b.tube_with(vec3(7.0, 0.0, w), vec3(6.6, 1.6, w + bend), 0.045, 0.045, 5, bar, bar);
                b.tube_with(vec3(6.6, 1.6, w + bend), vec3(7.0, 3.4, w), 0.045, 0.045, 5, bar, bar);
            } else {
                b.tube_with(vec3(7.0, 0.0, w), vec3(7.0, 3.4, w), 0.045, 0.045, 5, bar, bar);
            }
        }
        if !open {
            for _ in 0..2 {
                let (y, w) = (rng.range(0.6, 2.2), z + rng.range(1.0, 5.0));
                for s in [-0.14f32, 0.14] {
                    b.ball_with(vec3(8.0, y, w + s), Vec3::splat(0.075), 5, |_| lamp([0xff2010, 0xd0ff30][k % 2], 3.5));
                }
            }
        }
        // Kratzspuren an der Wand
        for s in 0..4 {
            let w = z + 2.0 + s as f32 * 0.3;
            b.quad([vec3(10.08, 5.0, w), vec3(10.08, 5.0, w + 0.09), vec3(10.08, 7.2, w + 0.8), vec3(10.08, 7.2, w + 0.7)], Vec3::NEG_X, hex(0x14100e));
        }
        if i % 2 == 0 {
            let c = if (k + i / 2) % 3 == 0 { [0.9, 0.1, 0.06] } else { [0.45, 0.95, 0.5] };
            b.cuboid(vec3(6.7, 3.2, z + 2.2), vec3(6.9, 3.36, z + 4.0), lamp(if c[0] > 0.5 { 0xff3020 } else { 0xa0ffb0 }, 3.0));
            lamps.push(glow(vec3(6.3, 2.8, z + 3.1), c, 8.5));
        }
    }
    if k % 2 == 0 {
        // OP-Tisch auf Rollen
        b.block(vec3(5.9, 1.0, 2.0), vec3(0.8, 0.1, 2.0), 0.03, hex(0xa0aaa8));
        for (x, z) in [(5.6f32, 1.2f32), (6.2, 1.2), (5.6, 2.8), (6.2, 2.8)] {
            b.tube_with(vec3(x, 0.0, z), vec3(x, 1.0, z), 0.04, 0.04, 5, bar, bar);
        }
        b.tube_with(vec3(5.8, 1.12, 1.6), vec3(6.1, 1.12, 2.4), 0.09, 0.09, 7, lamp(0x60ff40, 1.0), lamp(0x60ff40, 1.0));
    } else {
        // Umgestürzter Napf und Knochen
        b.tube_with(vec3(5.9, 0.0, 3.0), vec3(5.9, 0.3, 3.0), 0.5, 0.36, 12, hex(0x8a2020), hex(0x8a2020));
        b.tube(vec3(5.6, 0.1, 1.2), vec3(6.3, 0.1, 1.7), 0.07, 0.07, hex(0xd0c8b0));
    }
    if k < 2 {
        signs.push((sign_mesh(r, "TIERHEIM", 0.5, 0xff3828), vec3(9.6, 12.6, 9.0)));
    }
    Block { mesh: r.add_mesh(&b.finish()), signs, lamps }
}

fn eye(b: &mut Builder, at: Vec3, size: f32, iris: u32, toward: Vec3) {
    let d = toward.normalize();
    b.ball_with(at, Vec3::splat(size), 14, |u| mix(hex(0xe8dce8), hex(0x9a3050), (u.y * 9.0 + u.x * 7.0).sin().max(0.0) * 0.35));
    b.ball(at + d * size * 0.5, Vec3::splat(size * 0.62), lamp(iris, 1.3));
    b.ball(at + d * size * 0.92, vec3(size * 0.12, size * 0.36, size * 0.24), hex(0x040206));
}

fn nightmare(rng: &mut Rng, k: usize) -> (Builder, Vec<Lamp>) {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    let flesh = hex(0x2c1838);
    for i in 0..4 {
        // Greifende Ranken
        let mut p = vec3(rng.range(7.8, 10.5), -0.3, -10.0 + i as f32 * 6.5);
        let mut way = vec3(0.35, 1.0, 0.0);
        let turn = rng.range(-0.3, 0.3);
        for j in 0..12 {
            let q = p + way.normalize() * 0.95;
            let radius = 0.55 - j as f32 * 0.043;
            b.tube_with(p, q, radius, radius - 0.043, 8, shade(flesh, 0.8), flesh);
            if j % 2 == 1 {
                b.ball_with(p + Vec3::NEG_X * radius, Vec3::splat(radius * 0.4), 6, |_| lamp(0xd040ff, 0.9));
            }
            way += vec3(-0.17, -0.09, turn);
            p = q;
        }
    }
    for i in 0..3 {
        let at = vec3(rng.range(9.0, 13.0), rng.range(2.5, 8.0), -8.0 + i as f32 * 8.0);
        let iris = [0xff3050, 0xffb020, 0x50ff70][(i + k) % 3];
        eye(&mut b, at, rng.range(0.8, 1.5), iris, vec3(-0.8, 0.0, 0.8));
        let c = hex(iris);
        lamps.push(glow(at + vec3(-2.0, -0.5, 1.0), [c[0], c[1] * c[1], c[2]], 8.0));
    }
    match k {
        0 | 3 => {
            // Riesiges Maul am Wegrand
            let at = vec3(15.0, 4.0, 0.0);
            b.ball(at, vec3(3.0, 5.0, 6.0), flesh);
            b.ball(at + Vec3::NEG_X * 1.6, vec3(1.7, 3.4, 4.6), lamp(0x8a0a30, 0.3));
            for i in 0..11 {
                let z = -3.8 + i as f32 * 0.76;
                let h = (1.0 - (z / 4.8).powi(2)).max(0.0).sqrt() * 3.4;
                for s in [-1.0f32, 1.0] {
                    spike(&mut b, at + vec3(-2.9, s * h, z), at + vec3(-3.3, s * (h - 1.5), z), 0.33, 6, hex(0xe8dcc0), hex(0xfff8e8));
                }
            }
        }
        1 | 4 => {
            // Türen, die nirgendwohin führen
            for i in 0..3 {
                let at = vec3(11.5 + i as f32 * 1.6, i as f32 * 2.6, -5.0 + i as f32 * 4.0);
                b.with(Mat4::from_translation(at) * Mat4::from_rotation_y(-0.6) * Mat4::from_rotation_z(0.2 * (i as f32 - 1.0)));
                b.cuboid(vec3(-1.2, 0.0, -0.2), vec3(1.2, 4.2, 0.0), hex(0x5a3a6a));
                b.cuboid(vec3(-0.9, 0.0, 0.0), vec3(0.9, 3.8, 0.06), lamp(0xa030ff, 0.5));
                b.ball(vec3(0.6, 1.9, 0.12), Vec3::splat(0.12), lamp(0xffd050, 1.0));
                b.reset();
            }
        }
        _ => {
            // Schiefe Standuhr
            b.with(Mat4::from_translation(vec3(11.0, 0.0, 1.0)) * Mat4::from_rotation_y(-0.7) * Mat4::from_rotation_z(-0.2));
            b.cuboid(vec3(-1.3, 0.0, -0.8), vec3(1.3, 8.0, 0.6), hex(0x3a2030));
            b.tube_with(vec3(0.0, 6.6, 0.6), vec3(0.0, 6.6, 0.75), 1.05, 1.05, 20, lamp(0xe8ffb0, 0.5), lamp(0xe8ffb0, 0.5));
            b.tube_with(vec3(0.0, 6.6, 0.8), vec3(0.3, 7.4, 0.8), 0.06, 0.03, 5, hex(0x080408), hex(0x080408));
            b.tube_with(vec3(0.0, 6.6, 0.8), vec3(-0.5, 6.4, 0.8), 0.07, 0.04, 5, hex(0x080408), hex(0x080408));
            b.reset();
        }
    }
    (b, lamps)
}

fn dead_tree(b: &mut Builder, rng: &mut Rng, at: Vec3, tall: f32) {
    let bark = hex(0x2a2428);
    let mut p = at;
    for i in 0..5 {
        let q = p + vec3(rng.range(-0.35, 0.35), 1.0, rng.range(-0.35, 0.35)) * tall * 0.2;
        let radius = tall * (0.06 - i as f32 * 0.01);
        b.tube_with(p, q, radius, radius * 0.8, 7, bark, bark);
        if i > 0 {
            for _ in 0..2 {
                let a = rng.range(0.0, TAU);
                let m = q + vec3(a.cos(), rng.range(0.1, 0.6), a.sin()) * tall * 0.17;
                let e = m + vec3(a.cos() * 0.6, rng.range(0.4, 1.0), a.sin() * 0.6) * tall * 0.13;
                b.tube_with(q, m, radius * 0.55, radius * 0.35, 5, bark, bark);
                b.tube_with(m, e, radius * 0.35, 0.01, 5, bark, bark);
            }
        }
        p = q;
    }
}

fn graveyard(rng: &mut Rng, k: usize) -> (Builder, Vec<Lamp>) {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    for row in 0..3 {
        for i in 0..5 {
            // Grabsteine: Bögen, Kreuze und Knochen
            let at = vec3(6.4 + row as f32 * 2.7 + rng.range(-0.3, 0.3), 0.0, -10.5 + i as f32 * 5.0 + rng.range(-0.8, 0.8));
            let stone = shade(hex(0x7a8088), rng.range(0.7, 1.1));
            b.with(Mat4::from_translation(at) * Mat4::from_rotation_y(rng.range(-0.5, 0.1)) * Mat4::from_rotation_z(rng.range(-0.14, 0.14)));
            match rng.below(3) {
                0 => {
                    b.block(vec3(0.0, 0.65, 0.0), vec3(1.0, 1.3, 0.28), 0.05, stone);
                    b.tube_with(vec3(0.0, 1.3, -0.14), vec3(0.0, 1.3, 0.14), 0.5, 0.5, 16, stone, stone);
                    b.block(vec3(0.0, 1.0, 0.15), vec3(0.6, 0.07, 0.03), 0.01, hex(0x2a2c30));
                    b.block(vec3(0.0, 0.8, 0.15), vec3(0.45, 0.07, 0.03), 0.01, hex(0x2a2c30));
                }
                1 => {
                    b.block(vec3(0.0, 1.0, 0.0), vec3(0.28, 2.0, 0.24), 0.04, stone);
                    b.block(vec3(0.0, 1.4, 0.0), vec3(1.1, 0.28, 0.22), 0.04, stone);
                }
                _ => {
                    b.tube(vec3(0.0, 0.0, 0.0), vec3(0.0, 1.5, 0.0), 0.17, 0.17, hex(0xc8c0a8));
                    for s in [-0.2f32, 0.2] {
                        b.ball(vec3(s, 1.6, 0.0), Vec3::splat(0.25), hex(0xc8c0a8));
                    }
                }
            }
            b.reset();
            b.ball_with(at + vec3(0.0, 0.0, 1.0), vec3(0.6, 0.22, 1.0), 8, |_| hex(0x2c2620));
            if (i + row) % 3 == 0 {
                // Grablicht
                b.tube(at + vec3(0.45, 0.0, 0.7), at + vec3(0.45, 0.35, 0.7), 0.1, 0.1, hex(0x9a1820));
                b.ball(at + vec3(0.45, 0.45, 0.7), vec3(0.07, 0.13, 0.07), lamp(0xffa030, 3.5));
                if row == 0 {
                    lamps.push(glow(at + vec3(0.2, 0.9, 0.8), [1.0, 0.45, 0.12], 5.5));
                }
            }
        }
    }
    dead_tree(&mut b, rng, vec3(13.5, 0.0, -6.0), 8.0);
    dead_tree(&mut b, rng, vec3(16.0, 0.0, 5.0), 10.0);
    // Eisenzaun
    let iron = hex(0x1c1e24);
    for i in 0..24 {
        let z = -12.0 + i as f32;
        b.tube_with(vec3(5.4, 0.0, z), vec3(5.4, 1.15, z), 0.035, 0.035, 4, iron, iron);
        spike(&mut b, vec3(5.4, 1.15, z), vec3(5.4, 1.4, z), 0.07, 4, iron, hex(0x5a606c));
    }
    b.cuboid(vec3(5.37, 0.9, -12.0), vec3(5.43, 0.97, 12.0), iron);
    if k % 2 == 0 {
        // Gruft mit grünem Schein
        let at = vec3(17.5, 0.0, -1.0);
        let stone = hex(0x5c626a);
        b.cuboid(at + vec3(-2.0, 0.0, -3.0), at + vec3(4.0, 4.4, 3.0), stone);
        b.tube_with(at + vec3(1.0, 4.4, 0.0), at + vec3(1.0, 7.4, 0.0), 4.4, 0.2, 4, shade(stone, 0.7), stone);
        b.cuboid(at + vec3(-2.08, 0.0, -1.0), at + vec3(-2.0, 2.9, 1.0), lamp(0x40ff80, 0.7));
        for z in [-1.6f32, 1.6] {
            b.tube(at + vec3(-2.5, 0.0, z), at + vec3(-2.5, 4.2, z), 0.3, 0.26, stone);
        }
        lamps.push(glow(at + vec3(-4.0, 1.6, 0.0), [0.2, 1.0, 0.4], 9.0));
    }
    // Kürbislaterne
    let at = vec3(6.2, 0.4, 7.8);
    b.ball_with(at, vec3(0.5, 0.42, 0.5), 12, |u| shade(hex(0xe07018), 0.75 + 0.25 * (u.z.atan2(u.x) * 8.0).cos()));
    b.tube(at + Vec3::Y * 0.36, at + Vec3::Y * 0.62, 0.07, 0.05, hex(0x3a5a20));
    for s in [-1.0f32, 1.0] {
        b.ball(at + vec3(s * 0.18 - 0.1, 0.1, 0.42), vec3(0.09, 0.08, 0.06), lamp(0xffd040, 3.0));
    }
    b.ball(at + vec3(-0.1, -0.13, 0.43), vec3(0.25, 0.06, 0.06), lamp(0xffd040, 3.0));
    lamps.push(glow(at + vec3(-0.3, 0.6, 0.9), [1.0, 0.5, 0.1], 5.5));
    (b, lamps)
}

pub fn block(r: &mut Renderer, area: Area, rng: &mut Rng, k: usize) -> Block {
    let (b, lamps) = match area {
        Area::Christmas => return market(r, rng, k),
        Area::Shelter => return shelter(r, rng, k),
        Area::Cave => cave(rng, k),
        Area::Clouds => clouds(rng, k),
        Area::Sea => sea(rng, k),
        Area::Station => station(rng, k),
        Area::Lava => lava(rng, k),
        Area::Meadow => meadow(rng, k),
        Area::Nightmare => nightmare(rng, k),
        _ => graveyard(rng, k),
    };
    Block { mesh: r.add_mesh(&b.finish()), signs: Vec::new(), lamps }
}

/// Was quer über der Strecke hängt; bleibt über der Kamera, also ab etwa 11 m Höhe.
pub fn arch(b: &mut Builder, area: Area, k: usize) {
    let mut rng = Rng(area as u64 * 31 + k as u64);
    // Bogen aus Rohrstücken von Straßenrand zu Straßenrand
    let bow = |b: &mut Builder, z: f32, low: f32, rise: f32, wide: f32, radius: f32, paint: &dyn Fn(usize) -> Color4| {
        let p = |t: f32| vec3(-(t * PI).cos() * wide, low + (t * PI).sin() * rise, z);
        for i in 0..20 {
            b.tube_with(p(i as f32 / 20.0), p((i + 1) as f32 / 20.0), radius, radius, 8, paint(i), paint(i));
        }
    };
    match area {
        Area::Cave => {
            // Felsdecke mit Tropfsteinen
            let stone = hex(0x3a3442);
            for i in 0..7 {
                let x = -9.0 + i as f32 * 3.0;
                boulder(b, vec3(x, 16.5, rng.next() * 3.0), 3.0, stone, &mut rng);
                let at = vec3(x + rng.range(-1.0, 1.0), 15.0, rng.range(-2.0, 2.0));
                spike(b, at, at - Vec3::Y * rng.range(1.5, 3.6), 0.6, 8, stone, hex(0x9a90a4));
            }
        }
        Area::Clouds => {
            for (i, c) in [0xff5060, 0xffa040, 0xffe050, 0x60e070, 0x50a0ff, 0xa060ff].into_iter().enumerate() {
                if k == 0 {
                    bow(b, 0.0, -1.0, 15.5 - i as f32 * 0.5, 10.5 - i as f32 * 0.5, 0.26, &|_| lamp(c, 0.25));
                }
            }
            if k == 1 {
                puff(b, vec3(-5.0, 14.5, 0.0), 1.7, 0xe0c8e8, &mut rng);
                puff(b, vec3(4.0, 15.5, 3.0), 2.0, 0xe0c8e8, &mut rng);
            }
        }
        Area::Sea => {
            // Fischschwarm
            for i in 0..16 {
                let at = vec3(rng.range(-6.0, 6.0), rng.range(11.5, 14.5), rng.range(-3.0, 3.0));
                let c = hex([0xffa030, 0x50c0ff, 0xffe060][i % 3]);
                b.ball_with(at, vec3(0.5, 0.26, 0.12), 8, |_| c);
                b.tube_with(at + Vec3::X * 0.4, at + Vec3::X * 0.8, 0.03, 0.22, 5, c, c);
            }
        }
        Area::Station => {
            let hull = hex(0x6a7486);
            for x in [-8.0f32, 8.0] {
                b.block(vec3(x, 6.0, 0.0), vec3(1.0, 13.0, 1.4), 0.12, hull);
            }
            b.block(vec3(0.0, 12.6, 0.0), vec3(17.0, 1.0, 1.4), 0.12, hull);
            for i in 0..6 {
                b.block(vec3(-5.0 + i as f32 * 2.0, 12.05, 0.3), vec3(1.4, 0.14, 0.3), 0.04, lamp(if k == 0 { 0x60d8ff } else { 0xffb040 }, 2.6));
            }
        }
        Area::Lava => {
            let rock = hex(0x2c2020);
            bow(b, 0.0, -1.0, 14.5, 9.0, 1.0, &|i| if i % 5 == 2 { lamp(0xff4a08, 0.8) } else { rock });
        }
        Area::Meadow => {
            // Schmetterlinge und Bänder
            for i in 0..4 {
                let at = vec3(rng.range(-5.0, 5.0), rng.range(10.5, 12.0), rng.range(-3.0, 3.0));
                let c = hex([0xffa030, 0x60a0ff, 0xff70b0, 0xfff060][i]);
                for s in [-1.0f32, 1.0] {
                    b.quad([at, at + vec3(s * 0.5, 0.35, -0.2), at + vec3(s * 0.55, 0.2, 0.25), at + vec3(0.0, 0.0, 0.3)], Vec3::Y, c);
                }
            }
        }
        Area::Christmas => {
            // Lichterbögen mit Stern
            for (z, c) in [(-2.0f32, 0xffd070), (2.0, if k == 0 { 0xff5040 } else { 0x60ff80 })] {
                let p = |t: f32| vec3((t * 2.0 - 1.0) * 8.2, 12.4 - (t * PI).sin() * 1.5, z);
                for i in 0..24 {
                    b.tube_with(p(i as f32 / 24.0), p((i + 1) as f32 / 24.0), 0.05, 0.05, 5, hex(0x1c4a2c), hex(0x1c4a2c));
                    b.ball_with(p(i as f32 / 24.0) - Vec3::Y * 0.15, Vec3::splat(0.11), 6, |_| lamp(c, 3.0));
                }
            }
            for i in 0..5 {
                let a = i as f32 / 5.0 * TAU + PI / 2.0;
                let d = vec3(a.cos(), a.sin(), 0.0);
                b.tube_with(vec3(0.0, 11.9, -2.0) + d * 0.2, vec3(0.0, 11.9, -2.0) + d * 0.95, 0.24, 0.0, 6, lamp(0xffe080, 1.6), lamp(0xffe080, 2.2));
            }
        }
        Area::Shelter => {
            let steel = hex(0x3a423c);
            for x in [-6.6f32, 6.6] {
                b.cuboid(vec3(x - 0.2, 0.0, -0.2), vec3(x + 0.2, 12.4, 0.2), steel);
            }
            b.cuboid(vec3(-7.0, 12.0, -0.25), vec3(7.0, 12.5, 0.25), steel);
            for i in 0..14 {
                // Stacheldraht
                let x = -6.5 + i as f32;
                b.tube_with(vec3(x, 12.9, -0.4), vec3(x + 1.0, 12.9, 0.4), 0.03, 0.03, 4, STEEL, STEEL);
                b.tube_with(vec3(x, 12.6, 0.3), vec3(x + 0.4, 13.3, -0.3), 0.03, 0.0, 4, STEEL, STEEL);
            }
            b.ball(vec3(if k == 0 { -4.0 } else { 4.0 }, 11.8, 0.3), Vec3::splat(0.3), lamp(0xff2418, 3.4));
        }
        Area::Nightmare => {
            if k == 0 {
                eye(b, vec3(0.0, 14.0, 0.0), 1.6, 0xd030ff, vec3(0.0, -0.25, 1.0));
            } else {
                for i in 0..6 {
                    let x = -6.0 + i as f32 * 2.4;
                    b.tube_with(vec3(x, 18.0, 0.0), vec3(x, 12.8 + (i % 3) as f32 * 0.6, 0.0), 0.03, 0.03, 4, hex(0x6a5078), hex(0x6a5078));
                    b.ball(vec3(x, 12.6 + (i % 3) as f32 * 0.6, 0.0), vec3(0.3, 0.4, 0.3), lamp([0xd040ff, 0xff3060][i % 2], 0.9));
                }
            }
        }
        _ => {
            // Friedhofstor
            let iron = hex(0x22242c);
            for x in [-6.4f32, 6.4] {
                b.cuboid(vec3(x - 0.6, 0.0, -0.6), vec3(x + 0.6, 10.5, 0.6), hex(0x54585f));
                b.ball(vec3(x, 11.0, 0.0), Vec3::splat(0.7), hex(0x6a6e76));
            }
            bow(b, 0.0, 10.6, 3.0, 6.0, 0.14, &|_| iron);
            bow(b, 0.0, 10.6, 2.0, 6.0, 0.09, &|_| iron);
            for s in [-1.0f32, 1.0] {
                // Totenschädel einer Dogge
                b.ball(vec3(s * 0.28, 13.75, 0.45), Vec3::splat(0.14), lamp(0x60ff90, 2.4));
            }
            b.ball(vec3(0.0, 13.7, 0.0), vec3(0.75, 0.65, 0.5), hex(0xc8c0a8));
        }
    }
}

const STEEL: Color4 = hex(0x8a9290);

/// Wahrzeichen am Horizont: Netz, Standort und Drehung je Sekunde.
pub fn landmark(area: Area) -> Option<(Builder, Vec3, f32)> {
    let mut b = Builder::new();
    let mut rng = Rng(77);
    let (at, turn) = match area {
        Area::Lava => {
            // Vulkan
            for i in 0..5 {
                let f = i as f32;
                b.tube_with(vec3(0.0, f * 5.0, 0.0), vec3(0.0, f * 5.0 + 5.0, 0.0), 21.0 - f * 3.8, 17.2 - f * 3.8, 14, shade(hex(0x3a2626), 0.7 + f * 0.1), hex(0x4a3030));
            }
            b.ball(vec3(0.0, 25.0, 0.0), vec3(2.4, 1.4, 2.4), lamp(0xffa030, 2.6));
            for i in 0..5 {
                let a = 0.5 + i as f32 * 0.55;
                let p = |r: f32, y: f32| vec3(a.cos() * r, y, a.sin() * r);
                b.tube_with(p(2.3, 25.0), p(12.0, 12.5), 0.5, 0.7, 6, lamp(0xff8018, 1.8), lamp(0xff3a08, 1.2));
                b.tube_with(p(12.0, 12.5), p(20.6, 1.0), 0.7, 0.9, 6, lamp(0xff3a08, 1.2), lamp(0xc02004, 0.8));
            }
            (vec3(-34.0, -1.0, -72.0), 0.0)
        }
        Area::Christmas => {
            // Der große Baum
            fir(&mut b, Vec3::ZERO, 34.0, false);
            for i in 0..130 {
                let t = i as f32 / 130.0;
                let a = t * TAU * 9.0;
                let radius = 9.6 * (1.0 - t) + 0.3;
                let c = [0xffd060, 0xff3040, 0x40a0ff, 0x50ff70][i % 4];
                b.ball_with(vec3(a.cos() * radius, 5.0 + t * 27.0, a.sin() * radius), Vec3::splat(0.36), 6, |_| lamp(c, 3.0));
            }
            for i in 0..5 {
                let a = i as f32 / 5.0 * TAU + PI / 2.0;
                b.tube_with(vec3(0.0, 34.5, 0.0), vec3(a.cos() * 2.6, 34.5 + a.sin() * 2.6, 0.0), 0.8, 0.0, 6, lamp(0xffe070, 2.6), lamp(0xffe070, 3.0));
            }
            (vec3(-23.0, 0.0, -66.0), 0.0)
        }
        Area::Sea => {
            // Wal
            b.ball_with(Vec3::ZERO, vec3(3.6, 3.2, 10.0), 18, |u| if u.y < -0.25 { hex(0xa8c0c8) } else { hex(0x2c5878) });
            b.tube_with(vec3(0.0, 0.3, 8.0), vec3(0.0, 1.6, 14.0), 1.5, 0.4, 10, hex(0x2c5878), hex(0x2c5878));
            for s in [-1.0f32, 1.0] {
                b.ball(vec3(s * 2.2, 2.2, 15.0), vec3(2.3, 0.3, 1.2), hex(0x2c5878));
                b.ball(vec3(s * 4.0, -1.5, -2.0), vec3(2.4, 0.35, 1.2), hex(0x2c5878));
                b.ball(vec3(s * 3.2, 0.3, -5.6), Vec3::splat(0.35), hex(0x081018));
            }
            b.with(Mat4::IDENTITY);
            (vec3(-20.0, 17.0, -58.0), 0.0)
        }
        Area::Shelter => {
            // Das alte Haupthaus
            let wall = hex(0x30383a);
            b.cuboid(vec3(-12.0, 0.0, -5.0), vec3(12.0, 15.0, 5.0), wall);
            b.cuboid(vec3(-3.0, 15.0, -4.0), vec3(3.0, 24.0, 4.0), wall);
            b.tube_with(vec3(0.0, 24.0, 0.0), vec3(0.0, 31.0, 0.0), 5.2, 0.0, 4, hex(0x1c2024), hex(0x1c2024));
            for i in 0..7 {
                for j in 0..3 {
                    let at = vec3(-10.8 + i as f32 * 3.3, 3.0 + j as f32 * 4.0, 5.0);
                    let c = if rng.chance(0.3) { lamp(0xd0ff70, 1.0) } else { hex(0x0a0e0e) };
                    b.cuboid(at, at + vec3(1.5, 2.2, 0.1), c);
                }
            }
            b.tube_with(vec3(0.0, 20.0, 4.0), vec3(0.0, 20.0, 4.2), 1.6, 1.6, 18, lamp(0xff3020, 1.2), lamp(0xff3020, 1.2));
            (vec3(-24.0, 0.0, -68.0), 0.0)
        }
        Area::Nightmare => {
            // Kreisendes Auge
            eye(&mut b, Vec3::ZERO, 7.5, 0xff2050, vec3(0.35, -0.15, 1.0));
            for (_, d) in around(14) {
                spike(&mut b, vec3(d.x, d.y, 0.0) * 7.0, vec3(d.x * 1.7, d.y * 1.7, -0.2) * 7.0, 1.1, 7, hex(0x2c1838), hex(0x6a2a80));
            }
            (vec3(-21.0, 21.0, -66.0), 0.05)
        }
        _ => return None,
    };
    Some((b, at, turn))
}

/// Was dem Rudel entgegenrollt, Halbmesser 1.
pub fn roller(area: Area) -> Geometry {
    let mut b = Builder::new();
    let mut rng = Rng(5 + area as u64);
    match area {
        Area::Clouds => {
            for i in 0..14 {
                let y = 1.0 - (i as f32 + 0.5) / 7.0;
                let (a, s) = (i as f32 * 2.4, (1.0 - y * y).sqrt());
                b.ball_with(vec3(a.cos() * s, y, a.sin() * s) * 0.55, Vec3::splat(0.45), 8, |u| shade(hex(0x5a5a78), 0.9 + 0.3 * u.y));
                spike(&mut b, vec3(a.cos() * s, y, a.sin() * s) * 0.8, vec3(a.cos() * s, y, a.sin() * s) * 1.1, 0.07, 4, lamp(0xffe040, 2.0), lamp(0xffffa0, 3.0));
            }
        }
        Area::Sea => {
            // Seemine
            b.ball(Vec3::ZERO, Vec3::splat(0.76), hex(0x343c44));
            for i in 0..14 {
                let y = 1.0 - (i as f32 + 0.5) / 7.0;
                let (a, s) = (i as f32 * 2.4, (1.0 - y * y).sqrt());
                let d = vec3(a.cos() * s, y, a.sin() * s);
                b.tube_with(d * 0.7, d * 0.95, 0.09, 0.07, 6, hex(0x6a7078), hex(0x6a7078));
                b.ball_with(d * 0.96, Vec3::splat(0.08), 5, |_| lamp(0xff2a18, 2.4));
            }
        }
        Area::Meadow => {
            b.tube_with(Vec3::X * -0.9, Vec3::X * 0.9, 1.0, 1.0, 20, hex(0xe0bc58), hex(0xe0bc58));
            for x in [-0.5f32, 0.5] {
                b.tube_with(vec3(x - 0.05, 0.0, 0.0), vec3(x + 0.05, 0.0, 0.0), 1.02, 1.02, 20, hex(0x9a7428), hex(0x9a7428));
            }
            for i in 0..18 {
                let a = i as f32 / 18.0 * TAU;
                let d = vec3(0.0, a.cos(), a.sin());
                b.tube_with(d * 0.99 - Vec3::X * 0.85, d * 0.99 + Vec3::X * 0.85, 0.04, 0.04, 4, hex(0xb89038), hex(0xf4d880));
            }
        }
        Area::Nightmare => {
            eye(&mut b, Vec3::ZERO, 0.92, 0xff2848, Vec3::Z);
        }
        Area::Graveyard => {
            // Kürbis mit Fratze
            b.ball_with(Vec3::ZERO, vec3(1.0, 0.88, 1.0), 20, |u| shade(hex(0xe87018), 0.72 + 0.28 * (u.z.atan2(u.x) * 9.0).cos()));
            b.tube(Vec3::Y * 0.8, Vec3::Y * 1.1, 0.14, 0.1, hex(0x3a5a20));
            for s in [-1.0f32, 1.0] {
                b.ball(vec3(s * 0.36, 0.25, 0.82), vec3(0.17, 0.15, 0.12), lamp(0xffd040, 2.8));
            }
            b.ball(vec3(0.0, -0.28, 0.86), vec3(0.45, 0.12, 0.12), lamp(0xffd040, 2.8));
        }
        Area::Christmas => {
            b.ball_with(Vec3::ZERO, Vec3::ONE, 14, |u| shade(hex(0xe4ecfc), 0.9 + 0.1 * (u.x * 9.0).sin() * (u.y * 11.0).cos()));
            for i in 0..5 {
                // Mitgerissene Mützen und Zuckerstangen
                let a = i as f32 * 1.3;
                let d = vec3(a.cos(), (a * 1.7).sin(), a.sin()).normalize();
                spike(&mut b, d * 0.95, d * 1.25, 0.2, 8, hex(0xf4f4ff), hex(0xd02030));
            }
        }
        Area::Station | Area::Lava | Area::Cave => {
            let (base, crack) = match area {
                Area::Station => (hex(0x6a6660), None),
                Area::Lava => (hex(0x2a1c1a), Some(lamp(0xff5a10, 2.4))),
                _ => (hex(0x6a6270), None),
            };
            for _ in 0..9 {
                let d = vec3(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)).normalize_or_zero();
                boulder(&mut b, d * 0.3, 0.68, base, &mut rng);
            }
            if let Some(c) = crack {
                b.ball(Vec3::ZERO, Vec3::splat(0.86), c);
            }
        }
        _ => {
            // Fass
            b.tube_with(Vec3::X * -1.0, Vec3::X * 1.0, 0.9, 0.9, 18, hex(0x7a2a1c), hex(0x7a2a1c));
            for x in [-0.95f32, -0.32, 0.32, 0.95] {
                b.tube_with(vec3(x - 0.05, 0.0, 0.0), vec3(x + 0.05, 0.0, 0.0), 0.98, 0.98, 18, STEEL, STEEL);
            }
            b.ball(vec3(0.0, 0.9, 0.0), Vec3::splat(0.14), lamp(0xffb020, 2.4));
        }
    }
    b.finish()
}
