//! An arena: a world plus the people connected to it. It decides who is in, what they're sent and when
//! bots fill in, and knows nothing about sockets, so the game server and an offline game share it.

use crate::bots::Difficulty;
use crate::config::*;
use crate::wire::{self, ClientMsg, Text};
use crate::world::{Event, World};

/// Machines an arena is topped up to with bots.
pub const FILL: usize = 8;
/// Arrivals during the opening pass can still compete for the whole round.
pub const OPENING_SECONDS: u32 = 5;
/// Ticks a dropped player's machine drives itself while they reconnect.
const HOLD: u32 = 20 * TICK_HZ;
/// Ticks without touching the controls before someone is let go.
const IDLE: u32 = 120 * TICK_HZ;
/// Inputs kept waiting: more than this means a client's clock ran ahead, so the extra are skipped.
const QUEUE: usize = 4;

pub type ConnId = u32;

#[derive(Debug, Clone, PartialEq)]
pub enum Data {
    Text(String),
    Binary(Vec<u8>),
    /// Hang up, with a reason.
    Close(&'static str),
}

#[derive(Debug, Clone)]
pub struct Out {
    /// None is everyone.
    pub to: Option<ConnId>,
    pub data: Data,
}

struct Conn {
    id: ConnId,
    slot: u8,
    resume: String,
    inputs: Vec<(u16, f64, u8)>,
    last: (f64, u8),
    active: u32,
    emote_at: u32,
}

struct Away {
    slot: u8,
    resume: String,
    until: u32,
}

pub struct Arena {
    pub id: String,
    pub world: World,
    conns: Vec<Conn>,
    away: Vec<Away>,
}

impl Arena {
    pub fn new(id: &str, seed: u64) -> Self {
        let mut world = World::new(seed);
        world.fill(FILL);
        world.events.clear();
        Self { id: id.into(), world, conns: Vec::new(), away: Vec::new() }
    }

    /// People in the arena, counting those expected back.
    pub fn people(&self) -> usize {
        self.conns.len() + self.away.len()
    }

    pub fn connected(&self) -> usize {
        self.conns.len()
    }

    /// Sits someone down: back at their own machine if `resume` is one we're holding, else at a new one.
    /// `code` is what they'd come back with: whoever has it gets the machine, so online it must be a secret.
    /// Nothing comes back if the arena is full.
    pub fn connect(&mut self, id: ConnId, name: u16, resume: Option<&str>, code: String) -> Option<Vec<Out>> {
        self.connect_at(id, name, resume, code, None)
    }

    /// Older clients and recorded demos play the original field.
    pub fn connect_at(
        &mut self,
        id: ConnId,
        name: u16,
        resume: Option<&str>,
        code: String,
        difficulty: Option<Difficulty>,
    ) -> Option<Vec<Out>> {
        // When a phone loses its signal nobody hangs up, so their old connection can still be in the seat.
        let old = resume.and_then(|r| self.conns.iter().find(|c| !r.is_empty() && c.resume == r)).map(|c| c.id);
        if let Some(old) = old {
            self.disconnect(old);
        }
        let held = resume.and_then(|r| self.away.iter().position(|a| a.resume == r));
        let slot = match held {
            Some(i) => {
                let slot = self.away.swap_remove(i).slot;
                if let Some(p) = self.world.players[slot as usize].as_mut() {
                    p.brain = None;
                }
                slot
            }
            None => {
                if self.people() >= MAX_PLAYERS {
                    return None;
                }
                if self.world.count() >= MAX_PLAYERS {
                    self.world.fill(MAX_PLAYERS - 1);
                }
                let slot = self.world.join(name, false)?;
                self.world.players[slot as usize].as_mut()?.difficulty = difficulty;
                slot
            }
        };
        // The code used to be drawn here. Still taking the numbers keeps every seed's round as it was.
        self.world.rng.bits();
        self.world.rng.bits();
        self.world.fill(FILL);
        let welcome = Text::Welcome {
            you: slot,
            arena: &self.id,
            resume: &code,
            rules: &RULES,
            map: self.world.map(),
            round: self.world.round,
            roster: wire::roster(&self.world),
        };
        let mut out = vec![
            Out { to: Some(id), data: text(&welcome) },
            Out { to: Some(id), data: Data::Binary(wire::grid(&self.world)) },
        ];
        out.extend(old.map(|old| Out { to: Some(old), data: Data::Close("moved") }));
        let tick = self.world.tick;
        self.conns.push(Conn { id, slot, resume: code, inputs: Vec::new(), last: (0.0, 0), active: tick, emote_at: 0 });
        if tick == 0 {
            self.set_field();
        }
        Some(out)
    }

    /// Pick once before the first steering decision. Everyone races the same bots.
    fn set_field(&mut self) {
        let mut sum = 0;
        let mut count = 0;
        for player in self.world.players.iter().flatten().filter(|p| !p.bot) {
            sum += player.difficulty.unwrap_or(Difficulty::STANDARD).level();
            count += 1;
        }
        if count > 0 {
            let mean = (sum + count / 2) / count;
            self.world.difficulty = Difficulty::from_level(mean).unwrap_or(Difficulty::STANDARD);
        }
    }

    /// Only count bots ahead. Losing to a friend says little about the right bot level.
    fn adjust(&mut self, results: &[crate::world::Result]) {
        if self.world.players.iter().flatten().filter(|p| p.bot).count() < FILL / 2 {
            return;
        }
        let mut ahead = 0;
        for (rank, r) in results.iter().enumerate() {
            let Some(p) = &mut self.world.players[r.slot as usize] else { continue };
            if p.bot {
                ahead += 1;
            } else if p.joined <= self.world.started + OPENING_SECONDS * TICK_HZ && (rank == 0 || ahead > 0) {
                p.difficulty = p.difficulty.map(|d| d.after(1 + ahead));
            }
        }
    }

    /// Watches without a machine.
    pub fn spectate(&mut self, id: ConnId) -> Vec<Out> {
        let w = &self.world;
        let welcome = Text::Welcome {
            you: 0,
            arena: &self.id,
            resume: "",
            rules: &RULES,
            map: w.map(),
            round: w.round,
            roster: wire::roster(w),
        };
        let out =
            vec![Out { to: Some(id), data: text(&welcome) }, Out { to: Some(id), data: Data::Binary(wire::grid(w)) }];
        let active = u32::MAX / 2;
        self.conns.push(Conn {
            id,
            slot: 0,
            resume: String::new(),
            inputs: Vec::new(),
            last: (0.0, 0),
            active,
            emote_at: 0,
        });
        out
    }

    pub fn disconnect(&mut self, id: ConnId) {
        let Some(i) = self.conns.iter().position(|c| c.id == id) else { return };
        let c = self.conns.swap_remove(i);
        if let Some(p) = self.world.players[c.slot as usize].as_mut() {
            p.brain = Some(Default::default());
        }
        self.away.push(Away { slot: c.slot, resume: c.resume, until: self.world.tick + HOLD });
    }

    pub fn message(&mut self, id: ConnId, bytes: &[u8]) {
        let tick = self.world.tick;
        let Some(c) = self.conns.iter_mut().find(|c| c.id == id) else { return };
        match wire::parse_client(bytes) {
            Some(ClientMsg::Input { seq, want, chute }) => {
                if c.last != (want, chute) {
                    c.last = (want, chute);
                    c.active = tick;
                }
                if c.inputs.len() < QUEUE * 4 {
                    c.inputs.push((seq, want, chute));
                }
            }
            Some(ClientMsg::Emote(e)) if tick >= c.emote_at => {
                c.emote_at = tick + TICK_HZ;
                let slot = c.slot;
                self.world.emote(slot, e);
            }
            _ => {}
        }
    }

    /// One step, and everything there is to send about it.
    pub fn tick(&mut self) -> Vec<Out> {
        let mut out = Vec::new();
        for c in &mut self.conns {
            while c.inputs.len() > QUEUE {
                c.inputs.remove(0);
            }
            if !c.inputs.is_empty() {
                let (seq, want, chute) = c.inputs.remove(0);
                self.world.input(c.slot, seq, want, chute);
            }
        }
        self.world.step();
        let tick = self.world.tick;
        let (gone, held) = std::mem::take(&mut self.away).into_iter().partition(|a| tick >= a.until);
        self.away = held;
        let gone: Vec<Away> = gone;
        for a in &gone {
            self.world.leave(a.slot);
        }
        if !gone.is_empty() {
            self.world.fill(FILL);
        }
        for c in &self.conns {
            if tick.saturating_sub(c.active) > IDLE {
                out.push(Out { to: Some(c.id), data: Data::Close("idle") });
            }
        }
        let events = std::mem::take(&mut self.world.events);
        let mut roster = false;
        for e in &events {
            match e {
                Event::Round => {
                    self.set_field();
                    let w = &self.world;
                    out.push(all(text(&Text::Round { map: w.map(), round: w.round, roster: wire::roster(w) })));
                    out.push(all(Data::Binary(wire::grid(w))));
                    self.world.clean();
                }
                Event::Roster => roster = true,
                Event::Over { results, .. } => {
                    self.adjust(results);
                    // The standings are public. Each connection only gets its own level.
                    for c in &self.conns {
                        let bot_level = self.world.players[c.slot as usize]
                            .as_ref()
                            .and_then(|p| p.difficulty)
                            .map(Difficulty::level);
                        let e = Event::Over { results: results.clone(), bot_level };
                        out.push(Out { to: Some(c.id), data: text(&Text::Event { e: &e }) });
                    }
                }
                e => out.push(all(text(&Text::Event { e }))),
            }
        }
        if roster {
            out.push(all(text(&Text::Roster { roster: wire::roster(&self.world) })));
        }
        let common = wire::common(&self.world);
        for c in &self.conns {
            out.push(Out { to: Some(c.id), data: Data::Binary(wire::snapshot(&self.world, c.slot, &common)) });
        }
        self.world.clean();
        out
    }
}

fn all(data: Data) -> Out {
    Out { to: None, data }
}

fn text(t: &Text) -> Data {
    Data::Text(serde_json::to_string(t).unwrap_or_default())
}
