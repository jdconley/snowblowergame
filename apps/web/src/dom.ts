type Kid = Node | string | null | false;

/** `el("button.sign#go", { title: "Go" }, "Go")` */
export function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls = "", ...kids: Kid[]): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  for (const k of kids) if (k) e.append(k);
  return e;
}

// Icons are line drawings on a 24 px square, as [path, ...].
const ICONS = {
  dice: ["M5 5h14v14H5z", "M9 9h.01M15 9h.01M12 12h.01M9 15h.01M15 15h.01"],
  sound: ["M4 9.5v5h3.5L12 18.5v-13L7.5 9.5z", "M15.5 9a4 4 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11"],
  mute: ["M4 9.5v5h3.5L12 18.5v-13L7.5 9.5z", "M16 9.5l5 5M21 9.5l-5 5"],
  invite: ["M10 13.5a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1", "M14 10.5a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"],
  leave: ["M10 4H5v16h5", "M9.5 12H20M16 8l4 4-4 4"],
  check: ["M5 12.5l4.5 4.5L19 7.5"],
  sun: ["M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8z", "M12 2.5v2.5M12 19v2.5M2.5 12H5M19 12h2.5M5.3 5.3L7 7M17 17l1.7 1.7M5.3 18.7L7 17M17 7l1.7-1.7"],
  fire: ["M12 21c-4 0-6.5-2.6-6.5-6 0-4.5 4.5-6 4.5-11.5 3.5 1.5 5 4 4.7 7 1-.4 1.6-1.2 1.8-2.2 1.4 1.7 2 3.7 2 5.7 0 4.2-2.5 7-6.5 7z"],
  happy: ["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z", "M8.5 9.5v.5M15.5 9.5v.5M7.5 13.5c1 2.5 2.5 3.5 4.5 3.5s3.5-1 4.5-3.5z"],
  angry: ["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z", "M7.5 8.5l3 1.7M16.5 8.5l-3 1.7M8.5 16.5c1-1.5 2-2 3.5-2s2.5.5 3.5 2"],
  shock: ["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z", "M8.5 9v.5M15.5 9v.5M12 13.5a2 2.3 0 1 0 0 4.6 2 2.3 0 0 0 0-4.6z"],
  heart: ["M12 20C6 15.5 3.5 12.5 3.5 9a4.3 4.3 0 0 1 8.5-1.3A4.3 4.3 0 0 1 20.5 9c0 3.5-2.5 6.5-8.5 11z"],
} as const;
export type Icon = keyof typeof ICONS;
export const EMOTES: readonly Icon[] = ["happy", "angry", "shock", "heart"];
export const EMOTE_WORDS = ["Laugh", "Angry", "Shocked", "Love it"] as const;

const NS = "http://www.w3.org/2000/svg";
export function svg(box: string, ...paths: (readonly [string, Record<string, string>?])[]): SVGSVGElement {
  const s = document.createElementNS(NS, "svg");
  s.setAttribute("viewBox", box);
  s.setAttribute("aria-hidden", "true");
  for (const [d, attrs] of paths) {
    const p = document.createElementNS(NS, "path");
    p.setAttribute("d", d);
    for (const [k, v] of Object.entries(attrs ?? {})) p.setAttribute(k, v);
    s.append(p);
  }
  return s;
}
export function icon(name: Icon): SVGSVGElement {
  const s = svg("0 0 24 24", ...ICONS[name].map((d) => [d] as const));
  s.classList.add("icon");
  return s;
}

/** Sets text only when it changes, so the browser has nothing to lay out when nothing did. */
export function put(e: Element, text: string): void {
  if (e.textContent !== text) e.textContent = text;
}
