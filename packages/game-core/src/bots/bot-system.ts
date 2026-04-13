import { nextBotState } from "./bot-fsm";
import type { MatchState } from "../types";

export function stepBots(state: MatchState): void {
  if (!state.bots.enabled) {
    return;
  }

  for (let botIndex = 0; botIndex < state.bots.state.length; botIndex += 1) {
    state.bots.state[botIndex] = nextBotState(state.bots.state[botIndex]);
  }
}
