//! Baut runde, weiche Formen aus Kugeln, Röhren und abgerundeten Kästen.

use macroquad::math::{Mat4, Vec3, vec3};

/// Farbe mit Färbe-Anteil: w = 1 heißt, die Farbe der Instanz wird aufmultipliziert.
pub type Color4 = [f32; 4];

pub const fn hex(rgb: u32) -> Color4 {
    [((rgb >> 16) & 255) as f32 / 255.0, ((rgb >> 8) & 255) as f32 / 255.0, (rgb & 255) as f32 / 255.0, 0.0]
}

pub const fn tinted(rgb: u32) -> Color4 {
    let c = hex(rgb);
    [c[0], c[1], c[2], 1.0]
}

/// Feste Leuchtfarbe.
pub const fn lamp(rgb: u32, strength: f32) -> Color4 {
    let c = hex(rgb);
    [c[0], c[1], c[2], 2.0 + strength]
}

/// Leuchtfarbe, die die Färbung der Instanz annimmt.
pub const fn tint_lamp(strength: f32) -> Color4 {
    [1.0, 1.0, 1.0, -1.0 - strength]
}

pub fn mix(a: Color4, b: Color4, t: f32) -> Color4 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

pub fn shade(c: Color4, factor: f32) -> Color4 {
    [c[0] * factor, c[1] * factor, c[2] * factor, c[3]]
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub color: Color4,
}

#[derive(Default, Clone)]
pub struct Geometry {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

#[derive(Default)]
pub struct Builder {
    pub geometry: Geometry,
    transform: Mat4,
    /// Grobe Fassung für die Ferne.
    pub coarse: bool,
}

impl Builder {
    pub fn new() -> Builder {
        Builder { geometry: Geometry::default(), transform: Mat4::IDENTITY, coarse: false }
    }

    /// Alle folgenden Formen werden so verschoben und gedreht.
    pub fn with(&mut self, transform: Mat4) -> &mut Builder {
        self.transform = transform;
        self
    }

    pub fn reset(&mut self) -> &mut Builder {
        self.with(Mat4::IDENTITY)
    }

    pub fn vertex(&mut self, pos: Vec3, normal: Vec3, color: Color4) -> u32 {
        let p = self.transform.transform_point3(pos);
        let n = self.transform.transform_vector3(normal).normalize_or_zero();
        self.geometry.vertices.push(Vertex { pos: p.into(), normal: n.into(), color });
        self.geometry.vertices.len() as u32 - 1
    }

    pub fn quad(&mut self, corners: [Vec3; 4], normal: Vec3, color: Color4) {
        let i = corners.map(|c| self.vertex(c, normal, color));
        self.geometry.indices.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
    }

    /// Kasten mit abgerundeten Kanten; `size` sind die vollen Maße.
    pub fn block(&mut self, center: Vec3, size: Vec3, round: f32, color: Color4) -> &mut Builder {
        self.block_with(center, size, round, |_| color)
    }

    pub fn block_with(&mut self, center: Vec3, size: Vec3, round: f32, color: impl Fn(Vec3) -> Color4) -> &mut Builder {
        let half = size * 0.5;
        let round = round.min(half.min_element());
        let inner = half - Vec3::splat(round);
        for axis in 0..3 {
            for sign in [-1.0f32, 1.0] {
                let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                let steps = |h: f32, i: f32| [-h, -i - round * 0.3, -i, i, i + round * 0.3, h];
                let (us, vs) = (steps(half[u], inner[u]), steps(half[v], inner[v]));
                let start = self.geometry.vertices.len() as u32;
                for a in us {
                    for b in vs {
                        let mut p = Vec3::ZERO;
                        p[axis] = half[axis] * sign;
                        p[u] = a;
                        p[v] = b;
                        let core = p.clamp(-inner, inner);
                        let normal = (p - core).normalize_or_zero();
                        let pos = core + normal * round;
                        self.vertex(center + pos, normal, color(center + pos));
                    }
                }
                for i in 0..5 {
                    for j in 0..5 {
                        let k = start + i * 6 + j;
                        self.geometry.indices.extend([k, k + 1, k + 7, k, k + 7, k + 6]);
                    }
                }
            }
        }
        self
    }

    pub fn ball(&mut self, center: Vec3, radii: Vec3, color: Color4) -> &mut Builder {
        self.ball_with(center, radii, 12, |_| color)
    }

    /// Ellipsoid; `color` bekommt den Punkt auf der Einheitskugel.
    pub fn ball_with(&mut self, center: Vec3, radii: Vec3, detail: u32, color: impl Fn(Vec3) -> Color4) -> &mut Builder {
        let detail = if self.coarse { (detail / 2).clamp(3, 6) } else { detail };
        let (rings, segments) = (detail, detail * 3 / 2);
        let start = self.geometry.vertices.len() as u32;
        for i in 0..=rings {
            let (sy, cy) = (i as f32 / rings as f32 * std::f32::consts::PI).sin_cos();
            for j in 0..=segments {
                let (sx, cx) = (j as f32 / segments as f32 * std::f32::consts::TAU).sin_cos();
                let unit = vec3(sy * cx, cy, sy * sx);
                self.vertex(center + unit * radii, unit / radii, color(unit));
            }
        }
        for i in 0..rings {
            for j in 0..segments {
                let k = start + i * (segments + 1) + j;
                let below = k + segments + 1;
                self.geometry.indices.extend([k, below, below + 1, k, below + 1, k + 1]);
            }
        }
        self
    }

    /// Röhre oder Kegel zwischen zwei Punkten, an beiden Enden geschlossen.
    pub fn tube(&mut self, from: Vec3, to: Vec3, r0: f32, r1: f32, color: Color4) -> &mut Builder {
        self.tube_with(from, to, r0, r1, 10, color, color)
    }

    pub fn tube_with(&mut self, from: Vec3, to: Vec3, r0: f32, r1: f32, segments: u32, c0: Color4, c1: Color4) -> &mut Builder {
        let segments = if self.coarse { segments.min(6) } else { segments };
        let axis = (to - from).normalize_or_zero();
        let side = if axis.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let u = axis.cross(side).normalize();
        let v = axis.cross(u);
        let slope = (r0 - r1) / (to - from).length().max(0.001);
        let ring = |a: u32| {
            let (s, c) = (a as f32 / segments as f32 * std::f32::consts::TAU).sin_cos();
            u * c + v * s
        };
        let start = self.geometry.vertices.len() as u32;
        for a in 0..=segments {
            let dir = ring(a);
            let normal = dir + axis * slope;
            self.vertex(from + dir * r0, normal, c0);
            self.vertex(to + dir * r1, normal, c1);
        }
        for a in 0..segments {
            let k = start + a * 2;
            self.geometry.indices.extend([k, k + 1, k + 3, k, k + 3, k + 2]);
        }
        for (point, radius, normal, color) in [(from, r0, -axis, c0), (to, r1, axis, c1)] {
            if radius > 0.002 {
                let middle = self.vertex(point, normal, color);
                for a in 0..=segments {
                    self.vertex(point + ring(a) * radius, normal, color);
                }
                for a in 0..segments {
                    self.geometry.indices.extend([middle, middle + 1 + a, middle + 2 + a]);
                }
            }
        }
        self
    }

    /// Schlichter Kasten mit scharfen Kanten, für Kulissen.
    pub fn cuboid(&mut self, low: Vec3, high: Vec3, color: Color4) -> &mut Builder {
        let (a, b) = (low, high);
        let p = |x: f32, y: f32, z: f32| vec3(x, y, z);
        self.quad([p(a.x, a.y, b.z), p(b.x, a.y, b.z), p(b.x, b.y, b.z), p(a.x, b.y, b.z)], Vec3::Z, color);
        self.quad([p(a.x, a.y, a.z), p(b.x, a.y, a.z), p(b.x, b.y, a.z), p(a.x, b.y, a.z)], Vec3::NEG_Z, color);
        self.quad([p(a.x, a.y, a.z), p(a.x, a.y, b.z), p(a.x, b.y, b.z), p(a.x, b.y, a.z)], Vec3::NEG_X, color);
        self.quad([p(b.x, a.y, a.z), p(b.x, a.y, b.z), p(b.x, b.y, b.z), p(b.x, b.y, a.z)], Vec3::X, color);
        self.quad([p(a.x, b.y, a.z), p(a.x, b.y, b.z), p(b.x, b.y, b.z), p(b.x, b.y, a.z)], Vec3::Y, color);
        self
    }

    /// Fügt ein fertiges Netz an, verschoben um `offset`.
    pub fn append(&mut self, other: &Geometry, offset: Vec3) -> &mut Builder {
        let start = self.geometry.vertices.len() as u32;
        for v in &other.vertices {
            self.vertex(Vec3::from(v.pos) + offset, Vec3::from(v.normal), v.color);
        }
        self.geometry.indices.extend(other.indices.iter().map(|i| i + start));
        self
    }

    pub fn finish(self) -> Geometry {
        self.geometry
    }
}
