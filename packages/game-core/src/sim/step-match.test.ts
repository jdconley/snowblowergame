import { describe, expect, it } from "vitest";
import { TURN_STEP } from "../constants";
import { createMatchState, stepMatch } from "../index";

describe("match stepping", () => {
  it("increments the tick and applies stepped turning from input", () => {
    const state = createMatchState();

    // heading=1 means "turn right by one step"
    state.inputQueue.push({ playerId: 1, seq: 1, heading: 1, chute: 2, sentAt: 0 });
    stepMatch(state, 50);

    expect(state.tick).toBe(1);
    expect(state.players.heading[0]).toBeCloseTo(TURN_STEP);
    expect(state.players.chuteIndex[0]).toBe(2);
  });

  it("moves the player forward each tick", () => {
    const state = createMatchState();
    const startX = state.players.x[0];
    const startY = state.players.y[0];

    // heading 0 means moving along +x axis
    stepMatch(state, 50);

    // Player should have moved (even slightly due to snow depth)
    expect(
      state.players.x[0] !== startX || state.players.y[0] !== startY
    ).toBe(true);
  });

  it("ejects snow through the chute when clearing", () => {
    const state = createMatchState();
    // Place player in the middle of the snow field
    state.players.x[0] = 8;
    state.players.y[0] = 8;

    const cellIndex = 8 * state.snow.width + 8;
    const depthBefore = state.snow.depth[cellIndex];

    stepMatch(state, 50);

    // Snow under player should decrease
    expect(state.snow.depth[cellIndex]).toBeLessThan(depthBefore);
    // Dirty chunks should be marked
    expect(state.snow.dirtyChunkIds.size).toBeGreaterThan(0);
  });
});
