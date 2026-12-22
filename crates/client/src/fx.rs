//! Particles: spray, puffs, sparks, steam and confetti.

use snowblower_sim::rng::Rng;

pub const MAX: usize = 2600;
/// Floats per particle: position, size, colour, alpha. Stars use negative size.
pub const FLOATS: usize = 8;

#[derive(Clone, Copy, Default)]
pub struct Bit {
    pub p: [f32; 3],
    pub v: [f32; 3],
    /// Pull downward, m/s2.
    pub g: f32,
    pub drag: f32,
    pub age: f32,
    pub life: f32,
    pub size: f32,
    /// Size at the end of its life, as a multiple.
    pub grow: f32,
    pub c: [f32; 3],
    pub a: f32,
    pub star: bool,
    /// Bursts into a puff when it comes down.
    pub lands: bool,
}

pub struct Fx {
    bits: Vec<Bit>,
    pub rng: Rng,
    pub out: Vec<f32>,
}

impl Fx {
    pub fn new(seed: u64) -> Self {
        Self { bits: Vec::new(), rng: Rng::new(seed), out: Vec::new() }
    }

    pub fn r(&mut self, a: f32, b: f32) -> f32 {
        self.rng.range(a as f64, b as f64) as f32
    }

    /// Turns "so many a second" into a whole number this frame.
    pub fn some(&mut self, rate: f32, dt: f32) -> usize {
        let n = rate * dt;
        n as usize + (self.rng.unit() < n.fract() as f64) as usize
    }

    pub fn add(&mut self, b: Bit) {
        if self.bits.len() < MAX {
            self.bits.push(b);
        }
    }

    pub fn clear(&mut self) {
        self.bits.clear();
    }

    /// A ring of stars kicked out from under the new machine.
    pub fn burst(&mut self, p: [f32; 3], tint: [f32; 3]) {
        for k in 0..30 {
            let a = k as f32 * std::f32::consts::TAU / 30.0;
            let speed = self.r(5.0, 10.0);
            let v = [a.cos() * speed, self.r(2.0, 7.0), a.sin() * speed];
            let c = [tint, [1.0, 0.77, 0.1], [1.0; 3]][k % 3];
            let life = self.r(0.42, 0.8);
            let size = self.r(0.18, 0.4);
            self.add(Bit { p, v, g: 8.0, drag: 2.0, life, size, grow: 0.35, c, a: 1.0, star: true, ..Bit::default() });
        }
    }

    pub fn frame(&mut self, dt: f32) {
        let mut puffs = Vec::new();
        self.bits.retain_mut(|b| {
            b.age += dt;
            let slow = (-b.drag * dt).exp();
            b.v = [b.v[0] * slow, (b.v[1] - b.g * dt) * slow, b.v[2] * slow];
            for k in 0..3 {
                b.p[k] += b.v[k] * dt;
            }
            let done = b.age >= b.life;
            if done && b.lands {
                puffs.push(*b);
            }
            !done
        });
        for (k, b) in puffs.into_iter().enumerate() {
            if k % 3 == 0 {
                let (x, y, z) = (self.r(-0.9, 0.9), self.r(0.3, 1.3), self.r(-0.9, 0.9));
                let p = [b.p[0], b.p[1].max(0.25), b.p[2]];
                self.add(Bit {
                    p,
                    v: [x, y, z],
                    drag: 3.0,
                    life: 0.45,
                    size: b.size * 1.7,
                    grow: 2.2,
                    c: b.c,
                    a: 0.4,
                    ..Bit::default()
                });
            }
        }
        self.out.clear();
        for b in &self.bits {
            let t = b.age / b.life;
            let a = b.a * ((1.0 - t) * 4.0).min(1.0) * (b.age * 30.0).min(1.0);
            let size = b.size * (1.0 + (b.grow - 1.0) * t);
            let size = if b.star { -size } else { size };
            self.out.extend([b.p[0], b.p[1], b.p[2], size, b.c[0], b.c[1], b.c[2], a]);
        }
    }

    /// A drawn-only particle, gone next frame.
    pub fn draw(&mut self, p: [f32; 3], size: f32, c: [f32; 3], a: f32) {
        self.out.extend([p[0], p[1], p[2], size, c[0], c[1], c[2], a]);
    }
}
