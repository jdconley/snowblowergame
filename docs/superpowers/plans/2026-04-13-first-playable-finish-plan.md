# First Playable Finish Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Finish the actual first playable described in `GDD.md` by closing the verified gaps between the GDD, the architecture/spec docs, and the current repo.

**Architecture:** Keep the current monorepo split (`apps/web`, `apps/worker`, `packages/game-core`, `packages/maps`, `packages/protocol`), but stop relying on placeholder runtime data. The remaining work is mostly about replacing scaffolding with map-driven systems, finishing missing gameplay rule fidelity, and turning the current demo shell into the intended browser-first multiplayer prototype.

**Tech Stack:** `TypeScript`, `pnpm`, `React`, `Three.js`/`React Three Fiber`, `Cloudflare Workers`, `Durable Objects`, `Vitest`, `Playwright`

---

## Verified Gap Summary

These are the important mismatches verified in the repo before writing this plan:

- `packages/maps/src/city-block.ts` exists, but runtime match setup does not consume it. Zones, bonfires, and spawns are still generated or hardcoded elsewhere.
- `packages/game-core/src/stores/zone-store.ts` still creates a synthetic grid of tiny `3x3` zones instead of authored map geometry.
- `apps/web/src/game/scene/GameCanvas.tsx` is a 2D canvas board renderer, while the GDD/spec call for a fixed-angle 3D/isometric presentation.
- `apps/web/src/game/net/match-connection.ts` receives snapshots but does not perform real prediction/reconciliation.
- `apps/web/src/app/App.tsx` does not implement real mobile controls; the mobile control nodes are hidden placeholders.
- `packages/game-core/src/bots/bot-system.ts` and `packages/game-core/src/bots/bot-fsm.ts` only advance `SpawnRecover -> SeekStarterZone`; there is no routing or gameplay behavior.
- `apps/worker/src/realtime/checkpoint.ts` only JSON serializes input, and `apps/worker/src/durable-objects/match-do.ts` persists only `{ tick }`; there is no recovery path.
- `apps/worker/src/realtime/debug-stats.ts` builds partial stats, but `MatchDO` does not emit debug messages and the HUD therefore has mostly zero or dummy values.
- `tests/e2e` exists, but root `pnpm test` does not execute Playwright; current browser tests are smoke coverage, not gameplay proof.

## Finish Order

The right order is:

1. map-driven runtime and rule correctness
2. gameplay fidelity gaps that affect fairness/readability
3. client netcode and presentation
4. bots, lobby/runtime recovery, and telemetry
5. real browser verification

Do not start with polish. The current blockers are core runtime fidelity issues.

## Task 1: Replace Placeholder Runtime Data With Map-Driven Match State

**Why this comes first:** The GDD depends on recognizable map spaces, authored zone/bonfire placement, edge spawns, and bot waypoints. Right now the runtime does not actually use the map package.

**Files:**
- Modify: `packages/maps/src/types.ts`
- Modify: `packages/maps/src/city-block.ts`
- Modify: `packages/maps/src/index.ts`
- Modify: `packages/game-core/src/stores/zone-store.ts`
- Modify: `packages/game-core/src/stores/bonfire-store.ts`
- Modify: `packages/game-core/src/sim/create-match-state.ts`
- Modify: `apps/worker/src/durable-objects/match-do.ts`
- Modify: `apps/worker/src/dev.ts`
- Test: `packages/maps/src/map.test.ts`
- Test: `packages/game-core/src/sim/step-match.test.ts`

- [ ] Expand map types so a map can author zone bounds/patches, bonfires, spawn points, and waypoint graph data the sim can consume directly.
- [ ] Rewrite `CITY_BLOCK_MAP` so it contains real runtime data instead of only ids and a single center waypoint.
- [ ] Replace `createZoneStore(zoneCount)` with a constructor that derives zone state from authored map data.
- [ ] Replace `createBonfireStore(count)` defaults with map-driven bonfire setup.
- [ ] Change match creation so both local dev and `MatchDO` build their initial state from `CITY_BLOCK_MAP` rather than synthetic `16x16`/`32x32` defaults.
- [ ] Add tests that prove the authoritative match state matches authored map content for spawn points, zone count/shape, bonfires, and waypoints.

**Verification:**
- Run: `pnpm test -- --run packages/maps/src/map.test.ts packages/game-core/src/sim/step-match.test.ts`
- Expected: map-driven state tests pass and no runtime path hardcodes placeholder geometry.

## Task 2: Fix Gameplay Rule Fidelity That Changes Real Outcomes

**Why this comes second:** Several systems are marked “done” in docs, but still diverge from the GDD in ways that affect sabotage, routing, and PvP fairness.

**Files:**
- Modify: `packages/game-core/src/systems/zone-system.ts`
- Modify: `packages/game-core/src/systems/movement-system.ts`
- Modify: `packages/game-core/src/systems/bonfire-system.ts`
- Modify: `packages/game-core/src/systems/pvp-system.ts`
- Modify: `packages/game-core/src/stores/snow-field-store.ts`
- Modify: `packages/game-core/src/types.ts`
- Test: `packages/game-core/src/systems/zone-system.test.ts`
- Test: `packages/game-core/src/systems/bonfire-system.test.ts`
- Test: `packages/game-core/src/systems/pvp-progression.test.ts`

- [ ] Rework zone ownership tracking so contribution is patch-based and can be reassigned when a cell is re-covered and then re-cleared by another player.
- [ ] Stop double-counting zone contribution from dirty-chunk scans; contribution changes must be tied to cell ownership transitions, not repeated reads of the same owner.
- [ ] Implement own-snow vs enemy-snow movement penalties from the GDD using the existing ownership data.
- [ ] Add actual bonfire congestion effects to movement/routing instead of only storing an `overload` number.
- [ ] Tighten fresh-snow PvP so direct pressure, stall punishment, and wipeout windows align with the GDD rather than only checking nearby fresh cells.
- [ ] Decide whether soft collision is in or out for this first playable. If in scope, implement it now. If explicitly deferred, mark the docs to reflect that.

**Verification:**
- Run: `pnpm test -- --run packages/game-core/src/systems/zone-system.test.ts packages/game-core/src/systems/bonfire-system.test.ts packages/game-core/src/systems/pvp-progression.test.ts`
- Expected: tests cover contribution reassignment, congestion penalties, own/enemy snow slowdown, and wipeout behavior.

## Task 3: Finish Client Netcode And Join-In-Progress UX

**Why this comes third:** The architecture doc promises prediction/reconciliation and clear join-in-progress handling. The current client mostly renders authoritative snapshots directly.

**Files:**
- Modify: `packages/protocol/src/messages.ts`
- Modify: `packages/protocol/src/snapshots.ts`
- Modify: `apps/worker/src/realtime/snapshot-builder.ts`
- Modify: `apps/worker/src/durable-objects/match-do.ts`
- Modify: `apps/web/src/game/net/match-connection.ts`
- Modify: `apps/web/src/game/net/prediction-store.ts`
- Modify: `apps/web/src/game/net/reconcile.ts`
- Modify: `apps/web/src/app/App.tsx`
- Test: `apps/web/src/game/net/netcode.test.ts`
- Test: `apps/worker/src/realtime/match-do.test.ts`

- [ ] Add the missing server message shapes actually needed by the client: debug payloads, round transitions, and any session-score or round-state fields the HUD needs.
- [ ] Emit debug messages from `MatchDO` on the live tick loop instead of importing `buildDebugStats` without using it.
- [ ] Integrate prediction state into `match-connection` so local input is buffered, acknowledged, and reconciled rather than only forwarded.
- [ ] Upgrade `reconcile.ts` from a stub into the actual correction/replay path used by the app.
- [ ] Surface join-in-progress state and countdown state in the UI so the “Jump in now. New round soon.” flow remains true after connection, not only before it.
- [ ] Include session score in snapshots if you want the session loop visible in v1; otherwise explicitly leave it hidden and keep it server-only.

**Verification:**
- Run: `pnpm test -- --run apps/web/src/game/net/netcode.test.ts apps/worker/src/realtime/match-do.test.ts`
- Expected: netcode tests prove ack/replay behavior and worker tests prove debug/snapshot messages are emitted.

## Task 4: Replace The 2D Demo Renderer With The Intended Playable Presentation

**Why this comes fourth:** The current renderer is enough for logic debugging, but it does not satisfy the GDD's presentation, readability, or mobile-control requirements.

**Files:**
- Modify: `apps/web/src/app/App.tsx`
- Modify: `apps/web/src/game/scene/GameScene.tsx`
- Modify: `apps/web/src/game/scene/SnowChunks.tsx`
- Modify: `apps/web/src/game/scene/BonfireMarkers.tsx`
- Modify: `apps/web/src/game/scene/ZoneOverlay.tsx`
- Replace: `apps/web/src/game/scene/GameCanvas.tsx`
- Modify: `apps/web/src/game/input/use-mobile-input.ts`
- Modify: `apps/web/src/game/ui/Minimap.tsx`
- Test: `apps/web/src/game/scene/scene.test.tsx`
- Test: `apps/web/src/app/App.test.tsx`

- [ ] Promote the runtime renderer to the architecture target: fixed-angle 3D/isometric board visualization with authored zone and bonfire placement.
- [ ] Preserve the current debug readability, but add the missing visual distinctions that matter for gameplay: fresh snow, heated lanes, dominant zone owner, jam danger, and bonfire congestion.
- [ ] Implement actual mobile controls instead of hidden placeholders, using the 5-angle chute and stepped heading rules from the GDD.
- [ ] Keep the minimap aligned with authored map data and discovery state, not only zone ids.
- [ ] If a full R3F conversion is too large for one pass, keep the current canvas path as a temporary fallback but treat it as fallback, not “done.”

**Verification:**
- Run: `pnpm test -- --run apps/web/src/game/scene/scene.test.tsx apps/web/src/app/App.test.tsx`
- Manual: run `pnpm dev:web` + `pnpm dev:worker` and verify desktop plus mobile layouts.
- Expected: no hidden placeholder mobile controls and no synthetic zone presentation.

## Task 5: Finish Bots, Lobby Behavior, Recovery, And Telemetry

**Why this comes fifth:** These were already called out as incomplete in the existing plan, and they still are.

**Files:**
- Modify: `packages/game-core/src/bots/bot-types.ts`
- Modify: `packages/game-core/src/bots/bot-blackboard.ts`
- Modify: `packages/game-core/src/bots/bot-fsm.ts`
- Modify: `packages/game-core/src/bots/bot-system.ts`
- Modify: `apps/worker/src/durable-objects/lobby-do.ts`
- Modify: `apps/worker/src/durable-objects/match-do.ts`
- Modify: `apps/worker/src/realtime/checkpoint.ts`
- Modify: `apps/worker/src/realtime/debug-stats.ts`
- Test: `packages/game-core/src/bots/bot-system.test.ts`
- Test: `apps/worker/src/realtime/checkpoint.test.ts`

- [ ] Expand the bot blackboard to include nearby zones, bonfires, jam danger, and waypoint targets.
- [ ] Implement real FSM transitions and waypoint-driven movement goals so bots can clear starter zones, route to bonfires, and contest late-round work.
- [ ] Turn `LobbyDO` into a real room router instead of always returning `room-1`.
- [ ] Add low-pop bot room fill behavior, or explicitly cut that requirement from the docs if it will not ship in this prototype.
- [ ] Serialize enough checkpoint state to recover an active room after restart: round state, player roster, snow field, zones, bonfires, combat, scores, and progression.
- [ ] Add an actual recovery path on `MatchDO` startup that attempts to restore from the latest checkpoint.
- [ ] Expand debug telemetry to include at least tick time, dirty chunk count, player/bot count, snapshot size, and RTT-friendly hooks for the client HUD.

**Verification:**
- Run: `pnpm test -- --run packages/game-core/src/bots/bot-system.test.ts apps/worker/src/realtime/checkpoint.test.ts`
- Expected: bot tests prove multi-state behavior and checkpoint tests prove round-trippable room recovery data.

## Task 6: Add Real Browser Coverage And A Ship Gate

**Why this is last:** Browser tests should validate the finished behavior, not bless scaffolding.

**Files:**
- Modify: `package.json`
- Modify: `tests/e2e/package.json`
- Modify: `tests/e2e/playwright.config.ts`
- Modify: `tests/e2e/join-flow.spec.ts`
- Modify: `tests/e2e/desktop-controls.spec.ts`
- Modify: `tests/e2e/mobile-controls.spec.ts`
- Modify: `tests/e2e/debug-hud.spec.ts`
- Add: gameplay-oriented Playwright specs under `tests/e2e/`

- [ ] Wire root scripts so browser tests run intentionally in CI/local finish checks instead of living outside `pnpm test`.
- [ ] Replace smoke-only browser assertions with gameplay validations: join in progress, movement input, chute changes, zone reveal, bonfire interaction, countdown/reset, and HUD/debug visibility.
- [ ] Add at least one multi-client path that proves snapshots update both players during the same room.
- [ ] Add a finish gate command sequence and do not call the prototype “done” without all of it passing.

**Verification:**
- Run: `pnpm test`
- Run: `pnpm typecheck`
- Run: `pnpm --filter @snowblower/e2e test`
- Expected: unit, type, and browser coverage all pass from a fresh local start.

## Recommended Delivery Milestones

Use these milestones instead of the current “80-85% done” framing:

1. **Milestone A: Map-True Simulation**
   - Tasks 1-2 complete
   - The runtime uses authored content and rule fidelity is good enough to balance

2. **Milestone B: Playable Client**
   - Tasks 3-4 complete
   - Desktop and mobile players can meaningfully read and play the actual game loop

3. **Milestone C: Match Runtime Hardening**
   - Task 5 complete
   - Bots, lobby routing, recovery, and telemetry support real iteration

4. **Milestone D: Ship Gate**
   - Task 6 complete
   - Browser tests validate the core loop and the implementation can be called first-playable

## Stop Calling These Done Until They Change

- Renderer
- Map data integration
- Mobile controls
- Prediction/reconciliation
- Bots
- Checkpoint recovery
- Browser coverage

Those systems all have code in place, but they are still scaffolding or partial implementations rather than finished first-playable features.
