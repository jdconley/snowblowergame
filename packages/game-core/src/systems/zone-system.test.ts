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
