import {
  createMatchState,
  stepMatch,
  type MatchState,
} from "../../../../packages/game-core/src/index";
import {
  decodeClientMessage,
  encodeServerMessage,
} from "../../../../packages/protocol/src/index";
import { FIXED_TICK_MS } from "../../../../packages/game-core/src/constants";
import { DurableObject, WebSocketRequestResponsePair } from "../env";
import { serializeCheckpoint } from "../realtime/checkpoint";
import { buildDebugStats } from "../realtime/debug-stats";
import {
  buildSnapshot,
  broadcastSnapshot,
  buildFullSnapshot,
} from "../realtime/snapshot-builder";
import {
  registerSession,
  type Session,
  type SocketLike,
  type SocketMessageEvent,
} from "../realtime/session-manager";

export class MatchDO extends DurableObject {
  private readonly sessions = new Map<SocketLike, Session>();
  private readonly matchState: MatchState = createMatchState();
  private nextPlayerId = 1;
  private started = false;

  public constructor(
    ctx: ConstructorParameters<typeof DurableObject>[0],
    env: ConstructorParameters<typeof DurableObject>[1],
  ) {
    super(ctx, env);
    this.ctx.setWebSocketAutoResponse(
      new WebSocketRequestResponsePair("ping", "pong"),
    );
  }

  public async fetch(request: Request): Promise<Response> {
    const url = new URL(request.url);

    if (url.pathname === "/ws") {
      return this.handleWebSocket();
    }

    return new Response("Not Found", { status: 404 });
  }

  private handleWebSocket(): Response {
    // Create a WebSocket pair (Cloudflare Workers runtime API)
    const pair = new WebSocketPair();
    const client = pair[0];
    const server = pair[1];

    const playerId = this.nextPlayerId;
    this.nextPlayerId += 1;

    // Add player to the simulation
    this.addPlayer(playerId);

    // Wrap server WebSocket as SocketLike
    const socket: SocketLike = {
      send: (payload: string) => {
        try {
          server.send(payload);
        } catch {
          // ignore closed sockets
        }
      },
      addEventListener: (
        _type: "message",
        listener: (event: SocketMessageEvent) => void,
      ) => {
        server.addEventListener("message", (event) => {
          listener({ data: String(event.data) });
        });
      },
    };

    const session = registerSession(this.sessions, socket, playerId);

    // Handle incoming messages
    server.addEventListener("message", (event) => {
      const input = decodeClientMessage(String(event.data));

      if (input.type === "input") {
        this.matchState.inputQueue.push({
          playerId: session.playerId,
          seq: input.seq,
          heading: input.heading,
          chute: input.chute,
          sentAt: input.sentAt,
        });
        session.lastAckSeq = input.seq;
      }
    });

    server.addEventListener("close", () => {
      this.sessions.delete(socket);
      this.removePlayer(playerId);
    });

    server.accept();

    // Send welcome + full snapshot
    socket.send(
      encodeServerMessage({
        type: "welcome",
        playerId,
        roomId: "room-1",
        protocolVersion: 1,
      }),
    );

    socket.send(
      encodeServerMessage({
        type: "full-snapshot",
        ...buildFullSnapshot(this.matchState, 0),
      }),
    );

    // Start the simulation loop if not already running
    if (!this.started) {
      this.started = true;
      void this.ctx.storage.setAlarm(Date.now() + FIXED_TICK_MS);
    }

    return new Response(null, {
      status: 101,
      webSocket: client,
    });
  }

  private addPlayer(playerId: number): void {
    const s = this.matchState;
    // Pick a spawn point
    const spawnIndex = (playerId - 1) % 4;
    const spawns = [
      { x: 1, y: 1 },
      { x: s.snow.width - 2, y: 1 },
      { x: 1, y: s.snow.height - 2 },
      { x: s.snow.width - 2, y: s.snow.height - 2 },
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
  }

  private removePlayer(playerId: number): void {
    const s = this.matchState;
    const idx = s.players.ids.indexOf(playerId);
    if (idx < 0) return;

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

  public async alarm(): Promise<void> {
    stepMatch(this.matchState, FIXED_TICK_MS);
    broadcastSnapshot(this.matchState, this.sessions);
    for (const session of this.sessions.values()) {
      const snapshotBytes = encodeServerMessage({
        type: "snapshot",
        ...buildSnapshot(this.matchState, session.lastAckSeq),
      }).length;
      const debugStats = buildDebugStats(this.matchState, snapshotBytes, FIXED_TICK_MS);
      try {
        session.socket.send(
          encodeServerMessage({
            type: "debug",
            ...debugStats,
          }),
        );
      } catch {
        // Socket might be closed, ignore
      }
    }
    await this.ctx.storage.put(
      "checkpoint",
      serializeCheckpoint({ tick: this.matchState.tick }),
    );
    await this.ctx.storage.setAlarm(Date.now() + FIXED_TICK_MS);
  }

  // Test helper — used by unit tests to simulate a connection
  public async connectClient(): Promise<Array<{ type: string }>> {
    const capturedMessages: Array<{ type: string }> = [];
    const socket: SocketLike = {
      send: (payload: string) => {
        capturedMessages.push(JSON.parse(payload) as { type: string });
      },
      addEventListener: () => {},
    };

    const playerId = this.nextPlayerId;
    this.nextPlayerId += 1;
    this.addPlayer(playerId);
    registerSession(this.sessions, socket, playerId);

    socket.send(
      encodeServerMessage({
        type: "welcome",
        playerId,
        roomId: "room-1",
        protocolVersion: 1,
      }),
    );

    socket.send(
      encodeServerMessage({
        type: "full-snapshot",
        ...buildFullSnapshot(this.matchState, 0),
      }),
    );

    return capturedMessages;
  }
}
