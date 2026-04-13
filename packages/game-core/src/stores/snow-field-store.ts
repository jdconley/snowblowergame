export type SnowFieldStore = {
  width: number;
  height: number;
  chunkSize: number;
  depth: Uint8Array;
  freshUntilTick: Uint32Array;
  /** Which player last cleared each cell (for zone ownership) */
  ownerPlayerId: Int16Array;
  /** Which player threw the fresh snow on each cell (for PvP hit detection) */
  freshPlayerId: Int16Array;
  dirtyChunkIds: Set<number>;
};

export function createSnowFieldStore(width: number, height: number, chunkSize: number): SnowFieldStore {
  return {
    width,
    height,
    chunkSize,
    depth: new Uint8Array(width * height).fill(3),
    freshUntilTick: new Uint32Array(width * height),
    ownerPlayerId: new Int16Array(width * height),
    freshPlayerId: new Int16Array(width * height),
    dirtyChunkIds: new Set()
  };
}

export function getChunkId(store: SnowFieldStore, x: number, y: number): number {
  const chunkX = Math.floor(x / store.chunkSize);
  const chunkY = Math.floor(y / store.chunkSize);
  const chunksPerRow = Math.ceil(store.width / store.chunkSize);
  return chunkY * chunksPerRow + chunkX;
}
