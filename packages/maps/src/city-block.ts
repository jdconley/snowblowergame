import type { GameMap } from "./types";

export const CITY_BLOCK_MAP: GameMap = {
  id: "city-block-01",
  bounds: { width: 160, height: 160 },
  cellSize: 2,
  spawnPoints: [
    { x: 8, y: 8 },
    { x: 152, y: 8 },
    { x: 8, y: 152 },
    { x: 152, y: 152 }
  ],
  zones: Array.from({ length: 8 }, (_, index) => ({
    id: index,
    value: 100 + index * 20
  })),
  bonfires: [{ id: 1, x: 80, y: 80, radius: 6 }],
  waypoints: [{ id: "center", x: 80, y: 80, links: [] }]
};
