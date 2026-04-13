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
