//! All the art: chunky flat-shaded toys built from bevelled boxes, cylinders and balls. Both platforms
//! draw these same triangles.
//!
//! Model space: +x is forward, +y is up, +z is right. A vertex is 16 bytes: position in 1/128 m (3 x i16),
//! part (i16), normal (3 x i8), tint (i8: 127 primary, -127 accent), colour (3 x u8), glow (u8).

use snowblower_sim::maps::{MapDef, Paint, Solid};
use snowblower_sim::rng::Rng;

pub const UNIT: f32 = 128.0;

/// Parts the vertex shader moves.
pub const BODY: i16 = 0;
/// Turns about a vertical axis: the chute.
pub const CHUTE: i16 = 1;
/// Spins about a sideways axis: the auger.
pub const AUGER: i16 = 2;
/// Bobs along: whoever's driving.
pub const DRIVER: i16 = 3;
/// Flickers.
pub const FLAME: i16 = 4;

pub type V3 = [f32; 3];

#[derive(Clone, Default)]
pub struct Mesh {
    pub bytes: Vec<u8>,
    part: i16,
    tint: i8,
    glow: u8,
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

impl Mesh {
    pub fn len(&self) -> u32 {
        (self.bytes.len() / 16) as u32
    }
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
    fn part(&mut self, part: i16) -> &mut Self {
        self.part = part;
        self
    }
    /// What follows takes the player's colour.
    fn tint(&mut self, on: bool) -> &mut Self {
        self.tint = if on { 127 } else { 0 };
        self
    }
    fn accent(&mut self) -> &mut Self {
        self.tint = -127;
        self
    }
    fn glow(&mut self, g: u8) -> &mut Self {
        self.glow = g;
        self
    }

    /// A triangle facing away from `from`.
    fn tri(&mut self, mut p: [V3; 3], from: V3, c: u32) {
        let mut n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        let len = dot(n, n).sqrt();
        if len < 1e-9 {
            return;
        }
        if dot(n, sub(p[0], from)) < 0.0 {
            p.swap(1, 2);
            n = [-n[0], -n[1], -n[2]];
        }
        for v in p {
            for k in v {
                self.bytes.extend(((k * UNIT).round().clamp(-32768.0, 32767.0) as i16).to_le_bytes());
            }
            self.bytes.extend(self.part.to_le_bytes());
            for k in n {
                self.bytes.push(((k / len * 127.0).round() as i8) as u8);
            }
            self.bytes.push(self.tint as u8);
            self.bytes.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8, self.glow]);
        }
    }
    fn quad(&mut self, p: [V3; 4], from: V3, c: u32) {
        self.tri([p[0], p[1], p[2]], from, c);
        self.tri([p[0], p[2], p[3]], from, c);
    }

    /// A box centred at `c`, `s` in size, with its edges shaved by `b`.
    fn boxy(&mut self, c: V3, s: V3, b: f32, col: u32) -> &mut Self {
        let h = [s[0] / 2.0, s[1] / 2.0, s[2] / 2.0];
        let b = b.min(h[0]).min(h[1]).min(h[2]) * 0.999;
        // Corner `k`'s point on the face along axis `a`.
        let at = |k: usize, a: usize| -> V3 {
            std::array::from_fn(|i| {
                let side = if k >> i & 1 == 1 { 1.0 } else { -1.0 };
                c[i] + side * (h[i] - if i == a { 0.0 } else { b })
            })
        };
        for a in 0..3 {
            let (u, v) = ((a + 1) % 3, (a + 2) % 3);
            for side in 0..2 {
                let k = |i: usize, j: usize| side << a | i << u | j << v;
                self.quad([at(k(0, 0), a), at(k(1, 0), a), at(k(1, 1), a), at(k(0, 1), a)], c, col);
                if b > 0.002 {
                    // The edge this face shares with the next axis.
                    for e in 0..2 {
                        let (p, q) = (side << a | e << u, side << a | e << u | 1 << v);
                        self.quad([at(p, a), at(q, a), at(q, u), at(p, u)], c, col);
                    }
                }
            }
        }
        if b > 0.002 {
            for k in 0..8 {
                self.tri([at(k, 0), at(k, 1), at(k, 2)], c, col);
            }
        }
        self
    }

    /// A tapered cylinder from `a`, `len` along axis `ax`, with radii `r0` then `r1`.
    #[allow(clippy::too_many_arguments)]
    fn cyl(&mut self, ax: usize, a: V3, len: f32, r0: f32, r1: f32, n: usize, col: u32) -> &mut Self {
        let (u, v) = ((ax + 1) % 3, (ax + 2) % 3);
        let ring = |k: usize, end: bool| -> V3 {
            let t = k as f32 / n as f32 * std::f32::consts::TAU;
            let r = if end { r1 } else { r0 };
            let mut p = a;
            p[ax] += if end { len } else { 0.0 };
            p[u] += t.cos() * r;
            p[v] += t.sin() * r;
            p
        };
        let mut mid = a;
        mid[ax] += len / 2.0;
        let (mut e0, mut e1) = (a, a);
        e0[ax] += 0.0;
        e1[ax] += len;
        for k in 0..n {
            self.quad([ring(k, false), ring(k + 1, false), ring(k + 1, true), ring(k, true)], mid, col);
            if r0 > 0.0 {
                self.tri([e0, ring(k, false), ring(k + 1, false)], mid, col);
            }
            if r1 > 0.0 {
                self.tri([e1, ring(k, true), ring(k + 1, true)], mid, col);
            }
        }
        self
    }

    /// A low-poly ball, squashable.
    fn ball(&mut self, c: V3, r: V3, col: u32) -> &mut Self {
        let (n, m) = (8, 5);
        let at = |i: usize, j: usize| -> V3 {
            let (t, p) = (i as f32 / n as f32 * std::f32::consts::TAU, j as f32 / m as f32 * std::f32::consts::PI);
            [c[0] + r[0] * p.sin() * t.cos(), c[1] + r[1] * p.cos(), c[2] + r[2] * p.sin() * t.sin()]
        };
        for i in 0..n {
            for j in 0..m {
                self.quad([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], c, col);
            }
        }
        self
    }

    fn flat(&mut self, x0: f32, z0: f32, x1: f32, z1: f32, y: f32, c: u32) {
        self.quad([[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]], [x0, y - 1.0, z0], c);
    }
}

const STEEL: u32 = 0xb9c2cc;
const DARK: u32 = 0x202e48;
const RUBBER: u32 = 0x172237;
const SKIN: u32 = 0xf2bd93;
/// Snow past the edge of the map, duller so it recedes.
const BEYOND: u32 = 0xc9d6e6;
const SNOW: u32 = 0xf6faff;
const WOOD: u32 = 0x9a6a3f;
const WHITE: u32 = 0xffffff;
const GLASS: u32 = 0xa9d7ee;
const WARM: u32 = 0xffd98a;

/// Someone bundled up, standing at (x, y): parka in the player's colour, beanie and pompom.
fn person(m: &mut Mesh, x: f32, y: f32, sitting: bool) {
    m.part(DRIVER);
    if sitting {
        m.boxy([x + 0.22, y + 0.12, 0.0], [0.5, 0.2, 0.44], 0.06, 0x3a4656);
    } else {
        for z in [-0.13, 0.13] {
            m.boxy([x, y + 0.2, z], [0.22, 0.42, 0.2], 0.04, 0x3a4656);
            m.boxy([x + 0.05, y + 0.05, z], [0.32, 0.12, 0.2], 0.03, DARK);
        }
    }
    let b = if sitting { y - 0.15 } else { y };
    m.tint(true).boxy([x, b + 0.68, 0.0], [0.46, 0.62, 0.6], 0.14, WHITE);
    for z in [-0.34, 0.34] {
        m.boxy([x + 0.24, b + 0.72, z], [0.52, 0.17, 0.17], 0.06, 0xe4e4e4);
    }
    m.tint(false);
    for z in [-0.34, 0.34] {
        m.boxy([x + 0.54, b + 0.72, z], [0.14, 0.2, 0.2], 0.05, DARK);
    }
    m.accent().boxy([x + 0.02, b + 0.98, 0.0], [0.56, 0.16, 0.64], 0.06, WHITE).tint(false);
    m.ball([x + 0.02, b + 1.2, 0.0], [0.24, 0.24, 0.24], SKIN);
    // An oversized beanie and ski goggles keep the driver readable from above.
    m.boxy([x + 0.17, b + 1.19, 0.0], [0.28, 0.18, 0.55], 0.07, DARK);
    m.boxy([x + 0.31, b + 1.2, 0.0], [0.06, 0.1, 0.39], 0.02, 0x5feaff);
    m.tint(true).ball([x - 0.02, b + 1.39, 0.0], [0.34, 0.26, 0.34], WHITE);
    m.accent().cyl(1, [x - 0.02, b + 1.27, 0.0], 0.11, 0.36, 0.37, 10, WHITE);
    m.ball([x - 0.05, b + 1.68, 0.0], [0.14, 0.14, 0.14], WHITE).tint(false);
    m.part(BODY);
}

/// The business end: a tinted scoop `w` wide whose mouth is at x = `front`, with a spinning auger.
/// Returns the auger's axle.
fn blower(m: &mut Mesh, front: f32, w: f32, h: f32) -> (f32, f32) {
    let d = h * 0.95;
    let back = front - d;
    m.tint(true);
    m.boxy([back + 0.06, h / 2.0 + 0.04, 0.0], [0.14, h, w], 0.04, 0xf0f0f0);
    m.boxy([front - d / 2.0, h + 0.02, 0.0], [d, 0.1, w], 0.03, WHITE);
    for z in [-1.0, 1.0] {
        m.boxy([front - d / 2.0, h / 2.0 + 0.04, z * (w / 2.0 - 0.04)], [d, h, 0.09], 0.03, WHITE);
    }
    // Twin stripes on the blade, visible even at phone size.
    m.accent();
    for side in [-1.0, 1.0] {
        let z = side * w * 0.31;
        m.flat(back + 0.05, z - w * 0.055, front - 0.05, z + w * 0.055, h + 0.085, WHITE);
    }
    m.tint(false);
    m.boxy([front - 0.08, 0.05, 0.0], [0.2, 0.06, w], 0.02, STEEL);
    let (ax, ay) = (front - d * 0.5, h * 0.5);
    m.part(AUGER);
    m.cyl(2, [ax, ay, -w / 2.0 + 0.1], w - 0.2, h * 0.09, h * 0.09, 6, DARK);
    let n = (w / 0.22) as usize;
    for k in 0..n {
        let z = -w / 2.0 + 0.16 + k as f32 * (w - 0.32) / (n - 1) as f32;
        let t = (z.abs() * 5.0).rem_euclid(std::f32::consts::TAU);
        let r = h * 0.3;
        let c = if k % 2 == 0 { 0xffc233 } else { STEEL };
        m.boxy([ax + t.cos() * r * 0.6, ay + t.sin() * r * 0.6, z], [r * 0.95, r * 0.95, 0.09], 0.02, c);
        m.boxy([ax - t.cos() * r * 0.6, ay - t.sin() * r * 0.6, z], [r * 0.95, r * 0.95, 0.09], 0.02, c);
    }
    m.part(BODY);
    (ax, ay)
}

/// The chute, on an axle at (x, 0), opening along +x.
fn chute(m: &mut Mesh, x: f32, y: f32, h: f32, r: f32) {
    m.part(CHUTE).cyl(1, [x, y, 0.0], 0.1, r * 1.35, r * 1.35, 10, DARK);
    m.tint(true).cyl(1, [x, y + 0.08, 0.0], h, r, r * 0.86, 8, WHITE);
    m.accent().boxy([x + r * 0.7, y + h + r * 0.5, 0.0], [r * 2.1, r * 1.1, r * 1.7], r * 0.3, WHITE);
    m.tint(false).boxy([x + r * 1.76, y + h + r * 0.5, 0.0], [0.04, r * 0.75, r * 1.3], 0.01, DARK);
    m.part(BODY);
}

fn wheel(m: &mut Mesh, x: f32, z: f32, r: f32, w: f32) {
    m.cyl(2, [x, r, z - w / 2.0], w, r, r, 10, RUBBER);
    m.cyl(2, [x, r, z - w / 2.0 - 0.015], w + 0.03, r * 0.5, r * 0.5, 8, 0xffc233);
}

/// A model and what the shader needs to move it.
pub struct Model {
    pub name: &'static str,
    pub mesh: Mesh,
    /// Chute axle x; auger axle x and y.
    pub pivot: [f32; 3],
    /// Where snow leaves the chute: height, and how far out.
    pub spout: [f32; 2],
}

fn model(name: &'static str, f: impl FnOnce(&mut Mesh) -> ([f32; 3], [f32; 2])) -> Model {
    let mut mesh = Mesh::default();
    let (pivot, spout) = f(&mut mesh);
    Model { name, mesh, pivot, spout }
}

fn prop(name: &'static str, f: impl FnOnce(&mut Mesh)) -> Model {
    model(name, |m| {
        f(m);
        ([0.0; 3], [0.0; 2])
    })
}

/// Every model by name, in the order `models` builds them.
#[rustfmt::skip]
pub const NAMES: [&str; 26] = ["shovel", "walk-behind", "two-stage", "rider", "big rider", "car", "truck", "bus", "pine", "tree", "lamp", "hoop", "snowman", "fountain", "firepit", "hedge", "bench", "block", "planter", "pump", "mound", "aim", "house far", "crown", "shield", "snowball"];

/// The five machines come first, in tier order.
pub fn models() -> Vec<Model> {
    vec![
        model("shovel", |m| {
            person(m, -0.15, 0.0, false);
            m.part(CHUTE);
            m.cyl(0, [-0.3, 0.72, 0.0], 1.0, 0.035, 0.035, 6, WOOD);
            m.boxy([-0.34, 0.72, 0.0], [0.08, 0.1, 0.34], 0.03, DARK);
            m.part(BODY).tint(true);
            m.boxy([0.98, 0.3, 0.0], [0.1, 0.55, 1.4], 0.04, WHITE);
            m.boxy([1.04, 0.06, 0.0], [0.22, 0.08, 1.4], 0.03, STEEL);
            m.accent().boxy([0.98, 0.58, 0.0], [0.16, 0.09, 1.4], 0.025, WHITE);
            m.tint(false);
            m.cyl(0, [0.3, 0.45, 0.0], 0.68, 0.035, 0.035, 6, WOOD);
            ([0.0; 3], [0.7, 0.8])
        }),
        model("walk-behind", |m| {
            let (ax, ay) = blower(m, 1.35, 1.9, 0.62);
            m.boxy([0.32, 0.5, 0.0], [0.62, 0.42, 0.62], 0.08, DARK);
            m.tint(true).boxy([0.3, 0.8, 0.0], [0.5, 0.24, 0.5], 0.07, WHITE).tint(false);
            m.cyl(1, [0.12, 0.9, 0.22], 0.2, 0.05, 0.05, 6, STEEL);
            for z in [-0.42, 0.42] {
                wheel(m, 0.22, z, 0.27, 0.18);
                m.cyl(0, [-0.62, 0.86, z * 0.75], 0.75, 0.03, 0.03, 5, STEEL);
                m.boxy([-0.62, 0.86, z * 0.75], [0.2, 0.08, 0.08], 0.02, RUBBER);
            }
            person(m, -0.85, 0.0, false);
            chute(m, 0.95, 0.66, 0.42, 0.15);
            ([0.95, ax, ay], [1.3, 0.4])
        }),
        model("two-stage", |m| {
            let (ax, ay) = blower(m, 1.55, 2.65, 0.8);
            m.boxy([0.28, 0.58, 0.0], [0.86, 0.5, 0.8], 0.1, DARK);
            m.tint(true).boxy([0.24, 0.95, 0.0], [0.7, 0.32, 0.66], 0.09, WHITE).tint(false);
            m.cyl(1, [0.0, 1.08, 0.26], 0.28, 0.06, 0.06, 6, STEEL);
            m.glow(255).boxy([0.62, 0.98, 0.0], [0.06, 0.14, 0.34], 0.02, 0xfff3c4).glow(0);
            for z in [-0.58, 0.58] {
                // Tracks.
                m.boxy([0.14, 0.27, z], [1.2, 0.5, 0.26], 0.18, RUBBER);
                m.boxy([0.14, 0.27, z * 1.01], [0.8, 0.24, 0.28], 0.1, 0xffc233);
                m.cyl(0, [-0.75, 0.98, z * 0.6], 0.8, 0.035, 0.035, 5, STEEL);
                m.boxy([-0.75, 0.98, z * 0.6], [0.22, 0.09, 0.09], 0.03, RUBBER);
            }
            person(m, -1.0, 0.0, false);
            chute(m, 1.08, 0.86, 0.52, 0.19);
            ([1.08, ax, ay], [1.65, 0.5])
        }),
        model("rider", |m| {
            let (ax, ay) = blower(m, 1.95, 3.4, 0.95);
            m.boxy([-0.1, 0.55, 0.0], [2.0, 0.3, 1.0], 0.1, DARK);
            m.tint(true).boxy([0.5, 0.95, 0.0], [0.95, 0.55, 0.95], 0.14, WHITE);
            for z in [-0.72, 0.72] {
                m.boxy([-0.72, 0.9, z], [0.85, 0.14, 0.36], 0.06, WHITE);
            }
            m.tint(false);
            m.glow(255);
            for z in [-0.3, 0.3] {
                m.boxy([0.99, 1.02, z], [0.06, 0.16, 0.2], 0.02, 0xfff3c4);
            }
            m.glow(0);
            for z in [-0.72, 0.72] {
                wheel(m, -0.72, z, 0.46, 0.36);
                wheel(m, 0.6, z * 0.95, 0.32, 0.26);
            }
            m.boxy([-0.62, 0.9, 0.0], [0.6, 0.22, 0.6], 0.07, RUBBER);
            m.boxy([-0.92, 1.2, 0.0], [0.16, 0.55, 0.6], 0.07, RUBBER);
            m.cyl(1, [0.02, 1.15, 0.0], 0.24, 0.04, 0.04, 6, DARK);
            m.cyl(1, [0.02, 1.38, 0.0], 0.05, 0.22, 0.22, 10, RUBBER);
            person(m, -0.58, 0.98, true);
            chute(m, 1.42, 1.0, 0.62, 0.23);
            ([1.42, ax, ay], [1.95, 0.6])
        }),
        model("big rider", |m| {
            let (ax, ay) = blower(m, 2.45, 4.35, 1.2);
            m.boxy([-0.15, 0.7, 0.0], [2.7, 0.4, 1.3], 0.14, DARK);
            m.tint(true).boxy([0.75, 1.3, 0.0], [1.35, 0.8, 1.2], 0.18, WHITE);
            for z in [-0.98, 0.98] {
                m.boxy([-0.85, 1.32, z], [1.25, 0.16, 0.5], 0.07, WHITE);
            }
            m.tint(false);
            m.glow(255);
            for z in [-0.4, 0.4] {
                m.boxy([1.44, 1.4, z], [0.06, 0.2, 0.26], 0.02, 0xfff3c4);
            }
            m.glow(0);
            for z in [-0.98, 0.98] {
                wheel(m, -0.85, z, 0.66, 0.5);
                wheel(m, 0.85, z * 0.92, 0.45, 0.36);
            }
            m.cyl(1, [0.95, 1.65, 0.42], 0.75, 0.08, 0.08, 8, STEEL);
            m.boxy([-0.75, 1.2, 0.0], [0.7, 0.24, 0.7], 0.08, RUBBER);
            m.boxy([-1.1, 1.55, 0.0], [0.16, 0.65, 0.7], 0.07, RUBBER);
            // A cab: four posts and a snowy roof with a beacon.
            for (x, z) in [(-1.3, -0.62), (-1.3, 0.62), (0.05, -0.62), (0.05, 0.62)] {
                m.cyl(1, [x, 1.2, z], 1.5, 0.05, 0.05, 5, DARK);
            }
            m.tint(true).boxy([-0.62, 2.76, 0.0], [1.7, 0.16, 1.5], 0.07, WHITE);
            for z in [-0.42, 0.42] {
                m.accent().flat(-1.34, z - 0.105, 0.1, z + 0.105, 2.86, WHITE);
            }
            m.tint(false);
            m.glow(255).cyl(1, [-0.2, 2.9, 0.0], 0.22, 0.13, 0.1, 8, 0xff9a1f).glow(0);
            person(m, -0.7, 1.28, true);
            chute(m, 1.85, 1.25, 0.8, 0.3);
            ([1.85, ax, ay], [2.5, 0.8])
        }),
        prop("car", |m| {
            m.tint(true).boxy([0.0, 0.52, 0.0], [3.8, 0.55, 1.7], 0.16, WHITE);
            m.boxy([-0.15, 1.0, 0.0], [2.0, 0.6, 1.45], 0.2, WHITE).tint(false);
            m.boxy([-0.15, 1.02, 0.0], [2.06, 0.34, 1.3], 0.12, GLASS);
            m.boxy([-0.15, 1.02, 0.0], [1.6, 0.34, 1.5], 0.12, GLASS);
            m.boxy([-0.15, 1.38, 0.0], [1.7, 0.2, 1.3], 0.09, SNOW);
            m.boxy([1.35, 0.84, 0.0], [0.95, 0.12, 1.4], 0.05, SNOW);
            for (x, z) in [(1.15, -0.78), (1.15, 0.78), (-1.2, -0.78), (-1.2, 0.78)] {
                m.cyl(2, [x, 0.32, z - 0.12], 0.24, 0.32, 0.32, 10, RUBBER);
            }
            for z in [-0.6, 0.6] {
                m.boxy([1.9, 0.56, z], [0.06, 0.16, 0.3], 0.02, 0xfff3c4);
                m.boxy([-1.9, 0.56, z], [0.06, 0.16, 0.3], 0.02, 0xc8382f);
            }
        }),
        prop("truck", |m| {
            m.tint(true).boxy([2.4, 1.1, 0.0], [1.9, 1.5, 2.4], 0.16, WHITE);
            m.boxy([-1.1, 1.25, 0.0], [5.0, 1.8, 2.5], 0.1, 0xf0f0f0).tint(false);
            m.boxy([2.95, 1.45, 0.0], [0.85, 0.6, 2.1], 0.08, GLASS);
            m.boxy([-1.1, 2.2, 0.0], [4.7, 0.2, 2.3], 0.09, SNOW);
            m.boxy([2.3, 1.92, 0.0], [1.5, 0.16, 2.1], 0.07, SNOW);
            for x in [2.4, -0.6, -2.4] {
                for z in [-1.1, 1.1] {
                    m.cyl(2, [x, 0.5, z - 0.16], 0.32, 0.5, 0.5, 10, RUBBER);
                }
            }
        }),
        prop("bus", |m| {
            m.tint(true).boxy([0.0, 1.4, 0.0], [11.0, 2.0, 2.6], 0.22, WHITE).tint(false);
            for x in 0..7 {
                m.boxy([-3.9 + x as f32 * 1.3, 1.75, 0.0], [0.95, 0.6, 2.66], 0.05, GLASS);
            }
            m.boxy([0.0, 1.05, 0.0], [10.8, 0.14, 2.66], 0.02, DARK);
            m.boxy([5.46, 1.7, 0.0], [0.1, 0.8, 2.1], 0.03, GLASS);
            m.boxy([0.0, 2.46, 0.0], [10.4, 0.2, 2.3], 0.09, SNOW);
            for x in [-3.6, 3.6] {
                for z in [-1.15, 1.15] {
                    m.cyl(2, [x, 0.5, z - 0.16], 0.32, 0.5, 0.5, 10, RUBBER);
                }
            }
        }),
        prop("pine", |m| {
            m.cyl(1, [0.0, 0.0, 0.0], 0.7, 0.2, 0.16, 6, WOOD);
            for (y, r, h) in [(0.5, 1.15, 1.3), (1.25, 0.92, 1.2), (2.0, 0.66, 1.1)] {
                m.cyl(1, [0.0, y, 0.0], h, r, 0.06, 8, 0x147967);
                m.cyl(1, [0.0, y + h * 0.42, 0.0], h * 0.62, r * 0.62, 0.05, 8, SNOW);
                for i in 0..6 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_3 + y;
                    let c = [0xff5849, 0xffda45, 0x56f6ff][i % 3];
                    m.glow(255).cyl(1, [a.cos() * r * 0.84, y + 0.12, a.sin() * r * 0.84], 0.13, 0.08, 0.06, 4, c);
                }
                m.glow(0);
            }
        }),
        prop("tree", |m| {
            m.cyl(1, [0.0, 0.0, 0.0], 1.7, 0.2, 0.13, 6, 0x7a5a42);
            m.ball([0.0, 2.2, 0.0], [1.0, 0.85, 1.0], 0xcf7c3a);
            m.ball([0.45, 1.8, 0.4], [0.6, 0.5, 0.6], 0xdd9344);
            m.ball([0.0, 2.55, 0.0], [0.85, 0.6, 0.85], SNOW);
        }),
        prop("lamp", |m| {
            m.cyl(1, [0.0, 0.0, 0.0], 0.3, 0.2, 0.14, 8, DARK);
            m.cyl(1, [0.0, 0.3, 0.0], 2.7, 0.07, 0.06, 6, DARK);
            m.glow(255).ball([0.0, 3.15, 0.0], [0.25, 0.25, 0.25], 0xffe7a8).glow(0);
            m.boxy([0.0, 3.42, 0.0], [0.34, 0.1, 0.34], 0.04, SNOW);
        }),
        prop("hoop", |m| {
            m.cyl(1, [0.0, 0.0, 0.0], 2.6, 0.1, 0.08, 6, STEEL);
            m.boxy([0.1, 2.7, 0.0], [0.08, 0.9, 1.4], 0.03, WHITE);
            m.boxy([0.16, 2.6, 0.0], [0.04, 0.4, 0.5], 0.01, 0xd94f3d);
            m.cyl(1, [0.5, 2.36, 0.0], 0.05, 0.3, 0.3, 10, 0xe8622d);
        }),
        prop("snowman", |m| {
            m.ball([0.0, 0.6, 0.0], [0.85, 0.75, 0.85], SNOW).ball([0.0, 1.5, 0.0], [0.6, 0.55, 0.6], SNOW);
            m.ball([0.0, 2.2, 0.0], [0.42, 0.4, 0.42], SNOW);
            m.cyl(2, [0.0, 2.2, 0.38], 0.4, 0.08, 0.01, 6, 0xf08a2b);
            for (x, y) in [(-0.15, 2.32), (0.15, 2.32), (0.0, 1.75), (0.0, 1.5)] {
                m.ball([x, y, if y > 2.0 { 0.38 } else { 0.58 }], [0.05, 0.05, 0.05], DARK);
            }
            m.cyl(1, [0.0, 2.5, 0.0], 0.06, 0.5, 0.5, 10, DARK).cyl(1, [0.0, 2.55, 0.0], 0.45, 0.32, 0.32, 10, DARK);
            m.boxy([0.0, 1.95, 0.0], [0.95, 0.16, 0.95], 0.07, 0xd9412f);
        }),
        prop("fountain", |m| {
            m.cyl(1, [0.0, 0.0, 0.0], 0.6, 2.4, 2.3, 16, 0xcbbfae).cyl(
                1,
                [0.0, 0.55, 0.0],
                0.1,
                2.1,
                2.1,
                16,
                0xbfe6f5,
            );
            m.cyl(1, [0.0, 0.6, 0.0], 1.0, 0.4, 0.3, 10, 0xcbbfae).cyl(
                1,
                [0.0, 1.6, 0.0],
                0.25,
                0.5,
                1.1,
                12,
                0xcbbfae,
            );
            m.ball([0.0, 1.85, 0.0], [0.95, 0.35, 0.95], SNOW);
        }),
        prop("firepit", |m| {
            for k in 0..9 {
                let t = k as f32 / 9.0 * std::f32::consts::TAU;
                m.boxy(
                    [t.cos() * 1.15, 0.24, t.sin() * 1.15],
                    [0.6, 0.5, 0.6],
                    0.16,
                    if k % 2 == 0 { 0x8d939c } else { 0x767c86 },
                );
            }
            m.cyl(1, [0.0, 0.0, 0.0], 0.14, 1.0, 1.0, 12, 0x3b2a22);
            m.cyl(0, [-0.75, 0.28, 0.12], 1.5, 0.16, 0.16, 6, WOOD).cyl(
                2,
                [0.1, 0.42, -0.75],
                1.5,
                0.16,
                0.16,
                6,
                0x7d5230,
            );
            m.part(FLAME).glow(255);
            m.cyl(1, [0.0, 0.2, 0.0], 2.1, 0.72, 0.02, 7, 0xff6a1a);
            m.cyl(1, [0.2, 0.2, 0.2], 1.5, 0.55, 0.02, 6, 0xff9a1f);
            m.cyl(1, [-0.16, 0.2, -0.1], 1.1, 0.4, 0.02, 6, 0xffe27a);
            m.part(BODY).glow(0);
        }),
        // These four are unit boxes, stretched to fit.
        prop("hedge", |m| {
            m.boxy([0.0, 0.46, 0.0], [1.0, 0.92, 1.0], 0.1, 0x4c8a5a).boxy(
                [0.0, 0.95, 0.0],
                [0.96, 0.16, 0.96],
                0.06,
                SNOW,
            );
        }),
        prop("bench", |m| {
            m.boxy([0.0, 0.55, 0.1], [1.0, 0.14, 0.8], 0.03, WOOD).boxy(
                [0.0, 0.95, -0.4],
                [1.0, 0.5, 0.14],
                0.03,
                WOOD,
            );
            m.boxy([0.0, 0.28, 0.1], [0.8, 0.5, 0.5], 0.02, DARK).boxy(
                [0.0, 0.68, 0.12],
                [0.94, 0.14, 0.7],
                0.05,
                SNOW,
            );
        }),
        prop("block", |m| {
            m.tint(true).boxy([0.0, 0.45, 0.0], [1.0, 0.9, 1.0], 0.08, WHITE).tint(false);
            m.boxy([0.0, 0.95, 0.0], [0.92, 0.14, 0.92], 0.06, SNOW);
        }),
        prop("planter", |m| {
            m.boxy([0.0, 0.3, 0.0], [1.0, 0.6, 1.0], 0.04, WOOD).boxy(
                [0.0, 0.68, 0.0],
                [0.9, 0.36, 0.8],
                0.12,
                0x5a9a62,
            );
            m.boxy([0.0, 0.88, 0.0], [0.8, 0.16, 0.66], 0.07, SNOW);
        }),
        prop("pump", |m| {
            m.boxy([0.0, 0.08, 0.0], [3.0, 0.16, 1.5], 0.04, 0xc9c4b8);
            for x in [-0.8, 0.8] {
                m.tint(true).boxy([x, 0.85, 0.0], [0.6, 1.5, 0.7], 0.08, WHITE).tint(false);
                m.boxy([x, 1.2, 0.0], [0.4, 0.4, 0.74], 0.03, DARK).boxy([x, 1.66, 0.0], [0.6, 0.16, 0.7], 0.06, SNOW);
            }
        }),
        prop("mound", |m| {
            m.ball([0.0, 0.1, 0.0], [1.5, 1.3, 1.5], SNOW).ball([0.9, 0.0, 0.4], [0.9, 0.7, 0.9], SNOW);
            m.ball([-0.7, 0.0, -0.7], [1.0, 0.8, 1.0], SNOW);
        }),
        // Where the chute is aimed: a ring on the snow.
        prop("aim", |m| {
            m.glow(255);
            arc(m, 0.76, 1.04, DARK);
            m.tint(true);
            arc(m, 0.82, 0.98, WHITE);
        }),
        prop("house far", |m| {
            m.tint(true).boxy([0.0, 1.5, 0.0], [8.0, 3.0, 7.0], 0.05, WHITE).tint(false);
            roof(m, [-4.5, 3.0, -4.0], [4.5, 3.0, 4.0], 2.2);
            m.glow(200)
                .boxy([-2.0, 1.6, 3.5], [1.2, 1.1, 0.1], 0.02, WARM)
                .boxy([2.0, 1.6, 3.5], [1.2, 1.1, 0.1], 0.02, WARM)
                .glow(0);
        }),
        prop("crown", |m| {
            // Tilt the points toward the camera so the crown reads from above.
            m.glow(175);
            for (scale, y, c) in [(1.17, -0.03, DARK), (1.0, 0.0, 0xffc11b)] {
                let p = |x: f32, h: f32| [scale * x, y + scale * h * 0.6, -scale * h * 0.8];
                let under = [0.0, -1.0, 0.0];
                m.quad([p(-0.42, -0.26), p(0.42, -0.26), p(0.52, 0.02), p(-0.52, 0.02)], under, c);
                for side in [-1.0, 1.0] {
                    m.tri([p(side * 0.42, -0.26), p(side * 0.67, 0.38), p(0.0, -0.26)], under, c);
                }
                m.tri([p(-0.37, -0.12), p(0.0, 0.53), p(0.37, -0.12)], under, c);
            }
            m.ball([0.0, 0.06, 0.0], [0.11, 0.1, 0.12], 0xf63458);
        }),
        prop("shield", |m| {
            m.glow(255);
            arc(m, 0.91, 1.0, 0x36dcff);
            arc(m, 0.89, 0.92, WHITE);
        }),
        // Rolls as the augers turn. Patches of the player's colour wind round it, so the rolling shows.
        prop("snowball", |m| {
            m.part(AUGER);
            let (n, rows) = (12, 8);
            let at = |i: usize, j: usize| -> V3 {
                let (t, p) =
                    (i as f32 / n as f32 * std::f32::consts::TAU, j as f32 / rows as f32 * std::f32::consts::PI);
                [p.sin() * t.cos(), 1.0 + p.sin() * t.sin(), p.cos()]
            };
            for i in 0..n {
                for j in 0..rows {
                    m.tint((i + j) % 4 == 0);
                    m.quad([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], [0.0, 1.0, 0.0], SNOW);
                }
            }
            m.tint(false).part(BODY);
        }),
    ]
}

/// Four arcs with a gap between them.
fn arc(m: &mut Mesh, inner: f32, outer: f32, c: u32) {
    let p = |k: usize, r: f32| {
        let t = k as f32 / 36.0 * std::f32::consts::TAU;
        [t.cos() * r, 0.0, t.sin() * r]
    };
    for k in 0..36 {
        if k % 9 != 8 {
            m.quad([p(k, outer), p(k + 1, outer), p(k + 1, inner), p(k, inner)], [0.0, -1.0, 0.0], c);
        }
    }
}

/// A snow-covered hip roof over a rectangle, with eaves.
fn roof(m: &mut Mesh, lo: V3, hi: V3, rise: f32) {
    let (w, d, y) = (hi[0] - lo[0], hi[2] - lo[2], lo[1]);
    let mid = [(lo[0] + hi[0]) / 2.0, y - 1.0, (lo[2] + hi[2]) / 2.0];
    let inset = w.min(d) / 2.0;
    let (a, b) = if w > d {
        ([lo[0] + inset * 0.9, y + rise, mid[2]], [hi[0] - inset * 0.9, y + rise, mid[2]])
    } else {
        ([mid[0], y + rise, lo[2] + inset * 0.9], [mid[0], y + rise, hi[2] - inset * 0.9])
    };
    let eave = 0.22;
    m.boxy([mid[0], y + eave / 2.0, mid[2]], [w, eave, d], 0.05, SNOW);
    let y = y + eave;
    let c = [[lo[0], y, lo[2]], [hi[0], y, lo[2]], [hi[0], y, hi[2]], [lo[0], y, hi[2]]];
    if w > d {
        m.quad([c[0], c[1], b, a], mid, SNOW);
        m.quad([c[3], c[2], b, a], mid, SNOW);
        m.tri([c[0], c[3], a], mid, SNOW);
        m.tri([c[1], c[2], b], mid, SNOW);
    } else {
        m.quad([c[0], c[3], b, a], mid, SNOW);
        m.quad([c[1], c[2], b, a], mid, SNOW);
        m.tri([c[0], c[1], a], mid, SNOW);
        m.tri([c[3], c[2], b], mid, SNOW);
    }
}

/// Windows along the four walls of a building, and a door on the front.
fn openings(m: &mut Mesh, s: &Solid, y: f32, size: [f32; 2], gap: f32, glow: u8) {
    let (x, z, w, d) = (s.x as f32, s.y as f32, s.w as f32, s.h as f32);
    m.glow(glow);
    for side in 0..4u8 {
        let along = if side % 2 == 0 { w } else { d };
        let n = (along / gap) as usize;
        for k in 0..n {
            let t = (k as f32 + 0.5) / n as f32 * along;
            if side == s.f && k == n / 2 {
                continue;
            }
            let (c, dim) = match side {
                0 => ([x + t, y, z], [size[0], size[1], 0.12]),
                2 => ([x + t, y, z + d], [size[0], size[1], 0.12]),
                1 => ([x + w, y, z + t], [0.12, size[1], size[0]]),
                _ => ([x, y, z + t], [0.12, size[1], size[0]]),
            };
            m.boxy(c, dim, 0.02, if (k + side as usize).is_multiple_of(3) { GLASS } else { WARM });
        }
    }
    m.glow(0);
}

/// The middle of a building's front wall, and which way is out.
fn front(s: &Solid) -> (V3, [f32; 2]) {
    let (x, z, w, d) = (s.x as f32, s.y as f32, s.w as f32, s.h as f32);
    match s.f {
        0 => ([x + w / 2.0, 0.0, z], [0.0, -1.0]),
        1 => ([x + w, 0.0, z + d / 2.0], [1.0, 0.0]),
        2 => ([x + w / 2.0, 0.0, z + d], [0.0, 1.0]),
        _ => ([x, 0.0, z + d / 2.0], [-1.0, 0.0]),
    }
}

/// A box against a wall: `w` along it, `h` tall, sticking out `t`.
fn facing(m: &mut Mesh, s: &Solid, along: f32, y: f32, size: V3, bevel: f32, c: u32) {
    let (p, n) = front(s);
    let (px, pz) = (p[0] + n[1].abs() * along + n[0] * size[2] / 2.0, p[2] + n[0].abs() * along + n[1] * size[2] / 2.0);
    let dim = if n[0] == 0.0 { [size[0], size[1], size[2]] } else { [size[2], size[1], size[0]] };
    m.boxy([px, y, pz], dim, bevel, c);
}

fn building(m: &mut Mesh, s: &Solid) {
    let (x, z, w, d, h) = (s.x as f32, s.y as f32, s.w as f32, s.h as f32, s.z as f32);
    let mid = [x + w / 2.0, h / 2.0, z + d / 2.0];
    m.boxy(mid, [w, h, d], 0.04, s.c);
    m.boxy([mid[0], 0.2, mid[2]], [w + 0.16, 0.4, d + 0.16], 0.04, 0x8d8a86);
    match &*s.k {
        "shop" => {
            m.boxy([mid[0], h + 0.16, mid[2]], [w + 0.3, 0.5, d + 0.3], 0.08, 0xe9e4da);
            m.boxy([mid[0], h + 0.4, mid[2]], [w - 0.5, 0.2, d - 0.5], 0.08, SNOW);
            m.boxy([mid[0] - w * 0.22, h + 0.8, mid[2]], [1.6, 0.8, 1.4], 0.08, STEEL);
            openings(m, s, 1.35, [1.7, 1.3], 3.0, 170);
            let along = if s.f.is_multiple_of(2) { w } else { d };
            // A striped awning, a sign and a door on the front.
            let n = (along * 0.8 / 0.8) as usize;
            for k in 0..n {
                let t = (k as f32 + 0.5) * 0.8 - n as f32 * 0.4;
                facing(m, s, t, 2.25, [0.8, 0.16, 1.1], 0.03, if k % 2 == 0 { 0xfdf6e8 } else { 0xd9412f });
            }
            facing(m, s, 0.0, 3.0, [along * 0.42, 0.75, 0.2], 0.05, 0x24303d);
            m.glow(230);
            facing(m, s, 0.0, 3.0, [along * 0.34, 0.28, 0.26], 0.05, 0xffd257);
            m.glow(0);
            facing(m, s, 0.0, 1.05, [1.8, 2.1, 0.16], 0.03, 0x35434f);
        }
        "church" => {
            roof(m, [x - 0.3, h, z - 0.3], [x + w + 0.3, h, z + d + 0.3], 3.0);
            openings(m, s, 1.9, [0.9, 2.0], 3.4, 200);
            let (p, n) = front(s);
            let (tx, tz) = (p[0] - n[0] * 1.6, p[2] - n[1] * 1.6);
            m.boxy([tx, 3.4, tz], [3.0, 6.8, 3.0], 0.06, 0xf3ead6);
            m.cyl(1, [tx, 6.8, tz], 3.4, 2.1, 0.05, 4, SNOW);
            m.boxy([tx, 10.5, tz], [0.14, 0.9, 0.14], 0.02, 0xd9a441).boxy(
                [tx, 10.6, tz],
                [0.5, 0.14, 0.14],
                0.02,
                0xd9a441,
            );
            facing(m, s, 0.0, 1.2, [1.7, 2.4, 0.14], 0.04, 0x7a4a2c);
        }
        _ => {
            roof(m, [x - 0.45, h, z - 0.45], [x + w + 0.45, h, z + d + 0.45], (w.min(d) * 0.28).min(2.4));
            openings(m, s, (h * 0.5).max(1.2), [1.0, 1.05], 3.2, 200);
            if w > 6.0 {
                m.boxy([x + w * 0.24, h + 1.3, z + d * 0.35], [0.9, 1.8, 0.9], 0.05, 0x9c5a49);
                m.boxy([x + w * 0.24, h + 2.25, z + d * 0.35], [1.0, 0.16, 1.0], 0.06, SNOW);
                facing(m, s, 0.0, 1.05, [1.1, 2.1, 0.14], 0.03, 0x7a3b2e);
                facing(m, s, 0.0, 2.35, [2.0, 0.16, 1.0], 0.05, SNOW);
            }
        }
    }
}

/// The ground and everything that doesn't move. `ground` is how many vertices at the front are flat
/// ground, to be drawn in order without a depth test.
pub struct World {
    pub mesh: Mesh,
    pub ground: u32,
    pub fire_radius: f32,
}

pub fn world(map: &MapDef) -> World {
    world_with_radius(map, snowblower_sim::config::FIRE_RADIUS as f32)
}

/// The circle and its inward chevrons match the server's scoring radius.
pub fn world_with_radius(map: &MapDef, fire_radius: f32) -> World {
    let mut m = Mesh::default();
    m.flat(0.0, 0.0, 128.0, 128.0, 0.0, 0x8fbf6a);
    for p in &map.paint {
        match *p {
            Paint::Rect { c, x, y, w, h } => m.flat(x as f32, y as f32, (x + w) as f32, (y + h) as f32, 0.0, c),
            Paint::Line { c, a, b, w, dash } => {
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let len = dx.hypot(dy);
                let (ux, uy, hw) = (dx / len, dy / len, w / 2.0);
                let step = if dash > 0.0 { dash } else { len };
                let mut t = 0.0;
                while t < len {
                    let e = (t + step).min(len);
                    let q = |t: f64, s: f64| [(a.0 + ux * t - uy * s) as f32, 0.0, (a.1 + uy * t + ux * s) as f32];
                    m.quad([q(t, -hw), q(e, -hw), q(e, hw), q(t, hw)], [0.0, -1.0, 0.0], c);
                    t += step * 2.0;
                }
            }
            Paint::Ring { c, x, y, r, w } => ring(&mut m, [x as f32, 0.0, y as f32], r as f32 - w as f32, r as f32, c),
            Paint::Disc { c, x, y, r } => ring(&mut m, [x as f32, 0.0, y as f32], 0.0, r as f32, c),
        }
    }
    for f in &map.fires {
        ring(&mut m, [f.x as f32, 0.0, f.y as f32], 0.0, fire_radius, 0x5c4250);
    }
    let ground = m.len();
    // Lift the edge a little so the snow bank and ownership tint don't obscure the scoring target.
    for f in &map.fires {
        let (x, z) = (f.x as f32, f.y as f32);
        m.glow(230);
        ring(&mut m, [x, 0.21, z], fire_radius - 0.19, fire_radius, 0xff7425);
        for k in 0..12 {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            let p = |r: f32, side: f32| [x + r * a.cos() - side * a.sin(), 0.21, z + r * a.sin() + side * a.cos()];
            let r = fire_radius - 0.3;
            m.tri([p(r, -0.27), p(r, 0.27), p(r - 0.4, 0.0)], [x, -1.0, z], 0xffcc43);
        }
        m.glow(0);
    }
    // Beyond the edge: a ploughed bank, then open snow.
    let (lo, hi, far) = (0.0f32, 128.0f32, 70.0f32);
    let mut rng = Rng::new(9);
    let mut side = |m: &mut Mesh, p: &dyn Fn(f32, f32, f32) -> V3| {
        let n = 48;
        let len = hi + 6.0;
        let mut bumps: Vec<f32> = (0..=n).map(|_| rng.range(0.8, 1.35) as f32).collect();
        bumps[0] = 1.1;
        bumps[n] = 1.1;
        for k in 0..n {
            let (a, b) = (k as f32 / n as f32 * len - 3.0, (k + 1) as f32 / n as f32 * len - 3.0);
            let (u, v) = (bumps[k], bumps[k + 1]);
            let under = p((a + b) / 2.0, 1.5, -6.0);
            m.quad([p(a, 0.0, 0.0), p(b, 0.0, 0.0), p(b, 1.2, v), p(a, 1.2, u)], under, BEYOND);
            m.quad([p(a, 1.2, u), p(b, 1.2, v), p(b, 3.0, 0.45), p(a, 3.0, 0.45)], under, BEYOND);
        }
        m.quad(
            [p(-far, 3.0, 0.45), p(hi + far, 3.0, 0.45), p(hi + far, far, 0.45), p(-far, far, 0.45)],
            p(64.0, 9.0, -9.0),
            BEYOND,
        );
        // Striped snow stakes give the edge a visible rhythm as the camera follows the driver.
        for k in 0..16 {
            let t = 4.0 + k as f32 * 8.0;
            m.cyl(1, p(t, 0.95, 0.44), 1.55, 0.11, 0.11, 6, 0xff5220);
            m.cyl(1, p(t, 0.95, 1.52), 0.24, 0.12, 0.12, 6, WHITE);
            m.cyl(1, p(t, 0.95, 1.99), 0.08, 0.12, 0.09, 6, DARK);
        }
    };
    side(&mut m, &|t, out, y| [t, y, lo - out]);
    side(&mut m, &|t, out, y| [t, y, hi + out]);
    side(&mut m, &|t, out, y| [lo - out, y, t]);
    side(&mut m, &|t, out, y| [hi + out, y, t]);
    for s in map.solids.iter().filter(|s| matches!(&*s.k, "house" | "shop" | "church")) {
        building(&mut m, s);
    }
    World { mesh: m, ground, fire_radius }
}

fn ring(m: &mut Mesh, [x, y, z]: V3, r0: f32, r1: f32, c: u32) {
    let n = 32;
    let p = |k: usize, r: f32| {
        let t = k as f32 / n as f32 * std::f32::consts::TAU;
        [x + t.cos() * r, y, z + t.sin() * r]
    };
    for k in 0..n {
        m.quad([p(k, r0), p(k + 1, r0), p(k + 1, r1), p(k, r1)], [x, -1.0, z], c);
    }
}
