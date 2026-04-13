import type { ClientMessage, ServerMessage } from "../../../../../packages/protocol/src/index";
import type { FullSnapshot, MatchSnapshot } from "../../../../../packages/protocol/src/snapshots";

export type GameState = {
  connected: boolean;
  playerId: number;
  /** Full snapshot received on join */
  fullSnapshot: FullSnapshot | null;
  /** Latest delta snapshot */
  latestSnapshot: MatchSnapshot | null;
  /** Latest debug stats */
  latestDebug: Extract<ServerMessage, { type: "debug" }> | null;
  /** Merged snow depth grid (full + deltas applied) */
  snowDepth: number[];
  mapWidth: number;
  mapHeight: number;
};

export type MatchConnection = {
  state: GameState;
  socket: WebSocket | null;
  nextSeq: number;
  connect(wsUrl: string): void;
  sendInput(heading: number, chute: number): void;
  disconnect(): void;
  onStateChange: ((state: GameState) => void) | null;
};

export function createMatchConnection(): MatchConnection {
  const gameState: GameState = {
    connected: false,
    playerId: 0,
    fullSnapshot: null,
    latestSnapshot: null,
    latestDebug: null,
    snowDepth: [],
    mapWidth: 0,
    mapHeight: 0,
  };

  const connection: MatchConnection = {
    state: gameState,
    socket: null,
    nextSeq: 1,
    onStateChange: null,

    connect(wsUrl: string) {
      const ws = new WebSocket(wsUrl);
      this.socket = ws;

      ws.onopen = () => {
        gameState.connected = true;
        this.onStateChange?.(gameState);
      };

      ws.onmessage = (event) => {
        const message = JSON.parse(String(event.data)) as ServerMessage;

        if (message.type === "welcome") {
          gameState.playerId = message.playerId;
          this.onStateChange?.(gameState);
          return;
        }

        if (message.type === "full-snapshot") {
          const full = message as unknown as { type: "full-snapshot" } & FullSnapshot;
          gameState.fullSnapshot = full;
          gameState.mapWidth = full.mapWidth;
          gameState.mapHeight = full.mapHeight;
          gameState.snowDepth = full.snowDepth ?? [];
          gameState.latestSnapshot = full;
          this.onStateChange?.(gameState);
          return;
        }

        if (message.type === "snapshot") {
          const snap = message as unknown as { type: "snapshot" } & MatchSnapshot;
          gameState.latestSnapshot = snap;

          // Apply dirty chunk updates to the snow grid
          if (snap.snowChunks && gameState.mapWidth > 0) {
            for (const chunk of snap.snowChunks) {
              applyChunkToGrid(
                gameState.snowDepth,
                gameState.mapWidth,
                gameState.mapHeight,
                chunk.chunkId,
                chunk.cells,
                4, // chunkSize
              );
            }
          }

          this.onStateChange?.(gameState);
          return;
        }

        if (message.type === "debug") {
          gameState.latestDebug = message;
          this.onStateChange?.(gameState);
        }
      };

      ws.onclose = () => {
        gameState.connected = false;
        this.onStateChange?.(gameState);
      };
    },

    sendInput(heading: number, chute: number) {
      if (!this.socket || this.socket.readyState !== WebSocket.OPEN) return;

      const msg: ClientMessage = {
        type: "input",
        seq: this.nextSeq,
        heading,
        chute,
        sentAt: Date.now(),
      };

      this.socket.send(JSON.stringify(msg));
      this.nextSeq += 1;
    },

    disconnect() {
      this.socket?.close();
      this.socket = null;
    },
  };

  return connection;
}

function applyChunkToGrid(
  grid: number[],
  mapWidth: number,
  mapHeight: number,
  chunkId: number,
  cells: number[],
  chunkSize: number,
): void {
  const chunksPerRow = Math.ceil(mapWidth / chunkSize);
  const chunkX = (chunkId % chunksPerRow) * chunkSize;
  const chunkY = Math.floor(chunkId / chunksPerRow) * chunkSize;

  let cellIdx = 0;
  for (let dy = 0; dy < chunkSize; dy += 1) {
    for (let dx = 0; dx < chunkSize; dx += 1) {
      const cx = chunkX + dx;
      const cy = chunkY + dy;
      if (cx >= mapWidth || cy >= mapHeight) {
        continue;
      }
      if (cellIdx < cells.length) {
        grid[cy * mapWidth + cx] = cells[cellIdx];
      }
      cellIdx += 1;
    }
  }
}
