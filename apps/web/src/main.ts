import "@fontsource-variable/overpass/wght.css";
import "./style.css";
import "./lobby.css";
import { Sound } from "./audio";
import { Buf, type Career, Core, Info, Mode } from "./core";
import { el, icon, put } from "./dom";
import { GameHud } from "./hud";
import { Input } from "./input";
import { Lobby } from "./lobby";
import { type Gone, Net } from "./net";
import { Renderer } from "./render";

const ui = document.querySelector<HTMLElement>("#ui");
const canvas = document.querySelector<HTMLCanvasElement>("#view");
if (!ui || !canvas) throw new Error("The page is missing its canvas.");

const GONE: Record<Gone, string> = {
  idle: "You stepped away.",
  crowded: "Too many players on your network. Try again when someone leaves.",
  lost: "Can't reach the server.",
};

try {
  await start(ui, canvas);
} catch (e) {
  console.error(e);
  ui.replaceChildren(el("div", "broken", e instanceof Error ? e.message : "Something went wrong."));
}

async function start(ui: HTMLElement, canvas: HTMLCanvasElement): Promise<void> {
  const core = await Core.load();
  const view = new Renderer(canvas, core);
  const sound = new Sound();

  let save = localStorage.getItem("career");
  if (save) core.restore(save);
  core.frame(0);
  let name = Number(localStorage.getItem("name") ?? Math.floor(Math.random() * 1024)) & 1023;
  const lobby = new Lobby(core);
  const { root: title, name: plate, dice, play, offline, note } = lobby;

  let emoting = 0;
  const emote = (e: number): void => {
    if (performance.now() < emoting) return;
    emoting = performance.now() + 1000;
    core.emote(e);
  };
  const hud = new GameHud(core, emote);
  ui.append(hud.root, title);
  const input = new Input(core, hud.pad, { stick: hud.stick, dial: hud.dial }, emote);

  const showName = (): void => {
    put(plate, core.name(name));
    localStorage.setItem("name", String(name));
  };
  showName();
  dice.onclick = () => {
    name = Math.floor(Math.random() * 1024);
    showName();
  };

  let playing = false;
  let wanted = new URLSearchParams(location.search).get("a") ?? "";
  const show = (on: boolean): void => {
    playing = on;
    title.classList.toggle("on", !on);
    hud.root.classList.toggle("on", on);
    title.inert = on;
    input.reset(on, core.hud().career);
    if (!on) sound.engine(0, 0, 0, 0);
  };
  const toTitle = (why = ""): void => {
    core.mode(Mode.Watch);
    core.frame(0);
    show(false);
    lobby.busy(false);
    put(note, why);
  };

  const net = new Net({
    text(t) {
      if (!playing) {
        hud.reset();
        show(true);
      }
      hud.say("");
      core.text(t);
    },
    binary: (b) => core.binary(b),
    waiting: () => (playing ? hud.say("Reconnecting") : lobby.busy(true)),
    gone(why) {
      toTitle(GONE[why]);
    },
  });
  const join = (): void => {
    sound.start();
    lobby.busy(true);
    put(note, "");
    core.mode(Mode.Online);
    net.botLevel = core.hud().career.botLevel;
    net.join(name, wanted);
  };
  play.onclick = join;
  offline.onclick = () => {
    sound.start();
    net.leave();
    hud.reset();
    core.mode(Mode.Solo, name);
    show(true);
  };
  hud.cycle.onclick = () => input.cycleStrategy();
  hud.leave.onclick = () => {
    net.leave();
    wanted = "";
    history.replaceState(null, "", "/");
    toTitle();
  };
  const showSound = (): void => {
    hud.showSound(sound.on);
    lobby.sound.replaceChildren(icon(sound.on ? "sound" : "mute"));
    lobby.sound.ariaPressed = String(sound.on);
  };
  showSound();
  lobby.sound.onclick = hud.sound.onclick = () => {
    sound.toggle();
    showSound();
    hud.sound.blur();
  };
  hud.invite.onclick = async () => {
    const url = `${location.origin}/?a=${net.arena}`;
    try {
      if (input.touch && navigator.share) await navigator.share({ title: "Plowdown", url });
      else {
        await navigator.clipboard.writeText(url);
        hud.toast("Invite link copied", "info");
      }
    } catch (e) {
      if (!(e instanceof DOMException && e.name === "AbortError")) hud.toast(url, "info");
    }
    hud.invite.blur();
  };

  title.addEventListener("click", (e) => {
    if (!(e.target instanceof Element) || !e.target.closest("button")) return;
    sound.start();
    sound.tick();
  });
  addEventListener("keydown", (e) => {
    if (!playing && (e.code === "ArrowDown" || e.code === "ArrowUp")) {
      e.preventDefault();
      lobby.step(e.code === "ArrowDown" ? 1 : -1);
    }
    if (e.code === "Enter" && !playing && !play.disabled && document.activeElement === document.body && !e.repeat) join();
  });
  addEventListener("resize", () => view.resize());
  document.addEventListener("visibilitychange", () => sound.hush(document.hidden));
  view.resize();

  const persist = (career: Career): void => {
    if (save === career.save) return;
    save = career.save;
    localStorage.setItem("career", save);
    lobby.update(career);
  };
  let last = performance.now();
  let hudVersion = 0;
  const frame = (now: number): void => {
    requestAnimationFrame(frame);
    const ms = Math.max(0, now - last);
    last = now;
    // The lobby artwork covers the arena. Refresh its saved profile only on changes.
    if (!playing) {
      const next = core.u32(Buf.Info)[Info.Hud] ?? 0;
      if (hudVersion !== next) {
        hudVersion = next;
        persist(core.hud().career);
      }
      return;
    }
    input.frame();
    core.frame(ms / 1000);
    for (const b of core.packets()) net.send(b);
    for (const s of core.sounds()) if (playing) sound.play(s);
    const info = core.u32(Buf.Info);
    if (info[Info.Hud] !== hudVersion) {
      hudVersion = info[Info.Hud] ?? 0;
      const h = core.hud();
      if (h.mode === "online") {
        // Where to come back to if the line drops, and what an invite points at.
        net.arena = h.arena;
        net.resume = h.resume;
        net.botLevel = h.career.botLevel;
      }
      input.manualReady = h.career.manualReady;
      hud.root.classList.toggle("touch", input.touch);
      hud.root.classList.toggle("one-thumb", input.touch && input.oneThumb);
      hud.root.classList.toggle("aiming", input.aiming);
      hud.root.classList.toggle("solo", h.mode === "solo");
      persist(h.career);
      hud.update(h);
    }
    hud.frame();
    const [speed = 0, blow = 0, tier = 0, jam = 0] = core.f32(Buf.Levels);
    sound.engine(speed, blow, tier, jam);
    view.draw();
    if (ms < 200) view.pace(ms);
  };
  requestAnimationFrame(frame);
}
