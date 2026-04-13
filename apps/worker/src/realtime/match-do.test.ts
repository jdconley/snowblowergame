import { describe, expect, it } from "vitest";
import { createMatchConnectionHarness } from "./match-do.test-harness";

describe("MatchDO realtime", () => {
  it("sends welcome and snapshot messages on connect", async () => {
    const harness = await createMatchConnectionHarness();
    const messages = await harness.connect();

    expect(messages[0]?.type).toBe("welcome");
    expect(messages[1]?.type).toBe("full-snapshot");
  });
});
