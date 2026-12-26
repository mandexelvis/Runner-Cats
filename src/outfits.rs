//! Neue Bosse und die Kopfbedeckungen, die Hunde je Welt tragen.

use crate::gfx::Renderer;
use crate::mesh::*;
use crate::models::{Build, DogRig, Ears, around, build, dog};
use crate::track::{Area, BossKind, Breed};
use macroquad::math::{Mat4, Vec3, vec3};
use std::f32::consts::{PI, TAU};

const GOLD: Color4 = hex(0xe0a830);
const BLACK: Color4 = hex(0x101218);
const STEEL: Color4 = hex(0x8a94a2);
const CELL: f32 = 0.06;

fn hoop(b: &mut Builder, at: Vec3, tilt: f32, radius: Vec3, thick: f32, paint: impl Fn(usize) -> Color4) {
    let turn = Mat4::from_rotation_x(tilt);
    let p = |i: usize| {
        let a = i as f32 / 20.0 * TAU;
        at + turn.transform_vector3(vec3(a.cos(), 0.0, a.sin()) * radius)
    };
    for i in 0..20 {
        b.tube_with(p(i), p(i + 1), thick, thick, 6, paint(i), paint(i));
    }
}

fn santa_hat(b: &mut Builder) {
    let red = hex(0xc81828);
    let white = hex(0xf0f2fa);
    b.tube_with(vec3(0.0, 0.95, -0.25), vec3(0.08, 1.75, -0.1), 0.88, 0.55, 14, red, red);
    b.tube_with(vec3(0.08, 1.75, -0.1), vec3(0.5, 2.3, 0.1), 0.55, 0.26, 12, red, red);
    b.tube_with(vec3(0.5, 2.3, 0.1), vec3(1.05, 2.2, 0.15), 0.26, 0.1, 10, red, red);
    b.ball(vec3(1.12, 2.14, 0.15), Vec3::splat(0.24), white);
    hoop(b, vec3(0.0, 0.98, -0.25), 0.0, vec3(0.88, 1.0, 0.88), 0.2, |_| white);
}

fn top_hat(b: &mut Builder, band: Color4) {
    b.tube_with(vec3(0.0, 1.05, -0.2), vec3(0.0, 1.14, -0.2), 1.15, 1.15, 20, BLACK, BLACK);
    b.tube_with(vec3(0.0, 1.1, -0.2), vec3(0.06, 2.4, -0.15), 0.68, 0.8, 20, BLACK, BLACK);
    b.tube_with(vec3(0.0, 1.16, -0.2), vec3(0.01, 1.42, -0.19), 0.71, 0.73, 20, band, band);
}

fn helmet(b: &mut Builder, shell: Color4) {
    b.ball_with(vec3(0.0, 0.95, -0.25), vec3(1.0, 0.62, 1.05), 14, |_| shell);
    b.tube_with(vec3(0.0, 0.86, -0.3), vec3(0.0, 0.95, -0.3), 1.2, 1.16, 18, shell, shell);
    b.tube_with(vec3(0.0, 1.2, -1.1), vec3(0.0, 1.22, -1.36), 0.26, 0.3, 12, BLACK, lamp(0xfff0b0, 3.2));
}

/// Kopfbedeckung für einen Kopf mit Halbmesser 1; die Schnauze zeigt nach -Z.
pub fn hat(area: Area) -> Option<Geometry> {
    let mut b = Builder::new();
    match area {
        Area::Neon | Area::Harbor | Area::Fair | Area::Fortress => return None,
        Area::Cave => helmet(&mut b, hex(0xe8b018)),
        Area::Clouds => hoop(&mut b, vec3(0.0, 1.75, -0.2), 0.15, vec3(0.75, 1.0, 0.75), 0.1, |_| lamp(0xffdc60, 1.6)),
        Area::Sea => {
            // Taucherbrille mit Schnorchel
            b.block(vec3(0.0, 0.55, -1.15), vec3(1.6, 0.72, 0.4), 0.16, hex(0x182028));
            b.block(vec3(0.0, 0.55, -1.34), vec3(1.36, 0.5, 0.12), 0.1, lamp(0x50d8ff, 0.8));
            b.tube(vec3(0.95, 0.1, -1.0), vec3(1.1, 1.2, -0.7), 0.13, 0.13, hex(0xff7818));
            b.tube(vec3(1.1, 1.2, -0.7), vec3(1.0, 2.0, -0.6), 0.13, 0.15, hex(0xff7818));
        }
        Area::Station => {
            // Raumhelm mit goldenem Visier und Antenne
            b.ball_with(vec3(0.0, 0.62, -0.05), vec3(1.2, 1.12, 1.05), 16, |_| hex(0xd8dee8));
            b.ball_with(vec3(0.0, 0.66, -0.5), vec3(1.05, 0.62, 0.92), 16, |_| lamp(0xffa830, 0.45));
            b.tube(vec3(0.7, 1.5, 0.0), vec3(0.8, 2.3, 0.0), 0.05, 0.03, STEEL);
            b.ball(vec3(0.8, 2.35, 0.0), Vec3::splat(0.13), lamp(0xff3020, 3.0));
        }
        Area::Lava => {
            for s in [-1.0f32, 1.0] {
                b.tube_with(vec3(s * 0.45, 0.95, -0.5), vec3(s * 0.95, 1.6, -0.55), 0.28, 0.2, 8, hex(0x2a1816), hex(0x7a2010));
                b.tube_with(vec3(s * 0.95, 1.6, -0.55), vec3(s * 0.8, 2.3, -0.8), 0.2, 0.0, 8, hex(0x7a2010), lamp(0xffa020, 2.6));
            }
        }
        Area::Meadow => {
            // Blumenkranz
            hoop(&mut b, vec3(0.0, 1.05, -0.3), 0.1, vec3(0.86, 1.0, 0.86), 0.11, |_| hex(0x3a8a30));
            for (a, d) in around(9) {
                let c = [0xffffff, 0xff5070, 0xffd040][(a * 9.0 / TAU).round() as usize % 3];
                b.ball(vec3(d.x * 0.88, 1.17, -0.3 + d.y * 0.88), vec3(0.24, 0.17, 0.24), hex(c));
                b.ball(vec3(d.x * 0.9, 1.33, -0.3 + d.y * 0.9), Vec3::splat(0.09), hex(0xffb010));
            }
        }
        Area::Christmas => santa_hat(&mut b),
        Area::Shelter => {
            // Halskrause vom Tierarzt, von beiden Seiten sichtbar
            let ring = |i: usize, r: f32, z: f32| {
                let a = i as f32 / 20.0 * TAU;
                vec3(a.cos() * r, 0.25 + a.sin() * r, z)
            };
            for i in 0..20 {
                let n = (ring(i, 1.0, 0.0) - vec3(0.0, 0.25, 0.6)).normalize();
                b.quad([ring(i, 0.95, 0.35), ring(i + 1, 0.95, 0.35), ring(i + 1, 1.9, -0.75), ring(i, 1.9, -0.75)], n, hex(0xb8d0c8));
                b.tube_with(ring(i, 1.9, -0.75), ring(i + 1, 1.9, -0.75), 0.06, 0.06, 5, hex(0x40a0a0), hex(0x40a0a0));
            }
        }
        Area::Nightmare => {
            // Drittes Auge und Dornen
            b.ball(vec3(0.0, 1.0, -0.98), vec3(0.36, 0.4, 0.26), lamp(0xe040ff, 2.0));
            b.ball(vec3(0.0, 1.0, -1.24), vec3(0.08, 0.28, 0.06), BLACK);
            for i in 0..5 {
                let x = -0.6 + i as f32 * 0.3;
                b.tube_with(vec3(x, 1.05, -0.2), vec3(x * 1.7, 1.8 - x.abs() * 0.5, 0.1), 0.15, 0.0, 6, hex(0x2c1838), lamp(0xb030ff, 1.4));
            }
        }
        Area::Graveyard => {
            // Grablicht auf dem Kopf
            b.tube_with(vec3(0.0, 1.05, -0.3), vec3(0.0, 1.8, -0.3), 0.32, 0.29, 12, hex(0xe8e0c8), hex(0xe8e0c8));
            b.tube_with(vec3(0.0, 1.05, -0.3), vec3(0.0, 1.15, -0.3), 0.6, 0.55, 14, GOLD, GOLD);
            b.ball(vec3(0.0, 2.08, -0.3), vec3(0.14, 0.27, 0.14), lamp(0x60ff90, 3.2));
        }
    }
    Some(b.finish())
}

fn puffs(b: &mut Builder, at: Vec3, radius: f32, low: Color4, high: Color4) {
    for i in 0..26 {
        let y = 1.0 - (i as f32 + 0.5) / 13.0;
        let (a, s) = (i as f32 * 2.4, (1.0 - y * y).sqrt());
        b.ball_with(at + vec3(a.cos() * s, y, a.sin() * s) * radius * 0.72, Vec3::splat(radius * 0.42), 7, |u| mix(low, high, u.y * 0.5 + 0.5));
    }
}

fn collar_crystals(b: &mut Builder, y: f32) {
    for i in 0..9 {
        let a = i as f32 * 2.1;
        let foot = vec3(a.sin() * 0.35, y + 0.45, -0.7 + i as f32 * 0.17);
        let tip = foot + vec3(a.sin() * 0.45, 0.7 + (i % 3) as f32 * 0.22, 0.1);
        let c = [0x30d8ff, 0xb050ff][i % 2];
        b.tube_with(foot, tip, 0.16, 0.02, 6, lamp(c, 0.5), lamp(c, 2.0));
    }
}

/// Netze für Rumpfbeiwerk und Kopfschmuck aus zwei Baufolgen.
fn dress(r: &mut Renderer, rig: &mut DogRig, trunk: impl FnOnce(&mut Builder), head: impl FnOnce(&mut Builder)) {
    let mut b = Builder::new();
    trunk(&mut b);
    rig.extra = Some(r.add_mesh(&b.finish()));
    let mut b = Builder::new();
    head(&mut b);
    rig.hat = Some(r.add_mesh(&b.finish()));
}

pub fn boss(r: &mut Renderer, kind: BossKind) -> DogRig {
    match kind {
        BossKind::Miner => {
            let s = Build { scale: 1.6, chest: 0.82, hip: 0.62, fur: 0x6e6878, dark: 0x3a3644, light: 0x9890a4, eye: lamp(0x40e0ff, 3.5), spikes: true, ..build(Breed::Bulldog) };
            let mut rig = dog(r, s, false, CELL);
            dress(
                r,
                &mut rig,
                |b| {
                    collar_crystals(b, s.height);
                    for x in [-1.0f32, 1.0] {
                        // Gekreuzte Spitzhacken auf dem Rücken
                        b.tube(vec3(x * 0.8, s.height - 0.1, 0.2), vec3(-x * 0.7, s.height + 1.5, 0.3), 0.07, 0.07, hex(0x6a4426));
                        let top = vec3(-x * 0.7, s.height + 1.5, 0.3);
                        b.tube_with(top, top + vec3(-0.5, 0.1, 0.0), 0.12, 0.0, 6, STEEL, STEEL);
                        b.tube_with(top, top + vec3(0.5, 0.1, 0.0), 0.12, 0.0, 6, STEEL, STEEL);
                    }
                },
                |b| helmet(b, hex(0xe8a010)),
            );
            rig
        }
        BossKind::Thunder => {
            let s = Build { scale: 1.5, fur: 0x8088a8, dark: 0x4a5070, light: 0xc0c8e0, chest: 0.62, eye: lamp(0xfff060, 4.0), ..build(Breed::Doberman) };
            let mut rig = dog(r, s, false, CELL);
            let y = s.height;
            dress(
                r,
                &mut rig,
                |b| {
                    puffs(b, vec3(0.0, y + 0.15, -0.6), 1.0, hex(0x4a5078), hex(0xe8ecff));
                    puffs(b, vec3(0.0, y + 0.2, 0.6), 0.75, hex(0x4a5078), hex(0xd8dcf4));
                    for (i, x) in [-0.95f32, -0.4, 0.4, 0.95].into_iter().enumerate() {
                        // Blitze aus der Wolkenmähne
                        let mut p = vec3(x, y + 0.7, -0.6 + i as f32 * 0.2);
                        for j in 0..4 {
                            let q = p + vec3(x * 0.25 + if j % 2 == 0 { 0.18 } else { -0.18 }, 0.36, 0.0);
                            b.tube_with(p, q, 0.075 - j as f32 * 0.015, 0.06 - j as f32 * 0.015, 5, lamp(0xffe840, 2.6), lamp(0xffffa0, 3.4));
                            p = q;
                        }
                    }
                },
                |b| puffs(b, vec3(0.0, 1.25, 0.0), 0.75, hex(0x5a6088), hex(0xf0f4ff)),
            );
            rig
        }
        BossKind::Admiral => {
            let s = Build { scale: 1.6, fur: 0x4a7088, dark: 0x203848, light: 0xc0d4d8, chest: 0.74, hip: 0.44, snout: 0.45, ears: Ears::Hanging, eye: lamp(0x60ffe0, 3.0), ..build(Breed::Shepherd) };
            let mut rig = dog(r, s, false, CELL);
            let y = s.height;
            dress(
                r,
                &mut rig,
                |b| {
                    // Rückenflosse, Seitenflossen, Uniform mit Schulterstücken
                    b.tube_with(vec3(0.0, y + 0.45, 0.0), vec3(0.0, y + 1.5, 0.45), 0.42, 0.03, 4, hex(0x38586c), hex(0x5a8098));
                    for x in [-1.0f32, 1.0] {
                        b.tube_with(vec3(x * 0.6, y, -0.2), vec3(x * 1.6, y - 0.35, 0.35), 0.28, 0.05, 6, hex(0x38586c), hex(0x5a8098));
                        b.tube_with(vec3(x * 0.55, y + 0.62, -0.75), vec3(x * 0.55, y + 0.74, -0.75), 0.36, 0.33, 14, GOLD, GOLD);
                        for i in 0..3 {
                            b.ball(vec3(x * 0.22, y + 0.25 - i as f32 * 0.28, -1.42 + i as f32 * 0.03), Vec3::splat(0.075), lamp(0xffc840, 0.7));
                        }
                    }
                    b.block(vec3(0.0, y - 0.02, -1.2), vec3(0.95, 1.05, 0.4), 0.18, hex(0x182c58));
                },
                |b| {
                    // Zweispitz
                    b.ball(vec3(0.0, 1.2, -0.2), vec3(1.5, 0.62, 0.42), hex(0x14244a));
                    b.tube_with(vec3(-1.4, 1.1, -0.55), vec3(0.0, 1.72, -0.62), 0.07, 0.07, 6, GOLD, GOLD);
                    b.tube_with(vec3(0.0, 1.72, -0.62), vec3(1.4, 1.1, -0.55), 0.07, 0.07, 6, GOLD, GOLD);
                    b.ball(vec3(0.0, 1.3, -0.64), Vec3::splat(0.2), lamp(0xffd050, 1.0));
                },
            );
            rig
        }
        BossKind::Sputnik => {
            let s = Build { scale: 1.5, fur: 0xd0d6e0, dark: 0x5a6474, light: 0xf0f4fa, chest: 0.68, hip: 0.52, eye: lamp(0xff4020, 3.5), ..build(Breed::Shepherd) };
            let mut rig = dog(r, s, false, CELL);
            let y = s.height;
            dress(
                r,
                &mut rig,
                |b| {
                    // Düsenrucksack und umlaufender Satellit
                    for x in [-0.4f32, 0.4] {
                        b.tube(vec3(x, y + 0.75, -0.3), vec3(x, y + 0.75, 0.8), 0.28, 0.28, STEEL);
                        b.tube_with(vec3(x, y + 0.75, 0.8), vec3(x, y + 0.75, 1.1), 0.18, 0.34, 12, BLACK, lamp(0xff8020, 3.0));
                        b.ball(vec3(x, y + 0.75, -0.32), Vec3::splat(0.28), hex(0xd04028));
                    }
                    b.block(vec3(0.0, y - 0.05, -1.25), vec3(0.6, 0.45, 0.25), 0.06, hex(0x404a5a));
                    for (i, c) in [0xff3020, 0x40ff60, 0xffc030].into_iter().enumerate() {
                        b.ball(vec3(-0.18 + i as f32 * 0.18, y, -1.4), Vec3::splat(0.065), lamp(c, 2.6));
                    }
                    let at = vec3(1.35, y + 1.7, -0.2);
                    b.ball(at, Vec3::splat(0.32), hex(0xd8dee8));
                    for (a, z) in [(0.4f32, 0.3f32), (0.4, -0.3), (-0.4, 0.3), (-0.4, -0.3)] {
                        b.tube_with(at, at + vec3(0.7, a, z) * 1.3, 0.03, 0.015, 5, STEEL, STEEL);
                    }
                    b.ball(at + Vec3::NEG_Z * 0.3, Vec3::splat(0.08), lamp(0xff3020, 3.5));
                },
                |b| {
                    b.append(&hat(Area::Station).expect("Raumhelm"), Vec3::ZERO);
                    b.block(vec3(0.0, 1.35, -0.72), vec3(0.42, 0.3, 0.1), 0.04, lamp(0xff3020, 1.4));
                },
            );
            rig
        }
        BossKind::Magma => {
            let s = Build { scale: 1.75, chest: 0.92, hip: 0.66, fur: 0x2c1c18, dark: 0x140c0a, light: 0x5a2414, eye: lamp(0xffe060, 4.5), ..build(Breed::Bulldog) };
            let mut rig = dog(r, s, true, CELL);
            let y = s.height;
            dress(
                r,
                &mut rig,
                |b| {
                    // Vulkankegel auf dem Rücken
                    for (x, z, h) in [(0.0f32, -0.1f32, 1.0f32), (0.42, 0.45, 0.65), (-0.42, 0.45, 0.7)] {
                        let foot = vec3(x, y + 0.45, z);
                        b.tube_with(foot, foot + Vec3::Y * h, 0.46 * h.sqrt(), 0.2, 9, hex(0x241614), hex(0x4a2018));
                        b.ball(foot + Vec3::Y * h, vec3(0.2, 0.12, 0.2), lamp(0xffa020, 3.6));
                        b.tube_with(foot + Vec3::Y * h, foot + vec3(0.24, h * 0.35, -0.2), 0.07, 0.09, 6, lamp(0xff6a10, 2.4), lamp(0xff3a08, 1.6));
                    }
                },
                |b| {
                    b.append(&hat(Area::Lava).expect("Hörner"), Vec3::ZERO);
                },
            );
            rig
        }
        BossKind::Dachshund => {
            let s = Build { scale: 1.75, length: 5.6, height: 0.78, chest: 0.52, hip: 0.46, neck: 0.75, head: 0.46, snout: 0.8, ears: Ears::Hanging, fur: 0x8a4a22, dark: 0x4a2412, light: 0xc88850, eye: lamp(0xffd030, 2.8), ..build(Breed::Shepherd) };
            let mut rig = dog(r, s, false, CELL);
            let y = s.height;
            dress(
                r,
                &mut rig,
                |b| {
                    // Lodendecke mit Zierknöpfen, so lang wie der Hund
                    b.tube_with(vec3(0.0, y + 0.12, -1.7), vec3(0.0, y + 0.14, 1.9), 0.55, 0.52, 18, hex(0x2c5a34), hex(0x2c5a34));
                    for z in [-1.7f32, 1.9] {
                        b.tube_with(vec3(0.0, y + 0.13, z - 0.07), vec3(0.0, y + 0.13, z + 0.07), 0.6, 0.6, 18, hex(0xc03038), hex(0xc03038));
                    }
                    for i in 0..6 {
                        b.ball(vec3(0.0, y + 0.68, -1.4 + i as f32 * 0.6), Vec3::splat(0.09), GOLD);
                    }
                },
                |b| {
                    // Jägerhut mit Feder
                    let felt = hex(0x2a5030);
                    b.tube_with(vec3(0.0, 1.0, -0.25), vec3(0.0, 1.1, -0.25), 1.3, 1.25, 20, felt, felt);
                    b.tube_with(vec3(0.0, 1.05, -0.25), vec3(0.0, 1.9, -0.2), 0.82, 0.5, 16, felt, felt);
                    b.tube_with(vec3(0.0, 1.12, -0.25), vec3(0.0, 1.3, -0.24), 0.84, 0.8, 16, hex(0xc03038), hex(0xc03038));
                    b.tube_with(vec3(0.75, 1.2, -0.3), vec3(1.15, 2.6, 0.1), 0.17, 0.02, 6, hex(0xf0f0e8), hex(0xffa040));
                },
            );
            rig
        }
        BossKind::Santa => {
            let s = Build { scale: 1.65, chest: 0.8, hip: 0.6, fur: 0x6a4630, dark: 0x3a2418, light: 0xf0ece4, neck: 0.7, eye: lamp(0xff3820, 3.4), ..build(Breed::Shepherd) };
            let mut rig = dog(r, s, false, CELL);
            let y = s.height;
            dress(
                r,
                &mut rig,
                |b| {
                    // Roter Mantel, Glöckchen und prall gefüllter Sack
                    let (red, white) = (hex(0xb81424), hex(0xf0f2fa));
                    b.tube_with(vec3(0.0, y + 0.05, -0.6), vec3(0.0, y + 0.08, 0.75), 0.86, 0.72, 20, red, red);
                    for (z, q) in [(-0.6f32, 0.88f32), (0.75, 0.75)] {
                        b.tube_with(vec3(0.0, y + 0.06, z - 0.09), vec3(0.0, y + 0.06, z + 0.09), q, q, 20, white, white);
                    }
                    b.ball(vec3(0.0, y + 1.15, 0.35), vec3(0.7, 0.75, 0.62), hex(0x7a5030));
                    b.tube_with(vec3(0.0, y + 1.75, 0.35), vec3(0.0, y + 2.1, 0.35), 0.2, 0.36, 10, hex(0x8a5c38), hex(0x8a5c38));
                    for (x, c) in [(-0.32f32, 0x30a040), (0.3, 0x3060d0), (0.0, 0xe0b030)] {
                        b.block(vec3(x, y + 2.05, 0.2 + x.abs() * 0.5), vec3(0.38, 0.38, 0.38), 0.03, hex(c));
                    }
                    for i in 0..7 {
                        let a = PI + (i as f32 + 0.5) / 7.0 * PI;
                        b.ball(vec3(a.cos() * 0.75, y + 0.35 + a.sin() * 0.45, -1.3), Vec3::splat(0.11), lamp(0xffd040, 1.4));
                    }
                },
                |b| {
                    santa_hat(b);
                    for x in [-1.0f32, 1.0] {
                        // Geweih durch die Mütze, weißer Bart
                        let bone = hex(0xc8a070);
                        b.tube(vec3(x * 0.6, 1.0, 0.0), vec3(x * 1.4, 1.9, 0.1), 0.12, 0.09, bone);
                        b.tube(vec3(x * 1.4, 1.9, 0.1), vec3(x * 1.3, 2.7, 0.0), 0.09, 0.03, bone);
                        b.tube(vec3(x * 1.4, 1.9, 0.1), vec3(x * 2.0, 2.3, 0.0), 0.08, 0.03, bone);
                        b.tube(vec3(x * 1.05, 1.5, 0.05), vec3(x * 1.6, 1.55, -0.2), 0.08, 0.03, bone);
                    }
                    for i in 0..7 {
                        let x = -0.6 + i as f32 * 0.2;
                        b.tube_with(vec3(x, -0.35, -0.9), vec3(x * 0.7, -1.4 + x.abs() * 0.7, -1.1), 0.24, 0.05, 7, hex(0xf0f2fa), hex(0xf0f2fa));
                    }
                },
            );
            rig
        }
        BossKind::Doctor => {
            let s = Build { scale: 1.55, fur: 0x9aa898, dark: 0x3c4840, light: 0xc8d4c4, chest: 0.6, ears: Ears::Hanging, eye: lamp(0xc0ff30, 4.0), ..build(Breed::Doberman) };
            let mut rig = dog(r, s, false, CELL);
            let y = s.height;
            dress(
                r,
                &mut rig,
                |b| {
                    // Fleckiger Kittel und Riesenspritzen
                    b.tube_with(vec3(0.0, y + 0.05, -0.75), vec3(0.0, y + 0.08, 0.85), 0.7, 0.56, 20, hex(0xb8c4b8), hex(0xa0aca0));
                    for (x, z) in [(0.5f32, -0.3f32), (-0.4, 0.2), (0.3, 0.5)] {
                        b.ball(vec3(x, y + 0.45, z), vec3(0.22, 0.12, 0.26), hex(0x4a6a28));
                    }
                    for x in [-1.0f32, 1.0] {
                        let (from, to) = (vec3(x * 0.75, y + 0.7, 0.5), vec3(x * 0.95, y + 1.5, -0.7));
                        let way = (to - from).normalize();
                        b.tube_with(from, to, 0.24, 0.24, 14, lamp(0x60ff40, 0.9), lamp(0x60ff40, 0.9));
                        b.tube_with(to, to + way * 0.16, 0.27, 0.27, 14, STEEL, STEEL);
                        b.tube_with(to + way * 0.16, to + way * 1.1, 0.045, 0.01, 6, STEEL, hex(0xf0f4ff));
                        b.tube_with(from - way * 0.6, from, 0.08, 0.08, 8, STEEL, STEEL);
                        b.tube_with(from - way * 0.66, from - way * 0.58, 0.26, 0.26, 12, STEEL, STEEL);
                    }
                },
                |b| {
                    // Stirnlampe und Maulkorb
                    hoop(b, vec3(0.0, 0.95, -0.3), 0.0, vec3(0.92, 1.0, 0.92), 0.1, |_| hex(0x2a3028));
                    b.tube_with(vec3(0.0, 1.1, -1.15), vec3(0.0, 1.12, -1.35), 0.36, 0.42, 14, STEEL, lamp(0xf0ffe0, 2.4));
                    for i in 0..4 {
                        let z = -1.3 - i as f32 * 0.45;
                        let q = 0.72 - i as f32 * 0.07;
                        hoop(b, vec3(0.0, -0.05, z), PI / 2.0, vec3(q, 1.0, q), 0.05, |_| STEEL);
                    }
                    for (_, d) in around(8) {
                        b.tube_with(vec3(d.x * 0.74, -0.05 + d.y * 0.74, -1.2), vec3(d.x * 0.5, -0.05 + d.y * 0.5, -2.75), 0.045, 0.045, 5, STEEL, STEEL);
                    }
                },
            );
            rig
        }
        BossKind::Nightmare => {
            let s = Build { scale: 1.95, chest: 0.72, hip: 0.6, head: 0.8, neck: 0.5, height: 1.0, fur: 0x2e1c40, dark: 0x140a1e, light: 0x5a3070, spikes: true, eye: lamp(0xff2848, 4.5), ..build(Breed::Pug) };
            let mut rig = dog(r, s, false, CELL);
            let y = s.height;
            dress(
                r,
                &mut rig,
                |b| {
                    // Augen überall, dazu Schattenranken
                    for i in 0..13 {
                        let a = i as f32 * 2.4;
                        let up = 0.2 + (i % 4) as f32 * 0.17;
                        let at = vec3(a.cos() * 0.68, y + up, -0.5 + i as f32 * 0.09);
                        b.ball(at, Vec3::splat(0.15), hex(0xe8dce8));
                        b.ball(at + vec3(a.cos() * 0.05, 0.04, -0.09), Vec3::splat(0.1), lamp([0xff3050, 0xc040ff, 0xffc030][i % 3], 2.6));
                    }
                    for i in 0..6 {
                        let x = if i % 2 == 0 { 1.0f32 } else { -1.0 };
                        let mut p = vec3(x * 0.45, y + 0.4, -0.3 + i as f32 * 0.16);
                        for j in 0..6 {
                            let q = p + vec3(x * (0.32 - j as f32 * 0.05), 0.2 + (j as f32 * 1.3 + i as f32).sin() * 0.14, 0.02);
                            let radius = 0.13 - j as f32 * 0.02;
                            b.tube_with(p, q, radius, radius - 0.02, 6, hex(0x22122e), lamp(0xa030f0, j as f32 * 0.35));
                            p = q;
                        }
                    }
                },
                |b| {
                    b.append(&hat(Area::Nightmare).expect("Dornen"), Vec3::ZERO);
                },
            );
            rig
        }
        _ => {
            // Baron Knochen
            let s = Build { scale: 1.65, chest: 0.34, hip: 0.26, neck: 0.85, head: 0.42, fur: 0xd8d0b8, dark: 0x8a8068, light: 0xe8e2d0, eye: lamp(0x50ff80, 4.5), ..build(Breed::Doberman) };
            let mut rig = dog(r, s, false, CELL);
            let y = s.height;
            dress(
                r,
                &mut rig,
                |b| {
                    let bone = hex(0xe4dcc4);
                    for i in 0..6 {
                        // Rippen und Wirbel
                        let z = -0.75 + i as f32 * 0.26;
                        let q = 0.62 - i as f32 * 0.045;
                        hoop(b, vec3(0.0, y - 0.05, z), PI / 2.0, vec3(q, 1.0, q * 1.05), 0.055, |_| bone);
                        b.ball(vec3(0.0, y + 0.52, z), vec3(0.12, 0.2, 0.1), bone);
                    }
                    b.ball(vec3(0.0, y - 0.05, -0.35), Vec3::splat(0.3), lamp(0x40ff70, 1.6));
                    for i in 0..9 {
                        // Zerschlissener Umhang
                        let x = -0.8 + i as f32 * 0.2;
                        let end = vec3(x * 1.9, y - 0.35 + (i % 3) as f32 * 0.22, 1.9);
                        b.quad([vec3(x - 0.11, y + 0.75, -0.6), vec3(x + 0.11, y + 0.75, -0.6), end + Vec3::X * 0.16, end - Vec3::X * 0.16], vec3(0.0, 0.9, 0.3), hex(if i % 2 == 0 { 0x6a1024 } else { 0x4a0a1a }));
                    }
                },
                |b| top_hat(b, lamp(0x50ff80, 1.2)),
            );
            rig
        }
    }
}
