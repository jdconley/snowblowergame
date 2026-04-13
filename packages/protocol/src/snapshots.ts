export type SnowChunkSnapshot = {
  chunkId: number;
  cells: number[];
};

export type PlayerSnapshot = {
  playerId: number;
  x: number;
  y: number;
  heading: number;
  chute: number;
  tier: number;
  jam: number;
  stallTicks: number;
  shieldTicks: number;
};

export type ZoneSnapshot = {
  id: number;
  x: number;
  y: number;
  w: number;
  h: number;
  revealed: boolean;
  heated: boolean;
  remainingCells: number;
  totalCells: number;
  value: number;
  dominantPlayerId: number;
};

export type BonfireSnapshot = {
  id: number;
  x: number;
  y: number;
  radius: number;
  pendingSnow: number;
  overload: number;
};

export type MatchSnapshot = {
  tick: number;
  ackSeq: number;
  players: PlayerSnapshot[];
  snowChunks?: SnowChunkSnapshot[];
  zones?: ZoneSnapshot[];
  bonfires?: BonfireSnapshot[];
  roundPhase?: "running" | "countdown";
  countdownTicks?: number;
  remainingSnowCells?: number;
  scores?: Array<{ playerId: number; score: number }>;
};

export type FullSnapshot = MatchSnapshot & {
  mapId: string;
  mapWidth: number;
  mapHeight: number;
  /** Full snow depth grid for join-in-progress */
  snowDepth?: number[];
};
