import { describe, expect, it } from "vitest";
import { createMatchState, stepMatch } from "../index";

describe("round lifecycle", () => {
  it("starts countdown when snow drops below threshold", () => {
    const state = createMatchState();
    // Clear all snow from the grid
    state.snow.depth.fill(0);

    stepMatch(state, 50);

    expect(state.round.phase).toBe("countdown");
    expect(state.round.countdownTicks).toBeGreaterThan(0);
  });

  it("resets the round after the countdown expires", () => {
    const state = createMatchState();
    state.round.phase = "countdown";
    state.round.countdownTicks = 1;
    state.snow.depth.fill(0);

    stepMatch(state, 50);

    expect(state.round.phase).toBe("running");
    expect(state.round.roundNumber).toBe(2);
    // Snow should be refilled
    expect(state.snow.depth[0]).toBe(3);
  });

  it("accumulates session score across rounds", () => {
    const state = createMatchState();
    // Give player some round score
    state.scores.byPlayerId.set(1, 500);
    state.round.phase = "countdown";
    state.round.countdownTicks = 1;
    state.snow.depth.fill(0);

    stepMatch(state, 50);

    // Session score should include the round score
    expect(state.scores.sessionByPlayerId.get(1)).toBe(500);
    // Round score should be reset
    expect(state.scores.byPlayerId.get(1)).toBe(0);
  });

  it("clears bonfire carryover state when a new round starts", () => {
    const state = createMatchState();
    state.bonfires.pendingSnow[0] = 12;
    state.bonfires.overload[0] = 8;
    state.bonfires.lastDumperPlayerId[0] = 1;
    state.round.phase = "countdown";
    state.round.countdownTicks = 1;
    state.snow.depth.fill(0);

    stepMatch(state, 50);

    expect(state.bonfires.pendingSnow[0]).toBe(0);
    expect(state.bonfires.overload[0]).toBe(0);
    expect(state.bonfires.lastDumperPlayerId[0]).toBe(0);
  });

  it("round end is driven by actual snow depletion, not manual counter", () => {
    const state = createMatchState();
    // Leave most snow in place — round should stay running
    expect(state.round.phase).toBe("running");

    stepMatch(state, 50);

    expect(state.round.phase).toBe("running");
  });
});
