//! One tick of driving. The server runs it for real; a client runs the same code ahead of the server to
//! predict its own machine.

use crate::config::*;
use crate::maps::Solid;
use serde::Serialize;
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Body {
    pub x: f64,
    pub y: f64,
    /// Heading, radians: 0 is east, positive turns toward south.
    pub h: f64,
    pub v: f64,
}

pub fn wrap(a: f64) -> f64 {
    let t = (a + PI) % (2.0 * PI);
    (if t < 0.0 { t + 2.0 * PI } else { t }) - PI
}

/// The cell at a point, if it is in the world.
pub fn cell_at(x: f64, y: f64) -> Option<usize> {
    let (cx, cy) = ((x / CELL).floor(), (y / CELL).floor());
    let max = GRID as f64;
    (cx >= 0.0 && cy >= 0.0 && cx < max && cy < max).then(|| cy as usize * GRID + cx as usize)
}

/// Snow just ahead of the blower, 0..1, with your own throws counted lightly.
pub fn drag_at(cells: &[u8], b: &Body, tier: &Tier, slot: u8) -> f64 {
    let (s, c) = b.h.sin_cos();
    let f = tier.front + 0.6;
    let mut sum = 0.0;
    for i in -1..=1 {
        let side = i as f64 * tier.width * 0.35;
        if let Some(i) = cell_at(b.x + c * f - s * side, b.y + s * f + c * side) {
            let v = cells[i];
            sum += (v & 15) as f64 * if v >> 4 == slot { OWN_SNOW } else { 1.0 };
        }
    }
    sum / (3.0 * MAX_DEPTH as f64)
}

pub struct Drive<'a> {
    pub want: f64,
    pub tier: &'a Tier,
    pub slot: u8,
    pub stopped: bool,
    pub boost: f64,
}

pub fn step(b: &mut Body, d: &Drive, cells: &[u8], solids: &[Solid]) {
    let tier = d.tier;
    if !d.stopped {
        let m = tier.turn * DT;
        b.h = wrap(b.h + wrap(d.want - b.h).clamp(-m, m));
    }
    let top = if d.stopped { 0.0 } else { tier.speed * d.boost * (1.0 - tier.drag * drag_at(cells, b, tier, d.slot)) };
    b.v = if b.v < top { top.min(b.v + ACCEL * DT) } else { top.max(b.v - BRAKE * DT) };
    b.x += b.h.cos() * b.v * DT;
    b.y += b.h.sin() * b.v * DT;
    (b.x, b.y) = collide(b.x, b.y, tier.radius, solids);
}

/// Pushes a round body out of every solid and back inside the world.
pub fn collide(mut x: f64, mut y: f64, r: f64, solids: &[Solid]) -> (f64, f64) {
    for s in solids {
        if s.w > 0.0 {
            let (x1, y1) = (s.x + s.w, s.y + s.h);
            if x <= s.x - r || x >= x1 + r || y <= s.y - r || y >= y1 + r {
                continue;
            }
            let (dx, dy) = (x - x.clamp(s.x, x1), y - y.clamp(s.y, y1));
            let d2 = dx * dx + dy * dy;
            if d2 >= r * r {
                continue;
            }
            if d2 > 1e-9 {
                let d = d2.sqrt();
                let k = (r - d) / d;
                x += dx * k;
                y += dy * k;
            } else {
                // The centre is inside: leave by the nearest side.
                let (l, e, t, u) = (x - s.x, x1 - x, y - s.y, y1 - y);
                let m = l.min(e).min(t).min(u);
                if m == l {
                    x = s.x - r;
                } else if m == e {
                    x = x1 + r;
                } else if m == t {
                    y = s.y - r;
                } else {
                    y = y1 + r;
                }
            }
        } else {
            let (dx, dy, rr) = (x - s.x, y - s.y, r + s.r);
            let d2 = dx * dx + dy * dy;
            if d2 >= rr * rr || d2 < 1e-9 {
                continue;
            }
            let d = d2.sqrt();
            let k = (rr - d) / d;
            x += dx * k;
            y += dy * k;
        }
    }
    (x.clamp(r, WORLD - r), y.clamp(r, WORLD - r))
}
