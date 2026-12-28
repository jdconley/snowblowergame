//! Bots: they pick a zone, drive to it round the buildings, mow it, and aim the chute somewhere useful.
//! They play by a player's rules: a heading and one of five chute angles, changed a few times a second.

use crate::config::*;
use crate::drive::{cell_at, wrap};
use crate::maps::{MapDef, Raster};
use crate::rng::Rng;
use crate::world::{Status, World, centre};
use std::collections::VecDeque;
use std::f64::consts::{PI, TAU};

/// Navigation grid: metre squares.
const NAV: usize = 128;
const FAR: u16 = u16::MAX;

/// Walking distance from every square to each zone, then to each fire.
pub struct Nav {
    fields: Vec<Vec<u16>>,
}

impl Nav {
    pub fn new(map: &MapDef, raster: &Raster) -> Self {
        // A square is open if a big machine fits.
        let solids: Vec<_> = map.solids.iter().collect();
        let open: Vec<bool> = (0..NAV * NAV)
            .map(|i| {
                let (x, y) = ((i % NAV) as f64 + 0.5, (i / NAV) as f64 + 0.5);
                let r = 1.1;
                x > r
                    && y > r
                    && x < WORLD - r
                    && y < WORLD - r
                    && !solids.iter().any(|s| {
                        if s.w > 0.0 {
                            x > s.x - r && x < s.x + s.w + r && y > s.y - r && y < s.y + s.h + r
                        } else {
                            (x - s.x).hypot(y - s.y) < s.r + r
                        }
                    })
            })
            .collect();
        let mut fields = Vec::new();
        for z in 0..map.zones.len() {
            let mut seeds = Vec::new();
            for (i, &v) in raster.zone.iter().enumerate() {
                if v as usize == z + 1 {
                    let (x, y) = centre(i);
                    seeds.push(y as usize * NAV + x as usize);
                }
            }
            seeds.dedup();
            fields.push(flood(&open, &seeds));
        }
        for f in &map.fires {
            let r = FIRE_PIT + 1.2;
            let seeds: Vec<usize> = (0..16)
                .map(|k| k as f64 * TAU / 16.0)
                .map(|a| square(f.x + a.cos() * r * 1.4, f.y + a.sin() * r * 1.4))
                .collect();
            fields.push(flood(&open, &seeds));
        }
        Self { fields }
    }

    pub fn distance(&self, target: usize, x: f64, y: f64) -> f64 {
        match self.fields[target][square(x, y)] {
            FAR => 400.0,
            d => d as f64 / 10.0,
        }
    }

    /// Heading that leads down the field: looks a few squares ahead so the path is smooth.
    fn heading(&self, target: usize, x: f64, y: f64) -> Option<f64> {
        let field = &self.fields[target];
        let mut at = square(x, y);
        for _ in 0..4 {
            let best = around(at).filter(|&(n, _)| field[n] < field[at]).min_by_key(|&(n, _)| field[n]);
            match best {
                Some((n, _)) => at = n,
                None => break,
            }
        }
        let (tx, ty) = ((at % NAV) as f64 + 0.5, (at / NAV) as f64 + 0.5);
        ((tx - x).hypot(ty - y) > 0.6).then(|| (ty - y).atan2(tx - x))
    }
}

fn square(x: f64, y: f64) -> usize {
    let c = |v: f64| v.clamp(0.0, NAV as f64 - 1.0) as usize;
    c(y) * NAV + c(x)
}

/// The eight neighbours, with the step cost in tenths of a metre.
fn around(i: usize) -> impl Iterator<Item = (usize, u16)> {
    let (x, y) = ((i % NAV) as i32, (i / NAV) as i32);
    [(1, 0, 10), (-1, 0, 10), (0, 1, 10), (0, -1, 10), (1, 1, 14), (1, -1, 14), (-1, 1, 14), (-1, -1, 14)]
        .into_iter()
        .map(move |(dx, dy, c)| (x + dx, y + dy, c))
        .filter(|&(x, y, _)| x >= 0 && y >= 0 && x < NAV as i32 && y < NAV as i32)
        .map(|(x, y, c)| (y as usize * NAV + x as usize, c))
}

fn flood(open: &[bool], seeds: &[usize]) -> Vec<u16> {
    let mut d = vec![FAR; NAV * NAV];
    let mut q = VecDeque::new();
    for &s in seeds {
        if open[s] && d[s] != 0 {
            d[s] = 0;
            q.push_back(s);
        }
    }
    // Costs differ only 10 to 14, so a relaxing queue settles quickly.
    while let Some(i) = q.pop_front() {
        for (n, c) in around(i) {
            let next = d[i].saturating_add(c);
            if open[n] && next < d[n] {
                d[n] = next;
                q.push_back(n);
            }
        }
    }
    // Squares too tight for the biggest machine still lead out.
    let edge: Vec<(usize, u16)> = (0..NAV * NAV)
        .filter(|&i| d[i] == FAR)
        .filter_map(|i| around(i).map(|(n, c)| d[n].saturating_add(c + 30)).min().filter(|&v| v < FAR).map(|v| (i, v)))
        .collect();
    for (i, v) in edge {
        d[i] = v;
    }
    d
}

/// One setting for the whole field. Only the decisions change, never the machines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Difficulty(u8);

impl Difficulty {
    pub const OPENING: Self = Self(1);
    pub const STANDARD: Self = Self(5);

    pub fn from_level(level: u8) -> Option<Self> {
        (level <= Self::STANDARD.0).then_some(Self(level))
    }

    pub fn level(self) -> u8 {
        self.0
    }

    pub fn after(self, place: usize) -> Self {
        match place {
            1 => Self((self.0 + 1).min(Self::STANDARD.0)),
            2 | 3 => Self(self.0.saturating_sub(1)),
            _ => Self(self.0.saturating_sub(2)),
        }
    }

    fn tactics(self) -> Tactics {
        let (delay, focus, aggression) = match self.0 {
            0 => (24, 0.05, 0.0),
            1 => (20, 0.15, 0.0),
            2 => (16, 0.30, 0.1),
            3 => (10, 0.55, 0.35),
            4 => (5, 0.80, 0.65),
            _ => (0, 1.0, 1.0),
        };
        Tactics { delay, focus, aggression }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Tactics {
    /// Extra ticks between steering decisions.
    delay: u32,
    /// Chance to plan a zone run instead of sweeping nearby snow.
    focus: f64,
    aggression: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Brain {
    tactics: Tactics,
    goal: Option<usize>,
    /// Tick to reconsider the goal, the heading and the chute.
    plan_at: u32,
    steer_at: u32,
    aim_at: u32,
    want: f64,
    chute: u8,
    /// 0..1: how much this one likes a fight.
    spite: f64,
    ready: bool,
    stuck: u32,
    escape_until: u32,
}

pub fn think(w: &World, slot: usize, b: &mut Brain, rng: &mut Rng) -> (f64, u8) {
    let Some(p) = &w.players[slot] else { return (0.0, 2) };
    if !b.ready {
        let difficulty = if p.bot { w.difficulty } else { Difficulty::STANDARD };
        *b = Brain {
            tactics: difficulty.tactics(),
            ready: true,
            spite: rng.unit(),
            want: p.body.h,
            chute: if rng.unit() < 0.5 { 0 } else { 4 },
            ..Brain::default()
        };
    }
    let (x, y) = (p.body.x, p.body.y);
    if p.status == Status::Stalled || p.status == Status::Buried {
        b.stuck = 0;
        return (b.want, b.chute);
    }
    // Wedged against something: turn around for a moment.
    if p.body.v > 2.0 && w.tick > b.escape_until {
        b.stuck = 0;
    } else {
        b.stuck += 1;
    }
    let ahead = TIERS[p.tier].front + 0.4;
    if blocked(w, x + p.body.h.cos() * ahead, y + p.body.h.sin() * ahead) {
        b.stuck += 2;
    }
    if b.stuck > 24 {
        b.stuck = 0;
        b.escape_until = w.tick + 12;
        b.want = wrap(p.body.h + PI + rng.range(-1.2, 1.2));
    }
    if w.tick < b.escape_until {
        return (b.want, b.chute);
    }
    let done = b.goal.is_some_and(|z| w.zones[z].done);
    if done || w.tick >= b.plan_at {
        b.goal = if b.tactics.focus < 1.0 && rng.unit() >= b.tactics.focus { None } else { pick_goal(w, slot, b, rng) };
        b.plan_at = w.tick + 60 + rng.below(60) as u32;
    }
    if w.tick >= b.steer_at {
        b.want = steer(w, slot, b, rng);
        b.steer_at = w.tick + 3 + rng.below(3) as u32 + b.tactics.delay;
    }
    if w.tick >= b.aim_at {
        b.chute = aim(w, slot, b, rng);
        b.aim_at = w.tick + 6 + rng.below(8) as u32 + b.tactics.delay;
    }
    (b.want, b.chute)
}

fn blocked(w: &World, x: f64, y: f64) -> bool {
    cell_at(x, y).is_none_or(|i| w.raster.solid[i])
}

fn pick_goal(w: &World, slot: usize, b: &Brain, rng: &mut Rng) -> Option<usize> {
    let p = w.players[slot].as_ref()?;
    let mut best = (0.0, None);
    for (z, zone) in w.zones.iter().enumerate() {
        if zone.done {
            continue;
        }
        let size = zone.cells.len() as f64;
        let mine = zone.by[slot] as f64 / size;
        let dist = w.nav.distance(z, p.body.x, p.body.y);
        let left = 1.0 - zone.progress();
        // Near, mine, nearly finished and not huge for a small machine.
        let fit = 1.0 / (1.0 + size / (600.0 + 900.0 * p.tier as f64));
        let mut v = (0.35 + 1.3 * mine + 0.7 * (1.0 - left)) * fit / (dist + 12.0) * rng.range(0.7, 1.3);
        // Bolder opponents converge on the gold zone. Others work the edges.
        if w.gold == Some(z) {
            v *= 1.0 + b.spite * b.tactics.focus;
        }
        if b.goal == Some(z) {
            v *= 1.6;
        }
        if v > best.0 {
            best = (v, Some(z));
        }
    }
    best.1
}

/// Snow worth clearing at a point: the goal zone's, or any of it once the zones are done.
fn worth(w: &World, slot: usize, goal: Option<usize>, x: f64, y: f64) -> Option<f64> {
    let i = cell_at(x, y)?;
    if w.raster.solid[i] {
        return None;
    }
    let depth = (w.cells[i] & 15) as f64;
    if depth == 0.0 {
        return Some(0.0);
    }
    let own = if w.cells[i] >> 4 == slot as u8 { 0.6 } else { 1.0 };
    let z = w.raster.zone[i] as usize;
    Some(match goal {
        Some(g) if z == g + 1 => 1.0 * own,
        Some(_) => 0.05,
        None => 0.6 * own,
    })
}

fn steer(w: &World, slot: usize, b: &Brain, rng: &mut Rng) -> f64 {
    let Some(p) = &w.players[slot] else { return b.want };
    let (x, y, tier) = (p.body.x, p.body.y, &TIERS[p.tier]);
    if let Some(g) = b.goal {
        let inside = cell_at(x, y).is_some_and(|i| w.raster.zone[i] as usize == g + 1);
        if !inside && w.nav.distance(g, x, y) > 1.5 {
            return w.nav.heading(g, x, y).unwrap_or(b.want);
        }
    } else if w.sun.is_some() {
        // Once all the zones are locked, race for the double-value fires.
        // Stop following the field within throwing range to find fresh snow.
        let fires = w.zones.len()..w.zones.len() + w.fires.len();
        let nearest = fires.map(|f| (f, w.nav.distance(f, x, y))).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((f, distance)) = nearest
            && distance > tier.range
            && let Some(heading) = w.nav.heading(f, x, y)
        {
            return heading;
        }
    }
    // Look around for the richest lane.
    let mut best = (0.0, None);
    for k in 0..16 {
        let a = p.body.h + k as f64 * TAU / 16.0;
        let (s, c) = a.sin_cos();
        let mut v = 0.0;
        for step in 1..=9 {
            let d = tier.front + step as f64 * 0.9;
            let mut open = true;
            for side in [-0.3, 0.3] {
                let o = side * tier.width;
                match worth(w, slot, b.goal, x + c * d - s * o, y + s * d + c * o) {
                    Some(u) => v += u / (1.0 + step as f64 * 0.12),
                    None => open = false,
                }
            }
            if !open {
                if step < 3 {
                    v *= 0.2;
                }
                break;
            }
        }
        v *= 1.0 - 0.45 * (wrap(a - p.body.h).abs() / PI);
        if v > best.0 {
            best = (v, Some(a));
        }
    }
    if best.0 > 2.2 {
        return best.1.unwrap_or(b.want);
    }
    // Nothing close: make for the nearest patch that's left.
    let mut near = (f64::MAX, None);
    for _ in 0..80 {
        let i = match b.goal {
            Some(g) => w.zones[g].cells[rng.below(w.zones[g].cells.len())] as usize,
            None => rng.below(CELLS),
        };
        if w.cells[i] & 15 == 0 || w.raster.solid[i] {
            continue;
        }
        let (cx, cy) = centre(i);
        let d = (cx - x).hypot(cy - y);
        if d > 1.0 && d < near.0 {
            near = (d, Some((cy - y).atan2(cx - x)));
        }
    }
    near.1.or(best.1).unwrap_or(b.want)
}

/// Tries all five angles and throws where it helps most.
fn aim(w: &World, slot: usize, b: &Brain, rng: &mut Rng) -> u8 {
    let Some(p) = &w.players[slot] else { return b.chute };
    let tier = &TIERS[p.tier];
    let fires = &w.map().fires;
    let leader = w.players.iter().flatten().map(|q| q.score.round() as u32).max().unwrap_or(0);
    let mut best = (f64::MIN, b.chute);
    for (k, rel) in CHUTE_ANGLES.iter().enumerate() {
        let (x, y, d) = w.throw(p.body.x, p.body.y, p.body.h + rel, tier.range);
        let mut v = rng.range(0.0, 0.5);
        if k as u8 == b.chute {
            v += 0.4;
        }
        if k == 2 {
            v -= 1.2;
        }
        if d < tier.range * 0.5 {
            v -= 0.6;
        }
        if fires.iter().any(|f| (f.x - x).hypot(f.y - y) < FIRE_RADIUS + 0.4) {
            v += if w.sun.is_some() { 8.0 } else { 4.0 };
        }
        if let Some(i) = cell_at(x, y) {
            let z = w.raster.zone[i] as usize;
            if z > 0 {
                let zone = &w.zones[z - 1];
                v += if zone.done {
                    0.8
                } else if b.goal == Some(z - 1) {
                    if w.cells[i] & 15 == 0 { -3.0 } else { -1.2 }
                } else if zone.top != 0 && zone.top != slot as u8 {
                    (1.2 + b.spite) * b.tactics.aggression
                } else {
                    -0.3
                };
            }
        }
        for (s, q) in w.players.iter().enumerate() {
            let Some(q) = q else { continue };
            if s == slot || q.safe() {
                continue;
            }
            // Lead the target by the flight time.
            let t = FLIGHT_BASE + FLIGHT_PER_M * d;
            let (qx, qy) = (q.body.x + q.body.h.cos() * q.body.v * t, q.body.y + q.body.h.sin() * q.body.v * t);
            if (qx - x).hypot(qy - y) < tier.splash + 2.0 {
                if leader > 0 && q.score.round() as u32 == leader {
                    v += 2.0 * b.spite * b.tactics.aggression;
                }
                v += (0.8 + 3.0 * b.spite + if q.status == Status::Stalled { 1.5 } else { 0.0 }) * b.tactics.aggression;
            }
        }
        if v > best.0 {
            best = (v, k as u8);
        }
    }
    best.1
}
