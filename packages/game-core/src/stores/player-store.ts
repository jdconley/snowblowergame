import type { PlayerStore } from "../types";

export function createPlayerStore(): PlayerStore {
  return {
    ids: [1],
    heading: [0],
    chuteIndex: [2],
    x: [8],
    y: [8]
  };
}
