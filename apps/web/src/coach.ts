import type { Hud } from "./core";
import { el, icon, put } from "./dom";

/** First-match tips follow actions, with time to read each even if the player already did it. */
export class Coach {
  private readonly skip = el("button", "", "Skip");
  private readonly title = el("strong");
  private readonly tip = el("span");
  private readonly arrow = icon("arrow");
  private readonly target = el("b");
  readonly route = el("div", "route", this.arrow, this.target);
  readonly root = el("div", "coach", el("div", "", this.title, this.tip), this.skip);
  private step = 0;
  private since = 0;
  private entered = false;
  private aimed = false;
  private initialChute: number | null = null;

  constructor() {
    this.skip.onclick = () => this.finish();
    this.tip.setAttribute("role", "status");
    this.root.hidden = this.route.hidden = true;
  }

  reset(): void {
    this.step = localStorage.getItem("learned") ? 4 : 0;
    this.since = performance.now();
    this.entered = this.aimed = false;
    this.initialChute = null;
    this.root.hidden = this.route.hidden = true;
  }

  private finish(): void {
    this.step = 4;
    this.root.hidden = true;
    localStorage.setItem("learned", "1");
  }

  update(h: Hud, touch: boolean, oneThumb: boolean): void {
    const { me, focus } = h;
    this.route.hidden = !me || h.over || !focus;
    this.root.hidden = !me || h.over || this.step >= 4;
    if (!me || h.over) return;
    if (focus) {
      const gold = h.zones.some(z => z.gold && z.name === focus.name);
      this.route.classList.toggle("gold", gold);
      this.route.classList.toggle("inside", focus.inside);
      this.arrow.style.transform = `rotate(${focus.angle}rad)`;
      put(this.target, (gold ? "1.5× " : "") + focus.name + (focus.inside ? ` · ${Math.floor(focus.progress * 100)}%` : ""));
    }
    if (this.root.hidden) return;
    this.entered ||= !!focus?.inside;
    this.initialChute ??= me.chute;
    this.aimed ||= me.chute !== this.initialChute;
    const automatic = h.career.strategy !== "manual";
    const now = performance.now();
    const ready = [me.steered, this.entered || !focus, automatic || this.aimed, true];
    if (ready[this.step] && now - this.since >= (this.step === 3 ? 6500 : 3200)) {
      this.since = now;
      if (++this.step === 4) return this.finish();
    }
    const steps = [
      oneThumb ? ["Drag anywhere to steer", "Use one thumb. Your chute aims for you."] :
        ["Steer your machine", touch ? "Drag on the left to steer. You plow automatically." : "Use WASD, arrows or the mouse. You plow automatically."],
      ["Claim territory", focus?.inside ? "Sweep back and forth to fill the ring. Everyone scores their share." :
        "Follow the zone arrow. Clear snow inside the outline for points."],
      automatic ? ["Automatic chute", h.career.strategy === "defense" ? "Pass near rivals. Your chute targets them before bonfires." :
        "Drive close to bonfires. Your chute throws snow in for bonus points."] :
        ["Aim your chute", (touch ? "Drag on the right" : "Press Q / E or click left / right") + " to throw snow out of the zone or jam a rival."],
      ["Highest score wins", oneThumb ? "Finish the last patch for a bonus. Spray rivals to jam them." : h.goldRush ? "Gold zones pay 50% more. Feed bonfires for points, doubled in sunshine." :
        "Score a bonus for the last patch. Throw snow into bonfires for extra points."],
    ];
    const [title, tip] = steps[this.step];
    put(this.title, `${this.step + 1}/4  ·  ${title}`);
    put(this.tip, tip);
    put(this.skip, this.step === 3 ? "Done" : "Skip");
  }
}
