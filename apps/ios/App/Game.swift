import SwiftUI

/// The running app: steps the core each frame, passes messages to and from the server, and keeps what the
/// interface shows.
@Observable
final class Game {
    enum Phase { case title, connecting, playing }

    private(set) var phase = Phase.title
    private(set) var hud: Hud?
    private(set) var career: Hud.Career?
    private(set) var finishedSession = false
    private(set) var steered = false
    private(set) var aimed = false
    private(set) var map: CGImage?
    private(set) var oneThumb = true
    private(set) var chute = 4
    private var automatic = false
    private(set) var news: [Hud.News] = []
    /// Why we're back at the title.
    private(set) var note = ""
    private(set) var waiting = false
    /// My score as the board shows it. It climbs to the real one as snowballs land.
    private(set) var shownScore = 0
    /// Where that score is in the window.
    @ObservationIgnored var scoreSpot = CGPoint.zero
    /// Sends snowballs from the big one to the score, calling `land` as each arrives.
    @ObservationIgnored var throwSnowballs: ((_ count: Int) -> Void)?
    @ObservationIgnored private var pour: (from: Int, to: Int, left: Int)?
    @ObservationIgnored private var banks: Int?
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
    private let demo = UserDefaults.standard.string(forKey: "demo")
    #if DEBUG
    @ObservationIgnored private let tape = Tape()
    /// A solid colour over the first moments of a recorded take, to line its sound up with the picture.
    private(set) var slate = false
    #endif
    var fps = 0
    @ObservationIgnored private var hudVersion: UInt32 = 0
    @ObservationIgnored private var mapVersion: UInt32 = 0
    @ObservationIgnored private var lastNews = 0
    @ObservationIgnored private var said = 0
    @ObservationIgnored private var emoteAt = 0.0
    @ObservationIgnored var active = true {
        didSet { audio.running = active && playing }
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
        if let save = UserDefaults.standard.string(forKey: "career") { core.restore(save) }
        refreshLobby()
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
            let note = switch why {
            case .idle: "You stepped away."
            case .crowded: "Too many players on your network. Try again when someone leaves."
            case .lost: "Can't reach the server."
            }
            self?.toTitle(note)
        }
        #if DEBUG
        if tape != nil { audio.renderByHand() }
        #endif
        // For testing: -demo solo or -demo online starts a game that drives itself. -seed picks the solo round.
        switch demo {
        case "solo":
            solo()
            core.demo(name: name, seed: UserDefaults.standard.integer(forKey: "seed"))
        case "online": play()
        default: break
        }
    }

    func reroll() { name = .random(in: 0 ..< 1024) }
    /// A menu press, in the hand.
    func tick() { haptics.tick() }

    func strategy(_ index: Int) {
        guard phase == .title else { return }
        core.strategy(index)
        refreshLobby()
    }

    func equip(_ index: Int) {
        guard phase == .title else { return }
        core.equip(index)
        refreshLobby()
    }

    /// The display link sleeps while the lobby artwork is on screen.
    private func refreshLobby() {
        core.frame(0)
        refresh()
    }

    func play() {
        note = ""
        phase = .connecting
        core.mode(.online)
        net.join(name: name)
    }

    func solo() {
        net.leave()
        core.mode(.solo, name: name)
        start()
    }

    func leave() {
        net.leave()
        toTitle("")
    }

    private func start() {
        audio.running = active
        note = ""
        finishedSession = false
        steered = false
        aimed = false
        hud = nil
        fps = 0
        news = []
        lastNews = 0
        shownScore = 0
        pour = nil
        banks = nil
        waiting = false
        oneThumb = career?.strategy != "manual"
        automatic = oneThumb
        if automatic { core.autoChute() } else { core.chute(chute) }
        phase = .playing
    }

    private func toTitle(_ why: String) {
        core.mode(.watch)
        note = why
        phase = .title
        audio.engine(speed: 0, blow: 0, tier: 0, jam: 0)
        audio.running = false
    }

    // MARK: Controls

    @discardableResult func steer(_ dx: CGFloat, _ dy: CGFloat) -> CGFloat {
        guard playing else { return 0 }
        if !steered { steered = true }
        return core.steer(dx, dy)
    }
    func cycleStrategy() {
        guard playing, oneThumb, hud?.over == false, career?.nextStrategy != nil else { return }
        core.cycleStrategy()
        core.frame(0)
        refresh()
        resumeChute()
        if let career { say(career.strategies.first { $0.id == career.strategy }?.name ?? "") }
        haptics.tick()
    }
    func resumeChute() {
        guard oneThumb, !automatic else { return }
        automatic = true
        core.autoChute()
    }
    func aim(_ to: Int) {
        guard playing, automatic || to != chute, (0 ... 4).contains(to) else { return }
        automatic = false
        chute = to
        aimed = true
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

    func frame(_ size: CGSize, dt: Double) {
        if demo == "online", playing { selfDrive(CACurrentMediaTime()) }
        core.viewport(size)
        core.frame(dt)
        while let p = core.packet() { net.send(p) }
        while let s = core.sound() {
            guard playing else { continue }
            #if DEBUG
            tape?.note("sound \(s)")
            #endif
            audio.play(s)
            haptics.feel(s)
        }
        let info = core.info
        if info.hud != hudVersion {
            hudVersion = info.hud
            refresh()
        }
        if playing {
            if automatic, chute != Int(info.chute) { chute = Int(info.chute) }
            if info.mini != mapVersion {
                mapVersion = info.mini
                map = Self.image(core.bytes(.mini))
            }
            let l = core.floats(.levels)
            audio.engine(speed: l[0], blow: l[1], tier: l[2], jam: l[3])
            #if DEBUG
            if let tape {
                tape.add(audio.render(dt), dt)
                if slate != (tape.time < 0.3) { slate.toggle() }
            }
            #endif
        }
    }

    private static let snowballs = 5

    /// A payout pours into the score. Everything else just counts.
    private func count(_ h: Hud) {
        guard let me = h.me else { return }
        let paid = banks.map { me.banks > $0 } ?? false
        banks = me.banks
        if h.over || h.round != hud?.round {
            pour = nil
        } else if paid, playing, !UIAccessibility.isReduceMotionEnabled, let throwSnowballs {
            pour = (shownScore, me.score, Self.snowballs)
            throwSnowballs(Self.snowballs)
        } else if pour != nil {
            pour?.to = me.score
        }
        if pour == nil, shownScore != me.score { shownScore = me.score }
    }

    func land() {
        guard var p = pour else { return }
        p.left -= 1
        let share = Double(Self.snowballs - p.left) / Double(Self.snowballs)
        withAnimation(.snappy(duration: 0.14)) {
            shownScore = p.from + Int(Double(p.to - p.from) * share)
        }
        pour = p.left > 0 ? p : nil
    }

    private func refresh() {
        let h: Hud
        do {
            h = try JSONDecoder().decode(Hud.self, from: Data(core.bytes(.hud)))
        } catch {
            assertionFailure("Invalid HUD: \(error)")
            return
        }
        if h.career.save != career?.save {
            if playing, let career, h.career.rounds > career.rounds, steered { finishedSession = true }
            career = h.career
            net.botLevel = h.career.botLevel
            if UserDefaults.standard.string(forKey: "career") != h.career.save {
                UserDefaults.standard.set(h.career.save, forKey: "career")
            }
        }
        count(h)
        hud = h
        if h.mode == "online" {
            // Where to come back to if the line drops.
            (net.arena, net.resume) = (h.arena, h.resume)
        }
        let fresh = h.toasts.filter { $0.id > lastNews }
        guard playing, let newest = fresh.last else { return }
        lastNews = newest.id
        news = (news + fresh).suffix(3)
        #if DEBUG
        for n in fresh { tape?.note(n.text) }
        #endif
        for n in fresh {
            Task {
                try? await Task.sleep(for: .seconds(2.1))
                news.removeAll { $0.id == n.id }
            }
        }
    }

    /// A callout of our own. Below the core's numbers, so its next message is still new.
    private func say(_ text: String) {
        said -= 1
        let id = said
        news.append(.init(id: id, kind: .round, slot: 0, text: text))
        Task {
            try? await Task.sleep(for: .seconds(1.4))
            news.removeAll { $0.id == id }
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
