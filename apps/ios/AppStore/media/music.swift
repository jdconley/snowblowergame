// swift music.swift <out.f32>: the preview's music, 28.5 s at 120 BPM in G, the key of the game's zone jingle.
import Foundation
let SR = 48000.0, T = 28.5, N = Int(T * SR), beat = 0.5
var L = [Float](repeating: 0, count: N), R = L
var seed: UInt64 = 7
func noise() -> Double { seed = seed &* 6364136223846793005 &+ 1442695040888963407; return Double(Int64(bitPattern: seed) >> 32) / 2147483648 }
func hz(_ n: Double) -> Double { 440 * pow(2, (n - 69) / 12) }
func put(_ t: Double, _ len: Double, _ pan: Double = 0, _ f: (Double) -> Double) {
  let a = Int(t * SR), n = Int(len * SR)
  for i in 0..<n where a + i < N && a + i >= 0 { let v = f(Double(i) / SR); L[a+i] += Float(v * (1 - max(0, pan))); R[a+i] += Float(v * (1 + min(0, pan))) }
}
func kick(_ t: Double, _ v: Double = 0.85) { var p = 0.0; put(t, 0.32) { x in p += (46 + 130 * exp(-x * 38)) / SR; return v * sin(2 * .pi * p) * exp(-x * 9) + 0.25 * v * noise() * exp(-x * 400) } }
func snare(_ t: Double, _ v: Double = 0.42) { var lp = 0.0; put(t, 0.25) { x in let n = noise(); lp += 0.25 * (n - lp); return v * ((n - lp) * exp(-x * 17) + 0.6 * sin(2 * .pi * 195 * x) * exp(-x * 26)) } }
func hat(_ t: Double, _ v: Double, _ d: Double = 60) { var lp = 0.0; put(t, 0.2, 0.25) { x in let n = noise(); lp += 0.75 * (n - lp); return v * (n - lp) * exp(-x * d) } }
func crash(_ t: Double, _ v: Double = 0.3) { var lp = 0.0; put(t, 2.4, -0.2) { x in let n = noise(); lp += 0.55 * (n - lp); return v * (n - lp) * exp(-x * 2) } }
func osc(_ f: Double, _ w: Int) -> (Double) -> Double { var p = 0.0; return { _ in p += f / SR; p -= floor(p); return w == 0 ? 2 * p - 1 : w == 1 ? (p < 0.25 ? 1 : -0.34) : (p < 0.5 ? 1 : -1) } }
func bass(_ t: Double, _ n: Double, _ len: Double, _ v: Double = 0.34) { let a = osc(hz(n), 0), b = osc(hz(n - 12), 2); var y = 0.0
  put(t, len) { x in y += (0.05 + 0.16 * exp(-x * 14)) * (a(x) + 0.5 * b(x) - y); return v * y * min(1, x * 300) * min(1, (len - x) * 80) } }
func pluck(_ t: Double, _ n: Double, _ v: Double, _ pan: Double, _ d: Double = 11) { let a = osc(hz(n), 1); var y = 0.0
  for (dt, g, p) in [(0.0, 1.0, pan), (0.375, 0.35, -pan)] { put(t + dt, 0.5, p) { x in y += 0.35 * (a(x) - y); return v * g * y * exp(-x * d) * min(1, x * 500) } } }
func lead(_ t: Double, _ n: Double, _ len: Double, _ v: Double = 0.15) { let a = osc(hz(n), 0), b = osc(hz(n) * 1.006, 0), c = osc(hz(n) * 0.5, 2); var y = 0.0
  put(t, len + 0.15) { x in y += 0.3 * (a(x) + b(x) + 0.6 * c(x) - y); return v * y * min(1, x * 150) * (x < len ? 1 : max(0, 1 - (x - len) / 0.15)) } }
let chords: [[Double]] = [[55, 59, 62, 67], [52, 55, 59, 64], [48, 55, 60, 64], [50, 57, 62, 66]]
for b in 0..<52 {
  let t = Double(b) * beat, c = chords[(b / 4) % 4], low = t >= 3 && t < 5, win = t >= 23
  if !low { kick(t); if t >= 19 && t < 23 { kick(t + 0.375, 0.6) } }
  if b % 2 == 1 && !low { snare(t) }
  if t >= 18.5 && t < 19 || t >= 12.5 && t < 13 { for k in 0..<4 { snare(t + Double(k) * 0.125, 0.18 + 0.07 * Double(k)) } }
  for k in 0..<4 where !win || k % 2 == 0 { hat(t + Double(k) * 0.125, k == 2 ? 0.26 : 0.12, k == 2 ? 26 : 70) }
  if !low { for k in 0..<2 { bass(t + Double(k) * 0.25, c[0] - 12 + (k == 1 && b % 4 == 3 ? 12 : 0), 0.2) } } else { bass(t, c[0] - 12, 0.4, 0.22) }
  for k in 0..<4 { let n = c[[0, 2, 3, 1][k]] + 12 + (k == 2 && b % 2 == 1 ? 12 : 0); pluck(t + Double(k) * 0.125, n, low ? 0.2 : 0.13, k % 2 == 0 ? -0.5 : 0.5) }
}
// The tune: (beat, note, beats). It plays at the start, when rivals get buried, and through the finish.
let tune: [(Double, Double, Double)] = [(0, 74, 0.75), (0.75, 71, 0.25), (1, 74, 0.5), (1.5, 79, 1), (2.5, 78, 0.5), (3, 76, 0.5), (3.5, 74, 0.5), (4, 71, 0.75), (4.75, 74, 1.2)]
for s in [0.0, 26] { for n in tune { lead((s + n.0) * beat, n.1, n.2 * beat * 0.9) } }
for n in [(32.0, 76.0, 0.75), (32.75, 74, 0.25), (33, 76, 0.5), (33.5, 79, 1), (34.5, 76, 0.5), (35, 74, 1), (36, 78, 0.75), (36.75, 81, 1.1)] { lead(n.0 * beat, n.1, n.2 * beat * 0.9) }
for n in [(38.0, 79.0, 0.5), (38.5, 79, 0.5), (39, 81, 0.5), (39.5, 83, 1), (40.5, 81, 0.5), (41, 79, 0.9), (42, 76, 0.5), (42.5, 79, 0.5), (43, 81, 0.5), (43.5, 83, 0.5), (44, 86, 1.8)] { lead(n.0 * beat, n.1, n.2 * beat * 0.9) }
for n in [(46.0, 74.0, 0.5), (46.5, 79, 0.5), (47, 83, 0.5), (47.5, 86, 1.5), (49, 84, 0.5), (49.5, 83, 0.5), (50, 81, 1), (51, 78, 0.9)] { lead(n.0 * beat, n.1, n.2 * beat * 0.9) }
for t in [0.0, 5, 13, 19, 23, 26] { crash(t, t == 26 ? 0.4 : 0.26) }
kick(26, 1); snare(26, 0.4)
for (n, p) in [(43.0, 0.0), (55, -0.3), (59, 0.3), (62, -0.4), (67, 0.4), (71, 0), (79, 0.2)] { let a = osc(hz(n), 0), b = osc(hz(n) * 1.005, 0); var y = 0.0
  put(26, 2.5, p) { x in y += (0.06 + 0.3 * exp(-x * 2)) * (a(x) + b(x) - y); return 0.13 * y * exp(-x * 1.3) * min(1, x * 300) } }
var out = Data(capacity: N * 8)
for i in 0..<N { for v in [L[i], R[i]] { var s = tanh(v * 1.1); withUnsafeBytes(of: &s) { out.append(contentsOf: $0) } } }
try! out.write(to: URL(fileURLWithPath: CommandLine.arguments[1]))
