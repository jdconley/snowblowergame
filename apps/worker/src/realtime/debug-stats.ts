import type { MatchState } from "../../../../packages/game-core/src/index";

export type DebugStats = {
  fps: number;
  tickMs: number;
  dirtyChunkCount: number;
  snapshotBytes: number;
  playerCount: number;
  botCount: number;
};

export function buildDebugStats(
  state: MatchState,
  snapshotBytes: number,
  tickMs: number
): DebugStats {
  return {
    fps: 60,
    tickMs,
    dirtyChunkCount: state.snow.dirtyChunkIds.size,
    snapshotBytes,
    playerCount: state.players.ids.length,
    botCount: state.bots.enabled ? state.bots.state.length : 0
  };
}
