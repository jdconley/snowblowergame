import { describe, expect, it } from "vitest";
import { deserializeCheckpoint, serializeCheckpoint } from "./checkpoint";

describe("checkpointing", () => {
  it("round-trips match state for recovery", () => {
    const checkpoint = serializeCheckpoint({ tick: 5, roomId: "room-1" });

    expect(deserializeCheckpoint(checkpoint)).toMatchObject({ tick: 5, roomId: "room-1" });
  });
});
