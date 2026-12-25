import type { Career, Core } from "./core";
import { el, icon, put, svg, type Icon } from "./dom";

function touchTip(c: Career): string {
  if (c.strategy === "manual") return "Steer on the left and aim on the right. Drag up to throw ahead.";
  return c.manualReady
    ? "Drag anywhere to steer. Drag a second finger to aim and lift it to resume auto aim."
    : "Drag anywhere to steer. Your chute aims for you.";
}

const touchScreen = (): boolean => matchMedia("(pointer: coarse)").matches || navigator.maxTouchPoints > 0;

function tool(label: string, symbol: Icon): HTMLButtonElement {
  const b = el("button", "tool", icon(symbol));
  b.ariaLabel = b.title = label;
  return b;
}

/** Snow, and the part of it that's been plowed. */
function strip(value: number, max: number): HTMLElement {
  const e = el("div", "strip", el("i"));
  e.style.setProperty("--at", String(max > 0 ? Math.min(1, value / max) : 1));
  return e;
}

/** Ski trail signs: green circle, blue square, black diamond, and patrol orange. */
type Shape = "circle" | "square" | "diamond" | "patrol";
function sign(shape: Shape, symbol: Icon): HTMLElement {
  const s = el("span", "sign", icon(symbol));
  s.dataset.sign = shape;
  return s;
}
export const CHUTES = {
  balanced: ["square", "aim"], offense: ["diamond", "flag"], defense: ["circle", "shield"], manual: ["patrol", "steer"],
} as const satisfies Record<string, readonly [Shape, Icon]>;

/** A line of the menu. The path is plowed in under whichever one you're on. */
function item(mark: HTMLElement | null, label: HTMLElement | string, cls = ""): HTMLButtonElement {
  return el("button", `item ${cls}`, el("span", "path"), mark, typeof label === "string" ? el("span", "", label) : label);
}

// A side-on paint sample with the same body and trim as the machine.
function machine(color: string, accent: string): SVGSVGElement {
  const outline = { fill: "#132d50" };
  const paint = { fill: color, stroke: "#132d50", "stroke-width": "3", "stroke-linejoin": "round" };
  return svg("0 0 124 76",
    ["M22 46L12 20H8L5 10H20L31 32H59V46Z", outline],
    ["M15 36H50L55 22H76L82 46H101V59H15Z", paint],
    ["M70 41L77 12 89 4 105 10 101 19 91 16 84 43Z", paint],
    ["M83 40L91 29H112L118 65H87Z", paint],
    ["M106 38L109 58H94L93 38Z", outline],
    ["M55 27H66L59 46H48ZM93 31H102V35H93ZM83 11L89 7 100 11 98 14Z", {fill:accent}],
    ["M33 39a16 16 0 1 0 .01 0M72 47a12 12 0 1 0 .01 0", outline],
    ["M33 47a8 8 0 1 0 .01 0M72 53a6 6 0 1 0 .01 0", {fill:accent}],
    ["M33 51a4 4 0 1 0 .01 0M72 56a3 3 0 1 0 .01 0", outline]);
}

export class Lobby {
  private readonly playLabel = el("span", "", "Play online");
  readonly play = item(null, this.playLabel, "go");
  readonly offline = item(sign("circle", "bot"), "Play offline");
  private readonly garage = item(sign("square", "wrench"), "Garage");
  private readonly missions = item(sign("diamond", "trophy"), "Missions");
  readonly note = el("p", "note");
  readonly sound = tool("Sound", "sound");
  private readonly help = tool("How to play", "help");
  readonly name = el("span", "name");
  readonly dice = tool("Another name", "dice");
  private readonly level = el("span");
  private readonly xp = el("div", "rank-up");
  readonly root = el("main", "title on");
  private readonly board = el("dialog", "hut");
  private readonly content = el("div", "content");
  private readonly heading = el("h2");
  private career: Career;
  private readonly core: Core;

  constructor(core: Core) {
    this.core = core;
    this.career = core.hud().career;
    const logo = el("img");
    logo.src = "/plowdown.svg";
    logo.alt = "Plowdown";
    this.note.setAttribute("role", "status");
    const back = el("button", "sign back", icon("close"));
    back.dataset.sign = "patrol";
    back.style.setProperty("--s", "46px");
    back.ariaLabel = back.title = "Close";
    back.onclick = () => this.board.close();
    this.board.setAttribute("aria-labelledby", "boardTitle");
    this.heading.id = "boardTitle";
    this.board.append(this.heading, this.content, back);
    this.board.onclick = (e) => {
      if (e.target === this.board) this.board.close();
    };
    const items = el("div", "items", this.play, this.offline, this.garage, this.missions);
    [...items.children].forEach((e, i) => (e as HTMLElement).style.setProperty("--i", String(i)));
    this.root.append(
      el("div", "art", el("div", "who", el("div", "row", this.name, this.dice), this.xp)),
      el("div", "weather"),
      el("div", "menu",
        el("h1", "", logo),
        el("div", "", el("p", "slogan", "Clear zones. Bury rivals. Take the crown."), items, this.note)),
      el("div", "options", this.help, this.sound),
      this.board);
    this.garage.onclick = () => this.showGarage();
    this.missions.onclick = () => this.showMissions();
    this.help.onclick = () => this.guide();
    this.update(this.career);
  }

  busy(on: boolean): void {
    this.play.disabled = this.dice.disabled = this.garage.disabled = this.missions.disabled = this.help.disabled = on;
    put(this.playLabel, on ? "Connecting" : "Play online");
  }

  /** Arrow keys walk the menu, or the open board, and wrap around. */
  step(by: 1 | -1): void {
    const from = this.board.open ? this.board : this.root;
    const stops = [...from.querySelectorAll<HTMLElement>(this.board.open ? "button, a" : ".item, .tool")]
      .filter((e) => !(e as HTMLButtonElement).disabled);
    const at = stops.indexOf(document.activeElement as HTMLElement);
    const start = Math.max(0, stops.indexOf(this.play));
    stops[at < 0 ? start : (at + by + stops.length) % stops.length]?.focus();
  }

  update(c: Career): void {
    this.career = c;
    put(this.level, `Lv ${c.level}`);
    this.xp.replaceChildren(this.level, strip(c.progress, c.target));
    const seen = Number(localStorage.getItem("garageSeen") ?? 1);
    this.garage.classList.toggle("new", [...c.skins, ...c.strategies].some(s => s.level > seen && s.level <= c.level));
  }

  private open(title: string, ...body: HTMLElement[]): void {
    put(this.heading, title);
    this.content.replaceChildren(...body);
    this.board.showModal();
    this.content.scrollTop = 0;
  }

  /** One sign per style. Touch one to read about it, and to use it if it's unlocked. */
  private chuteChoices(): HTMLElement {
    const [name, state, detail, hint] = [el("span"), el("span"), el("p"), el("p")];
    const about = el("div", "about", el("h3", "", name, state), detail);
    about.setAttribute("aria-live", "polite");
    const signs = this.career.strategies.map((s, index) => {
      const [shape, symbol] = CHUTES[s.id];
      const locked = s.level > this.career.level;
      const b = el("button", "sign", icon(symbol), locked && el("span", "lock", icon("lock")));
      b.dataset.sign = shape;
      b.ariaLabel = locked ? `${s.name}, unlocks at level ${s.level}` : s.name;
      b.onclick = () => {
        if (!locked) {
          this.core.strategy(index);
          this.core.frame(0);
          this.update(this.core.hud().career);
        }
        look(index);
      };
      return b;
    });
    const look = (at: number): void => {
      const c = this.career;
      const s = c.strategies[at];
      if (!s) return;
      signs.forEach((b, i) => {
        b.classList.toggle("look", i === at);
        b.ariaPressed = String(c.strategies[i]?.id === c.strategy);
      });
      put(name, s.name);
      put(state, s.level > c.level ? `Unlocks at level ${s.level}` : "");
      put(detail, s.detail);
      const controls = touchScreen() ? touchTip(c) : c.strategy === "manual"
        ? "Aim with Q / E or the mouse buttons."
        : "Take over with Q / E or the mouse buttons. Press R to resume auto aim.";
      put(hint, controls + (c.nextStrategy ? " Tap the strategy button during play to switch." : ""));
    };
    look(this.career.strategies.findIndex((s) => s.id === this.career.strategy));
    return el("section", "", el("div", "chutes", ...signs), about, hint);
  }

  private paintChoices(): HTMLElement {
    const [bay, name, state] = [el("div", "bay"), el("span"), el("span")];
    const paints = this.career.skins.map((s, i) => {
      const locked = s.level > this.career.level;
      const b = el("button", "paint", locked && icon("lock"));
      b.style.setProperty("--paint", s.color);
      b.style.setProperty("--accent", s.accent);
      b.ariaLabel = locked ? `${s.name}, unlocks at level ${s.level}` : s.name;
      b.onclick = () => {
        if (!locked) {
          this.core.skin(i);
          this.core.frame(0);
          this.update(this.core.hud().career);
        }
        look(i);
      };
      return b;
    });
    const look = (at: number): void => {
      const s = this.career.skins[at];
      if (!s) return;
      paints.forEach((b, i) => {
        b.classList.toggle("look", i === at);
        b.ariaPressed = String(i === this.career.skin);
      });
      bay.replaceChildren(machine(s.color, s.accent), el("h3", "", name, state));
      put(name, s.name);
      put(state, s.level > this.career.level ? `Unlocks at level ${s.level}` : "");
    };
    look(this.career.skin);
    bay.setAttribute("aria-live", "polite");
    return el("section", "", bay, el("div", "paints", ...paints));
  }

  private showGarage(): void {
    localStorage.setItem("garageSeen", String(this.career.level));
    this.garage.classList.remove("new");
    this.open("Garage", this.paintChoices(), this.chuteChoices());
  }

  private showMissions(): void {
    const c = this.career;
    const stat = (value: number, label: string) => el("div", "", el("b", "", value.toLocaleString()), label);
    const line = (title: string, reward: string, value: number, max: number, unit = "") => el("section", "",
      el("div", "row", el("h3", "", title), el("b", "", reward)),
      el("div", "row", strip(value, max), el("span", "", `${value.toLocaleString()} / ${max.toLocaleString()}${unit}`)));
    this.open("Missions",
      line(`Level ${c.level}`, "", c.progress, c.target, " XP"),
      ...c.missions.map((m) => line(m.title, `+${m.xp} XP`, m.value, m.target)),
      el("div", "tally", stat(c.rounds, "Rounds"), stat(c.wins, "Wins"), stat(c.best, "Best score")),
      el("p", "", "Finish a round to bank XP. Each mission you complete is replaced by a new one."));
  }

  private guide(): void {
    const touch = touchScreen();
    const tip = (mark: HTMLElement, title: string, body: string) =>
      el("section", "tip", mark, el("div", "", el("h3", "", title), body));
    const replay = el("button", "push", "Show tips next match");
    replay.onclick = () => {
      localStorage.removeItem("learned");
      this.board.close();
    };
    const link = (text: string, href: string) => {
      const a = el("a", "", text);
      a.href = href;
      return a;
    };
    const c = this.career;
    this.open("How to play",
      tip(sign("circle", "steer"), "Drive through snow", touch ? "Aim near straight up, down, left or right to line up a pass. Lift to hold that course."
        : "Steer with WASD, arrow keys or the mouse. Your machine moves and clears snow automatically."),
      tip(sign("circle", "zone"), "Clear the most territory", "Sweep back and forth inside outlines. The snowball behind you shows what your ground is worth. It pours into your score when the zone is 95% clear, and the final patch gets a bonus."),
      tip(sign("circle", "trophy"), "Highest score wins", "Chase the gold zone for 50% extra points. Throw snow into bonfires for points, worth double when the sun comes out."),
      tip(sign("square", "aim"), "Chute controls", (touch ? touchTip(c) : "Use Q / E or the mouse buttons to aim.") +
        " At level 2, tap the strategy button during play to switch. Unlock Manual in the Garage at level 3."),
      tip(sign("square", "angry"), "Jam rivals", "Spray rivals to stall them. Keep spraying a stalled rival to bury them."),
      tip(sign("diamond", "flag"), "Steal a patch", "Cover a rival’s tracks, then plow the fresh snow within about six seconds. If it melts first, the rival keeps the patch."),
      tip(sign("diamond", "invite"), "Chain zones", "Help finish another zone within 20 seconds for 10 extra career XP. Each link restarts the clock."),
      replay, el("div", "links", link("Support", "/support"), link("Privacy", "/privacy")));
  }
}
