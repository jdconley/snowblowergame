// Plays a server with N scripted people and reports what they got: tick rate, jitter, input round trip
// and bandwidth. node scripts/probe.mjs [--base ws://localhost:8787] [--players 3] [--seconds 15]
const flag = (n, d) => { const i = process.argv.indexOf(`--${n}`); return i > 0 ? process.argv[i + 1] : d; };
const BASE = flag("base", "ws://localhost:8787"), N = Number(flag("players", 3)), SECONDS = Number(flag("seconds", 15));
const pct = (v, p) => { v.sort((a, b) => a - b); return v.length ? v[Math.min(v.length - 1, Math.floor(v.length * p))].toFixed(0) : "-"; };

async function play(n, arena) {
  const ws = new WebSocket(`${BASE}/ws?n=${n * 7}${arena ? `&a=${arena}` : ""}`);
  ws.binaryType = "arraybuffer";
  const s = { n, arena: null, you: 0, gaps: [], rtt: [], bytes: 0, snaps: 0, grids: 0, texts: {}, close: null };
  const sent = new Map();
  let seq = 0, last = 0, timer;
  const ready = new Promise((ok, no) => {
    ws.onmessage = ({ data }) => {
      if (typeof data === "string") {
        const m = JSON.parse(data);
        s.texts[m.t] = (s.texts[m.t] ?? 0) + 1;
        if (m.t === "welcome") { s.arena = m.arena; s.you = m.you; s.welcome = data.length; ok(); }
        return;
      }
      const v = new DataView(data), now = performance.now();
      if (v.getUint8(0) === 2) return void s.grids++;
      s.snaps++; s.bytes += data.byteLength;
      if (last) s.gaps.push(now - last);
      last = now;
      const at = sent.get(v.getUint16(10, true));
      if (at) { s.rtt.push(now - at); sent.delete(v.getUint16(10, true)); }
    };
    ws.onerror = () => no(new Error("socket failed"));
    ws.onclose = (e) => { s.close = e.code; clearInterval(timer); };
  });
  await ready;
  let h = Math.random() * 6;
  timer = setInterval(() => {
    h += (Math.random() - 0.5) * 0.4;
    const b = new DataView(new ArrayBuffer(6));
    b.setUint8(0, 1); b.setUint16(1, ++seq, true);
    b.setInt16(3, Math.round(Math.atan2(Math.sin(h), Math.cos(h)) / Math.PI * 32767), true); b.setUint8(5, n % 5);
    sent.set(seq, performance.now());
    if (ws.readyState === 1) ws.send(b.buffer);
  }, 50);
  s.stop = () => ws.close();
  return s;
}

const first = await play(0);
const all = [first, ...await Promise.all(Array.from({ length: N - 1 }, (_, i) => play(i + 1, first.arena)))];
await new Promise((r) => setTimeout(r, SECONDS * 1000));
for (const s of all) {
  console.log(`player ${s.n} in ${s.arena} as slot ${s.you}: ${(s.snaps / SECONDS).toFixed(1)} snaps/s, gap p50/p95/max ${pct(s.gaps, 0.5)}/${pct(s.gaps, 0.95)}/${pct(s.gaps, 1)} ms, input to ack p50/p95 ${pct(s.rtt, 0.5)}/${pct(s.rtt, 0.95)} ms, ${(s.bytes / SECONDS / 1024).toFixed(1)} KB/s, texts ${JSON.stringify(s.texts)}, close ${s.close}`);
  s.stop();
}
const ok = all.every((s) => s.arena === first.arena && s.snaps > SECONDS * 17 && s.grids === 1 && s.close === null) && new Set(all.map((s) => s.you)).size === N;
console.log(ok ? "OK" : "FAILED");
process.exit(ok ? 0 : 1);
