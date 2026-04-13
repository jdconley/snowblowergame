import { describe, expect, it } from "vitest";
import { MatchDO } from "../durable-objects/match-do";
import { createLocalEnv } from "../index";
import { createMatchConnectionHarness } from "./match-do.test-harness";

describe("MatchDO realtime", () => {
  it("sends welcome and snapshot messages on connect", async () => {
    const harness = await createMatchConnectionHarness();
    const messages = await harness.connect();

    expect(messages[0]?.type).toBe("welcome");
    expect(messages[1]?.type).toBe("full-snapshot");
  });

  it("emits debug stats on each alarm tick", async () => {
    const env = createLocalEnv();
    const match = new MatchDO(
      {
        storage: {
          async get() {
            return undefined;
          },
          async put() {},
          async setAlarm() {},
        },
        setWebSocketAutoResponse() {},
      },
      env,
    );

    const messages = await match.connectClient();
    await match.alarm();

    expect(messages.some((message) => message.type === "snapshot")).toBe(true);
    expect(messages.some((message) => message.type === "debug")).toBe(true);
  });
});
