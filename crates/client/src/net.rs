//! Reading the server: JSON for rare things, and the 20 Hz snapshot.

use serde::Deserialize;
use snowblower_sim::config::{CELLS, Rules, TICK_HZ};
use snowblower_sim::maps::MapDef;
use snowblower_sim::wire::{self, RosterEntry};
use snowblower_sim::world::Event;

#[derive(Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum Text {
    Welcome {
        you: u8,
        arena: String,
        resume: String,
        rules: Box<Rules>,
        map: MapDef,
        round: u32,
        roster: Vec<RosterEntry>,
    },
    Round {
        map: MapDef,
        round: u32,
        roster: Vec<RosterEntry>,
    },
    Roster {
        roster: Vec<RosterEntry>,
    },
    Event {
        e: Event,
    },
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Unit {
    pub slot: u8,
    pub x: f64,
    pub y: f64,
    pub h: f64,
    pub v: f64,
    pub tier: u8,
    pub chute: u8,
    pub status: u8,
    pub jam: u8,
    pub blow: u8,
    pub score: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ZoneView {
    /// 0..255.
    pub progress: u8,
    pub top: u8,
    /// 0 hidden, 1 found, 2 done.
    pub state: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Me {
    pub ack: u16,
    pub x: f64,
    pub y: f64,
    pub h: f64,
    pub v: f64,
    pub xp: u8,
    pub left: u8,
    pub streak: u8,
}

#[derive(Clone, Debug, Default)]
pub struct Snap {
    pub tick: u32,
    pub over: bool,
    pub sunny: bool,
    /// Ticks until the next round, or until the sun.
    pub left: u16,
    pub snow: u8,
    pub me: Option<Me>,
    pub units: Vec<Unit>,
    pub zones: Vec<ZoneView>,
    pub fires: Vec<u8>,
    pub cells: Vec<(u16, u8)>,
}

pub enum Binary {
    Snap(Snap),
    Grid(Vec<u8>),
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*head)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take::<1>().map(|b| b[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.take().map(u16::from_le_bytes)
    }
    fn f32(&mut self) -> Option<f64> {
        self.take().map(f32::from_le_bytes).filter(|f| f.is_finite()).map(f64::from)
    }
}

pub fn parse_binary(b: &[u8]) -> Option<Binary> {
    let mut r = Reader(b);
    match r.u8()? {
        wire::S_GRID if r.0.len() == CELLS => Some(Binary::Grid(r.0.to_vec())),
        wire::S_SNAP => snap(&mut r).map(Binary::Snap),
        _ => None,
    }
}

fn snap(r: &mut Reader) -> Option<Snap> {
    let mut s = Snap { tick: u32::from_le_bytes(r.take()?), ..Snap::default() };
    let phase = r.u8()?;
    s.over = phase & 1 != 0;
    s.sunny = phase & 2 != 0;
    s.left = r.u16()?;
    s.snow = r.u8()?;
    if r.u8()? != 0 {
        s.me = Some(Me {
            ack: r.u16()?,
            x: r.f32()?,
            y: r.f32()?,
            h: r.f32()?,
            v: r.f32()?,
            xp: r.u8()?,
            left: r.u8()?,
            streak: r.u8()?,
        });
    }
    for _ in 0..r.u8()? {
        let slot = r.u8()?;
        let (x, y) = (r.u16()? as f64 / wire::POS, r.u16()? as f64 / wire::POS);
        let h = wire::angle_from_wire(r.u16()? as i16);
        let v = r.u8()? as f64 / 16.0;
        let kind = r.u8()?;
        let u = Unit {
            slot: slot.min(14),
            x,
            y,
            h,
            v,
            tier: (kind & 15).min(4),
            chute: (kind >> 4).min(4),
            status: r.u8()?,
            jam: r.u8()?,
            blow: r.u8()?,
            score: u32::from_le_bytes(r.take()?),
        };
        s.units.push(u);
    }
    for _ in 0..r.u8()? {
        s.zones.push(ZoneView { progress: r.u8()?, top: r.u8()?.min(14), state: r.u8()? });
    }
    for _ in 0..r.u8()? {
        s.fires.push(r.u8()?);
    }
    for _ in 0..r.u16()? {
        s.cells.push((r.u16()?, r.u8()?));
    }
    Some(s)
}

/// Seconds behind the newest snapshot that other machines are drawn, so there's always a next one to
/// move toward.
const BEHIND: f64 = 2.2 / TICK_HZ as f64;

/// Snapshots arrive with jitter; this turns them into a smooth clock to draw by.
#[derive(Default)]
pub struct Clock {
    /// The moment being drawn, in server seconds.
    pub now: f64,
    set: bool,
}

impl Clock {
    pub fn heard(&mut self, tick: u32) {
        let target = tick as f64 / TICK_HZ as f64 - BEHIND;
        let off = target - self.now;
        if !self.set || off.abs() > 0.4 {
            self.now = target;
            self.set = true;
        } else {
            self.now += off * 0.08;
        }
    }
    pub fn advance(&mut self, dt: f64) {
        self.now += dt;
    }
    pub fn reset(&mut self) {
        self.set = false;
    }
}

/// One machine's recent past.
#[derive(Default, Clone)]
pub struct Track {
    past: Vec<(f64, Unit)>,
}

impl Track {
    pub fn push(&mut self, tick: u32, u: Unit) {
        let t = tick as f64 / TICK_HZ as f64;
        if let Some((_, last)) = self.past.last() {
            // A respawn is a jump, not a slide.
            if (last.x - u.x).hypot(last.y - u.y) > 4.0 {
                self.past.clear();
            }
        }
        self.past.push((t, u));
        if self.past.len() > 12 {
            self.past.remove(0);
        }
    }

    pub fn at(&self, now: f64) -> Option<Unit> {
        let next = self.past.iter().position(|(t, _)| *t > now);
        match next {
            Some(0) => self.past.first().map(|p| p.1),
            Some(i) => {
                let ((t0, a), (t1, b)) = (self.past[i - 1], self.past[i]);
                let k = (now - t0) / (t1 - t0);
                let mut u = a;
                u.x += (b.x - a.x) * k;
                u.y += (b.y - a.y) * k;
                u.h = snowblower_sim::drive::wrap(a.h + snowblower_sim::drive::wrap(b.h - a.h) * k);
                u.v += (b.v - a.v) * k;
                Some(u)
            }
            // Ran out: coast briefly on the last heading.
            None => self.past.last().map(|&(t, mut u)| {
                let dt = (now - t).min(0.15);
                u.x += u.h.cos() * u.v * dt;
                u.y += u.h.sin() * u.v * dt;
                u
            }),
        }
    }
}
