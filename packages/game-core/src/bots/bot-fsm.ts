import type { BotState } from "./bot-types";

export function nextBotState(current: BotState): BotState {
  if (current === "SpawnRecover") {
    return "SeekStarterZone";
  }

  return current;
}
