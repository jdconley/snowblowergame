// Checks a local server's limits: how many sockets an address gets, what a socket may send, and that a
// dropped player gets their machine back. Give it a minute after the last run. node scripts/limits.mjs
const BASE = "ws://localhost:8787";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** Resolves once it's playing or closed. The address header only works locally: Cloudflare sets its own. */
function join(address, query = {}) {
  const ws = new WebSocket(`${BASE}/ws?${new URLSearchParams({ n: 1, ...query })}`, { headers: { "CF-Connecting-IP": address } });
  ws.binaryType = "arraybuffer";
  const p = { ws, welcome: null, close: null, snaps: 0, ack: 0, seq: 0 };
  p.input = () => {
    const b = new DataView(new ArrayBuffer(6));
    b.setUint8(0, 1);
    b.setUint16(1, ++p.seq, true);
    ws.send(b.buffer);
  };
  return new Promise((ok) => {
    ws.onmessage = ({ data }) => {
      if (typeof data === "string") {
        const m = JSON.parse(data);
        if (m.t === "welcome") {
          p.welcome = m;
          ok(p);
        }
      } else if (new DataView(data).getUint8(0) === 1) {
        p.snaps++;
        p.ack = new DataView(data).getUint16(10, true);
      }
    };
    ws.onclose = (e) => {
      p.close = e.code;
      ok(p);
    };
  });
}

let failed = 0;
const check = (what, ok, got) => {
  console.log(`${ok ? "ok    " : "FAILED"} ${what}${ok ? "" : `: ${JSON.stringify(got)}`}`);
  if (!ok) failed++;
};
const run = Math.floor(Math.random() * 65536).toString(16);
const home = (n) => `2001:db8:${run}:1::${n.toString(16)}`;

const bystander = await join("198.51.100.1");
const arena = bystander.welcome.arena;

for (const [what, data] of [["binary", new Uint8Array(65)], ["text", "x".repeat(65)]]) {
  const p = await join("198.51.100.2", { a: arena });
  p.ws.send(data);
  await sleep(300);
  check(`a ${what} message that's too big ends the connection`, p.close === 1009, p.close);
}

const steady = await join("198.51.100.3", { a: arena });
for (let i = 0; i < 160; i++) steady.input();
await sleep(300);
check("eight seconds of input arriving at once is fine", steady.close === null, steady.close);
const busy = await join("198.51.100.4", { a: arena });
for (let i = 0; i < 400; i++) busy.input();
await sleep(300);
check("a flood is not", busy.close === 4002, busy.close);

const { you, resume } = steady.welcome;
check("the code to come back with is 32 hex digits", /^[0-9a-f]{32}$/.test(resume), resume);
steady.ws.close();
await sleep(300);
const back = await join("198.51.100.3", { a: arena, r: resume });
check("a dropped player gets their machine back", back.welcome?.you === you && back.welcome.resume !== resume, back.welcome?.you);

// Ten people in one game, somewhere else so that nobody else is sent there.
const team = [await join("198.51.100.10", { a: "oc-test" })];
const full = { a: team[0].welcome.arena };
while (team.length < 10) team.push(await join("198.51.100.10", full));
const [, dropped, lost] = team;
lost.input();
dropped.ws.close();
await sleep(300);
const again = await join("198.51.100.10", { ...full, r: dropped.welcome.resume });
check("a full game takes back someone who dropped", again.welcome?.arena === full.a && again.welcome.you === dropped.welcome.you, again.welcome?.arena);
// This one's old connection is still open: a phone that lost its signal doesn't hang up.
const moved = await join("198.51.100.10", { ...full, r: lost.welcome.resume });
await sleep(300);
check("and someone whose old connection lingers", moved.welcome?.arena === full.a && moved.welcome.you === lost.welcome.you, moved.welcome?.arena);
check("which is then closed", lost.close === 4000, lost.close);
const eleventh = await join("198.51.100.11", full);
check("but nobody new", eleventh.welcome !== null && eleventh.welcome.arena !== full.a, eleventh.welcome?.arena);

const house = [];
let playing = true;
setInterval(() => {
  for (const p of house) if (playing && p.close === null) p.input();
}, 50);
for (let i = 0; i < 32; i++) house.push(await join(home(i)));
check("32 players fit at one address", house.every((p) => p.welcome && p.close === null), house.map((p) => p.close));
const extra = await join(home(99));
check("one more is told it's crowded", extra.close === 4003 && !extra.welcome, extra.close);
// Long enough for an idle lobby to be put to sleep, and forget.
await sleep(20_000);
const later = await join(home(98));
check("and still is after a quiet spell", later.close === 4003, later.close);
const neighbour = await join(`2001:db8:${run}:2::1`);
check("the address next door gets in", neighbour.welcome !== null, neighbour.close);
house.pop().ws.close();
await sleep(500);
const next = await join(home(97));
check("when someone leaves there's room again", next.welcome !== null, next.close);

// Their line drops: nobody hangs up, the sockets just go quiet.
playing = false;
await sleep(6000);
const returning = [];
for (let i = 0; i < 8; i++) returning.push(await join(home(200 + i)));
check("a house whose line dropped gets back in", returning.every((p) => p.welcome), returning.map((p) => p.close));

const before = bystander.snaps;
await sleep(500);
check("nobody else noticed", bystander.close === null && bystander.snaps > before + 5, bystander.close);
process.exit(failed ? 1 : 0);
