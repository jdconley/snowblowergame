import { createBotBlackboard } from "../bots/bot-blackboard";
import type { BotStore } from "../bots/bot-types";
import { createBonfireStore } from "../stores/bonfire-store";
import { createCombatStore } from "../stores/combat-store";
import { createPlayerStore } from "../stores/player-store";
import { createProgressionStore } from "../stores/progression-store";
import { createRoundStore } from "../stores/round-store";
import { createSnowFieldStore } from "../stores/snow-field-store";
import { createZoneStore } from "../stores/zone-store";
import type { MatchState } from "../types";

function createBotStore(count: number): BotStore {
  return {
    enabled: false,
    state: new Array(count).fill("SpawnRecover")
  };
}

export function createMatchState(): MatchState {
  return {
    tick: 0,
    nowMs: 0,
    inputQueue: [],
    players: createPlayerStore(),
    round: createRoundStore(),
    snow: createSnowFieldStore(16, 16, 4),
    zones: createZoneStore(8),
    bonfires: createBonfireStore(1),
    scores: {
      byPlayerId: new Map([[1, 0]]),
      sessionByPlayerId: new Map([[1, 0]]),
    },
    combat: createCombatStore(1),
    progression: createProgressionStore(1),
    bots: createBotStore(1),
    botBlackboard: createBotBlackboard(1)
  };
}
