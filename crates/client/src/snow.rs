//! The snow as drawn: the server's blocky cells, eased so paths open and piles rise.

use snowblower_sim::config::{CELLS, GRID};
use snowblower_sim::maps::Raster;

/// How long thrown snow sparkles, seconds.
const SPARKLE: f32 = 1.0;

pub struct Snow {
    shown: Vec<f32>,
    fresh: Vec<f32>,
    live: Vec<u16>,
    is_live: Vec<bool>,
    /// RGBA8, one texel a cell: depth (0..255 is 0..15), slot, sparkle, zone | 128 where solid.
    pub tex: Vec<u8>,
    /// Rows changed since last frame, first and one past the last.
    pub rows: (usize, usize),
}

impl Default for Snow {
    fn default() -> Self {
        Self::new()
    }
}

impl Snow {
    pub fn new() -> Self {
        Self {
            shown: vec![0.0; CELLS],
            fresh: vec![0.0; CELLS],
            live: Vec::new(),
            is_live: vec![false; CELLS],
            tex: vec![0; CELLS * 4],
            rows: (0, GRID),
        }
    }

    /// One with no grid, to stand in while the real one is borrowed.
    pub fn none() -> Self {
        Self {
            shown: Vec::new(),
            fresh: Vec::new(),
            live: Vec::new(),
            is_live: Vec::new(),
            tex: Vec::new(),
            rows: (0, 0),
        }
    }

    /// A whole new grid, shown at once.
    pub fn relay(&mut self, cells: &[u8], raster: &Raster) {
        self.live.clear();
        self.is_live.fill(false);
        self.fresh.fill(0.0);
        for (i, &v) in cells.iter().enumerate() {
            self.shown[i] = (v & 15) as f32;
            let t = &mut self.tex[i * 4..i * 4 + 4];
            t.copy_from_slice(&[(v & 15) * 17, v >> 4, 0, raster.zone[i] | (raster.solid[i] as u8) << 7]);
        }
        self.rows = (0, GRID);
    }

    pub fn change(&mut self, i: usize, old: u8, new: u8) {
        if new & 15 > old & 15 && new >> 4 != 0 {
            self.fresh[i] = 1.0;
        }
        self.wake(i);
    }

    pub fn wake(&mut self, i: usize) {
        if !self.is_live[i] {
            self.is_live[i] = true;
            self.live.push(i as u16);
        }
    }

    /// `mine(i)` says a cell is mine ahead of the server saying so.
    pub fn frame(&mut self, dt: f32, cells: &[u8], you: u8, mine: impl Fn(usize) -> bool) {
        let (down, up) = (1.0 - (-dt * 16.0).exp(), 1.0 - (-dt * 9.0).exp());
        let (mut lo, mut hi) = (GRID, 0);
        let Self { shown, fresh, live, is_live, tex, .. } = self;
        live.retain(|&i| {
            let i = i as usize;
            let ahead = mine(i);
            let v = if ahead { you << 4 } else { cells[i] };
            let to = (v & 15) as f32;
            let d = to - shown[i];
            shown[i] = if d.abs() < 0.06 { to } else { shown[i] + d * if d < 0.0 { down } else { up } };
            fresh[i] = if to == 0.0 { 0.0 } else { (fresh[i] - dt / SPARKLE).max(0.0) };
            let t = &mut tex[i * 4..i * 4 + 3];
            t.copy_from_slice(&[(shown[i] * 17.0).round() as u8, v >> 4, (fresh[i] * 255.0) as u8]);
            lo = lo.min(i / GRID);
            hi = hi.max(i / GRID + 1);
            let on = ahead || shown[i] != to || fresh[i] > 0.0;
            is_live[i] = on;
            on
        });
        self.rows = if lo < hi { (lo, hi) } else { (0, 0) };
    }

    pub fn depth(&self, i: usize) -> f32 {
        self.shown[i]
    }
}
