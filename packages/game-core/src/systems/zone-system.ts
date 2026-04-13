import {
  FINISHER_BONUS_RATIO,
  XP_PER_SNOW_CLEAR,
  XP_PER_ZONE_CONTRIBUTION,
  ZONE_COMPLETION_RATIO,
} from "../constants";
import { getZoneAtCell } from "../stores/zone-store";
import type { MatchState } from "../types";

/**
 * Zone system — handles discovery, contribution tracking, completion, and heated state.
 *
 * Discovery: zones are hidden until a player clears snow inside them (GDD §14.2).
 * Ownership: per-patch — whoever last cleared a cell owns that patch (GDD §14.4).
 * Completion: 95% of zone cells cleared triggers completion (GDD §14.3).
 * Scoring: proportional by contribution + finisher bonus (GDD §14.5).
 * Heated: completed zones are locked, incoming snow melts fast (GDD §14.6).
 */
export function stepZones(state: MatchState): void {
  // Scan dirty chunks for zone interactions this tick
  for (const chunkId of state.snow.dirtyChunkIds) {
    processChunkForZones(state, chunkId);
  }

  // Check completion for each zone
  for (let zoneId = 0; zoneId < state.zones.count; zoneId += 1) {
    if (state.zones.heated[zoneId]) {
      // Heated zones melt incoming snow quickly (GDD §14.6)
      meltHeatedZone(state, zoneId);
      continue;
    }

    if (!state.zones.revealed[zoneId]) {
      continue;
    }

    // Recount remaining cells from the actual snow grid
    recountZone(state, zoneId);

    // Check 95% completion
    const total = state.zones.totalCells[zoneId];
    const remaining = state.zones.remainingCells[zoneId];
    const cleared = total - remaining;

    if (cleared >= total * ZONE_COMPLETION_RATIO) {
      completeZone(state, zoneId);
    }
  }
}

/**
 * Process a dirty chunk to discover zones and track ownership.
 */
function processChunkForZones(state: MatchState, chunkId: number): void {
  const chunkSize = state.snow.chunkSize;
  const chunksPerRow = Math.ceil(state.snow.width / chunkSize);
  const chunkX = (chunkId % chunksPerRow) * chunkSize;
  const chunkY = Math.floor(chunkId / chunksPerRow) * chunkSize;

  for (let dy = 0; dy < chunkSize; dy += 1) {
    for (let dx = 0; dx < chunkSize; dx += 1) {
      const cx = chunkX + dx;
      const cy = chunkY + dy;

      if (cx >= state.snow.width || cy >= state.snow.height) continue;

      const cellIndex = cy * state.snow.width + cx;
      const owner = state.snow.ownerPlayerId[cellIndex];

      if (owner === 0) continue; // No one has cleared this cell

      const zoneId = getZoneAtCell(state.zones, cx, cy);
      if (zoneId < 0) continue;

      // Discover zone on first contact (GDD §14.2)
      if (!state.zones.revealed[zoneId]) {
        state.zones.revealed[zoneId] = true;
      }

      // Track contribution
      const contributions = state.zones.contributions[zoneId];
      const prev = contributions.get(owner) ?? 0;
      contributions.set(owner, prev + 1);
    }
  }
}

/**
 * Recount remaining snow cells within a zone from the actual grid.
 */
function recountZone(state: MatchState, zoneId: number): void {
  const zx = state.zones.x[zoneId];
  const zy = state.zones.y[zoneId];
  const zw = state.zones.w[zoneId];
  const zh = state.zones.h[zoneId];
  let remaining = 0;

  for (let dy = 0; dy < zh; dy += 1) {
    for (let dx = 0; dx < zw; dx += 1) {
      const cx = zx + dx;
      const cy = zy + dy;
      if (cx >= state.snow.width || cy >= state.snow.height) continue;
      const cellIndex = cy * state.snow.width + cx;
      if (state.snow.depth[cellIndex] > 0) {
        remaining += 1;
      }
    }
  }

  state.zones.remainingCells[zoneId] = remaining;

  // Update dominant player
  updateDominantPlayer(state, zoneId);
}

/**
 * Complete a zone: distribute score proportionally, award finisher bonus.
 */
function completeZone(state: MatchState, zoneId: number): void {
  state.zones.heated[zoneId] = true;
  const zoneValue = state.zones.value[zoneId];
  const contributions = state.zones.contributions[zoneId];

  // Calculate total contributions
  let totalContrib = 0;
  for (const count of contributions.values()) {
    totalContrib += count;
  }

  if (totalContrib === 0) return;

  // Distribute score proportionally (GDD §14.5)
  for (const [playerId, count] of contributions.entries()) {
    const share = Math.floor(zoneValue * (count / totalContrib));
    const current = state.scores.byPlayerId.get(playerId) ?? 0;
    state.scores.byPlayerId.set(playerId, current + share);

    // Award XP for zone contribution
    const playerIndex = state.players.ids.indexOf(playerId);
    if (playerIndex >= 0) {
      state.progression.xp[playerIndex] += XP_PER_ZONE_CONTRIBUTION * count;
    }
  }

  // Finisher bonus to dominant player (GDD §14.5)
  const dominant = state.zones.dominantPlayerId[zoneId];
  if (dominant > 0) {
    const bonus = Math.floor(zoneValue * FINISHER_BONUS_RATIO);
    const current = state.scores.byPlayerId.get(dominant) ?? 0;
    state.scores.byPlayerId.set(dominant, current + bonus);
  }
}

/**
 * Heated zones melt incoming snow quickly (GDD §14.6).
 */
function meltHeatedZone(state: MatchState, zoneId: number): void {
  const zx = state.zones.x[zoneId];
  const zy = state.zones.y[zoneId];
  const zw = state.zones.w[zoneId];
  const zh = state.zones.h[zoneId];

  for (let dy = 0; dy < zh; dy += 1) {
    for (let dx = 0; dx < zw; dx += 1) {
      const cx = zx + dx;
      const cy = zy + dy;
      if (cx >= state.snow.width || cy >= state.snow.height) continue;
      const cellIndex = cy * state.snow.width + cx;
      // Rapidly melt any snow that lands on heated zones
      if (state.snow.depth[cellIndex] > 0) {
        state.snow.depth[cellIndex] = 0;
      }
    }
  }
}

/**
 * Update which player has the most contributions in a zone.
 */
function updateDominantPlayer(state: MatchState, zoneId: number): void {
  const contributions = state.zones.contributions[zoneId];
  let maxCount = 0;
  let dominant = 0;

  for (const [playerId, count] of contributions.entries()) {
    if (count > maxCount) {
      maxCount = count;
      dominant = playerId;
    }
  }

  state.zones.dominantPlayerId[zoneId] = dominant;
}
