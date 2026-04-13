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
