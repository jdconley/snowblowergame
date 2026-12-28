import Foundation

/// The game itself is Rust (crates/client). This is the thin layer over its C interface.
final class Core {
    enum Buffer: UInt32 {
        case info, uniforms, snow, instances, batches, particles, marks, hud, mini, packet, models, ranges, world
        case levels, name
    }
    enum Mode: UInt32 { case watch, solo, online }

    /// Numbers the app needs each frame.
    struct Info {
        var snowColumns: UInt32 = 0, snowRows: UInt32 = 0
        var snowFrom: UInt32 = 0, snowTo: UInt32 = 0
        var world: UInt32 = 0, ground: UInt32 = 0
        var mini: UInt32 = 0, hud: UInt32 = 0
        var ready: UInt32 = 0, want: UInt32 = 0, chute: UInt32 = 0
        /// The aim ring's model, drawn over the snow.
        var aim: UInt32 = 0
    }

    private let c: OpaquePointer

    init() {
        guard let c = sb_new(.random(in: 0 ... .max), .random(in: 0 ... .max)) else { fatalError("no memory") }
        self.c = c
    }

    func text(_ t: String) {
        let bytes = Array(t.utf8)
        bytes.withUnsafeBufferPointer { sb_text(c, $0.baseAddress, $0.count) }
    }
    func binary(_ d: Data) {
        d.withUnsafeBytes { raw in
            guard let p = raw.bindMemory(to: UInt8.self).baseAddress else { return }
            sb_binary(c, p, raw.count)
        }
    }
    func mode(_ m: Mode, name: Int = 0) { sb_mode(c, m.rawValue, UInt32(name)) }
    func demo(name: Int, seed: Int) { sb_demo(c, UInt32(name), UInt32(truncatingIfNeeded: seed)) }
    func restore(_ save: String) {
        guard !save.isEmpty else { return }
        Array(save.utf8).withUnsafeBufferPointer { sb_restore(c, $0.baseAddress, $0.count) }
    }
    func cycleStrategy() { sb_cycle_strategy(c) }
    func strategy(_ index: Int) { sb_strategy(c, UInt32(index)) }
    func equip(_ index: Int) { sb_skin(c, UInt32(index)) }
    func viewport(_ s: CGSize) { sb_viewport(c, Float(s.width), Float(s.height)) }
    @discardableResult func steer(_ dx: CGFloat, _ dy: CGFloat) -> CGFloat {
        CGFloat(sb_steer(c, Float(dx), Float(dy)))
    }
    func autoChute() { sb_auto_chute(c) }
    func chute(_ to: Int) { sb_chute(c, Int32(to)) }
    func emote(_ e: Int) { sb_emote(c, UInt32(e)) }
    func frame(_ dt: Double) { sb_frame(c, dt) }

    /// The next message for the server.
    func packet() -> Data? { sb_send(c) > 0 ? Data(bytes(.packet)) : nil }
    /// The next sound to play: `Sound` in crates/client/src/hud.rs.
    func sound() -> Int? {
        let s = sb_sound(c)
        return s == 0 ? nil : Int(s)
    }
    /// Names are picked by number from lists in crates/sim, so there's nothing to moderate.
    func name(_ n: Int) -> String {
        sb_name(c, UInt32(n))
        return String(decoding: bytes(.name), as: UTF8.self)
    }

    /// Memory that belongs to the core: good until the next call.
    func bytes(_ b: Buffer) -> UnsafeRawBufferPointer {
        UnsafeRawBufferPointer(start: sb_ptr(c, b.rawValue), count: sb_len(c, b.rawValue))
    }
    func floats(_ b: Buffer) -> UnsafeBufferPointer<Float> { bytes(b).assumingMemoryBound(to: Float.self) }
    func ints(_ b: Buffer) -> UnsafeBufferPointer<UInt32> { bytes(b).assumingMemoryBound(to: UInt32.self) }
    var info: Info { bytes(.info).loadUnaligned(as: Info.self) }
}

/// What the interface shows, ten times a second: `Hud` in crates/client/src/hud.rs.
nonisolated struct Hud: Decodable, Sendable {
    struct Me: Decodable, Sendable {
        var slot: Int, name: String, tier: Int, tierName: String, xp: Double, jam: Double, status: Int
        var score: Int, rank: Int, streak: Int, chute: Int
        /// Goes up each time a zone pays me, by `banked` points.
        var banks: Int, banked: Int
    }
    struct Row: Decodable, Sendable { var slot: Int, name: String, score: Int, bot: Bool, you: Bool }
    struct Zone: Decodable, Sendable { var name: String, progress: Double, state: Int, top: Int, gold: Bool }
    struct Focus: Decodable, Sendable { var name: String, angle: Double, inside: Bool, progress: Double }
    struct Skin: Decodable, Sendable { var name: String, color: String, accent: String, level: Int }
    struct Mission: Decodable, Sendable { var title: String, value: Int, target: Int, xp: Int }
    struct Strategy: Decodable, Sendable {
        var id: String, name: String, detail: String, level: Int
    }
    struct Career: Decodable, Sendable {
        var strategy: String, strategies: [Strategy], manualReady: Bool, nextStrategy: String?
        var touchTip: String {
            if strategy == "manual" { return "Steer on the left and aim on the right. Drag up to throw ahead." }
            return manualReady
                ? "Drag anywhere to steer. Drag a second finger to aim and lift it to resume auto aim."
                : "Drag anywhere to steer. Your chute aims for you."
        }
        var xp: Int, level: Int, progress: Int, target: Int, rounds: Int, wins: Int, best: Int, skin: Int, botLevel: Int
        var skins: [Skin], missions: [Mission], save: String
    }
    struct Chain: Decodable, Sendable { var count: Int, left: Int }
    struct Reward: Decodable, Sendable { var xp: Int, chainXp: Int, levelUp: Bool, record: Bool, unlocked: String, controls: String, missions: Int }
    struct News: Decodable, Sendable, Identifiable {
        enum Kind: String, Decodable { case good, bad, info, tier, round }
        var id: Int, kind: Kind, slot: Int, text: String
    }
    struct Place: Decodable, Sendable { var slot: Int, name: String, score: Int, session: Int, streak: Int, bot: Bool, you: Bool }

    var mode: String, arena: String, resume: String, map: String, round: Int, left: Int, snow: Double
    var sunny: Bool, over: Bool, people: Int
    var me: Me?
    var chain: Chain?, focus: Focus?, career: Career, reward: Reward?, goldRush: Bool
    var board: [Row], zones: [Zone], toasts: [News], results: [Place], colors: [String], names: [String]
}
