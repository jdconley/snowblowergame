import { createServer } from "node:http";
import { WebSocketServer, WebSocket as WsWebSocket } from "ws";
import worker, { createLocalEnv } from "./index";
import {
  createMatchState,
  createSnowFieldStore,
  createZoneStore,
  createBonfireStore,
  stepMatch,
  type MatchState,
} from "../../../packages/game-core/src/index";
import { FIXED_TICK_MS } from "../../../packages/game-core/src/constants";
import {
  decodeClientMessage,
  encodeServerMessage,
} from "../../../packages/protocol/src/index";
import {
  buildFullSnapshot,
  broadcastSnapshot,
} from "./realtime/snapshot-builder";
import type { Session, SocketLike } from "./realtime/session-manager";

const env = createLocalEnv();
const port = Number(process.env.PORT ?? 8787);

// In-process match simulation for local dev
const matches = new Map<
  string,
  {
    state: MatchState;
    sessions: Map<SocketLike, Session>;
    nextPlayerId: number;
  }
>();

function getOrCreateMatch(roomId: string) {
  if (!matches.has(roomId)) {
    const state = createMatchState();

    // Use a larger map for dev (32x32 instead of 16x16)
    state.snow = createSnowFieldStore(32, 32, 4);
    state.zones = createZoneStore(8);
    state.bonfires = createBonfireStore(2);
    state.bonfires.x[0] = 10;
    state.bonfires.y[0] = 16;
    state.bonfires.radius[0] = 2;
    state.bonfires.x[1] = 22;
    state.bonfires.y[1] = 16;
    state.bonfires.radius[1] = 2;
    state.round.remainingSnowCells = 32 * 32;
    state.round.endThreshold = Math.floor(32 * 32 * 0.1);

    // Remove the default player (createMatchState adds player 1)
    state.players.ids.length = 0;
    state.players.heading.length = 0;
    state.players.chuteIndex.length = 0;
    state.players.x.length = 0;
    state.players.y.length = 0;
    state.scores.byPlayerId.clear();
    state.scores.sessionByPlayerId.clear();
    state.combat.jam.length = 0;
    state.combat.pendingFreshHits.length = 0;
    state.combat.stallTicks.length = 0;
    state.combat.shieldTicks.length = 0;
    state.progression.xp.length = 0;
    state.progression.tier.length = 0;

    matches.set(roomId, {
      state,
      sessions: new Map(),
      nextPlayerId: 1,
    });
  }
  return matches.get(roomId)!;
}

const server = createServer(async (request, response) => {
  const requestUrl = new URL(
    request.url ?? "/",
    `http://${request.headers.host ?? "127.0.0.1"}`,
  );

  response.setHeader("Access-Control-Allow-Origin", "*");
  response.setHeader("Access-Control-Allow-Methods", "GET, POST, OPTIONS");
  response.setHeader("Access-Control-Allow-Headers", "Content-Type");

  if (request.method === "OPTIONS") {
    response.statusCode = 204;
    response.end();
    return;
  }

  const workerResponse = await worker.fetch(
    new Request(requestUrl.toString(), { method: request.method ?? "GET" }),
    env,
  );

  response.statusCode = workerResponse.status;
  workerResponse.headers.forEach((value, key) => {
    response.setHeader(key, value);
  });
  response.end(await workerResponse.text());
});

// WebSocket upgrade handling
const wss = new WebSocketServer({ noServer: true });

server.on("upgrade", (request, socket, head) => {
  const url = new URL(
    request.url ?? "/",
    `http://${request.headers.host ?? "127.0.0.1"}`,
  );
  const connectMatch = url.pathname.match(/^\/api\/connect\/(.+)$/);

  if (!connectMatch) {
    socket.destroy();
    return;
  }

  wss.handleUpgrade(request, socket, head, (ws) => {
    handleConnection(ws, connectMatch[1]);
  });
});

function handleConnection(ws: WsWebSocket, roomId: string): void {
  const match = getOrCreateMatch(roomId);
  const playerId = match.nextPlayerId;
  match.nextPlayerId += 1;

  const s = match.state;
  const w = s.snow.width;
  const h = s.snow.height;

  // Add player to simulation
  const spawnIndex = (playerId - 1) % 4;
  const spawns = [
    { x: 1, y: 1 },
    { x: w - 2, y: 1 },
    { x: 1, y: h - 2 },
    { x: w - 2, y: h - 2 },
  ];
  const spawn = spawns[spawnIndex];

  s.players.ids.push(playerId);
  s.players.heading.push(0);
  s.players.chuteIndex.push(2);
  s.players.x.push(spawn.x);
  s.players.y.push(spawn.y);
  s.scores.byPlayerId.set(playerId, 0);
  s.scores.sessionByPlayerId.set(playerId, 0);
  s.combat.jam.push(0);
  s.combat.pendingFreshHits.push(0);
  s.combat.stallTicks.push(0);
  s.combat.shieldTicks.push(0);
  s.progression.xp.push(0);
  s.progression.tier.push(0);

  // Create socket-like wrapper
  const socket: SocketLike = {
    send: (payload: string) => {
      if (ws.readyState === WsWebSocket.OPEN) {
        ws.send(payload);
      }
    },
    addEventListener: () => {},
  };

  const session: Session = { playerId, socket, lastAckSeq: 0 };
  match.sessions.set(socket, session);

  // Send welcome
  ws.send(
    encodeServerMessage({
      type: "welcome",
      playerId,
      roomId,
      protocolVersion: 1,
    }),
  );

  // Send full snapshot
  ws.send(
    encodeServerMessage({
      type: "full-snapshot",
      ...buildFullSnapshot(s, 0),
    }),
  );

  // Handle incoming messages
  ws.on("message", (data) => {
    try {
      const input = decodeClientMessage(String(data));
      if (input.type === "input") {
        s.inputQueue.push({
          playerId,
          seq: input.seq,
          heading: input.heading,
          chute: input.chute,
          sentAt: input.sentAt,
        });
        session.lastAckSeq = input.seq;
      }
    } catch {
      // ignore
    }
  });

  ws.on("close", () => {
    match.sessions.delete(socket);
    const idx = s.players.ids.indexOf(playerId);
    if (idx >= 0) {
      s.players.ids.splice(idx, 1);
      s.players.heading.splice(idx, 1);
      s.players.chuteIndex.splice(idx, 1);
      s.players.x.splice(idx, 1);
      s.players.y.splice(idx, 1);
      s.combat.jam.splice(idx, 1);
      s.combat.pendingFreshHits.splice(idx, 1);
      s.combat.stallTicks.splice(idx, 1);
      s.combat.shieldTicks.splice(idx, 1);
      s.progression.xp.splice(idx, 1);
      s.progression.tier.splice(idx, 1);
    }
  });

  console.log(`Player ${playerId} connected to room ${roomId}`);
}

// Simulation tick loop
setInterval(() => {
  for (const [, match] of matches) {
    if (match.sessions.size > 0) {
      stepMatch(match.state, FIXED_TICK_MS);
      broadcastSnapshot(match.state, match.sessions);
    }
  }
}, FIXED_TICK_MS);

server.listen(port, "127.0.0.1", () => {
  console.log(`worker dev server listening on http://127.0.0.1:${port}`);
  console.log(
    `WebSocket available at ws://127.0.0.1:${port}/api/connect/:roomId`,
  );
});
