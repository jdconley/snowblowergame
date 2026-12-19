import "@fontsource-variable/overpass/wght.css";
import "./style.css";
import { Sound } from "./audio";
import { Buf, Core, Info, Mode } from "./core";
import { el, icon, put } from "./dom";
import { GameHud } from "./hud";
import { Input } from "./input";
import { Net } from "./net";
import { Renderer } from "./render";

const ui = document.querySelector<HTMLElement>("#ui");
const canvas = document.querySelector<HTMLCanvasElement>("#view");
if (!ui || !canvas) throw new Error("The page is missing its canvas.");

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

  // The title: a road sign over a game the bots are already playing.
  let name = Number(localStorage.getItem("name") ?? Math.floor(Math.random() * 1024)) & 1023;
  const plate = el("span");
  const dice = el("button", "tool", icon("dice"));
  dice.ariaLabel = dice.title = "Another name";
  const play = el("button", "go", "Play");
  const offline = el("button", "quiet", "Play offline");
  const note = el("p", "note");
  const hint = el("p", "hint");
  const title = el(
    "main",
    "title on",
    el("div", "sign", el("h1", "", "Snowblower"), el("p", "", "Clear the most snow. Throw it at everyone else.")),
    el("div", "plate", plate, dice),
    play,
    note,
    offline,
    hint,
  );

  let emoting = 0;
  const emote = (e: number): void => {
    if (performance.now() < emoting) return;
    emoting = performance.now() + 1000;
    core.emote(e);
  };
  const hud = new GameHud(core, emote);
  ui.append(hud.root, title);
  const input = new Input(core, hud.pad, { stick: hud.stick, dial: hud.dial }, () => hud.update(core.hud()), emote);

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
    input.reset(on);
  };
  const toTitle = (why = ""): void => {
    core.mode(Mode.Watch);
    show(false);
    play.disabled = false;
    put(play, "Play");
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
    waiting: () => (playing ? hud.say("Reconnecting") : put(play, "Connecting")),
    gone(why) {
      toTitle(why === "idle" ? "You stepped away." : "Can't reach the server.");
    },
  });
  const join = (): void => {
    sound.start();
    play.disabled = true;
    put(play, "Connecting");
    put(note, "");
    core.mode(Mode.Online);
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
  hud.leave.onclick = () => {
    net.leave();
    wanted = "";
    history.replaceState(null, "", "/");
    toTitle();
  };
  hud.showSound(sound.on);
  hud.sound.onclick = () => {
    sound.toggle();
    hud.showSound(sound.on);
    hud.sound.blur();
  };
  hud.invite.onclick = async () => {
    const url = `${location.origin}/?a=${net.arena}`;
    try {
      if (input.touch && navigator.share) await navigator.share({ title: "Snowblower", url });
      else {
        await navigator.clipboard.writeText(url);
        hud.toast("Invite link copied", "info");
      }
    } catch (e) {
      if (!(e instanceof DOMException && e.name === "AbortError")) hud.toast(url, "info");
    }
    hud.invite.blur();
  };

  addEventListener("keydown", (e) => {
    if (e.code === "Enter" && !playing && !play.disabled && document.activeElement !== offline) join();
  });
  addEventListener("resize", () => view.resize());
  document.addEventListener("visibilitychange", () => sound.hush(document.hidden));
  view.resize();

  let last = performance.now();
  let hudVersion = 0;
  const frame = (now: number): void => {
    requestAnimationFrame(frame);
    const ms = Math.max(0, now - last);
    last = now;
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
      }
      hud.root.classList.toggle("touch", input.touch);
      hud.root.classList.toggle("solo", h.mode === "solo");
      put(
        hint,
        input.touch
          ? "Left thumb steers. Right thumb aims the chute."
          : "WASD or arrows steer. Q and E turn the chute. Or point and click with the mouse.",
      );
      if (playing) hud.update(h);
    }
    if (playing) {
      hud.frame();
      const [speed = 0, blow = 0, tier = 0, jam = 0] = core.f32(Buf.Levels);
      sound.engine(speed, blow, tier, jam);
    } else sound.engine(0, 0, 0, 0);
    view.draw();
    if (ms < 200) view.pace(ms);
  };
  requestAnimationFrame(frame);
}
