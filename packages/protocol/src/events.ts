export type MatchEvent =
  | { type: "zone-revealed"; zoneId: number }
  | { type: "zone-heated"; zoneId: number }
  | { type: "bonfire-overload"; bonfireId: number }
  | { type: "player-stalled"; playerId: number }
  | { type: "player-wiped-out"; playerId: number };
