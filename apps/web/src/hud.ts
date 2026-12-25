import { Coach } from "./coach";
import { Buf, Info, type Core, type Hud } from "./core";
import { EMOTES, EMOTE_WORDS, el, icon, put, svg } from "./dom";
import { CHUTES } from "./lobby";

const MARK = { Player: 1, Fire: 2, Zone: 3, Heading: 4, Pot: 5 } as const;
/** The payout: this many snowballs, landing this far apart to match the notes of the zone jingle. */
const POUR = { balls: 5, gap: 75, flight: 420 } as const;
const fmt = new Intl.NumberFormat("en-US");
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const ordinal = (n: number): string => n + (n === 1 ? "st" : n === 2 ? "nd" : n === 3 ? "rd" : "th");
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
  readonly cycle = el("button", "chute-switch sign");
  readonly stick = el("div", "stick", el("i"));
  readonly dial = el("div", "dial", wedges());
  readonly sound = el("button", "tool");
  readonly invite = el("button", "tool", icon("invite"));
  readonly leave = el("button", "tool", icon("leave"));
  /** Everything that isn't needed while driving: the full table, faces, sound, invite and leave. */
  readonly more = el("button", "more", icon("more"));
  private readonly tray = el("div", "tray");
  private readonly board = el("ol", "board");
  private readonly mini = el("canvas", "mini");
  private readonly time = el("b", "time");
  private readonly coach = new Coach();
  private readonly place = el("b", "place");
  private readonly points = el("b", "points");
  private readonly xp = el("div", "strip xp", el("i"));
  /** Whoever I'd pass next, or whoever's closest behind when I'm winning. */
  private readonly rival = el("div", "rival");
  private readonly score = el("div", "score", this.points);
  private previousScore = 0;
  /** My snowball's worth, pinned to it, and where it was last. */
  private readonly potWorth = el("b");
  private readonly potPlace = el("span");
  private readonly pot = el("div", "pot", this.potWorth, this.potPlace);
  private potAt = { x: 0, y: 0 };
  private banks = 0;
  /** The score on show climbs to the real one as snowballs land. */
  private pouring = 0;
  private landed: ReturnType<typeof setTimeout>[] = [];
  private previousRound = -1;
  /** The zone I'm in, and how much of it is clear. */
  private readonly goalName = el("b");
  private readonly goalBar = el("i");
  private readonly goalChain = el("span");
  private readonly goal = el("div", "goal", el("div", "", this.goalName, this.goalChain), el("div", "strip", this.goalBar));
  /** Circles my machine, pointing at the next zone. */
  private readonly arrow = el("div", "arrow", svg("0 0 40 40", ["M4 13h15V3l18 17-18 17V27H4z"]));
  private arrowTurn: number | null = null;
  private readonly marks = el("div", "marks");
  private readonly toasts = el("div", "toasts");
  private toastUntil = 0;
  private toastRank = 0;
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
    const faces = el("div", "faces");
    EMOTES.forEach((name, e) => {
      const b = el("button", "tool", icon(name));
      b.ariaLabel = b.title = EMOTE_WORDS[e] ?? "";
      b.onclick = () => {
        emote(e);
        this.open(false);
      };
      faces.append(b);
    });
    this.more.ariaLabel = this.more.title = "Standings, faces and options";
    this.more.onclick = () => this.open(this.tray.hidden === true);
    this.pad.addEventListener("pointerdown", () => this.open(false));
    this.sound.ariaLabel = this.sound.title = "Sound";
    this.invite.ariaLabel = this.invite.title = "Copy invite link";
    this.leave.ariaLabel = this.leave.title = "Leave";
    this.tray.append(this.board, faces, el("div", "tools", this.sound, this.invite, this.leave));
    this.open(false);
    this.toasts.setAttribute("role", "status");
    this.pot.hidden = this.arrow.hidden = this.goal.hidden = true;
    this.marks.append(this.heading, this.fire, this.arrow, this.pot);
    this.root.append(
      this.marks,
      this.pad,
      this.stick,
      this.dial,
      el("div", "standing", this.place, this.score, this.xp, this.rival),
      el("div", "corner", this.mini, this.time),
      this.more,
      this.tray,
      this.coach.root,
      this.goal,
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

  private open(on: boolean): void {
    this.tray.hidden = !on;
    this.more.ariaExpanded = String(on);
    this.more.blur();
  }

  say(text: string): void {
    put(this.notice, text);
    this.notice.classList.toggle("on", text !== "");
  }

  /** One callout at a time. Small news never cuts off big news. */
  toast(text: string, kind: string, colour = ""): void {
    const rank = { tier: 3, bad: 2, good: 2, round: 1 }[kind] ?? 0;
    const now = performance.now();
    if (now < this.toastUntil && rank < this.toastRank) return;
    this.toastUntil = now + (rank ? 1500 : 800);
    this.toastRank = rank;
    const t = el("div", `toast ${kind}`, text);
    t.style.setProperty("--c", colour);
    this.toasts.replaceChildren(t);
    setTimeout(() => t.classList.add("out"), 1900);
    setTimeout(() => t.remove(), 2250);
  }

  reset(): void {
    this.cycle.hidden = true;
    this.lastToast = 0;
    this.previousRound = -1;
    this.stopPour();
    this.banks = 0;
    this.coach.reset();
    this.open(false);
    this.toastUntil = 0;
    this.arrowTurn = null;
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
    const [shape, symbol] = CHUTES[strategy];
    const name = h.career.strategies.find(s => s.id === strategy)?.name ?? strategy;
    const next = h.career.strategies.find(s => s.id === nextStrategy)?.name;
    const changed = this.cycle.dataset.mode !== undefined;
    this.cycle.dataset.mode = strategy;
    this.cycle.ariaLabel = this.cycle.title = `${name} · Switch to ${next}`;
    this.cycle.dataset.sign = shape;
    this.cycle.replaceChildren(icon(symbol));
    // The sign says which, the callout says its name.
    if (changed) this.toast(name, "round");
  }

  /** Ten times a second: everything but what's pinned to the world. */
  update(h: Hud): void {
    this.drawBoard(h);
    put(this.time, h.sunny && h.goldRush ? "2×" : clock(h.left));
    this.time.classList.toggle("soon", h.sunny || h.left <= 10);
    this.time.hidden = h.over || (h.sunny && !h.goldRush);
    this.root.classList.toggle("sunny", h.sunny);

    this.showStrategy(h);
    this.coach.update(h, this.root.classList.contains("touch"), this.root.classList.contains("one-thumb"));
    const me = h.me;
    this.root.classList.toggle("stalled", me?.status === 1 || me?.status === 2);
    if (me) {
      this.root.style.setProperty("--me", h.colors[me.slot] ?? "#fff");
      if (this.previousRound !== h.round || h.over) this.stopPour();
      else if (me.banks > this.banks && !calm.matches) this.pour(me.score);
      this.banks = me.banks;
      if (!this.pouring) {
        put(this.points, fmt.format(me.score));
        const gain = me.score - this.previousScore;
        if (this.previousRound === h.round && gain >= 8 && !h.over) this.gain(gain);
        this.previousScore = me.score;
      }
      this.previousRound = h.round;
      this.xp.style.setProperty("--at", String(me.xp));
      this.xp.ariaLabel = me.tierName;
      this.root.style.setProperty("--jam", String(me.status === 1 ? 1 : me.jam));
      [...(this.dial.querySelectorAll("path") ?? [])].forEach((p, i) => p.classList.toggle("on", i === me.chute));
    }

    this.showGoal(h);

    const fresh = h.toasts.filter((t) => t.id > this.lastToast);
    if (fresh.length) this.lastToast = Math.max(...fresh.map((t) => t.id));
    for (const t of fresh) this.toast(t.text, t.kind, t.slot ? (h.colors[t.slot] ?? "") : "");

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
      put(tag.lastElementChild ?? tag, z?.gold ? "1.5×" : "");
      // The strip below already has the zone I'm in.
      tag.hidden = !!h.focus?.inside && z?.name === h.focus.name;
    }
  }

  private showGoal(h: Hud): void {
    const f = h.me && !h.over ? h.focus : null;
    this.arrow.hidden = !f || f.inside;
    this.goal.hidden = !f?.inside;
    if (!f) return;
    this.arrowTurn = f.inside ? null : f.angle;
    const gold = h.zones.some((z) => z.gold && z.name === f.name);
    this.goal.classList.toggle("gold", gold);
    this.arrow.classList.toggle("gold", gold);
    put(this.goalName, `${f.name} ${Math.floor(f.progress * 100)}%`);
    put(this.goalChain, h.chain ? `×${h.chain.count} ${h.chain.left}s` : "");
    this.goalBar.parentElement?.style.setProperty("--at", String(f.progress));
  }

  private gain(points: number): void {
    const burst = el("span", "gain", `+${fmt.format(points)}`);
    this.score.querySelector(".gain")?.remove();
    this.score.append(burst);
    setTimeout(() => burst.remove(), 900);
  }

  /** A zone paid. Its snowballs fly from the big one into the score, which steps up as each lands. */
  private pour(score: number): void {
    this.stopPour();
    const from = this.previousScore;
    const to = this.points.getBoundingClientRect();
    const [x, y] = [to.left + to.width / 2, to.top + to.height / 2];
    const at = this.potAt;
    this.pouring = POUR.balls;
    for (let k = 0; k < POUR.balls; k++) {
      const ball = el("div", "flake");
      this.marks.append(ball);
      // Out to alternate sides, then in, so five balls read as a handful.
      const side = (k % 2 ? 1 : -1) * (26 + k * 9);
      const [mx, my] = [(at.x + x) / 2 + side, Math.min(at.y, y) + Math.abs(at.y - y) * 0.35];
      const move = ball.animate([
        { transform: `translate(${at.x}px, ${at.y}px) scale(1.5)` },
        { transform: `translate(${mx}px, ${my}px) scale(1.15)`, offset: 0.45 },
        { transform: `translate(${x}px, ${y}px) scale(0.6)` },
      ], { duration: POUR.flight, delay: k * POUR.gap, easing: "cubic-bezier(.45,.05,.75,.6)", fill: "both" });
      void move.finished.then(() => ball.remove(), () => ball.remove());
      this.landed.push(setTimeout(() => {
        this.pouring--;
        const share = (k + 1) / POUR.balls;
        put(this.points, fmt.format(Math.round(from + (score - from) * share)));
        this.points.animate([{ transform: "scale(1.35)" }, { transform: "none" }], { duration: 140, easing: "ease-out" });
        if (this.pouring) return;
        this.previousScore = score;
      }, POUR.flight + k * POUR.gap));
    }
  }

  private stopPour(): void {
    this.landed.forEach(clearTimeout);
    this.landed = [];
    this.pouring = 0;
    for (const f of this.marks.querySelectorAll(".flake")) f.remove();
  }

  private drawBoard(h: Hud): void {
    const top = h.board.map((r, i) => ({ ...r, rank: i + 1 }));
    const mine = top.find((r) => r.you);
    put(this.place, mine ? ordinal(mine.rank) : "");
    const near = mine && top[mine.rank === 1 ? 1 : mine.rank - 2];
    this.rival.hidden = !near;
    if (near) {
      put(this.rival, `${near.rank < mine.rank ? "▲" : "▼"} ${near.name} ${fmt.format(near.score)}`);
      this.rival.style.setProperty("--c", h.colors[near.slot] ?? "#fff");
    }
    if (this.tray.hidden) return;
    const rows = top;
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
        const strip = el("div", "strip", el("i"));
        strip.style.setProperty("--at", String(career.progress / career.target));
        reward.append(el("div", "row", el("b", "", `Level ${career.level}`), el("b", "", `+${r.xp} XP`)),
          strip, el("strong", "", highlights.join(" · ")));
      }
      const exit = el("button", "push", "Lobby");
      exit.onclick = () => this.leave.click();
      this.results.replaceChildren(el("h2", place === 1 ? "won" : "", title), reward, list, el("div", "row", el("p"), exit));
    }
    const p = this.results.querySelector("p");
    if (p) put(p, `Next round in ${h.left}`);
  }

  /** Every frame: labels pinned to the world, and the map when it has changed. */
  frame(): void {
    const m = this.core.f32(Buf.Marks);
    const seen = new Set<number>();
    const zones = new Set<number>();
    let [fire, heading, pot] = [false, false, false];
    const [w, h] = [innerWidth, innerHeight];
    for (let i = 0; i < m.length; i += 6) {
      const [kind = 0, id = 0, x = 0, y = 0, a = 0, b = 0] = m.subarray(i, i + 6);
      const at = `translate(${(x * w).toFixed(1)}px, ${(y * h).toFixed(1)}px)`;
      if (kind === MARK.Player) {
        seen.add(id);
        const tag = this.tags.get(id) ?? this.addTag(id);
        tag.root.style.transform = at;
        if (this.arrowTurn !== null && tag.root.classList.contains("you")) {
          // The label's anchor is above the machine, so the circle is centred a little below it.
          const far = Math.min(132, Math.min(w, h) * 0.2);
          const [ax, ay] = [x * w + Math.cos(this.arrowTurn) * far, y * h + 34 + Math.sin(this.arrowTurn) * far];
          this.arrow.style.transform = `translate(${ax.toFixed(1)}px, ${ay.toFixed(1)}px) rotate(${this.arrowTurn.toFixed(3)}rad)`;
        }
        tag.jam.style.transform = `scaleX(${a.toFixed(2)})`;
        tag.root.classList.toggle("jamming", a > 0.05);
        // My jam bar and the place on my snowball want the same spot. Trouble comes first.
        if (tag.root.classList.contains("you")) this.potPlace.hidden = a > 0.05;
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
      } else if (kind === MARK.Pot) {
        pot = true;
        this.potAt = { x: x * w, y: y * h };
        this.pot.style.transform = at;
        put(this.potWorth, fmt.format(a));
        put(this.potPlace, b ? `▲ ${ordinal(b)}` : "");
      } else if (kind === MARK.Zone) {
        zones.add(id);
        let tag = this.zoneTags.get(id);
        if (!tag) {
          tag = el("div", "zone", el("i"), el("span"));
          this.marks.prepend(tag);
          this.zoneTags.set(id, tag);
        }
        tag.style.transform = at;
        // Never under the standing or the map.
        tag.classList.toggle("off", y * h < 150 && (x * w < 230 || x * w > w - 200));
        const percent = `${Math.floor(a * 100)}%`;
        tag.style.setProperty("--p", percent);
        if (tag.firstElementChild) put(tag.firstElementChild, percent);
      }
    }
    // Fires pay double in the sun, which is when finding one matters.
    this.fire.hidden = !fire || !this.root.classList.contains("sunny");
    this.heading.hidden = !heading;
    this.pot.hidden = !pot;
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
