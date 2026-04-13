import { COUNTDOWN_TICKS, ROUND_END_SNOW_RATIO } from "../constants";
import { createBonfireStore } from "../stores/bonfire-store";
import { createSnowFieldStore } from "../stores/snow-field-store";
import { createZoneStore } from "../stores/zone-store";
import type { MatchState } from "../types";

/**
 * Round system — manages the match lifecycle.
 *
 * No timer: round ends when remaining snow drops below threshold (GDD §6).
 * 5-second countdown before reset (GDD §6).
 * Session score accumulates across rounds (GDD §20).
 */
function resetRound(state: MatchState): void {
  // Accumulate round scores into session scores
  for (const [playerId, roundScore] of state.scores.byPlayerId.entries()) {
    const sessionScore = state.scores.sessionByPlayerId.get(playerId) ?? 0;
    state.scores.sessionByPlayerId.set(playerId, sessionScore + roundScore);
  }

  // Reset round state
  state.round.phase = "running";
  state.round.countdownTicks = 0;
  state.round.roundNumber += 1;

  // Reset snow grid
  state.snow = createSnowFieldStore(state.snow.width, state.snow.height, state.snow.chunkSize);
  state.round.remainingSnowCells = state.snow.depth.length;
  state.round.endThreshold = Math.floor(state.snow.depth.length * ROUND_END_SNOW_RATIO);

  // Reset zones
  state.zones = createZoneStore(state.zones.count);
  state.bonfires = createBonfireStore(state.bonfires.count);

  // Reset round scores (session scores persist)
  for (const playerId of state.scores.byPlayerId.keys()) {
    state.scores.byPlayerId.set(playerId, 0);
  }

  // Reset progression (keep tier but reset XP)
  for (let i = 0; i < state.progression.xp.length; i += 1) {
    state.progression.xp[i] = 0;
  }

  // Clear combat state
  for (let i = 0; i < state.combat.jam.length; i += 1) {
    state.combat.jam[i] = 0;
    state.combat.pendingFreshHits[i] = 0;
    state.combat.stallTicks[i] = 0;
    state.combat.shieldTicks[i] = 0;
  }
}

export function stepRound(state: MatchState): void {
  if (
    state.round.phase === "running" &&
    state.round.remainingSnowCells <= state.round.endThreshold
  ) {
    state.round.phase = "countdown";
    state.round.countdownTicks = COUNTDOWN_TICKS;
    return;
  }

  if (state.round.phase === "countdown") {
    state.round.countdownTicks -= 1;

    if (state.round.countdownTicks <= 0) {
      resetRound(state);
    }
  }
}
