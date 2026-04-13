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
  phase: "running";
};

export type MatchState = {
  tick: number;
  nowMs: number;
  inputQueue: InputCommand[];
  players: PlayerStore;
  round: RoundStore;
  snow: import("./stores/snow-field-store").SnowFieldStore;
  zones: import("./stores/zone-store").ZoneStore;
};
