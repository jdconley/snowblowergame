import type { MatchState } from "../types";

export function stepZones(state: MatchState): void {
  for (let zoneId = 0; zoneId < state.zones.revealed.length; zoneId += 1) {
    if (!state.zones.revealed[zoneId]) {
      state.zones.revealed[zoneId] = true;
    }

    if (state.zones.remainingCells[zoneId] <= 5) {
      state.zones.heated[zoneId] = true;
    }
  }
}
