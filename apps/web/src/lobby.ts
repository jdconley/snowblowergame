import type { Career, Core } from "./core";
import { el, icon, put, svg, type Icon } from "./dom";

function touchTip(c: Career): string {
  if (c.strategy === "manual") return "Steer on the left and aim on the right. Drag up to throw ahead.";
  return c.manualReady
    ? "Drag anywhere to steer. Drag a second finger to aim and lift it to resume auto aim."
    : "Drag anywhere to steer. Your chute aims for you.";
}

function tool(label: string, symbol: Icon): HTMLButtonElement {
  const b = el("button", "tool", icon(symbol));
  b.ariaLabel = b.title = label;
  return b;
}

function meter(value: number, max: number): HTMLElement {
  const fill = el("i");
  fill.style.transform = `scaleX(${value / max})`;
  return el("div", "bar", fill);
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
  readonly playLabel = el("span", "", "Play online");
  readonly play = el("button", "go", icon("play"), this.playLabel);
  readonly offline = el("button", "offline", icon("bot"), "Play offline");
  readonly note = el("p", "note");
  readonly sound = tool("Sound", "sound");
  readonly name = el("span", "name");
  readonly dice = tool("Another name", "dice");
  readonly root = el("main", "title on");
  private readonly level = el("button", "level");
  private readonly garage = el("button", "chip", icon("wrench"), "Garage");
  private readonly missions = el("button", "chip", icon("trophy"), "Missions");
  private readonly help = el("button", "chip", icon("help"), "How to play");
  private readonly dialog = el("dialog", "sheet");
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
    this.level.title = "Career progress";
    this.note.setAttribute("role", "status");
    const back = tool("Close", "close");
    back.onclick = () => this.dialog.close();
    this.dialog.setAttribute("aria-labelledby", "sheetTitle");
    this.heading.id = "sheetTitle";
    this.dialog.append(el("header", "row", this.heading, back), this.content);
    this.dialog.onclick = (e) => {
      if (e.target === this.dialog) this.dialog.close();
    };
    this.root.append(
      el("div", "weather"),
      el("div", "options", this.help, this.sound),
      el("div", "menu",
        el("h1", "", logo),
        el("p", "slogan", "Clear zones. Bury rivals. Take the crown."),
        el("div", "controls",
          el("div", "plate", this.level, this.name, this.dice),
          this.play, this.offline,
          el("div", "shortcuts", this.garage, this.missions),
          this.note)),
      this.dialog);
    this.garage.onclick = () => this.showGarage();
    this.missions.onclick = this.level.onclick = () => this.showMissions();
    this.help.onclick = () => this.guide();
    this.update(this.career);
  }

  busy(on: boolean): void {
    this.play.disabled = this.dice.disabled = this.garage.disabled = this.missions.disabled =
      this.level.disabled = this.help.disabled = on;
    put(this.playLabel, on ? "Connecting…" : "Play online");
  }

  update(c: Career): void {
    this.career = c;
    put(this.level, `Lv ${c.level}`);
    this.level.ariaLabel = `Level ${c.level}, view career progress`;
    const seen = Number(localStorage.getItem("garageSeen") ?? 1);
    this.garage.classList.toggle("new", [...c.skins, ...c.strategies].some(s => s.level > seen && s.level <= c.level));
  }

  private open(title: string, ...body: HTMLElement[]): void {
    put(this.heading, title);
    this.content.replaceChildren(...body);
    this.dialog.showModal();
    this.dialog.scrollTop = 0;
  }

  private progress(): HTMLElement {
    const c = this.career;
    return el("section", "progress", el("div", "row", el("strong", "", `Level ${c.level}`),
      el("b", "", `${c.progress} / ${c.target} XP`)), meter(c.progress, c.target));
  }

  private chuteChoices(): HTMLElement {
    const group = el("section", "strategies", el("strong", "", "Chute controls"));
    const icons = { balanced: "aim", offense: "flag", defense: "shield", manual: "steer" } as const;
    const hint = el("p");
    const rows = this.career.strategies.map((s, index) => {
      const state = el("small");
      const row = el("button", "strategy", icon(icons[s.id]),
        el("div", "", el("strong", "", s.name), el("span", "", s.detail)), state);
      row.disabled = s.level > this.career.level;
      row.onclick = () => {
        this.core.strategy(index);
        this.core.frame(0);
        this.update(this.core.hud().career);
        refresh();
      };
      group.append(row);
      return { s, row, state };
    });
    const refresh = (): void => {
      const c = this.career;
      for (const { s, row, state } of rows) {
        const chosen = s.id === c.strategy;
        row.ariaPressed = String(chosen);
        state.replaceChildren(...(row.disabled ? [icon("lock"), `Lv ${s.level}`] : chosen ? [icon("check")] : []));
      }
      const touch = matchMedia("(pointer: coarse)").matches || navigator.maxTouchPoints > 0;
      const controls = touch ? touchTip(c) : c.strategy === "manual"
        ? "Aim with Q / E or the mouse buttons."
        : "Take over with Q / E or the mouse buttons. Press R to resume auto aim.";
      put(hint, controls + (c.nextStrategy ? " Tap the strategy button during play to switch." : ""));
    };
    group.append(hint);
    refresh();
    return group;
  }

  private showGarage(): void {
    const c = this.career;
    localStorage.setItem("garageSeen", String(c.level));
    this.garage.classList.remove("new");
    const choices = el("div", "skins");
    const refresh = (): void => {
      c.skins.forEach((s, i) => {
        const b = choices.children[i] as HTMLButtonElement;
        const selected = i === this.career.skin;
        b.ariaPressed = String(selected);
        const status = b.querySelector("small");
        if (status) status.replaceChildren(b.disabled ? icon("lock") : selected ? icon("check") : "",
          b.disabled ? `Level ${s.level}` : selected ? "Equipped" : "Equip");
      });
    };
    c.skins.forEach((s, i) => {
      const b = el("button", "skin", machine(s.color, s.accent), el("strong", "", s.name), el("small"));
      b.disabled = c.level < s.level;
      b.onclick = () => {
        this.core.skin(i);
        this.core.frame(0);
        this.update(this.core.hud().career);
        refresh();
      };
      choices.append(b);
    });
    refresh();
    this.open("Garage", this.progress(), this.chuteChoices(), el("strong", "", "Machine paint"), choices,
      el("p", "", "Paint changes your machine on this device. Your trail keeps its match color."));
  }

  private showMissions(): void {
    const c = this.career;
    const stat = (value: number, label: string) => el("div", "", el("strong", "", value.toLocaleString()), label);
    const stats = el("div", "stats", stat(c.rounds, "Rounds"), stat(c.wins, "Wins"), stat(c.best, "Best score"));
    this.open("Missions", this.progress(), stats,
      ...c.missions.map((m) => el("section", "job",
        el("div", "row", el("strong", "", m.title), el("b", "", `+${m.xp} XP`)),
        el("div", "row", meter(m.value, m.target), el("span", "", `${m.value} / ${m.target}`)))),
      el("p", "", "Finish a round to bank XP and get a new mission for each one you complete. Progress saves on this device."));
  }

  private guide(): void {
    const touch = matchMedia("(pointer: coarse)").matches || navigator.maxTouchPoints > 0;
    const tip = (symbol: Icon, title: string, body: string) =>
      el("section", "tip", icon(symbol), el("div", "", el("strong", "", title), el("p", "", body)));
    const replay = el("button", "go", "Show tips next match");
    replay.onclick = () => {
      localStorage.removeItem("learned");
      this.dialog.close();
    };
    const link = (text: string, href: string) => {
      const a = el("a", "", text);
      a.href = href;
      return a;
    };
    const c = this.career;
    this.open("How to play",
      tip("aim", "Chute controls", (touch ? touchTip(c) : "Use Q / E or the mouse buttons to aim.") +
        " At level 2, tap the strategy button during play to switch. Unlock Manual in the Garage at level 3."),
      tip("steer", "Drive through snow", touch ? "Aim near straight up, down, left or right to line up a pass. Lift to hold that course."
        : "Steer with WASD, arrow keys or the mouse. Your machine moves and clears snow automatically."),
      tip("zone", "Clear the most territory", "Sweep back and forth inside outlines. The snowball behind you shows what your ground is worth. It pours into your score when the zone is 95% clear, and the final patch gets a bonus."),
      tip("flag", "Steal a patch", "Cover a rival’s tracks, then plow the fresh snow within about six seconds. If it melts first, the rival keeps the patch."),
      tip("invite", "Chain zones", "Help finish another zone within 20 seconds for 10 extra career XP. Each link restarts the clock."),
      tip("angry", "Jam rivals", "Spray rivals to stall them. Keep spraying a stalled rival to bury them."),
      tip("trophy", "Highest score wins", "Chase the gold zone for 50% extra points. Throw snow into bonfires for points, worth double when the sun comes out."),
      replay, el("p", "links", link("Support", "/support"), link("Privacy", "/privacy")));
  }
}
