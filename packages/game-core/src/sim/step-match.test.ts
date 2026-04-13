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
