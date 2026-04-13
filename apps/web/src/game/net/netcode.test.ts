import { describe, expect, it } from "vitest";

describe("reconciliation", () => {
  it("replays unacknowledged inputs after a server correction", async () => {
    const module = await import("./reconcile").catch(() => null);

    expect(module?.reconcilePlayer).toBeDefined();

    if (!module?.reconcilePlayer) {
      return;
    }

    const result = module.reconcilePlayer({
      authoritative: { x: 10, y: 10, heading: 1, ackSeq: 2 },
      predicted: { x: 14, y: 10, heading: 1 },
      pendingInputs: [{ seq: 3, heading: 1, chute: 2 }]
    });

    expect(result.position.x).toBeGreaterThanOrEqual(10);
    expect(result.replayedCount).toBe(1);
  });
});
