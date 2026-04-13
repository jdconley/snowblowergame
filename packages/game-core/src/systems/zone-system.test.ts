import { describe, expect, it } from "vitest";
import { createMatchState, stepMatch, stepZones } from "../index";

describe("zone completion", () => {
  it("does not double-count zone contributions when the same dirty chunk is rescanned", () => {
    const state = createMatchState();
    state.zones.x[0] = 0;
    state.zones.y[0] = 0;
    state.zones.w[0] = 2;
    state.zones.h[0] = 2;
    state.zones.totalCells[0] = 4;
    state.zones.remainingCells[0] = 4;

    state.snow.ownerPlayerId[0] = 1;
    state.snow.dirtyChunkIds.add(0);

    stepZones(state);
    expect(state.zones.contributions[0].get(1)).toBe(1);

    state.snow.dirtyChunkIds.clear();
    state.snow.dirtyChunkIds.add(0);
    stepZones(state);

    expect(state.zones.contributions[0].get(1)).toBe(1);
  });

  it("reveals a hidden zone when a player clears snow inside it", () => {
    const state = createMatchState();
    // Place player inside zone 0's bounds
    const zx = state.zones.x[0];
    const zy = state.zones.y[0];
    state.players.x[0] = zx + 1;
    state.players.y[0] = zy + 1;

    stepMatch(state, 50);

    expect(state.zones.revealed[0]).toBe(true);
  });

  it("does not reveal a zone if no player clears inside it", () => {
    const state = createMatchState();
    // Place player far from any zone
    state.players.x[0] = 0;
    state.players.y[0] = 0;

    stepMatch(state, 50);

    // Zone 0 starts at (2,2), player is at (0,0) — shouldn't reach it in one tick
    // But it may reveal if the player's ejected snow lands in the zone.
    // For this test, set zones far away.
    const farState = createMatchState();
    farState.zones.x[0] = 14;
    farState.zones.y[0] = 14;
    farState.players.x[0] = 0;
    farState.players.y[0] = 0;

    stepMatch(farState, 50);

    expect(farState.zones.revealed[0]).toBe(false);
  });

  it("heats a zone after clearing 95% of its cells", () => {
    const state = createMatchState();
    const zx = state.zones.x[0];
    const zy = state.zones.y[0];
    const zw = state.zones.w[0];
    const zh = state.zones.h[0];
    const total = zw * zh;

    // Clear 95%+ of the zone's snow cells and mark ownership
    let cleared = 0;
    for (let dy = 0; dy < zh; dy += 1) {
      for (let dx = 0; dx < zw; dx += 1) {
        const cx = zx + dx;
        const cy = zy + dy;
        const cellIndex = cy * state.snow.width + cx;
        if (cleared < Math.ceil(total * 0.96)) {
          state.snow.depth[cellIndex] = 0;
          state.snow.ownerPlayerId[cellIndex] = 1;
          cleared += 1;
        }
      }
    }

    // Reveal the zone first
    state.zones.revealed[0] = true;

    stepMatch(state, 50);

    expect(state.zones.heated[0]).toBe(true);
  });

  it("distributes score proportionally by contribution", () => {
    const state = createMatchState();
    // Add a second player with all required store entries
    state.players.ids.push(2);
    state.players.heading.push(0);
    state.players.chuteIndex.push(2);
    state.players.x.push(0);
    state.players.y.push(0);
    state.scores.byPlayerId.set(2, 0);
    state.progression.xp.push(0);
    state.progression.tier.push(0);
    state.combat.jam.push(0);
    state.combat.pendingFreshHits.push(0);
    state.combat.stallTicks.push(0);
    state.combat.shieldTicks.push(0);

    const zx = state.zones.x[0];
    const zy = state.zones.y[0];
    const zw = state.zones.w[0];
    const zh = state.zones.h[0];

    // Player 1 cleared 6 cells, player 2 cleared 3 cells
    let count = 0;
    for (let dy = 0; dy < zh; dy += 1) {
      for (let dx = 0; dx < zw; dx += 1) {
        const cx = zx + dx;
        const cy = zy + dy;
        const cellIndex = cy * state.snow.width + cx;
        state.snow.depth[cellIndex] = 0;
        state.snow.ownerPlayerId[cellIndex] = count < 6 ? 1 : 2;
        count += 1;
      }
    }

    state.zones.revealed[0] = true;
    stepMatch(state, 50);

    expect(state.zones.heated[0]).toBe(true);
    // Player 1 should have more score than player 2
    expect(state.scores.byPlayerId.get(1)!).toBeGreaterThan(
      state.scores.byPlayerId.get(2)!
    );
  });

  it("awards the finisher bonus to the player who clears the last required patch", () => {
    const state = createMatchState();
    state.players.ids.push(2);
    state.players.heading.push(0);
    state.players.chuteIndex.push(2);
    state.players.x.push(1);
    state.players.y.push(1);
    state.scores.byPlayerId.set(2, 0);
    state.progression.xp.push(0);
    state.progression.tier.push(0);
    state.combat.jam.push(0);
    state.combat.pendingFreshHits.push(0);
    state.combat.stallTicks.push(0);
    state.combat.shieldTicks.push(0);

    state.players.x[0] = 10;
    state.players.y[0] = 10;
    state.zones.x[0] = 0;
    state.zones.y[0] = 0;
    state.zones.w[0] = 2;
    state.zones.h[0] = 2;
    state.zones.totalCells[0] = 4;
    state.zones.remainingCells[0] = 1;
    state.zones.value[0] = 100;
    state.zones.revealed[0] = true;

    state.snow.depth[0] = 0;
    state.snow.ownerPlayerId[0] = 1;
    state.snow.depth[1] = 0;
    state.snow.ownerPlayerId[1] = 1;
    state.snow.depth[state.snow.width] = 0;
    state.snow.ownerPlayerId[state.snow.width] = 1;
    state.snow.depth[state.snow.width + 1] = 1;
    state.snow.ownerPlayerId[state.snow.width + 1] = 0;

    stepMatch(state, 50);

    expect(state.zones.heated[0]).toBe(true);
    expect(state.scores.byPlayerId.get(1)).toBe(75);
    expect(state.scores.byPlayerId.get(2)).toBe(40);
  });

  it("marks heated-zone snow melts as dirty chunks for snapshot deltas", () => {
    const state = createMatchState();
    state.zones.x[0] = 0;
    state.zones.y[0] = 0;
    state.zones.w[0] = 2;
    state.zones.h[0] = 2;
    state.zones.heated[0] = true;
    state.zones.revealed[0] = true;
    state.snow.depth[0] = 2;
    state.snow.dirtyChunkIds.clear();

    stepZones(state);

    expect(state.snow.depth[0]).toBe(0);
    expect(state.snow.dirtyChunkIds.has(0)).toBe(true);
  });
});
