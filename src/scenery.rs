//! Kulissen links und rechts der Strecke, je Welt mehrere Blöcke von 24 m Länge.

use crate::gfx::{MeshId, Renderer};
use crate::glyphs;
use crate::mesh::*;
use crate::models::around;
use crate::track::Area;
use crate::util::Rng;
use crate::worlds;
use macroquad::math::{Mat4, Vec3, vec3};
use std::f32::consts::PI;

pub const CHUNK: f32 = 24.0;

pub struct Lamp {
    pub pos: Vec3,
    pub color: [f32; 3],
    pub radius: f32,
}

/// Ein Block der rechten Seite; links wird er gespiegelt aufgestellt.
pub struct Block {
    pub mesh: MeshId,
    /// Schilder werden nicht gespiegelt, sonst wären sie unlesbar.
    pub signs: Vec<(MeshId, Vec3)>,
    pub lamps: Vec<Lamp>,
}

pub struct Scenery {
    pub blocks: Vec<Block>,
    /// Bögen und Ketten quer über die Strecke.
    pub arches: Vec<MeshId>,
    /// Wahrzeichen am Horizont mit Standort und Drehung je Sekunde.
    pub landmark: Option<(MeshId, Vec3, f32)>,
}

const LOOK: [u32; 6] = [0xffc070, 0xffd9a0, 0x70c8ff, 0xff70c0, 0xffb060, 0x90ffd0];

fn windows(b: &mut Builder, rng: &mut Rng, low: Vec3, high: Vec3, floors: f32, lit: f32) {
    let step = 1.7;
    let rows = ((high.y - low.y - floors) / 1.9) as i32;
    let pane = |rng: &mut Rng| {
        if rng.chance(lit) { lamp(LOOK[rng.below(6)], rng.range(0.0, 0.45)) } else { hex(0x0b0e16) }
    };
    for row in 0..rows {
        let y = low.y + floors + row as f32 * 1.9;
        let along = ((high.z - low.z - 0.8) / step) as i32;
        for i in 0..along {
            let z = low.z + 0.9 + i as f32 * step;
            let x = low.x - 0.03;
            let c = pane(rng);
            b.quad([vec3(x, y, z), vec3(x, y, z + 0.95), vec3(x, y + 1.15, z + 0.95), vec3(x, y + 1.15, z)], Vec3::NEG_X, c);
        }
        let across = ((high.x - low.x - 0.8) / step) as i32;
        for i in 0..across {
            let x = low.x + 0.9 + i as f32 * step;
            for (z, n) in [(high.z + 0.03, Vec3::Z), (low.z - 0.03, Vec3::NEG_Z)] {
                let c = pane(rng);
                b.quad([vec3(x, y, z), vec3(x + 0.95, y, z), vec3(x + 0.95, y + 1.15, z), vec3(x, y + 1.15, z)], n, c);
            }
        }
    }
}

fn street_lamp(b: &mut Builder, at: Vec3, color: u32, lamps: &mut Vec<Lamp>) {
    let pole = hex(0x232834);
    b.tube_with(at, at + vec3(0.0, 5.0, 0.0), 0.09, 0.06, 7, pole, pole);
    b.tube_with(at + vec3(0.0, 5.0, 0.0), at + vec3(-1.3, 5.3, 0.0), 0.06, 0.05, 6, pole, pole);
    b.cuboid(at + vec3(-1.7, 5.2, -0.16), at + vec3(-1.0, 5.34, 0.16), pole);
    b.cuboid(at + vec3(-1.65, 5.13, -0.12), at + vec3(-1.05, 5.2, 0.12), lamp(color, 3.5));
    let c = hex(color);
    lamps.push(Lamp { pos: at + vec3(-1.35, 4.9, 0.0), color: [c[0], c[1] * c[1], c[2] * c[2]], radius: 10.0 });
}

pub fn sign_mesh(r: &mut Renderer, text: &str, size: f32, color: u32) -> MeshId {
    let mut b = Builder::new();
    let tall = text.chars().count() as f32 * size * 2.05 + size * 0.5;
    b.cuboid(vec3(-size * 0.85, -tall, -0.16), vec3(size * 0.85, size * 0.25, -0.08), hex(0x12141d));
    let glow = lamp(color, 3.4);
    glyphs::sign(&mut b, text, Vec3::ZERO, Vec3::X, size, glow);
    for x in [-size * 0.85, size * 0.85] {
        b.tube_with(vec3(x, size * 0.25, -0.08), vec3(x, -tall, -0.08), 0.035, 0.035, 5, lamp(color, 1.5), lamp(color, 1.5));
    }
    r.add_mesh(&b.finish())
}

fn car(b: &mut Builder, at: Vec3, color: u32) {
    let c = hex(color);
    b.block(at + vec3(0.0, 0.55, 0.0), vec3(1.7, 0.6, 4.0), 0.16, c);
    b.block(at + vec3(0.0, 1.0, 0.2), vec3(1.45, 0.55, 2.1), 0.2, hex(0x10141f));
    for x in [-0.6f32, 0.6] {
        b.cuboid(at + vec3(x - 0.2, 0.58, 1.98), at + vec3(x + 0.2, 0.72, 2.03), lamp(0xff1a14, 2.4));
        for z in [-1.25f32, 1.25] {
            b.tube(at + vec3(x * 1.42 - 0.1, 0.34, z), at + vec3(x * 1.42 + 0.1, 0.34, z), 0.34, 0.34, hex(0x0a0b0f));
        }
    }
}

fn neon(r: &mut Renderer, rng: &mut Rng, k: usize) -> Block {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    let mut signs = Vec::new();
    let mut z = -12.0;
    let texts = ["MIAU", "FISCH", "BAR", "HOTEL", "KATER", "SUSHI", "WOLLE", "NEUN"];
    let colors = [0xff2f9a, 0x20e0ff, 0xffb020, 0x9a50ff, 0x40ff9a];
    let mut n = 0;
    while z < 11.0 {
        let long = rng.range(6.0, 9.5).min(12.0 - z);
        let height = rng.range(11.0, 30.0);
        let x = 7.4 + rng.range(0.0, 0.9);
        let wall = [0x1b1f2e, 0x241c2c, 0x18242c, 0x2a2226][rng.below(4)];
        let (low, high) = (vec3(x, 0.0, z), vec3(x + 11.0, height, z + long - 0.25));
        b.cuboid(low, high, hex(wall));
        b.cuboid(low + vec3(-0.18, 3.0, -0.05), vec3(low.x, 3.35, high.z + 0.05), hex(0x2f3546));
        b.cuboid(vec3(low.x - 0.15, height - 0.3, low.z - 0.1), high + vec3(0.1, 0.25, 0.1), shade(hex(wall), 1.5));
        windows(&mut b, rng, low, high, 4.2, 0.36);
        // Ladenfront
        let shop = colors[(k + n) % 5];
        let glass = shade(hex(shop), 0.55);
        b.cuboid(vec3(x - 0.05, 0.5, z + 0.7), vec3(x, 2.6, z + long - 1.0), [glass[0], glass[1], glass[2], 2.1]);
        for i in 0..((long - 2.2) / 0.9) as i32 {
            // Auslagen und Sprossen gegen das Licht
            let w = z + 1.0 + i as f32 * 0.9;
            let tall = rng.range(0.3, 1.3);
            b.cuboid(vec3(x - 0.08, 0.5, w), vec3(x - 0.05, 0.5 + tall, w + rng.range(0.25, 0.65)), hex(0x0d0e16));
            b.cuboid(vec3(x - 0.1, 0.4, w - 0.12), vec3(x - 0.05, 2.7, w - 0.06), hex(0x11131a));
        }
        b.cuboid(vec3(x - 0.09, 0.4, z + long * 0.5 - 0.05), vec3(x, 2.7, z + long * 0.5 + 0.05), hex(0x11131a));
        b.tube_with(vec3(x - 0.2, 2.86, z + 0.5), vec3(x - 0.2, 2.86, z + long - 0.8), 0.045, 0.045, 5, lamp(shop, 3.0), lamp(shop, 3.0));
        let c = hex(shop);
        lamps.push(Lamp { pos: vec3(x - 1.2, 2.4, z + long * 0.5), color: [c[0] * 0.9, c[1] * c[1] * 0.9, c[2] * 0.9], radius: 7.0 });
        // Vorgehängte Reklame an der Hausecke, der Kamera zugewandt
        if rng.chance(0.75) {
            let text = texts[(k * 3 + n) % texts.len()];
            let size = 0.62;
            let top = (text.len() as f32 * size * 2.05 + 4.6).min(height - 0.5);
            signs.push((sign_mesh(r, text, size, colors[(k * 2 + n + 1) % 5]), vec3(x - 0.62, top, z + long - 0.9)));
        }
        // Klimakästen, Rohre, Antennen
        for _ in 0..3 {
            let (y, w) = (rng.range(4.0, height - 1.5), rng.range(z + 0.6, z + long - 1.4));
            b.cuboid(vec3(x - 0.4, y, w), vec3(x, y + 0.5, w + 0.8), hex(0x3a4152));
        }
        b.tube_with(vec3(x - 0.1, 0.0, z + 0.3), vec3(x - 0.1, height, z + 0.3), 0.08, 0.08, 5, hex(0x343a48), hex(0x343a48));
        let mast = vec3(x + 2.0, height, z + long * 0.5);
        b.tube_with(mast, mast + vec3(0.0, 3.5, 0.0), 0.06, 0.03, 5, hex(0x2a2f3a), hex(0x2a2f3a));
        b.ball(mast + vec3(0.0, 3.5, 0.0), Vec3::splat(0.13), lamp(0xff2010, 4.0));
        z += long;
        n += 1;
    }
    b.cuboid(vec3(4.75, 0.0, -12.0), vec3(5.0, 0.16, 12.0), hex(0x3a3f4e));
    street_lamp(&mut b, vec3(6.2, 0.0, 3.0), 0xb0d0ff, &mut lamps);
    if k % 2 == 0 {
        car(&mut b, vec3(6.2, 0.0, -5.0), [0x5a1020, 0x103a5a, 0x3a3f48][k % 3]);
    } else {
        for i in 0..3 {
            b.block(vec3(6.6, 0.5, -6.0 + i as f32), vec3(0.7, 1.0, 0.7), 0.08, hex(0x26352e));
        }
        b.tube(vec3(5.6, 0.0, 8.0), vec3(5.6, 0.7, 8.0), 0.16, 0.12, hex(0x8a1a18));
    }
    Block { mesh: r.add_mesh(&b.finish()), signs, lamps }
}

fn container(b: &mut Builder, low: Vec3, long: f32, color: u32) {
    let c = shade(hex(color), 0.6);
    let high = low + vec3(2.5, 2.5, long);
    b.cuboid(low, high, c);
    let n = (long / 0.5) as i32;
    for i in 0..n {
        let z = low.z + 0.25 + i as f32 * 0.5;
        b.cuboid(vec3(low.x - 0.05, low.y + 0.15, z), vec3(low.x, high.y - 0.15, z + 0.22), shade(c, 0.72));
    }
    for i in 0..5 {
        let x = low.x + 0.15 + i as f32 * 0.5;
        b.cuboid(vec3(x, low.y + 0.15, high.z), vec3(x + 0.2, high.y - 0.15, high.z + 0.05), shade(c, 0.72));
    }
    for y in [low.y, high.y - 0.14] {
        b.cuboid(vec3(low.x - 0.07, y, low.z), vec3(low.x, y + 0.14, high.z), shade(c, 1.35));
    }
}

fn harbor(r: &mut Renderer, rng: &mut Rng, k: usize) -> Block {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    let mut signs = Vec::new();
    let colors = [0x7a2a1c, 0x1c4a6a, 0x7a5a18, 0x28584a, 0x4a4f58, 0x6a2438];
    for column in 0..3 {
        let x = 6.6 + column as f32 * 3.0;
        let mut z = -12.0;
        while z < 11.0 {
            let long = if rng.chance(0.5) { 5.8 } else { 11.6f32.min(11.8 - z).max(5.8) };
            let high = rng.below(3) + 1 + column;
            for i in 0..high {
                container(&mut b, vec3(x + rng.range(-0.12, 0.12), i as f32 * 2.52, z), long - 0.3, colors[rng.below(6)]);
            }
            z += long + 0.1;
        }
    }
    // Hohe Flutlichtmasten
    street_lamp(&mut b, vec3(5.9, 0.0, -2.0), 0xffa040, &mut lamps);
    lamps.push(Lamp { pos: vec3(5.4, 1.2, 8.0), color: [0.1, 0.75, 0.8], radius: 6.0 });
    b.tube(vec3(5.4, 0.0, 8.0), vec3(5.4, 0.9, 8.0), 0.22, 0.28, hex(0x20242c));
    b.ball(vec3(5.4, 1.05, 8.0), Vec3::splat(0.17), lamp(0x30e0e8, 3.2));
    if k == 0 || k == 3 {
        // Portalkran
        let steel = hex(0x8a4a14);
        for z in [-4.0f32, 4.0] {
            for x in [16.5f32, 24.0] {
                b.cuboid(vec3(x, 0.0, z - 0.4), vec3(x + 0.8, 24.0, z + 0.4), steel);
            }
            b.tube_with(vec3(16.9, 10.0, z), vec3(24.4, 23.0, z), 0.2, 0.2, 5, steel, steel);
        }
        b.cuboid(vec3(-1.0, 24.0, -1.2), vec3(32.0, 25.6, 1.2), steel);
        b.cuboid(vec3(8.0, 21.8, -1.4), vec3(11.0, 24.0, 1.4), hex(0x2a2f38));
        b.cuboid(vec3(7.95, 22.4, -1.0), vec3(8.0, 23.4, 1.0), lamp(0xffe0a0, 1.6));
        for x in [0.0f32, 10.0, 20.0, 31.0] {
            b.ball(vec3(x, 25.9, 0.0), Vec3::splat(0.22), lamp(0xff2818, 4.0));
        }
        b.tube_with(vec3(5.0, 24.0, 0.0), vec3(5.0, 13.0, 0.0), 0.04, 0.04, 4, hex(0x16181e), hex(0x16181e));
        container(&mut b, vec3(3.8, 10.5, -3.0), 6.0, 0x7a5a18);
    }
    if k % 2 == 1 {
        signs.push((sign_mesh(r, "KAI", 0.7, 0xff9a20), vec3(7.8, 9.4, 11.95)));
    }
    for i in 0..4 {
        // Poller und Fässer
        let z = -9.0 + i as f32 * 5.0 + rng.range(-1.0, 1.0);
        b.tube_with(vec3(5.5, 0.0, z), vec3(5.5, 0.95, z), 0.34, 0.34, 12, hex(0x14242c), hex(0x1a323c));
    }
    Block { mesh: r.add_mesh(&b.finish()), signs, lamps }
}

/// Zelt mit Streifen und Lichterketten.
fn tent(b: &mut Builder, at: Vec3, radius: f32, height: f32, one: u32, two: u32) {
    let n = 16;
    for i in 0..n {
        let c = shade(hex(if i % 2 == 0 { one } else { two }), 0.62);
        let p = |k: usize, r: f32, y: f32| {
            let a = k as f32 / n as f32 * PI * 2.0;
            at + vec3(a.cos() * r, y, a.sin() * r)
        };
        let normal = (p(i, 1.0, 0.0) + p(i + 1, 1.0, 0.0) - at * 2.0).normalize();
        b.quad([p(i, radius, 0.0), p(i + 1, radius, 0.0), p(i + 1, radius, height * 0.42), p(i, radius, height * 0.42)], normal, c);
        let slope = (normal + Vec3::Y * 0.9).normalize();
        b.quad([p(i, radius * 1.1, height * 0.4), p(i + 1, radius * 1.1, height * 0.4), p(i + 1, 0.12, height), p(i, 0.12, height)], slope, shade(c, 1.15));
        b.ball(p(i, radius * 1.12, height * 0.39), Vec3::splat(0.1), lamp(if i % 2 == 0 { 0xffd060 } else { 0xff5070 }, 3.5));
        for t in 1..4 {
            let f = t as f32 / 4.0;
            b.ball(p(i, radius * 1.1 * (1.0 - f) + 0.12, height * (0.42 + 0.58 * f)), Vec3::splat(0.07), lamp(0xffd060, 2.6));
        }
    }
    b.tube_with(at + vec3(0.0, height, 0.0), at + vec3(0.0, height + 1.4, 0.0), 0.05, 0.05, 5, hex(0x5a5040), hex(0x5a5040));
    b.quad(
        [at + vec3(0.0, height + 0.8, 0.0), at + vec3(1.0, height + 1.0, 0.0), at + vec3(1.0, height + 1.2, 0.0), at + vec3(0.0, height + 1.4, 0.0)],
        Vec3::Z,
        lamp(0xff2050, 0.8),
    );
}

fn fair(r: &mut Renderer, rng: &mut Rng, k: usize) -> Block {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    let mut signs = Vec::new();
    let pairs = [(0x8a1a2a, 0xc8b090), (0x4a1a6a, 0xc09a30), (0x1a4a6a, 0xc8b090), (0x7a3a10, 0x2a2030)];
    let (one, two) = pairs[k % 4];
    tent(&mut b, vec3(12.0 + rng.range(-0.8, 0.8), 0.0, -5.0), 4.8, 10.0 + k as f32, one, two);
    tent(&mut b, vec3(21.0, 0.0, 6.0), 5.5, 13.0, pairs[(k + 1) % 4].0, pairs[(k + 1) % 4].1);
    // Bude
    let (x, z) = (7.6, 4.0);
    b.cuboid(vec3(x, 0.0, z), vec3(x + 3.0, 1.1, z + 6.0), hex(0x5a2030));
    b.cuboid(vec3(x + 2.6, 0.0, z), vec3(x + 3.0, 3.6, z + 6.0), hex(0x2a1a2a));
    b.cuboid(vec3(x + 0.6, 1.1, z + 0.3), vec3(x + 2.6, 3.0, z + 5.7), [0.5, 0.3, 0.12, 2.15]);
    for i in 0..8 {
        let w = z + i as f32 * 0.75;
        let c = shade(hex(if i % 2 == 0 { 0xa02838 } else { 0xd8c8a8 }), 0.55);
        b.quad([vec3(x - 0.8, 2.7, w), vec3(x - 0.8, 2.7, w + 0.75), vec3(x + 3.0, 3.8, w + 0.75), vec3(x + 3.0, 3.8, w)], vec3(-0.3, 0.95, 0.0), c);
        b.ball(vec3(x - 0.8, 2.62, w + 0.37), Vec3::splat(0.09), lamp(if i % 2 == 0 { 0xffd060 } else { 0x40e0ff }, 3.5));
    }
    lamps.push(Lamp { pos: vec3(x - 0.6, 2.4, z + 3.0), color: [1.0, 0.55, 0.2], radius: 9.0 });
    lamps.push(Lamp { pos: vec3(6.4, 3.0, -6.0), color: [0.9, 0.15, 0.4], radius: 8.0 });
    signs.push((sign_mesh(r, ["LOSE", "FISCH", "MIAU", "KATER"][k % 4], 0.6, [0xffc030, 0x40e0ff, 0xff4080, 0x80ff60][k % 4]), vec3(6.9, 7.2, 10.4)));
    // Laternenpfahl mit Kugeln
    b.tube_with(vec3(5.7, 0.0, -8.0), vec3(5.7, 3.4, -8.0), 0.09, 0.07, 7, hex(0x4a2a20), hex(0x4a2a20));
    for (_, d) in around(3) {
        b.ball(vec3(5.7 + d.x * 0.4, 3.5, -8.0 + d.y * 0.4), Vec3::splat(0.2), lamp(0xffc878, 2.6));
    }
    // Ballons
    for i in 0..5 {
        let p = vec3(6.6 + rng.range(-0.4, 0.4), 2.6 + rng.range(0.0, 1.2), -1.5 + rng.range(-0.7, 0.7));
        b.ball(p, vec3(0.26, 0.32, 0.26), lamp([0xe02050, 0x2060e0, 0xe0b020, 0x20c070, 0xc040e0][i], 0.12));
        b.tube_with(p - Vec3::Y * 0.3, vec3(6.6, 0.4, -1.5), 0.012, 0.012, 3, hex(0x706860), hex(0x706860));
    }
    if k == 1 {
        // Achterbahngerüst
        let steel = hex(0x5a3a6a);
        let track = |t: f32| vec3(27.0, 11.0 + (t * 0.42).sin() * 6.0, t);
        for i in 0..24 {
            let t = -12.0 + i as f32;
            for off in [-0.6f32, 0.6] {
                b.tube_with(track(t) + Vec3::X * off, track(t + 1.0) + Vec3::X * off, 0.12, 0.12, 5, lamp(0xff4090, 1.0), lamp(0xff4090, 1.0));
            }
            if i % 4 == 0 {
                b.tube_with(vec3(27.0, 0.0, t), track(t), 0.18, 0.18, 5, steel, steel);
            }
        }
    }
    Block { mesh: r.add_mesh(&b.finish()), signs, lamps }
}

fn fortress(r: &mut Renderer, rng: &mut Rng, k: usize) -> Block {
    let mut b = Builder::new();
    let mut lamps = Vec::new();
    let stone = hex(0x2c2628);
    let dark = hex(0x1c181a);
    let x = 9.5;
    b.cuboid(vec3(x, -0.5, -12.0), vec3(x + 3.0, 8.5, 12.0), stone);
    for i in 0..12 {
        // Zinnen und Strebepfeiler
        let z = -12.0 + i as f32 * 2.0;
        b.cuboid(vec3(x - 0.2, 8.5, z + 0.2), vec3(x + 0.7, 9.7, z + 1.3), stone);
        b.tube_with(vec3(x + 0.2, 9.7, z + 0.75), vec3(x - 0.1, 10.9, z + 0.75), 0.14, 0.0, 5, hex(0x4a4448), hex(0x8a8084));
        for row in 0..4 {
            let off = if row % 2 == 0 { 0.0 } else { 0.9 };
            if rng.chance(0.7) {
                b.cuboid(vec3(x - 0.07, 0.6 + row as f32 * 1.9, z + off), vec3(x, 2.1 + row as f32 * 1.9, z + off + 1.6), shade(stone, rng.range(0.7, 1.35)));
            }
        }
    }
    for z in [-11.6f32, 0.0] {
        b.cuboid(vec3(x - 1.0, -0.5, z), vec3(x, 7.4, z + 1.2), dark);
        b.tube_with(vec3(x - 0.5, 7.4, z + 0.6), vec3(x - 0.5, 9.0, z + 0.6), 0.5, 0.0, 5, dark, dark);
    }
    // Turm
    let height = 16.0 + k as f32 * 2.5;
    let at = vec3(x + 4.5, 0.0, 6.0 - k as f32 * 2.0);
    b.tube_with(at, at + Vec3::Y * height, 3.4, 3.0, 12, stone, shade(stone, 0.8));
    b.tube_with(at + Vec3::Y * height, at + Vec3::Y * (height + 1.4), 3.9, 3.9, 12, dark, dark);
    b.tube_with(at + Vec3::Y * (height + 1.4), at + Vec3::Y * (height + 7.0), 3.6, 0.0, 12, hex(0x3a1416), hex(0x5a1a1c));
    for i in 0..5 {
        let y = 5.0 + i as f32 * 2.6;
        b.cuboid(at + vec3(-3.5, y, -0.25), at + vec3(-3.1, y + 1.1, 0.25), lamp(0xff5a18, 1.6));
        b.cuboid(at + vec3(-0.25, y + 1.0, 3.1), at + vec3(0.25, y + 2.1, 3.5), lamp(0xff5a18, 1.6));
    }
    // Banner mit Knochen
    let (bz, by) = (-5.4, 7.6);
    let px = x - 0.16;
    b.quad([vec3(px, by - 4.6, bz - 0.9), vec3(px, by - 4.6, bz + 0.9), vec3(px, by, bz + 0.9), vec3(px, by, bz - 0.9)], Vec3::NEG_X, hex(0x7a1014));
    b.tube_with(vec3(px - 0.05, by - 1.4, bz), vec3(px - 0.05, by - 3.0, bz), 0.12, 0.12, 6, lamp(0xffb060, 0.8), lamp(0xffb060, 0.8));
    for (dy, dz) in [(-1.35, -0.16), (-1.35, 0.16), (-3.05, -0.16), (-3.05, 0.16)] {
        b.ball(vec3(px - 0.05, by + dy, bz + dz), Vec3::splat(0.2), lamp(0xffb060, 0.8));
    }
    // Feuerschalen am Wegrand
    for z in [-7.0f32, 6.0] {
        b.tube_with(vec3(5.5, 0.0, z), vec3(5.5, 1.3, z), 0.14, 0.1, 7, dark, dark);
        b.tube_with(vec3(5.5, 1.3, z), vec3(5.5, 1.7, z), 0.2, 0.5, 9, hex(0x4a3a34), hex(0x4a3a34));
        b.tube_with(vec3(5.5, 1.62, z), vec3(5.5, 2.5, z), 0.36, 0.0, 7, lamp(0xff5a10, 3.5), lamp(0xffd050, 4.0));
        lamps.push(Lamp { pos: vec3(5.3, 2.3, z), color: [1.0, 0.36, 0.08], radius: 9.0 });
    }
    // Zwingerkäfig
    if k % 2 == 0 {
        for i in 0..9 {
            let z = 1.6 + i as f32 * 0.42;
            b.tube_with(vec3(7.4, 0.0, z), vec3(7.4, 2.4, z), 0.045, 0.045, 5, hex(0x5a5258), hex(0x5a5258));
        }
        b.cuboid(vec3(7.3, 2.4, 1.4), vec3(9.6, 2.6, 5.2), hex(0x3a3236));
        for (z, y) in [(2.4f32, 0.8f32), (3.9, 1.0)] {
            for s in [-0.12f32, 0.12] {
                b.ball(vec3(8.3, y, z + s), Vec3::splat(0.06), lamp(0xff2a10, 4.0));
            }
        }
    }
    Block { mesh: r.add_mesh(&b.finish()), signs: Vec::new(), lamps }
}

fn arches(r: &mut Renderer, area: Area) -> Vec<MeshId> {
    let mut list = Vec::new();
    for k in 0..2 {
        let mut b = Builder::new();
        let chain = |b: &mut Builder, z: f32, height: f32, sag: f32, colors: &[u32], size: f32, power: f32| {
            let n = 22;
            let p = |i: i32| {
                let t = i as f32 / n as f32 * 2.0 - 1.0;
                vec3(t * 8.2, height - sag * (1.0 - t * t), z)
            };
            for i in 0..n {
                b.tube_with(p(i), p(i + 1), 0.025, 0.025, 4, hex(0x181a22), hex(0x181a22));
                if i > 0 {
                    b.ball(p(i) - Vec3::Y * size, Vec3::splat(size), lamp(colors[i as usize % colors.len()], power));
                }
            }
        };
        match area {
            Area::Neon => {
                chain(&mut b, 0.0, 11.0, 1.2, &[0xff4a30, 0xff8030], 0.2, 1.7);
                if k == 1 {
                    chain(&mut b, 2.5, 13.0, 1.5, &[0xff4a30], 0.24, 1.5);
                }
            }
            Area::Harbor => {
                let steel = hex(0x2a3a40);
                for x in [-5.6f32, 5.6] {
                    b.cuboid(vec3(x - 0.18, 0.0, -0.18), vec3(x + 0.18, 12.0, 0.18), steel);
                }
                b.cuboid(vec3(-6.4, 11.8, -0.3), vec3(6.4, 12.3, 0.3), steel);
                for i in 0..4 {
                    let x = -4.2 + i as f32 * 2.8;
                    b.cuboid(vec3(x - 0.4, 11.6, 0.0), vec3(x + 0.4, 11.8, 0.34), lamp(if k == 0 { 0xffa040 } else { 0x40e0e8 }, 3.0));
                }
            }
            Area::Fair => {
                chain(&mut b, -3.0, 11.0, 1.8, &[0xffd060, 0xff4060, 0x40d0ff, 0x60ff80], 0.12, 3.4);
                chain(&mut b, 1.0, 11.8, 2.0, &[0xff4060, 0xffd060], 0.12, 3.4);
                if k == 1 {
                    chain(&mut b, 5.0, 11.4, 1.6, &[0x40d0ff, 0xffd060], 0.12, 3.4);
                }
            }
            Area::Fortress => {
                let stone = hex(0x2a2426);
                for x in [-6.2f32, 6.2] {
                    b.cuboid(vec3(x - 0.8, -0.5, -0.9), vec3(x + 0.8, 14.4, 0.9), stone);
                    b.tube_with(vec3(x, 14.4, 0.0), vec3(x, 18.0, 0.0), 0.8, 0.0, 6, hex(0x3a1416), hex(0x5a1a1c));
                }
                b.cuboid(vec3(-7.0, 12.6, -0.7), vec3(7.0, 14.6, 0.7), stone);
                for i in 0..13 {
                    // Fallgatter
                    let x = -4.8 + i as f32 * 0.8;
                    b.tube_with(vec3(x, 12.6, 0.0), vec3(x, 11.4, 0.0), 0.07, 0.0, 5, hex(0x6a6066), hex(0xb0a4a8));
                }
                for s in [-1.0f32, 1.0] {
                    b.ball(vec3(s * 0.8, 13.6, 0.72), vec3(0.42, 0.2, 0.1), lamp(0xff3a10, 3.0));
                }
            }
            _ => worlds::arch(&mut b, area, k),
        }
        list.push(r.add_mesh(&b.finish()));
    }
    list
}

/// Riesenrad, Achse entlang Z durch den Ursprung.
fn wheel(r: &mut Renderer) -> MeshId {
    let mut b = Builder::new();
    let colors = [0xff4070, 0xffd060, 0x40d0ff, 0x70ff80];
    let radius = 15.0;
    let ring: Vec<_> = around(24).map(|(_, d)| vec3(d.x, d.y, 0.0)).collect();
    for i in 0..24 {
        let (p, q) = (ring[i] * radius, ring[(i + 1) % 24] * radius);
        for z in [-0.8f32, 0.8] {
            b.tube_with(p + Vec3::Z * z, q + Vec3::Z * z, 0.13, 0.13, 5, lamp(0xff3080, 1.8), lamp(0xff3080, 1.8));
            if i % 2 == 0 {
                b.tube_with(Vec3::Z * z, p + Vec3::Z * z, 0.07, 0.07, 4, hex(0x5a4a6a), hex(0x5a4a6a));
                for t in 1..6 {
                    b.ball_with(p * (t as f32 / 6.0) + Vec3::Z * z, Vec3::splat(0.16), 5, |_| lamp(colors[t % 4], 3.0));
                }
            }
        }
        if i % 2 == 0 {
            b.with(Mat4::from_translation(p * 1.0));
            b.ball(Vec3::ZERO, vec3(1.0, 1.1, 1.0), lamp(colors[i / 2 % 4], 0.3));
            b.reset();
        }
    }
    b.ball(Vec3::ZERO, vec3(1.4, 1.4, 1.4), lamp(0xffd060, 2.0));
    r.add_mesh(&b.finish())
}

impl Scenery {
    pub fn new(r: &mut Renderer, area: Area) -> Scenery {
        let mut rng = Rng(area as u64 * 977 + 11);
        let blocks = (0..5)
            .map(|k| match area {
                Area::Neon => neon(r, &mut rng, k),
                Area::Harbor => harbor(r, &mut rng, k),
                Area::Fair => fair(r, &mut rng, k),
                Area::Fortress => fortress(r, &mut rng, k),
                _ => worlds::block(r, area, &mut rng, k),
            })
            .collect();
        let landmark = if area == Area::Fair {
            Some((wheel(r), vec3(-25.0, 17.5, -66.0), 0.14))
        } else {
            worlds::landmark(area).map(|(b, at, turn)| (r.add_mesh(&b.finish()), at, turn))
        };
        Scenery { blocks, arches: arches(r, area), landmark }
    }
}
