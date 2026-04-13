import { FRESH_SNOW_TICKS, TIER_STATS } from "../constants";
import { getChunkId, type SnowFieldStore } from "../stores/snow-field-store";
import { getZoneAtCell } from "../stores/zone-store";
import type { MatchState } from "../types";
import { getChuteWorldAngle } from "./movement-system";

/**
 * Clears snow under each player's machine based on tier clear-width,
 * then ejects that snow through the chute to land at tier-based range.
 *
 * Stalled players do not clear or eject snow (GDD §17.2).
 */
export function stepSnow(state: MatchState): void {
  state.snow.dirtyChunkIds.clear();

  for (let i = 0; i < state.players.ids.length; i += 1) {
    if (state.combat.stallTicks[i] > 0) {
      continue;
    }

    const tier = state.progression.tier[i];
    const stats = TIER_STATS[tier];
    const px = state.players.x[i];
    const py = state.players.y[i];
    const heading = state.players.heading[i];

    // Clear snow under the machine based on clear width
    const cleared = clearSnowUnderMachine(state, i, px, py, heading, stats.clearWidth);

    // Eject cleared snow through chute
    if (cleared > 0) {
      ejectSnow(state, i, px, py, heading, stats.chuteRange, cleared);
    }
  }

  // Update remaining snow cell count for round system
  updateRemainingSnow(state);
}

/**
 * Clears cells in a line perpendicular to heading centered on the player.
 * Returns the total amount of snow cleared.
 */
function clearSnowUnderMachine(
  state: MatchState,
  playerIndex: number,
  px: number,
  py: number,
  heading: number,
  clearWidth: number,
): number {
  const playerId = state.players.ids[playerIndex];
  // Perpendicular direction
  const perpX = -Math.sin(heading);
  const perpY = Math.cos(heading);
  const halfWidth = (clearWidth - 1) / 2;
  let totalCleared = 0;

  for (let w = -halfWidth; w <= halfWidth; w += 1) {
    const cx = Math.floor(px + perpX * w);
    const cy = Math.floor(py + perpY * w);

    if (!inBounds(cx, cy, state.snow.width, state.snow.height)) {
      continue;
    }

    const cellIndex = cy * state.snow.width + cx;
    const depth = state.snow.depth[cellIndex];

    if (depth > 0) {
      state.snow.depth[cellIndex] -= 1;
      totalCleared += 1;

      // Track patch ownership for zone system
      state.snow.ownerPlayerId[cellIndex] = playerId;
      const zoneId = getZoneAtCell(state.zones, cx, cy);
      if (zoneId >= 0) {
        state.zones.lastClearPlayerId[zoneId] = playerId;
      }

      state.snow.dirtyChunkIds.add(getChunkId(state.snow, cx, cy));
    }
  }

  return totalCleared;
}

/**
 * Ejects snow through the chute. Snow lands in a small splash area
 * at the chute range distance. Landed snow is marked fresh (GDD §13.3).
 */
function ejectSnow(
  state: MatchState,
  playerIndex: number,
  px: number,
  py: number,
  heading: number,
  chuteRange: number,
  amount: number,
): void {
  const chuteAngle = getChuteWorldAngle(heading, state.players.chuteIndex[playerIndex]);

  // Landing center
  const landX = Math.floor(px + Math.cos(chuteAngle) * chuteRange);
  const landY = Math.floor(py + Math.sin(chuteAngle) * chuteRange);

  // Splash area: deposit snow in a small cluster around the landing point
  const splashOffsets = [
    [0, 0],
    [1, 0], [-1, 0], [0, 1], [0, -1],
  ];

  let remaining = amount;
  for (const [ox, oy] of splashOffsets) {
    if (remaining <= 0) break;

    const lx = landX + ox;
    const ly = landY + oy;

    if (!inBounds(lx, ly, state.snow.width, state.snow.height)) {
      continue;
    }

    const cellIndex = ly * state.snow.width + lx;

    // Cap snow depth at 3 (deep)
    if (state.snow.depth[cellIndex] < 3) {
      state.snow.depth[cellIndex] += 1;
      remaining -= 1;
    }

    // Mark as fresh regardless (for PvP detection)
    state.snow.freshUntilTick[cellIndex] = state.tick + FRESH_SNOW_TICKS;
    state.snow.freshPlayerId[cellIndex] = state.players.ids[playerIndex];
    state.snow.dirtyChunkIds.add(getChunkId(state.snow, lx, ly));
  }
}

/**
 * Count remaining non-zero snow cells for round-end tracking.
 */
function updateRemainingSnow(state: MatchState): void {
  let count = 0;
  for (let i = 0; i < state.snow.depth.length; i += 1) {
    if (state.snow.depth[i] > 0) {
      count += 1;
    }
  }
  state.round.remainingSnowCells = count;
}

function inBounds(x: number, y: number, w: number, h: number): boolean {
  return x >= 0 && x < w && y >= 0 && y < h;
}

export type { SnowFieldStore };
