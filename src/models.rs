//! Figuren und Gegenstände. Vorn ist -Z, die Füße stehen bei y = 0.
//! Figuren sind etwa dreifach groß gebaut und werden beim Zeichnen verkleinert.

use crate::gfx::{MeshId, Renderer};
use crate::mesh::*;
use crate::outfits;
use crate::sculpt::Clay;
use crate::track::{Area, BossKind, Breed, Weapon};
use crate::worlds;
use macroquad::math::{Mat4, Vec3, vec2, vec3};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

const STEEL: Color4 = hex(0x5c6470);
const DARK: Color4 = hex(0x20242d);
const BLACK: Color4 = hex(0x101218);
const CLAW: Color4 = hex(0xf2ead8);

pub struct CatRig {
    /// Einfarbig, getigert, gescheckt.
    pub body: [MeshId; 3],
    pub head: [MeshId; 3],
    pub leg: [MeshId; 3],
    pub tail: [MeshId; 3],
    pub gear: MeshId,
    pub guns: HashMap<Weapon, MeshId>,
}

pub const CAT_NECK: Vec3 = vec3(0.0, 1.9, -0.05);
pub const CAT_HIP: Vec3 = vec3(0.24, 0.95, 0.0);
pub const CAT_TAIL: Vec3 = vec3(0.0, 0.9, 0.36);
pub const CAT_SHOULDER: Vec3 = vec3(0.0, 1.55, -0.05);

/// Fellfarbe und Muster je Katzenart.
pub const COATS: [([f32; 3], usize); 6] = [
    ([0.95, 0.52, 0.2], 1),
    ([0.62, 0.64, 0.7], 1),
    ([0.2, 0.2, 0.25], 0),
    ([1.0, 0.93, 0.84], 2),
    ([0.8, 0.66, 0.5], 1),
    ([0.92, 0.92, 0.96], 0),
];

pub struct DogRig {
    pub body: MeshId,
    pub head: MeshId,
    pub leg: MeshId,
    pub tail: MeshId,
    /// Nur Bosse: Panzer, Hut und anderes Beiwerk am Rumpf.
    pub extra: Option<MeshId>,
    /// Vorder- und Hinterbeine, rechte Seite.
    pub hips: [Vec3; 2],
    pub heads: Vec<(Vec3, f32)>,
    pub rump: Vec3,
    pub scale: f32,
    /// Halbmesser des Kopfes, damit Hüte passen.
    pub head_size: f32,
    /// Nur Bosse: Kopfschmuck, gebaut für einen Kopf mit Halbmesser 1.
    pub hat: Option<MeshId>,
}

pub struct Models {
    pub cat: CatRig,
    pub dogs: HashMap<Breed, DogRig>,
    /// Kopfbedeckung der gewöhnlichen Hunde je Welt.
    pub hats: HashMap<Area, MeshId>,
    pub rollers: HashMap<Area, MeshId>,
    pub bosses: HashMap<BossKind, DogRig>,
    pub quad: MeshId,
    pub flat: MeshId,
    pub ball: MeshId,
    pub bolt: MeshId,
    pub yarn: MeshId,
    pub fishbone: MeshId,
    pub rocket: MeshId,
    pub gate: MeshId,
    pub panel: MeshId,
    pub crate_box: MeshId,
    pub vacuum: MeshId,
    pub brush: MeshId,
    pub saw_post: MeshId,
    pub saw_arm: MeshId,
    pub fish: MeshId,
    pub drone: MeshId,
    pub rotor: MeshId,
    pub shard: MeshId,
    pub icons: HashMap<Icon, MeshId>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Rate,
    Power,
    Shield,
    Cat,
}

fn offset(pivot: Vec3) -> Mat4 {
    Mat4::from_translation(-pivot)
}

/// Fellzeichnung: dunkle Streifen oder große Flecken.
fn coat(pattern: usize, p: Vec3, c: Color4) -> Color4 {
    match pattern {
        1 => {
            let wave = ((p.y * 9.0 + p.z * 5.0 + (p.x * 3.0).cos() * 1.2).sin() * 2.2).clamp(-1.0, 1.0);
            let back = if p.z > -0.25 { 1.0 } else { 0.35 };
            shade(c, 1.0 - 0.32 * back * (wave * 0.5 + 0.5))
        }
        2 => {
            let spot = (p.x * 2.6 + 1.3).sin() + (p.y * 2.9 + 0.4).sin() + (p.z * 2.3).cos();
            if spot > 0.75 {
                [0.75, 0.36, 0.14, c[3]]
            } else if spot < -0.7 {
                [0.12, 0.11, 0.13, c[3]]
            } else {
                c
            }
        }
        _ => c,
    }
}

fn cat(r: &mut Renderer) -> CatRig {
    const FUR: Color4 = tinted(0xffffff);
    const PALE: Color4 = tinted(0xfffaf2);
    let cell = 0.085;
    let body = std::array::from_fn(|p| {
        let mut clay = Clay::default();
        clay.ball([0.0, 1.02, 0.04], [0.5, 0.44, 0.44], FUR).ball([0.0, 1.55, -0.04], [0.42, 0.5, 0.36], FUR).ball([0.0, 1.35, -0.3], [0.26, 0.4, 0.16], PALE);
        r.add_mesh(&clay.bake(Vec3::ZERO, cell, |q, c| coat(p, q, c)))
    });
    let head = std::array::from_fn(|p| {
        let mut clay = Clay::default();
        clay.ball([0.0, 2.32, -0.1], [0.66, 0.54, 0.54], FUR)
            .balls([0.34, 2.18, -0.22], [0.3, 0.26, 0.3], FUR)
            .balls([0.13, 2.14, -0.58], [0.17, 0.13, 0.13], PALE)
            .limbs([0.38, 2.6, -0.08], [0.54, 3.16, -0.02], 0.25, 0.045, FUR);
        let baked = clay.bake(Vec3::ZERO, 0.075, |q, c| coat(p, q, c));
        let mut b = Builder::new();
        b.with(offset(CAT_NECK)).append(&baked, Vec3::ZERO);
        for s in [-1.0f32, 1.0] {
            // Ohrmuscheln, Augen, Schnurrhaare
            b.tube_with(vec3(s * 0.4, 2.68, -0.2), vec3(s * 0.52, 3.0, -0.12), 0.13, 0.02, 8, hex(0xe88a96), hex(0xe88a96));
            b.ball(vec3(s * 0.27, 2.36, -0.56), vec3(0.15, 0.17, 0.09), lamp(0x9dff5c, 0.7));
            b.ball(vec3(s * 0.27, 2.36, -0.64), vec3(0.045, 0.14, 0.03), BLACK);
            for k in 0..3 {
                let y = 2.18 - k as f32 * 0.06;
                b.tube_with(vec3(s * 0.22, y, -0.62), vec3(s * 0.85, y + 0.08 - k as f32 * 0.07, -0.5), 0.012, 0.004, 4, CLAW, CLAW);
            }
        }
        b.ball(vec3(0.0, 2.23, -0.72), vec3(0.07, 0.05, 0.05), hex(0xf07f90));
        // Leuchtendes Stirnband
        for i in 0..22 {
            let (a, c) = (i as f32 / 22.0 * TAU, (i + 1) as f32 / 22.0 * TAU);
            let ring = |t: f32| vec3(t.cos() * 0.655, 2.55 + 0.03 * t.sin(), -0.1 + t.sin() * 0.53) * vec3(0.94, 1.0, 0.98);
            b.tube_with(ring(a), ring(c), 0.052, 0.052, 6, lamp(0x18e0ff, 1.0), lamp(0x18e0ff, 1.0));
        }
        r.add_mesh(&b.finish())
    });
    let leg = std::array::from_fn(|p| {
        let mut clay = Clay::default();
        clay.limb([0.0, 0.92, 0.0], [0.0, 0.5, 0.03], 0.25, 0.17, FUR).limb([0.0, 0.5, 0.03], [0.0, 0.16, 0.0], 0.16, 0.13, FUR).ball([0.0, 0.1, -0.1], [0.17, 0.12, 0.25], PALE);
        r.add_mesh(&clay.bake(vec3(0.0, CAT_HIP.y, 0.0), cell, |q, c| coat(p, q, c)))
    });
    let tail = std::array::from_fn(|p| {
        let mut clay = Clay::default();
        let path = [[0.0, 0.9, 0.36], [0.0, 0.86, 0.85], [0.0, 1.15, 1.22], [0.0, 1.62, 1.28], [0.0, 2.02, 1.1], [0.0, 2.2, 0.92]];
        for (i, w) in path.windows(2).enumerate() {
            let r0 = 0.15 - i as f32 * 0.008;
            clay.limb(w[0], w[1], r0, r0 - 0.008, if i == 4 { PALE } else { FUR });
        }
        r.add_mesh(&clay.bake(CAT_TAIL, cell, |q, c| coat(p, q, c)))
    });
    let mut b = Builder::new();
    // Weste mit Leuchtstreifen und kleiner Rucksack
    b.ball_with(vec3(0.0, 1.52, -0.03), vec3(0.475, 0.42, 0.41), 14, |_| hex(0x2a3040));
    b.tube_with(vec3(0.0, 1.16, 0.0), vec3(0.0, 1.28, 0.0), 0.5, 0.5, 18, DARK, DARK);
    b.block(vec3(0.0, 1.55, 0.42), vec3(0.5, 0.52, 0.24), 0.07, hex(0x333b4d));
    for s in [-1.0f32, 1.0] {
        b.block(vec3(s * 0.13, 1.58, 0.55), vec3(0.08, 0.36, 0.05), 0.02, tint_lamp(1.3));
        b.block(vec3(s * 0.4, 1.72, 0.06), vec3(0.2, 0.14, 0.42), 0.06, hex(0x3b4458));
    }
    b.block(vec3(0.0, 1.22, 0.49), vec3(0.34, 0.06, 0.05), 0.02, tint_lamp(1.0));
    let gear = r.add_mesh(&b.finish());
    let guns = Weapon::ALL.into_iter().map(|w| (w, r.add_mesh(&gun(w)))).collect();
    CatRig { body, head, leg, tail, gear, guns }
}

/// Waffe samt Armen, bezogen auf die Schulter.
fn gun(weapon: Weapon) -> Geometry {
    let mut b = Builder::new();
    b.with(offset(CAT_SHOULDER));
    let sleeve = hex(0x2a3040);
    let paw = hex(0xefe6da);
    let grip = vec3(0.44, 1.42, -0.42);
    b.tube_with(vec3(0.42, 1.62, -0.02), vec3(0.56, 1.36, -0.12), 0.14, 0.12, 8, sleeve, sleeve);
    b.tube_with(vec3(0.56, 1.36, -0.12), grip, 0.12, 0.1, 8, sleeve, sleeve);
    b.tube_with(vec3(-0.42, 1.6, -0.05), vec3(-0.2, 1.34, -0.45), 0.13, 0.11, 8, sleeve, sleeve);
    b.tube_with(vec3(-0.2, 1.34, -0.45), vec3(0.3, 1.42, -0.8), 0.11, 0.1, 8, sleeve, sleeve);
    b.ball(grip, Vec3::splat(0.13), paw).ball(vec3(0.32, 1.42, -0.82), Vec3::splat(0.13), paw);
    let o = vec3(0.46, 1.56, 0.0);
    let at = |x: f32, y: f32, z: f32| o + vec3(x, y, z);
    b.block(at(0.0, 0.0, -0.45), vec3(0.24, 0.28, 0.75), 0.05, STEEL);
    b.block(at(0.0, -0.02, 0.06), vec3(0.18, 0.22, 0.36), 0.05, DARK);
    match weapon {
        Weapon::Yarn => {
            b.tube(at(0.0, 0.0, -0.8), at(0.0, 0.0, -1.35), 0.12, 0.17, DARK);
            b.ball(at(0.0, 0.26, -0.4), Vec3::splat(0.2), tint_lamp(0.9));
        }
        Weapon::Bones => {
            for i in 0..5 {
                let a = i as f32 / 5.0 * TAU;
                let d = vec3(a.cos() * 0.1, a.sin() * 0.1, 0.0);
                b.tube_with(at(0.0, 0.0, -0.8) + d, at(0.0, 0.0, -1.55) + d, 0.045, 0.045, 6, STEEL, tint_lamp(0.6));
            }
            b.tube(at(0.0, 0.0, -1.2), at(0.0, 0.0, -1.28), 0.18, 0.18, DARK);
            b.block(at(0.22, -0.05, -0.45), vec3(0.24, 0.3, 0.34), 0.05, hex(0x6b5528));
        }
        Weapon::Laser => {
            b.tube(at(0.0, 0.0, -0.8), at(0.0, 0.0, -1.5), 0.07, 0.05, STEEL);
            for i in 0..4 {
                let z = -0.9 - i as f32 * 0.14;
                b.tube_with(at(0.0, 0.0, z), at(0.0, 0.0, z - 0.05), 0.13, 0.13, 10, tint_lamp(1.6), tint_lamp(1.6));
            }
            b.tube(at(0.0, 0.2, -0.2), at(0.0, 0.2, -0.65), 0.06, 0.07, DARK);
        }
        Weapon::Rocket => {
            b.tube(at(0.0, 0.1, 0.35), at(0.0, 0.1, -1.2), 0.24, 0.24, hex(0x4d5a45));
            b.tube_with(at(0.0, 0.1, -1.2), at(0.0, 0.1, -1.3), 0.28, 0.28, 12, tint_lamp(0.9), tint_lamp(0.9));
            b.tube_with(at(0.0, 0.1, 0.3), at(0.0, 0.1, 0.42), 0.2, 0.28, 12, DARK, tint_lamp(0.5));
        }
        Weapon::Storm => {
            for s in [-1.0f32, 1.0] {
                b.tube(at(s * 0.1, 0.0, -0.8), at(s * 0.16, 0.0, -1.45), 0.05, 0.03, STEEL);
                b.ball(at(s * 0.16, 0.0, -1.47), Vec3::splat(0.07), tint_lamp(2.0));
            }
            b.ball(at(0.0, 0.0, -0.95), Vec3::splat(0.12), tint_lamp(2.2));
        }
    }
    b.block(at(0.0, 0.16, -0.3), vec3(0.06, 0.04, 0.4), 0.015, tint_lamp(1.2));
    b.finish()
}

#[derive(Clone, Copy, PartialEq)]
pub enum Ears {
    Up,
    Folded,
    Hanging,
}

/// Maße eines Hundes; daraus entstehen alle Rassen.
#[derive(Clone, Copy)]
pub struct Build {
    pub length: f32,
    pub height: f32,
    pub chest: f32,
    pub hip: f32,
    pub neck: f32,
    pub head: f32,
    pub snout: f32,
    pub ears: Ears,
    pub fur: u32,
    pub dark: u32,
    pub light: u32,
    pub scale: f32,
    pub spikes: bool,
    pub eye: Color4,
}

pub fn build(breed: Breed) -> Build {
    let base = Build {
        length: 1.7,
        height: 1.35,
        chest: 0.52,
        hip: 0.42,
        neck: 0.55,
        head: 0.42,
        snout: 0.6,
        ears: Ears::Up,
        fur: 0x8a5a30,
        dark: 0x1d1714,
        light: 0xb98a55,
        scale: 0.46,
        spikes: false,
        eye: lamp(0xff3a12, 2.2),
    };
    match breed {
        Breed::Shepherd => base,
        Breed::Pug => Build {
            length: 1.1,
            height: 0.85,
            chest: 0.5,
            hip: 0.46,
            neck: 0.3,
            head: 0.52,
            snout: 0.2,
            ears: Ears::Folded,
            fur: 0xc9a478,
            dark: 0x1c1512,
            light: 0xd8bb92,
            scale: 0.42,
            ..base
        },
        Breed::Greyhound => Build {
            length: 1.9,
            height: 1.6,
            chest: 0.44,
            hip: 0.32,
            neck: 0.7,
            head: 0.31,
            snout: 0.75,
            ears: Ears::Folded,
            fur: 0x6a7180,
            dark: 0x2a2e38,
            light: 0xa9b0bd,
            scale: 0.44,
            eye: lamp(0xffb020, 2.2),
            ..base
        },
        Breed::Bulldog => Build {
            length: 1.5,
            height: 1.0,
            chest: 0.86,
            hip: 0.6,
            neck: 0.35,
            head: 0.66,
            snout: 0.32,
            ears: Ears::Folded,
            fur: 0x9c8f84,
            dark: 0x3a2f2b,
            light: 0xd9d0c6,
            scale: 0.72,
            spikes: true,
            ..base
        },
        Breed::Doberman => Build {
            length: 1.75,
            height: 1.55,
            chest: 0.55,
            hip: 0.4,
            neck: 0.72,
            head: 0.38,
            snout: 0.72,
            fur: 0x1f1c20,
            dark: 0x0d0c10,
            light: 0x8a4a20,
            scale: 0.52,
            spikes: true,
            ..base
        },
    }
}

fn ring(b: &mut Builder, center: Vec3, tilt: f32, radius: f32, thick: f32, color: Color4, spikes: bool, tag: Color4) {
    let turn = Mat4::from_rotation_x(tilt);
    let n = 16;
    let at = |i: usize, r: f32| {
        let a = i as f32 / n as f32 * TAU;
        center + turn.transform_vector3(vec3(a.cos() * r, a.sin() * r, 0.0))
    };
    for i in 0..n {
        b.tube_with(at(i, radius), at(i + 1, radius), thick, thick, 6, color, color);
        if spikes && i % 2 == 0 {
            b.tube_with(at(i, radius), at(i, radius + thick * 3.4), thick * 0.8, 0.0, 6, STEEL, hex(0xc8d0dc));
        }
    }
    b.ball(center + turn.transform_vector3(vec3(0.0, -radius - thick, -thick)), Vec3::splat(thick * 1.3), tag);
}

/// `hot` legt glühende Risse ins Fell.
pub fn dog(r: &mut Renderer, s: Build, hot: bool, cell: f32) -> DogRig {
    let (fur, dark, light) = (hex(s.fur), hex(s.dark), hex(s.light));
    let half = s.length / 2.0;
    let paint = move |p: Vec3, c: Color4| -> Color4 {
        if hot {
            let crack = ((p.x * 3.1 + p.y * 2.3).sin() + (p.y * 4.1 - p.z * 2.7).sin() + (p.z * 3.7 + p.x * 2.0).cos()).abs();
            if crack < 0.17 {
                return lamp(0xff5210, 2.6 * (1.0 - crack / 0.17));
            }
        }
        let grain = ((p.x * 23.0).sin() * (p.y * 19.0).sin() * (p.z * 21.0).sin()) * 0.08;
        shade(c, 1.0 + grain)
    };
    let mut clay = Clay::default();
    let y = s.height;
    clay.ball([0.0, y, -half * 0.72], [s.chest, s.chest * 1.08, s.chest * 1.1], fur)
        .ball([0.0, y + 0.04, half * 0.75], [s.hip, s.hip, s.hip * 1.1], fur)
        .limb([0.0, y + 0.05, -half * 0.6], [0.0, y + 0.08, half * 0.7], s.chest * 0.85, s.hip * 0.9, fur)
        .limb([0.0, y + s.chest * 0.62, -half * 0.55], [0.0, y + s.hip * 0.75, half * 0.7], 0.16, 0.13, dark)
        .ball([0.0, y - s.chest * 0.45, -half * 0.8], [s.chest * 0.6, s.chest * 0.6, s.chest * 0.7], light)
        .limb([0.0, y + 0.15, -half * 0.8], [0.0, y + s.neck, -half - 0.32], s.chest * 0.66, s.head * 0.78, fur);
    let body = {
        let baked = clay.bake(vec3(0.0, y, 0.0), cell, paint);
        let mut b = Builder::new();
        b.append(&baked, Vec3::ZERO);
        let collar = vec3(0.0, s.neck * 0.62, -half - 0.12);
        ring(&mut b, collar, -0.75, s.chest * 0.45 + s.head * 0.42, 0.075, hex(0x7a1018), s.spikes, lamp(0xffb040, 1.0));
        r.add_mesh(&b.finish())
    };

    let k = s.head;
    let mut clay = Clay::default();
    clay.ball([0.0, k * 0.35, -k * 0.35], [k, k * 0.88, k * 0.95], fur)
        .limb([0.0, k * 0.12, -k * 0.8], [0.0, 0.0, -k * 0.9 - s.snout], k * 0.56, k * 0.4, if s.snout < 0.4 { dark } else { light })
        .limb([0.0, -k * 0.3, -k * 0.4], [0.0, -k * 0.5, -k * 0.75 - s.snout * 0.85], k * 0.4, k * 0.26, dark)
        .balls([k * 0.42, k * 0.72, -k * 0.95], [k * 0.26, k * 0.13, k * 0.18], dark);
    match s.ears {
        Ears::Up => clay.limbs([k * 0.55, k * 0.9, -k * 0.1], [k * 0.72, k * 2.05, 0.0], k * 0.32, 0.03, dark),
        Ears::Folded => clay.limbs([k * 0.7, k * 0.95, -k * 0.2], [k * 1.12, k * 0.55, -k * 0.5], k * 0.24, k * 0.12, dark),
        Ears::Hanging => clay.limbs([k * 0.85, k * 0.8, 0.0], [k * 1.35, -k * 0.6, -k * 0.1], k * 0.42, k * 0.55, dark),
    };
    let head = {
        let baked = clay.bake(Vec3::ZERO, cell * 0.8, paint);
        let mut b = Builder::new();
        b.append(&baked, Vec3::ZERO);
        let tip = -k * 0.9 - s.snout;
        b.ball(vec3(0.0, k * 0.16, tip - k * 0.32), vec3(k * 0.22, k * 0.16, k * 0.14), BLACK);
        for side in [-1.0f32, 1.0] {
            b.ball(vec3(side * k * 0.44, k * 0.52, -k * 1.1), vec3(k * 0.2, k * 0.15, k * 0.13), s.eye);
            // Zähne
            for i in 0..4 {
                let z = tip * 0.98 + i as f32 * s.snout.max(0.3) * 0.22;
                let x = side * k * (0.26 + i as f32 * 0.04);
                let long = k * if i == 0 { 0.42 } else { 0.24 };
                b.tube_with(vec3(x, -k * 0.12, z), vec3(x, -k * 0.12 - long, z - 0.02), k * 0.085, 0.0, 5, CLAW, CLAW);
            }
        }
        r.add_mesh(&b.finish())
    };

    let mut clay = Clay::default();
    let thick = s.chest * 0.34;
    clay.limb([0.0, s.height, 0.0], [0.0, s.height * 0.5, 0.06], thick, thick * 0.66, fur)
        .limb([0.0, s.height * 0.5, 0.06], [0.0, 0.14, 0.0], thick * 0.62, thick * 0.5, light)
        .ball([0.0, 0.1, -0.08], [thick * 0.72, 0.11, thick * 0.95], dark);
    let leg = r.add_mesh(&clay.bake(vec3(0.0, s.height, 0.0), cell, paint));
    let mut clay = Clay::default();
    let long = if s.snout < 0.4 { 0.35 } else { 0.95 };
    clay.limb([0.0, 0.0, 0.0], [0.0, 0.28, long * 0.6], 0.12, 0.1, fur).limb([0.0, 0.28, long * 0.6], [0.0, 0.7, long], 0.1, 0.05, dark);
    let tail = r.add_mesh(&clay.bake(Vec3::ZERO, cell, paint));
    DogRig {
        body,
        head,
        leg,
        tail,
        extra: None,
        hips: [vec3(s.chest * 0.62, s.height, -half * 0.75), vec3(s.hip * 0.72, s.height, half * 0.8)],
        heads: vec![(vec3(0.0, s.height + s.neck, -half - 0.36), 0.0)],
        rump: vec3(0.0, s.height + 0.15, half + s.hip * 0.7),
        scale: s.scale,
        head_size: s.head,
        hat: None,
    }
}

fn boss(r: &mut Renderer, kind: BossKind) -> DogRig {
    let cell = 0.06;
    match kind {
        BossKind::Alpha => {
            let s = Build { scale: 1.3, chest: 0.66, eye: lamp(0xff2010, 3.5), ..build(Breed::Doberman) };
            let mut rig = dog(r, s, false, cell);
            let mut b = Builder::new();
            // Rückenpanzer mit Stacheln
            for i in 0..5 {
                let z = -0.7 + i as f32 * 0.34;
                b.block(vec3(0.0, s.height + 0.5, z), vec3(0.8 - i as f32 * 0.06, 0.16, 0.3), 0.05, hex(0x3a404c));
                b.tube_with(vec3(0.0, s.height + 0.55, z), vec3(0.0, s.height + 1.02, z + 0.12), 0.1, 0.0, 6, STEEL, hex(0xd8e0ec));
                b.block(vec3(0.0, s.height + 0.56, z + 0.15), vec3(0.6, 0.04, 0.04), 0.01, lamp(0xff2a10, 2.0));
            }
            rig.extra = Some(r.add_mesh(&b.finish()));
            rig
        }
        BossKind::Bruno => {
            let s = Build { scale: 1.75, eye: lamp(0xff5a10, 3.5), fur: 0x8d7a6c, ..build(Breed::Bulldog) };
            let mut rig = dog(r, s, false, cell);
            let mut b = Builder::new();
            // Räumschild vor der Brust, Panzerplatten, Auspuffrohre
            let y = s.height;
            b.block(vec3(0.0, y - 0.32, -1.72), vec3(2.6, 0.85, 0.12), 0.05, hex(0xc88a10));
            for i in 0..6 {
                b.block(vec3(-1.08 + i as f32 * 0.43, y - 0.32, -1.79), vec3(0.17, 0.8, 0.03), 0.01, BLACK);
                b.tube_with(vec3(-1.1 + i as f32 * 0.44, y - 0.72, -1.76), vec3(-1.1 + i as f32 * 0.44, y - 0.86, -2.05), 0.09, 0.02, 6, STEEL, CLAW);
            }
            for x in [-0.7f32, 0.7] {
                b.tube(vec3(x, y - 0.2, -1.66), vec3(x, y + 0.1, -0.5), 0.07, 0.07, STEEL);
                b.tube(vec3(x * 0.6, y + 0.55, 0.4), vec3(x * 0.75, y + 1.5, 0.75), 0.12, 0.15, STEEL);
                b.ball(vec3(x * 0.75, y + 1.5, 0.75), Vec3::splat(0.12), lamp(0xff7020, 2.5));
            }
            b.block(vec3(0.0, y + 0.72, -0.1), vec3(1.3, 0.2, 1.3), 0.08, hex(0x4b515e));
            b.block(vec3(0.0, y + 0.84, -0.1), vec3(1.0, 0.04, 0.1), 0.01, lamp(0xffb020, 2.0));
            rig.extra = Some(r.add_mesh(&b.finish()));
            rig
        }
        BossKind::Robot => robot(r),
        BossKind::Poodle => {
            let s = Build {
                scale: 1.45,
                fur: 0xd86aa8,
                dark: 0x7a2a68,
                light: 0xf4a8d0,
                ears: Ears::Hanging,
                neck: 0.85,
                chest: 0.5,
                hip: 0.34,
                eye: lamp(0xffe040, 3.0),
                spikes: true,
                ..build(Breed::Shepherd)
            };
            let mut rig = dog(r, s, false, cell);
            let puff = |b: &mut Builder, c: Vec3, radius: f32| {
                for i in 0..26 {
                    let y = 1.0 - (i as f32 + 0.5) / 13.0;
                    let a = i as f32 * 2.4;
                    let d = vec3(a.cos() * (1.0 - y * y).sqrt(), y, a.sin() * (1.0 - y * y).sqrt());
                    b.ball_with(c + d * radius * 0.72, Vec3::splat(radius * 0.42), 7, |u| mix(hex(0xc04f94), hex(0xffb4dc), u.y * 0.5 + 0.5));
                }
            };
            let mut b = Builder::new();
            let y = s.height;
            puff(&mut b, vec3(0.0, y + 0.1, -0.62), 0.92);
            puff(&mut b, vec3(0.0, y + 0.1, 0.78), 0.55);
            puff(&mut b, vec3(0.0, y + 0.95, 1.75), 0.36);
            // Zylinder auf hoher Frisur
            let top = rig.heads[0].0 + vec3(0.0, 0.62, 0.12);
            puff(&mut b, top, 0.52);
            b.tube_with(top + vec3(0.0, 0.42, 0.0), top + vec3(0.06, 0.48, 0.0), 0.62, 0.62, 18, BLACK, BLACK);
            b.tube_with(top + vec3(0.03, 0.45, 0.0), top + vec3(0.12, 1.15, 0.0), 0.38, 0.44, 18, BLACK, BLACK);
            b.tube_with(top + vec3(0.04, 0.5, 0.0), top + vec3(0.06, 0.64, 0.0), 0.4, 0.41, 18, lamp(0xff2060, 1.8), lamp(0xff2060, 1.8));
            rig.extra = Some(r.add_mesh(&b.finish()));
            rig
        }
        BossKind::Cerberus => {
            let s = Build { scale: 1.65, chest: 0.8, hip: 0.55, fur: 0x1a1214, dark: 0x0c0809, light: 0x3a1a12, eye: lamp(0xffc020, 4.0), ..build(Breed::Doberman) };
            let mut rig = dog(r, s, true, cell);
            let (middle, _) = rig.heads[0];
            rig.heads.push((middle + vec3(0.82, -0.12, 0.2), -0.42));
            rig.heads.push((middle + vec3(-0.82, -0.12, 0.2), 0.42));
            let mut clay = Clay::default();
            let y = s.height;
            clay.limbs([0.3, y + 0.2, -0.65], [0.8, y + s.neck - 0.12, -0.95], 0.46, 0.32, hex(s.fur));
            let mut b = Builder::new();
            b.append(&clay.bake(Vec3::ZERO, cell, |_, c| c), Vec3::ZERO);
            for i in 0..7 {
                // Flammenkamm
                let z = -0.8 + i as f32 * 0.27;
                b.tube_with(vec3(0.0, y + 0.55, z), vec3(0.0, y + 1.15 - i as f32 * 0.04, z + 0.28), 0.13, 0.0, 6, lamp(0xff4a08, 2.0), lamp(0xffd040, 3.0));
            }
            rig.extra = Some(r.add_mesh(&b.finish()));
            rig
        }
        _ => outfits::boss(r, kind),
    }
}

fn robot(r: &mut Renderer) -> DogRig {
    let red = lamp(0xff1a10, 3.2);
    let cyan = lamp(0x30d8ff, 1.8);
    let plate = hex(0x8b95a5);
    let mut b = Builder::new();
    b.block(vec3(0.0, 0.0, -0.55), vec3(1.3, 0.95, 1.0), 0.14, plate);
    b.block(vec3(0.0, 0.02, 0.55), vec3(1.0, 0.75, 1.1), 0.12, STEEL);
    b.block(vec3(0.0, 0.0, 0.0), vec3(0.8, 0.6, 0.6), 0.05, DARK);
    for i in 0..4 {
        b.block(vec3(0.0, 0.4, 0.2 + i as f32 * 0.24), vec3(0.7, 0.08, 0.08), 0.02, cyan);
    }
    b.tube(vec3(0.0, 0.2, -0.9), vec3(0.0, 0.8, -1.35), 0.28, 0.24, DARK);
    b.block(vec3(0.0, 0.0, -1.07), vec3(0.5, 0.3, 0.08), 0.03, red);
    let body = r.add_mesh(&b.finish());
    let mut b = Builder::new();
    b.block(vec3(0.0, 0.25, -0.25), vec3(0.95, 0.75, 0.85), 0.12, plate);
    b.block(vec3(0.0, 0.08, -0.95), vec3(0.62, 0.34, 0.75), 0.08, STEEL);
    b.block(vec3(0.0, -0.26, -0.85), vec3(0.54, 0.14, 0.8), 0.04, DARK);
    b.block(vec3(0.0, 0.38, -0.69), vec3(0.8, 0.16, 0.06), 0.02, red);
    b.ball(vec3(0.0, 0.18, -1.33), Vec3::splat(0.1), BLACK);
    for s in [-1.0f32, 1.0] {
        b.tube_with(vec3(s * 0.36, 0.6, -0.1), vec3(s * 0.46, 1.3, 0.05), 0.16, 0.02, 4, STEEL, plate);
        b.ball(vec3(s * 0.46, 1.3, 0.05), Vec3::splat(0.05), red);
        for i in 0..4 {
            b.tube_with(vec3(s * 0.24, -0.08, -1.25 + i as f32 * 0.18), vec3(s * 0.24, -0.26, -1.25 + i as f32 * 0.18), 0.05, 0.0, 4, CLAW, CLAW);
        }
    }
    let head = r.add_mesh(&b.finish());
    let mut b = Builder::new();
    b.ball(Vec3::ZERO, Vec3::splat(0.26), DARK);
    b.block(vec3(0.0, -0.36, 0.08), vec3(0.3, 0.7, 0.36), 0.07, plate);
    b.ball(vec3(0.0, -0.74, 0.14), Vec3::splat(0.17), cyan);
    b.block(vec3(0.0, -1.12, 0.02), vec3(0.22, 0.7, 0.24), 0.05, STEEL);
    b.block(vec3(0.0, -1.46, -0.08), vec3(0.36, 0.16, 0.5), 0.05, DARK);
    let leg = r.add_mesh(&b.finish());
    let mut b = Builder::new();
    for i in 0..5 {
        let f = i as f32;
        b.ball(vec3(0.0, f * 0.17, f * 0.2), Vec3::splat(0.13 - f * 0.012), if i % 2 == 0 { STEEL } else { DARK });
    }
    b.ball(vec3(0.0, 0.88, 1.02), Vec3::splat(0.11), red);
    let tail = r.add_mesh(&b.finish());
    let mut b = Builder::new();
    // Raketenwerfer auf den Schultern
    for s in [-1.0f32, 1.0] {
        b.block(vec3(s * 0.78, 2.25, -0.4), vec3(0.5, 0.44, 0.9), 0.06, hex(0x4a5260));
        for (x, y) in [(-0.11, -0.1), (0.11, -0.1), (-0.11, 0.1), (0.11, 0.1)] {
            b.tube_with(vec3(s * 0.78 + x, 2.25 + y, -0.8), vec3(s * 0.78 + x, 2.25 + y, -0.9), 0.08, 0.08, 8, BLACK, lamp(0xff6a10, 1.8));
        }
    }
    let extra = Some(r.add_mesh(&b.finish()));
    DogRig {
        body,
        head,
        leg,
        tail,
        extra,
        hips: [vec3(0.62, 1.56, -0.7), vec3(0.52, 1.56, 0.8)],
        heads: vec![(vec3(0.0, 2.45, -1.35), 0.0)],
        rump: vec3(0.0, 1.8, 1.1),
        scale: 1.4,
        head_size: 0.5,
        hat: None,
    }
}

fn quad(up: Vec3, normal_is_uv: bool) -> Geometry {
    let mut g = Geometry::default();
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = vec3(x, 0.0, 0.0) + up * y;
        g.vertices.push(Vertex { pos: p.into(), normal: if normal_is_uv { [x, y, 0.0] } else { [0.0, 1.0, 0.0] }, color: tinted(0xffffff) });
    }
    g.indices.extend([0, 1, 2, 0, 2, 3]);
    g
}

fn fishbone() -> Geometry {
    let bone = tint_lamp(1.6);
    let mut b = Builder::new();
    b.tube_with(vec3(0.0, 0.0, 0.5), vec3(0.0, 0.0, -0.4), 0.05, 0.05, 5, bone, bone);
    b.tube_with(vec3(0.0, 0.0, -0.35), vec3(0.0, 0.0, -0.75), 0.19, 0.0, 6, bone, bone);
    for i in 0..3 {
        let z = 0.25 - i as f32 * 0.22;
        b.tube_with(vec3(-0.22, 0.0, z + 0.08), vec3(0.22, 0.0, z + 0.08), 0.035, 0.035, 4, bone, bone);
    }
    b.finish()
}

fn fish_shape(b: &mut Builder, body: Color4, fin: Color4) {
    b.ball_with(Vec3::ZERO, vec3(0.13, 0.24, 0.44), 12, |u| shade(body, 0.8 + 0.3 * u.y));
    for s in [-1.0f32, 1.0] {
        b.tube_with(vec3(0.0, 0.0, 0.36), vec3(0.0, s * 0.24, 0.68), 0.09, 0.03, 6, fin, fin);
        b.ball(vec3(s * 0.1, 0.06, -0.26), Vec3::splat(0.05), BLACK);
    }
    b.tube_with(vec3(0.0, 0.16, 0.06), vec3(0.0, 0.36, 0.2), 0.08, 0.02, 6, fin, fin);
}

fn vacuum() -> Geometry {
    let mut b = Builder::new();
    b.tube_with(vec3(0.0, 0.08, 0.0), vec3(0.0, 0.34, 0.0), 0.8, 0.78, 28, hex(0x20242e), hex(0x343b4a));
    b.tube_with(vec3(0.0, 0.34, 0.0), vec3(0.0, 0.42, 0.0), 0.78, 0.66, 28, hex(0x49536a), hex(0x3a4356));
    b.tube_with(vec3(0.0, 0.42, 0.0), vec3(0.0, 0.62, 0.0), 0.24, 0.2, 16, DARK, STEEL);
    b.tube_with(vec3(0.0, 0.5, 0.0), vec3(0.0, 0.57, 0.0), 0.25, 0.25, 16, lamp(0xff1a10, 3.0), lamp(0xff1a10, 3.0));
    // Fauchendes Maul voller Borsten, in alle Richtungen gefährlich
    for i in 0..24 {
        let a = i as f32 / 24.0 * TAU;
        let d = vec3(a.cos(), 0.0, a.sin());
        b.tube_with(d * 0.76 + Vec3::Y * 0.16, d * 0.98 + Vec3::Y * 0.1, 0.055, 0.0, 5, STEEL, hex(0xe8eef8));
    }
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU;
        b.ball(vec3(a.cos() * 0.5, 0.42, a.sin() * 0.5), vec3(0.07, 0.04, 0.07), lamp(0xffa020, 2.0));
    }
    b.finish()
}

fn crate_box() -> Geometry {
    let mut b = Builder::new();
    b.block(vec3(0.0, 0.8, 0.0), vec3(1.6, 1.6, 1.4), 0.06, hex(0x39322c));
    for s in [-1.0f32, 1.0] {
        for t in [-1.0f32, 1.0] {
            b.block(vec3(s * 0.76, 0.8, t * 0.66), vec3(0.18, 1.68, 0.18), 0.04, STEEL);
            b.block(vec3(0.0, 0.8 + s * 0.76, t * 0.68), vec3(1.6, 0.16, 0.12), 0.03, STEEL);
        }
        b.tube_with(vec3(-0.66, 0.8 - s * 0.6, 0.73), vec3(0.66, 0.8 + s * 0.6, 0.73), 0.05, 0.05, 6, tint_lamp(1.2), tint_lamp(1.2));
        b.block(vec3(s * 0.82, 0.8, 0.0), vec3(0.04, 0.1, 1.1), 0.01, tint_lamp(1.2));
    }
    b.finish()
}

fn gate() -> Geometry {
    // Pfosten einer Torhälfte, Breite 1
    let mut b = Builder::new();
    for s in [-1.0f32, 1.0] {
        b.block(vec3(s * 2.05, 1.7, 0.0), vec3(0.2, 3.4, 0.3), 0.05, hex(0x2a303c));
        b.block(vec3(s * 2.05, 1.7, 0.16), vec3(0.07, 3.1, 0.04), 0.01, tint_lamp(2.0));
        b.block(vec3(s * 2.05, 0.12, 0.0), vec3(0.42, 0.24, 0.6), 0.05, STEEL);
        b.tube_with(vec3(s * 2.05, 3.35, 0.0), vec3(s * 2.18, 3.85, 0.0), 0.16, 0.0, 6, hex(0x2a303c), tint_lamp(1.5));
        b.tube_with(vec3(s * 2.05, 3.35, 0.0), vec3(s * 1.92, 3.85, 0.0), 0.16, 0.0, 6, hex(0x2a303c), tint_lamp(1.5));
    }
    b.block(vec3(0.0, 3.35, 0.0), vec3(4.1, 0.2, 0.26), 0.05, hex(0x2a303c));
    b.block(vec3(0.0, 3.35, 0.14), vec3(3.9, 0.07, 0.04), 0.01, tint_lamp(2.0));
    b.finish()
}

fn icon(kind: Icon) -> Geometry {
    let glow = tint_lamp(2.2);
    let mut b = Builder::new();
    let mut path = |points: &[(f32, f32)]| {
        for w in points.windows(2) {
            let p = |(x, y): (f32, f32)| vec3(x, y, 0.0);
            b.tube_with(p(w[0]), p(w[1]), 0.07, 0.07, 6, glow, glow);
            b.ball_with(p(w[1]), Vec3::splat(0.072), 5, |_| glow);
        }
    };
    match kind {
        Icon::Rate => {
            for y in [-0.45f32, 0.0, 0.45] {
                path(&[(-0.5, y - 0.2), (0.0, y + 0.25), (0.5, y - 0.2)]);
            }
        }
        Icon::Power => {
            for x in [-0.45f32, 0.0, 0.45] {
                path(&[(x + 0.22, 0.7), (x + 0.1, 0.1), (x - 0.22, -0.7)]);
            }
        }
        Icon::Shield => path(&[(0.0, 0.75), (0.6, 0.5), (0.55, -0.1), (0.0, -0.75), (-0.55, -0.1), (-0.6, 0.5), (0.0, 0.75)]),
        Icon::Cat => path(&[(-0.6, 0.75), (-0.62, -0.2), (-0.3, -0.62), (0.3, -0.62), (0.62, -0.2), (0.6, 0.75), (0.25, 0.4), (-0.25, 0.4), (-0.6, 0.75)]),
    }
    b.finish()
}

impl Models {
    pub fn new(r: &mut Renderer) -> Models {
        let cat = cat(r);
        let dogs = Breed::ALL.into_iter().map(|b| (b, dog(r, build(b), false, 0.095))).collect();
        let bosses = std::iter::once(BossKind::Alpha)
            .chain(Area::ALL.into_iter().map(Area::boss))
            .map(|k| (k, boss(r, k)))
            .collect();
        let hats = Area::ALL.into_iter().filter_map(|a| outfits::hat(a).map(|g| (a, r.add_mesh(&g)))).collect();
        let rollers = Area::ALL.into_iter().map(|a| (a, r.add_mesh(&worlds::roller(a)))).collect();
        let make = |r: &mut Renderer, f: &dyn Fn(&mut Builder)| {
            let mut b = Builder::new();
            f(&mut b);
            r.add_mesh(&b.finish())
        };
        let white = tinted(0xffffff);
        let ball = make(r, &|b| {
            b.ball_with(Vec3::ZERO, Vec3::ONE, 18, |_| white);
        });
        let bolt = make(r, &|b| {
            b.ball_with(Vec3::ZERO, vec3(0.06, 0.06, 0.75), 6, |_| white);
        });
        let yarn = make(r, &|b| {
            b.ball_with(Vec3::ZERO, Vec3::splat(0.17), 8, |_| white);
            for i in 0..3 {
                let turn = Mat4::from_rotation_y(i as f32 * 1.1) * Mat4::from_rotation_x(i as f32 * 0.8);
                for k in 0..10 {
                    let p = |k: i32| {
                        let a = k as f32 / 10.0 * TAU;
                        turn.transform_vector3(vec3(a.cos(), a.sin(), 0.0) * 0.18)
                    };
                    b.tube_with(p(k), p(k + 1), 0.025, 0.025, 4, shade(white, 0.6), shade(white, 0.6));
                }
            }
        });
        let rocket = make(r, &|b| {
            b.with(Mat4::from_scale(Vec3::splat(0.62)));
            fish_shape(b, hex(0x9fb4c8), hex(0x5f7890));
            b.reset();
            b.ball(vec3(0.0, 0.0, 0.42), Vec3::splat(0.1), lamp(0xffa030, 4.0));
        });
        let brush = make(r, &|b| {
            for i in 0..3 {
                let a = i as f32 / 3.0 * TAU;
                b.block(vec3(a.cos() * 0.16, 0.0, a.sin() * 0.16), vec3(0.1, 0.05, 0.1), 0.02, lamp(0xffc040, 1.6));
            }
        });
        let saw_post = make(r, &|b| {
            b.tube_with(Vec3::ZERO, vec3(0.0, 0.75, 0.0), 0.42, 0.26, 14, hex(0x2c313c), STEEL);
            b.tube_with(vec3(0.0, 0.7, 0.0), vec3(0.0, 0.86, 0.0), 0.2, 0.2, 14, lamp(0xff2010, 2.6), lamp(0xff2010, 2.6));
        });
        let saw_arm = make(r, &|b| {
            b.block(vec3(0.0, 0.48, 0.0), vec3(crate::sim::SAW * 2.0, 0.13, 0.26), 0.04, STEEL);
            for s in [-1.0f32, 1.0] {
                let c = vec3(s * (crate::sim::SAW - 0.35), 0.48, 0.0);
                b.tube_with(c - Vec3::Y * 0.03, c + Vec3::Y * 0.03, 0.42, 0.42, 20, hex(0xaab4c4), hex(0xaab4c4));
                for i in 0..14 {
                    let a = i as f32 / 14.0 * TAU;
                    let d = vec3(a.cos(), 0.0, a.sin());
                    b.tube_with(c + d * 0.4, c + (d + vec3(-d.z, 0.0, d.x) * 0.3) * 0.52, 0.07, 0.0, 4, hex(0xaab4c4), hex(0xf0f4ff));
                }
                b.ball(c + Vec3::Y * 0.05, Vec3::splat(0.1), lamp(0xff3010, 2.6));
            }
        });
        let fish = make(r, &|b| fish_shape(b, lamp(0xffb428, 0.35), lamp(0xff7a18, 0.5)));
        let drone = make(r, &|b| {
            b.ball(Vec3::ZERO, vec3(0.24, 0.16, 0.3), hex(0x39435a));
            b.ball(vec3(0.0, -0.02, -0.24), Vec3::splat(0.1), lamp(0x40c8ff, 2.6));
            b.tube(vec3(0.0, -0.14, -0.05), vec3(0.0, -0.14, -0.5), 0.05, 0.04, STEEL);
            for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                b.tube(Vec3::ZERO, vec3(x * 0.34, 0.06, z * 0.34), 0.035, 0.03, STEEL);
                b.ball(vec3(x * 0.34, 0.03, z * 0.34), Vec3::splat(0.055), lamp(0x40c8ff, 1.8));
            }
            // Katzenohren
            for s in [-1.0f32, 1.0] {
                b.tube_with(vec3(s * 0.12, 0.1, -0.06), vec3(s * 0.17, 0.3, -0.04), 0.075, 0.01, 6, hex(0x39435a), hex(0x39435a));
            }
        });
        let rotor = make(r, &|b| {
            b.block(Vec3::ZERO, vec3(0.42, 0.012, 0.045), 0.005, hex(0x8a94a8));
        });
        let shard = make(r, &|b| {
            b.block(Vec3::ZERO, vec3(0.3, 0.09, 0.2), 0.02, white);
        });
        let icons = [Icon::Rate, Icon::Power, Icon::Shield, Icon::Cat].into_iter().map(|i| (i, r.add_mesh(&icon(i)))).collect();
        Models {
            cat,
            dogs,
            hats,
            rollers,
            bosses,
            quad: r.add_mesh(&quad(Vec3::Y, true)),
            flat: r.add_mesh(&quad(Vec3::NEG_Z, true)),
            ball,
            bolt,
            yarn,
            fishbone: r.add_mesh(&fishbone()),
            rocket,
            gate: r.add_mesh(&gate()),
            panel: r.add_mesh(&quad(Vec3::Y, true)),
            crate_box: r.add_mesh(&crate_box()),
            vacuum: r.add_mesh(&vacuum()),
            brush,
            saw_post,
            saw_arm,
            fish,
            drone,
            rotor,
            shard,
            icons,
        }
    }
}

/// Boden als feines Raster, damit er der Krümmung folgt.
pub fn ground_mesh() -> Geometry {
    let mut g = Geometry::default();
    let columns: Vec<f32> = vec![-90.0, -40.0, -20.0, -10.0, -5.0, 0.0, 5.0, 10.0, 20.0, 40.0, 90.0];
    let rows = 90;
    for j in 0..=rows {
        let t = j as f32 / rows as f32;
        let z = 16.0 - t * 40.0 - t * t * 120.0;
        for x in &columns {
            g.vertices.push(Vertex { pos: vec3(*x, 0.0, z).into(), normal: [0.0, 1.0, 0.0], color: hex(0xffffff) });
        }
    }
    let n = columns.len() as u32;
    for j in 0..rows as u32 {
        for i in 0..n - 1 {
            let k = j * n + i;
            g.indices.extend([k, k + 1, k + n + 1, k, k + n + 1, k + n]);
        }
    }
    g
}

pub fn sky_mesh() -> Geometry {
    let mut b = Builder::new();
    b.ball_with(Vec3::ZERO, Vec3::splat(300.0), 24, |_| hex(0xffffff));
    b.finish()
}

/// Kreis aus Winkeln, für Kulissen.
pub fn around(n: usize) -> impl Iterator<Item = (f32, macroquad::math::Vec2)> {
    (0..n).map(move |i| {
        let a = i as f32 / n as f32 * PI * 2.0;
        (a, vec2(a.cos(), a.sin()))
    })
}
