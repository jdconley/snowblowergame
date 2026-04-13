import { TURN_STEP } from "../constants";
import { stepBots } from "../bots/bot-system";
import { stepBonfires } from "../systems/bonfire-system";
import { stepMovement } from "../systems/movement-system";
import { stepProgression } from "../systems/progression-system";
import { stepPvp } from "../systems/pvp-system";
import { stepRound } from "../systems/round-system";
import { stepSnow } from "../systems/snow-system";
import { stepZones } from "../systems/zone-system";
import type { MatchState } from "../types";

export function stepMatch(state: MatchState, dtMs: number): void {
  state.nowMs += dtMs;

  // Process input queue: apply heading as stepped turn, chute as index
  while (state.inputQueue.length > 0) {
    const input = state.inputQueue.shift();

    if (!input) {
      continue;
    }

    const playerIndex = state.players.ids.indexOf(input.playerId);

    if (playerIndex >= 0) {
      // Stepped turning: input.heading is -1 (left), 0 (straight), or 1 (right)
      state.players.heading[playerIndex] += input.heading * TURN_STEP;
      state.players.chuteIndex[playerIndex] = Math.max(0, Math.min(4, input.chute));
    }
  }

  // System execution order matters:
  // 1. Movement — update positions
  // 2. Snow — clear under machines, eject through chutes
  // 3. Zones — check discovery, ownership, completion
  // 4. Bonfires — process pending snow, scoring
  // 5. PvP — detect fresh snow hits, jam, stall, wipeout
  // 6. Progression — XP and tier-up
  // 7. Round — check end condition, countdown, reset
  // 8. Bots — AI decisions
  stepMovement(state);
  stepSnow(state);
  stepZones(state);
  stepBonfires(state);
  stepPvp(state);
  stepProgression(state);
  stepRound(state);
  stepBots(state);
  state.tick += 1;
}
