import { useCallback, useEffect, useRef, useState } from "react";
import { useDesktopInput } from "../game/input/use-desktop-input";
import { createMatchConnection, type GameState } from "../game/net/match-connection";
import { GameCanvas } from "../game/scene/GameCanvas";
import { Minimap } from "../game/ui/Minimap";
import { DebugHud } from "../ui/DebugHud";

type ConnectionPhase = "idle" | "joining" | "connected" | "error";

export function App() {
  const rootRef = useRef<HTMLElement | null>(null);
  const { input: desktopInput, inputRef: desktopInputRef } = useDesktopInput();
  const connectionRef = useRef(createMatchConnection());
  const inputTickRef = useRef<ReturnType<typeof setInterval> | null>(null);

  const [phase, setPhase] = useState<ConnectionPhase>("idle");
  const [gameState, setGameState] = useState<GameState | null>(null);
  const [error, setError] = useState<string | null>(null);

  // Join the game
  const join = useCallback(async () => {
    setPhase("joining");
    try {
      const resp = await fetch("/api/join");
      const data = (await resp.json()) as { roomId: string; wsUrl: string };

      const conn = connectionRef.current;
      conn.onStateChange = (state) => {
        setGameState({ ...state });
        if (state.connected && state.playerId > 0) {
          setPhase("connected");
        }
      };

      // Build WebSocket URL
      const proto = window.location.protocol === "https:" ? "wss:" : "ws:";
      const wsUrl = `${proto}//${window.location.host}${data.wsUrl}`;
      conn.connect(wsUrl);
    } catch (err) {
      setError(String(err));
      setPhase("error");
    }
  }, []);

  // Auto-join on mount
  useEffect(() => {
    if (phase === "idle") {
      void join();
    }
  }, [phase, join]);

  // Send input at fixed rate (20 Hz — every 50ms matching server tick).
  // Read from inputRef so the interval isn't destroyed on every key event.
  useEffect(() => {
    if (phase !== "connected") return;

    const conn = connectionRef.current;
    inputTickRef.current = setInterval(() => {
      conn.sendInput(desktopInputRef.current.heading, desktopInputRef.current.chute);
    }, 50);

    return () => {
      if (inputTickRef.current) {
        clearInterval(inputTickRef.current);
      }
    };
  }, [phase, desktopInputRef]);

  // Focus for keyboard input
  useEffect(() => {
    rootRef.current?.focus();
  }, []);

  const snapshot = gameState?.latestSnapshot ?? null;
  const debug = gameState?.latestDebug;
  const zones = snapshot?.zones ?? [];

  return (
    <main
      ref={rootRef}
      tabIndex={-1}
      style={{
        fontFamily: "monospace",
        background: "#0a0a1a",
        color: "#fff",
        minHeight: "100vh",
        padding: "8px",
      }}
    >
      {phase === "idle" || phase === "joining" ? (
        <div style={{ textAlign: "center", padding: "40px" }}>
          <h1>Snowblower Game</h1>
          <p>Jump in now. New round soon.</p>
          <p style={{ color: "#aaa" }}>Connecting...</p>
        </div>
      ) : phase === "error" ? (
        <div style={{ textAlign: "center", padding: "40px" }}>
          <h1>Snowblower Game</h1>
          <p style={{ color: "#e74c3c" }}>Connection failed: {error}</p>
          <button onClick={() => { setPhase("idle"); setError(null); }}>
            Retry
          </button>
        </div>
      ) : (
        <>
          <div style={{ display: "flex", gap: "8px", alignItems: "start" }}>
            <div style={{ flex: 1 }}>
              <GameCanvas
                mapWidth={gameState?.mapWidth ?? 0}
                mapHeight={gameState?.mapHeight ?? 0}
                snowDepth={gameState?.snowDepth ?? []}
                snapshot={snapshot}
                localPlayerId={gameState?.playerId ?? 0}
              />
            </div>
            <div style={{ width: "160px" }}>
              <DebugHud
                fps={debug?.fps ?? 0}
                pingMs={0}
                tickMs={debug?.tickMs ?? 0}
                botCount={debug?.botCount ?? 0}
                playerCount={debug?.playerCount ?? 0}
                latestSnapshotSize={debug?.snapshotBytes ?? 0}
                dirtyChunkCount={debug?.dirtyChunkCount ?? 0}
              />
              <Minimap
                zones={zones.map((z) => ({
                  id: z.id,
                  revealed: z.revealed,
                  heated: z.heated,
                }))}
              />
              <div style={{ marginTop: "8px", fontSize: "10px", color: "#888" }}>
                <div>Arrow keys / A/D: turn</div>
                <div>Q/E: rotate chute</div>
                <div data-testid="debug-heading">Heading: {desktopInput.heading}</div>
                <div data-testid="debug-chute">Chute: {desktopInput.chute}</div>
              </div>
            </div>
          </div>
          <div data-testid="mobile-heading-stick" style={{ display: "none" }} />
          <div data-testid="mobile-chute-stick" style={{ display: "none" }} />
        </>
      )}
    </main>
  );
}
