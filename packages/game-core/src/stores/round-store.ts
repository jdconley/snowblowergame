import type { RoundStore } from "../types";

export function createRoundStore(): RoundStore {
  return {
    phase: "running"
  };
}
