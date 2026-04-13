import { createPlayerStore } from "../stores/player-store";
import { createRoundStore } from "../stores/round-store";
import type { MatchState } from "../types";

export function createMatchState(): MatchState {
  return {
    tick: 0,
    nowMs: 0,
    inputQueue: [],
    players: createPlayerStore(),
    round: createRoundStore()
  };
}
