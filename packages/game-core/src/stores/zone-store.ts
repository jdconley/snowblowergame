export type ZoneStore = {
  revealed: boolean[];
  heated: boolean[];
  remainingCells: number[];
  value: number[];
  dominantPlayerId: number[];
};

export function createZoneStore(zoneCount: number): ZoneStore {
  return {
    revealed: new Array(zoneCount).fill(false),
    heated: new Array(zoneCount).fill(false),
    remainingCells: new Array(zoneCount).fill(100),
    value: new Array(zoneCount).fill(100),
    dominantPlayerId: new Array(zoneCount).fill(0)
  };
}
