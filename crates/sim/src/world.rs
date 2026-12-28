//! One arena's simulation: a fixed 20 Hz step over the snow, the machines, the zones and the fires.

use crate::bots::{self, Brain, Nav};
use crate::config::*;
use crate::drive::{self, Body, Drive, cell_at};
use crate::maps::{self, MapDef, Raster};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Driving,
    /// Jammed: stopped, and one good dump from being buried.
    Stalled,
    /// Wiped out, waiting in a snow mound.
    Buried,
    /// Just (re)spawned: can't be jammed and can't jam.
    Ghost,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub name: u16,
    pub bot: bool,
    pub(crate) joined: u32,
    pub(crate) difficulty: Option<bots::Difficulty>,
    pub body: Body,
    /// Heading the player wants, radians.
    pub want: f64,
    pub chute: u8,
    pub tier: usize,
    pub xp: f64,
    pub score: f64,
    /// Points from earlier rounds in this arena.
    pub session: f64,
    /// Rounds in a row without a wipeout (GDD 20).
    pub streak: u32,
    pub wiped: bool,
    pub jam: f64,
    /// Pressure taken since stalling.
    pub punish: f64,
    pub last_hit: u32,
    pub last_by: u8,
    pub status: Status,
    /// Tick the status ends.
    pub until: u32,
    pub grace: u32,
    /// Units of snow thrown this tick.
    pub blow: f64,
    /// Last input sequence applied, echoed back for prediction.
    pub ack: u16,
    pub brain: Option<Brain>,
}

impl Player {
    pub fn stopped(&self) -> bool {
        matches!(self.status, Status::Stalled | Status::Buried)
    }
    pub fn safe(&self) -> bool {
        matches!(self.status, Status::Buried | Status::Ghost)
    }
}

/// Snow in the air.
struct Clump {
    x: f64,
    y: f64,
    land: u32,
    units: f64,
    slot: u8,
    splash: f64,
}

#[derive(Clone, Debug)]
pub struct ZoneState {
    pub cells: Vec<u16>,
    pub cleared: u32,
    /// Cleared cells by owner; 0 is nobody (melted by the sun).
    pub by: [u32; SLOTS],
    pub found: bool,
    pub done: bool,
    /// Whoever has cleared the most; once done, whose colour it keeps.
    pub top: u8,
}

impl ZoneState {
    /// Progress to completion, 0..1.
    pub fn progress(&self) -> f64 {
        if self.done { 1.0 } else { (self.cleared as f64 / (self.cells.len() as f64 * ZONE_COMPLETE)).min(1.0) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Play,
    /// The round is over; the next starts at this tick.
    Over(u32),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Share {
    pub slot: u8,
    pub points: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Result {
    pub slot: u8,
    pub score: u32,
    pub session: u32,
    pub streak: u32,
}

/// Things worth telling people about.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "camelCase")]
pub enum Event {
    Found {
        zone: u8,
        slot: u8,
    },
    Done {
        zone: u8,
        slot: u8,
        finisher: u8,
        shares: Vec<Share>,
    },
    Stall {
        slot: u8,
        by: u8,
    },
    Wipe {
        slot: u8,
        by: u8,
    },
    Tier {
        slot: u8,
        tier: u8,
    },
    Emote {
        slot: u8,
        e: u8,
    },
    Sun,
    Over {
        results: Vec<Result>,
        /// The arena fills this in separately for each recipient.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bot_level: Option<u8>,
    },
    Round,
    Roster,
}

/// A temporary pile on previously bare ground. The visible cell still identifies
/// the thrower for drag and jamming. Only the simulation needs the buried claim.
#[derive(Clone, Copy, Default)]
struct Cover {
    owner: u8,
    passes: u8,
}

pub struct World {
    pub maps: Vec<MapDef>,
    pub map: usize,
    pub raster: Raster,
    pub nav: Nav,
    pub difficulty: bots::Difficulty,
    /// Depth in the low nibble; in the high nibble whose patch a clear cell is, or who threw the snow
    /// on a covered one (0: it fell there).
    pub cells: Vec<u8>,
    /// Tick each cell's fresh snow goes stale.
    fresh: Vec<u32>,
    cover: Vec<Cover>,
    pub dirty: Vec<u16>,
    is_dirty: Vec<bool>,
    pub players: [Option<Player>; SLOTS],
    pub zones: Vec<ZoneState>,
    pub gold: Option<usize>,
    /// Units burning in each fire.
    pub fires: Vec<f64>,
    clumps: Vec<Clump>,
    pub tick: u32,
    /// Tick the round started.
    pub started: u32,
    pub round: u32,
    pub phase: Phase,
    pub remaining: u32,
    pub initial: u32,
    /// Tick the sun came out.
    pub sun: Option<u32>,
    pub rng: Rng,
    pub events: Vec<Event>,
}

impl World {
    pub fn new(seed: u64) -> Self {
        let maps = maps::all();
        let mut rng = Rng::new(seed);
        let map = rng.below(maps.len());
        let raster = maps::rasterize(&maps[map]);
        let nav = Nav::new(&maps[map], &raster);
        let mut w = Self {
            maps,
            map,
            raster,
            nav,
            difficulty: bots::Difficulty::STANDARD,
            cells: vec![0; CELLS],
            fresh: vec![0; CELLS],
            cover: vec![Cover::default(); CELLS],
            dirty: Vec::new(),
            is_dirty: vec![false; CELLS],
            players: std::array::from_fn(|_| None),
            zones: Vec::new(),
            gold: None,
            fires: Vec::new(),
            clumps: Vec::new(),
            tick: 0,
            started: 0,
            round: 0,
            phase: Phase::Play,
            remaining: 0,
            initial: 0,
            sun: None,
            rng,
            events: Vec::new(),
        };
        w.start_round(map);
        w
    }

    pub fn map(&self) -> &MapDef {
        &self.maps[self.map]
    }

    /// Lays fresh snow on a map and puts everyone back at the edge with a shovel.
    pub fn start_round(&mut self, map: usize) {
        self.map = map % self.maps.len();
        self.raster = maps::rasterize(&self.maps[self.map]);
        self.nav = Nav::new(&self.maps[self.map], &self.raster);
        self.round += 1;
        self.started = self.tick;
        self.phase = Phase::Play;
        self.sun = None;
        self.clumps.clear();
        self.fresh.fill(0);
        self.cover.fill(Cover::default());
        self.fires = vec![0.0; self.map().fires.len()];
        self.zones = self
            .map()
            .zones
            .iter()
            .map(|_| ZoneState { cells: Vec::new(), cleared: 0, by: [0; SLOTS], found: false, done: false, top: 0 })
            .collect();
        self.reveal_gold();
        let drift = Drift::new(&mut self.rng);
        self.remaining = 0;
        for i in 0..CELLS {
            let z = self.raster.zone[i] as usize;
            if z > 0 {
                self.zones[z - 1].cells.push(i as u16);
            }
            let (x, y) = centre(i);
            let pit =
                self.map().fires.iter().any(|f| (f.x - x).powi(2) + (f.y - y).powi(2) < FIRE_RADIUS * FIRE_RADIUS);
            let depth = if self.raster.solid[i] || pit { 0 } else { drift.depth(x, y, z) };
            self.cells[i] = depth;
            self.remaining += depth as u32;
        }
        // A pit inside a zone is already clear.
        for z in 0..self.zones.len() {
            let clear = self.zones[z].cells.iter().filter(|&&i| self.cells[i as usize] & 15 == 0).count() as u32;
            self.zones[z].cleared = clear;
            self.zones[z].by[0] = clear;
        }
        self.initial = self.remaining.max(1);
        self.clean();
        for slot in 1..SLOTS {
            let Some(p) = self.players[slot].as_mut() else { continue };
            p.session += p.score;
            p.score = 0.0;
            p.xp = 0.0;
            p.tier = 0;
            p.wiped = false;
            p.jam = 0.0;
            p.status = Status::Driving;
            p.brain = p.bot.then(Brain::default);
        }
        for slot in 1..SLOTS {
            if self.players[slot].is_some() {
                self.spawn(slot, GHOST_TICKS / 2);
            }
        }
        self.events.push(Event::Round);
    }

    /// Forgets which cells changed, once they've been sent.
    pub fn clean(&mut self) {
        for i in self.dirty.drain(..) {
            self.is_dirty[i as usize] = false;
        }
    }

    pub fn count(&self) -> usize {
        self.players.iter().flatten().count()
    }

    pub fn join(&mut self, name: u16, bot: bool) -> Option<u8> {
        if self.count() >= MAX_PLAYERS {
            return None;
        }
        // Prefer a slot nobody has coloured in yet this round.
        let mut painted = [false; SLOTS];
        for &c in &self.cells {
            painted[(c >> 4) as usize % SLOTS] |= c >> 4 != 0;
        }
        for c in &self.cover {
            painted[c.owner as usize] |= c.owner != 0;
        }
        let free = |p: &bool, players: &[Option<Player>; SLOTS]| {
            (1..SLOTS).find(|&s| players[s].is_none() && painted[s] == *p)
        };
        let slot = free(&false, &self.players).or_else(|| free(&true, &self.players))?;
        if painted[slot] {
            self.disown(slot as u8);
        }
        // Give late arrivals enough reach to contest a zone. Their score
        // still starts at zero, and everyone resets on the next map.
        let tier = match (self.tick - self.started) / TICK_HZ {
            0..20 => 0,
            20..60 => 1,
            _ => 2,
        };
        self.players[slot] = Some(Player {
            name,
            bot,
            joined: self.tick,
            difficulty: None,
            body: Body::default(),
            want: 0.0,
            chute: 4,
            tier,
            xp: TIERS[tier].xp,
            score: 0.0,
            session: 0.0,
            streak: 0,
            wiped: false,
            jam: 0.0,
            punish: 0.0,
            last_hit: 0,
            last_by: 0,
            status: Status::Driving,
            until: 0,
            grace: 0,
            blow: 0.0,
            ack: 0,
            brain: bot.then(Brain::default),
        });
        self.spawn(slot, GHOST_TICKS);
        self.events.push(Event::Roster);
        Some(slot as u8)
    }

    pub fn leave(&mut self, slot: u8) {
        if self.players[slot as usize].take().is_some() {
            self.events.push(Event::Roster);
        }
    }

    /// Fills the arena to `n` machines with bots, and takes bots out to make room for people.
    pub fn fill(&mut self, n: usize) {
        while self.count() < n {
            let taken: Vec<u16> = self.players.iter().flatten().map(|p| p.name).collect();
            let mut name = (self.rng.bits() & 0x3ff) as u16;
            while taken.contains(&name) {
                name = (name + 37) & 0x3ff;
            }
            if self.join(name, true).is_none() {
                break;
            }
        }
        while self.count() > n {
            let bot = (1..SLOTS)
                .filter(|&s| self.players[s].as_ref().is_some_and(|p| p.bot))
                .min_by(|&a, &b| self.score_of(a).total_cmp(&self.score_of(b)));
            match bot {
                Some(s) => self.leave(s as u8),
                None => break,
            }
        }
    }

    fn score_of(&self, slot: usize) -> f64 {
        self.players[slot].as_ref().map_or(0.0, |p| p.score)
    }

    pub fn input(&mut self, slot: u8, seq: u16, want: f64, chute: u8) {
        if let Some(p) = self.players[slot as usize].as_mut() {
            p.ack = seq;
            if want.is_finite() {
                p.want = drive::wrap(want);
            }
            p.chute = chute.min(4);
        }
    }

    pub fn emote(&mut self, slot: u8, e: u8) {
        if self.players[slot as usize].is_some() && e < EMOTES {
            self.events.push(Event::Emote { slot, e });
        }
    }

    /// GDD 17.5: the edge spawn furthest from everyone else.
    fn spawn(&mut self, slot: usize, ghost: u32) {
        let others: Vec<(f64, f64)> = (1..SLOTS)
            .filter(|&s| s != slot)
            .filter_map(|s| self.players[s].as_ref())
            .filter(|p| p.status != Status::Buried && p.body.x > 0.0)
            .map(|p| (p.body.x, p.body.y))
            .collect();
        let far = |x: f64, y: f64| others.iter().map(|o| (o.0 - x).hypot(o.1 - y)).fold(60.0, f64::min);
        let jitter: Vec<f64> = (0..self.map().spawns.len()).map(|_| self.rng.range(0.0, 4.0)).collect();
        let spawns = &self.map().spawns;
        let best = (0..spawns.len())
            .max_by(|&a, &b| {
                (far(spawns[a].0, spawns[a].1) + jitter[a]).total_cmp(&(far(spawns[b].0, spawns[b].1) + jitter[b]))
            })
            .unwrap_or(0);
        let (x, y, h) = spawns[best];
        let until = self.tick + ghost;
        if let Some(p) = self.players[slot].as_mut() {
            p.body = Body { x, y, h, v: 0.0 };
            p.want = h;
            p.status = Status::Ghost;
            p.until = until;
            p.jam = 0.0;
            p.punish = 0.0;
        }
    }

    /// The only way a cell changes. Keeps the totals, the zone tallies and the change list honest.
    fn set(&mut self, i: usize, v: u8) {
        let old = self.cells[i];
        if old == v {
            return;
        }
        // Only the first covering starts the timer. Topping up a pile cannot
        // postpone the thaw or overwrite the original owner. Plowing cancels it.
        if v & 15 == 0 {
            self.cover[i] = Cover::default();
        } else if old & 15 == 0 {
            self.cover[i] = Cover { owner: old >> 4, passes: COVER_PASSES };
        }
        self.cells[i] = v;
        self.remaining = self.remaining + (v & 15) as u32 - (old & 15) as u32;
        if !self.is_dirty[i] {
            self.is_dirty[i] = true;
            self.dirty.push(i as u16);
        }
        let z = self.raster.zone[i] as usize;
        if z > 0 && !self.zones[z - 1].done {
            let zone = &mut self.zones[z - 1];
            if old & 15 == 0 {
                zone.cleared -= 1;
                zone.by[(old >> 4) as usize] -= 1;
            }
            if v & 15 == 0 {
                zone.cleared += 1;
                zone.by[(v >> 4) as usize] += 1;
            }
            let best = (1..SLOTS).max_by_key(|&s| zone.by[s]).unwrap_or(0);
            if zone.by[best] > zone.by[zone.top as usize] || zone.top == 0 {
                zone.top = if zone.by[best] > 0 { best as u8 } else { 0 };
            }
        }
    }

    /// Wipes a departed player's colour so the next one in the slot starts clean.
    fn disown(&mut self, slot: u8) {
        for i in 0..CELLS {
            if self.cover[i].owner == slot {
                self.cover[i].owner = 0;
            }
            if self.cells[i] >> 4 == slot {
                let z = self.raster.zone[i] as usize;
                if z > 0 && self.zones[z - 1].done && self.cells[i] & 15 == 0 {
                    continue;
                }
                self.set(i, self.cells[i] & 15);
            }
        }
        for z in &mut self.zones {
            if z.top == slot && !z.done {
                z.top = (1..SLOTS).max_by_key(|&s| z.by[s]).filter(|&s| z.by[s] > 0).unwrap_or(0) as u8;
            }
        }
    }

    pub fn step(&mut self) {
        self.tick += 1;
        if let Phase::Over(next) = self.phase {
            self.coast();
            if self.tick >= next {
                self.start_round(self.map + 1);
            }
            return;
        }
        self.think();
        for slot in 1..SLOTS {
            self.drive(slot);
        }
        self.bump();
        self.land();
        for f in &mut self.fires {
            *f = (*f - FIRE_MELT * DT).max(0.0);
        }
        self.melt();
        for z in 0..self.zones.len() {
            let zone = &self.zones[z];
            if !zone.done && zone.cleared as f64 >= zone.cells.len() as f64 * ZONE_COMPLETE {
                self.complete(z, 0);
            }
        }
        if self.remaining as f64 <= self.initial as f64 * END_SHARE {
            self.finish();
        }
    }

    fn think(&mut self) {
        for slot in 1..SLOTS {
            let Some(mut brain) = self.players[slot].as_mut().and_then(|p| p.brain.take()) else { continue };
            let mut rng = self.rng.clone();
            rng.bits();
            self.rng = rng.clone();
            let (want, chute) = bots::think(self, slot, &mut brain, &mut rng);
            if let Some(p) = self.players[slot].as_mut() {
                p.want = want;
                p.chute = chute;
                p.brain = Some(brain);
            }
        }
    }

    /// Everyone rolls to a stop while the results are up.
    fn coast(&mut self) {
        for slot in 1..SLOTS {
            let solids = &self.maps[self.map].solids;
            if let Some(p) = self.players[slot].as_mut() {
                p.blow = 0.0;
                let d = Drive { want: p.want, tier: &TIERS[p.tier], slot: slot as u8, stopped: true, boost: 1.0 };
                drive::step(&mut p.body, &d, &self.cells, solids);
            }
        }
    }

    /// Heated ground under a machine: quick, whoever owns it (GDD 14.6).
    pub fn boost_at(&self, x: f64, y: f64) -> f64 {
        let zone = cell_at(x, y).map_or(0, |i| self.raster.zone[i] as usize);
        if zone > 0 && self.zones[zone - 1].done { HEATED_BOOST } else { 1.0 }
    }

    fn drive(&mut self, slot: usize) {
        let Some(p) = self.players[slot].as_ref() else { return };
        // Statuses run out.
        if p.status != Status::Driving && self.tick >= p.until {
            match p.status {
                Status::Buried => self.spawn(slot, GHOST_TICKS),
                Status::Stalled => {
                    let grace = self.tick + GRACE_TICKS;
                    if let Some(p) = self.players[slot].as_mut() {
                        p.status = Status::Driving;
                        p.jam = 0.0;
                        p.grace = grace;
                    }
                }
                _ => {
                    if let Some(p) = self.players[slot].as_mut() {
                        p.status = Status::Driving;
                    }
                }
            }
        }
        let Some(p) = self.players[slot].as_mut() else { return };
        p.blow = 0.0;
        if p.jam > 0.0 && p.status == Status::Driving && self.tick > p.last_hit + JAM_HOLD {
            p.jam = (p.jam - JAM_DECAY).max(0.0);
        }
        let (tier, mut body, stopped, want) = (&TIERS[p.tier], p.body, p.stopped(), p.want);
        let boost = self.boost_at(body.x, body.y);
        let d = Drive { want, tier, slot: slot as u8, stopped, boost };
        drive::step(&mut body, &d, &self.cells, &self.maps[self.map].solids);
        if let Some(p) = self.players[slot].as_mut() {
            p.body = body;
        }
        if !stopped {
            self.clear(slot, tier, body);
        }
    }

    /// Takes the snow under the blower and throws it out of the chute.
    fn clear(&mut self, slot: usize, tier: &Tier, b: Body) {
        let me = slot as u8;
        let mut units = 0u32;
        let (mut xp, mut cells) = (0.0, 0u32);
        let mut pressure = [0.0; SLOTS];
        for i in swath(&b, tier) {
            if self.raster.solid[i] {
                continue;
            }
            let v = self.cells[i];
            let (depth, thrower) = (v & 15, v >> 4);
            let z = self.raster.zone[i] as usize;
            let heated = z > 0 && self.zones[z - 1].done;
            if z > 0 && !self.zones[z - 1].found {
                self.zones[z - 1].found = true;
                xp += XP_DISCOVER;
                self.events.push(Event::Found { zone: z as u8 - 1, slot: me });
            }
            if depth == 0 {
                // Bare ground nobody has claimed becomes yours; someone's patch stays theirs (GDD 14.4).
                if thrower == 0 && !heated {
                    self.set(i, me << 4);
                }
                continue;
            }
            units += depth as u32;
            if thrower != me {
                cells += 1;
                xp += if z > 0 { XP_ZONE } else { XP_NEUTRAL };
                if thrower != 0 && self.fresh[i] > self.tick {
                    pressure[thrower as usize] += depth as f64 * JAM_PER_FRESH;
                }
            }
            self.set(i, me << 4);
            if z > 0 {
                let zone = &self.zones[z - 1];
                if !zone.done && zone.cleared as f64 >= zone.cells.len() as f64 * ZONE_COMPLETE {
                    self.complete(z - 1, me);
                }
            }
        }
        for (by, &amount) in pressure.iter().enumerate() {
            if amount > 0.0 {
                self.press(slot, by, amount);
            }
        }
        self.gain(slot, cells as f64 * CELL_SCORE, xp);
        if units == 0 {
            return;
        }
        let Some(p) = self.players[slot].as_mut() else { return };
        p.blow = units as f64;
        let a = b.h + CHUTE_ANGLES[p.chute as usize];
        let reach = tier.range * self.rng.range(0.95, 1.05);
        let (x, y, dist) = self.throw(b.x, b.y, a, reach);
        let land = self.tick + ((FLIGHT_BASE + FLIGHT_PER_M * dist) / DT).round() as u32;
        self.clumps.push(Clump { x, y, land, units: units as f64, slot: me, splash: tier.splash });
    }

    /// Where a throw comes down: `range` metres out, or at the foot of the first building in the way.
    pub fn throw(&self, x: f64, y: f64, a: f64, range: f64) -> (f64, f64, f64) {
        throw_target(&self.raster, x, y, a, range)
    }

    fn gain(&mut self, slot: usize, score: f64, xp: f64) {
        let Some(p) = self.players[slot].as_mut() else { return };
        p.score += score;
        let warm = if p.tier < WARM_UNTIL_TIER { 1.0 + WARM_PER_ROUND * p.streak.min(WARM_MAX) as f64 } else { 1.0 };
        p.xp += xp * warm;
        while p.tier + 1 < TIERS.len() && p.xp >= TIERS[p.tier + 1].xp {
            p.tier += 1;
            self.events.push(Event::Tier { slot: slot as u8, tier: p.tier as u8 });
        }
    }

    /// Machines shoulder each other aside; nobody can be walled in (GDD 18).
    fn bump(&mut self) {
        for a in 1..SLOTS {
            for b in a + 1..SLOTS {
                let (Some(p), Some(q)) = (&self.players[a], &self.players[b]) else { continue };
                if p.safe() || q.safe() {
                    continue;
                }
                let (dx, dy) = (q.body.x - p.body.x, q.body.y - p.body.y);
                let (ra, rb) = (TIERS[p.tier].radius, TIERS[q.tier].radius);
                let d = dx.hypot(dy);
                if d >= ra + rb {
                    continue;
                }
                let (nx, ny) = if d > 1e-6 { (dx / d, dy / d) } else { (1.0, 0.0) };
                let push = (ra + rb - d) * 0.35;
                // The heavier machine gives less ground.
                let (ma, mb) = (ra * ra, rb * rb);
                let solids = &self.maps[self.map].solids;
                for (s, k, r) in [(a, -push * 2.0 * mb / (ma + mb), ra), (b, push * 2.0 * ma / (ma + mb), rb)] {
                    if let Some(p) = self.players[s].as_mut() {
                        (p.body.x, p.body.y) = drive::collide(p.body.x + nx * k, p.body.y + ny * k, r, solids);
                    }
                }
            }
        }
    }

    fn land(&mut self) {
        let tick = self.tick;
        let (now, later) = std::mem::take(&mut self.clumps).into_iter().partition(|c| c.land <= tick);
        self.clumps = later;
        let now: Vec<Clump> = now;
        for c in now {
            let hit = self.map().fires.iter().position(|f| (f.x - c.x).hypot(f.y - c.y) < FIRE_RADIUS);
            if let Some(f) = hit {
                self.burn(f, &c);
                continue;
            }
            if self.players[c.slot as usize].as_ref().is_some_and(|p| !p.safe()) {
                for s in 1..SLOTS {
                    let Some(p) = &self.players[s] else { continue };
                    let reach = TIERS[p.tier].radius + c.splash * 0.7;
                    if s != c.slot as usize && (p.body.x - c.x).hypot(p.body.y - c.y) < reach {
                        self.press(s, c.slot as usize, c.units * JAM_PER_UNIT);
                    }
                }
            }
            self.pile(c.x, c.y, c.splash, c.units.round() as u32, c.slot);
        }
    }

    /// GDD 16: scores at once, melts over time, and banks up around an overfull fire.
    fn burn(&mut self, f: usize, c: &Clump) {
        let take = c.units.min((FIRE_HOLD - self.fires[f]).max(0.0));
        self.fires[f] += take;
        let bonus = if self.sun.is_some() { SUNNY_FIRE_MULTIPLIER } else { 1.0 };
        self.gain(c.slot as usize, take * FIRE_SCORE * bonus, take * XP_FIRE);
        let spill = (c.units - take).round() as u32;
        if spill > 0 {
            let a = self.rng.range(0.0, std::f64::consts::TAU);
            let r = self.rng.range(FIRE_RADIUS + 0.6, FIRE_RADIUS + 2.4);
            let p = self.map().fires[f];
            self.pile(p.x + a.cos() * r, p.y + a.sin() * r, 1.2, spill, 0);
        }
    }

    /// Drops units of snow in a splash, spreading outward when the middle is full. Heated ground melts it.
    fn pile(&mut self, x: f64, y: f64, splash: f64, units: u32, slot: u8) {
        let mut left = units;
        let mut r = splash;
        while left > 0 && r < splash + 5.0 {
            let mut spots: Vec<usize> = disc(x, y, r).collect();
            for k in (1..spots.len()).rev() {
                spots.swap(k, self.rng.below(k + 1));
            }
            let each = (left as usize).div_ceil(spots.len().max(1)).clamp(1, 3) as u8;
            let before = left;
            for i in spots {
                if left == 0 {
                    break;
                }
                if self.raster.solid[i] {
                    continue;
                }
                let n = each.min(left.min(15) as u8);
                let z = self.raster.zone[i] as usize;
                if z > 0 && self.zones[z - 1].done {
                    left -= n as u32;
                    continue;
                }
                let depth = self.cells[i] & 15;
                let n = n.min(MAX_DEPTH - depth);
                if n == 0 {
                    continue;
                }
                left -= n as u32;
                self.set(i, slot << 4 | (depth + n));
                if slot != 0 {
                    self.fresh[i] = self.tick + FRESH_TICKS;
                }
            }
            if left == before || left > 0 {
                r += 0.5;
            }
        }
    }

    /// GDD 17: fresh snow jams a machine, a full jam stalls it, and more on top buries it.
    fn press(&mut self, slot: usize, by: usize, amount: f64) {
        let tick = self.tick;
        let Some(p) = self.players[slot].as_mut() else { return };
        if p.safe() || tick < p.grace {
            return;
        }
        p.last_hit = tick;
        p.last_by = by as u8;
        let mut xp = amount * XP_JAM;
        if p.status == Status::Stalled {
            p.punish += amount;
            if p.punish >= WIPEOUT {
                p.status = Status::Buried;
                p.until = tick + BURIED_TICKS;
                p.tier = p.tier.saturating_sub(1);
                p.xp = TIERS[p.tier].xp;
                p.streak = 0;
                p.wiped = true;
                xp += XP_WIPEOUT;
                let (x, y) = (p.body.x, p.body.y);
                self.events.push(Event::Wipe { slot: slot as u8, by: by as u8 });
                self.pile(x, y, 1.4, 60, 0);
            }
        } else {
            p.jam += amount;
            if p.jam >= JAM_FULL {
                p.jam = JAM_FULL;
                p.punish = 0.0;
                p.status = Status::Stalled;
                p.until = tick + STALL_TICKS;
                xp += XP_STALL;
                self.events.push(Event::Stall { slot: slot as u8, by: by as u8 });
            }
        }
        self.gain(by, 0.0, xp);
    }

    fn reveal_gold(&mut self) {
        let done: Vec<bool> = self.zones.iter().map(|z| z.done).collect();
        self.gold = gold_zone(self.round, &done);
        if let Some(z) = self.gold {
            self.zones[z].found = true;
        }
    }

    /// GDD 14.5 and 14.6: pays out, locks the zone in and heats it.
    fn complete(&mut self, z: usize, finisher: u8) {
        let zone = &mut self.zones[z];
        zone.done = true;
        zone.found = true;
        let (by, top) = (zone.by, zone.top);
        let gold = self.gold == Some(z);
        let value = zone_value(zone.cells.len(), gold);
        let cells = zone.cells.clone();
        let total = by.iter().sum::<u32>().max(1) as f64;
        let mut shares = Vec::new();
        for (s, &cleared) in by.iter().enumerate().skip(1) {
            if self.players[s].is_none() {
                continue;
            }
            let mut points = value * cleared as f64 / total;
            if s == finisher as usize {
                points += value * ZONE_FINISHER;
            }
            if points >= 1.0 {
                shares.push(Share { slot: s as u8, points: points.round() as u32 });
                self.gain(s, points, points * XP_COMPLETE);
            }
        }
        shares.sort_by_key(|s| std::cmp::Reverse(s.points));
        for i in cells {
            self.set(i as usize, top << 4);
        }
        self.events.push(Event::Done { zone: z as u8, slot: top, finisher, shares });
        if gold {
            self.reveal_gold();
        }
    }

    /// Visit each cell once a second, spreading both kinds of melting over the ticks.
    fn melt(&mut self) {
        let late = self.tick - self.started >= SUN_AT * TICK_HZ;
        if self.sun.is_none() && (late || self.zones.iter().all(|z| z.done)) {
            self.sun = Some(self.tick);
            self.events.push(Event::Sun);
        }
        let heat =
            self.sun.map_or(0.0, |since| (0.12 + (self.tick - since) as f64 / (SUN_FOR * TICK_HZ) as f64).min(1.0));
        let stride = TICK_HZ as usize;
        for i in (self.tick as usize % stride..CELLS).step_by(stride) {
            let v = self.cells[i];
            let depth = v & 15;
            if depth == 0 {
                continue;
            }
            let cover = &mut self.cover[i];
            let mut loss = 0;
            if cover.passes > 0 {
                if cover.passes <= THAW_PASSES {
                    // Shallow patches stay contestable until the last pass.
                    loss = depth / cover.passes;
                }
                cover.passes -= 1;
            }
            if heat > 0.0 && self.rng.unit() < heat {
                loss = loss.max(1);
            }
            if loss > 0 {
                let next = if loss == depth { cover.owner << 4 } else { v - loss };
                self.set(i, next);
            }
        }
    }

    fn finish(&mut self) {
        self.phase = Phase::Over(self.tick + COUNTDOWN * TICK_HZ);
        let mut results = Vec::new();
        for s in 1..SLOTS {
            let Some(p) = self.players[s].as_mut() else { continue };
            if !p.wiped {
                p.streak += 1;
            }
            p.blow = 0.0;
            results.push(Result {
                slot: s as u8,
                score: p.score.round() as u32,
                session: (p.session + p.score).round() as u32,
                streak: p.streak,
            });
        }
        results.sort_by_key(|r| std::cmp::Reverse(r.score));
        self.events.push(Event::Over { results, bot_level: None });
    }
}

pub fn centre(i: usize) -> (f64, f64) {
    (((i % GRID) as f64 + 0.5) * CELL, ((i / GRID) as f64 + 0.5) * CELL)
}

/// The cells a machine's blower covers this tick.
pub fn swath(b: &Body, t: &Tier) -> impl Iterator<Item = usize> + use<> {
    let (s, c) = b.h.sin_cos();
    let (x, y) = (b.x, b.y);
    let (back, front, half) = (t.front - 0.9 - b.v * DT, t.front, t.width / 2.0);
    let r = front.hypot(half) + 0.5;
    boxed(x, y, r).filter(move |&i| {
        let (px, py) = centre(i);
        let (dx, dy) = (px - x, py - y);
        let (along, side) = (dx * c + dy * s, dy * c - dx * s);
        along >= back && along <= front && side.abs() <= half
    })
}

fn boxed(x: f64, y: f64, r: f64) -> impl Iterator<Item = usize> + use<> {
    let lo = |v: f64| ((v - r) / CELL).floor().clamp(0.0, GRID as f64) as usize;
    let hi = |v: f64| ((v + r) / CELL).ceil().clamp(0.0, GRID as f64) as usize;
    let (x0, x1) = (lo(x), hi(x));
    (lo(y)..hi(y)).flat_map(move |cy| (x0..x1).map(move |cx| cy * GRID + cx))
}

/// Where a throw comes down: `range` metres out, or at the foot of the first building in the way.
pub fn throw_target(raster: &Raster, x: f64, y: f64, a: f64, range: f64) -> (f64, f64, f64) {
    let (s, c) = a.sin_cos();
    let mut d = 0.0;
    while d < range {
        let n = (d + 0.5f64).min(range);
        let (px, py) = (x + c * n, y + s * n);
        match cell_at(px, py) {
            Some(i) if !raster.tall[i] => {}
            _ => break,
        }
        d = n;
        if d >= range {
            break;
        }
    }
    (x + c * d, y + s * d, d)
}

/// Grid cells in the initial splash of a throw.
pub fn disc(x: f64, y: f64, r: f64) -> impl Iterator<Item = usize> {
    boxed(x, y, r).filter(move |&i| {
        let (px, py) = centre(i);
        (px - x).powi(2) + (py - y).powi(2) <= r * r
    })
}

/// How the snow lies: rolling drifts, deeper in the zones.
struct Drift {
    grid: Vec<f64>,
}

impl Drift {
    const N: usize = 17;
    fn new(rng: &mut Rng) -> Self {
        Self { grid: (0..Self::N * Self::N * 2).map(|_| rng.unit()).collect() }
    }
    fn noise(&self, x: f64, y: f64, layer: usize) -> f64 {
        let n = Self::N;
        let (fx, fy) = (x.rem_euclid((n - 1) as f64), y.rem_euclid((n - 1) as f64));
        let (ix, iy) = (fx as usize, fy as usize);
        let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
        let (tx, ty) = (smooth(fx.fract()), smooth(fy.fract()));
        let g = |a: usize, b: usize| self.grid[layer * n * n + b * n + a];
        let top = g(ix, iy) + (g(ix + 1, iy) - g(ix, iy)) * tx;
        let bot = g(ix, iy + 1) + (g(ix + 1, iy + 1) - g(ix, iy + 1)) * tx;
        top + (bot - top) * ty
    }
    fn depth(&self, x: f64, y: f64, zone: usize) -> u8 {
        let n = self.noise(x / 13.0, y / 13.0, 0) * 0.7 + self.noise(x / 5.0, y / 5.0, 1) * 0.3;
        let deep = if zone > 0 { 2.0 + (zone % 3) as f64 } else { 1.5 };
        (deep + n * 5.5).round().clamp(1.0, 11.0) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parking_lot_counterthrows_delay_both_teams_but_cannot_reset_the_clock() {
        let mut w = World::new(7);
        w.start_round(1);
        // Two nearly finished lots. Each player covers a strip of the other's work.
        // Leave some virgin snow in each lot, just below the completion allowance.
        for z in 0..2 {
            let cells = w.zones[z].cells.clone();
            let owner = z as u8 + 1;
            for &i in cells.iter().skip(cells.len() / 25) {
                w.set(i as usize, owner << 4);
            }
        }
        let attack = |w: &mut World| {
            for (x, thrower) in [(30.0, 2), (94.0, 1)] {
                for y in 43..51 {
                    w.pile(x, y as f64, 1.25, 80, thrower);
                }
            }
        };
        attack(&mut w);
        assert!(w.zones[..2].iter().all(|z| z.progress() < 1.0));
        let covered = w.remaining;
        for _ in 0..4 * TICK_HZ {
            w.step();
        }
        assert!(w.zones[..2].iter().all(|z| !z.done));
        assert!(w.remaining < covered, "deep piles should be thinning before they disappear");
        attack(&mut w);
        for _ in 0..3 * TICK_HZ {
            w.step();
        }
        for (z, lot) in w.zones[..2].iter().enumerate() {
            assert!(lot.done, "Lot {z} still blocked at seven seconds");
            assert_eq!(lot.top as usize, z + 1);
        }
        assert!(w.sun.is_none());
    }

    #[test]
    fn plowing_your_own_throw_steals_the_patch_but_does_not_farm_snow_points() {
        let mut w = World::new(7);
        w.start_round(1);
        w.join(1, false).unwrap();
        w.join(2, false).unwrap();
        let i = cell_at(30.0, 47.0).unwrap();
        let (x, y) = centre(i);
        let b = Body { x: x - 0.75, y, ..Body::default() };
        for cell in swath(&b, &TIERS[0]) {
            w.set(cell, 1 << 4);
        }
        w.zones[0].found = true;
        w.pile(x, y, 0.1, 3, 2);
        assert_eq!(w.cells[i], 2 << 4 | 3);
        w.clear(2, &TIERS[0], b);
        assert_eq!(w.zones[0].by[2], 1);
        let p = w.players[2].as_ref().unwrap();
        assert_eq!((p.score, p.xp), (0.0, 0.0));
        for _ in 0..8 * TICK_HZ {
            w.step();
        }
        assert_eq!(w.cells[i], 2 << 4, "old melt must not erase the new claim");
    }

    #[test]
    fn melt_restores_only_the_buried_claim_and_never_reassigns_a_reused_slot() {
        let mut w = World::new(7);
        w.start_round(1);
        let patch = cell_at(30.0, 47.0).unwrap();
        let untouched = patch + 1;
        let neutral = patch + 2;
        let orphan = patch + 3;
        let original = w.cells[untouched];
        assert!(original > 0);
        for (i, owner) in [(patch, 1), (neutral, 0), (orphan, 3)] {
            w.set(i, owner << 4);
            w.set(i, 2 << 4 | 12);
        }
        w.disown(3);
        w.clean();
        for _ in 0..7 * TICK_HZ {
            w.step();
        }
        assert_eq!(w.cells[patch], 1 << 4);
        assert_eq!(w.zones[0].by[1], 1);
        assert_eq!(w.cells[neutral], 0);
        assert_eq!(w.cells[orphan], 0);
        assert_eq!(w.cells[untouched], original);
        assert!(w.dirty.contains(&(patch as u16)));
        assert_eq!(w.remaining, w.cells.iter().map(|v| (v & 15) as u32).sum::<u32>());
        w.set(patch, 2 << 4 | 5);
        w.start_round(1);
        let snow = w.cells.clone();
        for _ in 0..8 * TICK_HZ {
            w.step();
        }
        assert_eq!(w.cells, snow);
    }

    #[test]
    fn sunshine_doubles_only_the_snow_that_fits_in_the_fire() {
        let mut w = World::new(1);
        let slot = w.join(42, false).unwrap();
        let clump = Clump { slot, units: 70.0, x: 0.0, y: 0.0, land: 0, splash: 1.0 };
        w.burn(0, &clump);
        let normal = w.players[slot as usize].as_ref().unwrap().score;
        assert_eq!(normal, clump.units * FIRE_SCORE);
        w.sun = Some(w.tick);
        w.fires[0] = FIRE_HOLD - clump.units / 2.0;
        w.burn(0, &clump);
        let p = w.players[slot as usize].as_ref().unwrap();
        assert_eq!(p.score - normal, normal / 2.0 * SUNNY_FIRE_MULTIPLIER);
        assert_eq!(p.xp, clump.units * 1.5 * XP_FIRE);
    }
}
