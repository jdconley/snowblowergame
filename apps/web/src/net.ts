// The socket: joins, rejoins when the line drops, and says when it can't.

export interface NetEvents {
  text(t: string): void;
  binary(b: ArrayBuffer): void;
  /** Trying to get back in. */
  waiting(): void;
  /** Given up, or been let go. */
  gone(why: "idle" | "lost"): void;
}

const TRIES = 6;

export class Net {
  private ws: WebSocket | null = null;
  private tries = 0;
  private timer = 0;
  private name = 0;
  arena = "";
  resume = "";
  private readonly on: NetEvents;

  constructor(on: NetEvents) {
    this.on = on;
  }

  join(name: number, arena: string): void {
    this.leave();
    this.name = name;
    this.arena = arena;
    this.resume = "";
    this.tries = 0;
    this.open();
  }

  leave(): void {
    clearTimeout(this.timer);
    const ws = this.ws;
    this.ws = null;
    ws?.close();
  }

  send(b: Uint8Array<ArrayBuffer>): void {
    if (this.ws?.readyState === WebSocket.OPEN) this.ws.send(b);
  }

  private open(): void {
    const q = new URLSearchParams({ n: String(this.name) });
    if (this.arena) q.set("a", this.arena);
    if (this.resume) q.set("r", this.resume);
    const ws = new WebSocket(`${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/ws?${q}`);
    ws.binaryType = "arraybuffer";
    this.ws = ws;
    ws.onmessage = ({ data }: MessageEvent<string | ArrayBuffer>) => {
      if (this.ws !== ws) return;
      this.tries = 0;
      if (typeof data === "string") this.on.text(data);
      else this.on.binary(data);
    };
    ws.onclose = ({ code }) => {
      if (this.ws !== ws) return;
      this.ws = null;
      if (code === 4000 || ++this.tries > TRIES) {
        this.on.gone(code === 4000 ? "idle" : "lost");
        return;
      }
      this.on.waiting();
      this.timer = window.setTimeout(() => this.open(), Math.min(4000, 250 * 2 ** this.tries) * (0.7 + Math.random() * 0.6));
    };
  }
}
