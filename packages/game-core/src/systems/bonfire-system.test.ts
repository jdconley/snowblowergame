import { describe, expect, it } from "vitest";
import { createMatchState, stepMatch } from "../index";

describe("bonfire processing", () => {
  it("collects snow from the bonfire area and grants score", () => {
    const state = createMatchState();
    // Place snow inside the bonfire area and mark a player as the thrower
    const bx = state.bonfires.x[0];
    const by = state.bonfires.y[0];
    const cellIndex = by * state.snow.width + bx;
    state.snow.depth[cellIndex] = 3;
    state.snow.freshPlayerId[cellIndex] = 1;

    stepMatch(state, 50);

    // Bonfire should have collected the snow
    // Score should be > 0 from the melted snow
    expect(state.scores.byPlayerId.get(1)).toBeGreaterThan(0);
  });

  it("raises overload when pending snow exceeds melt rate", () => {
    const state = createMatchState();
    // Dump a lot of snow directly into pending
    state.bonfires.pendingSnow[0] = 100;
    state.bonfires.lastDumperPlayerId[0] = 1;

    stepMatch(state, 50);

    expect(state.bonfires.overload[0]).toBeGreaterThan(0);
  });

  it("permanently removes snow from the map when processed by bonfire", () => {
    const state = createMatchState();
    const bx = state.bonfires.x[0];
    const by = state.bonfires.y[0];

    // Fill bonfire area with snow
    for (let dy = -1; dy <= 1; dy += 1) {
      for (let dx = -1; dx <= 1; dx += 1) {
        const cx = bx + dx;
        const cy = by + dy;
        if (cx >= 0 && cx < state.snow.width && cy >= 0 && cy < state.snow.height) {
          const cellIndex = cy * state.snow.width + cx;
          state.snow.depth[cellIndex] = 3;
          state.snow.freshPlayerId[cellIndex] = 1;
        }
      }
    }

    stepMatch(state, 50);

    // Snow in the bonfire area should be consumed (set to 0)
    const cellIndex = by * state.snow.width + bx;
    expect(state.snow.depth[cellIndex]).toBe(0);
  });
});
