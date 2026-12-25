// Every sound is made here; there are no files. Nothing starts until the first tap (browsers insist).

export class Sound {
  private ctx: AudioContext | null = null;
  private out!: GainNode;
  private motor!: { a: OscillatorNode; b: OscillatorNode; filter: BiquadFilterNode; gain: GainNode };
  private hiss!: { filter: BiquadFilterNode; gain: GainNode };
  private noise!: AudioBuffer;
  on = localStorage.getItem("sound") !== "off";

  start(): void {
    if (this.ctx) {
      void this.ctx.resume();
      return;
    }
    const ctx = new AudioContext();
    this.ctx = ctx;
    this.out = new GainNode(ctx, { gain: this.on ? 0.55 : 0 });
    this.out.connect(new DynamicsCompressorNode(ctx, { threshold: -16, ratio: 5 })).connect(ctx.destination);
    this.noise = new AudioBuffer({ length: ctx.sampleRate * 2, sampleRate: ctx.sampleRate });
    const data = this.noise.getChannelData(0);
    for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;

    const filter = new BiquadFilterNode(ctx, { type: "lowpass", frequency: 300, Q: 2 });
    const gain = new GainNode(ctx, { gain: 0 });
    const a = new OscillatorNode(ctx, { type: "sawtooth", frequency: 45 });
    const b = new OscillatorNode(ctx, { type: "square", frequency: 22 });
    a.connect(filter);
    b.connect(filter);
    filter.connect(gain).connect(this.out);
    a.start();
    b.start();
    this.motor = { a, b, filter, gain };

    const src = new AudioBufferSourceNode(ctx, { buffer: this.noise, loop: true });
    const band = new BiquadFilterNode(ctx, { type: "bandpass", frequency: 1800, Q: 0.6 });
    const hiss = new GainNode(ctx, { gain: 0 });
    src.connect(band).connect(hiss).connect(this.out);
    src.start();
    this.hiss = { filter: band, gain: hiss };
  }

  toggle(): void {
    this.on = !this.on;
    localStorage.setItem("sound", this.on ? "on" : "off");
    if (this.ctx) this.out.gain.setTargetAtTime(this.on ? 0.55 : 0, this.ctx.currentTime, 0.02);
  }

  hush(hidden: boolean): void {
    void (hidden ? this.ctx?.suspend() : this.ctx?.resume());
  }

  /** My machine: speed, spray, tier and jam, each 0..1. */
  engine(speed: number, blow: number, tier: number, jam: number): void {
    if (!this.ctx) return;
    const t = this.ctx.currentTime;
    const set = (p: AudioParam, v: number): void => void p.setTargetAtTime(v, t, 0.06);
    const load = 1 - blow * 0.14 - jam * 0.25;
    const base = (62 - tier * 20) * (0.65 + speed * 0.75) * load;
    set(this.motor.a.frequency, base);
    set(this.motor.b.frequency, base / 2);
    set(this.motor.filter.frequency, 170 + speed * 260 + blow * 320);
    set(this.motor.gain.gain, speed > 0.01 ? 0.05 + speed * 0.06 : 0);
    set(this.hiss.filter.frequency, 1300 + blow * 1500);
    set(this.hiss.gain.gain, blow * 0.13);
  }

  private tone(f: number, to: number, at: number, len: number, vol: number, type: OscillatorType = "triangle"): void {
    const ctx = this.ctx;
    if (!ctx) return;
    const t = ctx.currentTime + at;
    const o = new OscillatorNode(ctx, { type, frequency: f });
    const g = new GainNode(ctx, { gain: 0 });
    o.frequency.setValueAtTime(f, t);
    o.frequency.exponentialRampToValueAtTime(to, t + len);
    g.gain.setValueAtTime(0, t);
    g.gain.linearRampToValueAtTime(vol, t + 0.008);
    g.gain.exponentialRampToValueAtTime(0.0008, t + len);
    o.connect(g).connect(this.out);
    o.start(t);
    o.stop(t + len + 0.02);
  }

  private thump(f: number, len: number, vol: number, at = 0): void {
    const ctx = this.ctx;
    if (!ctx) return;
    const t = ctx.currentTime + at;
    const s = new AudioBufferSourceNode(ctx, { buffer: this.noise });
    const lp = new BiquadFilterNode(ctx, { type: "lowpass", frequency: f });
    const g = new GainNode(ctx, { gain: vol });
    g.gain.setValueAtTime(vol, t);
    g.gain.exponentialRampToValueAtTime(0.0008, t + len);
    s.connect(lp).connect(g).connect(this.out);
    s.start(t, Math.random());
    s.stop(t + len);
  }

  private run(notes: number[], step: number, len: number, vol: number): void {
    notes.forEach((n, i) => {
      const f = 440 * 2 ** ((n - 69) / 12);
      this.tone(f, f, i * step, len, vol);
    });
  }

  /** A menu press: a short scrape of snow, never twice quite the same. */
  tick(): void {
    this.thump(2200 + Math.random() * 900, 0.07, 0.3);
    this.tone(190, 120, 0, 0.06, 0.14);
  }

  /** Numbers are `Sound` in crates/client/src/hud.rs. */
  play(n: number): void {
    switch (n) {
      case 1: // found
        return this.run([76, 81], 0.07, 0.22, 0.2);
      case 2: // my zone
        return this.run([67, 71, 74, 79, 83], 0.075, 0.42, 0.24);
      case 3: // someone else's
        return this.run([64, 60], 0.1, 0.22, 0.09);
      case 4: // tier
        this.tone(110, 440, 0, 0.45, 0.2, "sawtooth");
        return this.run([72, 76, 79, 84], 0.08, 0.4, 0.22);
      case 5: // stalled
        this.tone(150, 38, 0, 0.6, 0.35, "sawtooth");
        return this.thump(700, 0.4, 0.5);
      case 6: // buried
        this.thump(320, 0.8, 1.1);
        return this.tone(220, 45, 0.02, 0.9, 0.3);
      case 7: // jammed someone
        this.thump(1200, 0.16, 0.4);
        return this.run([72, 79], 0.07, 0.2, 0.2);
      case 8: // buried someone
        this.thump(420, 0.45, 0.8);
        return this.run([67, 72, 76, 79], 0.07, 0.34, 0.24);
      case 9: // hit
        return this.thump(900, 0.13, 0.5);
      case 10: // over
        return this.run([79, 76, 72, 76, 79, 84], 0.12, 0.5, 0.2);
      case 11: // start
        return this.run([72, 72, 79], 0.14, 0.26, 0.2);
      case 12: // sun
        return this.run([71, 74, 78, 81, 86], 0.11, 0.7, 0.14);
      case 13: // emote
        return this.tone(520, 880, 0, 0.12, 0.12);
      case 14: // my snowball reaching each size, climbing a pentatonic scale
      case 15:
      case 16:
      case 17:
      case 18:
      case 19:
      case 20:
        this.thump(500, 0.09, 0.22);
        return this.run([[67, 69, 72, 74, 76, 79, 81][n - 14] ?? 67], 0, 0.2, 0.15);
      case 21: // a bite out of it
        this.thump(1500, 0.1, 0.25);
        return this.tone(330, 190, 0, 0.16, 0.12);
    }
  }
}
