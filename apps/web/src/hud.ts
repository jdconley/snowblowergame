import { Coach } from "./coach";
import { Buf, Info, type Core, type Hud } from "./core";
import { EMOTES, EMOTE_WORDS, el, icon, put, svg } from "./dom";

const MARK = { Player: 1, Fire: 2, Zone: 3, Heading: 4 } as const;
const fmt = new Intl.NumberFormat("en-US");
const clock = (s: number): string => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;

interface Tag {
  root: HTMLElement;
  name: HTMLElement;
  jam: HTMLElement;
  face: HTMLElement;
  emote: number;
}

/** The five wedges of the chute dial, left to right, with straight ahead at the top. */
function wedges(): SVGSVGElement {
  const at = (r: number, a: number): string => `${(60 + r * Math.sin(a)).toFixed(1)} ${(60 - r * Math.cos(a)).toFixed(1)}`;
  const paths = [-2, -1, 0, 1, 2].map((k) => {
    const [a, b] = [((k - 0.45) * Math.PI) / 4, ((k + 0.45) * Math.PI) / 4];
    return [`M${at(26, a)}L${at(56, a)}A56 56 0 0 1 ${at(56, b)}L${at(26, b)}A26 26 0 0 0 ${at(26, a)}Z`] as const;
  });
  return svg("0 0 120 120", ...paths, ["M60 48l9 18h-18z", { class: "nose" }]);
}

export class GameHud {
  readonly root = el("div", "game");
  readonly pad = el("div", "pad");
  readonly cycle = el("button", "chute-switch");
  readonly stick = el("div", "stick", el("i"));
  readonly dial = el("div", "dial", wedges());
  readonly sound = el("button", "tool");
  readonly invite = el("button", "tool", icon("invite"));
  readonly leave = el("button", "tool", icon("leave"));
  /** On a touch screen the faces hide behind this. */
  private readonly faces = el("button", "tool faces", icon("happy"));
  private readonly emotes = el("div", "emotes");
  private readonly board = el("ol", "board");
  private readonly chainTime = el("span");
  private readonly chainName = el("b");
  private readonly chain = el("div", "chain", icon("invite"), this.chainName, this.chainTime);
  private readonly mini = el("canvas", "mini");
  private readonly snowBar = el("i");
  private readonly snowText = el("span");
  private readonly time = el("span", "time");
  private readonly timeText = el("b");
  private readonly coach = new Coach();
  private readonly points = el("b", "points");
  private readonly score = el("div", "score", this.points);
  private previousScore = 0;
  private previousRound = -1;
  private readonly tier = el("div", "tier");
  private readonly tierName = el("b");
  private readonly tierPips = el("span", "pips");
  private readonly xp = el("i");
  private readonly jam = el("div", "jam", el("span", "", "Jam"), el("div", "bar", el("i")));
  private readonly marks = el("div", "marks");
  private readonly toasts = el("div", "toasts");
  private readonly results = el("div", "results");
  private readonly notice = el("div", "notice");
  private readonly tags = new Map<number, Tag>();
  private readonly zoneTags = new Map<number, HTMLElement>();
  private readonly fire = el("div", "fire", el("div", "arrow"), icon("fire"));
  /** Which way the mouse is steering. */
  private readonly heading = el("div", "heading", svg("0 0 24 24", ["M7 4l10 8-10 8", { class: "rim" }], ["M7 4l10 8-10 8"]));
  private lastToast = 0;
  private miniVersion = -1;
  private resultsRound = -1;
  private readonly image = new ImageData(256, 256);
  private readonly core: Core;

  constructor(core: Core, emote: (e: number) => void) {
    this.core = core;
    this.cycle.hidden = true;
    this.mini.width = this.mini.height = 256;
    EMOTES.forEach((name, e) => {
      const b = el("button", "tool", icon(name));
      b.ariaLabel = b.title = EMOTE_WORDS[e] ?? "";
      b.onclick = () => {
        emote(e);
        b.blur();
        this.emotes.classList.remove("open");
      };
      this.emotes.append(b);
    });
    for (let i = 0; i < 5; i++) this.tierPips.append(el("i"));
    this.faces.ariaLabel = this.faces.title = "Faces";
    this.faces.onclick = () => this.emotes.classList.toggle("open");
    this.sound.ariaLabel = this.sound.title = "Sound";
    this.invite.ariaLabel = this.invite.title = "Copy invite link";
    this.leave.ariaLabel = this.leave.title = "Leave";
    this.time.append(icon("sun"), this.timeText);
    this.tier.append(el("div", "row", this.tierName, this.tierPips, this.score), el("div", "bar", this.xp));
    this.toasts.setAttribute("role", "status");
    this.marks.append(this.heading, this.fire);
    const corner = el(
      "div",
      "corner",
      this.mini,
      this.chain,
      el("div", "left", el("div", "bar", this.snowBar), el("div", "row", this.snowText, this.time)),
    );
    this.root.append(
      this.marks,
      this.pad,
      this.stick,
      this.dial,
      el("div", "topleft", this.board, el("div", "tools", this.sound, this.invite, this.leave, this.faces), this.emotes),
      corner,
      this.coach.root,
      el("div", "mid", this.coach.route, this.jam, this.tier),
      this.cycle,
      this.toasts,
      this.results,
      this.notice,
    );
  }

  showSound(on: boolean): void {
    this.sound.replaceChildren(icon(on ? "sound" : "mute"));
    this.sound.ariaPressed = String(on);
  }

  say(text: string): void {
    put(this.notice, text);
    this.notice.classList.toggle("on", text !== "");
  }

  toast(text: string, kind: string, colour = ""): void {
    const t = el("div", `toast ${kind}`, colour ? el("i") : null, text);
    t.style.setProperty("--c", colour);
    this.toasts.prepend(t);
    while (this.toasts.children.length > 3) this.toasts.lastChild?.remove();
    setTimeout(() => t.classList.add("out"), 2300);
    setTimeout(() => t.remove(), 2700);
  }

  reset(): void {
    this.cycle.hidden = true;
    this.lastToast = 0;
    this.previousRound = -1;
    this.coach.reset();
    this.emotes.classList.remove("open");
    this.resultsRound = -1;
    this.toasts.replaceChildren();
    for (const t of this.zoneTags.values()) t.remove();
    this.zoneTags.clear();
    this.results.classList.remove("on");
    for (const t of this.tags.values()) t.root.remove();
    this.tags.clear();
    this.say("");
  }

  private showStrategy(h: Hud): void {
    const { strategy, nextStrategy } = h.career;
    this.cycle.hidden = !h.me || h.over || !nextStrategy;
    if (this.cycle.hidden || this.cycle.dataset.mode === strategy) return;
    const symbols = { balanced: "aim", offense: "flag", defense: "shield", manual: "steer" } as const;
    const name = h.career.strategies.find(s => s.id === strategy)?.name;
    const next = h.career.strategies.find(s => s.id === nextStrategy)?.name;
    this.cycle.dataset.mode = strategy;
    this.cycle.ariaLabel = this.cycle.title = `${name} · Switch to ${next}`;
    this.cycle.replaceChildren(el("span", "", icon(symbols[strategy]), icon("cycle")), strategy);
  }

  /** Ten times a second: everything but what's pinned to the world. */
  update(h: Hud): void {
    this.drawBoard(h);
    const done = h.zones.filter((z) => z.state === 2).length;
    this.snowBar.style.transform = `scaleX(${h.zones.length ? done / h.zones.length : 0})`;
    put(this.snowText, `${done}/${h.zones.length}${innerWidth <= 620 || innerHeight <= 520 ? "" : " zones"}`);
    this.chain.hidden = !h.chain;
    if (h.chain) {
      put(this.chainName, h.chain.count === 1 ? "Chain" : `×${h.chain.count}`);
      put(this.chainTime, `${h.chain.left}s`);
      this.chain.classList.toggle("linked", h.chain.count > 1);
    }
    put(this.timeText, h.sunny && h.goldRush ? "2×" : clock(h.left));
    this.time.classList.toggle("soon", h.sunny);
    this.time.hidden = h.over || (h.sunny && !h.goldRush);

    this.showStrategy(h);
    this.coach.update(h, this.root.classList.contains("touch"), this.root.classList.contains("one-thumb"));
    const me = h.me;
    this.root.classList.toggle("stalled", me?.status === 1 || me?.status === 2);
    if (me) {
      this.root.style.setProperty("--me", h.colors[me.slot] ?? "#fff");
      put(this.tierName, me.tierName);
      put(this.points, fmt.format(me.score));
      const gain = me.score - this.previousScore;
      if (this.previousRound === h.round && gain >= 8 && !h.over) {
        const burst = el("span", "gain", `+${fmt.format(gain)}`);
        this.score.querySelector(".gain")?.remove();
        this.score.append(burst);
        setTimeout(() => burst.remove(), 900);
      }
      this.previousScore = me.score;
      this.previousRound = h.round;
      [...this.tierPips.children].forEach((p, i) => p.classList.toggle("on", i <= me.tier));
      this.xp.style.transform = `scaleX(${me.xp})`;
      this.jam.classList.toggle("on", me.jam > 0.02);
      this.root.style.setProperty("--jam", String(me.status === 1 ? 1 : me.jam));
      [...(this.dial.querySelectorAll("path") ?? [])].forEach((p, i) => p.classList.toggle("on", i === me.chute));
    }

    const fresh = h.toasts.filter((t) => t.id > this.lastToast);
    if (fresh.length) this.lastToast = Math.max(...fresh.map((t) => t.id));
    for (const t of fresh.slice(-3)) this.toast(t.text, t.kind, t.slot ? (h.colors[t.slot] ?? "") : "");

    this.drawResults(h);
    for (const [slot, tag] of this.tags) {
      put(tag.name, h.names[slot] ?? "");
      tag.root.style.setProperty("--c", h.colors[slot] ?? "#fff");
      tag.root.classList.toggle("bot", h.board.find((b) => b.slot === slot)?.bot === true);
      tag.root.classList.toggle("you", slot === me?.slot);
    }
    for (const [n, tag] of this.zoneTags) {
      const z = h.zones[n];
      tag.classList.toggle("gold", !!z?.gold);
      put(tag.lastElementChild ?? tag, z ? (z.gold ? "1.5× " : "") + z.name : "");
    }
  }

  private drawBoard(h: Hud): void {
    const top = h.board.map((r, i) => ({ ...r, rank: i + 1 }));
    const mine = top.find((r) => r.you);
    const count = innerWidth <= 620 || innerHeight <= 520 ? 3 : 5;
    const rows = top.slice(0, count);
    if (mine && mine.rank > count) rows[count - 1] = mine;
    while (this.board.children.length < rows.length) {
      this.board.append(el("li", "", el("span", "rank"), el("i"), el("span", "name"), el("span", "bot", "bot"), el("b")));
    }
    while (this.board.children.length > rows.length) this.board.lastChild?.remove();
    rows.forEach((r, i) => {
      const li = this.board.children[i] as HTMLElement;
      const [rank, , name, bot, score] = li.children as unknown as HTMLElement[];
      if (!rank || !name || !bot || !score) return;
      li.className = r.you ? "you" : "";
      li.style.setProperty("--c", h.colors[r.slot] ?? "#fff");
      put(rank, String(r.rank));
      put(name, r.name);
      put(score, fmt.format(r.score));
      bot.hidden = !r.bot;
    });
  }

  private drawResults(h: Hud): void {
    const on = h.over;
    this.results.classList.toggle("on", on);
    if (!on) return;
    if (!h.results.length) {
      if (!this.results.querySelector(".waiting")) {
        this.results.replaceChildren(el("h2", "waiting", "Round complete"), el("p"));
      }
      this.resultsRound = -1;
    } else if (this.resultsRound !== h.round) {
      this.resultsRound = h.round;
      const place = h.results.findIndex((r) => r.you) + 1;
      const title = place === 1 ? "You won" : `${h.results[0]?.name ?? ""} won`;
      const list = el("ol");
      h.results.forEach((r, i) => {
        const li = el("li", r.you ? "you" : "", el("span", "rank", String(i + 1)), el("i"), el("span", "name", r.name));
        li.style.setProperty("--c", h.colors[r.slot] ?? "#fff");
        if (r.bot) li.append(el("span", "bot", "bot"));
        li.append(el("b", "", fmt.format(r.score)));
        list.append(li);
      });
      const reward = el("div", "reward");
      const { career, reward: r } = h;
      if (r) {
        const highlights = [
          r.controls ? `New in Garage · ${r.controls}` : "",
          r.chainXp ? `Chain +${r.chainXp} XP` : "",
          r.unlocked ? `${r.unlocked} unlocked` : r.levelUp && !r.controls ? "Level up!" : "",
          r.record ? "New best" : "",
          r.missions ? `${r.missions} mission${r.missions === 1 ? "" : "s"} complete` : "",
        ].filter(Boolean);
        const bar = el("i");
        bar.style.transform = `scaleX(${career.progress / career.target})`;
        reward.append(el("div", "row", el("b", "", `Level ${career.level}`), el("b", "", `+${r.xp} XP`)),
          el("div", "bar", bar), el("strong", "", highlights.join(" · ")));
      }
      const exit = el("button", "", "Lobby");
      exit.onclick = () => this.leave.click();
      this.results.replaceChildren(el("h2", "", title), reward, list, el("div", "row", el("p"), exit));
    }
    const p = this.results.querySelector("p");
    if (p) put(p, `Next round in ${h.left}`);
  }

  /** Every frame: labels pinned to the world, and the map when it has changed. */
  frame(): void {
    const m = this.core.f32(Buf.Marks);
    const seen = new Set<number>();
    const zones = new Set<number>();
    let [fire, heading] = [false, false];
    const [w, h] = [innerWidth, innerHeight];
    for (let i = 0; i < m.length; i += 6) {
      const [kind = 0, id = 0, x = 0, y = 0, a = 0, b = 0] = m.subarray(i, i + 6);
      const at = `translate(${(x * w).toFixed(1)}px, ${(y * h).toFixed(1)}px)`;
      if (kind === MARK.Player) {
        seen.add(id);
        const tag = this.tags.get(id) ?? this.addTag(id);
        tag.root.style.transform = at;
        tag.jam.style.transform = `scaleX(${a.toFixed(2)})`;
        tag.root.classList.toggle("jamming", a > 0.05);
        if (b !== tag.emote) {
          tag.emote = b;
          const name = EMOTES[b - 1];
          tag.face.replaceChildren(...(name ? [icon(name)] : []));
        }
      } else if (kind === MARK.Fire) {
        fire = true;
        this.fire.style.transform = at;
        this.fire.style.setProperty("--turn", `${a}rad`);
      } else if (kind === MARK.Heading) {
        heading = true;
        this.heading.style.transform = `${at} rotate(${a.toFixed(3)}rad)`;
      } else if (kind === MARK.Zone) {
        zones.add(id);
        let tag = this.zoneTags.get(id);
        if (!tag) {
          tag = el("div", "zone", el("i"), el("span"));
          this.marks.prepend(tag);
          this.zoneTags.set(id, tag);
        }
        tag.style.transform = at;
        const percent = `${Math.floor(a * 100)}%`;
        tag.style.setProperty("--p", percent);
        if (tag.firstElementChild) put(tag.firstElementChild, percent);
      }
    }
    this.fire.hidden = !fire;
    this.heading.hidden = !heading;
    for (const [id, t] of this.tags) {
      if (!seen.has(id)) {
        t.root.remove();
        this.tags.delete(id);
      }
    }
    for (const [id, t] of this.zoneTags) {
      if (!zones.has(id)) {
        t.remove();
        this.zoneTags.delete(id);
      }
    }
    const v = this.core.u32(Buf.Info)[Info.Mini] ?? 0;
    if (v !== this.miniVersion && this.root.classList.contains("on")) {
      this.miniVersion = v;
      this.image.data.set(this.core.u8(Buf.Mini));
      this.mini.getContext("2d")?.putImageData(this.image, 0, 0);
    }
  }

  private addTag(id: number): Tag {
    const [name, jam, face] = [el("span"), el("i"), el("div", "face")];
    const root = el("div", "tag", face, name, el("div", "bar", jam));
    this.marks.append(root);
    const tag = { root, name, jam, face, emote: 0 };
    this.tags.set(id, tag);
    return tag;
  }
}
