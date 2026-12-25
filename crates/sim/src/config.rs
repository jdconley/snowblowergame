//! Every tunable number in the game. Clients are told what they need (`Rules`) when they join, so
//! balance changes ship with the server and need no app release.

use serde::{Deserialize, Serialize};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

/// Snow grid: GRID x GRID cells, CELL metres each. A cell index fits in a u16.
pub const GRID: usize = 256;
pub const CELL: f64 = 0.5;
pub const WORLD: f64 = GRID as f64 * CELL;
pub const CELLS: usize = GRID * GRID;

pub const TICK_HZ: u32 = 20;
pub const DT: f64 = 1.0 / TICK_HZ as f64;

/// Deepest a cell can pile. On the wire a cell is one byte: depth in the low nibble, slot in the high.
pub const MAX_DEPTH: u8 = 15;

/// Machines in one arena, bots included. Slots are 1..=MAX_SLOT; 0 is nobody.
pub const MAX_PLAYERS: usize = 10;
pub const MAX_SLOT: usize = 14;
pub const SLOTS: usize = MAX_SLOT + 1;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Tier {
    /// Clearing width, metres.
    pub width: f64,
    /// How far the chute throws, metres.
    pub range: f64,
    /// Top speed on clear ground, metres a second.
    pub speed: f64,
    /// Turn rate, radians a second.
    pub turn: f64,
    /// Speed lost in the deepest snow, 0..1.
    pub drag: f64,
    /// Body radius for collisions.
    pub radius: f64,
    /// From the centre to the front of the blower.
    pub front: f64,
    /// Splash radius of landing snow.
    pub splash: f64,
    /// XP needed to reach this tier.
    pub xp: f64,
}

#[rustfmt::skip]
pub const TIERS: [Tier; 5] = [
    Tier { width: 1.5,  range: 4.0,  speed: 6.5,  turn: 5.5, drag: 0.60, radius: 0.6,  front: 1.1, splash: 0.9, xp: 0.0 },
    Tier { width: 2.0,  range: 6.5,  speed: 7.5,  turn: 5.0, drag: 0.50, radius: 0.75, front: 1.4, splash: 1.1, xp: 16.0 },
    Tier { width: 2.75, range: 8.5,  speed: 8.5,  turn: 4.4, drag: 0.44, radius: 0.9,  front: 1.6, splash: 1.3, xp: 130.0 },
    Tier { width: 3.5,  range: 11.0, speed: 9.8,  turn: 4.0, drag: 0.36, radius: 1.15, front: 2.0, splash: 1.5, xp: 540.0 },
    Tier { width: 4.5,  range: 14.0, speed: 11.0, turn: 3.6, drag: 0.28, radius: 1.45, front: 2.5, splash: 1.8, xp: 1475.0 },
];

pub const TIER_NAMES: [&str; 5] = ["Shovel", "Walk-behind", "Two-stage", "Rider", "Big rider"];

pub const ACCEL: f64 = 22.0;
pub const BRAKE: f64 = 30.0;
/// Your own thrown snow slows you by this share of what anyone else's does (GDD 13.4).
pub const OWN_SNOW: f64 = 0.45;
/// Heated lanes are quick.
pub const HEATED_BOOST: f64 = 1.32;

/// GDD 11.1: five fixed chute angles across the front 180 degrees, left to right.
pub const CHUTE_ANGLES: [f64; 5] = [-FRAC_PI_2, -FRAC_PI_4, 0.0, FRAC_PI_4, FRAC_PI_2];

pub const FLIGHT_BASE: f64 = 0.22;
pub const FLIGHT_PER_M: f64 = 0.032;

/// GDD 13.3: thrown snow is fresh for a second.
pub const FRESH_TICKS: u32 = TICK_HZ;
/// Once per second per cell. Three passes of grace, then four passes to melt a new pile.
pub const COVER_PASSES: u8 = 7;
pub const THAW_PASSES: u8 = 4;

/// GDD 14.3: a zone completes at this share cleared.
pub const ZONE_COMPLETE: f64 = 0.95;
/// Score per cell of a completed zone, split by contribution.
pub const ZONE_VALUE: f64 = 1.0;
/// GDD 14.5: share of the zone's value to whoever clears the last patch.
pub const ZONE_FINISHER: f64 = 0.2;

/// The gold zone rotates only when claimed. Ranking zones once per round
/// means clients can identify it even after joining late or reconnecting.
pub fn gold_zone(round: u32, done: &[bool]) -> Option<usize> {
    // Use the high bits of a multiplicative hash so cycling three maps
    // doesn't restrict each map's opener to every third zone.
    let offset = (round.wrapping_mul(0x9e37_79b9) >> 16) as usize + 1;
    (0..done.len()).map(|i| (offset + i) % done.len()).find(|&i| !done[i])
}

pub const GOLD_MULTIPLIER: f64 = 1.5;

/// What a zone of this many cells pays its players between them. The client counts up to it too.
pub fn zone_value(cells: usize, gold: bool) -> f64 {
    cells as f64 * ZONE_VALUE * if gold { GOLD_MULTIPLIER } else { 1.0 }
}

pub const SUNNY_FIRE_MULTIPLIER: f64 = 2.0;

pub const FIRE_RADIUS: f64 = 3.0;
/// The fire pit itself, which machines drive around.
pub const FIRE_PIT: f64 = 1.3;
/// Units of snow melted each second.
pub const FIRE_MELT: f64 = 260.0;
/// Units a fire holds before snow banks up around it (GDD 16.4).
pub const FIRE_HOLD: f64 = 900.0;
pub const FIRE_SCORE: f64 = 1.0 / 7.0;

pub const JAM_FULL: f64 = 100.0;
/// Pressure per unit of fresh snow landing on a machine.
pub const JAM_PER_UNIT: f64 = 0.1;
/// Pressure per unit of depth, driving through an enemy's fresh snow.
pub const JAM_PER_FRESH: f64 = 0.06;
/// Ticks without pressure before the jam starts to clear, and how much clears per tick.
pub const JAM_HOLD: u32 = 24;
pub const JAM_DECAY: f64 = 1.6;
/// GDD 17.2: about a second and a half.
pub const STALL_TICKS: u32 = 30;
/// Further pressure during a stall that buries the machine (GDD 17.3).
pub const WIPEOUT: f64 = 38.0;
/// After a stall, no new pressure for this long, so nobody is chain-stalled.
pub const GRACE_TICKS: u32 = 40;
pub const BURIED_TICKS: u32 = 36;
/// GDD 17.5: five seconds of protection.
pub const GHOST_TICKS: u32 = 100;

/// XP per cell cleared. Snow you threw yourself pays nothing, so circling earns nothing.
pub const XP_NEUTRAL: f64 = 0.1;
pub const XP_ZONE: f64 = 0.32;
pub const XP_FIRE: f64 = 0.05;
pub const XP_DISCOVER: f64 = 12.0;
pub const XP_JAM: f64 = 0.35;
pub const XP_STALL: f64 = 25.0;
pub const XP_WIPEOUT: f64 = 80.0;
/// Share of zone score also paid as XP.
pub const XP_COMPLETE: f64 = 0.1;

/// Points per cell cleared anywhere (not your own throw), so the number moves between zones.
pub const CELL_SCORE: f64 = 0.05;

/// The round ends when this share of its snow is left (GDD 6, 28).
pub const END_SHARE: f64 = 0.10;
/// The sun comes out when the last zone is finished, or this many seconds in, so the last scraps never
/// drag on (GDD 27.1, 27.9).
pub const SUN_AT: u32 = 138;
/// Seconds the sun takes to melt whatever is left.
pub const SUN_FOR: u32 = 30;
/// GDD 6: countdown before the next round, seconds.
pub const COUNTDOWN: u32 = 5;

/// GDD 20: XP bonus early next round for each round in a row without a wipeout.
pub const WARM_PER_ROUND: f64 = 0.25;
pub const WARM_MAX: u32 = 4;
pub const WARM_UNTIL_TIER: usize = 2;

pub const EMOTES: u8 = 4;

/// Slot colours, 1..=MAX_SLOT, as 0xRRGGBB. Bright on snow and apart from each other.
pub const COLORS: [u32; SLOTS] = [
    0x9fb4c8, 0xff5a1f, 0x1f8fff, 0x21b35b, 0xe0267f, 0xffb300, 0x7a3cff, 0x00b3a6, 0xd61f26, 0xff7fb0, 0x7fc41c,
    0x2c3ea8, 0xb04fd8, 0x3c4654, 0x8a5a2b,
];

/// What a client needs to draw the game and predict its own machine.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rules {
    /// Earlier servers lack both the gold zone and the sunny bonfire bonus.
    #[serde(default)]
    pub gold_rush: bool,
    pub tiers: [Tier; 5],
    pub accel: f64,
    pub brake: f64,
    pub own_snow: f64,
    pub heated: f64,
    pub chute: [f64; 5],
    pub flight_base: f64,
    pub flight_per_m: f64,
    pub fire_radius: f64,
    pub stall_ticks: u32,
    pub ghost_ticks: u32,
    pub colors: [u32; SLOTS],
}

pub const RULES: Rules = Rules {
    gold_rush: true,
    tiers: TIERS,
    accel: ACCEL,
    brake: BRAKE,
    own_snow: OWN_SNOW,
    heated: HEATED_BOOST,
    chute: CHUTE_ANGLES,
    flight_base: FLIGHT_BASE,
    flight_per_m: FLIGHT_PER_M,
    fire_radius: FIRE_RADIUS,
    stall_ticks: STALL_TICKS,
    ghost_ticks: GHOST_TICKS,
    colors: COLORS,
};
