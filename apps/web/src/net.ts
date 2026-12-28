// The socket: joins, rejoins when the line drops, and says when it can't.

export interface NetEvents {
  text(t: string): void;
  binary(b: ArrayBuffer): void;
  /** Trying to get back in. */
  waiting(): void;
  /** Given up, or been let go. */
  gone(why: Gone): void;
}

export type Gone = "idle" | "crowded" | "lost";

const TRIES = 6;
const IDLE = 4000;
const CROWDED = 4003;

export class Net {
  private ws: WebSocket | null = null;
  private tries = 0;
  private timer = 0;
  private name = 0;
  /** Out of the game with the page hidden: a hidden page doesn't play, so it rejoins when it's back. */
  private away = false;
  botLevel = 1;
  arena = "";
  resume = "";
  private readonly on: NetEvents;

  constructor(on: NetEvents) {
    this.on = on;
    document.addEventListener("visibilitychange", () => {
      if (this.away) this.again();
    });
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
    this.away = false;
    const ws = this.ws;
    this.ws = null;
    ws?.close();
  }

  send(b: Uint8Array<ArrayBuffer>): void {
    if (this.ws?.readyState === WebSocket.OPEN) this.ws.send(b);
  }

  private again(): void {
    this.away = document.hidden;
    if (!this.away) this.open();
  }

  private open(): void {
    const q = new URLSearchParams({ n: String(this.name), b: String(this.botLevel) });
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
      if (code === IDLE) {
        this.on.gone("idle");
        return;
      }
      // Someone with a machine to get back to keeps trying: room may only just have been made.
      if ((code === CROWDED && !this.resume) || ++this.tries > TRIES) {
        this.on.gone(code === CROWDED ? "crowded" : "lost");
        return;
      }
      this.on.waiting();
      this.timer = window.setTimeout(() => this.again(), Math.min(4000, 250 * 2 ** this.tries) * (0.7 + Math.random() * 0.6));
    };
  }
}
