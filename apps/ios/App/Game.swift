import SwiftUI

/// The running app: steps the core each frame, passes messages to and from the server, and keeps what the
/// interface shows.
@Observable
final class Game {
    enum Phase { case title, connecting, playing }

    private(set) var phase = Phase.title
    private(set) var hud: Hud?
    private(set) var map: CGImage?
    private(set) var chute = 4
    private(set) var news: [Hud.News] = []
    /// Why we're back at the title.
    private(set) var note = ""
    private(set) var waiting = false
    var sound = UserDefaults.standard.object(forKey: "sound") as? Bool ?? true {
        didSet {
            UserDefaults.standard.set(sound, forKey: "sound")
            audio.on = sound
        }
    }
    private(set) var name: Int {
        didSet { UserDefaults.standard.set(name, forKey: "name") }
    }

    @ObservationIgnored let core = Core()
    @ObservationIgnored private let net = Net()
    @ObservationIgnored private let audio = Audio()
    @ObservationIgnored private let haptics = Haptics()
    @ObservationIgnored private var last = CACurrentMediaTime()
    @ObservationIgnored private var hudVersion: UInt32 = 0
    @ObservationIgnored private var mapVersion: UInt32 = 0
    @ObservationIgnored private var lastNews = 0
    @ObservationIgnored private var emoteAt = 0.0
    @ObservationIgnored var active = true {
        didSet { audio.running = active }
    }

    var playing: Bool { phase == .playing }
    var nameText: String { core.name(name) }
    var invite: URL? {
        guard let hud, hud.mode == "online" else { return nil }
        return URL(string: "\(Net.site)/?a=\(hud.arena)")
    }

    init() {
        name = UserDefaults.standard.object(forKey: "name") as? Int ?? .random(in: 0 ..< 1024)
        // The name picked at first launch is kept.
        UserDefaults.standard.set(name, forKey: "name")
        audio.on = sound
        net.onText = { [weak self] t in
            guard let self else { return }
            if phase == .connecting { start() }
            waiting = false
            core.text(t)
        }
        net.onBinary = { [weak self] d in self?.core.binary(d) }
        net.onWaiting = { [weak self] in self?.waiting = self?.playing == true }
        net.onGone = { [weak self] why in
            self?.toTitle(why == .idle ? "You stepped away." : "Can't reach the server.")
        }
        // For testing: -demo solo or -demo online starts a game that drives itself.
        switch UserDefaults.standard.string(forKey: "demo") {
        case "solo": solo()
        case "online": play()
        default: break
        }
    }

    func reroll() { name = .random(in: 0 ..< 1024) }

    func play() {
        audio.running = true
        note = ""
        phase = .connecting
        core.mode(.online)
        net.join(name: name)
    }

    func solo() {
        audio.running = true
        net.leave()
        core.mode(.solo, name: name)
        start()
    }

    func leave() {
        net.leave()
        toTitle("")
    }

    private func start() {
        note = ""
        news = []
        lastNews = 0
        waiting = false
        core.chute(chute)
        phase = .playing
    }

    private func toTitle(_ why: String) {
        core.mode(.watch)
        note = why
        phase = .title
        audio.engine(speed: 0, blow: 0, tier: 0, jam: 0)
    }

    // MARK: Controls

    func steer(_ dx: CGFloat, _ dy: CGFloat) {
        if playing { core.steer(dx, dy) }
    }
    func aim(_ to: Int) {
        guard playing, to != chute, (0 ... 4).contains(to) else { return }
        chute = to
        core.chute(to)
        haptics.tick()
    }
    func emote(_ e: Int) {
        let now = CACurrentMediaTime()
        guard now > emoteAt else { return }
        emoteAt = now + 1
        core.emote(e)
    }

    // MARK: Every frame

    func frame(_ size: CGSize) {
        let now = CACurrentMediaTime()
        let dt = max(0, now - last)
        last = now
        if UserDefaults.standard.string(forKey: "demo") != nil, playing { selfDrive(now) }
        core.viewport(size)
        core.frame(dt)
        while let p = core.packet() { net.send(p) }
        while let s = core.sound() {
            guard playing else { continue }
            audio.play(s)
            haptics.feel(s)
        }
        let info = core.info
        if info.hud != hudVersion {
            hudVersion = info.hud
            refresh(now)
        }
        if playing {
            if info.mini != mapVersion {
                mapVersion = info.mini
                map = Self.image(core.bytes(.mini))
            }
            let l = core.floats(.levels)
            audio.engine(speed: l[0], blow: l[1], tier: l[2], jam: l[3])
        }
    }

    private func refresh(_ now: Double) {
        guard let h = try? JSONDecoder().decode(Hud.self, from: Data(core.bytes(.hud))) else { return }
        hud = h
        if h.mode == "online" {
            // Where to come back to if the line drops.
            (net.arena, net.resume) = (h.arena, h.resume)
        }
        let fresh = h.toasts.filter { $0.id > lastNews }
        guard playing, let newest = fresh.last else { return }
        lastNews = newest.id
        news = (news + fresh).suffix(3)
        for n in fresh {
            Task {
                try? await Task.sleep(for: .seconds(2.6))
                news.removeAll { $0.id == n.id }
            }
        }
    }

    private func selfDrive(_ now: Double) {
        let a = floor(now / 1.7) * 1.9 + sin(now) * 0.4
        core.steer(cos(a), sin(a))
        if Int(now) % 7 == 0 { core.chute(Int(now / 7) % 5) }
    }

    private static func image(_ b: UnsafeRawBufferPointer) -> CGImage? {
        guard let data = CGDataProvider(data: Data(b) as CFData) else { return nil }
        return CGImage(width: 256, height: 256, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: 1024,
                       space: CGColorSpaceCreateDeviceRGB(),
                       bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue), provider: data,
                       decode: nil, shouldInterpolate: true, intent: .defaultIntent)
    }
}
