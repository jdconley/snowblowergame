import { Buf, type Career, type Core, Info } from "./core";

const KEYS: Record<string, [number, number]> = {
  KeyW: [0, -1],
  ArrowUp: [0, -1],
  KeyS: [0, 1],
  ArrowDown: [0, 1],
  KeyA: [-1, 0],
  ArrowLeft: [-1, 0],
  KeyD: [1, 0],
  ArrowRight: [1, 0],
};

/** Finger travel before a thumb counts as pointing somewhere. */
const STEER_DEAD = 13, AIM_DEAD = 10, REACH = 42;

interface Thumb {
  id: number;
  x: number;
  y: number;
}

/**
 * Steering and aiming. Keys: WASD or arrows, Q and E (or Z and C). Mouse: which way it is from the middle of the
 * screen steers, left and right buttons swing the chute. Touch: first finger steers, a second can take over aim.
 */
export class Input {
  private manual: number | null = 4;
  oneThumb = true;
  manualReady = false;
  playing = false;
  touch = matchMedia("(pointer: coarse)").matches;
  private readonly held = new Set<string>();
  private stick: Thumb | null = null;
  private aim: Thumb | null = null;
  private readonly core: Core;
  private readonly knobs: { stick: HTMLElement; dial: HTMLElement };

  constructor(
    core: Core,
    pad: HTMLElement,
    knobs: { stick: HTMLElement; dial: HTMLElement },
    emote: (e: number) => void,
  ) {
    this.core = core;
    this.knobs = knobs;
    addEventListener("keydown", (e) => {
      if (!this.playing || e.metaKey || e.ctrlKey || e.altKey) return;
      if (e.code in KEYS) {
        this.held.add(e.code);
        // Now, not next frame: a quick tap can be over by then.
        this.keys();
        e.preventDefault();
      } else if (e.repeat) return;
      else if (e.code === "KeyQ" || e.code === "KeyZ") this.swing(-1);
      else if (e.code === "KeyE" || e.code === "KeyC") this.swing(1);
      else if (e.code === "KeyR" && this.oneThumb) this.resume();
      else if (/^Digit[1-4]$/.test(e.code)) emote(Number(e.code.slice(5)) - 1);
    });
    addEventListener("keyup", (e) => this.held.delete(e.code));
    addEventListener("blur", () => this.release());
    // Anywhere on the page, buttons and title included, so the core always knows where the cursor was left.
    addEventListener("pointermove", (e) => {
      if (e.pointerType !== "touch") core.mouse(e.clientX, e.clientY);
    });
    addEventListener("contextmenu", (e) => {
      if (this.playing) e.preventDefault();
    });

    pad.addEventListener("pointerdown", (e) => {
      if (!this.playing) return;
      if (e.pointerType !== "touch") {
        if (e.button === 0) this.swing(-1);
        else if (e.button === 2) this.swing(1);
        return;
      }
      this.touch = true;
      pad.setPointerCapture(e.pointerId);
      const t = { id: e.pointerId, x: e.clientX, y: e.clientY };
      const steer = this.oneThumb ? !this.stick : e.clientX < innerWidth / 2;
      if (steer && !this.stick) {
        if (this.oneThumb && !this.aim) this.resume();
        this.stick = t;
        this.place(knobs.stick, t);
      } else if (!steer && !this.aim && this.manualReady) {
        this.aim = t;
        this.place(knobs.dial, t);
      }
    });
    pad.addEventListener("pointermove", (e) => {
      if (!this.playing || e.pointerType !== "touch") return;
      if (e.pointerId === this.stick?.id) {
        const s = this.stick;
        let [dx, dy] = [e.clientX - s.x, e.clientY - s.y];
        const d = Math.hypot(dx, dy);
        // Keep the base under a wandering thumb. The knob and arrow show
        // the assisted heading, which the machine holds after lift-off.
        if (d > REACH) {
          s.x += (dx / d) * (d - REACH);
          s.y += (dy / d) * (d - REACH);
          this.place(knobs.stick, s);
        }
        if (d > STEER_DEAD) {
          const angle = core.steer(dx, dy);
          const length = Math.min(d, REACH);
          dx = length * Math.cos(angle);
          dy = length * Math.sin(angle);
          knobs.stick.style.setProperty("--course", `${angle}rad`);
          knobs.stick.classList.add("pointing");
        }
        knobs.stick.style.setProperty("--dx", `${dx}px`);
        knobs.stick.style.setProperty("--dy", `${dy}px`);
      } else if (e.pointerId === this.aim?.id) {
        const [dx, dy] = [e.clientX - this.aim.x, e.clientY - this.aim.y];
        if (Math.hypot(dx, dy) > AIM_DEAD) {
          // Straight up is straight ahead; the five stops fan out either side.
          const a = Math.atan2(dx, -dy) / (Math.PI / 4);
          this.set(Math.round(Math.max(-2, Math.min(2, a))) + 2);
        }
      }
    });
    const up = (e: PointerEvent): void => {
      if (e.pointerId === this.stick?.id) {
        this.stick = null;
        this.rest(knobs.stick);
      } else if (e.pointerId === this.aim?.id) {
        this.aim = null;
        this.rest(knobs.dial);
        if (this.oneThumb) this.resume();
      }
    };
    pad.addEventListener("pointerup", up);
    pad.addEventListener("pointercancel", up);
    pad.addEventListener("lostpointercapture", up);
  }

  private place(el: HTMLElement, t: Thumb): void {
    el.style.left = `${t.x}px`;
    el.style.top = `${t.y}px`;
    el.classList.add("held");
  }
  private rest(el: HTMLElement): void {
    el.removeAttribute("style");
    el.classList.remove("held", "pointing");
  }

  private release(): void {
    this.held.clear();
    this.stick = this.aim = null;
    this.rest(this.knobs.stick);
    this.rest(this.knobs.dial);
    if (this.oneThumb) this.resume();
  }

  reset(playing: boolean, career: Career): void {
    this.playing = playing;
    this.oneThumb = career.strategy !== "manual";
    this.manualReady = career.manualReady;
    this.release();
    if (!this.oneThumb) this.set(this.manual ?? 4);
  }

  /** The chute is being aimed by hand, so its dial is worth showing. */
  get aiming(): boolean {
    return this.manual !== null;
  }

  cycleStrategy(): void {
    if (!this.playing || !this.oneThumb) return;
    this.core.cycleStrategy();
    // Leave a held aim gesture in charge until that finger lifts.
    if (!this.aim) this.resume();
  }

  private resume(): void {
    this.manual = null;
    this.core.autoChute();
  }

  private set(to: number): void {
    const next = Math.max(0, Math.min(4, to));
    if (next === this.manual) return;
    this.manual = next;
    this.core.chute(next);
  }
  swing(by: number): void {
    const from = this.manual ?? this.core.u32(Buf.Info)[Info.Chute] ?? 4;
    this.set(from + by);
  }

  private keys(): void {
    let [x, y] = [0, 0];
    for (const k of this.held) {
      x += KEYS[k]?.[0] ?? 0;
      y += KEYS[k]?.[1] ?? 0;
    }
    this.core.steer(x, y);
  }

  /** Once a frame: keys steer, and keep the mouse from it, for as long as they're down. */
  frame(): void {
    if (this.playing && this.held.size) this.keys();
  }
}
