import { afterEach, describe, expect, it } from "vitest";
import { createMatchConnection } from "./match-connection";

class FakeWebSocket {
  public static readonly OPEN = 1;
  public static instances: FakeWebSocket[] = [];

  public readonly url: string;
  public readyState = FakeWebSocket.OPEN;
  public onopen: ((event: unknown) => void) | null = null;
  public onmessage: ((event: unknown) => void) | null = null;
  public onclose: ((event: unknown) => void) | null = null;

  public constructor(url: string) {
    this.url = url;
    FakeWebSocket.instances.push(this);
  }

  public send(): void {}

  public close(): void {
    this.readyState = 3;
    this.onclose?.({});
  }

  public dispatch(message: unknown): void {
    this.onmessage?.({
      data: JSON.stringify(message),
    });
  }
}

const originalWebSocket = globalThis.WebSocket;

afterEach(() => {
  FakeWebSocket.instances = [];
  globalThis.WebSocket = originalWebSocket;
});

describe("match connection chunk merging", () => {
  it("applies edge chunks without desynchronizing later cells", () => {
    globalThis.WebSocket = FakeWebSocket as never;

    const connection = createMatchConnection();
    connection.connect("ws://test");

    const socket = FakeWebSocket.instances[0];
    socket.dispatch({
      type: "full-snapshot",
      tick: 0,
      ackSeq: 0,
      players: [],
      mapId: "test-map",
      mapWidth: 5,
      mapHeight: 5,
      snowDepth: new Array(25).fill(0),
    });
    socket.dispatch({
      type: "snapshot",
      tick: 1,
      ackSeq: 0,
      players: [],
      snowChunks: [{ chunkId: 1, cells: [1, 2, 3, 4] }],
    });

    expect(connection.state.snowDepth[4]).toBe(1);
    expect(connection.state.snowDepth[9]).toBe(2);
    expect(connection.state.snowDepth[14]).toBe(3);
    expect(connection.state.snowDepth[19]).toBe(4);
  });
});
