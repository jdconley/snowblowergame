export const FIXED_TICK_MS = 50;
export const TICKS_PER_SECOND = 1000 / FIXED_TICK_MS;

/** 5 fixed forward-facing chute angles across 180° arc (GDD §11.1) */
export const CHUTE_ANGLES = [
  -Math.PI / 2,  // hard left
  -Math.PI / 4,  // slight left
  0,             // straight ahead
  Math.PI / 4,   // slight right
  Math.PI / 2,   // hard right
] as const;

/** Small stepped turning increment per tick (GDD §11.1) */
export const TURN_STEP = Math.PI / 12; // 15 degrees per tick

/** Snow depth levels (GDD §13.2): 0=clear, 1=light, 2=medium, 3=deep */
export const SNOW_CLEAR = 0;
export const SNOW_LIGHT = 1;
export const SNOW_MEDIUM = 2;
export const SNOW_DEEP = 3;

/** Speed multipliers by snow depth (GDD §13.2) */
export const DEPTH_SPEED_MULTIPLIER = [1.0, 0.85, 0.65, 0.45] as const;

/** Speed reduction when driving through enemy snow vs own snow (GDD §13.4) */
export const ENEMY_SNOW_PENALTY = 0.7;
export const OWN_SNOW_PENALTY = 0.9;

/** Fresh snow window in ticks (1 second = 20 ticks at 50ms) (GDD §13.3) */
export const FRESH_SNOW_TICKS = TICKS_PER_SECOND;

/** Zone completion threshold — 95% clear (GDD §14.3) */
export const ZONE_COMPLETION_RATIO = 0.95;

/** Finisher bonus as percentage of zone value (GDD §14.5) */
export const FINISHER_BONUS_RATIO = 0.15;

/** PvP constants (GDD §17) */
export const JAM_THRESHOLD = 100;
export const JAM_DECAY_PER_TICK = 2;
export const STALL_DURATION_TICKS = Math.round(1.5 * TICKS_PER_SECOND); // ~1.5s
export const SHIELD_DURATION_TICKS = 5 * TICKS_PER_SECOND; // 5 seconds

/** Tier stats: [speed, clearWidth, chuteRange] per tier (GDD §19) */
export type TierStats = {
  speed: number;       // cells per tick
  clearWidth: number;  // cells cleared perpendicular to heading
  chuteRange: number;  // cells of throw distance
};

export const TIER_STATS: readonly TierStats[] = [
  // Tier 0 - Shovel: weakest, narrow, short throw
  { speed: 0.08, clearWidth: 1, chuteRange: 2 },
  // Tier 1 - Small walk-behind: baseline
  { speed: 0.12, clearWidth: 1, chuteRange: 3 },
  // Tier 2 - Large walk-behind: wider, modest range
  { speed: 0.14, clearWidth: 2, chuteRange: 4 },
  // Tier 3 - Small rider: noticeable speed gain
  { speed: 0.18, clearWidth: 2, chuteRange: 5 },
  // Tier 4 - Large rider: strongest
  { speed: 0.22, clearWidth: 3, chuteRange: 6 },
] as const;

/** XP thresholds per tier (GDD §19.2) — intentionally fast out of shovel */
export const XP_PER_TIER = [30, 80, 150, 250] as const;
export const MAX_TIER = 4;

/** XP rewards */
export const XP_PER_SNOW_CLEAR = 1;
export const XP_PER_BONFIRE_MELT = 2;
export const XP_PER_ZONE_CONTRIBUTION = 3;
export const XP_PER_PVP_HIT = 5;

/** Round-end threshold as fraction of total snow cells (GDD §6) */
export const ROUND_END_SNOW_RATIO = 0.1;
export const COUNTDOWN_TICKS = 5 * TICKS_PER_SECOND; // 5-second countdown
