//! Turns the game into something to draw: camera, light, machines, spray, labels and the minimap.

use crate::career::SKINS;
use crate::fx::{Bit, Fx};
use crate::game::{Game, Mode};
use crate::math::{self, M4};
use crate::net::Unit;
use crate::pot;
use crate::snow::Snow;
use snowblower_sim::config::*;
use snowblower_sim::drive::{Body, cell_at, wrap};
use snowblower_sim::maps::{MapDef, Raster};
use snowblower_sim::wire;
use snowblower_sim::world::throw_target;

/// Floats in the uniform block; every field is a vec4 or a mat4, so GL and Metal agree on its layout.
pub const UNIFORMS: usize = 176;
/// Floats per instance: five vec4s.
pub const INSTANCE: usize = 20;
/// Floats per screen mark.
pub const MARK: usize = 6;
/// Size of a snow grid square, metres.
pub const STEP: f32 = 0.5;
/// Metres per unit of snow depth.
pub const PILE: f32 = 0.1;
pub const MINI: usize = 256;

const TILT: f32 = 0.94;
const FOV: f32 = 0.663;
/// Camera easing, per second, while it follows a player.
const CHASE: f32 = 9.0;
/// How far short of the edges of the map the camera stops, metres: west and east, then north. Little of what's past
/// them shows.
const SHORT: [f32; 2] = [9.0, 9.0];
/// And while a mouse steers, when the machine has to stay by the middle of the screen.
const MOUSE_SHORT: [f32; 2] = [3.0, 3.0];
/// To the south it goes this far regardless, or the HUD would cover a machine.
const SOUTH: f32 = 125.5;
/// Least room between the side of the screen and a machine against the edge of the map, metres.
const SIDE: f32 = 3.5;
/// A machine's name tag, a fire, a zone, and where a mouse is steering.
const M_PLAYER: f32 = 1.0;
const M_FIRE: f32 = 2.0;
const M_ZONE: f32 = 3.0;
/// Only for shells that call `sb_mouse`.
const M_HEADING: f32 = 4.0;
/// My snowball: what it's worth, and the place paying out would take me to, or 0.
const M_POT: f32 = 5.0;

pub fn rgb(c: u32) -> [f32; 3] {
    [(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

#[derive(Clone, Copy)]
struct Instance {
    model: usize,
    f: [f32; INSTANCE],
}

impl Instance {
    fn marker(model: usize, [x, y, z]: [f32; 3], turn: f32, size: f32) -> Self {
        Self {
            model,
            f: [x, y, z, turn, size, size, size, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 2.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        }
    }
}

/// The livery belongs to this device. The trail, aiming ring and map always show the actual owner.
fn livery(skin: u8, territory: u32) -> (u32, u32) {
    let Some(paint) = SKINS.get(skin as usize).filter(|_| skin > 0) else {
        return (territory, 0xffffff);
    };
    let hex = |css: &str| u32::from_str_radix(css.trim_start_matches('#'), 16).unwrap_or(0xffffff);
    (hex(paint.color), hex(paint.accent))
}

#[derive(Clone, Copy, Default)]
struct Look {
    chute: f32,
    auger: f32,
    last_pop: f32,
    sink: f32,
    flash: f32,
}

/// The points I haven't banked, rolling along behind me.
#[derive(Clone, Copy, Default)]
struct Ball {
    at: [f32; 3],
    /// Where it trails, as a heading from the machine.
    side: f32,
    roll: f32,
    /// Points, easing to the real number.
    shown: f32,
    radius: f32,
    /// Swell on reaching a size, 1 down to 0.
    pulse: f32,
    placed: bool,
}

pub struct Scene {
    pub snow: Snow,
    pub fx: Fx,
    pub shake: f32,
    /// Swell on each machine just after it levels up, 1 down to 0.
    pub pop: [f32; SLOTS],
    pub time: f32,
    pub view: (f32, f32),
    at: [f32; 2],
    /// The machine being followed, which nothing should hide.
    who: [f32; 2],
    zoom: f32,
    /// 0..1: how firmly the camera holds the machine in the middle, for a mouse to steer round.
    centred: f32,
    placed: bool,
    warmth: f32,
    gold: Option<usize>,
    leader: Option<u8>,
    vp: M4,
    look: [Look; SLOTS],
    ball: Ball,
    props: Vec<Instance>,
    pub uniforms: Vec<f32>,
    pub instances: Vec<f32>,
    /// Model, first instance, count.
    pub batches: Vec<u32>,
    pub marks: Vec<f32>,
    pub mini: Vec<u8>,
    pub mini_version: u32,
    mini_at: f32,
    /// Columns and rows of snow squares to draw.
    pub patch: [u32; 2],
    /// For the engine sound: speed, spray, tier, jam; each 0..1.
    pub levels: [f32; 4],
}

impl Scene {
    pub fn new(seed: u64) -> Self {
        Self::sized(seed, Snow::new(), vec![255; MINI * MINI * 4])
    }

    /// A stand-in while the real one is borrowed.
    pub fn empty() -> Self {
        Self::sized(0, Snow::none(), Vec::new())
    }

    fn sized(seed: u64, snow: Snow, mini: Vec<u8>) -> Self {
        Self {
            snow,
            fx: Fx::new(seed),
            shake: 0.0,
            pop: [0.0; SLOTS],
            time: 0.0,
            view: (16.0, 9.0),
            at: [64.0, 64.0],
            who: [64.0, 64.0],
            zoom: 1.0,
            centred: 0.0,
            placed: false,
            warmth: 0.0,
            gold: None,
            leader: None,
            vp: [0.0; 16],
            look: [Look::default(); SLOTS],
            ball: Ball::default(),
            props: Vec::new(),
            uniforms: Vec::new(),
            instances: Vec::new(),
            batches: Vec::new(),
            marks: Vec::new(),
            mini,
            mini_version: 0,
            mini_at: 0.0,
            patch: [0, 0],
            levels: [0.0; 4],
        }
    }

    pub fn enter(&mut self, map: &MapDef, _raster: &Raster) {
        self.fx.clear();
        self.placed = false;
        self.look.fill(Look::default());
        self.ball = Ball::default();
        self.mini_at = 0.0;
        self.pop = [0.0; SLOTS];
        self.props.clear();
        let names: Vec<&str> = crate::mesh::NAMES.to_vec();
        for (n, s) in map.solids.iter().enumerate() {
            let Some(model) = names.iter().position(|m| *m == s.k) else { continue };
            let (cx, cy) = ((s.x + s.w / 2.0) as f32, (s.y + s.h / 2.0) as f32);
            let quarter = std::f32::consts::FRAC_PI_2;
            let (h, scale) = match &*s.k {
                // Unit models, stretched over their footprint; their fronts face south.
                "hedge" | "bench" | "block" | "planter" => {
                    let turn = (s.f as f32 - 2.0) * quarter;
                    (turn, if s.f % 2 == 1 { [s.h as f32, 1.0, s.w as f32] } else { [s.w as f32, 1.0, s.h as f32] })
                }
                // Long models, whose fronts are +x.
                "car" | "truck" | "bus" => ((s.f as f32 - 1.0) * quarter, [1.0; 3]),
                "hoop" => (if s.y < 64.0 { quarter } else { -quarter }, [1.0; 3]),
                "pine" | "tree" => {
                    let k = 0.85 + (n * 37 % 10) as f32 * 0.045;
                    (n as f32 * 2.4, [k, k * 1.1, k])
                }
                _ => (0.0, [1.0; 3]),
            };
            let c = rgb(if s.c == 0 { 0xffffff } else { s.c });
            let f = [
                cx, 0.0, cy, h, scale[0], scale[1], scale[2], 0.0, c[0], c[1], c[2], 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0,
                0.0, 0.0,
            ];
            self.props.push(Instance { model, f });
        }
    }

    /// A finished zone throws confetti and steam.
    pub fn celebrate(&mut self, map: &MapDef, zone: usize, colour: u32) {
        let Some(z) = map.zones.get(zone) else { return };
        let area: f64 = z.rects.iter().map(|r| r.w * r.h).sum();
        let c = rgb(colour);
        for r in &z.rects {
            let n = (260.0 * r.w * r.h / area) as usize;
            for k in 0..n {
                let x = self.fx.rng.range(r.x, r.x + r.w) as f32;
                let y = self.fx.rng.range(r.y, r.y + r.h) as f32;
                let v = [self.fx.r(-1.5, 1.5), self.fx.r(5.0, 11.0), self.fx.r(-1.5, 1.5)];
                let life = self.fx.r(0.9, 1.7);
                let c = match k % 4 {
                    0 => [1.0, 1.0, 1.0],
                    1 => [1.0, 0.85, 0.35],
                    _ => c,
                };
                let size = self.fx.r(0.12, 0.26);
                self.fx.add(Bit {
                    p: [x, 0.3, y],
                    v,
                    g: 11.0,
                    drag: 0.7,
                    life,
                    size,
                    grow: 0.6,
                    c,
                    a: 1.0,
                    star: k % 3 != 0,
                    ..Bit::default()
                });
            }
        }
    }

    /// The snowball reaching its next size.
    pub fn swell(&mut self) {
        self.ball.pulse = 1.0;
    }

    /// A zone paid: that much of the snowball goes up in stars, bigger for a bigger payout.
    pub fn bank(&mut self, points: f32, colour: u32) {
        let b = self.ball;
        let p = [b.at[0], b.at[1] + b.radius, b.at[2]];
        self.scatter(p, 14 + pot::step(points) as usize * 7, 6.0, [rgb(colour), [1.0, 0.77, 0.1], [1.0; 3]], true);
        self.ball.shown = (b.shown - points).max(0.0);
        self.ball.pulse = 1.0;
    }

    /// A rival's snow knocked some off.
    pub fn chip(&mut self) {
        let b = self.ball;
        self.scatter([b.at[0], b.at[1] + b.radius, b.at[2]], 12, 3.2, [[0.97, 0.98, 1.0]; 3], false);
    }

    /// The round ended first. Plain snow, no stars.
    pub fn crumble(&mut self) {
        let b = std::mem::take(&mut self.ball);
        if b.radius > 0.0 {
            self.scatter([b.at[0], b.at[1] + b.radius, b.at[2]], 26, 3.6, [[0.97, 0.98, 1.0]; 3], false);
        }
    }

    fn scatter(&mut self, p: [f32; 3], n: usize, speed: f32, colours: [[f32; 3]; 3], star: bool) {
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            let out = speed * self.fx.r(0.4, 1.0);
            let v = [a.cos() * out, speed * self.fx.r(0.5, 1.3), a.sin() * out];
            let life = self.fx.r(0.45, 0.85);
            let size = self.fx.r(0.16, 0.36);
            let c = colours[k % 3];
            self.fx.add(Bit { p, v, g: 12.0, drag: 1.4, life, size, grow: 0.4, c, a: 1.0, star, ..Bit::default() });
        }
    }

    /// Rolls my snowball along behind machine `b`, swinging wide on turns like a trailer.
    fn pull(&mut self, g: &Game, b: &Body, tier: &Tier, dt: f32) -> Option<Instance> {
        let slot = g.you as usize % SLOTS;
        let ball = &mut self.ball;
        ball.shown += (g.pots[slot] - ball.shown) * (1.0 - (-dt * 7.0).exp());
        ball.pulse = (ball.pulse - dt * 3.2).max(0.0);
        ball.radius = pot::radius(ball.shown);
        let behind = b.h + std::f64::consts::PI;
        if !ball.placed {
            (ball.side, ball.placed) = (behind as f32, true);
        }
        ball.side += wrap(behind - ball.side as f64) as f32 * (1.0 - (-dt * 5.0).exp());
        if ball.radius <= 0.0 {
            return None;
        }
        let gap = tier.radius as f32 + 0.3 + ball.radius;
        let (sin, cos) = ball.side.sin_cos();
        let (x, z) = (b.x as f32 + cos * gap, b.y as f32 + sin * gap);
        let lift = cell_at(x as f64, z as f64).map_or(0.0, |i| self.snow.depth(i) * PILE);
        ball.at = [x, lift, z];
        ball.roll = (ball.roll + b.v as f32 * dt / ball.radius) % std::f32::consts::TAU;
        let size = ball.radius * (1.0 + 0.2 * (ball.pulse * std::f32::consts::PI).sin());
        let model = crate::mesh::NAMES.iter().position(|m| *m == "snowball")?;
        let mut i = Instance::marker(model, ball.at, ball.side + std::f32::consts::PI, size);
        // Its patches are the colour of the ground that earned it, whatever the machine's paint.
        i.f[8..11].copy_from_slice(&rgb(g.rules.colors[slot]));
        i.f[11] = ball.roll;
        i.f[12] = ball.pulse * 0.35;
        i.f[19] = 1.0;
        Some(i)
    }

    /// The compass heading of a direction on screen, undoing the camera's tilt.
    pub fn heading(dx: f64, dy: f64) -> Option<f64> {
        (dx.hypot(dy) > 1e-6).then(|| (dy / TILT.sin() as f64).atan2(dx))
    }

    /// A thumb can miss a straight line by about 9 points at full reach.
    /// Remap the rest of each octant continuously, keeping diagonals exact.
    /// Do this in screen space before compensating for the camera tilt.
    pub fn stick_angle(dx: f64, dy: f64) -> Option<f64> {
        use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};
        const STRAIGHT: f64 = 12.0_f64.to_radians();
        if dx.hypot(dy) <= 1e-6 {
            return None;
        }
        let raw = dy.atan2(dx);
        let axis = (raw / FRAC_PI_2).round() * FRAC_PI_2;
        let offset = raw - axis;
        let bend = (offset.abs() - STRAIGHT).max(0.0) * FRAC_PI_4 / (FRAC_PI_4 - STRAIGHT);
        Some(axis + offset.signum() * bend)
    }

    /// Where on the ground a point on the screen (0..1, y down) lies.
    pub fn ground(&self, sx: f32, sy: f32) -> (f64, f64) {
        let d = self.distance();
        let (sin, cos) = TILT.sin_cos();
        let t = (FOV / 2.0).tan();
        let (nx, ny) = ((sx * 2.0 - 1.0) * t * self.aspect(), (1.0 - sy * 2.0) * t);
        // View ray: forward (0, -sin, -cos) + right x nx + up (0, cos, -sin) x ny.
        let (ry, rz) = (-sin + ny * cos, -cos - ny * sin);
        let k = d * sin / (-ry).max(0.05);
        ((self.at[0] + nx * k) as f64, (self.at[1] + d * cos + rz * k) as f64)
    }

    fn aspect(&self) -> f32 {
        (self.view.0 / self.view.1.max(1.0)).clamp(0.3, 3.5)
    }

    /// Far enough that every shape of screen sees about the same amount of street.
    fn distance(&self) -> f32 {
        34.0 / self.aspect().sqrt() * self.zoom
    }

    /// Metres of ground from the middle of the screen to its side, once the camera settles at `zoom`.
    fn half_width(&self, zoom: f32) -> f32 {
        34.0 * self.aspect().sqrt() * (FOV / 2.0).tan() * zoom
    }

    pub fn frame(&mut self, g: &Game, dt: f32) {
        self.time += dt;
        self.gold = g.gold_zone();
        self.leader = g
            .snap
            .units
            .iter()
            .filter(|u| u.score > 0)
            .max_by_key(|u| (u.score, std::cmp::Reverse(u.slot)))
            .map(|u| u.slot);
        let poses = self.poses(g);
        self.camera(g, &poses, dt);
        let (you, tick) = (g.you, g.snap.tick);
        self.snow.frame(dt, &g.cells, you, |i| g.mine_until[i] > tick);
        self.machines(g, &poses, dt);
        self.fires(g, dt);
        self.zones(g, dt);
        self.fx.frame(dt);
        self.flakes(g);
        self.lay_out(g);
        self.label(g, &poses);
        self.mini_at -= dt;
        if self.mini_at <= 0.0 {
            self.mini_at = 0.1;
            self.minimap(g, &poses);
        }
    }

    fn poses(&self, g: &Game) -> Vec<(Unit, Body)> {
        let mut out = Vec::new();
        for (slot, t) in g.tracks.iter().enumerate() {
            let Some(mut u) = t.at(g.clock.now) else { continue };
            let mut b = Body { x: u.x, y: u.y, h: u.h, v: u.v };
            if slot == g.you as usize && g.mode != Mode::Watch {
                // Mine comes from prediction, and its state from the newest word.
                u = g.unit(g.you).copied().unwrap_or(u);
                b = g.own_pose();
                u.chute = g.chute;
                u.blow = g.own.blow.min(255.0) as u8;
            }
            out.push((u, b));
        }
        out
    }

    fn camera(&mut self, g: &Game, poses: &[(Unit, Body)], dt: f32) {
        let (mut to, mut zoom, mut rate) = ([64.0, 64.0], 1.0, CHASE);
        let hold = if g.mouse_steers() { 1.0 } else { 0.0 };
        self.centred += (hold - self.centred) * (1.0 - (-dt * 4.0).exp());
        let held = |free: f32, held: f32| free + (held - free) * self.centred;
        if let Some((u, b)) = poses.iter().find(|p| p.0.slot == g.you && g.mode != Mode::Watch) {
            self.who = [b.x as f32, b.y as f32];
            // Easing trails by speed / CHASE, so leading by that much cancels out.
            let ahead = b.v as f32 * held(0.22, 1.0 / CHASE);
            to = [b.x as f32 + b.h.cos() as f32 * ahead, b.y as f32 + b.h.sin() as f32 * ahead];
            zoom = 1.0 + 0.06 * u.tier as f32;
            if (to[0] - self.at[0]).hypot(to[1] - self.at[1]) > 25.0 {
                self.placed = false;
            }
        } else if let Some((_, b)) = poses.iter().max_by_key(|p| (p.0.score / 60, p.0.slot)) {
            // Behind the title: drift after whoever's winning.
            to = [b.x as f32, b.y as f32];
            self.who = to;
            zoom = 1.08;
            rate = 0.7;
        }
        // A narrow screen has to go nearer the sides to keep a machine on it.
        let room = (self.half_width(zoom) - SIDE).max(0.0);
        let [side, north] = std::array::from_fn(|i| held(SHORT[i], MOUSE_SHORT[i]));
        let side = side.min(room);
        to = [to[0].clamp(side, 128.0 - side), to[1].clamp(north, SOUTH)];
        if !self.placed {
            self.at = to;
            self.zoom = zoom;
            self.placed = !poses.is_empty();
        }
        let k = 1.0 - (-dt * rate).exp();
        self.at = [self.at[0] + (to[0] - self.at[0]) * k, self.at[1] + (to[1] - self.at[1]) * k];
        self.zoom += (zoom - self.zoom) * (1.0 - (-dt * 2.0).exp());
        let sunny = if g.snap.sunny { 1.0 } else { 0.0 };
        self.warmth += (sunny - self.warmth) * (1.0 - (-dt * 0.8).exp());
        self.shake *= (-dt * 5.0).exp();
        for p in &mut self.pop {
            *p = (*p - dt * 1.6).max(0.0);
        }
    }

    fn machines(&mut self, g: &Game, poses: &[(Unit, Body)], dt: f32) {
        self.instances.clear();
        self.levels = [0.0; 4];
        let mut list: Vec<Instance> = Vec::with_capacity(self.props.len() + 32);
        let r = self.distance() * self.aspect().max(1.0) * 0.62 + 10.0;
        list.extend(self.props.iter().filter(|p| {
            let (dx, dz) = (p.f[0] - self.at[0], p.f[2] - self.at[1]);
            dx.abs() < r && dz.abs() < r
        }));
        for f in list.iter_mut().filter(|i| crate::mesh::NAMES[i.model] == "firepit") {
            let near =
                g.map.fires.iter().position(|p| (p.x as f32 - f.f[0]).abs() < 0.1 && (p.y as f32 - f.f[2]).abs() < 0.1);
            let fill = near.and_then(|n| g.snap.fires.get(n)).map_or(0.0, |v| *v as f32 / 255.0);
            f.f[14] = 1.0 - 0.6 * fill;
        }
        let by_name = |n: &str| crate::mesh::NAMES.iter().position(|m| *m == n).unwrap_or(0);
        let (mound, aim) = (by_name("mound"), by_name("aim"));
        let (crown, shield) = (by_name("crown"), by_name("shield"));
        for (u, b) in poses {
            let slot = u.slot as usize;
            let t = &g.rules.tiers[u.tier as usize];
            let mine = u.slot == g.you;
            let (base, accent) = livery(if mine { g.career.skin() } else { 0 }, g.rules.colors[slot]);
            let c = rgb(base);
            let l = &mut self.look[slot];
            let angle = g.rules.chute[u.chute as usize];
            l.chute += wrap(angle - l.chute as f64) as f32 * (1.0 - (-dt * 16.0).exp());
            let running = !matches!(u.status, wire::ST_STALL | wire::ST_BURIED) && !g.snap.over;
            l.auger = (l.auger + if running { dt * 13.0 } else { 0.0 }) % std::f32::consts::TAU;
            let sunk = if u.status == wire::ST_BURIED { 1.0 } else { 0.0 };
            l.sink += (sunk - l.sink) * (1.0 - (-dt * 7.0).exp());
            l.flash = if u.status == wire::ST_STALL {
                0.35 + 0.35 * (self.time * 18.0).sin()
            } else {
                l.flash * (-dt * 9.0).exp()
            };
            let pop = self.pop[slot];
            if pop > l.last_pop && (b.x as f32 - self.at[0]).hypot(b.y as f32 - self.at[1]) < r {
                self.fx.burst([b.x as f32, 0.9, b.y as f32], c);
            }
            l.last_pop = pop;
            let l = *l;
            let s = 1.0 + (pop * std::f32::consts::PI).sin() * 0.35;
            let jitter = match u.status {
                wire::ST_STALL => (self.time * 70.0).sin() * 0.05,
                _ if running && !mine => {
                    (self.time * 42.0 + slot as f32).sin() * 0.008 * (1.0 + u.blow.min(60) as f32 * 0.03)
                }
                _ => 0.0,
            };
            let model = &g.models[u.tier as usize];
            let (x, z) = (b.x as f32 + jitter, b.y as f32);
            let y = -l.sink * 1.1;
            list.push(Instance {
                model: u.tier as usize,
                f: [
                    x,
                    y + jitter,
                    z,
                    b.h as f32,
                    s,
                    s,
                    s,
                    l.chute,
                    c[0],
                    c[1],
                    c[2],
                    l.auger,
                    l.flash + pop,
                    2.0,
                    1.0,
                    accent as f32,
                    model.pivot[0],
                    0.0,
                    model.pivot[1],
                    model.pivot[2],
                ],
            });
            if self.leader == Some(u.slot) && u.status != wire::ST_BURIED {
                let height = 3.25 + u.tier as f32 * 0.39;
                let bob = (self.time * 4.0).sin() * 0.09;
                list.push(Instance::marker(crown, [x, height * s + bob, z], 0.0, 1.0));
            }
            if u.status == wire::ST_GHOST {
                list.push(Instance::marker(shield, [x, 0.64, z], self.time * 1.9, t.radius as f32 + 0.92));
            }
            if l.sink > 0.02 {
                let k = l.sink * (0.7 + t.radius as f32 * 0.55);
                list.push(Instance::marker(mound, [x, 0.0, z], slot as f32, k));
            }
            if mine && g.mode != Mode::Watch && running {
                let a = b.h + g.rules.chute[g.chute as usize];
                let (ax, az, d) = throw_target(&g.raster, b.x, b.y, a, t.range);
                let h = cell_at(ax, az).map_or(0.0, |i| self.snow.depth(i) * PILE);
                let k = t.splash as f32 * (1.0 + 0.05 * (self.time * 5.0).sin());
                let fire = g.map.fires.iter().any(|f| (f.x - ax).hypot(f.y - az) < g.rules.fire_radius);
                let c = rgb(if fire {
                    0xffbb20
                } else if d < t.range {
                    0xffffff
                } else {
                    g.rules.colors[slot]
                });
                let mut ring = Instance::marker(aim, [ax as f32, h + 0.14, az as f32], self.time * 0.6, k);
                ring.f[8..11].copy_from_slice(&c);
                list.push(ring);
            }
            if mine && g.mode != Mode::Watch && !g.snap.over {
                list.extend(self.pull(g, b, t, dt));
            }
            if mine {
                let top = t.speed as f32 * 1.15;
                let blow = (u.blow as f32 / 40.0).min(1.0);
                self.levels = [(b.v as f32 / top).min(1.0), blow, u.tier as f32 / 4.0, u.jam as f32 / 100.0];
            }
            self.spray(g, u, b, dt, running);
        }
        list.sort_by_key(|i| i.model);
        self.batches.clear();
        for (n, i) in list.iter().enumerate() {
            self.instances.extend(i.f);
            match self.batches.last_chunk_mut::<3>() {
                Some([m, _, count]) if *m == i.model as u32 => *count += 1,
                _ => self.batches.extend([i.model as u32, n as u32, 1]),
            }
        }
    }

    fn spray(&mut self, g: &Game, u: &Unit, b: &Body, dt: f32, running: bool) {
        let far = (b.x as f32 - self.at[0]).hypot(b.y as f32 - self.at[1]) > self.distance() * 1.6;
        if far {
            return;
        }
        if u.status == wire::ST_STALL {
            for _ in 0..self.fx.some(22.0, dt) {
                let (vx, vz, life) = (self.fx.r(-0.5, 0.5), self.fx.r(-0.5, 0.5), self.fx.r(0.5, 1.0));
                let p = [b.x as f32, 1.2, b.y as f32];
                let c = [0.24, 0.26, 0.3];
                self.fx.add(Bit {
                    p,
                    v: [vx, 2.2, vz],
                    drag: 1.0,
                    life,
                    size: 0.3,
                    grow: 3.0,
                    c,
                    a: 0.5,
                    ..Bit::default()
                });
            }
        }
        if !running || u.blow == 0 {
            return;
        }
        let t = &g.rules.tiers[u.tier as usize];
        let model = &g.models[u.tier as usize];
        let a0 = b.h + g.rules.chute[u.chute as usize];
        let (_, _, dist) = throw_target(&g.raster, b.x, b.y, a0, t.range);
        let time = (g.rules.flight_base + g.rules.flight_per_m * dist) as f32;
        let tint = rgb(g.rules.colors[u.slot as usize]);
        let white = |k: f32| [0.97 + (tint[0] - 0.97) * k, 0.98 + (tint[1] - 0.98) * k, 1.0 + (tint[2] - 1.0) * k];
        let (hs, hc) = (b.h.sin() as f32, b.h.cos() as f32);
        let (x, z) = (b.x as f32 + hc * model.pivot[0], b.y as f32 + hs * model.pivot[0]);
        // A sheet of snow out of the chute.
        let rate = 90.0 + (u.blow as f32).min(70.0) * 7.0;
        for _ in 0..self.fx.some(rate, dt) {
            let a = a0 as f32 + self.fx.r(-0.09, 0.09);
            let d = dist as f32 * self.fx.r(0.82, 1.1);
            let (out, up) = (model.spout[1], model.spout[0]);
            let start = [x + a.cos() * out, up, z + a.sin() * out];
            let end = [b.x as f32 + a.cos() * d, 0.3, b.y as f32 + a.sin() * d];
            let life = time * self.fx.r(0.94, 1.1);
            let g = 16.0;
            let v =
                [(end[0] - start[0]) / life, (end[1] - start[1]) / life + g * life / 2.0, (end[2] - start[2]) / life];
            let size = self.fx.r(0.09, 0.25);
            let c = white(self.fx.r(0.0, 0.32));
            self.fx.add(Bit { p: start, v, g, life, size, grow: 1.7, c, a: 0.95, lands: true, ..Bit::default() });
        }
        // Powder kicked up where the blades bite.
        for _ in 0..self.fx.some(26.0, dt) {
            let side = self.fx.r(-0.5, 0.5) * t.width as f32;
            let f = t.front as f32;
            let p = [b.x as f32 + hc * f - hs * side, 0.35, b.y as f32 + hs * f + hc * side];
            let v = [hc * 1.5 + self.fx.r(-1.0, 1.0), self.fx.r(0.6, 2.0), hs * 1.5 + self.fx.r(-1.0, 1.0)];
            self.fx.add(Bit {
                p,
                v,
                g: 4.0,
                drag: 1.5,
                life: 0.4,
                size: 0.2,
                grow: 2.0,
                c: white(0.0),
                a: 0.55,
                ..Bit::default()
            });
        }
    }

    fn fires(&mut self, g: &Game, dt: f32) {
        for (n, f) in g.map.fires.iter().enumerate() {
            let (x, z) = (f.x as f32, f.y as f32);
            let hot = g.snap.sunny && g.rules.gold_rush;
            let fuel = g.snap.fires.get(n).copied().unwrap_or(0) as f32 / 255.0;
            let rate = if hot { 30.0 } else { 9.0 };
            for _ in 0..self.fx.some(rate + 35.0 * fuel, dt) {
                let p = [x + self.fx.r(-0.5, 0.5), 1.2, z + self.fx.r(-0.5, 0.5)];
                let v = [self.fx.r(-0.5, 0.5), self.fx.r(1.8, 3.6), self.fx.r(-0.5, 0.5)];
                let (c, life) = ([1.0, self.fx.r(0.46, 0.9), 0.12], self.fx.r(0.5, 1.1));
                let size = if hot { 0.22 } else { 0.12 };
                self.fx.add(Bit { p, v, drag: 0.4, life, size, grow: 0.3, c, a: 1.0, star: hot, ..Bit::default() });
            }
            for _ in 0..self.fx.some(4.0 + fuel * 14.0, dt) {
                let p = [x + self.fx.r(-0.4, 0.4), 1.9, z];
                let v = [0.5, self.fx.r(1.2, 1.9), -0.3];
                let c = if fuel > 0.0 { [1.0; 3] } else { [0.62, 0.62, 0.66] };
                self.fx.add(Bit { p, v, life: 1.8, size: 0.4, grow: 3.4, c, a: 0.16, ..Bit::default() });
            }
        }
    }

    /// Gold zones sparkle and heated ones steam.
    fn zones(&mut self, g: &Game, dt: f32) {
        let reach = self.distance() * self.aspect().max(1.0) * 0.65;
        for (n, (z, s)) in g.map.zones.iter().zip(&g.snap.zones).enumerate() {
            let gold = self.gold == Some(n);
            if !gold && s.state != 2 {
                continue;
            }
            for r in &z.rects {
                if (r.x as f32 + r.w as f32 * 0.5 - self.at[0]).abs() > reach + r.w as f32 * 0.5
                    || (r.y as f32 + r.h as f32 * 0.5 - self.at[1]).abs() > reach + r.h as f32 * 0.5
                {
                    continue;
                }
                let rate = if gold { 0.095 } else { 0.02 };
                for _ in 0..self.fx.some((r.w * r.h) as f32 * rate, dt) {
                    let (x, y) = (self.fx.rng.range(r.x, r.x + r.w) as f32, self.fx.rng.range(r.y, r.y + r.h) as f32);
                    if gold {
                        let h = cell_at(x as f64, y as f64).map_or(0.0, |i| self.snow.depth(i) * PILE);
                        let size = self.fx.r(0.13, 0.33);
                        let p = [x, h + 0.15, y];
                        self.fx.add(Bit {
                            p,
                            v: [0.0, 1.1, 0.0],
                            life: 0.85,
                            size,
                            grow: 0.3,
                            c: [1.0, 0.67, 0.02],
                            a: 1.0,
                            star: true,
                            ..Bit::default()
                        });
                        continue;
                    }
                    let v = [self.fx.r(-0.2, 0.4), self.fx.r(0.5, 1.0), 0.0];
                    let c = [1.0, 1.0, 1.0];
                    self.fx.add(Bit {
                        p: [x, 0.1, y],
                        v,
                        life: 1.6,
                        size: 0.5,
                        grow: 2.4,
                        c,
                        a: 0.13,
                        ..Bit::default()
                    });
                }
            }
        }
    }

    /// Falling snow, worked out from the clock rather than remembered.
    fn flakes(&mut self, _g: &Game) {
        let a = 0.75 * (1.0 - self.warmth);
        if a < 0.02 {
            return;
        }
        let d = self.distance();
        let (w, h, dep) = (d * self.aspect().max(0.9) * 1.1, 9.0, d * 1.1);
        for i in 0..150 {
            let f = |k: f32| (i as f32 * k).fract();
            let (a1, b1, c1) = (f(0.754_878), f(0.569_84), f(0.618_034));
            let fall = (c1 - self.time * (0.12 + 0.07 * a1)).rem_euclid(1.0);
            let wrap = |v: f32, centre: f32, size: f32| (v * size - centre).rem_euclid(size) - size / 2.0 + centre;
            let x = wrap(a1 + self.time * 0.012, self.at[0], w) + (self.time * 0.9 + i as f32).sin() * 0.3;
            let z = wrap(b1, self.at[1], dep);
            let edge = (fall * 8.0).min((1.0 - fall) * 8.0).min(1.0);
            self.fx.draw([x, fall * h, z], 0.055 + 0.05 * c1, [1.0; 3], a * edge);
        }
    }

    fn lay_out(&mut self, g: &Game) {
        let (sin, cos) = TILT.sin_cos();
        let d = self.distance();
        let a = self.aspect();
        let wobble = [(self.time * 61.0).sin() * self.shake * 0.35, (self.time * 47.0).cos() * self.shake * 0.35];
        let at = [self.at[0] + wobble[0], 0.0, self.at[1] + wobble[1]];
        let eye = [at[0], d * sin, at[2] + d * cos];
        let proj = math::perspective(FOV, a, 2.0, d * 2.2 + 30.0);
        self.vp = math::mul(&proj, &math::look_at(eye, at, [0.0, 1.0, 0.0]));

        // Late-morning light that climbs and warms when the sun comes out.
        let w = self.warmth;
        let sun = math::norm([-0.52, 0.78 + 0.25 * w, 0.42 - 0.1 * w]);
        let r = d * a.max(1.0) * 0.52 + 6.0;
        let texel = r * 2.0 / 2048.0;
        let mid = [at[0], 0.0, at[2] - d * 0.1];
        let mut light =
            math::look_at([mid[0] + sun[0] * 70.0, sun[1] * 70.0, mid[2] + sun[2] * 70.0], mid, [0.0, 0.0, -1.0]);
        // Whole texels only, or shadow edges crawl as the camera moves.
        for k in [12, 13] {
            light[k] = (light[k] / texel).round() * texel;
        }
        let light = math::mul(&math::ortho(r, r, 1.0, 160.0), &light);

        // The snow squares in view, kept on the cell grid.
        let (top, bottom) = (self.ground(0.0, 0.0), self.ground(0.0, 1.0));
        let right = self.ground(1.0, 0.0);
        let snap = |v: f64| (v as f32 / STEP).floor() * STEP;
        let (x0, x1) = (snap(top.0 - 2.0).max(0.0), (right.0 as f32 + 2.0).min(128.0));
        let (z0, z1) = (snap(top.1 - 2.0).max(0.0), (bottom.1 as f32 + 4.0).min(128.0));
        self.patch = [((x1 - x0) / STEP).max(0.0).ceil() as u32, ((z1 - z0) / STEP).max(0.0).ceil() as u32];

        let u = &mut self.uniforms;
        u.clear();
        u.extend(self.vp);
        u.extend(light);
        u.extend([eye[0], eye[1], eye[2], self.time]);
        u.extend([sun[0], sun[1], sun[2], w]);
        u.extend([x0, z0, STEP, self.patch[0] as f32]);
        u.extend([self.who[0], self.who[1], proj[0], proj[5]]);
        for z in 0..16usize {
            let s = z.checked_sub(1).and_then(|z| g.snap.zones.get(z)).copied().unwrap_or_default();
            let c = rgb(g.rules.colors[s.top as usize]);
            // Presentation state 3 is the bonus zone. Its fractional part still tracks progress.
            let state = if self.gold.is_some_and(|i| i + 1 == z) { 3 } else { s.state };
            u.extend([c[0], c[1], c[2], state as f32 + s.progress as f32 / 256.0]);
        }
        for s in 0..16 {
            let c = rgb(g.rules.colors.get(s).copied().unwrap_or(0));
            u.extend([c[0], c[1], c[2], (s == g.you as usize && s > 0) as u8 as f32]);
        }
    }

    /// Where a point in the world is on screen, 0..1 with y down.
    fn on_screen(&self, p: [f32; 3]) -> (f32, f32) {
        let (x, y, _) = math::project(&self.vp, p);
        (x * 0.5 + 0.5, 0.5 - y * 0.5)
    }

    fn label(&mut self, g: &Game, poses: &[(Unit, Body)]) {
        self.marks.clear();
        let inside = |x: f32, y: f32| (-0.02..1.02).contains(&x) && (-0.02..1.02).contains(&y);
        for (u, b) in poses {
            let mut up = 2.0 + g.rules.tiers[u.tier as usize].radius as f32 * 0.7;
            if self.leader == Some(u.slot) {
                up = 4.45 + u.tier as f32 * 0.39;
            }
            let (x, y) = self.on_screen([b.x as f32, up, b.y as f32]);
            if inside(x, y) {
                let e = g.emotes[u.slot as usize];
                let e = if e.1 > 0.0 { e.0 as f32 } else { 0.0 };
                self.marks.extend([M_PLAYER, u.slot as f32, x, y, u.jam as f32 / 100.0, e]);
            }
        }
        if let Some((u, b)) = poses.iter().find(|p| p.0.slot == g.you && g.mouse_steers() && !g.snap.over) {
            // Just past the blades, on the side the mouse has asked for.
            let (sin, cos) = g.want.sin_cos();
            let out = g.rules.tiers[u.tier as usize].front + 1.1;
            let (x, y) = self.on_screen([(b.x + cos * out) as f32, 0.0, (b.y + sin * out) as f32]);
            let turn = (sin as f32 * TILT.sin()).atan2(cos as f32);
            self.marks.extend([M_HEADING, u.slot as f32, x, y, turn, 0.0]);
        }
        if self.ball.radius > 0.0 && g.mode != Mode::Watch && !g.snap.over {
            let [x, y, z] = self.ball.at;
            let (x, y) = self.on_screen([x, y + self.ball.radius, z]);
            if inside(x, y) {
                let worth = g.pots[g.you as usize % SLOTS].round();
                self.marks.extend([M_POT, g.you as f32, x, y, worth, g.climb().unwrap_or(0) as f32]);
            }
        }
        // The nearest fire, pinned to the edge of the screen when it's out of sight.
        let away = |p: &snowblower_sim::maps::Point| (p.x as f32 - self.at[0]).hypot(p.y as f32 - self.at[1]);
        if let Some((n, f)) = g.map.fires.iter().enumerate().min_by(|a, b| away(a.1).total_cmp(&away(b.1))) {
            let (x, y) = self.on_screen([f.x as f32, 1.0, f.y as f32]);
            if !inside(x, y) && g.mode != Mode::Watch {
                let (dx, dy) = (x - 0.5, y - 0.5);
                // Higher at the bottom, clear of the HUD.
                let edge = if dy > 0.0 { 0.33 } else { 0.42 };
                let side = 0.5 - 38.0 / self.view.0.max(200.0);
                let k = (side / dx.abs().max(1e-3)).min(edge / dy.abs().max(1e-3));
                let turn = (dy / self.aspect()).atan2(dx);
                self.marks.extend([M_FIRE, n as f32, 0.5 + dx * k, 0.5 + dy * k, turn, 0.0]);
            }
        }
        let player =
            poses.iter().find(|(u, _)| u.slot == g.you).map(|(_, b)| self.on_screen([b.x as f32, 1.0, b.y as f32]));
        for (n, (z, s)) in g.map.zones.iter().zip(&g.snap.zones).enumerate() {
            if s.state != 1 {
                continue;
            }
            let r = z.rects.iter().fold((128.0f64, 128.0f64, 0.0f64, 0.0f64), |a, r| {
                (a.0.min(r.x), a.1.min(r.y), a.2.max(r.x + r.w), a.3.max(r.y + r.h))
            });
            let (x, y) = self.on_screen([(r.0 + r.2) as f32 / 2.0, 1.0, (r.1 + r.3) as f32 / 2.0]);
            // The HUD already shows progress while inside a zone. Keep the
            // floating progress label clear of the player's machine.
            if let Some((px, py)) = player {
                let dx = (x - px) * self.view.0;
                let dy = (y - py).abs() * self.view.1;
                if (-184.0..72.0).contains(&dx) && dy < 66.0 {
                    continue;
                }
            }
            if inside(x, y) {
                self.marks.extend([M_ZONE, n as f32, x, y, s.progress as f32 / 255.0, s.top as f32]);
            }
        }
    }

    fn minimap(&mut self, g: &Game, poses: &[(Unit, Body)]) {
        let colour = g.rules.colors.map(|c| [(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        for (i, px) in self.mini.chunks_exact_mut(4).enumerate() {
            let v = g.cells[i];
            let z = g.raster.zone[i] as usize;
            let zone = z.checked_sub(1).and_then(|z| g.snap.zones.get(z));
            let c = if g.raster.solid[i] {
                [120, 132, 148]
            } else if let Some(s) = zone.filter(|s| s.state == 2) {
                colour[s.top as usize]
            } else if self.gold.is_some_and(|i| i + 1 == z) {
                [255, 190, 11]
            } else if v & 15 > 0 {
                // A found zone shows its shape through the snow.
                if zone.is_some_and(|s| s.state == 1) { [112, 218, 254] } else { [240, 245, 251] }
            } else {
                let c = colour[(v >> 4).min(14) as usize];
                c.map(|c| (c as u16 * 2 / 3 + 78) as u8)
            };
            px.copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
        for f in &g.map.fires {
            self.dot(f.x, f.y, 5.5, [255, 106, 19]);
        }
        for (u, b) in poses.iter().filter(|p| p.0.slot != g.you) {
            if self.leader == Some(u.slot) {
                self.dot(b.x, b.y, 7.5, [255, 205, 34]);
            }
            self.dot(b.x, b.y, 4.5, colour[u.slot as usize]);
        }
        if let Some((u, b)) = poses.iter().find(|p| p.0.slot == g.you) {
            self.dot(b.x, b.y, 8.0, colour[u.slot as usize]);
        }
        self.mini_version += 1;
    }

    fn dot(&mut self, x: f64, y: f64, r: f32, c: [u8; 3]) {
        let (cx, cy) = ((x / CELL) as f32, (y / CELL) as f32);
        let n = r as i32 + 1;
        for dy in -n..=n {
            for dx in -n..=n {
                let (px, py) = (cx as i32 + dx, cy as i32 + dy);
                let d = (dx as f32).hypot(dy as f32);
                if d > r || px < 0 || py < 0 || px >= MINI as i32 || py >= MINI as i32 {
                    continue;
                }
                let i = (py as usize * MINI + px as usize) * 4;
                let c = if d > r - 2.0 { [35, 39, 46] } else { c };
                self.mini[i..i + 3].copy_from_slice(&c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_sweeps_ignore_thumb_wobble_and_turns_are_continuous() {
        use snowblower_sim::drive::wrap;
        use std::f64::consts::FRAC_PI_2;
        assert_eq!(Scene::stick_angle(0.0, 0.0), None);
        for quadrant in 0..4 {
            let axis = quadrant as f64 * FRAC_PI_2;
            let mut prev = None;
            for tenth in -450i32..=450 {
                let raw = axis + (tenth as f64 / 10.0).to_radians();
                let angle = Scene::stick_angle(raw.cos(), raw.sin()).unwrap();
                let delta = wrap(angle - axis);
                if tenth.abs() < 120 {
                    assert!(delta.abs() < 1e-10);
                } else if tenth.abs() == 450 {
                    assert!(wrap(angle - raw).abs() < 1e-10);
                }
                if let Some(last) = prev {
                    assert!((-1e-10..=0.0025).contains(&(delta - last)));
                }
                prev = Some(delta);
            }
        }
    }

    #[test]
    fn garage_repaints_only_the_local_machine() {
        let mut game = Game::new(8);
        game.solo(12);
        for _ in 0..20 {
            game.frame(1.0 / 30.0);
        }
        let stock = game.scene.instances.clone();
        let uniforms = game.scene.uniforms.clone();
        game.career.restore(br#"{"xp":3000,"skin":5}"#);
        game.frame(0.0);
        // No change in territory, aim, opponents, props, shadows or lighting.
        assert_eq!(uniforms, game.scene.uniforms);
        let mut changed = 0;
        for (a, b) in stock.chunks_exact(INSTANCE).zip(game.scene.instances.chunks_exact(INSTANCE)) {
            if a[8..11] == b[8..11] {
                continue;
            }
            changed += 1;
            assert_eq!(a[8..11], rgb(game.rules.colors[game.you as usize]));
            assert_eq!(b[8..11], rgb(0x16243c));
            assert_eq!(b[15] as u32, 0xffc536);
        }
        assert_eq!(changed, 1);
    }

    #[test]
    fn gold_highlight_requires_support_from_the_server() {
        let mut game = Game::new(8);
        game.solo(12);
        game.frame(0.1);
        let gold = game.gold_zone().unwrap();
        let zone_state = 48 + (gold + 1) * 4 + 3;
        assert_eq!(game.scene.uniforms[zone_state].floor(), 3.0);
        game.rules.gold_rush = false;
        game.frame(0.1);
        assert!(game.scene.uniforms[zone_state] < 2.0);
    }
}
