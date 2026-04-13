export type BonfireStore = {
  count: number;
  /** Center x position */
  x: number[];
  /** Center y position */
  y: number[];
  /** Radius of the bonfire area */
  radius: number[];
  /** Snow waiting to be processed */
  pendingSnow: number[];
  /** Snow units melted per tick */
  meltRate: number[];
  /** Current overload level (pending - meltRate, clamped >= 0) */
  overload: number[];
  /** Track which player dumped snow, for score attribution */
  lastDumperPlayerId: number[];
};

export function createBonfireStore(count: number): BonfireStore {
  return {
    count,
    // Default: place bonfire in center of a 16x16 map
    x: new Array(count).fill(8),
    y: new Array(count).fill(8),
    radius: new Array(count).fill(2),
    pendingSnow: new Array(count).fill(0),
    meltRate: new Array(count).fill(4),
    overload: new Array(count).fill(0),
    lastDumperPlayerId: new Array(count).fill(0),
  };
}

/**
 * Returns which bonfire (index) a cell is inside, or -1 if none.
 */
export function getBonfireAtCell(bonfires: BonfireStore, cx: number, cy: number): number {
  for (let i = 0; i < bonfires.count; i += 1) {
    const dx = cx - bonfires.x[i];
    const dy = cy - bonfires.y[i];
    if (dx * dx + dy * dy <= bonfires.radius[i] * bonfires.radius[i]) {
      return i;
    }
  }
  return -1;
}
