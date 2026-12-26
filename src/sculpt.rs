//! Knetmasse: verschmilzt Kugeln und Kapseln zu einer glatten, runden Form.

use crate::mesh::{Color4, Geometry, Vertex};
use macroquad::math::{Vec3, vec3};

#[derive(Clone, Copy)]
enum Shape {
    Ball(Vec3, Vec3),
    Limb(Vec3, Vec3, f32, f32),
}

impl Shape {
    fn distance(&self, p: Vec3) -> f32 {
        match *self {
            Shape::Ball(center, radii) => {
                let q = p - center;
                let k0 = (q / radii).length();
                let k1 = (q / (radii * radii)).length();
                if k1 < 1e-5 { -radii.min_element() } else { k0 * (k0 - 1.0) / k1 }
            }
            Shape::Limb(a, b, ra, rb) => {
                let ab = b - a;
                let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                p.distance(a + ab * t) - (ra + (rb - ra) * t)
            }
        }
    }

    fn bounds(&self) -> (Vec3, Vec3) {
        match *self {
            Shape::Ball(c, r) => (c - r, c + r),
            Shape::Limb(a, b, ra, rb) => (
                (a - Vec3::splat(ra)).min(b - Vec3::splat(rb)),
                (a + Vec3::splat(ra)).max(b + Vec3::splat(rb)),
            ),
        }
    }
}

#[derive(Clone, Default)]
pub struct Clay {
    shapes: Vec<(Shape, Color4)>,
}

/// Weite, über die Formen ineinanderfließen.
const BLEND: f32 = 0.16;

impl Clay {
    pub fn ball(&mut self, center: [f32; 3], radii: [f32; 3], color: Color4) -> &mut Clay {
        self.shapes.push((Shape::Ball(center.into(), radii.into()), color));
        self
    }

    pub fn limb(&mut self, a: [f32; 3], b: [f32; 3], ra: f32, rb: f32, color: Color4) -> &mut Clay {
        self.shapes.push((Shape::Limb(a.into(), b.into(), ra, rb), color));
        self
    }

    /// Dieselbe Form links und rechts.
    pub fn balls(&mut self, center: [f32; 3], radii: [f32; 3], color: Color4) -> &mut Clay {
        self.ball(center, radii, color).ball([-center[0], center[1], center[2]], radii, color)
    }

    pub fn limbs(&mut self, a: [f32; 3], b: [f32; 3], ra: f32, rb: f32, color: Color4) -> &mut Clay {
        self.limb(a, b, ra, rb, color).limb([-a[0], a[1], a[2]], [-b[0], b[1], b[2]], ra, rb, color)
    }

    fn distance(&self, p: Vec3) -> f32 {
        let mut total = f32::MAX;
        for (shape, _) in &self.shapes {
            let d = shape.distance(p);
            if total == f32::MAX {
                total = d;
                continue;
            }
            let h = (0.5 + 0.5 * (total - d) / BLEND).clamp(0.0, 1.0);
            total = total + (d - total) * h - BLEND * h * (1.0 - h);
        }
        total
    }

    fn color(&self, p: Vec3) -> Color4 {
        let mut sum = [0.0f32; 4];
        let mut weight = 0.0;
        for (shape, color) in &self.shapes {
            let w = (-shape.distance(p).max(-0.3) * 26.0).exp();
            weight += w;
            for i in 0..4 {
                sum[i] += color[i] * w;
            }
        }
        sum.map(|c| c / weight.max(1e-9))
    }

    /// Wandelt die Knetmasse in ein Netz um („Surface Nets“), bezogen auf `pivot`.
    /// `pattern` darf die Farbe je Punkt noch verändern.
    pub fn bake(&self, pivot: Vec3, cell: f32, pattern: impl Fn(Vec3, Color4) -> Color4) -> Geometry {
        let mut geometry = Geometry::default();
        if self.shapes.is_empty() {
            return geometry;
        }
        let (mut low, mut high) = self.shapes[0].0.bounds();
        for (shape, _) in &self.shapes {
            let (a, b) = shape.bounds();
            low = low.min(a);
            high = high.max(b);
        }
        // Dünne Teile brauchen feinere Zellen, riesige gröbere.
        let cell = cell.max((high - low).max_element() / 72.0);
        low -= Vec3::splat(cell * 2.0);
        let size = ((high - low) / cell).ceil() + Vec3::splat(3.0);
        let (nx, ny, nz) = (size.x as usize, size.y as usize, size.z as usize);
        let at = |x: usize, y: usize, z: usize| low + vec3(x as f32, y as f32, z as f32) * cell;
        let index = |x: usize, y: usize, z: usize| (z * ny + y) * nx + x;
        let mut field = vec![0.0f32; nx * ny * nz];
        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    field[index(x, y, z)] = self.distance(at(x, y, z));
                }
            }
        }
        let mut ids = vec![u32::MAX; nx * ny * nz];
        for z in 0..nz - 1 {
            for y in 0..ny - 1 {
                for x in 0..nx - 1 {
                    let corner = |i: usize| (x + (i & 1), y + (i >> 1 & 1), z + (i >> 2 & 1));
                    let values: [f32; 8] = std::array::from_fn(|i| {
                        let (a, b, c) = corner(i);
                        field[index(a, b, c)]
                    });
                    let inside = values.iter().filter(|v| **v < 0.0).count();
                    if inside == 0 || inside == 8 {
                        continue;
                    }
                    let (mut sum, mut n) = (Vec3::ZERO, 0.0);
                    for i in 0..8usize {
                        for axis in [1usize, 2, 4] {
                            let j = i | axis;
                            if i & axis == 0 && (values[i] < 0.0) != (values[j] < 0.0) {
                                let t = values[i] / (values[i] - values[j]);
                                let (a, b) = (corner(i), corner(j));
                                sum += at(a.0, a.1, a.2).lerp(at(b.0, b.1, b.2), t);
                                n += 1.0;
                            }
                        }
                    }
                    let p = sum / n;
                    let e = 0.012;
                    let slope = |d: Vec3| self.distance(p + d) - self.distance(p - d);
                    let normal = vec3(slope(Vec3::X * e), slope(Vec3::Y * e), slope(Vec3::Z * e)).normalize_or_zero();
                    ids[index(x, y, z)] = geometry.vertices.len() as u32;
                    geometry.vertices.push(Vertex {
                        pos: (p - pivot).into(),
                        normal: normal.into(),
                        color: pattern(p, self.color(p)),
                    });
                }
            }
        }
        for z in 1..nz - 1 {
            for y in 1..ny - 1 {
                for x in 1..nx - 1 {
                    let here = field[index(x, y, z)] < 0.0;
                    let edges = [
                        (index(x + 1, y, z), [(0, 0, 0), (0, 1, 0), (0, 1, 1), (0, 0, 1)]),
                        (index(x, y + 1, z), [(0, 0, 0), (0, 0, 1), (1, 0, 1), (1, 0, 0)]),
                        (index(x, y, z + 1), [(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)]),
                    ];
                    for (other, around) in edges {
                        if here == (field[other] < 0.0) {
                            continue;
                        }
                        let q = around.map(|(a, b, c)| ids[index(x - a, y - b, z - c)]);
                        if q.contains(&u32::MAX) {
                            continue;
                        }
                        geometry.indices.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
                    }
                }
            }
        }
        geometry
    }
}
