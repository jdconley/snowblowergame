export type ZoneStore = {
  /** Zone count */
  count: number;
  /** Whether the zone has been discovered by any player */
  revealed: boolean[];
  /** Whether the zone is fully completed and heated */
  heated: boolean[];
  /** Total cells in this zone */
  totalCells: number[];
  /** Remaining uncleared cells in this zone */
  remainingCells: number[];
  /** Score value of completing this zone */
  value: number[];
  /** Player with the most cleared patches */
  dominantPlayerId: number[];
  /** Player who most recently cleared a patch in this zone */
  lastClearPlayerId: number[];
  /** Spatial bounds: top-left x */
  x: number[];
  /** Spatial bounds: top-left y */
  y: number[];
  /** Spatial bounds: width */
  w: number[];
  /** Spatial bounds: height */
  h: number[];
  /** Per-player contribution counts per zone: Map<playerId, clearedCount> */
  contributions: Map<number, number>[];
};

export function createZoneStore(zoneCount: number): ZoneStore {
  // Default layout: zones arranged in a grid within the map
  const zones: ZoneStore = {
    count: zoneCount,
    revealed: new Array(zoneCount).fill(false),
    heated: new Array(zoneCount).fill(false),
    totalCells: [],
    remainingCells: [],
    value: [],
    dominantPlayerId: new Array(zoneCount).fill(0),
    lastClearPlayerId: new Array(zoneCount).fill(0),
    x: [],
    y: [],
    w: [],
    h: [],
    contributions: [],
  };

  // Place zones in a simple grid pattern for now
  const cols = Math.ceil(Math.sqrt(zoneCount));
  for (let i = 0; i < zoneCount; i += 1) {
    const col = i % cols;
    const row = Math.floor(i / cols);
    const zoneW = 3;
    const zoneH = 3;
    zones.x.push(2 + col * 4);
    zones.y.push(2 + row * 4);
    zones.w.push(zoneW);
    zones.h.push(zoneH);
    zones.totalCells.push(zoneW * zoneH);
    zones.remainingCells.push(zoneW * zoneH);
    zones.value.push(100 + i * 20);
    zones.contributions.push(new Map());
  }

  return zones;
}

/**
 * Returns which zone (index) a cell belongs to, or -1 if none.
 */
export function getZoneAtCell(zones: ZoneStore, cx: number, cy: number): number {
  for (let i = 0; i < zones.count; i += 1) {
    if (
      cx >= zones.x[i] &&
      cx < zones.x[i] + zones.w[i] &&
      cy >= zones.y[i] &&
      cy < zones.y[i] + zones.h[i]
    ) {
      return i;
    }
  }
  return -1;
}
