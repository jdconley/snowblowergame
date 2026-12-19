import { Buf, Info, type Core } from "./core";
import * as S from "./shaders";

const SHADOW = 2048;
const VERTEX = 16;
const INSTANCE = 80;

export class Renderer {
  private readonly gl: WebGL2RenderingContext;
  private readonly programs: Record<"model" | "cast" | "ground" | "wall" | "wallCast" | "snow" | "parts", WebGLProgram>;
  private readonly ubo: WebGLBuffer;
  private readonly models: WebGLBuffer;
  private readonly instances: WebGLBuffer;
  private readonly world: WebGLBuffer;
  private readonly parts: WebGLBuffer;
  private readonly modelVao: WebGLVertexArrayObject;
  private readonly worldVao: WebGLVertexArrayObject;
  private readonly partVao: WebGLVertexArrayObject;
  private readonly emptyVao: WebGLVertexArrayObject;
  private readonly snow: WebGLTexture;
  private readonly shadow: WebGLTexture;
  private readonly shadowFbo: WebGLFramebuffer;
  private readonly ranges: Uint32Array;
  private worldVersion = -1;
  private worldCount = 0;
  private snowWhole = true;
  private scale = Math.min(devicePixelRatio, 2);
  private sharp = this.scale;
  private frames: number[] = [];
  /** Frame time before the last try at drawing less. */
  private paced: number | "settled" | null = null;

  readonly canvas: HTMLCanvasElement;
  private readonly core: Core;

  constructor(canvas: HTMLCanvasElement, core: Core) {
    this.canvas = canvas;
    this.core = core;
    const gl = canvas.getContext("webgl2", { antialias: true, alpha: false, powerPreference: "high-performance" });
    if (!gl) throw new Error("This browser can't draw the game (it needs WebGL 2).");
    this.gl = gl;
    this.programs = {
      model: this.program(S.MODEL_VS, S.MODEL_FS),
      cast: this.program(S.MODEL_VS, S.CAST_FS),
      ground: this.program(S.WORLD_VS, S.GROUND_FS),
      wall: this.program(S.WORLD_VS, S.WALL_FS),
      wallCast: this.program(S.WORLD_VS, S.CAST_FS),
      snow: this.program(S.SNOW_VS, S.SNOW_FS),
      parts: this.program(S.PART_VS, S.PART_FS),
    };
    this.ubo = gl.createBuffer();
    gl.bindBufferBase(gl.UNIFORM_BUFFER, 0, this.ubo);

    this.models = gl.createBuffer();
    this.instances = gl.createBuffer();
    this.world = gl.createBuffer();
    this.parts = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, this.models);
    gl.bufferData(gl.ARRAY_BUFFER, core.u8(Buf.Models), gl.STATIC_DRAW);
    this.ranges = core.u32(Buf.Ranges).slice();

    this.modelVao = gl.createVertexArray();
    gl.bindVertexArray(this.modelVao);
    this.vertexLayout();
    for (let a = 4; a < 9; a++) {
      gl.enableVertexAttribArray(a);
      gl.vertexAttribDivisor(a, 1);
    }
    this.worldVao = gl.createVertexArray();
    gl.bindVertexArray(this.worldVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.world);
    this.vertexLayout();
    this.partVao = gl.createVertexArray();
    gl.bindVertexArray(this.partVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.parts);
    for (let a = 0; a < 2; a++) {
      gl.enableVertexAttribArray(a);
      gl.vertexAttribPointer(a, 4, gl.FLOAT, false, 32, a * 16);
      gl.vertexAttribDivisor(a, 1);
    }
    this.emptyVao = gl.createVertexArray();

    this.snow = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.snow);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, 256, 256);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);

    this.shadow = gl.createTexture();
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, this.shadow);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, SHADOW, SHADOW);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    this.shadowFbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.shadowFbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, this.shadow, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);

    gl.enable(gl.DEPTH_TEST);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  }

  private program(vs: string, fs: string): WebGLProgram {
    const gl = this.gl;
    const p = gl.createProgram();
    for (const [type, src] of [
      [gl.VERTEX_SHADER, vs],
      [gl.FRAGMENT_SHADER, fs],
    ] as const) {
      const s = gl.createShader(type);
      if (!s) throw new Error("The graphics context was lost.");
      gl.shaderSource(s, src);
      gl.compileShader(s);
      gl.attachShader(p, s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS) && !gl.isContextLost()) {
        throw new Error(gl.getShaderInfoLog(s) ?? "A shader didn't compile.");
      }
    }
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS) && !gl.isContextLost()) {
      throw new Error(gl.getProgramInfoLog(p) ?? "A shader didn't link.");
    }
    gl.useProgram(p);
    gl.uniformBlockBinding(p, gl.getUniformBlockIndex(p, "Scene"), 0);
    gl.uniform1i(gl.getUniformLocation(p, "snow"), 0);
    gl.uniform1i(gl.getUniformLocation(p, "shadowMap"), 1);
    gl.uniform1i(gl.getUniformLocation(p, "casting"), fs === S.CAST_FS ? 1 : 0);
    return p;
  }

  private vertexLayout(): void {
    const gl = this.gl;
    for (let a = 0; a < 4; a++) gl.enableVertexAttribArray(a);
    gl.vertexAttribPointer(0, 3, gl.SHORT, false, VERTEX, 0);
    gl.vertexAttribPointer(1, 1, gl.SHORT, false, VERTEX, 6);
    gl.vertexAttribPointer(2, 4, gl.BYTE, true, VERTEX, 8);
    gl.vertexAttribPointer(3, 4, gl.UNSIGNED_BYTE, true, VERTEX, 12);
  }

  resize(): void {
    const w = Math.max(1, Math.round(innerWidth * this.scale));
    const h = Math.max(1, Math.round(innerHeight * this.scale));
    if (this.canvas.width !== w || this.canvas.height !== h) {
      this.canvas.width = w;
      this.canvas.height = h;
    }
    this.core.viewport(innerWidth, innerHeight);
  }

  /**
   * Draws fewer pixels on machines that can't keep up. A display that's merely capped (low-power mode runs
   * at 30) won't speed up for it, so if one try doesn't help, the sharpness comes back for good.
   */
  pace(ms: number): void {
    if (this.paced === "settled") return;
    this.frames.push(ms);
    if (this.frames.length < 90) return;
    const mid = this.frames.sort((a, b) => a - b)[45] ?? 0;
    this.frames = [];
    if (this.paced !== null && mid > this.paced * 0.88) {
      this.scale = this.sharp;
      this.paced = "settled";
      this.resize();
    } else if (mid > 24 && this.scale > 1) {
      this.paced = mid;
      this.sharp = this.scale;
      this.scale = Math.max(1, this.scale * 0.75);
      this.resize();
    } else this.paced = null;
  }

  draw(): void {
    const { gl, core } = this;
    const info = core.u32(Buf.Info);
    const at = (i: Info): number => info[i] ?? 0;

    gl.bindBuffer(gl.UNIFORM_BUFFER, this.ubo);
    gl.bufferData(gl.UNIFORM_BUFFER, core.f32(Buf.Uniforms), gl.DYNAMIC_DRAW);

    if (at(Info.World) !== this.worldVersion) {
      this.worldVersion = at(Info.World);
      const bytes = core.u8(Buf.World);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.world);
      gl.bufferData(gl.ARRAY_BUFFER, bytes, gl.STATIC_DRAW);
      this.worldCount = bytes.length / VERTEX;
      this.snowWhole = true;
    }

    const [from, to] = this.snowWhole ? [0, 256] : [at(Info.SnowFrom), at(Info.SnowTo)];
    this.snowWhole = false;
    gl.activeTexture(gl.TEXTURE0);
    if (to > from) {
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, from, 256, to - from, gl.RGBA, gl.UNSIGNED_BYTE, core.u8(Buf.Snow), from * 1024);
    }

    gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
    gl.bufferData(gl.ARRAY_BUFFER, core.f32(Buf.Instances), gl.DYNAMIC_DRAW);
    const particles = core.f32(Buf.Particles);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.parts);
    gl.bufferData(gl.ARRAY_BUFFER, particles, gl.DYNAMIC_DRAW);
    const batches = core.u32(Buf.Batches).slice();

    // Shadows.
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.shadowFbo);
    gl.viewport(0, 0, SHADOW, SHADOW);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    const ground = at(Info.Ground);
    this.wallPass(this.programs.wallCast, ground);
    const aim = at(Info.Aim);
    this.modelPass(this.programs.cast, batches, (m) => m !== aim);

    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindTexture(gl.TEXTURE_2D, this.shadow);
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(0.87, 0.91, 0.96, 1);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);

    // The ground is layers of paint on one plane, so order decides and depth stays out of it.
    gl.depthFunc(gl.ALWAYS);
    gl.useProgram(this.programs.ground);
    gl.bindVertexArray(this.worldVao);
    gl.drawArrays(gl.TRIANGLES, 0, ground);
    gl.depthFunc(gl.LEQUAL);

    this.wallPass(this.programs.wall, ground);
    this.modelPass(this.programs.model, batches, (m) => m !== aim);

    gl.useProgram(this.programs.snow);
    gl.bindVertexArray(this.emptyVao);
    gl.drawArrays(gl.TRIANGLES, 0, at(Info.Cols) * at(Info.Rows) * 6);

    gl.depthMask(false);
    gl.depthFunc(gl.ALWAYS);
    this.modelPass(this.programs.model, batches, (m) => m === aim);
    gl.depthFunc(gl.LEQUAL);

    gl.enable(gl.BLEND);
    gl.useProgram(this.programs.parts);
    gl.bindVertexArray(this.partVao);
    gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, particles.length / 8);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }

  private wallPass(p: WebGLProgram, ground: number): void {
    this.gl.useProgram(p);
    this.gl.bindVertexArray(this.worldVao);
    this.gl.drawArrays(this.gl.TRIANGLES, ground, this.worldCount - ground);
  }

  private modelPass(p: WebGLProgram, batches: Uint32Array, only: (model: number) => boolean): void {
    const gl = this.gl;
    gl.useProgram(p);
    gl.bindVertexArray(this.modelVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
    for (let b = 0; b < batches.length; b += 3) {
      const [model = 0, start = 0, count = 0] = batches.subarray(b, b + 3);
      if (!only(model)) continue;
      for (let a = 0; a < 5; a++) gl.vertexAttribPointer(4 + a, 4, gl.FLOAT, false, INSTANCE, start * INSTANCE + a * 16);
      gl.drawArraysInstanced(gl.TRIANGLES, this.ranges[model * 2] ?? 0, this.ranges[model * 2 + 1] ?? 0, count);
    }
  }
}
