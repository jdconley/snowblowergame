export type SnowChunkSnapshot = {
  chunkId: number;
  cells: number[];
};

export type MatchSnapshot = {
  tick: number;
  ackSeq: number;
  players: unknown[];
  snowChunks?: SnowChunkSnapshot[];
};
