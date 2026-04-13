import { useEffect, useRef } from "react";
import type { MatchSnapshot, PlayerSnapshot, ZoneSnapshot, BonfireSnapshot } from "../../../../../packages/protocol/src/index";

export type GameCanvasProps = {
  mapWidth: number;
  mapHeight: number;
  snowDepth: number[];
  snapshot: MatchSnapshot | null;
  localPlayerId: number;
};

const CELL_SIZE = 24;
const PLAYER_COLORS = [
  "#e63946", "#457b9d", "#2a9d8f", "#e9c46a",
  "#f4a261", "#264653", "#a8dadc", "#ff6b6b",
  "#6c5ce7", "#00b894",
];

export function GameCanvas({
  mapWidth,
  mapHeight,
  snowDepth,
  snapshot,
  localPlayerId,
}: GameCanvasProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const width = mapWidth * CELL_SIZE;
    const height = mapHeight * CELL_SIZE;
    canvas.width = width;
    canvas.height = height;

    // Clear
    ctx.fillStyle = "#1a1a2e";
    ctx.fillRect(0, 0, width, height);

    // Draw snow grid
    drawSnow(ctx, snowDepth, mapWidth, mapHeight);

    if (snapshot) {
      // Draw zones
      if (snapshot.zones) {
        drawZones(ctx, snapshot.zones);
      }

      // Draw bonfires
      if (snapshot.bonfires) {
        drawBonfires(ctx, snapshot.bonfires);
      }

      // Draw players
      if (snapshot.players) {
        drawPlayers(ctx, snapshot.players as PlayerSnapshot[], localPlayerId);
      }

      // Draw round info
      drawHUD(ctx, snapshot, width);
    }
  }, [mapWidth, mapHeight, snowDepth, snapshot, localPlayerId]);

  return (
    <canvas
      ref={canvasRef}
      style={{
        display: "block",
        margin: "8px auto",
        border: "2px solid #333",
        imageRendering: "pixelated",
        maxWidth: "100%",
      }}
    />
  );
}

function drawSnow(
  ctx: CanvasRenderingContext2D,
  snowDepth: number[],
  mapWidth: number,
  mapHeight: number,
) {
  for (let y = 0; y < mapHeight; y += 1) {
    for (let x = 0; x < mapWidth; x += 1) {
      const depth = snowDepth[y * mapWidth + x] ?? 0;
      if (depth === 0) {
        ctx.fillStyle = "#2d3436"; // clear ground
      } else if (depth === 1) {
        ctx.fillStyle = "#b2bec3"; // light snow
      } else if (depth === 2) {
        ctx.fillStyle = "#dfe6e9"; // medium snow
      } else {
        ctx.fillStyle = "#ffffff"; // deep snow
      }
      ctx.fillRect(x * CELL_SIZE, y * CELL_SIZE, CELL_SIZE, CELL_SIZE);
    }
  }
}

function drawZones(ctx: CanvasRenderingContext2D, zones: ZoneSnapshot[]) {
  for (const zone of zones) {
    if (!zone.revealed) continue;

    const x = zone.x * CELL_SIZE;
    const y = zone.y * CELL_SIZE;
    const w = zone.w * CELL_SIZE;
    const h = zone.h * CELL_SIZE;

    if (zone.heated) {
      ctx.fillStyle = "rgba(255, 165, 0, 0.3)";
      ctx.fillRect(x, y, w, h);
      ctx.strokeStyle = "#ff9f43";
      ctx.lineWidth = 3;
    } else {
      ctx.strokeStyle = "#74b9ff";
      ctx.lineWidth = 2;
    }
    ctx.strokeRect(x, y, w, h);

    // Zone progress
    const progress = zone.totalCells > 0
      ? ((zone.totalCells - zone.remainingCells) / zone.totalCells * 100).toFixed(0)
      : "0";
    ctx.fillStyle = "#fff";
    ctx.font = "10px monospace";
    ctx.fillText(`${progress}%`, x + 2, y + 12);
  }
}

function drawBonfires(ctx: CanvasRenderingContext2D, bonfires: BonfireSnapshot[]) {
  for (const bonfire of bonfires) {
    const cx = bonfire.x * CELL_SIZE;
    const cy = bonfire.y * CELL_SIZE;
    const r = bonfire.radius * CELL_SIZE;

    // Glow
    ctx.beginPath();
    ctx.arc(cx, cy, r, 0, Math.PI * 2);
    ctx.fillStyle = bonfire.overload > 0
      ? "rgba(255, 0, 0, 0.2)"
      : "rgba(255, 165, 0, 0.15)";
    ctx.fill();

    // Fire icon
    ctx.fillStyle = bonfire.overload > 0 ? "#e74c3c" : "#f39c12";
    ctx.beginPath();
    ctx.arc(cx, cy, CELL_SIZE * 0.6, 0, Math.PI * 2);
    ctx.fill();

    ctx.fillStyle = "#fff";
    ctx.font = "bold 12px monospace";
    ctx.textAlign = "center";
    ctx.fillText("🔥", cx, cy + 4);
    ctx.textAlign = "start";

    if (bonfire.pendingSnow > 0) {
      ctx.fillStyle = "#ffeaa7";
      ctx.font = "9px monospace";
      ctx.fillText(`${bonfire.pendingSnow}`, cx + CELL_SIZE, cy - 4);
    }
  }
}

function drawPlayers(
  ctx: CanvasRenderingContext2D,
  players: PlayerSnapshot[],
  localPlayerId: number,
) {
  for (const player of players) {
    const px = player.x * CELL_SIZE;
    const py = player.y * CELL_SIZE;
    const color = PLAYER_COLORS[(player.playerId - 1) % PLAYER_COLORS.length];
    const isLocal = player.playerId === localPlayerId;
    const size = CELL_SIZE * (0.4 + player.tier * 0.1);

    // Shield indicator
    if (player.shieldTicks > 0) {
      ctx.beginPath();
      ctx.arc(px, py, size + 4, 0, Math.PI * 2);
      ctx.strokeStyle = "rgba(0, 255, 255, 0.5)";
      ctx.lineWidth = 2;
      ctx.stroke();
    }

    // Stall indicator
    if (player.stallTicks > 0) {
      ctx.fillStyle = "rgba(255, 0, 0, 0.3)";
      ctx.beginPath();
      ctx.arc(px, py, size + 6, 0, Math.PI * 2);
      ctx.fill();
    }

    // Player body
    ctx.fillStyle = color;
    ctx.beginPath();
    ctx.arc(px, py, size, 0, Math.PI * 2);
    ctx.fill();

    // Local player ring
    if (isLocal) {
      ctx.strokeStyle = "#fff";
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.arc(px, py, size + 2, 0, Math.PI * 2);
      ctx.stroke();
    }

    // Heading indicator
    const hx = px + Math.cos(player.heading) * (size + 6);
    const hy = py + Math.sin(player.heading) * (size + 6);
    ctx.strokeStyle = color;
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(px, py);
    ctx.lineTo(hx, hy);
    ctx.stroke();

    // Chute direction indicator
    const CHUTE_ANGLES = [-Math.PI / 2, -Math.PI / 4, 0, Math.PI / 4, Math.PI / 2];
    const chuteAngle = player.heading + (CHUTE_ANGLES[player.chute] ?? 0);
    const cx = px + Math.cos(chuteAngle) * (size + 10);
    const cy = py + Math.sin(chuteAngle) * (size + 10);
    ctx.strokeStyle = "rgba(255, 255, 255, 0.5)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(px, py);
    ctx.lineTo(cx, cy);
    ctx.stroke();

    // Jam meter
    if (player.jam > 0) {
      const barWidth = 20;
      ctx.fillStyle = "rgba(0, 0, 0, 0.5)";
      ctx.fillRect(px - barWidth / 2, py - size - 10, barWidth, 4);
      ctx.fillStyle = player.jam > 70 ? "#e74c3c" : "#f39c12";
      ctx.fillRect(px - barWidth / 2, py - size - 10, barWidth * (player.jam / 100), 4);
    }

    // Tier label
    ctx.fillStyle = "#fff";
    ctx.font = "bold 9px monospace";
    ctx.textAlign = "center";
    ctx.fillText(`T${player.tier}`, px, py + size + 12);
    ctx.textAlign = "start";
  }
}

function drawHUD(
  ctx: CanvasRenderingContext2D,
  snapshot: MatchSnapshot,
  canvasWidth: number,
) {
  // Round phase indicator
  ctx.fillStyle = "rgba(0, 0, 0, 0.6)";
  ctx.fillRect(0, 0, canvasWidth, 20);
  ctx.fillStyle = "#fff";
  ctx.font = "12px monospace";

  if (snapshot.roundPhase === "countdown") {
    const seconds = ((snapshot.countdownTicks ?? 0) / 20).toFixed(1);
    ctx.fillStyle = "#e74c3c";
    ctx.fillText(`ROUND ENDING: ${seconds}s`, 8, 14);
  } else {
    ctx.fillText(`Tick: ${snapshot.tick}  Snow: ${snapshot.remainingSnowCells ?? "?"}`, 8, 14);
  }

  // Scores
  if (snapshot.scores) {
    let x = canvasWidth - 8;
    ctx.textAlign = "right";
    for (const score of snapshot.scores) {
      ctx.fillStyle = PLAYER_COLORS[(score.playerId - 1) % PLAYER_COLORS.length];
      ctx.fillText(`P${score.playerId}: ${score.score}`, x, 14);
      x -= 80;
    }
    ctx.textAlign = "start";
  }
}
