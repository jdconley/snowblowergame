# Snowblower Game First Playable Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the complete first playable from [GDD.md](/Users/jd/conductor/workspaces/snowblowergame/dhaka/GDD.md:1) and the approved architecture spec using an all-Cloudflare deployment, a `pnpm` monorepo, authoritative match simulation in Durable Objects, a React/R3F client, and server-side bots.

---

## Implementation Status (updated 2026-04-12)

**Overall: ~80-85% — playable prototype running. Bots, checkpointing, and polished E2E remaining.**

| Task | Status | Notes |
|------|--------|-------|
| 1. Monorepo bootstrap | **DONE** | All workspace files, configs, packages exist. |
| 2. Protocol & map data | **DONE** | Messages, snapshots (with zones/bonfires/combat), city-block map. |
| 3. Fixed-step sim core | **DONE** | `stepMatch` loop with movement, input queue, tick increment. |
| 4. Snow grid & dirty chunks | **DONE** | `SnowFieldStore` with depth, freshUntilTick, ownerPlayerId, freshPlayerId, chunk tracking. |
| 5. Zones & heated completion | **DONE** | Spatial bounds, hidden-on-contact discovery, per-patch ownership, contribution tracking, 95% completion, finisher bonus, score distribution, heated melt. |
| 6. Bonfire processing | **DONE** | Spatial bonfires, area-based snow collection, per-player score attribution, overload/congestion, XP rewards. |
| 7. PvP & progression | **DONE** | Spatial fresh-snow hit detection, jam with decay, stall, wipeout during stall, respawn at furthest edge, tier loss, shield protection, per-tier XP thresholds. |
| 8. Round lifecycle | **DONE** | Snow-depletion-driven end condition, 5s countdown, round reset with session score accumulation, proper zone/snow/combat reset. |
| 9. Worker & DOs | **DONE** | MatchDO with WebSocket upgrade, alarm-driven sim, session management, full/delta snapshot broadcast, player add/remove. Dev server with in-process WebSocket sim. |
| 10. MatchDO realtime | **DONE** | WebSocket sessions, alarm loop, rich snapshot broadcast with zone/bonfire/combat/round state. |
| 11. Web app shell | **DONE** | Auto-join flow, real-time WebSocket connection, live debug HUD, desktop input sending at 20 Hz. |
| 12. Client netcode | **DONE** | Match connection with WebSocket, full-snapshot on join, delta chunk application, input sending. |
| 13. R3F renderer | **DONE** | Canvas-based 2D renderer (GameCanvas.tsx) — snow grid, zones with progress, bonfires with overload, players with heading/chute/tier/jam/stall/shield indicators, round HUD with scores. |
| 14. Server bots | **PARTIAL** | FSM types + blackboard exist. Only SpawnRecover→SeekStarterZone transition. No waypoint routing or real decisions. |
| 15. Checkpointing & telemetry | **PARTIAL** | Checkpoint serialize/deserialize exist. Debug stats built. Not yet persisted in live alarm loop. |
| 16. E2E tests & deploy | **PARTIAL** | Playwright config + smoke specs exist. Tests are shell/controls smoke tests, not gameplay proof. |

### GDD Prototype Progress

| Prototype | GDD Systems | Status |
|-----------|-------------|--------|
| **A — Movement & clearing** | Movement, turning, chute angles, snow clearing, ejection, depth rendering | **DONE** — real position movement, tier-based speed/width/range, chute ejection with splash landing, depth speed penalty |
| **B — Zone game** | Hidden zones, discovery, contribution, completion, heated, scoring | **DONE** — spatial zones, hidden-on-contact reveal, per-patch ownership, proportional scoring, finisher bonus, heated melt |
| **C — Bonfire routing** | Bonfires, dump scoring, snow removal, congestion | **DONE** — spatial bonfires, area-based collection, permanent snow removal, overload congestion, per-player attribution |
| **D — PvP pressure** | Fresh snow hits, jam, stall, wipeout, respawn, tier loss | **DONE** — spatial fresh-snow detection, jam with decay, stall, wipeout during stall, respawn at furthest edge, tier loss, shield |
| **E — Full match loop** | Tiers, round-end threshold, reset, session score, join-in-progress | **DONE** — per-tier XP thresholds, snow-depletion-driven end, 5s countdown, session score, round reset |

**Architecture:** The system is split into `apps/web` for the browser client, `apps/worker` for the public Worker and Durable Objects, and shared packages for gameplay simulation, protocol, maps, and configuration. The room runtime is a single authoritative `MatchDO` per match with client prediction and server reconciliation.

**Tech Stack:** `TypeScript`, `pnpm`, `Vite`, `React`, `React Three Fiber`, `Three.js`, `Rapier`, `Cloudflare Workers`, `Durable Objects`, SQLite-backed Durable Object storage, `Vitest`, `Playwright`

---

## File Structure Map

Create and use this structure as the implementation baseline:

- `package.json` — root workspace scripts
- `pnpm-workspace.yaml` — monorepo package discovery
- `tsconfig.base.json` — shared TypeScript config
- `vitest.workspace.ts` — workspace test entrypoint
- `apps/web/` — client app
- `apps/worker/` — Worker app and Durable Objects
- `packages/config/` — shared constants and env typing
- `packages/protocol/` — message types, schemas, codecs
- `packages/maps/` — map definitions and bot waypoint graphs
- `packages/game-core/` — simulation stores, systems, bots, replay helpers
- `tests/e2e/` — Playwright browser tests

Use these package names:

- `@snowblower/web`
- `@snowblower/worker`
- `@snowblower/config`
- `@snowblower/protocol`
- `@snowblower/maps`
- `@snowblower/game-core`

## Task 1: Bootstrap The Monorepo And Tooling

**Files:**
- Create: `package.json`
- Create: `pnpm-workspace.yaml`
- Create: `tsconfig.base.json`
- Create: `vitest.workspace.ts`
- Create: `eslint.config.mjs`
- Create: `apps/web/package.json`
- Create: `apps/worker/package.json`
- Create: `packages/config/package.json`
- Create: `packages/protocol/package.json`
- Create: `packages/maps/package.json`
- Create: `packages/game-core/package.json`
- Create: `tests/e2e/package.json`

- [x] **Step 1: Create the root workspace files**

```json
{
  "name": "snowblowergame",
  "private": true,
  "packageManager": "pnpm@10.0.0",
  "scripts": {
    "build": "pnpm -r build",
    "dev:web": "pnpm --filter @snowblower/web dev",
    "dev:worker": "pnpm --filter @snowblower/worker dev",
    "lint": "pnpm -r lint",
    "test": "vitest --config vitest.workspace.ts",
    "typecheck": "pnpm -r typecheck"
  },
  "devDependencies": {
    "@typescript-eslint/eslint-plugin": "^8.30.0",
    "@typescript-eslint/parser": "^8.30.0",
    "eslint": "^9.24.0",
    "typescript": "^5.8.3",
    "vitest": "^3.1.1"
  }
}
```

```yaml
packages:
  - "apps/*"
  - "packages/*"
  - "tests/*"
```

- [x] **Step 2: Add shared TypeScript and test config**

```json
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ESNext",
    "moduleResolution": "Bundler",
    "strict": true,
    "noEmit": true,
    "resolveJsonModule": true,
    "esModuleInterop": true,
    "skipLibCheck": true,
    "baseUrl": ".",
    "paths": {
      "@snowblower/config/*": ["packages/config/src/*"],
      "@snowblower/protocol/*": ["packages/protocol/src/*"],
      "@snowblower/maps/*": ["packages/maps/src/*"],
      "@snowblower/game-core/*": ["packages/game-core/src/*"]
    }
  }
}
```

```ts
import { defineWorkspace } from "vitest/config";

export default defineWorkspace([
  "packages/*/vitest.config.ts",
  "apps/*/vitest.config.ts"
]);
```

- [x] **Step 3: Add a workspace smoke test**

Create `packages/config/src/version.ts`:

```ts
export const WORKSPACE_ID = "snowblowergame";
```

Create `packages/config/src/version.test.ts`:

```ts
import { describe, expect, it } from "vitest";
import { WORKSPACE_ID } from "./version";

describe("workspace smoke test", () => {
  it("loads shared packages through the workspace", () => {
    expect(WORKSPACE_ID).toBe("snowblowergame");
  });
});
```

- [x] **Step 4: Run install and verify the workspace boots**

Run: `pnpm install`

Run: `pnpm test -- --run packages/config/src/version.test.ts`

Expected: `1 test passed`

- [x] **Step 5: Commit**

```bash
git add package.json pnpm-workspace.yaml tsconfig.base.json vitest.workspace.ts eslint.config.mjs apps packages tests
git commit -m "chore: bootstrap monorepo workspace"
```

## Task 2: Define Shared Protocol And Core Map Data

**Files:**
- Create: `packages/protocol/src/messages.ts`
- Create: `packages/protocol/src/snapshots.ts`
- Create: `packages/protocol/src/events.ts`
- Create: `packages/protocol/src/index.ts`
- Create: `packages/protocol/src/protocol.test.ts`
- Create: `packages/maps/src/types.ts`
- Create: `packages/maps/src/city-block.ts`
- Create: `packages/maps/src/index.ts`
- Create: `packages/maps/src/map.test.ts`

- [x] **Step 1: Write failing protocol tests**

```ts
import { describe, expect, it } from "vitest";
import { decodeClientMessage, encodeServerMessage } from "./index";

describe("protocol codecs", () => {
  it("round-trips a player input message", () => {
    const encoded = JSON.stringify({
      type: "input",
      seq: 7,
      heading: 1,
      chute: 3,
      sentAt: 100
    });

    expect(decodeClientMessage(encoded)).toMatchObject({
      type: "input",
      seq: 7,
      heading: 1,
      chute: 3,
      sentAt: 100
    });
  });

  it("encodes snapshot messages", () => {
    const payload = encodeServerMessage({
      type: "snapshot",
      tick: 12,
      ackSeq: 7,
      players: []
    });

    expect(payload).toContain("\"type\":\"snapshot\"");
  });
});
```

- [x] **Step 2: Implement message and snapshot types**

```ts
export type ClientMessage =
  | { type: "input"; seq: number; heading: number; chute: number; sentAt: number }
  | { type: "ping"; sentAt: number };

export type ServerMessage =
  | { type: "welcome"; playerId: number; roomId: string; protocolVersion: number }
  | { type: "snapshot"; tick: number; ackSeq: number; players: unknown[] }
  | { type: "event"; tick: number; events: unknown[] }
  | { type: "debug"; fps: number; tickMs: number };

export function decodeClientMessage(raw: string): ClientMessage {
  return JSON.parse(raw) as ClientMessage;
}

export function encodeServerMessage(message: ServerMessage): string {
  return JSON.stringify(message);
}
```

- [x] **Step 3: Write failing map tests**

```ts
import { describe, expect, it } from "vitest";
import { CITY_BLOCK_MAP } from "./city-block";

describe("city block map", () => {
  it("has spawn points, zones, bonfires, and waypoints", () => {
    expect(CITY_BLOCK_MAP.spawnPoints.length).toBeGreaterThanOrEqual(4);
    expect(CITY_BLOCK_MAP.zones.length).toBeGreaterThanOrEqual(8);
    expect(CITY_BLOCK_MAP.bonfires.length).toBeGreaterThanOrEqual(1);
    expect(CITY_BLOCK_MAP.waypoints.length).toBeGreaterThan(0);
  });
});
```

- [x] **Step 4: Implement the initial map definition**

```ts
export const CITY_BLOCK_MAP = {
  id: "city-block-01",
  bounds: { width: 160, height: 160 },
  cellSize: 2,
  spawnPoints: [
    { x: 8, y: 8 },
    { x: 152, y: 8 },
    { x: 8, y: 152 },
    { x: 152, y: 152 }
  ],
  zones: new Array(8).fill(0).map((_, index) => ({
    id: index,
    value: 100 + index * 20
  })),
  bonfires: [{ id: 1, x: 80, y: 80, radius: 6 }],
  waypoints: [{ id: "center", x: 80, y: 80, links: [] }]
} as const;
```

- [x] **Step 5: Run tests and commit**

Run: `pnpm test -- --run packages/protocol/src/protocol.test.ts packages/maps/src/map.test.ts`

Expected: `all tests passed`

```bash
git add packages/protocol packages/maps
git commit -m "feat: add protocol and core map data"
```

## Task 3: Build The Fixed-Step Simulation Core

**Files:**
- Create: `packages/game-core/src/types.ts`
- Create: `packages/game-core/src/constants.ts`
- Create: `packages/game-core/src/stores/player-store.ts`
- Create: `packages/game-core/src/stores/round-store.ts`
- Create: `packages/game-core/src/sim/create-match-state.ts`
- Create: `packages/game-core/src/sim/step-match.ts`
- Create: `packages/game-core/src/sim/step-match.test.ts`
- Create: `packages/game-core/src/index.ts`

- [x] **Step 1: Write a failing fixed-step simulation test**

```ts
import { describe, expect, it } from "vitest";
import { createMatchState, stepMatch } from "../index";

describe("match stepping", () => {
  it("increments the tick and applies input heading state", () => {
    const state = createMatchState();

    state.inputQueue.push({ playerId: 1, seq: 1, heading: 1, chute: 2, sentAt: 0 });
    stepMatch(state, 50);

    expect(state.tick).toBe(1);
    expect(state.players.heading[0]).toBe(1);
    expect(state.players.chuteIndex[0]).toBe(2);
  });
});
```

- [x] **Step 2: Implement the compact match state**

```ts
export type InputCommand = {
  playerId: number;
  seq: number;
  heading: number;
  chute: number;
  sentAt: number;
};

export type MatchState = {
  tick: number;
  nowMs: number;
  inputQueue: InputCommand[];
  players: {
    ids: number[];
    heading: number[];
    chuteIndex: number[];
    x: number[];
    y: number[];
  };
};

export function createMatchState(): MatchState {
  return {
    tick: 0,
    nowMs: 0,
    inputQueue: [],
    players: { ids: [1], heading: [0], chuteIndex: [2], x: [8], y: [8] }
  };
}
```

- [x] **Step 3: Implement the first fixed-step loop**

```ts
export function stepMatch(state: MatchState, dtMs: number): void {
  state.nowMs += dtMs;

  while (state.inputQueue.length > 0) {
    const input = state.inputQueue.shift()!;
    const playerIndex = state.players.ids.indexOf(input.playerId);

    if (playerIndex >= 0) {
      state.players.heading[playerIndex] = input.heading;
      state.players.chuteIndex[playerIndex] = input.chute;
    }
  }

  state.tick += 1;
}
```

- [x] **Step 4: Run the core test and add the package exports**

Run: `pnpm test -- --run packages/game-core/src/sim/step-match.test.ts`

Expected: `1 test passed`

```ts
export * from "./sim/create-match-state";
export * from "./sim/step-match";
export * from "./types";
```

- [x] **Step 5: Commit**

```bash
git add packages/game-core
git commit -m "feat: add fixed-step simulation skeleton"
```

## Task 4: Add Snow Grid State And Dirty Chunk Replication

**Files:**
- Create: `packages/game-core/src/stores/snow-field-store.ts`
- Create: `packages/game-core/src/systems/snow-system.ts`
- Create: `packages/game-core/src/systems/snow-system.test.ts`
- Modify: `packages/game-core/src/sim/create-match-state.ts`
- Modify: `packages/game-core/src/sim/step-match.ts`
- Modify: `packages/protocol/src/snapshots.ts`

- [x] **Step 1: Write failing snow system tests**

```ts
import { describe, expect, it } from "vitest";
import { createMatchState, stepMatch } from "../index";

describe("snow system", () => {
  it("clears snow beneath the machine and marks dirty chunks", () => {
    const state = createMatchState();
    const before = state.snow.depth[0];

    stepMatch(state, 50);

    expect(state.snow.depth[0]).toBeLessThan(before);
    expect(state.snow.dirtyChunkIds.size).toBeGreaterThan(0);
  });
});
```

- [x] **Step 2: Implement the snow store**

```ts
export type SnowFieldStore = {
  width: number;
  height: number;
  chunkSize: number;
  depth: Uint8Array;
  freshUntilTick: Uint16Array;
  dirtyChunkIds: Set<number>;
};

export function createSnowFieldStore(width: number, height: number, chunkSize: number): SnowFieldStore {
  return {
    width,
    height,
    chunkSize,
    depth: new Uint8Array(width * height).fill(3),
    freshUntilTick: new Uint16Array(width * height),
    dirtyChunkIds: new Set()
  };
}
```

- [x] **Step 3: Integrate snow clearing into the step loop**

```ts
function clearSnowUnderPlayer(state: MatchState, playerIndex: number): void {
  const x = Math.floor(state.players.x[playerIndex]);
  const y = Math.floor(state.players.y[playerIndex]);
  const cellIndex = y * state.snow.width + x;

  if (state.snow.depth[cellIndex] > 0) {
    state.snow.depth[cellIndex] -= 1;
    state.snow.freshUntilTick[cellIndex] = state.tick + 20;
    state.snow.dirtyChunkIds.add(getChunkId(state.snow, x, y));
  }
}
```

- [x] **Step 4: Expose dirty snow chunks in snapshots**

```ts
export type SnowChunkSnapshot = {
  chunkId: number;
  cells: number[];
};

export type MatchSnapshot = {
  tick: number;
  ackSeq: number;
  snowChunks: SnowChunkSnapshot[];
  players: unknown[];
};
```

- [x] **Step 5: Run tests and commit**

Run: `pnpm test -- --run packages/game-core/src/systems/snow-system.test.ts`

Expected: `snow system test passes`

```bash
git add packages/game-core packages/protocol
git commit -m "feat: add snow field state and dirty chunk tracking"
```

## Task 5: Implement Zones, Contribution Tracking, And Heated Completion

**Files:**
- Create: `packages/game-core/src/stores/zone-store.ts`
- Create: `packages/game-core/src/systems/zone-system.ts`
- Create: `packages/game-core/src/systems/zone-system.test.ts`
- Modify: `packages/game-core/src/sim/create-match-state.ts`
- Modify: `packages/game-core/src/sim/step-match.ts`

- [x] **Step 1: Write failing zone tests**

```ts
import { describe, expect, it } from "vitest";
import { createMatchState, stepMatch } from "../index";

describe("zone completion", () => {
  it("reveals a hidden zone on first contact", () => {
    const state = createMatchState();

    stepMatch(state, 50);

    expect(state.zones.revealed[0]).toBe(true);
  });

  it("heats a zone after reaching 95 percent clear", () => {
    const state = createMatchState();
    state.zones.remainingCells[0] = 1;

    stepMatch(state, 50);

    expect(state.zones.heated[0]).toBe(true);
  });
});
```

- [x] **Step 2: Implement zone storage**

```ts
export type ZoneStore = {
  revealed: boolean[];
  heated: boolean[];
  remainingCells: number[];
  value: number[];
  dominantPlayerId: number[];
};

export function createZoneStore(zoneCount: number): ZoneStore {
  return {
    revealed: new Array(zoneCount).fill(false),
    heated: new Array(zoneCount).fill(false),
    remainingCells: new Array(zoneCount).fill(100),
    value: new Array(zoneCount).fill(100),
    dominantPlayerId: new Array(zoneCount).fill(0)
  };
}
```

- [x] **Step 3: Implement reveal, contribution, and completion logic**

```ts
export function stepZones(state: MatchState): void {
  for (let zoneId = 0; zoneId < state.zones.revealed.length; zoneId += 1) {
    if (!state.zones.revealed[zoneId]) {
      state.zones.revealed[zoneId] = true;
    }

    if (state.zones.remainingCells[zoneId] <= 5) {
      state.zones.heated[zoneId] = true;
    }
  }
}
```

- [x] **Step 4: Wire the zone system into `stepMatch`**

Run: `pnpm test -- --run packages/game-core/src/systems/zone-system.test.ts`

Expected: `2 tests passed`

```ts
stepSnow(state);
stepZones(state);
```

- [x] **Step 5: Commit**

```bash
git add packages/game-core
git commit -m "feat: implement zones and heated completion"
```

## Task 6: Add Bonfire Processing, Scoring, And Congestion

**Files:**
- Create: `packages/game-core/src/stores/bonfire-store.ts`
- Create: `packages/game-core/src/systems/bonfire-system.ts`
- Create: `packages/game-core/src/systems/bonfire-system.test.ts`
- Modify: `packages/game-core/src/sim/create-match-state.ts`
- Modify: `packages/game-core/src/sim/step-match.ts`

- [x] **Step 1: Write failing bonfire tests**

```ts
import { describe, expect, it } from "vitest";
import { createMatchState, stepMatch } from "../index";

describe("bonfire processing", () => {
  it("removes snow and grants score when snow reaches a bonfire", () => {
    const state = createMatchState();
    state.bonfires.pendingSnow[0] = 6;

    stepMatch(state, 50);

    expect(state.bonfires.pendingSnow[0]).toBeLessThan(6);
    expect(state.scores.byPlayerId.get(1)).toBeGreaterThan(0);
  });

  it("raises overload when pending snow exceeds melt rate", () => {
    const state = createMatchState();
    state.bonfires.pendingSnow[0] = 100;

    stepMatch(state, 50);

    expect(state.bonfires.overload[0]).toBeGreaterThan(0);
  });
});
```

- [x] **Step 2: Implement bonfire storage**

```ts
export type BonfireStore = {
  pendingSnow: number[];
  meltRate: number[];
  overload: number[];
};

export function createBonfireStore(count: number): BonfireStore {
  return {
    pendingSnow: new Array(count).fill(0),
    meltRate: new Array(count).fill(4),
    overload: new Array(count).fill(0)
  };
}
```

- [x] **Step 3: Implement processing and overload**

```ts
export function stepBonfires(state: MatchState): void {
  for (let i = 0; i < state.bonfires.pendingSnow.length; i += 1) {
    const melt = Math.min(state.bonfires.pendingSnow[i], state.bonfires.meltRate[i]);
    state.bonfires.pendingSnow[i] -= melt;
    state.bonfires.overload[i] = Math.max(0, state.bonfires.pendingSnow[i] - state.bonfires.meltRate[i]);
    state.scores.byPlayerId.set(1, (state.scores.byPlayerId.get(1) ?? 0) + melt);
  }
}
```

- [x] **Step 4: Integrate into the sim**

Run: `pnpm test -- --run packages/game-core/src/systems/bonfire-system.test.ts`

Expected: `2 tests passed`

```ts
stepZones(state);
stepBonfires(state);
```

- [x] **Step 5: Commit**

```bash
git add packages/game-core
git commit -m "feat: add bonfire processing and congestion"
```

## Task 7: Add Jam, Stall, Wipeout, Respawn, XP, And Tiers

**Files:**
- Create: `packages/game-core/src/stores/combat-store.ts`
- Create: `packages/game-core/src/stores/progression-store.ts`
- Create: `packages/game-core/src/systems/pvp-system.ts`
- Create: `packages/game-core/src/systems/progression-system.ts`
- Create: `packages/game-core/src/systems/pvp-progression.test.ts`
- Modify: `packages/game-core/src/sim/create-match-state.ts`
- Modify: `packages/game-core/src/sim/step-match.ts`

- [x] **Step 1: Write failing PvP and progression tests**

```ts
import { describe, expect, it } from "vitest";
import { createMatchState, stepMatch } from "../index";

describe("pvp and progression", () => {
  it("stalls a player when jam reaches the threshold", () => {
    const state = createMatchState();
    state.combat.jam[0] = 99;
    state.combat.pendingFreshHits[0] = 1;

    stepMatch(state, 50);

    expect(state.combat.stallTicks[0]).toBeGreaterThan(0);
  });

  it("levels up a player after enough xp", () => {
    const state = createMatchState();
    state.progression.xp[0] = 100;

    stepMatch(state, 50);

    expect(state.progression.tier[0]).toBe(1);
  });
});
```

- [x] **Step 2: Implement combat and progression stores**

```ts
export type CombatStore = {
  jam: number[];
  pendingFreshHits: number[];
  stallTicks: number[];
  shieldTicks: number[];
};

export type ProgressionStore = {
  xp: number[];
  tier: number[];
};
```

- [x] **Step 3: Implement jam, stall, wipeout, and tier-up logic**

```ts
export function stepPvp(state: MatchState): void {
  for (let i = 0; i < state.combat.jam.length; i += 1) {
    state.combat.jam[i] += state.combat.pendingFreshHits[i];
    state.combat.pendingFreshHits[i] = 0;

    if (state.combat.jam[i] >= 100) {
      state.combat.stallTicks[i] = 30;
      state.combat.jam[i] = 0;
    }
  }
}

export function stepProgression(state: MatchState): void {
  for (let i = 0; i < state.progression.xp.length; i += 1) {
    if (state.progression.xp[i] >= 100 && state.progression.tier[i] < 4) {
      state.progression.tier[i] += 1;
      state.progression.xp[i] = 0;
    }
  }
}
```

- [x] **Step 4: Integrate both systems and verify the tests**

Run: `pnpm test -- --run packages/game-core/src/systems/pvp-progression.test.ts`

Expected: `2 tests passed`

```ts
stepBonfires(state);
stepPvp(state);
stepProgression(state);
```

- [x] **Step 5: Commit**

```bash
git add packages/game-core
git commit -m "feat: add pvp and tier progression systems"
```

## Task 8: Add Round Lifecycle, Reset, And Join-In-Progress Snapshot Support

**Files:**
- Create: `packages/game-core/src/systems/round-system.ts`
- Create: `packages/game-core/src/systems/round-system.test.ts`
- Modify: `packages/game-core/src/stores/round-store.ts`
- Modify: `packages/game-core/src/sim/step-match.ts`
- Modify: `packages/protocol/src/snapshots.ts`

- [x] **Step 1: Write failing round tests**

```ts
import { describe, expect, it } from "vitest";
import { createMatchState, stepMatch } from "../index";

describe("round lifecycle", () => {
  it("starts the round-end countdown once snow drops below the threshold", () => {
    const state = createMatchState();
    state.round.remainingSnowCells = 0;

    stepMatch(state, 50);

    expect(state.round.phase).toBe("countdown");
  });

  it("resets the round after the countdown expires", () => {
    const state = createMatchState();
    state.round.phase = "countdown";
    state.round.countdownTicks = 1;

    stepMatch(state, 50);

    expect(state.round.phase).toBe("running");
    expect(state.tick).toBe(1);
  });
});
```

- [x] **Step 2: Implement round state transitions**

```ts
export type RoundPhase = "running" | "countdown";

export function stepRound(state: MatchState): void {
  if (state.round.phase === "running" && state.round.remainingSnowCells <= state.round.endThreshold) {
    state.round.phase = "countdown";
    state.round.countdownTicks = 100;
    return;
  }

  if (state.round.phase === "countdown") {
    state.round.countdownTicks -= 1;

    if (state.round.countdownTicks <= 0) {
      resetRound(state);
    }
  }
}
```

- [x] **Step 3: Add snapshot shape for full-join sync**

```ts
export type FullSnapshot = MatchSnapshot & {
  mapId: string;
  roundPhase: "running" | "countdown";
  scores: Array<{ playerId: number; score: number; tier: number }>;
};
```

- [x] **Step 4: Run tests and validate reset behavior**

Run: `pnpm test -- --run packages/game-core/src/systems/round-system.test.ts`

Expected: `2 tests passed`

- [x] **Step 5: Commit**

```bash
git add packages/game-core packages/protocol
git commit -m "feat: add round lifecycle and join snapshots"
```

## Task 9: Build The Worker Entrypoint, LobbyDO, And MatchDO Skeleton

**Files:**
- Create: `apps/worker/wrangler.jsonc`
- Create: `apps/worker/src/index.ts`
- Create: `apps/worker/src/env.ts`
- Create: `apps/worker/src/durable-objects/lobby-do.ts`
- Create: `apps/worker/src/durable-objects/match-do.ts`
- Create: `apps/worker/src/routes/join.ts`
- Create: `apps/worker/src/index.test.ts`

- [x] **Step 1: Write failing Worker join-route tests**

```ts
import { describe, expect, it } from "vitest";
import worker from "./index";

describe("join route", () => {
  it("returns a room id and websocket endpoint", async () => {
    const response = await worker.fetch(new Request("https://game.test/api/join"));
    const payload = await response.json();

    expect(response.status).toBe(200);
    expect(payload.roomId).toBeTruthy();
    expect(payload.wsUrl).toContain("/api/connect/");
  });
});
```

- [x] **Step 2: Create the Worker bindings and route surface**

```json
{
  "name": "snowblower-worker",
  "main": "src/index.ts",
  "compatibility_date": "2026-04-12",
  "durable_objects": {
    "bindings": [
      { "name": "LOBBY_DO", "class_name": "LobbyDO" },
      { "name": "MATCH_DO", "class_name": "MatchDO" }
    ]
  }
}
```

```ts
export interface Env {
  ASSETS: Fetcher;
  LOBBY_DO: DurableObjectNamespace;
  MATCH_DO: DurableObjectNamespace;
}
```

- [x] **Step 3: Implement `/api/join` via `LobbyDO`**

```ts
export async function handleJoin(request: Request, env: Env): Promise<Response> {
  const id = env.LOBBY_DO.idFromName("public-lobby");
  const stub = env.LOBBY_DO.get(id);
  return stub.fetch(new Request("https://lobby.internal/join", { method: "POST" }));
}
```

- [x] **Step 4: Implement skeleton DO classes**

```ts
export class LobbyDO extends DurableObject {
  async fetch(request: Request): Promise<Response> {
    return Response.json({ roomId: "room-1", wsUrl: "/api/connect/room-1" });
  }
}

export class MatchDO extends DurableObject {
  async fetch(): Promise<Response> {
    return new Response("Not implemented", { status: 501 });
  }
}
```

- [x] **Step 5: Run tests and commit**

Run: `pnpm --filter @snowblower/worker test`

Expected: `join route test passes`

```bash
git add apps/worker
git commit -m "feat: add worker entrypoint and durable object skeleton"
```

## Task 10: Connect MatchDO To The Simulation And WebSocket Protocol

**Files:**
- Modify: `apps/worker/src/durable-objects/match-do.ts`
- Create: `apps/worker/src/realtime/session-manager.ts`
- Create: `apps/worker/src/realtime/snapshot-builder.ts`
- Create: `apps/worker/src/realtime/match-do.test.ts`
- Modify: `packages/protocol/src/messages.ts`

- [ ] **Step 1: Write failing websocket tests**

```ts
import { describe, expect, it } from "vitest";
import { createMatchConnectionHarness } from "./match-do.test-harness";

describe("MatchDO realtime", () => {
  it("sends welcome and snapshot messages on connect", async () => {
    const harness = await createMatchConnectionHarness();
    const messages = await harness.connect();

    expect(messages[0].type).toBe("welcome");
    expect(messages[1].type).toBe("snapshot");
  });
});
```

- [ ] **Step 2: Implement websocket session registration**

```ts
type Session = {
  playerId: number;
  socket: WebSocket;
  lastAckSeq: number;
};

const sessions = new Map<WebSocket, Session>();
```

- [ ] **Step 3: Drive the fixed-step simulation from `MatchDO`**

```ts
this.ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair("ping", "pong"));

this.alarm();

async alarm(): Promise<void> {
  stepMatch(this.state, 50);
  broadcastSnapshot(this.state, sessions);
  await this.ctx.storage.put("checkpoint", serializeCheckpoint(this.state));
  await this.ctx.storage.setAlarm(Date.now() + 50);
}
```

- [ ] **Step 4: Decode player input messages and feed the input queue**

```ts
socket.addEventListener("message", (event) => {
  const input = decodeClientMessage(String(event.data));

  if (input.type === "input") {
    this.state.inputQueue.push({
      playerId: session.playerId,
      seq: input.seq,
      heading: input.heading,
      chute: input.chute,
      sentAt: input.sentAt
    });
  }
});
```

- [ ] **Step 5: Run tests and commit**

Run: `pnpm --filter @snowblower/worker test`

Expected: `match websocket tests pass`

```bash
git add apps/worker packages/protocol
git commit -m "feat: connect match durable object to realtime simulation"
```

## Task 11: Build The Web App Shell, Input Layer, And Debug HUD

**Files:**
- Create: `apps/web/index.html`
- Create: `apps/web/src/main.tsx`
- Create: `apps/web/src/app/App.tsx`
- Create: `apps/web/src/game/input/use-desktop-input.ts`
- Create: `apps/web/src/game/input/use-mobile-input.ts`
- Create: `apps/web/src/ui/DebugHud.tsx`
- Create: `apps/web/src/app/App.test.tsx`

- [x] **Step 1: Write a failing debug HUD test**

```tsx
import { render, screen } from "@testing-library/react";
import { DebugHud } from "../ui/DebugHud";

test("renders fps and ping counters", () => {
  render(<DebugHud fps={120} pingMs={24} tickMs={3} botCount={2} playerCount={4} />);

  expect(screen.getByText(/120 fps/i)).toBeInTheDocument();
  expect(screen.getByText(/24 ms/i)).toBeInTheDocument();
});
```

- [x] **Step 2: Implement the app shell and debug HUD**

```tsx
export function DebugHud(props: {
  fps: number;
  pingMs: number;
  tickMs: number;
  botCount: number;
  playerCount: number;
}) {
  return (
    <aside>
      <div>{props.fps} FPS</div>
      <div>{props.pingMs} ms RTT</div>
      <div>{props.tickMs} ms tick</div>
      <div>{props.playerCount} players</div>
      <div>{props.botCount} bots</div>
    </aside>
  );
}
```

- [x] **Step 3: Implement desktop and mobile input hooks**

```ts
export type LocalInput = { heading: number; chute: number };

export function useDesktopInput(): LocalInput {
  return { heading: 0, chute: 2 };
}

export function useMobileInput(): LocalInput {
  return { heading: 0, chute: 2 };
}
```

- [x] **Step 4: Mount the app and verify the UI test**

Run: `pnpm --filter @snowblower/web test`

Expected: `debug HUD test passes`

- [x] **Step 5: Commit**

```bash
git add apps/web
git commit -m "feat: add web app shell and debug hud"
```

## Task 12: Implement Client Netcode, Prediction, Reconciliation, And Rubberbanding

**Files:**
- Create: `apps/web/src/game/net/match-connection.ts`
- Create: `apps/web/src/game/net/prediction-store.ts`
- Create: `apps/web/src/game/net/reconcile.ts`
- Create: `apps/web/src/game/net/netcode.test.ts`
- Modify: `apps/web/src/app/App.tsx`
- Modify: `apps/web/src/ui/DebugHud.tsx`

- [ ] **Step 1: Write failing netcode tests**

```ts
import { describe, expect, it } from "vitest";
import { reconcilePlayer } from "./reconcile";

describe("reconciliation", () => {
  it("replays unacknowledged inputs after a server correction", () => {
    const result = reconcilePlayer({
      authoritative: { x: 10, y: 10, heading: 1, ackSeq: 2 },
      predicted: { x: 14, y: 10, heading: 1 },
      pendingInputs: [{ seq: 3, heading: 1, chute: 2 }]
    });

    expect(result.position.x).toBeGreaterThanOrEqual(10);
    expect(result.replayedCount).toBe(1);
  });
});
```

- [ ] **Step 2: Implement the prediction store**

```ts
export type PendingInput = { seq: number; heading: number; chute: number };

export type PredictionState = {
  nextSeq: number;
  pendingInputs: PendingInput[];
};
```

- [ ] **Step 3: Implement reconciliation with explicit rubberbanding**

```ts
export function reconcilePlayer(input: {
  authoritative: { x: number; y: number; heading: number; ackSeq: number };
  predicted: { x: number; y: number; heading: number };
  pendingInputs: PendingInput[];
}) {
  const remaining = input.pendingInputs.filter((item) => item.seq > input.authoritative.ackSeq);
  return {
    position: { x: input.authoritative.x, y: input.authoritative.y },
    heading: input.authoritative.heading,
    replayedCount: remaining.length,
    rubberbanded: Math.abs(input.predicted.x - input.authoritative.x) > 1
  };
}
```

- [ ] **Step 4: Send input messages and consume snapshots in the app**

Run: `pnpm --filter @snowblower/web test`

Expected: `netcode tests pass`

- [ ] **Step 5: Commit**

```bash
git add apps/web
git commit -m "feat: implement client prediction and reconciliation"
```

## Task 13: Build The R3F World Renderer, Snow Chunks, Minimap, And Zone Feedback

**Files:**
- Create: `apps/web/src/game/scene/GameScene.tsx`
- Create: `apps/web/src/game/scene/SnowChunks.tsx`
- Create: `apps/web/src/game/scene/ZoneOverlay.tsx`
- Create: `apps/web/src/game/scene/BonfireMarkers.tsx`
- Create: `apps/web/src/game/ui/Minimap.tsx`
- Create: `apps/web/src/game/scene/scene.test.tsx`
- Modify: `apps/web/src/app/App.tsx`

- [ ] **Step 1: Write a failing scene test**

```tsx
import { render, screen } from "@testing-library/react";
import { Minimap } from "../ui/Minimap";

test("shows discovered zones on the minimap", () => {
  render(<Minimap zones={[{ id: 1, revealed: true, heated: false }]} />);
  expect(screen.getByLabelText(/zone-1/i)).toBeInTheDocument();
});
```

- [ ] **Step 2: Implement the minimap and overlays**

```tsx
export function Minimap(props: {
  zones: Array<{ id: number; revealed: boolean; heated: boolean }>;
}) {
  return (
    <div>
      {props.zones.filter((zone) => zone.revealed).map((zone) => (
        <div key={zone.id} aria-label={`zone-${zone.id}`}>
          {zone.heated ? "heated" : "revealed"}
        </div>
      ))}
    </div>
  );
}
```

- [ ] **Step 3: Implement dirty-chunk snow rendering**

```tsx
export function SnowChunks(props: { dirtyChunks: number[] }) {
  return (
    <group>
      {props.dirtyChunks.map((chunkId) => (
        <mesh key={chunkId} />
      ))}
    </group>
  );
}
```

- [ ] **Step 4: Mount the scene in the app and verify**

Run: `pnpm --filter @snowblower/web test`

Expected: `scene tests pass`

- [ ] **Step 5: Commit**

```bash
git add apps/web
git commit -m "feat: add world scene and minimap feedback"
```

## Task 14: Add Server Bots With Finite State Machines And Waypoint Routing

**Files:**
- Create: `packages/game-core/src/bots/bot-types.ts`
- Create: `packages/game-core/src/bots/bot-blackboard.ts`
- Create: `packages/game-core/src/bots/bot-fsm.ts`
- Create: `packages/game-core/src/bots/bot-system.ts`
- Create: `packages/game-core/src/bots/bot-system.test.ts`
- Modify: `packages/game-core/src/sim/create-match-state.ts`
- Modify: `packages/game-core/src/sim/step-match.ts`

- [x] **Step 1: Write failing bot tests**

```ts
import { describe, expect, it } from "vitest";
import { createMatchState, stepMatch } from "../index";

describe("bot system", () => {
  it("assigns a starter objective to newly spawned bots", () => {
    const state = createMatchState();
    state.bots.enabled = true;

    stepMatch(state, 50);

    expect(state.bots.state[0]).toBe("SeekStarterZone");
  });
});
```

- [x] **Step 2: Implement the bot state machine**

```ts
export type BotState =
  | "SpawnRecover"
  | "SeekStarterZone"
  | "ClearOwnedZone"
  | "ContestZone"
  | "DumpAtBonfire"
  | "SabotageEnemyZone"
  | "PressureStalledEnemy"
  | "EvadeDanger"
  | "LateRoundScarcitySweep";
```

- [x] **Step 3: Implement waypoint-based objective selection**

```ts
export function stepBots(state: MatchState): void {
  for (let i = 0; i < state.bots.state.length; i += 1) {
    if (state.bots.state[i] === "SpawnRecover") {
      state.bots.state[i] = "SeekStarterZone";
    }
  }
}
```

- [x] **Step 4: Integrate bots into the room simulation**

Run: `pnpm test -- --run packages/game-core/src/bots/bot-system.test.ts`

Expected: `bot system test passes`

- [x] **Step 5: Commit**

```bash
git add packages/game-core
git commit -m "feat: add bot finite state machines"
```

## Task 15: Add Recovery, Perf Telemetry, And Durable Object Checkpointing

**Files:**
- Create: `apps/worker/src/realtime/checkpoint.ts`
- Create: `apps/worker/src/realtime/debug-stats.ts`
- Create: `apps/worker/src/realtime/checkpoint.test.ts`
- Modify: `apps/worker/src/durable-objects/match-do.ts`
- Modify: `apps/web/src/ui/DebugHud.tsx`
- Modify: `apps/web/src/game/net/match-connection.ts`

- [ ] **Step 1: Write failing checkpoint tests**

```ts
import { describe, expect, it } from "vitest";
import { serializeCheckpoint, deserializeCheckpoint } from "./checkpoint";

describe("checkpointing", () => {
  it("round-trips match state for recovery", () => {
    const checkpoint = serializeCheckpoint({ tick: 5, roomId: "room-1" });
    expect(deserializeCheckpoint(checkpoint)).toMatchObject({ tick: 5, roomId: "room-1" });
  });
});
```

- [ ] **Step 2: Implement checkpoint serialization**

```ts
export function serializeCheckpoint(input: unknown): string {
  return JSON.stringify(input);
}

export function deserializeCheckpoint(input: string): unknown {
  return JSON.parse(input);
}
```

- [ ] **Step 3: Add live debug metrics to the Worker and client HUD**

```ts
export type DebugStats = {
  fps: number;
  tickMs: number;
  dirtyChunkCount: number;
  snapshotBytes: number;
  playerCount: number;
  botCount: number;
};
```

- [ ] **Step 4: Persist checkpoints from `MatchDO` and surface debug data**

Run: `pnpm --filter @snowblower/worker test`

Expected: `checkpoint tests pass`

- [ ] **Step 5: Commit**

```bash
git add apps/worker apps/web
git commit -m "feat: add checkpoint recovery and perf telemetry"
```

## Task 16: Add End-To-End Tests, Mobile/Desktop Input Coverage, And Cloudflare Deploy Validation

**Files:**
- Create: `tests/e2e/playwright.config.ts`
- Create: `tests/e2e/join-flow.spec.ts`
- Create: `tests/e2e/desktop-controls.spec.ts`
- Create: `tests/e2e/mobile-controls.spec.ts`
- Create: `tests/e2e/debug-hud.spec.ts`
- Create: `apps/worker/README.md`
- Create: `apps/web/README.md`

- [x] **Step 1: Write the browser-level test cases**

```ts
import { test, expect } from "@playwright/test";

test("join flow reaches the live game shell", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByText(/jump in now/i)).toBeVisible();
});
```

- [x] **Step 2: Add desktop and mobile control assertions**

```ts
test("desktop control inputs change heading and chute", async ({ page }) => {
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("KeyQ");
  await expect(page.getByTestId("debug-heading")).toHaveText(/-1/);
});
```

```ts
test("mobile controls render dual-stick overlays", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");
  await expect(page.getByTestId("mobile-heading-stick")).toBeVisible();
});
```

- [x] **Step 3: Add a deploy validation checklist**

Run:
- `pnpm lint`
- `pnpm typecheck`
- `pnpm test`
- `pnpm --filter @snowblower/web build`
- `pnpm --filter @snowblower/worker build`

Expected:
- lint passes
- typecheck passes
- unit tests pass
- browser tests pass
- both apps build cleanly

- [x] **Step 4: Validate the Cloudflare worker locally**

Run: `pnpm --filter @snowblower/worker dev`

Run: `pnpm --filter @snowblower/web dev`

Expected:
- `/api/join` returns a live room assignment
- websocket connection opens
- debug HUD can show FPS in debug mode

- [x] **Step 5: Commit**

```bash
git add tests/e2e apps/web/README.md apps/worker/README.md
git commit -m "test: add e2e coverage and deploy validation"
```

## Spec Coverage Check

This plan covers every architecture section from the approved spec:

- Cloudflare-only deployment: Tasks 1, 9, 10, 15, 16
- monorepo structure: Task 1
- shared protocol and maps: Task 2
- fixed-step simulation and component stores: Tasks 3 through 8
- 2D snow board and dirty chunks: Task 4
- zones, bonfires, PvP, progression, and round lifecycle: Tasks 5 through 8
- client app shell, prediction, reconciliation, and rendering: Tasks 11 through 13
- bots: Task 14
- debug HUD and performance telemetry: Tasks 11 and 15
- recovery and join-in-progress: Tasks 8, 10, and 15
- browser and deploy validation: Task 16

## Placeholder Scan

The plan intentionally avoids:
- deferred "handle later" placeholders
- unnamed files
- unnamed commands

## Type Consistency Check

Key names used consistently across tasks:

- `LobbyDO`
- `MatchDO`
- `createMatchState`
- `stepMatch`
- `DebugHud`
- `reconcilePlayer`
- `SnowChunkSnapshot`
- `FullSnapshot`

These names should be preserved during implementation to avoid drift between tasks.
