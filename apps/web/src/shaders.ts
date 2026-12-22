// The iOS app draws with the same maths: apps/ios/App/Shaders.msl. Change both together.

const COMMON = `#version 300 es
precision highp float;
precision highp int;
layout(std140) uniform Scene {
  mat4 viewProj;
  mat4 lightProj;
  vec4 eye;    // xyz, time
  vec4 sun;    // direction, warmth
  vec4 patchy; // x0, z0, step, columns
  vec4 focus;  // whoever's being followed: x, z; projection scale x and y
  vec4 zones[16]; // rgb, state + progress
  vec4 slots[16]; // rgb, 1 if me
};
const float WORLD = 128.0;
const float PILE = 1.5;
`;

const LIGHT = `
uniform highp sampler2DShadow shadowMap;
in highp vec4 vShadow;
float shade() {
  vec3 p = vShadow.xyz / vShadow.w * 0.5 + 0.5;
  if (p.x < 0.0 || p.y < 0.0 || p.x > 1.0 || p.y > 1.0) return 1.0;
  float t = 1.0 / float(textureSize(shadowMap, 0).x);
  p.z -= 0.0012;
  return (texture(shadowMap, p + vec3(-t, -t, 0.0)) + texture(shadowMap, p + vec3(t, -t, 0.0)) +
          texture(shadowMap, p + vec3(-t, t, 0.0)) + texture(shadowMap, p + vec3(t, t, 0.0))) * 0.25;
}
vec3 lit(vec3 albedo, vec3 n, float s) {
  float d = max(dot(n, sun.xyz), 0.0) * s;
  vec3 sky = mix(vec3(0.45, 0.58, 0.79), vec3(0.58, 0.62, 0.70), sun.w);
  vec3 low = vec3(0.46, 0.50, 0.66);
  vec3 key = mix(vec3(0.73, 0.66, 0.51), vec3(0.86, 0.68, 0.38), sun.w);
  vec3 c = albedo * (mix(low, sky, n.y * 0.5 + 0.5) + key * d);
  // Highlights roll off instead of clipping, so white roofs keep their shape.
  vec3 over = max(c - 0.78, 0.0);
  return min(c, 0.78) + over / (1.0 + over * 3.2);
}
`;

// What's painted on the ground and over the snow: whose ground it is, and zone borders.
const FIELD = `
uniform highp sampler2D snow;
ivec4 cell(ivec2 c) {
  return ivec4(texelFetch(snow, clamp(c, ivec2(0), ivec2(255)), 0) * 255.0 + 0.5);
}
int zoneAt(ivec2 c) { return cell(c).a & 15; }
// Past a zone's edge. Things standing in a zone don't count as edges.
bool outside(ivec2 c, int z) {
  int a = cell(c).a;
  return a < 128 && (a & 15) != z;
}
// Slot colours around a point, blended between cells so nothing shows the grid: rgb times weight, weight;
// and how fresh the snow is.
vec4 paint(vec2 at, out float fresh) {
  vec2 g = at * 2.0 - 0.5;
  ivec2 b = ivec2(floor(g));
  vec2 f = smoothstep(0.0, 1.0, fract(g));
  vec4 sum = vec4(0.0);
  fresh = 0.0;
  for (int i = 0; i < 4; i++) {
    ivec2 o = ivec2(i & 1, i >> 1);
    float w = (o.x == 1 ? f.x : 1.0 - f.x) * (o.y == 1 ? f.y : 1.0 - f.y);
    ivec4 t = cell(b + o);
    if (t.g > 0) sum += vec4(slots[t.g].rgb, 1.0) * w;
    fresh += float(t.b) / 255.0 * w;
  }
  return sum;
}
// A line along the edge of a found or finished zone.
vec4 border(vec2 at) {
  ivec2 c = ivec2(floor(at * 2.0));
  int z = zoneAt(c);
  vec2 f = fract(at * 2.0);
  vec4 own = zones[z];
  if (z == 0 || own.a < 1.0) return vec4(0.0);
  float d = 1.0;
  if (outside(c + ivec2(1, 0), z)) d = min(d, 1.0 - f.x);
  if (outside(c - ivec2(1, 0), z)) d = min(d, f.x);
  if (outside(c + ivec2(0, 1), z)) d = min(d, 1.0 - f.y);
  if (outside(c - ivec2(0, 1), z)) d = min(d, f.y);
  if (d >= 0.98) return vec4(0.0);
  bool gold = own.a >= 3.0;
  bool claimed = !gold && own.a >= 2.0;
  float band = fract((at.x + at.y) * 0.85 - eye.w * 0.48);
  vec3 stripe = mix(vec3(0.08, 0.18, 0.31), vec3(1.0, 0.8, 0.09), smoothstep(0.26, 0.31, band));
  vec3 base = gold ? stripe : claimed ? own.rgb : vec3(0.02, 0.72, 0.99);
  // A white keyline and a sweep in the leading player's colour as the zone fills.
  float pulse = smoothstep(0.65, 0.95, fract(own.a)) * (0.55 + 0.45 * sin(eye.w * 5.0));
  vec3 trim = claimed || gold ? vec3(1.0) : mix(vec3(1.0), own.rgb, pulse);
  float width = gold ? 0.65 : 0.43;
  vec3 col = mix(base, trim, smoothstep(width - 0.06, width + 0.06, d));
  return vec4(col, 1.0 - smoothstep(width + 0.12, width + 0.28, d));
}
`;

export const MODEL_VS = `${COMMON}
layout(location = 0) in vec3 aPos;
layout(location = 1) in float aPart;
layout(location = 2) in vec4 aNormal; // w: tinted
layout(location = 3) in vec4 aColour; // w: glow
layout(location = 4) in vec4 iA; // x, y, z, heading
layout(location = 5) in vec4 iB; // scale, chute angle
layout(location = 6) in vec4 iC; // tint, auger angle
layout(location = 7) in vec4 iD; // flash, marker, flame, packed accent RGB
layout(location = 8) in vec4 iE; // chute x, -, auger x, auger y
uniform bool casting;
out vec3 vNormal;
out vec3 vWorld;
out vec4 vColour;
out vec2 vLook;
out highp vec4 vShadow;
vec3 spin(vec3 p, float a) {
  float s = sin(a), c = cos(a);
  return vec3(p.x * c - p.z * s, p.y, p.x * s + p.z * c);
}
void main() {
  vec3 p = aPos / 128.0;
  vec3 n = aNormal.xyz;
  int part = int(aPart + 0.5);
  if (part == 1) {
    p = spin(p - vec3(iE.x, 0.0, 0.0), iB.w) + vec3(iE.x, 0.0, 0.0);
    n = spin(n, iB.w);
  } else if (part == 2) {
    float s = sin(-iC.w), c = cos(iC.w);
    vec2 q = p.xy - iE.zw;
    p.xy = vec2(q.x * c - q.y * s, q.x * s + q.y * c) + iE.zw;
    n.xy = vec2(n.x * c - n.y * s, n.x * s + n.y * c);
  } else if (part == 3) {
    p.y += sin(eye.w * 13.0 + iA.x) * 0.018;
  } else if (part == 4) {
    float w = sin(eye.w * 9.0 + p.x * 5.0 + iA.x) * 0.5 + sin(eye.w * 14.0 + p.z * 6.0) * 0.5;
    p.y = 0.2 + (p.y - 0.2) * iD.z * (1.0 + 0.2 * w);
    p.xz += w * 0.1 * p.y;
  }
  vec3 world = spin(p * iB.xyz, iA.w) + iA.xyz;
  vWorld = world;
  vNormal = spin(n / iB.xyz, iA.w);
  uint accentRGB = uint(iD.w);
  vec3 accent = vec3((accentRGB >> 16) & 255u, (accentRGB >> 8) & 255u, accentRGB & 255u) / 255.0;
  vec3 tint = aNormal.w < -0.5 ? accent : aNormal.w > 0.5 ? iC.rgb : vec3(1.0);
  vColour = vec4(aColour.rgb * tint, aColour.w);
  vLook = iD.xy;
  vShadow = lightProj * vec4(world, 1.0);
  gl_Position = casting ? vShadow : viewProj * vec4(world, 1.0);
}`;

// Anything tall goes see-through where it would hide the machine being followed: above `low`, fully open within
// `near` of the line of sight and solid again by `wide`.
const OPENING = `
bool opened(vec3 world, float low, float near, float wide) {
  vec3 to = vec3(focus.x, 0.8, focus.y) - eye.xyz;
  float far = length(to);
  vec3 ray = to / far;
  float along = dot(world - eye.xyz, ray);
  if (along > far - 0.6 || world.y < low) return false;
  float open = 1.0 - smoothstep(near, wide, length(world - eye.xyz - ray * along));
  ivec2 q = ivec2(gl_FragCoord.xy) & 3;
  const float bayer[16] = float[16](0.03, 0.53, 0.16, 0.66, 0.78, 0.28, 0.91, 0.41, 0.22, 0.72, 0.09, 0.59, 0.97, 0.47, 0.84, 0.34);
  return bayer[q.y * 4 + q.x] < open;
}`;

export const MODEL_FS = `${COMMON}${LIGHT}${OPENING}
in vec3 vNormal;
in vec4 vColour;
in vec3 vWorld;
in vec2 vLook;
out vec4 frag;
void main() {
  // Scenery fades over the player. Machines and markers remain solid.
  if (vLook.y < 1.5 && opened(vWorld, 1.9, 1.5, 2.6)) discard;
  vec3 n = normalize(vNormal);
  vec3 c = lit(vColour.rgb, n, shade());
  c = mix(c, vColour.rgb * 1.08, vColour.a);
  c = mix(c, vec3(1.0), clamp(vLook.x, 0.0, 1.0) * 0.7);
  frag = vec4(c, 1.0);
}`;

export const WALL_FS = `${COMMON}${LIGHT}${OPENING}
in vec3 vNormal;
in vec4 vColour;
in vec3 vWorld;
out vec4 frag;
void main() {
  if (opened(vWorld, 0.15, 2.2, 3.8)) discard;
  vec3 c = mix(lit(vColour.rgb, normalize(vNormal), shade()), vColour.rgb * 1.08, vColour.a);
  frag = vec4(c, 1.0);
}`;

export const CAST_FS = `#version 300 es
precision mediump float;
in vec2 vLook;
void main() { if (vLook.y < 0.1) discard; }`;

// The ground and the buildings: world-space vertices.
export const WORLD_VS = `${COMMON}
layout(location = 0) in vec3 aPos;
layout(location = 2) in vec4 aNormal;
layout(location = 3) in vec4 aColour;
uniform bool casting;
out vec3 vNormal;
out vec4 vColour;
out vec3 vWorld;
out vec2 vLook;
out highp vec4 vShadow;
void main() {
  vWorld = aPos / 128.0;
  vNormal = aNormal.xyz;
  vColour = aColour;
  vLook = vec2(0.0, 1.0);
  vShadow = lightProj * vec4(vWorld, 1.0);
  gl_Position = casting ? vShadow : viewProj * vec4(vWorld, 1.0);
}`;

export const GROUND_FS = `${COMMON}${LIGHT}${FIELD}
in vec3 vNormal;
in vec4 vColour;
in vec3 vWorld;
out vec4 frag;
void main() {
  vec3 c = vColour.rgb;
  // Whose ground this is, blended between cells so paths have soft edges.
  float fresh;
  vec4 p = paint(vWorld.xz, fresh);
  if (p.a > 0.0) c = mix(c, p.rgb / p.a, p.a * 0.72);
  int z = zoneAt(ivec2(floor(vWorld.xz * 2.0)));
  vec4 zone = zones[z];
  if (z > 0 && zone.a >= 2.0 && zone.a < 3.0) {
    float wave = 0.5 + 0.5 * sin(eye.w * 2.2 - (vWorld.x + vWorld.z) * 0.9);
    c = mix(c, zone.rgb, 0.73) + zone.rgb * wave * 0.15;
  }
  vec4 line = border(vWorld.xz);
  c = mix(c, line.rgb, line.a * 0.9);
  // Floors under buildings stay light, so a machine behind one reads through it.
  float sun = cell(ivec2(floor(vWorld.xz * 2.0))).a >= 128 ? max(shade(), 0.75) : shade();
  frag = vec4(lit(c, vec3(0.0, 1.0, 0.0), sun), 1.0);
}`;

export const SNOW_VS = `${COMMON}
uniform highp sampler2D snow;
out vec3 vWorld;
out highp vec4 vShadow;
void main() {
  int k = gl_VertexID % 6, q = gl_VertexID / 6, cols = int(patchy.w);
  ivec2 corner = ivec2(k == 1 || k == 4 || k == 5, k == 2 || k == 3 || k == 5);
  vec2 at = patchy.xy + vec2(ivec2(q % cols, q / cols) + corner) * patchy.z;
  float h = textureLod(snow, at / WORLD, 0.0).r * PILE;
  vWorld = vec3(at.x, h, at.y);
  vShadow = lightProj * vec4(vWorld, 1.0);
  gl_Position = viewProj * vec4(vWorld, 1.0);
}`;

export const SNOW_FS = `${COMMON}${LIGHT}${FIELD}
in vec3 vWorld;
out vec4 frag;
float hash(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
float depth(vec2 at) { return texture(snow, at / WORLD).r * PILE; }
// Four taps, so the grid underneath doesn't show.
float soft(vec2 at, float o) {
  return (depth(at + vec2(o, o)) + depth(at + vec2(-o, o)) + depth(at + vec2(o, -o)) + depth(at + vec2(-o, -o))) * 0.25;
}
void main() {
  vec2 at = vWorld.xz;
  float lump = noise(at * 2.3) * 0.6 + noise(at * 6.1) * 0.4;
  float h = soft(at, 0.27);
  if (h + (lump - 0.5) * 0.07 < 0.075) discard;
  const float e = 0.45;
  vec2 slope = vec2(soft(at + vec2(e, 0), 0.5) - soft(at - vec2(e, 0), 0.5), soft(at + vec2(0, e), 0.5) - soft(at - vec2(0, e), 0.5)) / (2.0 * e);
  slope += vec2(noise(at * 3.1) - noise(at * 3.1 + vec2(0.7, 0)), noise(at * 3.1 + 9.0) - noise(at * 3.1 + vec2(9.0, 9.7))) * 0.2;
  vec3 n = normalize(vec3(-slope.x, 1.0, -slope.y));
  ivec4 t = cell(ivec2(floor(at * 2.0)));
  vec3 c = vec3(0.855, 0.92, 1.0);
  // Thrown snow carries a hint of whoever threw it, and sparkles while it's fresh.
  float fresh;
  vec4 p = paint(at, fresh);
  if (p.a > 0.0) c = mix(c, p.rgb / p.a, p.a * (0.07 + 0.48 * fresh));
  float bank = clamp((depth(at) - h) * 2.2 + 0.5, 0.0, 1.0);
  c *= mix(0.86, 1.05, bank);
  vec3 col = lit(c, n, shade());
  float spark = step(0.995, hash(floor(at * 22.0))) * (0.5 + 0.5 * sin(eye.w * 5.0 + hash(floor(at * 22.0) + 3.0) * 40.0));
  col += spark * (0.18 + fresh * 0.7);
  vec4 line = border(at);
  col = mix(col, line.rgb, line.a * 0.85);
  int z = t.a & 15;
  if (z > 0 && zones[z].a >= 3.0) {
    float glint = smoothstep(0.82, 1.0, sin((at.x + at.y) * 0.9 - eye.w * 2.0));
    col = mix(col, vec3(1.0, 0.77, 0.16), 0.22 + glint * 0.13);
  } else if (z > 0 && zones[z].a >= 1.0) {
    col = mix(col, vec3(0.25, 0.85, 1.0), 0.11);
  }
  frag = vec4(col, 1.0);
}`;

export const PART_VS = `${COMMON}
layout(location = 0) in vec4 iPos; // xyz, size
layout(location = 1) in vec4 iColour;
out vec4 vColour;
out vec2 vAt;
void main() {
  vAt = vec2(gl_VertexID == 1 || gl_VertexID > 3, gl_VertexID == 2 || gl_VertexID == 3 || gl_VertexID == 5) * 2.0 - 1.0;
  vColour = iColour;
  if (iPos.w < 0.0) vColour.a = -vColour.a;
  gl_Position = viewProj * vec4(iPos.xyz, 1.0);
  gl_Position.xy += vAt * abs(iPos.w) * focus.zw;
}`;

export const PART_FS = `${COMMON}
in vec4 vColour;
in vec2 vAt;
out vec4 frag;
void main() {
  float r = dot(vAt, vAt);
  if (r > 1.0) discard;
  vec3 c = vColour.rgb * mix(0.84, 1.0, vAt.y * 0.5 + 0.5);
  // Four-point glints share the same particle buffer and draw call as powder.
  float mask = 1.0 - smoothstep(0.45, 1.0, r);
  if (vColour.a < 0.0) {
    vec2 q = abs(vAt);
    mask = 1.0 - smoothstep(0.78, 1.0, q.x + q.y + 4.0 * q.x * q.y);
    c = mix(vColour.rgb, vec3(1.0), 0.65 * (1.0 - smoothstep(0.0, 0.1, r)));
  }
  float a = abs(vColour.a) * mask;
  frag = vec4(c * a, a);
}`;
