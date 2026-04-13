export type MapSpawnPoint = {
  x: number;
  y: number;
};

export type MapZone = {
  id: number;
  value: number;
};

export type MapBonfire = {
  id: number;
  x: number;
  y: number;
  radius: number;
};

export type MapWaypoint = {
  id: string;
  x: number;
  y: number;
  links: string[];
};

export type GameMap = {
  id: string;
  bounds: { width: number; height: number };
  cellSize: number;
  spawnPoints: MapSpawnPoint[];
  zones: MapZone[];
  bonfires: MapBonfire[];
  waypoints: MapWaypoint[];
};
