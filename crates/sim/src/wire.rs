//! What goes over the socket. Little-endian binary for the 20 Hz stream, JSON for everything rare.
//!
//! Client to server, binary: `[1][seq u16][heading i16][chute u8]` an input; `[2][emote u8]`.
//! Server to client, binary: `[1]` a snapshot, `[2]` the whole snow grid.

use crate::config::*;
use crate::maps::MapDef;
use crate::names;
use crate::world::{Phase, Player, Status, World};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

pub const C_INPUT: u8 = 1;
pub const C_EMOTE: u8 = 2;
pub const S_SNAP: u8 = 1;
pub const S_GRID: u8 = 2;

pub const ST_STALL: u8 = 1;
pub const ST_BURIED: u8 = 2;
pub const ST_GHOST: u8 = 3;

/// Position resolution: 1/512 m, so the whole world fits a u16.
pub const POS: f64 = 512.0;

pub fn angle_to_wire(a: f64) -> i16 {
    (crate::drive::wrap(a) / PI * 32767.0).round() as i16
}
pub fn angle_from_wire(a: i16) -> f64 {
    a as f64 / 32767.0 * PI
}

#[derive(Debug, PartialEq)]
pub enum ClientMsg {
    Input { seq: u16, want: f64, chute: u8 },
    Emote(u8),
}

pub fn parse_client(b: &[u8]) -> Option<ClientMsg> {
    match *b {
        [C_INPUT, s0, s1, h0, h1, chute] if chute < 5 => Some(ClientMsg::Input {
            seq: u16::from_le_bytes([s0, s1]),
            want: angle_from_wire(i16::from_le_bytes([h0, h1])),
            chute,
        }),
        [C_EMOTE, e] if e < EMOTES => Some(ClientMsg::Emote(e)),
        _ => None,
    }
}

pub fn input_msg(seq: u16, want: f64, chute: u8) -> Vec<u8> {
    let mut v = vec![C_INPUT];
    v.extend(seq.to_le_bytes());
    v.extend(angle_to_wire(want).to_le_bytes());
    v.push(chute);
    v
}

fn status(p: &Player) -> u8 {
    match p.status {
        Status::Driving => 0,
        Status::Stalled => ST_STALL,
        Status::Buried => ST_BURIED,
        Status::Ghost => ST_GHOST,
    }
}

/// The part of a snapshot everyone gets. Call once a tick, before `World::clean`.
pub fn common(w: &World) -> Vec<u8> {
    let mut v = Vec::with_capacity(512 + w.dirty.len() * 3);
    v.push(w.count() as u8);
    for (slot, p) in w.players.iter().enumerate() {
        let Some(p) = p else { continue };
        v.push(slot as u8);
        v.extend(((p.body.x * POS).round().clamp(0.0, 65535.0) as u16).to_le_bytes());
        v.extend(((p.body.y * POS).round().clamp(0.0, 65535.0) as u16).to_le_bytes());
        v.extend(angle_to_wire(p.body.h).to_le_bytes());
        v.push((p.body.v * 16.0).round().clamp(0.0, 255.0) as u8);
        v.push(p.tier as u8 | p.chute << 4);
        v.push(status(p));
        v.push(p.jam.round() as u8);
        v.push(p.blow.clamp(0.0, 255.0) as u8);
        v.extend((p.score.round().max(0.0) as u32).to_le_bytes());
    }
    v.push(w.zones.len() as u8);
    for z in &w.zones {
        v.push((z.progress() * 255.0).floor() as u8);
        v.push(z.top);
        v.push(if z.done { 2 } else { z.found as u8 });
    }
    v.push(w.fires.len() as u8);
    for f in &w.fires {
        v.push((f / FIRE_HOLD * 255.0).clamp(0.0, 255.0) as u8);
    }
    v.extend((w.dirty.len().min(65535) as u16).to_le_bytes());
    for &i in w.dirty.iter().take(65535) {
        v.extend(i.to_le_bytes());
        v.push(w.cells[i as usize]);
    }
    v
}

/// A snapshot for one player: the header, their own exact state, then the common part.
pub fn snapshot(w: &World, slot: u8, common: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(common.len() + 40);
    v.push(S_SNAP);
    v.extend(w.tick.to_le_bytes());
    let (phase, left) = match w.phase {
        Phase::Play => (0u8, (SUN_AT * TICK_HZ).saturating_sub(w.tick - w.started)),
        Phase::Over(t) => (1, t.saturating_sub(w.tick)),
    };
    v.push(phase | (w.sun.is_some() as u8) << 1);
    v.extend((left.min(65535) as u16).to_le_bytes());
    v.push((w.remaining as f64 / w.initial as f64 * 255.0).min(255.0) as u8);
    let me = w.players.get(slot as usize).and_then(|p| p.as_ref());
    v.push(me.is_some() as u8);
    if let Some(p) = me {
        v.extend(p.ack.to_le_bytes());
        for f in [p.body.x, p.body.y, p.body.h, p.body.v] {
            v.extend((f as f32).to_le_bytes());
        }
        let (a, b) = (TIERS[p.tier].xp, TIERS.get(p.tier + 1).map_or(0.0, |t| t.xp));
        v.push(if b > a { ((p.xp - a) / (b - a) * 255.0).clamp(0.0, 255.0) as u8 } else { 255 });
        v.push(if p.status == Status::Driving { 0 } else { p.until.saturating_sub(w.tick).min(255) as u8 });
        v.push(p.streak.min(255) as u8);
    }
    v.extend(common);
    v
}

pub fn grid(w: &World) -> Vec<u8> {
    let mut v = Vec::with_capacity(CELLS + 1);
    v.push(S_GRID);
    v.extend(&w.cells);
    v
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RosterEntry {
    pub slot: u8,
    pub name: String,
    pub bot: bool,
    pub session: u32,
    pub streak: u32,
}

pub fn roster(w: &World) -> Vec<RosterEntry> {
    let entry = |(slot, p): (usize, &Option<Player>)| {
        p.as_ref().map(|p| RosterEntry {
            slot: slot as u8,
            name: names::name(p.name),
            bot: p.bot,
            session: p.session.round() as u32,
            streak: p.streak,
        })
    };
    w.players.iter().enumerate().filter_map(entry).collect()
}

/// Server messages that are JSON.
#[derive(Serialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum Text<'a> {
    /// You're in: what you are, the rules, and where you're playing.
    Welcome {
        you: u8,
        arena: &'a str,
        resume: &'a str,
        rules: &'a Rules,
        map: &'a MapDef,
        round: u32,
        roster: Vec<RosterEntry>,
    },
    /// A new round; the grid follows.
    Round {
        map: &'a MapDef,
        round: u32,
        roster: Vec<RosterEntry>,
    },
    Roster {
        roster: Vec<RosterEntry>,
    },
    Event {
        e: &'a crate::world::Event,
    },
}
