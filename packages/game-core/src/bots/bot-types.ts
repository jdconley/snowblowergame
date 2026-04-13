export type BotState =
  | "SpawnRecover"
  | "SeekStarterZone"
  | "ClearOwnedZone"
  | "ContestZone"
  | "DumpAtBonfire"
  | "SabotageEnemyZone"
  | "PressureStalledEnemy"
  | "EvadeDanger"
  | "LateRoundScarcitySweep";

export type BotStore = {
  enabled: boolean;
  state: BotState[];
};
