//! What the platform's own interface shows, as JSON a few times a second.

use crate::game::{Game, Mode};
use serde::Serialize;
use snowblower_sim::config::{TICK_HZ, TIER_NAMES};
use snowblower_sim::wire;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ToastKind {
    Good,
    Bad,
    Info,
    Tier,
    Round,
}

/// `id`s only go up, so the platform shows those it hasn't seen.
#[derive(Clone, Debug, Serialize)]
pub struct Toast {
    pub id: u32,
    pub kind: ToastKind,
    pub slot: u8,
    pub text: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Sound {
    Found = 1,
    ZoneMine,
    ZoneOther,
    Tier,
    Stalled,
    Buried,
    Jammed,
    Bury,
    Hit,
    Over,
    Start,
    Sun,
    Emote,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Me {
    slot: u8,
    name: String,
    tier: u8,
    tier_name: &'static str,
    xp: f32,
    jam: f32,
    /// 0 driving, 1 stalled, 2 buried, 3 protected.
    status: u8,
    score: u32,
    rank: usize,
    streak: u8,
    chute: u8,
}

#[derive(Serialize)]
struct Row {
    slot: u8,
    name: String,
    score: u32,
    bot: bool,
    you: bool,
}

#[derive(Serialize)]
struct Place {
    slot: u8,
    name: String,
    score: u32,
    session: u32,
    streak: u32,
    bot: bool,
    you: bool,
}

#[derive(Serialize)]
struct ZoneRow {
    name: String,
    progress: f32,
    state: u8,
    top: u8,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Hud<'a> {
    mode: &'static str,
    arena: &'a str,
    resume: &'a str,
    map: &'a str,
    round: u32,
    /// Seconds to the sun, or to the next round once this one's over.
    left: u32,
    /// Share of the snow still lying.
    snow: f32,
    sunny: bool,
    over: bool,
    people: usize,
    me: Option<Me>,
    board: Vec<Row>,
    zones: Vec<ZoneRow>,
    toasts: &'a [Toast],
    results: Vec<Place>,
    /// By slot, "#rrggbb".
    colors: Vec<String>,
    names: Vec<String>,
}

pub fn json(g: &Game) -> String {
    let entry = |slot: u8| g.roster.iter().find(|r| r.slot == slot);
    let bot = |slot: u8| entry(slot).is_some_and(|r| r.bot);
    let mut board: Vec<Row> = (g.snap.units.iter())
        .map(|u| Row { slot: u.slot, name: g.name(u.slot), score: u.score, bot: bot(u.slot), you: u.slot == g.you })
        .collect();
    board.sort_by_key(|r| (std::cmp::Reverse(r.score), r.slot));
    let me = g.unit(g.you).map(|u| Me {
        slot: u.slot,
        name: g.name(u.slot),
        tier: u.tier,
        tier_name: TIER_NAMES[u.tier as usize],
        xp: g.snap.me.map_or(0.0, |m| m.xp as f32 / 255.0),
        jam: u.jam as f32 / 100.0,
        status: if g.snap.over && u.status != wire::ST_GHOST { 0 } else { u.status },
        score: u.score,
        rank: board.iter().position(|r| r.you).map_or(0, |i| i + 1),
        streak: g.snap.me.map_or(0, |m| m.streak),
        chute: g.chute,
    });
    let hud = Hud {
        mode: match g.mode {
            Mode::Watch => "watch",
            Mode::Solo => "solo",
            Mode::Online => "online",
        },
        arena: &g.arena_id,
        resume: &g.resume,
        map: &g.map.name,
        round: g.round,
        left: (g.snap.left as u32).div_ceil(TICK_HZ),
        snow: g.snap.snow as f32 / 255.0,
        sunny: g.snap.sunny,
        over: g.snap.over,
        people: g.roster.iter().filter(|r| !r.bot).count(),
        me,
        zones: (g.map.zones.iter().zip(&g.snap.zones))
            .map(|(z, s)| ZoneRow {
                name: if s.state == 0 { String::new() } else { z.name.to_string() },
                progress: s.progress as f32 / 255.0,
                state: s.state,
                top: s.top,
            })
            .collect(),
        toasts: &g.toasts,
        results: (g.results.iter())
            .map(|r| Place {
                slot: r.slot,
                name: g.name(r.slot),
                score: r.score,
                session: r.session,
                streak: r.streak,
                bot: bot(r.slot),
                you: r.slot == g.you,
            })
            .collect(),
        colors: g.rules.colors.iter().map(|c| format!("#{c:06x}")).collect(),
        names: (0..15).map(|s| entry(s).map_or_else(String::new, |r| r.name.clone())).collect(),
        board,
    };
    serde_json::to_string(&hud).unwrap_or_default()
}
