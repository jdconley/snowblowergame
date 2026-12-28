// The game itself is Rust (crates/client) compiled to WASM. This is the thin layer over its C interface.
import wasmUrl from "./generated/client.wasm?url";

interface Exports {
  memory: WebAssembly.Memory;
  sb_new(lo: number, hi: number): number;
  sb_reserve(len: number): number;
  sb_release(ptr: number, len: number): void;
  sb_restore(c: number, ptr: number, len: number): void;
  sb_cycle_strategy(c: number): void;
  sb_strategy(c: number, index: number): void;
  sb_skin(c: number, skin: number): void;
  sb_text(c: number, ptr: number, len: number): void;
  sb_binary(c: number, ptr: number, len: number): void;
  sb_mode(c: number, mode: number, name: number): void;
  sb_viewport(c: number, w: number, h: number): void;
  sb_steer(c: number, dx: number, dy: number): number;
  sb_mouse(c: number, x: number, y: number): void;
  sb_auto_chute(c: number): void;
  sb_chute(c: number, to: number): void;
  sb_emote(c: number, e: number): void;
  sb_frame(c: number, dt: number): void;
  sb_send(c: number): number;
  sb_sound(c: number): number;
  sb_name(c: number, n: number): void;
  sb_ptr(c: number, kind: number): number;
  sb_len(c: number, kind: number): number;
}

export const Buf = {
  Info: 0,
  Uniforms: 1,
  Snow: 2,
  Instances: 3,
  Batches: 4,
  Particles: 5,
  Marks: 6,
  Hud: 7,
  Mini: 8,
  Packet: 9,
  Models: 10,
  Ranges: 11,
  World: 12,
  Levels: 13,
  Name: 14,
} as const;
export type Buf = (typeof Buf)[keyof typeof Buf];

export const Info = {
  Cols: 0,
  Rows: 1,
  SnowFrom: 2,
  SnowTo: 3,
  World: 4,
  Ground: 5,
  Mini: 6,
  Hud: 7,
  Ready: 8,
  Want: 9,
  Chute: 10,
  /** The aim ring's model, drawn over the snow. */
  Aim: 11,
} as const;
export type Info = (typeof Info)[keyof typeof Info];

export const Mode = {
  Watch: 0,
  Solo: 1,
  Online: 2,
} as const;
export type Mode = (typeof Mode)[keyof typeof Mode];

export type Strategy = "balanced" | "offense" | "defense" | "manual";

export interface Career {
  xp: number;
  level: number;
  progress: number;
  target: number;
  rounds: number;
  wins: number;
  botLevel: number;
  best: number;
  strategy: Strategy;
  nextStrategy: Strategy | null;
  strategies: { id: Strategy; name: string; detail: string; level: number }[];
  manualReady: boolean;
  skin: number;
  skins: { name: string; color: string; accent: string; level: number }[];
  missions: { title: string; value: number; target: number; xp: number }[];
  save: string;
}

export interface Hud {
  career: Career;
  chain: { count: number; left: number } | null;
  reward: { xp: number; chainXp: number; levelUp: boolean; record: boolean; controls: string; unlocked: string; missions: number } | null;
  focus: { name: string; angle: number; inside: boolean; progress: number } | null;
  goldRush: boolean;
  mode: "watch" | "solo" | "online";
  arena: string;
  resume: string;
  map: string;
  round: number;
  left: number;
  snow: number;
  sunny: boolean;
  over: boolean;
  people: number;
  me: {
    steered: boolean;
    slot: number;
    name: string;
    tier: number;
    tierName: string;
    xp: number;
    jam: number;
    status: number;
    score: number;
    rank: number;
    streak: number;
    chute: number;
    /** Goes up each time a zone pays me, by `banked` points. */
    banks: number;
    banked: number;
  } | null;
  board: { slot: number; name: string; score: number; bot: boolean; you: boolean }[];
  zones: { name: string; progress: number; state: number; top: number; gold: boolean }[];
  toasts: { id: number; kind: "good" | "bad" | "info" | "tier" | "round"; slot: number; text: string }[];
  results: { slot: number; name: string; score: number; session: number; streak: number; bot: boolean; you: boolean }[];
  colors: string[];
  names: string[];
}

export class Core {
  private readonly x: Exports;
  private readonly c: number;

  private constructor(x: Exports, c: number) {
    this.x = x;
    this.c = c;
  }

  static async load(): Promise<Core> {
    const { instance } = await WebAssembly.instantiateStreaming(fetch(wasmUrl), {});
    const x = instance.exports as unknown as Exports;
    const [lo = 1, hi = 2] = crypto.getRandomValues(new Uint32Array(2));
    return new Core(x, x.sb_new(lo, hi));
  }

  private write(bytes: Uint8Array, use: (ptr: number, len: number) => void): void {
    const ptr = this.x.sb_reserve(bytes.length);
    new Uint8Array(this.x.memory.buffer, ptr, bytes.length).set(bytes);
    use(ptr, bytes.length);
    this.x.sb_release(ptr, bytes.length);
  }

  restore(save: string): void {
    this.write(new TextEncoder().encode(save), (p, n) => this.x.sb_restore(this.c, p, n));
  }
  cycleStrategy(): void {
    this.x.sb_cycle_strategy(this.c);
  }
  strategy(index: number): void {
    this.x.sb_strategy(this.c, index);
  }
  skin(id: number): void {
    this.x.sb_skin(this.c, id);
  }
  text(t: string): void {
    this.write(new TextEncoder().encode(t), (p, n) => this.x.sb_text(this.c, p, n));
  }
  binary(b: ArrayBuffer): void {
    this.write(new Uint8Array(b), (p, n) => this.x.sb_binary(this.c, p, n));
  }
  mode(m: Mode, name = 0): void {
    this.x.sb_mode(this.c, m, name);
  }
  viewport(w: number, h: number): void {
    this.x.sb_viewport(this.c, w, h);
  }
  /** Keys and thumbs: heads that way on screen, and keeps steering until the mouse is swept to take it back. */
  steer(dx: number, dy: number): number {
    return this.x.sb_steer(this.c, dx, dy);
  }
  /** Where the mouse is, in CSS pixels. The core decides when that steers. */
  mouse(x: number, y: number): void {
    this.x.sb_mouse(this.c, x, y);
  }
  autoChute(): void {
    this.x.sb_auto_chute(this.c);
  }
  chute(to: number): void {
    this.x.sb_chute(this.c, to);
  }
  emote(e: number): void {
    this.x.sb_emote(this.c, e);
  }
  frame(dt: number): void {
    this.x.sb_frame(this.c, dt);
  }
  /** Names are picked by number from lists in crates/sim, so there's nothing to moderate. */
  name(n: number): string {
    this.x.sb_name(this.c, n);
    return new TextDecoder().decode(this.u8(Buf.Name));
  }
  /** Messages waiting to go to the server. */
  *packets(): Generator<Uint8Array<ArrayBuffer>> {
    while (this.x.sb_send(this.c) > 0) yield this.u8(Buf.Packet).slice();
  }
  *sounds(): Generator<number> {
    for (let s = this.x.sb_sound(this.c); s; s = this.x.sb_sound(this.c)) yield s;
  }

  // Views into WASM memory: good until the next call.
  u8(kind: Buf): Uint8Array<ArrayBuffer> {
    return new Uint8Array(this.x.memory.buffer as ArrayBuffer, this.x.sb_ptr(this.c, kind), this.x.sb_len(this.c, kind));
  }
  u32(kind: Buf): Uint32Array<ArrayBuffer> {
    return new Uint32Array(this.x.memory.buffer as ArrayBuffer, this.x.sb_ptr(this.c, kind), this.x.sb_len(this.c, kind) / 4);
  }
  f32(kind: Buf): Float32Array<ArrayBuffer> {
    return new Float32Array(this.x.memory.buffer as ArrayBuffer, this.x.sb_ptr(this.c, kind), this.x.sb_len(this.c, kind) / 4);
  }
  hud(): Hud {
    return JSON.parse(new TextDecoder().decode(this.u8(Buf.Hud))) as Hud;
  }
}
