import SwiftUI

/// No cards while playing: a few things painted on the scene, in the world or behind one button. The web's
/// style.css follows the same plan.
struct HudView: View {
    let game: Game
    @Environment(\.horizontalSizeClass) private var width
    @Environment(\.verticalSizeClass) private var height
    @State private var tray = false
    @AppStorage("showFPS") private var showFPS = false
    @AppStorage("learned") private var learned = false

    var body: some View {
        let big = width == .regular && height == .regular
        let portrait = height == .regular && !big
        let map: CGFloat = big ? 140 : 92
        ZStack {
            if let hud = game.hud, !hud.over {
                Standing(hud: hud, score: game.shownScore, big: big) { game.scoreSpot = $0 }
                    .allowsHitTesting(false)
                    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)

                let more = Button { tray.toggle() } label: { Dots().frame(width: 44, height: 44).contentShape(.rect) }
                    .buttonStyle(Press())
                    .accessibilityLabel("Standings, faces and options")
                HStack(alignment: .top, spacing: 4) {
                    if !portrait { more }
                    VStack(alignment: .trailing, spacing: 6) {
                        TrailMap(hud: hud, map: game.map).frame(width: map).allowsHitTesting(false)
                        if showFPS {
                            Painted(game.fps == 0 ? "— FPS" : "\(game.fps) FPS", 12).allowsHitTesting(false)
                        }
                        if portrait { more }
                    }
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topTrailing)

                if let focus = hud.focus, focus.inside, hud.me != nil {
                    Goal(focus: focus, gold: hud.zones.contains { $0.gold && $0.name == focus.name },
                         chain: portrait ? nil : hud.chain, big: big)
                        .frame(width: big ? 252 : 200)
                        .allowsHitTesting(false)
                        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)
                }
                if hud.me != nil, let next = hud.career.nextStrategy {
                    TrailSign(current: hud.career.strategy, next: next, size: big ? 62 : 52, action: game.cycleStrategy)
                        .padding(6)
                        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottomTrailing)
                }

                // Callouts and first-match tips share one spot.
                let coaching = !learned && hud.me != nil
                VStack(spacing: 14) {
                    if coaching { Coach(game: game, hud: hud, size: big ? 24 : 19) { learned = true } }
                    if !tray, let news = callout(small: !big), !coaching || news.kind == .tier {
                        Callout(news: news, scale: big ? 1.25 : 1).id(news.id).allowsHitTesting(false)
                    }
                }
                .frame(maxWidth: portrait ? 350 : big ? 460 : 330)
                .padding(.top, portrait ? map + 56 : 6)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
                .animation(.snappy(duration: 0.22, extraBounce: 0.2), value: callout(small: !big)?.id)

                if tray {
                    Color.clear.contentShape(.rect).onTapGesture { tray = false }.accessibilityHidden(true)
                    Tray(game: game, hud: hud, short: height == .compact) { tray = false }
                        .frame(width: 262)
                        .padding(.top, portrait ? map + 58 : 0)
                        .padding(.trailing, portrait ? 0 : map + 52)
                        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topTrailing)
                }
            }
        }
        // The base empties between rounds, and the results are sized to it.
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .modifier(Inset(short: height == .compact))
        // Pressure closes in from the edges.
        .background {
            RadialGradient(colors: [.clear, .redSign.opacity(0.75)], center: .center,
                           startRadius: big ? 420 : 180, endRadius: big ? 1150 : 560)
                .opacity((game.hud?.me?.status == 1 ? 1 : game.hud?.me?.jam ?? 0) * 0.9)
                .ignoresSafeArea()
                .allowsHitTesting(false)
                .accessibilityHidden(true)
        }
        .overlay {
            ZStack {
                if let hud = game.hud, hud.over, !hud.results.isEmpty {
                    Color.asphalt.opacity(0.64).ignoresSafeArea()
                    Results(hud: hud, short: height == .compact, leave: game.leave)
                        .modifier(Inset(short: height == .compact))
                        .transition(.scale(scale: 0.9).combined(with: .opacity))
                } else if let hud = game.hud, hud.over, !game.waiting {
                    Text("Next round in \(hud.left)").font(.sign(21, 900)).padding(.horizontal, 18).padding(.vertical, 10).plate()
                }
                if game.waiting {
                    Text("Reconnecting").font(.sign(21, 900)).padding(.horizontal, 24).padding(.vertical, 14).plate()
                }
            }
        }
        .animation(.snappy(duration: 0.3), value: game.hud?.over)
        .animation(.snappy(duration: 0.2), value: tray)
    }

    /// The one message worth showing. Small news waits for big news, and phones skip it.
    private func callout(small: Bool) -> Hud.News? {
        game.news.filter { !small || $0.kind != .info }.max { ($0.kind.rank, $0.id) < ($1.kind.rank, $1.id) }
    }
}


/// Keeps the HUD off the screen's edges. Layers that fill the screen sit outside it.
private struct Inset: ViewModifier {
    var short: Bool
    func body(content: Content) -> some View { content.padding(.horizontal, 8).padding(.vertical, short ? 10 : 4) }
}

private extension Hud.News.Kind {
    var rank: Int {
        switch self {
        case .tier: 3
        case .good, .bad: 2
        case .round: 1
        case .info: 0
        }
    }
}

/// My place, my score, and how close the next machine is.
private struct Standing: View {
    var hud: Hud, score: Int, big: Bool
    /// Where my score is on the screen, for snowballs to land on.
    var spot: (CGPoint) -> Void

    var body: some View {
        let k: CGFloat = big ? 1.3 : 1
        let mine = hud.board.firstIndex { $0.you }
        VStack(alignment: .leading, spacing: 5 * k) {
            HStack(alignment: .bottom, spacing: 8 * k) {
                if let mine { Painted((mine + 1).place, 38 * k) }
                Painted(score.formatted(), 24 * k, .yellowSign)
                    .fixedSize()
                    .onGeometryChange(for: CGPoint.self) {
                        let f = $0.frame(in: .global)
                        return CGPoint(x: f.midX, y: f.midY)
                    } action: { spot($0) }
                    .accessibilityLabel("Score \(score)")
            }
            if let me = hud.me {
                Strip(at: me.xp, paint: .yellowSign).frame(width: 112 * k)
                    .accessibilityHidden(false).accessibilityLabel(me.tierName)
                    .accessibilityValue("\(Int(me.xp * 100))% to the next machine")
            }
            if big, let mine, hud.board.count > 1 {
                // Whoever I'd pass next, or whoever's closest behind when I'm winning.
                let near = hud.board[mine == 0 ? 1 : mine - 1]
                HStack(spacing: 5) {
                    Painted(mine == 0 ? "▼" : "▲", 15, Color(css: hud.colors[near.slot]))
                    Painted("\(near.name) \(near.score.formatted())", 16, weight: 800)
                }
                .padding(.top, 4)
            }
        }
    }
}

/// The trail map, with the clock painted across its foot.
private struct TrailMap: View {
    var hud: Hud, map: CGImage?

    var body: some View {
        ZStack {
            if let map { Image(decorative: map, scale: 1).resizable() } else { Color.snow }
        }
        .aspectRatio(1, contentMode: .fit)
        .padding(3).background(Color.snow).padding(2.5).background(Color.asphalt)
        .overlay(alignment: .bottom) {
            if hud.sunny {
                if hud.goldRush { Painted("2×", 26, .yellowSign).offset(y: 12).accessibilityLabel("Fires pay double") }
            } else {
                Painted("\(hud.left / 60):\(String(format: "%02d", hud.left % 60))", 26, hud.left <= 10 ? .yellowSign : .snow)
                    .offset(y: 12)
            }
        }
        .padding(.bottom, 12)
    }
}

/// The zone I'm in, and how much of it is clear.
private struct Goal: View {
    var focus: Hud.Focus, gold: Bool, chain: Hud.Chain?, big: Bool

    var body: some View {
        VStack(spacing: 5) {
            HStack(spacing: 10) {
                Painted("\(focus.name) \(Int(focus.progress * 100))%", big ? 22 : 17)
                if let chain { Painted("×\(chain.count) \(chain.left)s", big ? 20 : 16, .yellowSign) }
            }
            Strip(at: focus.progress, paint: gold ? .yellowSign : Color(hex: 0x1FC0FB), height: big ? 14 : 12)
        }
        .accessibilityElement(children: .combine)
    }
}

/// How the chute picks its targets, as ski trail signs: green circle, blue square, black diamond.
private struct TrailSign: View {
    let current: String, next: String, size: CGFloat, action: () -> Void

    var body: some View {
        Button(action: action) {
            ZStack {
                switch current {
                case "offense": sign(Rectangle(), Color(hex: 0x10151D)).scaleEffect(0.8).rotationEffect(.degrees(45))
                case "defense": sign(Circle(), Color(hex: 0x11834F))
                default: sign(Rectangle(), Color(hex: 0x1763C4))
                }
                Image(systemName: current == "offense" ? "flag.fill" : current == "defense" ? "shield.fill" : "scope")
                    .font(.system(size: size * 0.42, weight: .heavy)).foregroundStyle(.white)
            }
            .frame(width: size, height: size)
        }
        .accessibilityLabel("Chute strategy")
        .accessibilityValue(current.capitalized)
        .accessibilityHint("Switch to \(next.capitalized)")
        .buttonStyle(Press())
    }

    private func sign(_ shape: some InsettableShape, _ fill: Color) -> some View {
        shape.fill(fill).overlay { shape.strokeBorder(Color.snow, lineWidth: 3) }
            .padding(2.5).background { shape.fill(Color.asphalt) }
    }
}

private struct Dots: View {
    var body: some View {
        HStack(spacing: 2) {
            ForEach(0 ..< 3) { _ in
                Circle().fill(Color.snow).padding(2.5).background(Color.asphalt, in: .circle).frame(width: 12, height: 12)
            }
        }
    }
}

/// Everything that isn't needed while driving.
private struct Tray: View {
    let game: Game, hud: Hud, short: Bool, done: () -> Void

    var body: some View {
        VStack(spacing: 4) {
            Rows(rows: hud.board.map { .init(slot: $0.slot, name: $0.name, score: $0.score, bot: $0.bot, you: $0.you) },
                 colors: hud.colors, size: 14, most: short ? 4 : 8)
            HStack {
                ForEach(0 ..< 4) { e in
                    Button {
                        game.emote(e)
                        done()
                    } label: {
                        Face(kind: e).stroke(style: .init(lineWidth: 2.2, lineCap: .round, lineJoin: .round))
                            .frame(width: 24, height: 24).frame(maxWidth: .infinity, minHeight: 44).contentShape(.rect)
                    }
                    .accessibilityLabel(Face.words[e])
                }
            }
            HStack {
                Button { game.sound.toggle() } label: { mark(game.sound ? "speaker.wave.2.fill" : "speaker.slash.fill") }
                    .accessibilityLabel("Sound")
                if let invite = game.invite {
                    ShareLink(item: invite) { mark("square.and.arrow.up") }.accessibilityLabel("Invite")
                }
                Button(action: game.leave) { mark("rectangle.portrait.and.arrow.right") }.accessibilityLabel("Leave")
            }
        }
        .buttonStyle(Press())
        .padding(4)
        .plate()
    }

    private func mark(_ symbol: String) -> some View {
        Image(systemName: symbol).font(.system(size: 19, weight: .bold))
            .frame(maxWidth: .infinity, minHeight: 44).contentShape(.rect)
    }
}

private struct Rows: View {
    struct Row { var slot: Int, name: String, score: Int, bot: Bool, you: Bool }
    var rows: [Row], colors: [String], size: CGFloat, most: Int

    var body: some View {
        VStack(spacing: 0) {
            ForEach(Array(rows.enumerated()), id: \.element.slot) { i, r in
                if i < most || r.you {
                    HStack(spacing: 7) {
                        Text("\(i + 1)").opacity(0.7).frame(width: 18, alignment: .trailing)
                        Color(css: colors[r.slot]).padding(2).background(r.you ? Color.snow : .asphalt).frame(width: 14, height: 14)
                        Text(r.name).font(.sign(size, r.you ? 900 : 600)).lineLimit(1)
                        Spacer(minLength: 2)
                        if r.bot { Text("bot").font(.sign(11, 600)).opacity(0.7) }
                        Text(r.score, format: .number).font(.sign(size, 800)).monospacedDigit()
                    }
                    .font(.sign(size))
                    .padding(.horizontal, 6)
                    .frame(height: size * 1.6)
                    .foregroundStyle(r.you ? Color.snow : .asphalt)
                    .background(r.you ? Color.asphalt : .clear)
                    .accessibilityElement(children: .combine)
                }
            }
        }
    }
}

/// Advance on actual input, keeping each hint visible for at least a few seconds.
private struct Coach: View {
    let game: Game, hud: Hud, size: CGFloat, done: () -> Void
    @State private var step = 0
    @State private var entered = false
    @State private var waiting = false

    private var ready: Bool {
        switch step {
        case 0: game.steered
        case 1: entered || hud.focus == nil
        case 2: game.oneThumb || game.aimed
        default: true
        }
    }

    private var hint: String {
        switch step {
        case 0: game.oneThumb ? "Drag anywhere to steer" : "Drag on the left to steer"
        case 1: hud.focus?.inside == true ? "Clear the zone to bank your snowball" : "Follow the arrow to a zone"
        case 2 where !game.oneThumb: "Drag on the right to aim your snow"
        case 2: hud.career.strategy == "defense" ? "Pass rivals to spray them" : "Pass bonfires to feed them snow"
        default: "Highest score wins"
        }
    }

    var body: some View {
        VStack(spacing: 0) {
            Painted(hint, size).allowsHitTesting(false)
            Button(action: done) {
                Painted(step == 3 ? "Got it" : "Skip", 15, .yellowSign).frame(minWidth: 72, minHeight: 44).contentShape(.rect)
            }
        }
        .onChange(of: hud.focus?.inside, initial: true) { if hud.focus?.inside == true { entered = true } }
        .task(id: step) {
            do { try await Task.sleep(for: .seconds(step == 3 ? 5 : 3)) } catch { return }
            if ready { advance() } else { waiting = true }
        }
        .onChange(of: ready) { if waiting && ready { advance() } }
    }

    private func advance() {
        waiting = false
        if step < 3 { step += 1 } else { done() }
    }
}

private struct Callout: View {
    var news: Hud.News, scale: CGFloat

    var body: some View {
        let (size, colour): (CGFloat, Color) = switch news.kind {
        case .good: (23, Color(hex: 0x86ECFF))
        case .bad: (23, Color(hex: 0xFF7A72))
        case .info: (15, .snow)
        case .tier: (30, .yellowSign)
        case .round: (23, .snow)
        }
        Painted(news.text, size * scale, colour)
            .transition(.scale(scale: 0.6).combined(with: .opacity))
    }
}

private struct Results: View {
    var hud: Hud, short: Bool, leave: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: short ? 5 : 12) {
            Text(hud.results.first?.you == true ? "You won!" : "\(hud.results.first?.name ?? "") won")
                .font(.sign(short ? 24 : 32, 900)).lineLimit(1).minimumScaleFactor(0.7)
            if let reward = hud.reward {
                VStack(alignment: .leading, spacing: 5) {
                    HStack {
                        Text("Level \(hud.career.level)")
                        Spacer()
                        Text("+\(reward.xp) XP")
                    }
                    .font(.sign(short ? 14 : 17, 900))
                    Strip(at: Double(hud.career.progress) / Double(max(1, hud.career.target)), paint: .yellowSign)
                    let won = [
                        reward.controls.isEmpty ? (reward.levelUp ? "Level up!" : "") : "New in Garage: \(reward.controls)",
                        reward.unlocked.isEmpty ? "" : "\(reward.unlocked) unlocked",
                        reward.record ? "New best!" : "",
                        reward.chainXp > 0 ? "Chain +\(reward.chainXp)" : "",
                        reward.missions > 0 ? "\(reward.missions) \(reward.missions == 1 ? "mission" : "missions") done" : "",
                    ].filter { !$0.isEmpty }
                    if !won.isEmpty { Text(won.joined(separator: "  ·  ")).font(.sign(14, 800)).lineLimit(2) }
                }
            }
            Rows(rows: hud.results.map { .init(slot: $0.slot, name: $0.name, score: $0.score, bot: $0.bot, you: $0.you) },
                 colors: hud.colors, size: short ? 14 : 17, most: short ? 3 : 8)
            HStack {
                Text("Next round in \(hud.left)").monospacedDigit()
                Spacer()
                Button(action: leave) {
                    Text("Lobby").font(.sign(17, 900)).padding(.horizontal, 20).frame(height: 44)
                        .background(Color.yellowSign).padding(3).background(Color.asphalt)
                }
                .buttonStyle(Press())
            }
        }
        .font(.sign(short ? 14 : 16))
        .padding(.horizontal, 12)
        .padding(.vertical, short ? 4 : 10)
        .frame(maxWidth: 410)
        .plate()
    }
}
