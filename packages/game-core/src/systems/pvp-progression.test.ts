import { describe, expect, it } from "vitest";
import { createMatchState, stepMatch, stepPvp } from "../index";
import { JAM_THRESHOLD, SHIELD_DURATION_TICKS, XP_PER_TIER } from "../constants";

describe("pvp and progression", () => {
  it("stalls a player when jam reaches the threshold", () => {
    const state = createMatchState();
    state.combat.jam[0] = JAM_THRESHOLD - 1;
    state.combat.pendingFreshHits[0] = 1;

    stepMatch(state, 50);

    expect(state.combat.stallTicks[0]).toBeGreaterThan(0);
  });

  it("triggers wipeout when a stalled player takes more hits", () => {
    const state = createMatchState();
    // Set up stall state
    state.combat.stallTicks[0] = 10;
    // Place fresh enemy snow under the player
    const px = Math.floor(state.players.x[0]);
    const py = Math.floor(state.players.y[0]);
    const cellIndex = py * state.snow.width + px;
    state.snow.freshUntilTick[cellIndex] = state.tick + 100;
    state.snow.freshPlayerId[cellIndex] = 99; // enemy player

    // Set tier to 1 so we can verify tier loss
    state.progression.tier[0] = 1;

    stepMatch(state, 50);

    // Should have wiped out: shield granted, tier reduced
    expect(state.combat.shieldTicks[0]).toBe(SHIELD_DURATION_TICKS);
    expect(state.progression.tier[0]).toBe(0);
  });

  it("respawns at edge after wipeout", () => {
    const state = createMatchState();
    state.combat.stallTicks[0] = 10;
    state.players.x[0] = 8;
    state.players.y[0] = 8;

    // Place fresh enemy snow
    const cellIndex = 8 * state.snow.width + 8;
    state.snow.freshUntilTick[cellIndex] = state.tick + 100;
    state.snow.freshPlayerId[cellIndex] = 99;

    stepMatch(state, 50);

    // Should be at an edge spawn, not center
    const x = state.players.x[0];
    const y = state.players.y[0];
    const isAtEdge =
      x <= 2 || x >= state.snow.width - 3 ||
      y <= 2 || y >= state.snow.height - 3;
    expect(isAtEdge).toBe(true);
  });

  it("levels up a player after enough xp (Tier 0 → 1 is fast)", () => {
    const state = createMatchState();
    state.progression.xp[0] = XP_PER_TIER[0]; // 30 XP for first tier

    stepMatch(state, 50);

    expect(state.progression.tier[0]).toBe(1);
  });

  it("shield protection prevents jam accumulation", () => {
    const state = createMatchState();
    state.combat.shieldTicks[0] = 50;
    state.combat.pendingFreshHits[0] = 10;

    stepMatch(state, 50);

    expect(state.combat.jam[0]).toBe(0);
  });

  it("still detects fresh snow hits when the match tick exceeds 65535", () => {
    const state = createMatchState();
    state.tick = 70_000;

    const px = Math.floor(state.players.x[0]);
    const py = Math.floor(state.players.y[0]);
    const cellIndex = py * state.snow.width + px;
    state.snow.freshUntilTick[cellIndex] = state.tick + 5;
    state.snow.freshPlayerId[cellIndex] = 99;

    stepPvp(state);

    expect(state.combat.jam[0]).toBe(1);
  });
});
