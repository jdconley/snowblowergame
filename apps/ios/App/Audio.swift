import AVFoundation
import UIKit

/// Every sound is made here; there are no files. The one-shots are written out once at launch and the engine
/// runs live, following the machine.
final class Audio {
    /// What the engine should sound like. Written by the game, read by the audio thread; a torn read is a
    /// moment's wrong pitch.
    private nonisolated final class Motor: @unchecked Sendable {
        let want = UnsafeMutablePointer<Float>.allocate(capacity: 4)
        private var now: (pitch: Float, gain: Float, hiss: Float, cut: Float) = (40, 0, 0, 0.05)
        private var phase: Float = 0, low: Float = 0, band: Float = 0, last: Float = 0
        private var seed: UInt32 = 1

        init() { want.initialize(repeating: 0, count: 4) }

        func fill(_ out: UnsafeMutablePointer<Float>, _ n: Int, _ rate: Float) {
            let (speed, blow, tier, jam) = (want[0], want[1], want[2], want[3])
            let on: Float = speed > 0.01 ? 1 : 0
            let k: Float = 1 / (0.06 * rate)
            for i in 0 ..< n {
                now.pitch += ((62 - tier * 20) * (0.65 + speed * 0.75) * (1 - blow * 0.14 - jam * 0.25) - now.pitch) * k
                now.gain += (on * (0.10 + speed * 0.10) - now.gain) * k
                now.hiss += (blow * 0.16 - now.hiss) * k
                now.cut += ((170 + speed * 260 + blow * 320) * 6.28 / rate - now.cut) * k
                phase += now.pitch / 2 / rate
                if phase >= 1 { phase -= 1 }
                // A saw, and a square an octave down, through a low-pass.
                let saw = (phase * 2).truncatingRemainder(dividingBy: 1) * 2 - 1
                low += (saw + (phase < 0.5 ? 0.8 : -0.8) - low) * now.cut
                seed = seed &* 1_664_525 &+ 1_013_904_223
                let noise = Float(Int32(bitPattern: seed)) / 2_147_483_648
                band += (noise - band) * 0.22
                let hiss = band - last
                last += (band - last) * 0.1
                out[i] = low * now.gain + hiss * now.hiss
            }
        }
    }

    var on = true { didSet { engine.mainMixerNode.outputVolume = on ? 0.8 : 0 } }
    var running = false { didSet { if running != oldValue { running ? start() : engine.pause() } } }

    private let engine = AVAudioEngine()
    private let motor = Motor()
    private var voices: [AVAudioPlayerNode] = []
    private var next = 0
    private var shots: [Int: AVAudioPCMBuffer] = [:]
    private static let rate = 44100.0

    init() {
        guard let mono = AVAudioFormat(standardFormatWithSampleRate: Self.rate, channels: 1) else { return }
        addMotor(mono)
        for _ in 0 ..< 6 {
            let v = AVAudioPlayerNode()
            engine.attach(v)
            engine.connect(v, to: engine.mainMixerNode, format: mono)
            voices.append(v)
        }
        for n in 1 ... 21 { shots[n] = Self.render(n, mono) }
        NotificationCenter.default.addObserver(forName: .AVAudioEngineConfigurationChange, object: engine, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { if self?.running == true { self?.start() } }
        }
    }

    private func addMotor(_ mono: AVAudioFormat) {
        let node = Self.sourceNode(motor, mono)
        engine.attach(node)
        engine.connect(node, to: engine.mainMixerNode, format: mono)
    }
    /// Off the main actor, because its block runs on the audio thread.
    private nonisolated static func sourceNode(_ motor: Motor, _ mono: AVAudioFormat) -> AVAudioSourceNode {
        let rate = Float(mono.sampleRate)
        return AVAudioSourceNode(format: mono) { _, _, frames, list in
            for b in UnsafeMutableAudioBufferListPointer(list) {
                if let p = b.mData?.assumingMemoryBound(to: Float.self) { motor.fill(p, Int(frames), rate) }
            }
            return noErr
        }
    }

    private func start() {
        #if DEBUG
        if engine.isInManualRenderingMode {
            guard (try? engine.start()) != nil else { return }
            return voices.forEach { $0.play() }
        }
        #endif
        // Plays along with music and minds the silent switch.
        try? AVAudioSession.sharedInstance().setCategory(.ambient)
        try? AVAudioSession.sharedInstance().setActive(true)
        guard (try? engine.start()) != nil else { return }
        voices.forEach { $0.play() }
    }

    #if DEBUG
    /// Makes sound only when `render` asks, and none of it out loud.
    func renderByHand() {
        guard let stereo = AVAudioFormat(standardFormatWithSampleRate: Self.rate, channels: 2) else { return }
        try? engine.enableManualRenderingMode(.offline, format: stereo, maximumFrameCount: 4096)
    }
    /// The next `dt` seconds, as interleaved stereo floats at 44.1 kHz.
    func render(_ dt: Double) -> Data {
        owed += dt * Self.rate
        var out: [Float] = []
        while owed >= 1, engine.isRunning {
            let n = AVAudioFrameCount(min(owed, 4096))
            guard let b = AVAudioPCMBuffer(pcmFormat: engine.manualRenderingFormat, frameCapacity: n),
                  (try? engine.renderOffline(n, to: b)) == .success, let c = b.floatChannelData else { break }
            for i in 0 ..< Int(b.frameLength) { out += [c[0][i], c[1][i]] }
            owed -= Double(n)
        }
        return out.withUnsafeBytes { Data($0) }
    }
    private var owed = 0.0
    #endif

    /// My machine: speed, spray, tier and jam, each 0..1.
    func engine(speed: Float, blow: Float, tier: Float, jam: Float) {
        (motor.want[0], motor.want[1], motor.want[2], motor.want[3]) = (speed, blow, tier, jam)
    }

    /// Numbers are `Sound` in crates/client/src/hud.rs.
    func play(_ n: Int) {
        guard engine.isRunning, on, let b = shots[n] else { return }
        voices[next].scheduleBuffer(b, at: nil, options: .interrupts)
        next = (next + 1) % voices.count
    }

    private enum Part {
        /// From and to hertz, start, length, loudness; buzzy or soft.
        case tone(Double, Double, Double, Double, Double, saw: Bool)
        /// Low-pass hertz, length, loudness.
        case thump(Double, Double, Double)

        /// Seconds until it's over.
        var end: Double {
            switch self {
            case let .tone(_, _, at, length, _, _): at + length
            case let .thump(_, length, _): length
            }
        }
    }
    private static func run(_ notes: [Int], _ step: Double, _ len: Double, _ vol: Double) -> [Part] {
        notes.enumerated().map { i, n in
            let f = 440 * pow(2, Double(n - 69) / 12)
            return .tone(f, f, Double(i) * step, len, vol, saw: false)
        }
    }
    private static func parts(_ n: Int) -> [Part] {
        switch n {
        case 1: run([76, 81], 0.07, 0.22, 0.2) // found
        case 2: run([67, 71, 74, 79, 83], 0.075, 0.42, 0.24) // my zone
        case 3: run([64, 60], 0.1, 0.22, 0.09) // someone else's
        case 4: [.tone(110, 440, 0, 0.45, 0.2, saw: true)] + run([72, 76, 79, 84], 0.08, 0.4, 0.22) // tier
        case 5: [.tone(150, 38, 0, 0.6, 0.35, saw: true), .thump(700, 0.4, 0.5)] // stalled
        case 6: [.thump(320, 0.8, 1), .tone(220, 45, 0.02, 0.9, 0.3, saw: false)] // buried
        case 7: [.thump(1200, 0.16, 0.4)] + run([72, 79], 0.07, 0.2, 0.2) // jammed someone
        case 8: [.thump(420, 0.45, 0.8)] + run([67, 72, 76, 79], 0.07, 0.34, 0.24) // buried someone
        case 9: [.thump(900, 0.13, 0.5)] // hit
        case 10: run([79, 76, 72, 76, 79, 84], 0.12, 0.5, 0.2) // over
        case 11: run([72, 72, 79], 0.14, 0.26, 0.2) // start
        case 12: run([71, 74, 78, 81, 86], 0.11, 0.7, 0.14) // sun
        // My snowball reaching each size, climbing a pentatonic scale.
        case 14 ... 20: [.thump(500, 0.09, 0.22)] + run([[67, 69, 72, 74, 76, 79, 81][n - 14]], 0, 0.2, 0.15)
        case 21: [.thump(1500, 0.1, 0.25), .tone(330, 190, 0, 0.16, 0.12, saw: false)] // a bite out of it
        default: [.tone(520, 880, 0, 0.12, 0.12, saw: false)] // emote
        }
    }

    private static func render(_ n: Int, _ mono: AVAudioFormat) -> AVAudioPCMBuffer? {
        let parts = parts(n)
        let frames = Int((parts.map(\.end).max() ?? 0) * rate)
        guard frames > 0, let b = AVAudioPCMBuffer(pcmFormat: mono, frameCapacity: AVAudioFrameCount(frames)),
              let out = b.floatChannelData?[0]
        else { return nil }
        b.frameLength = AVAudioFrameCount(frames)
        out.initialize(repeating: 0, count: frames)
        for p in parts {
            switch p {
            case let .tone(from, to, at, len, vol, saw):
                var phase = 0.0
                let start = Int(at * rate)
                for i in 0 ..< min(Int(len * rate), frames - start) {
                    let t = Double(i) / rate
                    phase += from * pow(to / from, t / len) / rate
                    let x: Double = phase - floor(phase)
                    let wave: Double = saw ? x * 2 - 1 : 1 - 4 * abs(x - 0.5)
                    let swell: Double = min(1, t / 0.008) * pow(0.004, t / len)
                    out[start + i] += Float(wave * vol * swell)
                }
            case let .thump(cut, len, vol):
                var low = 0.0
                let k = min(1, cut * 6.28 / rate)
                for i in 0 ..< Int(len * rate) {
                    low += (.random(in: -1 ... 1) - low) * k
                    let fade: Double = pow(0.002, Double(i) / rate / len)
                    out[i] += Float(low * vol * 3 * fade)
                }
            }
        }
        return b
    }
}

/// The same moments, in the hand.
final class Haptics {
    private let light = UIImpactFeedbackGenerator(style: .light)
    private let heavy = UIImpactFeedbackGenerator(style: .heavy)
    private let pick = UISelectionFeedbackGenerator()
    private let note = UINotificationFeedbackGenerator()

    func tick() { pick.selectionChanged() }
    func feel(_ sound: Int) {
        switch sound {
        case 2, 4: note.notificationOccurred(.success)
        case 5, 6: note.notificationOccurred(.error)
        case 7, 8: heavy.impactOccurred()
        case 9, 21: light.impactOccurred()
        case 14 ... 20: pick.selectionChanged()
        default: break
        }
    }
}
