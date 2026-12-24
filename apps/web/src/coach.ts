import type { Hud } from "./core";
import { el, put } from "./dom";

/** First-match tips follow actions, with time to read each even if the player already did it. */
export class Coach {
  private readonly skip = el("button", "", "Skip");
  private readonly tip = el("b");
  readonly root = el("div", "coach", this.tip, this.skip);
  private step = 0;
  private since = 0;
  private entered = false;
  private aimed = false;
  private initialChute: number | null = null;

  constructor() {
    this.skip.onclick = () => this.finish();
    this.tip.setAttribute("role", "status");
    this.root.hidden = true;
  }

  reset(): void {
    this.step = localStorage.getItem("learned") ? 4 : 0;
    this.since = performance.now();
    this.entered = this.aimed = false;
    this.initialChute = null;
    this.root.hidden = true;
  }

  private finish(): void {
    this.step = 4;
    this.root.hidden = true;
    localStorage.setItem("learned", "1");
  }

  update(h: Hud, touch: boolean, oneThumb: boolean): void {
    const { me, focus } = h;
    this.root.hidden = !me || h.over || this.step >= 4;
    if (!me || this.root.hidden) return;
    this.entered ||= !!focus?.inside;
    this.initialChute ??= me.chute;
    this.aimed ||= me.chute !== this.initialChute;
    const automatic = h.career.strategy !== "manual";
    const now = performance.now();
    const ready = [me.steered, this.entered || !focus, automatic || this.aimed, true];
    if (ready[this.step] && now - this.since >= (this.step === 3 ? 5000 : 3200)) {
      this.since = now;
      if (++this.step === 4) return this.finish();
    }
    const tips = [
      oneThumb ? "Drag anywhere to steer" : touch ? "Drag on the left to steer" : "Steer with the mouse, WASD or arrows",
      focus?.inside ? "Clear the zone to bank your snowball" : "Follow the arrow to a zone",
      !automatic ? (touch ? "Drag on the right to aim your snow" : "Aim your snow with Q and E") :
        h.career.strategy === "defense" ? "Pass rivals to spray them" : "Pass bonfires to feed them snow",
      "Highest score wins",
    ];
    put(this.tip, tips[this.step] ?? "");
    put(this.skip, this.step === 3 ? "Got it" : "Skip");
  }
}
