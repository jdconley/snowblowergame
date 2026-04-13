import type { MatchState } from "../../../../packages/game-core/src/index";
import type { FullSnapshot, MatchSnapshot } from "../../../../packages/protocol/src/index";
import { encodeServerMessage } from "../../../../packages/protocol/src/index";
import type { Session } from "./session-manager";

export function buildSnapshot(state: MatchState, ackSeq: number): MatchSnapshot {
  return {
    tick: state.tick,
    ackSeq,
    players: state.players.ids.map((playerId, index) => ({
      playerId,
      x: state.players.x[index],
      y: state.players.y[index],
      heading: state.players.heading[index],
      chute: state.players.chuteIndex[index],
      tier: state.progression.tier[index] ?? 0,
      jam: state.combat.jam[index] ?? 0,
      stallTicks: state.combat.stallTicks[index] ?? 0,
      shieldTicks: state.combat.shieldTicks[index] ?? 0,
    })),
    snowChunks: Array.from(state.snow.dirtyChunkIds).map((chunkId) => {
      const chunkSize = state.snow.chunkSize;
      const chunksPerRow = Math.ceil(state.snow.width / chunkSize);
      const chunkX = (chunkId % chunksPerRow) * chunkSize;
      const chunkY = Math.floor(chunkId / chunksPerRow) * chunkSize;
      const cells: number[] = [];

      for (let dy = 0; dy < chunkSize; dy += 1) {
        for (let dx = 0; dx < chunkSize; dx += 1) {
          const cx = chunkX + dx;
          const cy = chunkY + dy;
          if (cx < state.snow.width && cy < state.snow.height) {
            cells.push(state.snow.depth[cy * state.snow.width + cx]);
          }
        }
      }

      return { chunkId, cells };
    }),
    zones: buildZoneSnapshots(state),
    bonfires: buildBonfireSnapshots(state),
    roundPhase: state.round.phase,
    countdownTicks: state.round.countdownTicks,
    remainingSnowCells: state.round.remainingSnowCells,
    scores: Array.from(state.scores.byPlayerId.entries()).map(([playerId, score]) => ({
      playerId,
      score,
    })),
  };
}

export function buildFullSnapshot(state: MatchState, ackSeq: number): FullSnapshot {
  const base = buildSnapshot(state, ackSeq);
  return {
    ...base,
    mapId: "city-block-01",
    mapWidth: state.snow.width,
    mapHeight: state.snow.height,
    snowDepth: Array.from(state.snow.depth),
  };
}

function buildZoneSnapshots(state: MatchState) {
  const zones = [];
  for (let i = 0; i < state.zones.count; i += 1) {
    zones.push({
      id: i,
      x: state.zones.x[i],
      y: state.zones.y[i],
      w: state.zones.w[i],
      h: state.zones.h[i],
      revealed: state.zones.revealed[i],
      heated: state.zones.heated[i],
      remainingCells: state.zones.remainingCells[i],
      totalCells: state.zones.totalCells[i],
      value: state.zones.value[i],
      dominantPlayerId: state.zones.dominantPlayerId[i],
    });
  }
  return zones;
}

function buildBonfireSnapshots(state: MatchState) {
  const bonfires = [];
  for (let i = 0; i < state.bonfires.count; i += 1) {
    bonfires.push({
      id: i,
      x: state.bonfires.x[i],
      y: state.bonfires.y[i],
      radius: state.bonfires.radius[i],
      pendingSnow: state.bonfires.pendingSnow[i],
      overload: state.bonfires.overload[i],
    });
  }
  return bonfires;
}

export function broadcastSnapshot(
  state: MatchState,
  sessions: Map<Session["socket"], Session>
): void {
  for (const session of sessions.values()) {
    const msg = encodeServerMessage({
      type: "snapshot",
      ...buildSnapshot(state, session.lastAckSeq),
    });
    try {
      session.socket.send(msg);
    } catch {
      // Socket might be closed, ignore
    }
  }
}
