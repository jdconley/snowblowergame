import { describe, expect, it } from "vitest";
import { CITY_BLOCK_MAP } from "./city-block";

describe("city block map", () => {
  it("has spawn points, zones, bonfires, and waypoints", () => {
    expect(CITY_BLOCK_MAP.spawnPoints.length).toBeGreaterThanOrEqual(4);
    expect(CITY_BLOCK_MAP.zones.length).toBeGreaterThanOrEqual(8);
    expect(CITY_BLOCK_MAP.bonfires.length).toBeGreaterThanOrEqual(1);
    expect(CITY_BLOCK_MAP.waypoints.length).toBeGreaterThan(0);
  });
});
