import { MAX_TIER, XP_PER_TIER } from "../constants";
import type { MatchState } from "../types";

/**
 * Progression system — checks XP thresholds and tiers up players.
 *
 * XP thresholds vary per tier (GDD §19.4 — leave shovel state quickly).
 * Tier 0→1 requires only 30 XP, higher tiers need more.
 */
export function stepProgression(state: MatchState): void {
  for (let i = 0; i < state.progression.xp.length; i += 1) {
    const currentTier = state.progression.tier[i];
    if (currentTier >= MAX_TIER) continue;

    const threshold = XP_PER_TIER[currentTier];
    if (state.progression.xp[i] >= threshold) {
      state.progression.tier[i] += 1;
      state.progression.xp[i] -= threshold;
    }
  }
}
