import SwiftUI

struct HudView: View {
    let game: Game
    @Environment(\.horizontalSizeClass) private var width
    @Environment(\.verticalSizeClass) private var height
    @State private var faces = false
    @AppStorage("showFPS") private var showFPS = false
    @AppStorage("learned") private var learned = false

    var body: some View {
        let big = width == .regular && height == .regular
        let portrait = height == .regular && !big
        ZStack {
            if let hud = game.hud {
                VStack(alignment: .leading, spacing: 7) {
                    Board(hud: hud, rows: big ? 5 : 4).frame(width: big ? 250 : 200).allowsHitTesting(false)
                    HStack(spacing: 6) {
                        Tool(symbol: game.sound ? "speaker.wave.2.fill" : "speaker.slash.fill", label: "Sound") { game.sound.toggle() }
                        if let invite = game.invite {
                            ShareLink(item: invite) { Image(systemName: "square.and.arrow.up").tile() }
                                .buttonStyle(Press())
                                .accessibilityLabel("Invite")
                        }
                        Tool(symbol: "rectangle.portrait.and.arrow.right", label: "Leave") { game.leave() }
                        Tool(symbol: "face.smiling.inverse", label: "Faces") { faces.toggle() }
                    }
                    if faces { Faces(game: game) { faces = false }.transition(.scale(scale: 0.8, anchor: .topLeading).combined(with: .opacity)) }
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)

                VStack(alignment: .trailing, spacing: 5) {
                    Corner(hud: hud, map: game.map).frame(width: big ? 180 : 118)
                    if showFPS {
                        Text(game.fps == 0 ? "— FPS" : "\(game.fps) FPS")
                            .font(.system(size: 12, weight: .bold, design: .monospaced))
                            .padding(.horizontal, 7).padding(.vertical, 3)
                            .foregroundStyle(Color.snow).background(Color.asphalt, in: Capsule())
                    }
                }
                .allowsHitTesting(false)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topTrailing)

                if let me = hud.me, !hud.over {
                    Machine(me: me, focus: hud.focus, goldRush: hud.goldRush && hud.sunny)
                        .frame(maxWidth: portrait ? 280 : 246)
                        .padding(.trailing, portrait && hud.career.nextStrategy != nil ? 86 : 0)
                        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)
                    if let next = hud.career.nextStrategy {
                        StrategyButton(current: hud.career.strategy, next: next, action: game.cycleStrategy)
                            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottomTrailing)
                    }
                }

                let belowMap: CGFloat = 154 + (showFPS ? 26 : 0) + (hud.chain == nil ? 0 : 20)
                VStack(spacing: 6) {
                    if !learned, !hud.over, hud.me != nil {
                        Coach(game: game, hud: hud) { learned = true }
                    }
                    ForEach(game.news.suffix(learned ? 2 : 1).reversed()) {
                        News(news: $0, colors: hud.colors).allowsHitTesting(false)
                    }
                }
                .frame(maxWidth: portrait ? 340 : big ? 320 : 245)
                .padding(.top, portrait ? (faces ? 205 : belowMap) : 0)
                .padding(.leading, portrait ? 0 : 66)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
                .animation(.snappy(duration: 0.25, extraBounce: 0.15), value: game.news.map(\.id))

            }
        }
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
                    Text("Next round in \(hud.left)").font(.sign(21, 900))
                        .padding(.horizontal, 24).padding(.vertical, 16)
                        .sign(.yellowSign, line: .asphalt)
                }
                if game.waiting {
                    Text("Reconnecting").font(.sign(21, 900)).padding(.horizontal, 30).padding(.vertical, 20)
                        .sign(.yellowSign, line: .asphalt)
                }
            }
        }
        .animation(.snappy(duration: 0.3), value: game.hud?.over)
        .animation(.snappy(duration: 0.2), value: faces)
    }
}

/// Keeps the HUD off the screen's edges. Layers that fill the screen sit outside it.
private struct Inset: ViewModifier {
    var short: Bool
    func body(content: Content) -> some View { content.padding(.horizontal, 8).padding(.vertical, short ? 10 : 4) }
}

private struct StrategyButton: View {
    let current: String, next: String, action: () -> Void

    private var style: (symbol: String, tint: Color) {
        switch current {
        case "offense": ("flag.checkered", .yellowSign)
        case "defense": ("shield.lefthalf.filled", Color(hex: 0x97F7A0))
        default: ("scope", .ice)
        }
    }

    var body: some View {
        Button(action: action) {
            VStack(spacing: 4) {
                HStack(spacing: 6) {
                    Image(systemName: style.symbol).font(.system(size: 20, weight: .bold))
                    Image(systemName: "arrow.triangle.2.circlepath").font(.system(size: 13, weight: .bold))
                }
                .foregroundStyle(style.tint)
                Text(current.capitalized).font(.sign(14, 900))
            }
            .frame(width: 76, height: 58)
            .panel(14)
            .overlay { RoundedRectangle(cornerRadius: 14).strokeBorder(style.tint, lineWidth: 2) }
        }
        .accessibilityLabel("Chute strategy")
        .accessibilityValue(current.capitalized)
        .accessibilityHint("Switch to \(next.capitalized)")
        .buttonStyle(Press())
    }
}

/// Advance on actual input, keeping each hint visible for at least a few seconds.
private struct Coach: View {
    let game: Game, hud: Hud, done: () -> Void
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
        case 0: game.oneThumb
            ? "Drag anywhere to steer. Your chute aims for you."
            : "Drag on the left to steer. You plow automatically."
        case 1: hud.focus?.inside == true
            ? "Sweep back and forth to fill the ring. Score for your share!"
            : "Follow the arrow. Clear a zone for big points."
        case 2 where hud.career.strategy == "defense": "Pass near rivals. Your chute targets them before bonfires."
        case 2: game.oneThumb
            ? "Pass close to bonfires. Your chute aims for bonus points."
            : "Drag on the right to aim. Throw snow out of the zone."
        default: game.oneThumb
            ? "Finish the last patch for a bonus. Most points wins!"
            : "Feed fires for points or spray rivals to jam them."
        }
    }

    var body: some View {
        HStack(spacing: 8) {
            if step == 1, let target = hud.focus, !target.inside {
                Image(systemName: "arrow.right.circle.fill").font(.system(size: 26))
                    .foregroundStyle(Color.ice).rotationEffect(.radians(target.angle))
                    .accessibilityHidden(true)
            }
            VStack(alignment: .leading, spacing: 2) {
                Text("QUICK START   \(step + 1) / 4").font(.sign(11, 900)).foregroundStyle(Color.ice)
                Text(hint).font(.sign(14, 800)).fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 0)
            Button(step == 3 ? "Done" : "Skip", action: done)
                .font(.sign(14, 900)).foregroundStyle(Color.yellowSign).frame(minWidth: 44, minHeight: 44)
                .contentShape(.rect)
        }
        .padding(.leading, 12).padding(.trailing, 4).padding(.vertical, 7)
        .panel()
        .onChange(of: hud.focus?.inside, initial: true) { if hud.focus?.inside == true { entered = true } }
        .task(id: step) {
            do { try await Task.sleep(for: .seconds(step == 3 ? 6 : 3)) } catch { return }
            if ready { advance() } else { waiting = true }
        }
        .onChange(of: ready) { if waiting && ready { advance() } }
    }

    private func advance() {
        waiting = false
        if step < 3 { step += 1 } else { done() }
    }
}

private struct Chip: View {
    var css: String
    var body: some View { RoundedRectangle(cornerRadius: 3).fill(Color(css: css)).frame(width: 11, height: 11) }
}

private struct Board: View {
    var hud: Hud, rows: Int

    var body: some View {
        let all = Array(hud.board.enumerated())
        let mine = all.first { $0.element.you }
        let top = all.prefix(rows)
        let shown = if let mine, mine.offset >= rows { Array(top.dropLast()) + [mine] } else { Array(top) }
        VStack(spacing: 0) {
            ForEach(shown, id: \.element.slot) { i, r in
                HStack(spacing: 6) {
                    if i == 0, r.score > 0 {
                        Image(systemName: "crown.fill").font(.system(size: 12)).foregroundStyle(Color.yellowSign)
                            .frame(width: 15).accessibilityLabel("First")
                    } else {
                        Text("\(i + 1)").opacity(0.65).frame(width: 15, alignment: .trailing)
                    }
                    Chip(css: hud.colors[r.slot])
                    Text(r.name).font(.sign(13, r.you ? 900 : 600)).lineLimit(1)
                    Spacer(minLength: 2)
                    if r.bot { Text("bot").font(.sign(11, 600)).opacity(0.6) }
                    Text(r.score, format: .number).font(.sign(13, 800)).monospacedDigit()
                        .foregroundStyle(r.you ? Color.yellowSign : .snow)
                }
                .padding(.horizontal, 6)
                .frame(height: 22)
                .background(.white.opacity(r.you ? 0.16 : 0), in: .rect(cornerRadius: 6))
                .accessibilityElement(children: .combine)
            }
        }
        .font(.sign(13))
        .padding(4)
        .panel()
    }
}

private struct Corner: View {
    var hud: Hud, map: CGImage?

    var body: some View {
        let done = hud.zones.count { $0.state == 2 }
        VStack(spacing: 5) {
            if let map {
                Image(decorative: map, scale: 1).resizable().aspectRatio(1, contentMode: .fit).clipShape(.rect(cornerRadius: 7))
            }
            if let chain = hud.chain {
                HStack(spacing: 4) {
                    Image(systemName: "link")
                    Text(chain.count == 1 ? "Chain" : "×\(chain.count)")
                    Spacer(minLength: 0)
                    Text("\(chain.left)s").monospacedDigit()
                }
                .font(.sign(12, 900))
                .foregroundStyle(chain.count == 1 ? Color.ice : Color.yellowSign)
            }
            Bar(value: Double(done) / Double(max(1, hud.zones.count)), fill: .snow)
            HStack(spacing: 3) {
                Text("\(done)/\(hud.zones.count) zones")
                Spacer(minLength: 0)
                if !hud.over, !hud.sunny {
                    Image(systemName: "sun.max.fill").font(.system(size: 10)).offset(y: -1)
                    Text("\(hud.left / 60):\(hud.left % 60, format: .number.precision(.integerLength(2)))")
                }
            }
            .font(.sign(11.5))
            .lineLimit(1)
            .minimumScaleFactor(0.8)
            .monospacedDigit()
        }
        .padding(5)
        .panel()
    }
}

/// What I'm driving, how close the next one is, and how jammed I am.
private struct Machine: View {
    var me: Hud.Me, focus: Hud.Focus?, goldRush: Bool

    var body: some View {
        VStack(spacing: 6) {
            if me.jam > 0.02 {
                HStack(spacing: 8) {
                    Text(me.jam >= 0.5 ? "Dodge the spray!" : "Jam").offset(y: 1)
                    Bar(value: me.jam, fill: .white, track: .black.opacity(0.25))
                }
                .font(.sign(13, 800))
                .foregroundStyle(.white)
                .padding(.horizontal, 12)
                .frame(height: 26)
                .background(Color.redSign, in: .rect(cornerRadius: 9, style: .continuous))
            }
            VStack(spacing: 5) {
                if goldRush {
                    Label("Gold rush • Fires pay double", systemImage: "flame.fill")
                        .font(.sign(14, 900)).foregroundStyle(Color.yellowSign)
                } else if let focus {
                    HStack {
                        if focus.inside {
                            Image(systemName: "scope")
                        } else {
                            Image(systemName: "arrow.right.circle.fill").rotationEffect(.radians(focus.angle))
                        }
                        Text(focus.name)
                        Spacer()
                        Text("\(Int(focus.progress * 100))%").monospacedDigit()
                    }
                    .font(.sign(14, 900))
                    .foregroundStyle(Color.ice)
                }
                HStack {
                    Text(me.tierName).font(.sign(16, 900))
                    Spacer()
                    HStack(spacing: 3) {
                        ForEach(0 ..< 5) { i in
                            RoundedRectangle(cornerRadius: 2).fill(i <= me.tier ? Color.yellowSign : .white.opacity(0.2))
                                .frame(width: 9, height: 9)
                        }
                    }
                }
                Bar(value: me.xp, fill: .yellowSign)
            }
            .padding(.horizontal, 12)
            .padding(.top, 8)
            .padding(.bottom, 9)
            .panel()
        }
        .allowsHitTesting(false)
        .accessibilityElement(children: .combine)
    }
}

private struct Faces: View {
    let game: Game, done: () -> Void

    var body: some View {
        HStack(spacing: 6) {
            ForEach(0 ..< 4) { e in
                Button {
                    game.emote(e)
                    done()
                } label: {
                    Face(kind: e).stroke(style: .init(lineWidth: 2, lineCap: .round, lineJoin: .round)).frame(width: 22, height: 22)
                        .frame(width: 44, height: 44)
                        .panel(10)
                }
                .buttonStyle(Press())
                .accessibilityLabel(Face.words[e])
            }
        }
    }
}

private struct News: View {
    var news: Hud.News, colors: [String]

    var body: some View {
        let (plate, ink): (Color, Color) = switch news.kind {
        case .good: (.ice, .asphalt)
        case .bad: (.redSign, .white)
        case .info: (.snow, .asphalt)
        case .tier: (.yellowSign, .asphalt)
        case .round: (.asphalt, .snow)
        }
        HStack(spacing: 7) {
            if news.slot > 0, news.kind == .info || news.kind == .bad { Chip(css: colors[news.slot]) }
            if news.kind == .tier { Image(systemName: "chevron.up.2") }
            Text(news.text).offset(y: 1).minimumScaleFactor(0.75)
        }
        .font(news.kind == .tier ? .sign(22, 900) : .sign(news.kind == .info ? 13 : 16, 800))
        .lineLimit(1)
        .padding(.horizontal, news.kind == .tier ? 20 : 13)
        .padding(.vertical, news.kind == .tier ? 11 : 8)
        .foregroundStyle(ink)
        .background(plate, in: .rect(cornerRadius: 10, style: .continuous))
        .transition(.scale(scale: 0.6).combined(with: .opacity))
    }
}

private struct Results: View {
    var hud: Hud, short: Bool, leave: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: short ? 5 : 10) {
            Label(hud.results.first?.you == true ? "You won!" : "\(hud.results.first?.name ?? "") won",
                  systemImage: "crown.fill")
                .font(.sign(short ? 22 : 28, 900))
                .foregroundStyle(Color.yellowSign)
                .lineLimit(1)
                .minimumScaleFactor(0.75)
            VStack(spacing: 0) {
                ForEach(Array(hud.results.enumerated()), id: \.element.slot) { i, r in
                    if !short || i < 3 || r.you {
                        HStack(spacing: 8) {
                            Text("\(i + 1)").opacity(0.7).frame(width: 20, alignment: .trailing)
                            Chip(css: hud.colors[r.slot]).padding(2).background(.white, in: .rect(cornerRadius: 5))
                            Text(r.name).font(.sign(short ? 14 : 17, r.you ? 900 : 600)).lineLimit(1)
                            Spacer()
                            if r.bot { Text("bot").font(.sign(12, 600)).opacity(0.7) }
                            Text(r.score, format: .number).font(.sign(short ? 14 : 17, 800)).monospacedDigit()
                        }
                        .padding(.horizontal, 8)
                        .frame(height: short ? 21 : 26)
                        .foregroundStyle(r.you ? Color.asphalt : .white)
                        .background(r.you ? Color.ice : .clear, in: .rect(cornerRadius: 7))
                    }
                }
            }
            if let reward = hud.reward {
                VStack(alignment: .leading, spacing: 3) {
                    HStack {
                        Text("+\(reward.xp) XP").foregroundStyle(Color.yellowSign)
                        if reward.chainXp > 0 { Text("Chain +\(reward.chainXp)") }
                        if reward.missions > 0 {
                            Text("\(reward.missions) \(reward.missions == 1 ? "mission" : "missions")")
                        }
                        Spacer()
                        Text(reward.levelUp ? "Level up!  LV \(hud.career.level)" : "LV \(hud.career.level)")
                    }
                    .font(.sign(short ? 14 : 16, 900)).lineLimit(1).minimumScaleFactor(0.7)
                    LevelBar(career: hud.career)
                    if !reward.controls.isEmpty {
                        Text("New in Garage · \(reward.controls)").font(.sign(15, 900))
                            .foregroundStyle(Color.ice).lineLimit(1).minimumScaleFactor(0.75)
                    }
                    HStack {
                        if !reward.unlocked.isEmpty { Text("\(reward.unlocked) unlocked") }
                        Spacer()
                        if reward.record { Text("New best!") }
                    }
                    .font(.sign(14, 900)).foregroundStyle(Color.yellowSign)
                }
            }
            HStack {
                Text("Next round in \(hud.left)").monospacedDigit()
                Spacer()
                Button(action: leave) {
                    Text("Lobby").font(.sign(16, 900)).padding(.horizontal, 18).frame(height: 44)
                        .background(.white.opacity(0.15), in: .rect(cornerRadius: 12))
                }
                .buttonStyle(Press())
            }
        }
        .font(.sign(short ? 14 : 17))
        .foregroundStyle(.white)
        .padding(.horizontal, 20)
        .padding(.vertical, short ? 10 : 18)
        .frame(maxWidth: 420)
        .background(Color.asphalt, in: .rect(cornerRadius: 22))
        .overlay { RoundedRectangle(cornerRadius: 22).strokeBorder(Color.ice, lineWidth: 2) }
    }
}
