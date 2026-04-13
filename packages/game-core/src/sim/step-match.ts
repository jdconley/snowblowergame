import { stepSnow } from "../systems/snow-system";
import type { MatchState } from "../types";

export function stepMatch(state: MatchState, dtMs: number): void {
  state.nowMs += dtMs;

  while (state.inputQueue.length > 0) {
    const input = state.inputQueue.shift();

    if (!input) {
      continue;
    }

    const playerIndex = state.players.ids.indexOf(input.playerId);

    if (playerIndex >= 0) {
      state.players.heading[playerIndex] = input.heading;
      state.players.chuteIndex[playerIndex] = input.chute;
    }
  }

  stepSnow(state);
  state.tick += 1;
}
