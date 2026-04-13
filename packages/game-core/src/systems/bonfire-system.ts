import { DEPTH_SPEED_MULTIPLIER, XP_PER_BONFIRE_MELT } from "../constants";
import { getBonfireAtCell } from "../stores/bonfire-store";
import { getChunkId } from "../stores/snow-field-store";
import type { MatchState } from "../types";

/**
 * Bonfire system — collects snow that lands in bonfire areas, processes it,
 * awards score, and creates physical congestion when overloaded.
 *
 * Snow in bonfire areas is consumed (removed from the map permanently).
 * Processing is rate-limited by melt rate per tick (GDD §16.3).
 * Overload creates visible congestion (GDD §16.4).
 */
export function stepBonfires(state: MatchState): void {
  // Collect snow that's inside bonfire areas
  collectSnowIntoBonfires(state);

  // Process pending snow at each bonfire
  for (let i = 0; i < state.bonfires.count; i += 1) {
    const melt = Math.min(
      state.bonfires.pendingSnow[i],
      state.bonfires.meltRate[i],
    );

    state.bonfires.pendingSnow[i] -= melt;

    // Overload = excess snow beyond what can be melted this tick
    state.bonfires.overload[i] = Math.max(
      0,
      state.bonfires.pendingSnow[i] - state.bonfires.meltRate[i],
    );

    // Award score to the player who dumped (GDD §16.1)
    if (melt > 0) {
      const dumperId = state.bonfires.lastDumperPlayerId[i];
      if (dumperId > 0) {
        const current = state.scores.byPlayerId.get(dumperId) ?? 0;
        state.scores.byPlayerId.set(dumperId, current + melt);

        // Award XP for bonfire melting
        const playerIndex = state.players.ids.indexOf(dumperId);
        if (playerIndex >= 0) {
          state.progression.xp[playerIndex] += XP_PER_BONFIRE_MELT * melt;
        }
      }
    }
  }
}

/**
 * Scan bonfire areas for snow and convert it to pending snow.
 * Snow within bonfire radius is consumed from the grid.
 */
function collectSnowIntoBonfires(state: MatchState): void {
  for (let bonfireIndex = 0; bonfireIndex < state.bonfires.count; bonfireIndex += 1) {
    const bx = state.bonfires.x[bonfireIndex];
    const by = state.bonfires.y[bonfireIndex];
    const r = state.bonfires.radius[bonfireIndex];

    // Scan the bounding box of the bonfire
    const minX = Math.max(0, Math.floor(bx - r));
    const maxX = Math.min(state.snow.width - 1, Math.ceil(bx + r));
    const minY = Math.max(0, Math.floor(by - r));
    const maxY = Math.min(state.snow.height - 1, Math.ceil(by + r));

    for (let cy = minY; cy <= maxY; cy += 1) {
      for (let cx = minX; cx <= maxX; cx += 1) {
        // Check if cell is within bonfire radius
        const dx = cx - bx;
        const dy = cy - by;
        if (dx * dx + dy * dy > r * r) continue;

        const cellIndex = cy * state.snow.width + cx;
        const depth = state.snow.depth[cellIndex];

        if (depth > 0) {
          // Consume snow into bonfire
          state.bonfires.pendingSnow[bonfireIndex] += depth;
          state.snow.depth[cellIndex] = 0;
          state.snow.dirtyChunkIds.add(getChunkId(state.snow, cx, cy));

          // Track who threw this snow (for score attribution)
          const thrower = state.snow.freshPlayerId[cellIndex];
          if (thrower > 0) {
            state.bonfires.lastDumperPlayerId[bonfireIndex] = thrower;
          }
        }
      }
    }
  }
}
