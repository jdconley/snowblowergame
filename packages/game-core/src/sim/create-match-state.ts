import { createPlayerStore } from "../stores/player-store";
import { createRoundStore } from "../stores/round-store";
import { createSnowFieldStore } from "../stores/snow-field-store";
import { createZoneStore } from "../stores/zone-store";
import type { MatchState } from "../types";

export function createMatchState(): MatchState {
  return {
    tick: 0,
    nowMs: 0,
    inputQueue: [],
    players: createPlayerStore(),
    round: createRoundStore(),
    snow: createSnowFieldStore(16, 16, 4),
    zones: createZoneStore(8)
  };
}
