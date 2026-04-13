import { describe, expect, it } from "vitest";

describe("join route", () => {
  it("returns a room id and websocket endpoint", async () => {
    const worker = (await import("./index")).default as
      | { fetch: (request: Request, env?: unknown) => Promise<Response> }
      | undefined;

    expect(worker).toBeDefined();

    if (!worker) {
      return;
    }

    const response = await worker.fetch(new Request("https://game.test/api/join"));
    const payload = (await response.json()) as { roomId?: string; wsUrl?: string };

    expect(response.status).toBe(200);
    expect(payload.roomId).toBeTruthy();
    expect(payload.wsUrl).toContain("/api/connect/");
  });
});
