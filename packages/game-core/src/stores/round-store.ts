import { ROUND_END_SNOW_RATIO } from "../constants";
import type { RoundStore } from "../types";

export function createRoundStore(): RoundStore {
  return {
    phase: "running",
    countdownTicks: 0,
    remainingSnowCells: 256,
    endThreshold: Math.floor(256 * ROUND_END_SNOW_RATIO),
    roundNumber: 1,
  };
}
