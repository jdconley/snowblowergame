export type SnowFieldStore = {
  width: number;
  height: number;
  chunkSize: number;
  depth: Uint8Array;
  freshUntilTick: Uint16Array;
  dirtyChunkIds: Set<number>;
};

export function createSnowFieldStore(width: number, height: number, chunkSize: number): SnowFieldStore {
  return {
    width,
    height,
    chunkSize,
    depth: new Uint8Array(width * height).fill(3),
    freshUntilTick: new Uint16Array(width * height),
    dirtyChunkIds: new Set()
  };
}

export function getChunkId(store: SnowFieldStore, x: number, y: number): number {
  const chunkX = Math.floor(x / store.chunkSize);
  const chunkY = Math.floor(y / store.chunkSize);
  const chunksPerRow = Math.ceil(store.width / store.chunkSize);
  return chunkY * chunksPerRow + chunkX;
}
