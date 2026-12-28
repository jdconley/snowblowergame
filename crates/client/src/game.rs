//! The client's state, and what happens to it when messages and frames arrive.

use crate::career::{Career, Reward, Run};
use crate::hud::{Sound, Toast, ToastKind};
use crate::mesh::{self, Model};
use crate::net::{self, Binary, Clock, Snap, Text, Track, Unit};
use crate::pointer::Pointer;
use crate::pot;
use crate::scene::Scene;
use snowblower_sim::arena::{Arena, Data, Out};
use snowblower_sim::bots::{self, Brain, Difficulty};
use snowblower_sim::config::*;
use snowblower_sim::drive::{self, Body, Drive};
use snowblower_sim::maps::{self, MapDef, Raster};
use snowblower_sim::rng::Rng;
use snowblower_sim::wire::{self, RosterEntry};
use snowblower_sim::world::{self, Event};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Bots playing behind the title screen.
    Watch,
    /// You against bots, with no server.
    Solo,
    Online,
}

struct Pending {
    seq: u16,
    want: f64,
    chute: u8,
}

/// The local player, running ahead of the server by however long the network takes.
#[derive(Default)]
pub struct Own {
    pub body: Body,
    pub prev: Body,
    pending: Vec<Pending>,
    /// What the last correction moved us by, eased away so it never shows as a jolt.
    pub slip: (f64, f64, f64),
    /// Units thrown in the last predicted tick.
    pub blow: f64,
    ready: bool,
}

pub struct Game {
    pub mode: Mode,
    pub career: Career,
    pub reward: Option<Reward>,
    pub(crate) run: Run,
    arena: Option<Arena>,
    pub you: u8,
    pub arena_id: String,
    pub resume: String,
    pub rules: Rules,
    pub map: MapDef,
    pub raster: Raster,
    pub round: u32,
    pub roster: Vec<RosterEntry>,
    /// The server's snow, byte for byte.
    pub cells: Vec<u8>,
    /// Tick until which a cell I've just driven over is drawn clear, ahead of the server saying so.
    pub mine_until: Vec<u32>,
    pub snap: Snap,
    pub tracks: Vec<Track>,
    pub clock: Clock,
    pub own: Own,
    pub want: f64,
    pub chute: u8,
    pub auto_chute: bool,
    pub pointer: Pointer,
    seq: u16,
    since: f64,
    pub out: Vec<Vec<u8>>,
    pub toasts: Vec<Toast>,
    pub sounds: Vec<Sound>,
    pub results: Vec<world::Result>,
    /// What each slot has earned in zones that haven't paid out yet.
    pub pots: [f32; SLOTS],
    /// How big my snowball has got, 0..=7. None until the first count after joining, which makes no noise.
    pot_step: Option<u8>,
    pub banks: u32,
    pub banked: u32,
    /// Emote showing over each slot: which, and seconds left.
    pub emotes: [(u8, f32); SLOTS],
    pub models: Vec<Model>,
    pub world: mesh::World,
    /// Bumped when the map changes, so the platform uploads the new mesh.
    pub world_version: u32,
    pub scene: Scene,
    pub connected: bool,
    seed: u64,
    /// Drives my machine in a demo, with a bot's judgement.
    driver: Option<(Brain, Rng)>,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let map = maps::all().swap_remove(0);
        let mut g = Self {
            mode: Mode::Watch,
            career: Career::default(),
            reward: None,
            run: Run::default(),
            arena: None,
            you: 0,
            arena_id: String::new(),
            resume: String::new(),
            rules: RULES,
            raster: maps::rasterize(&map),
            world: mesh::world(&map),
            map,
            round: 0,
            roster: Vec::new(),
            cells: vec![0; CELLS],
            mine_until: vec![0; CELLS],
            snap: Snap::default(),
            tracks: vec![Track::default(); SLOTS],
            clock: Clock::default(),
            own: Own::default(),
            want: 0.0,
            chute: 4,
            auto_chute: false,
            pointer: Pointer::default(),
            seq: 0,
            since: 0.0,
            out: Vec::new(),
            toasts: Vec::new(),
            sounds: Vec::new(),
            results: Vec::new(),
            pots: [0.0; SLOTS],
            pot_step: None,
            banks: 0,
            banked: 0,
            emotes: [(0, 0.0); SLOTS],
            models: mesh::models(),
            world_version: 0,
            scene: Scene::new(seed),
            connected: false,
            seed,
            driver: None,
        };
        g.watch();
        g
    }

    /// Bots play each other: what's behind the title screen.
    pub fn watch(&mut self) {
        self.start_local(Mode::Watch, 0, None);
    }

    /// You and seven bots, no network.
    pub fn solo(&mut self, name: u16) {
        self.start_local(Mode::Solo, name, Some(self.career.difficulty()));
    }

    /// An offline game that plays itself: the same seed is the same round, so store footage can be retaken.
    pub fn demo(&mut self, name: u16, seed: u64) {
        self.seed = seed;
        self.start_local(Mode::Solo, name, None);
        self.driver = Some((Brain::default(), Rng::new(seed)));
    }

    fn start_local(&mut self, mode: Mode, name: u16, difficulty: Option<Difficulty>) {
        self.seed = self.seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let mut a = Arena::new("solo", self.seed);
        self.mode = mode;
        self.run = Run::default();
        self.reward = None;
        self.driver = None;
        self.pointer.reset();
        let hello = if mode == Mode::Watch {
            a.spectate(1)
        } else {
            a.connect_at(1, name, None, String::new(), difficulty).unwrap_or_default()
        };
        self.arena = Some(a);
        self.take_in(hello);
    }

    /// Starts listening to a server: whatever was playing locally stops when it says welcome.
    pub fn online(&mut self) {
        self.out.clear();
        self.seq = 0;
        self.mode = Mode::Online;
        self.run = Run::default();
        self.reward = None;
        self.driver = None;
        self.pointer.reset();
        self.connected = false;
    }

    fn take_in(&mut self, out: Vec<Out>) {
        for o in out {
            match o.data {
                Data::Text(t) => self.text(&t),
                Data::Binary(b) => self.binary(&b),
                Data::Close(_) => {}
            }
        }
    }

    pub fn text(&mut self, t: &str) {
        match serde_json::from_str::<Text>(t) {
            Ok(Text::Welcome { you, arena, resume, rules, map, round, roster }) => {
                if self.mode == Mode::Online {
                    self.arena = None;
                }
                if self.round != round || self.you != you || self.arena_id != arena {
                    self.run = Run::default();
                    self.reward = None;
                }
                self.connected = true;
                self.you = you;
                self.arena_id = arena;
                self.resume = resume;
                self.rules = *rules;
                self.snap = Snap::default();
                self.own = Own::default();
                self.clock.reset();
                self.results.clear();
                self.toasts.clear();
                self.enter(map, round, roster);
            }
            Ok(Text::Round { map, round, roster }) => {
                self.results.clear();
                self.enter(map, round, roster);
                self.run = Run::default();
                self.reward = None;
                self.sounds.push(Sound::Start);
                let name = self.map.name.to_string();
                self.toast(ToastKind::Round, 0, name);
            }
            Ok(Text::Roster { roster }) => self.roster = roster,
            Ok(Text::Event { e }) => self.event(e),
            Err(_) => {}
        }
    }

    fn enter(&mut self, map: MapDef, round: u32, roster: Vec<RosterEntry>) {
        let fire_radius = self.rules.fire_radius as f32;
        if map.id != self.map.id || self.world_version == 0 || fire_radius != self.world.fire_radius {
            self.raster = maps::rasterize(&map);
            self.world = mesh::world_with_radius(&map, fire_radius);
            self.world_version += 1;
        }
        self.map = map;
        self.round = round;
        self.roster = roster;
        self.tracks = vec![Track::default(); SLOTS];
        self.mine_until.fill(0);
        self.own.ready = false;
        self.pots = [0.0; SLOTS];
        self.pot_step = None;
        self.pointer.round();
        self.scene.enter(&self.map, &self.raster);
    }

    pub fn gold_zone(&self) -> Option<usize> {
        if !self.rules.gold_rush {
            return None;
        }
        let done: Vec<_> = self.snap.zones.iter().map(|z| z.state == 2).collect();
        gold_zone(self.round, &done)
    }

    pub fn name(&self, slot: u8) -> String {
        self.roster.iter().find(|r| r.slot == slot).map_or_else(|| "Someone".into(), |r| r.name.clone())
    }

    fn toast(&mut self, kind: ToastKind, slot: u8, text: String) {
        let id = self.toasts.last().map_or(1, |t| t.id + 1);
        if self.toasts.len() > 12 {
            self.toasts.remove(0);
        }
        self.toasts.push(Toast { id, kind, slot, text });
    }

    fn event(&mut self, e: Event) {
        let me = self.you;
        match e {
            Event::Found { zone, slot } => {
                let zone = self.zone_name(zone);
                if slot == me {
                    self.toast(ToastKind::Good, slot, format!("You found {zone}"));
                    self.sounds.push(Sound::Found);
                }
            }
            Event::Done { zone, slot, shares, finisher } => {
                let name = self.zone_name(zone);
                self.scene.celebrate(&self.map, zone as usize, self.rules.colors[slot as usize % SLOTS]);
                match shares.iter().find(|s| s.slot == me) {
                    Some(s) if me != 0 => {
                        self.run.contribution(self.snap.tick, finisher == me);
                        let bonus = if finisher == me { "Finish! " } else { "" };
                        self.toast(ToastKind::Good, slot, format!("{bonus}{name} +{}", s.points));
                        self.sounds.push(Sound::ZoneMine);
                        (self.banks, self.banked) = (self.banks + 1, s.points);
                        self.scene.bank(s.points as f32, self.rules.colors[me as usize % SLOTS]);
                    }
                    _ => {
                        let who = self.name(slot);
                        self.toast(ToastKind::Info, slot, format!("{who} took {name}"));
                        self.sounds.push(Sound::ZoneOther);
                    }
                }
                // Paid, so it's out of the snowball before the next snapshot says so.
                if let Some(z) = self.snap.zones.get_mut(zone as usize) {
                    z.state = 2;
                }
                self.pot_step = None;
                self.count_pots();
            }
            Event::Stall { slot, by } => {
                if slot == me {
                    let who = self.name(by);
                    self.toast(ToastKind::Bad, by, format!("Jammed by {who}"));
                    self.sounds.push(Sound::Stalled);
                    self.scene.shake = 1.0;
                } else if by == me {
                    let who = self.name(slot);
                    self.toast(ToastKind::Good, slot, format!("You jammed {who}"));
                    self.run.jams += 1;
                    self.sounds.push(Sound::Jammed);
                }
            }
            Event::Wipe { slot, by } => {
                if slot == me {
                    let who = self.name(by);
                    self.toast(ToastKind::Bad, by, format!("Buried by {who}"));
                    self.sounds.push(Sound::Buried);
                    self.scene.shake = 1.6;
                } else if by == me {
                    let who = self.name(slot);
                    self.toast(ToastKind::Good, slot, format!("You buried {who}"));
                    self.sounds.push(Sound::Bury);
                }
            }
            Event::Tier { slot, tier } => {
                self.scene.pop[slot as usize % SLOTS] = 1.0;
                if slot == me {
                    self.run.tier = self.run.tier.max(tier);
                    let name = TIER_NAMES[tier as usize % TIER_NAMES.len()];
                    self.toast(ToastKind::Tier, slot, format!("Upgrade! {name}"));
                    self.sounds.push(Sound::Tier);
                }
            }
            Event::Emote { slot, e } => {
                self.emotes[slot as usize % SLOTS] = (e + 1, 2.2);
                self.sounds.push(Sound::Emote);
            }
            Event::Sun => {
                let tip = if self.rules.gold_rush { "Sun's out! Bonfires pay 2×" } else { "Sun's out" };
                self.toast(ToastKind::Round, 0, tip.into());
                self.sounds.push(Sound::Sun);
            }
            Event::Over { results, bot_level } => {
                if me != 0
                    && self.reward.is_none()
                    && let Some(i) = results.iter().position(|r| r.slot == me)
                {
                    if let Some(level) = bot_level.and_then(Difficulty::from_level) {
                        self.career.set_difficulty(level);
                    }
                    self.reward = Some(self.career.finish(&self.run, results[i].score, i + 1));
                }
                self.results = results;
                self.scene.crumble();
                self.pots = [0.0; SLOTS];
                self.sounds.push(Sound::Over);
            }
            Event::Round | Event::Roster => {}
        }
    }

    fn zone_name(&self, z: u8) -> String {
        self.map.zones.get(z as usize).map_or_else(String::new, |z| z.name.to_string())
    }

    pub fn binary(&mut self, b: &[u8]) {
        match net::parse_binary(b) {
            Some(Binary::Grid(g)) => {
                self.cells = g;
                self.scene.snow.relay(&self.cells, &self.raster);
            }
            Some(Binary::Snap(s)) => self.take_snap(s),
            None => {}
        }
    }

    fn take_snap(&mut self, s: Snap) {
        self.clock.heard(s.tick);
        for &(i, v) in &s.cells {
            let i = i as usize;
            let old = self.cells[i];
            self.cells[i] = v;
            // My own clearing has landed, or someone has thrown snow back on it.
            if v & 15 == 0 || v & 15 > old & 15 {
                self.mine_until[i] = 0;
            }
            self.scene.snow.change(i, old, v);
        }
        let mut seen = [false; SLOTS];
        for &u in &s.units {
            seen[u.slot as usize] = true;
            self.tracks[u.slot as usize].push(s.tick, u);
        }
        for (slot, seen) in seen.iter().enumerate() {
            if !seen {
                self.tracks[slot] = Track::default();
            }
        }
        let (before, after) = (
            self.unit(self.you).map_or(0, |u| u.jam),
            s.units.iter().find(|u| u.slot == self.you).map_or(0, |u| u.jam),
        );
        if self.you != 0 && after > before && after >= 20 && after / 10 != before / 10 {
            self.sounds.push(Sound::Hit);
        }
        self.snap = s;
        self.count_pots();
        self.reconcile();
    }

    fn count_pots(&mut self) {
        if self.mode == Mode::Watch || self.you == 0 || self.snap.over {
            return;
        }
        self.pots = pot::tally(&self.cells, &self.raster.zone, &self.snap.zones, self.gold_zone());
        let points = self.pots[self.you as usize % SLOTS];
        let Some(was) = self.pot_step else {
            self.pot_step = Some(pot::step(points));
            return;
        };
        let now = pot::settle(points, was);
        self.pot_step = Some(now);
        if now > was {
            self.sounds.push(Sound::GROW[now as usize - 1]);
            self.scene.swell();
        } else if now < was {
            self.sounds.push(Sound::Chip);
            self.scene.chip();
        }
    }

    /// The place I'd move up to if every unfinished zone paid out as it stands, if that's a climb.
    pub fn climb(&self) -> Option<usize> {
        let me = self.unit(self.you)?;
        let place = |worth: &dyn Fn(&Unit) -> f32| {
            1 + self.snap.units.iter().filter(|u| u.slot != me.slot && worth(u) > worth(me)).count()
        };
        let then = place(&|u| u.score as f32 + self.pots[u.slot as usize % SLOTS]);
        (then < place(&|u| u.score as f32)).then_some(then)
    }

    /// My latest word from the server.
    pub fn unit(&self, slot: u8) -> Option<&Unit> {
        self.snap.units.iter().find(|u| u.slot == slot && slot != 0)
    }

    /// Takes the server's word for where I was, then replays what it hasn't heard yet.
    fn reconcile(&mut self) {
        let Some(m) = self.snap.me else { return };
        let Some(u) = self.unit(self.you).copied() else { return };
        self.own.pending.retain(|p| p.seq.wrapping_sub(m.ack) as i16 > 0);
        let was = self.own.body;
        let mut b = Body { x: m.x, y: m.y, h: m.h, v: m.v };
        if !self.own.ready && self.pointer.waiting() {
            // Set off the way the machine was put down, not the way the mouse pointed last round.
            self.want = m.h;
        }
        let pending = std::mem::take(&mut self.own.pending);
        for (k, p) in pending.iter().enumerate() {
            self.predict(&mut b, p.want, &u, m.left as usize > k);
        }
        self.own.pending = pending;
        let (dx, dy, dh) = (was.x - b.x, was.y - b.y, drive::wrap(was.h - b.h));
        if self.own.ready && dx.hypot(dy) < 4.0 {
            // Only a local tick starts a new interpolation interval. An ack can arrive
            // anywhere inside it, even immediately after the tick in solo. Move both
            // endpoints by the same correction so slip cancels it at every fraction.
            let prev = &mut self.own.prev;
            prev.x -= dx;
            prev.y -= dy;
            prev.h = drive::wrap(prev.h - dh);
            let s = &mut self.own.slip;
            *s = (s.0 + dx, s.1 + dy, s.2 + dh);
        } else {
            // Fresh spawn or teleport: do not glide across the map.
            self.own.slip = (0.0, 0.0, 0.0);
            self.own.prev = b;
            self.own.ready = true;
        }
        self.own.body = b;
    }

    fn predict(&self, b: &mut Body, want: f64, u: &Unit, held: bool) {
        let stopped = self.snap.over || (held && matches!(u.status, wire::ST_STALL | wire::ST_BURIED));
        let zone = drive::cell_at(b.x, b.y).map_or(0, |i| self.raster.zone[i] as usize);
        let heated = zone > 0 && self.snap.zones.get(zone - 1).is_some_and(|z| z.state == 2);
        let d = Drive {
            want,
            tier: &self.rules.tiers[u.tier as usize],
            slot: self.you,
            stopped,
            boost: if heated { self.rules.heated } else { 1.0 },
        };
        drive::step(b, &d, &self.cells, &self.map.solids);
    }

    /// One 20 Hz step of my own machine: send the input, and act on it now.
    fn own_tick(&mut self) {
        // Wait for the spawn heading before sending any default inputs.
        if !self.own.ready && self.pointer.waiting() {
            return;
        }
        if let (Some((brain, rng)), Some(a)) = (&mut self.driver, &self.arena) {
            self.want = bots::think(&a.world, self.you as usize, brain, rng).0;
        }
        // Aim from the pose that will actually throw, after this tick's steering.
        let want = wire::angle_from_wire(wire::angle_to_wire(self.want));
        let unit = self.unit(self.you).copied().filter(|_| self.own.ready);
        let mut b = self.own.body;
        if let Some(u) = unit {
            let pending = (self.own.pending.len() + 1).min(40);
            let held = self.snap.me.is_some_and(|m| m.left as usize > pending);
            self.predict(&mut b, want, &u, held);
            if self.auto_chute && !self.snap.over && !matches!(u.status, wire::ST_STALL | wire::ST_BURIED) {
                self.chute = crate::assist::choose(self, &b, &u, want);
            }
        }
        self.seq = self.seq.wrapping_add(1);
        let msg = wire::input_msg(self.seq, self.want, self.chute);
        match self.arena.as_mut() {
            Some(a) => a.message(1, &msg),
            None => self.out.push(msg),
        }
        let Some(u) = unit else { return };
        self.own.pending.push(Pending { seq: self.seq, want, chute: self.chute });
        if self.own.pending.len() > 40 {
            self.own.pending.remove(0);
        }
        self.own.prev = self.own.body;
        self.own.body = b;
        self.own.blow = 0.0;
        if self.snap.over || matches!(u.status, wire::ST_STALL | wire::ST_BURIED) {
            return;
        }
        let until = self.snap.tick + TICK_HZ;
        for i in world::swath(&b, &self.rules.tiers[u.tier as usize]) {
            let depth = self.cells[i] & 15;
            if depth > 0 && self.mine_until[i] <= self.snap.tick {
                self.own.blow += depth as f64;
                self.mine_until[i] = until;
                self.scene.snow.wake(i);
            }
        }
    }

    pub fn emote(&mut self, e: u8) {
        let msg = vec![wire::C_EMOTE, e];
        match self.arena.as_mut() {
            Some(a) => a.message(1, &msg),
            None => self.out.push(msg),
        }
    }

    /// Whether it's the mouse my machine is following.
    pub fn mouse_steers(&self) -> bool {
        self.mode != Mode::Watch && self.pointer.steering()
    }

    /// Where to draw my machine this instant.
    pub fn own_pose(&self) -> Body {
        let (a, b, s) = (self.own.prev, self.own.body, self.own.slip);
        let k = (self.since * TICK_HZ as f64).clamp(0.0, 1.0);
        Body {
            x: a.x + (b.x - a.x) * k + s.0,
            y: a.y + (b.y - a.y) * k + s.1,
            h: a.h + drive::wrap(b.h - a.h) * k + s.2,
            v: a.v + (b.v - a.v) * k,
        }
    }

    /// Step the fixed-rate simulation and sample the scene at display time.
    pub fn frame(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.25);
        self.pointer.frame(dt);
        if let Some((dx, dy)) = self.pointer.direction(self.scene.view) {
            self.want = Scene::heading(dx as f64, dy as f64).unwrap_or(self.want);
        }
        self.since += dt;
        while self.since >= DT {
            self.since -= DT;
            if self.mode != Mode::Watch && self.you != 0 {
                self.own_tick();
            }
            if let Some(a) = self.arena.as_mut() {
                let out = a.tick();
                self.take_in(out);
            }
        }
        self.clock.advance(dt);
        let ease = (-dt * 9.0).exp();
        let s = &mut self.own.slip;
        *s = (s.0 * ease, s.1 * ease, s.2 * ease);
        for e in &mut self.emotes {
            e.1 = (e.1 - dt as f32).max(0.0);
        }
        let mut scene = std::mem::replace(&mut self.scene, Scene::empty());
        scene.frame(self, dt as f32);
        self.scene = scene;
    }

    pub fn pending_chute(&self) -> Option<u8> {
        self.own.pending.last().map(|p| p.chute)
    }
}
