import { getChunkId, type SnowFieldStore } from "../stores/snow-field-store";
import type { MatchState } from "../types";

function clearSnowUnderPlayer(state: MatchState, playerIndex: number): void {
  const x = Math.floor(state.players.x[playerIndex]);
  const y = Math.floor(state.players.y[playerIndex]);
  const cellIndex = y * state.snow.width + x;

  if (state.snow.depth[cellIndex] > 0) {
    state.snow.depth[cellIndex] -= 1;
    state.snow.freshUntilTick[cellIndex] = state.tick + 20;
    state.snow.dirtyChunkIds.add(getChunkId(state.snow, x, y));
  }
}

export function stepSnow(state: MatchState): void {
  state.snow.dirtyChunkIds.clear();

  for (let playerIndex = 0; playerIndex < state.players.ids.length; playerIndex += 1) {
    clearSnowUnderPlayer(state, playerIndex);
  }
}

export type { SnowFieldStore };
