import {
  JAM_DECAY_PER_TICK,
  JAM_THRESHOLD,
  SHIELD_DURATION_TICKS,
  STALL_DURATION_TICKS,
  XP_PER_PVP_HIT,
} from "../constants";
import type { MatchState } from "../types";

/**
 * PvP system — detects fresh snow hits on players, manages jam meter,
 * stall state, wipeout, respawn, and tier loss.
 *
 * Fresh snow hits: when a player stands on fresh snow thrown by another player (GDD §17.1).
 * Jam meter: rises from hits, decays when not under pressure (GDD §17.1).
 * Stall: triggered when jam >= threshold, player stops for ~1.5s (GDD §17.2).
 * Wipeout: if stalled player takes enough pressure, they wipe out (GDD §17.3).
 * Respawn: at furthest edge spawn, 5s shield, lose 1 tier (GDD §17.5).
 */
export function stepPvp(state: MatchState): void {
  // Detect fresh snow hits from the grid
  detectFreshSnowHits(state);

  for (let i = 0; i < state.players.ids.length; i += 1) {
    const playerId = state.players.ids[i];

    // Shield protection — skip PvP processing
    if (state.combat.shieldTicks[i] > 0) {
      state.combat.shieldTicks[i] -= 1;
      state.combat.jam[i] = 0;
      state.combat.pendingFreshHits[i] = 0;
      continue;
    }

    // Apply pending hits to jam meter
    const hits = state.combat.pendingFreshHits[i];
    state.combat.pendingFreshHits[i] = 0;

    if (hits > 0) {
      state.combat.jam[i] += hits;

      // Award XP to the attacker (tracked via freshPlayerId on the cells)
      // XP is already handled via the hit detection below
    } else if (state.combat.stallTicks[i] <= 0) {
      // Decay jam when not under pressure and not stalled
      state.combat.jam[i] = Math.max(0, state.combat.jam[i] - JAM_DECAY_PER_TICK);
    }

    // Check for stall trigger
    if (state.combat.stallTicks[i] <= 0 && state.combat.jam[i] >= JAM_THRESHOLD) {
      state.combat.stallTicks[i] = STALL_DURATION_TICKS;
      state.combat.jam[i] = 0;
      continue;
    }

    // Process active stall
    if (state.combat.stallTicks[i] > 0) {
      state.combat.stallTicks[i] -= 1;

      // Wipeout: if still taking hits while stalled (GDD §17.3)
      if (hits > 0 && state.combat.stallTicks[i] > 0) {
        triggerWipeout(state, i);
      }
    }
  }
}

/**
 * Scan around each player for fresh enemy snow.
 * If a player is standing on fresh snow thrown by another player, it counts as a hit.
 */
function detectFreshSnowHits(state: MatchState): void {
  for (let i = 0; i < state.players.ids.length; i += 1) {
    const playerId = state.players.ids[i];
    const px = Math.floor(state.players.x[i]);
    const py = Math.floor(state.players.y[i]);

    // Check cells around the player
    for (let dy = -1; dy <= 1; dy += 1) {
      for (let dx = -1; dx <= 1; dx += 1) {
        const cx = px + dx;
        const cy = py + dy;

        if (cx < 0 || cx >= state.snow.width || cy < 0 || cy >= state.snow.height) {
          continue;
        }

        const cellIndex = cy * state.snow.width + cx;

        // Is this cell fresh snow from an enemy?
        if (
          state.snow.freshUntilTick[cellIndex] > state.tick &&
          state.snow.freshPlayerId[cellIndex] > 0 &&
          state.snow.freshPlayerId[cellIndex] !== playerId
        ) {
          state.combat.pendingFreshHits[i] += 1;

          // Award XP to the attacker
          const attackerId = state.snow.freshPlayerId[cellIndex];
          const attackerIndex = state.players.ids.indexOf(attackerId);
          if (attackerIndex >= 0) {
            state.progression.xp[attackerIndex] += XP_PER_PVP_HIT;
          }

          // Consume the fresh state so it doesn't count again
          state.snow.freshUntilTick[cellIndex] = 0;
        }
      }
    }
  }
}

/**
 * Wipeout: player is buried, respawns at furthest edge spawn.
 * Loses 1 tier, gets shield protection, does NOT lose score (GDD §17.5).
 */
function triggerWipeout(state: MatchState, playerIndex: number): void {
  // Lose 1 tier (GDD §17.5)
  if (state.progression.tier[playerIndex] > 0) {
    state.progression.tier[playerIndex] -= 1;
  }

  // Clear stall
  state.combat.stallTicks[playerIndex] = 0;
  state.combat.jam[playerIndex] = 0;

  // Grant shield protection (GDD §17.5)
  state.combat.shieldTicks[playerIndex] = SHIELD_DURATION_TICKS;

  // Respawn at furthest edge from other players
  respawnAtFurthestEdge(state, playerIndex);
}

/**
 * Respawn player at the edge spawn point furthest from other players.
 */
function respawnAtFurthestEdge(state: MatchState, playerIndex: number): void {
  const w = state.snow.width;
  const h = state.snow.height;

  // Edge spawn candidates
  const spawns = [
    { x: 1, y: 1 },
    { x: w - 2, y: 1 },
    { x: 1, y: h - 2 },
    { x: w - 2, y: h - 2 },
  ];

  let bestSpawn = spawns[0];
  let bestMinDist = -1;

  for (const spawn of spawns) {
    let minDist = Infinity;

    for (let j = 0; j < state.players.ids.length; j += 1) {
      if (j === playerIndex) continue;
      const dx = state.players.x[j] - spawn.x;
      const dy = state.players.y[j] - spawn.y;
      const dist = dx * dx + dy * dy;
      if (dist < minDist) {
        minDist = dist;
      }
    }

    if (minDist > bestMinDist) {
      bestMinDist = minDist;
      bestSpawn = spawn;
    }
  }

  state.players.x[playerIndex] = bestSpawn.x;
  state.players.y[playerIndex] = bestSpawn.y;
}
