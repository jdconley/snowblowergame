export type InputCommand = {
  playerId: number;
  seq: number;
  heading: number;
  chute: number;
  sentAt: number;
};

export type PlayerStore = {
  ids: number[];
  heading: number[];
  chuteIndex: number[];
  x: number[];
  y: number[];
};

export type RoundStore = {
  phase: "running" | "countdown";
  countdownTicks: number;
  remainingSnowCells: number;
  endThreshold: number;
  roundNumber: number;
};

export type ScoreStore = {
  byPlayerId: Map<number, number>;
  /** Session score persists across rounds */
  sessionByPlayerId: Map<number, number>;
};

export type MatchState = {
  tick: number;
  nowMs: number;
  inputQueue: InputCommand[];
  players: PlayerStore;
  round: RoundStore;
  snow: import("./stores/snow-field-store").SnowFieldStore;
  zones: import("./stores/zone-store").ZoneStore;
  bonfires: import("./stores/bonfire-store").BonfireStore;
  scores: ScoreStore;
  combat: import("./stores/combat-store").CombatStore;
  progression: import("./stores/progression-store").ProgressionStore;
  bots: import("./bots/bot-types").BotStore;
  botBlackboard: import("./bots/bot-blackboard").BotBlackboard;
};
