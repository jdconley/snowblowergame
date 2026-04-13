import { describe, expect, it } from "vitest";
import { decodeClientMessage, encodeServerMessage } from "./index";

describe("protocol codecs", () => {
  it("round-trips a player input message", () => {
    const encoded = JSON.stringify({
      type: "input",
      seq: 7,
      heading: 1,
      chute: 3,
      sentAt: 100
    });

    expect(decodeClientMessage(encoded)).toMatchObject({
      type: "input",
      seq: 7,
      heading: 1,
      chute: 3,
      sentAt: 100
    });
  });

  it("encodes snapshot messages", () => {
    const payload = encodeServerMessage({
      type: "snapshot",
      tick: 12,
      ackSeq: 7,
      players: []
    });

    expect(payload).toContain("\"type\":\"snapshot\"");
  });
});
