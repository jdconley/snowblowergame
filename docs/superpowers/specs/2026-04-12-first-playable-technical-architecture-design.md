# Snowblower Game First Playable Technical Architecture

## Purpose
This document defines the technical architecture for the full first playable described in [GDD.md](/Users/jd/conductor/workspaces/snowblowergame/dhaka/GDD.md:1).

It is intentionally scoped to the first playable only:
- guest-only instant play
- browser-first desktop and mobile support
- Cloudflare-only deployment
- same gameplay rules on desktop and mobile
- client-predicted movement with server-authoritative resolution
- debug tooling sufficient to measure framerate and live match health

This is the target end-state architecture. Implementation can still be staged, but the system should be designed so early milestones grow into this shape instead of being thrown away.

## Product Constraints
The architecture must preserve these gameplay requirements from the GDD:
- authoritative multiplayer matches with up to 10 public players
- finite shared snow as the core resource
- hidden standard zones, visible bonfires, and edge spawns
- snow-native PvP through fresh snow, jam, stall, and wipeout
- automatic tier progression, round reset, and join-in-progress
- strong board readability at all times

Additional constraints set during design:
- deploy the whole product on Cloudflare
- use Workers instead of Pages for static content
- no accounts in v1
- remember settings only on the client
- include server bots for local testing and low-pop matches
- optimize for high performance rather than minimum implementation simplicity
- target 120 FPS when possible, with 60 FPS as the acceptable floor

## Recommended Architecture
Use a match-centric architecture with one authoritative Durable Object per live match.

This is the recommended shape because the game's hot state is tightly coupled:
- player movement affects snow
- snow affects zones, bonfires, and PvP
- PvP affects progression and respawn
- the whole round depends on shared board state

Splitting those systems across multiple coordinating services would add latency and synchronization risk without solving a real scaling problem at the first playable target.

## Technology Stack
- `TypeScript`
- `pnpm` workspace monorepo
- `React` for app shell and UI
- `React Three Fiber` for scene composition
- `Three.js` under R3F for rendering
- `Rapier` for lightweight gameplay collision queries on the client and server where useful
- `Cloudflare Workers`
- `Cloudflare Durable Objects`
- SQLite-backed Durable Object storage
- `Vite` with the Cloudflare Workers integration
- `Vitest` for unit and integration tests
- `Playwright` for browser-level tests where needed

## Repository Layout
The repository should be organized as a monorepo with clear runtime boundaries:

```text
apps/
  web/              # React client, UI, renderer, input, prediction, debug HUD
  worker/           # Worker entrypoint, lobby routes, websocket upgrades, DO bindings
packages/
  game-core/        # Fixed-step simulation, rules, bots, tuning, shared math
  protocol/         # Wire messages, snapshots, events, codecs, versioning
  maps/             # Authored map data, zone geometry, spawn points, bonfires
  config/           # Shared tsconfig, lint config, env typing, constants
docs/
  superpowers/
    specs/
```

Responsibilities:
- `apps/web` contains no authoritative gameplay rules
- `apps/worker` contains no rendering logic
- `packages/game-core` owns the simulation model and update order
- `packages/protocol` defines the exact client-server contract
- `packages/maps` is data-only and can be used by both client and server

## Cloudflare Topology
### Worker entrypoint
The main Worker is the single public entrypoint. It is responsible for:
- serving the built web client as static assets
- exposing join and debug HTTP endpoints
- upgrading websocket requests
- routing a player into the correct Durable Object

### Lobby Durable Object
`LobbyDO` manages lightweight coordination:
- create or find a joinable match
- track room occupancy and status
- route reconnecting clients
- decide when to spin up bot-backed low-pop rooms

The lobby should not own gameplay state.

### Match Durable Object
`MatchDO` is the core of the runtime. One object owns one live match:
- player connections
- authoritative simulation tick
- snow field
- zones
- bonfires
- PvP
- scoring and progression
- bots
- round lifecycle
- join-in-progress snapshot delivery

This is the authoritative unit of coordination.

### Storage
Use SQLite-backed Durable Object storage for:
- periodic compact room checkpoints
- round summaries
- short-lived reconnect support
- map and protocol version markers for recovery

Do not use D1 for hot gameplay state. Match simulation should not depend on cross-service database calls inside the tick loop.

### Optional R2 usage
`R2` is optional in the first playable. If used, it should be limited to:
- large analytics dumps
- replay/event archives
- exported profiling artifacts

It should not be in the live gameplay path.

## Runtime Model
Each live room is authoritative and isolated.

Core properties:
- maximum room target: `10` human players
- optional bots fill empty seats for testing and low-pop rounds
- guest players receive ephemeral ids issued by the server
- client settings stay in browser storage only

### Session flow
1. Client loads the app from the Worker.
2. Client requests `join`.
3. Worker routes the request through `LobbyDO`.
4. Lobby assigns a `MatchDO`.
5. Client opens a websocket to that match.
6. Match sends welcome payload and initial snapshot.
7. Client starts prediction and render loop.

### Join in progress
Join-in-progress is supported by design:
- new clients receive the current room snapshot
- spawn protection is enforced server-side
- the UI can show the round-in-progress message without special backend branching

## Simulation Architecture
The server simulation should be fixed-step and data-oriented.

### Tick rate
Use a fixed authoritative server tick of `20 Hz`.

Reasons:
- enough frequency for responsive browser multiplayer with prediction
- materially cheaper than a 60 Hz authoritative sim in a Durable Object
- supports room logic, bots, and dirty-chunk replication without excessive CPU pressure

### Update order
Every simulation step should run in this order:
1. ingest player inputs
2. advance movement, heading, and chute state
3. resolve snow clearing and snow ejection
4. resolve snow landing and freshness timers
5. update zone discovery, contribution, and completion
6. update bonfire processing and overload congestion
7. resolve jam, stall, wipeout, respawn, and shield windows
8. apply XP, tier, score, and round-end logic
9. collect emitted events and dirty state for replication

This ordering keeps gameplay deterministic enough for debugging and avoids hidden dependency bugs between systems.

### Component-store design
Inside `packages/game-core`, use focused stores rather than object-heavy entity graphs:
- `PlayerStateStore`
- `SnowFieldStore`
- `ZoneStore`
- `BonfireStore`
- `FreshSnowStore`
- `RoundStateStore`
- `BotBrainStore`

Each store should use dense ids, typed arrays, or compact arrays where that improves cache behavior and serialization cost.

The design goal is:
- stable update cost
- easy snapshotting
- compact replication
- clear ownership of data per subsystem

### Snow model
Snow should be represented as an authoritative 2D gameplay grid mapped onto the 3D world.

Each cell stores only what the rules need:
- depth level
- freshness timer or fresh-state marker
- owner tint or contribution state when relevant
- heated state
- congestion modifiers near bonfires

The renderer projects this board into readable 3D. The server does not simulate arbitrary snow meshes, particles, or slope physics.

This is the key performance decision in the architecture. It keeps the game's core mechanic readable and networkable.

### Zone model
Zones should be authored as polygons or patch sets over the gameplay grid:
- hidden at round start
- revealed on first contact
- tracked by per-patch contribution
- completed at `95%` clear
- converted into heated transit lanes on completion

Patch ownership lives in `ZoneStore`, not in a separate visual layer.

### Bonfire model
Bonfires are fixed map entities with:
- intake radius or target area
- processing rate
- local overload accumulator
- local congestion modifier field

Thrown snow that enters bonfire intake contributes:
- immediate score credit
- permanent removal from the snow economy
- congestion pressure if intake exceeds melt rate

### PvP model
PvP should remain a rule layer on top of snow interactions, not a separate combat system.

Server-authoritative PvP state includes:
- fresh-snow hit accumulation
- jam meter
- decay timing
- stall timer
- wipeout punish window
- respawn and ghost protection state

Only the server decides whether a hit matters, when a jam fills, and when a wipeout occurs.

## Client Architecture
The client should be split into four major layers:
- app shell and menus
- netcode/prediction runtime
- world renderer
- HUD/debug overlays

### React usage
Use React for:
- boot flow
- menus
- HUD
- debug panels
- settings

Do not put hot simulation state into React state trees. The scene runtime should consume authoritative and predicted state through an imperative game store that avoids per-frame React reconciliation.

### Rendering
The renderer should treat the simulation as a board visualizer:
- static environment geometry for roads, sidewalks, lots, and props
- chunked snow surface rendering
- lightweight VFX for fresh spray, bonfires, jam, stall, and wipeout
- minimap projection from authoritative map and discovery state

### Performance strategy
The client must support desktop and mobile with the same rule set.

Use:
- chunked snow meshes rebuilt only for dirty chunks
- instancing or batching for repeated scene markers
- low-allocation frame loops
- quality presets that change visuals, not gameplay
- minimal post-processing in v1

### Debug mode
Debug mode should include an in-game overlay with:
- current render FPS
- average render frame time
- server tick time
- RTT
- input queue depth
- dirty snow chunk count
- latest snapshot size
- human player count
- bot count

This overlay should be toggleable and disabled by default outside debug builds.

## Networking Model
Use websocket transport for all live gameplay.

### Client to server
Clients send compact input commands:
- monotonically increasing input sequence number
- local timestamp
- heading input
- chute input
- optional input-source metadata for debugging

### Server to client
Server messages include:
- `welcome`
- `snapshot`
- `event`
- `debug`
- `round-transition`

### Prediction
Use client prediction for:
- local machine locomotion
- local heading
- local chute angle

Do not let the client authoritatively decide:
- snow clearing results
- zone ownership
- bonfire processing
- jam, stall, or wipeout
- XP and tier changes

### Reconciliation
Each server snapshot includes the last processed input sequence number for that client.

The client keeps a short input history:
1. apply local inputs immediately for responsiveness
2. receive an authoritative snapshot
3. compare authoritative transform and state against predicted history
4. if divergence exceeds threshold, snap back to the authoritative state and replay unacknowledged inputs

Visible rubberbanding is acceptable when divergence is large. The system should correct honestly instead of hiding errors for too long.

### Snapshot strategy
Use:
- full snapshots on join, resync, and recovery
- partial snapshots during normal play

Replicate these state classes separately:
- player state
- snow chunks
- zone state
- bonfire state
- round state
- score and progression state

The most important optimization is dirty-chunk snow replication. The full snow field should never be broadcast every tick.

## Bot Architecture
Bots are required for development, low-population rooms, and gameplay validation.

Bots should run inside `MatchDO` and use the same authoritative simulation as human players.

### Bot goals
Bots need to:
- create believable map traffic
- contest zones
- use bonfires
- create PvP pressure
- help validate round progression

Bots do not need to be socially convincing or strategically perfect in v1.

### Bot runtime model
Use finite state machines with lightweight steering and routing.

Recommended states:
- `SpawnRecover`
- `SeekStarterZone`
- `ClearOwnedZone`
- `ContestZone`
- `DumpAtBonfire`
- `SabotageEnemyZone`
- `PressureStalledEnemy`
- `EvadeDanger`
- `LateRoundScarcitySweep`

Each state reads from a compact blackboard:
- nearby snow density
- nearby zones and ownership pressure
- bonfire congestion
- local threats and jam danger
- path desirability
- current tier and throw strength

### Routing
Use coarse authored waypoints or graph routes plus local steering.

Do not build a heavyweight navmesh system for v1. The map scale and design do not justify it, and the bots do not need shooter-grade navigation.

## Map and Content Pipeline
Maps should be authored as data, not hardcoded into scene files.

Each map definition should include:
- world bounds
- snow gameplay grid resolution
- collision and drivable masks
- zone geometry
- zone values
- spawn points
- bonfire locations
- waypoint graph for bots
- tuning overrides if needed

This lets the same map feed:
- the authoritative simulation
- the minimap
- the renderer
- the bot routing layer

## Error Handling And Recovery
### Match recovery
`MatchDO` should periodically store compact checkpoints in SQLite-backed storage:
- round seed
- current phase
- player roster metadata
- scores and tiers
- snow chunk data
- zone state
- bonfire state

If a room restarts unexpectedly, it should attempt a short-window recovery from the latest checkpoint.

### Client recovery
Clients should handle:
- websocket reconnect attempts
- full resync after reconnect
- return to lobby if the room no longer exists

### Protocol versioning
The worker and client should exchange a protocol version at connect time. If they are incompatible, the client should reload rather than attempting partial compatibility.

## Testing Strategy
Testing should be built around deterministic rule validation and replayable scenarios.

### Unit tests
`packages/game-core` should have tests for:
- movement and turning
- chute angle selection
- snow clear and landing rules
- fresh-snow timing
- zone discovery and completion
- contribution reassignment on sabotage
- bonfire overload behavior
- jam, stall, wipeout, respawn
- tier progression and round-end conditions

### Integration tests
Use integration tests for:
- end-to-end match ticks across multiple players
- join-in-progress
- snapshot serialization and reconciliation boundaries
- bot decision loops
- room reset behavior

### Browser tests
Use browser-level tests for:
- desktop controls
- mobile controls
- join flow
- debug HUD visibility
- render fallback behavior on lower-end devices

### Performance tests
Add repeatable performance scenarios for:
- 10-player room with mixed bots and humans
- heavy zone contest
- bonfire overload congestion
- late-round dirty-chunk churn

The success criterion is not merely correctness. It is correctness under the target room load without dropping below the acceptable performance floor.

## Delivery Shape
Even though this document targets the full first playable, implementation should progress through these tracks:
1. platform skeleton, monorepo, worker routing, websocket connection flow
2. shared protocol and fixed-step simulation core
3. client input, prediction, reconciliation, and 3D board rendering
4. zones, bonfires, PvP, progression, and round lifecycle
5. bots, debug tooling, performance hardening, and recovery

This ordering preserves the final architecture while reducing integration risk.

## Major Risks And Mitigations
### Risk: match tick cost grows too high inside one Durable Object
Mitigation:
- fixed 20 Hz server tick
- compact component stores
- dirty-chunk updates only
- strict profiling via debug telemetry

### Risk: snow rendering becomes the client bottleneck
Mitigation:
- 2D authoritative grid
- chunked geometry updates
- visual quality settings that preserve rule parity

### Risk: prediction hides too much divergence or feels unfair
Mitigation:
- client predicts movement only
- server owns all consequential game rules
- explicit reconciliation thresholds and visible rubberbanding

### Risk: bots become a second project
Mitigation:
- finite state machines only
- authored waypoint graph
- no heavyweight navigation or machine learning systems

### Risk: mobile performance falls below acceptable range
Mitigation:
- same rules, lighter visuals
- minimal allocations in frame loop
- early debug HUD and profiling support

## Architecture Decision Summary
The first playable should be built as:
- a `pnpm` monorepo
- an all-Cloudflare deployment
- a Worker-served web client
- a lobby-plus-match Durable Object backend
- a fixed-step authoritative simulation using a 2D snow board
- a client-predicted renderer with authoritative reconciliation
- a bot system based on finite state machines inside the match simulation

This gives the project the best chance of meeting the GDD's gameplay goals without building a technically fragile prototype.
