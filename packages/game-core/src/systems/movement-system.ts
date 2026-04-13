import {
  CHUTE_ANGLES,
  DEPTH_SPEED_MULTIPLIER,
  TIER_STATS,
  TURN_STEP,
} from "../constants";
import type { MatchState } from "../types";

/**
 * Applies player heading input as stepped turning, then moves each player
 * forward in their current heading at a speed determined by tier and snow depth.
 *
 * Stalled players (combat.stallTicks > 0) do not move (GDD §17.2).
 */
export function stepMovement(state: MatchState): void {
  for (let i = 0; i < state.players.ids.length; i += 1) {
    // Stalled players cannot move
    if (state.combat.stallTicks[i] > 0) {
      continue;
    }

    const tier = state.progression.tier[i];
    const stats = TIER_STATS[tier];

    // Resolve speed based on snow depth under player
    const cellX = Math.floor(state.players.x[i]);
    const cellY = Math.floor(state.players.y[i]);
    const cellIndex = cellY * state.snow.width + cellX;
    const depth = inBounds(cellX, cellY, state.snow.width, state.snow.height)
      ? state.snow.depth[cellIndex]
      : 0;
    const depthMultiplier = DEPTH_SPEED_MULTIPLIER[depth] ?? 1;

    const speed = stats.speed * depthMultiplier;

    // Move forward in current heading
    const heading = state.players.heading[i];
    const dx = Math.cos(heading) * speed;
    const dy = Math.sin(heading) * speed;

    const newX = state.players.x[i] + dx;
    const newY = state.players.y[i] + dy;

    // Clamp to map bounds
    state.players.x[i] = Math.max(0, Math.min(state.snow.width - 1, newX));
    state.players.y[i] = Math.max(0, Math.min(state.snow.height - 1, newY));
  }
}

/**
 * Resolves the chute world angle from the player's heading + chute index.
 */
export function getChuteWorldAngle(heading: number, chuteIndex: number): number {
  const offset = CHUTE_ANGLES[chuteIndex] ?? 0;
  return heading + offset;
}

function inBounds(x: number, y: number, w: number, h: number): boolean {
  return x >= 0 && x < w && y >= 0 && y < h;
}
