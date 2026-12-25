import SwiftUI

/// One flat board from the race hut, with nothing boxed inside it. It takes the menu's place.
private struct Board<Content: View>: View {
    var title: String, close: () -> Void
    @ViewBuilder var content: () -> Content
    @Environment(\.verticalSizeClass) private var height

    var body: some View {
        let inside = VStack(alignment: .leading, spacing: 18, content: content)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, 14).padding(.top, 22).padding(.bottom, 12)
        ViewThatFits(in: .vertical) {
            inside
            ScrollView { inside }
        }
        .font(.sign(16, 600))
        .board(title, height == .compact ? 32 : 40)
        .overlay(alignment: .topTrailing) {
            Button(action: close) { TrailSign(.patrol, "xmark", 46).padding(6).contentShape(.rect) }
                .buttonStyle(Press())
                .keyboardShortcut(.cancelAction)
                .accessibilityLabel("Close")
                .offset(x: 16, y: -26)
        }
        .accessibilityElement(children: .contain)
        .accessibilityAddTraits(.isModal)
        .accessibilityAction(.escape, close)
    }
}

/// A side-on paint sample with the same body and trim as the machine. The web draws the same one.
private struct Machine: View {
    var color: Color, accent: Color

    var body: some View {
        Canvas { c, size in
            let k = min(size.width / 124, size.height / 76)
            c.translateBy(x: (size.width - 124 * k) / 2, y: (size.height - 76 * k) / 2)
            c.scaleBy(x: k, y: k)
            func shape(_ at: [CGFloat]) -> Path {
                Path { p in p.addLines(stride(from: 0, to: at.count, by: 2).map { CGPoint(x: at[$0], y: at[$0 + 1]) }); p.closeSubpath() }
            }
            func wheels(_ big: CGFloat, _ small: CGFloat, _ fill: Color) {
                for (x, y, r) in [(33.0, 55.0, big), (72.0, 59.0, small)] {
                    c.fill(Path(ellipseIn: CGRect(x: x - r, y: y - r, width: r * 2, height: r * 2)), with: .color(fill))
                }
            }
            c.fill(shape([22, 46, 12, 20, 8, 20, 5, 10, 20, 10, 31, 32, 59, 32, 59, 46]), with: .color(.asphalt))
            for body in [[15, 36, 50, 36, 55, 22, 76, 22, 82, 46, 101, 46, 101, 59, 15, 59],
                         [70, 41, 77, 12, 89, 4, 105, 10, 101, 19, 91, 16, 84, 43],
                         [83, 40, 91, 29, 112, 29, 118, 65, 87, 65]] as [[CGFloat]] {
                c.fill(shape(body), with: .color(color))
                c.stroke(shape(body), with: .color(.asphalt), style: .init(lineWidth: 3, lineJoin: .round))
            }
            c.fill(shape([106, 38, 109, 58, 94, 58, 93, 38]), with: .color(.asphalt))
            for trim in [[55, 27, 66, 27, 59, 46, 48, 46], [93, 31, 102, 31, 102, 35, 93, 35],
                         [83, 11, 89, 7, 100, 11, 98, 14]] as [[CGFloat]] {
                c.fill(shape(trim), with: .color(accent))
            }
            wheels(16, 12, .asphalt)
            wheels(8, 6, accent)
            wheels(4, 3, .asphalt)
        }
        .accessibilityHidden(true)
    }
}

/// The machine, its paints and the four chute signs. What you touch is what's described, locked or not.
struct Garage: View {
    var career: Hud.Career, equip: (Int) -> Void, strategy: (Int) -> Void, close: () -> Void
    @State private var paint: Int
    @State private var chute: Int
    @Environment(\.verticalSizeClass) private var height

    init(career: Hud.Career, equip: @escaping (Int) -> Void, strategy: @escaping (Int) -> Void, close: @escaping () -> Void) {
        (self.career, self.equip, self.strategy, self.close) = (career, equip, strategy, close)
        paint = career.skin
        chute = career.strategies.firstIndex { $0.id == career.strategy } ?? 0
    }

    var body: some View {
        Board(title: "Garage", close: close) {
            VStack(spacing: 10) {
                let look = career.skins[paint]
                Machine(color: Color(css: look.color), accent: Color(css: look.accent))
                    .frame(height: height == .compact ? 84 : 150)
                caption(look.name, look.level)
                HStack(spacing: 0) {
                    ForEach(Array(career.skins.enumerated()), id: \.offset) { i, skin in
                        let locked = skin.level > career.level
                        Button {
                            paint = i
                            if !locked { equip(i) }
                        } label: { chip(skin, locked, lift: i == paint ? 6 : i == career.skin ? 3 : 0) }
                            .accessibilityLabel(locked ? "\(skin.name), unlocks at level \(skin.level)" : skin.name)
                            .accessibilityAddTraits(i == career.skin ? .isSelected : [])
                    }
                }
            }
            VStack(spacing: 8) {
                HStack {
                    ForEach(Array(career.strategies.enumerated()), id: \.offset) { i, choice in
                        let locked = choice.level > career.level
                        Button {
                            chute = i
                            if !locked { strategy(i) }
                        } label: { sign(choice, locked, look: i == chute) }
                            .frame(maxWidth: .infinity)
                            .accessibilityLabel(locked ? "\(choice.name), unlocks at level \(choice.level)" : choice.name)
                            .accessibilityAddTraits(choice.id == career.strategy ? .isSelected : [])
                    }
                }
                let look = career.strategies[chute]
                caption(look.name, look.level)
                // As tall as two lines, so the board doesn't jump between signs.
                Text(look.detail).lineLimit(2, reservesSpace: height != .compact)
                Text(career.touchTip + (career.nextStrategy == nil ? "" : " Tap the strategy button during play to switch."))
            }
            .fixedSize(horizontal: false, vertical: true)
        }
        .multilineTextAlignment(.center)
        .buttonStyle(Press())
        .sensoryFeedback(.selection, trigger: paint)
        .sensoryFeedback(.selection, trigger: chute)
    }

    private func caption(_ name: String, _ level: Int) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: 8) {
            Text(name).font(.sign(21, 900))
            if level > career.level { Text("Unlocks at level \(level)").font(.sign(16, 700)) }
        }
    }

    private func lock(_ size: CGFloat) -> some View {
        Image(systemName: "lock.fill").font(.system(size: size * 0.55, weight: .bold)).foregroundStyle(Color.snow)
            .frame(width: size, height: size).background(Color.asphalt)
    }

    private func chip(_ skin: Hud.Skin, _ locked: Bool, lift: CGFloat) -> some View {
        ZStack {
            Slant().fill(Color.asphalt).offset(y: lift)
            Slant().fill(Color.asphalt)
            Slant(inset: 3).fill(Color(css: skin.color))
            Slant(inset: 3).fill(Color(css: skin.accent))
                .mask { GeometryReader { g in Slant().frame(width: g.size.height * 0.45 + 8).offset(x: g.size.width - g.size.height * 0.45 - 20) } }
            if locked { lock(22) }
        }
        .frame(height: 46)
        .padding(.horizontal, -7)
        .offset(y: -lift)
        .padding(.horizontal, 2)
        .animation(.snappy(duration: 0.12), value: lift)
    }

    private func sign(_ choice: Hud.Strategy, _ locked: Bool, look: Bool) -> some View {
        TrailSign(chute: choice.id, 56)
            .overlay(alignment: .bottomTrailing) { if locked { lock(24).offset(x: 9, y: 7) } }
            .scaleEffect(look ? 1 : choice.id == career.strategy ? 0.9 : 0.8)
            .padding(.bottom, 14)
            .overlay(alignment: .bottom) {
                if look {
                    Path { $0.addLines([CGPoint(x: 0, y: 8), CGPoint(x: 8, y: 0), CGPoint(x: 16, y: 8)]) }
                        .fill(Color.asphalt).frame(width: 16, height: 8)
                }
            }
            .animation(.snappy(duration: 0.12), value: look)
    }
}

struct Missions: View {
    var career: Hud.Career, close: () -> Void

    var body: some View {
        Board(title: "Missions", close: close) {
            line("Level \(career.level)", "", career.progress, career.target, " XP")
            ForEach(career.missions, id: \.title) { line($0.title, "+\($0.xp) XP", $0.value, $0.target) }
            HStack {
                stat("Rounds", career.rounds, .leading)
                stat("Wins", career.wins, .center)
                stat("Best score", career.best, .trailing)
            }
            Text("Finish a round to bank XP. Each mission you complete is replaced by a new one.")
        }
    }

    private func line(_ title: String, _ reward: String, _ value: Int, _ target: Int, _ unit: String = "") -> some View {
        VStack(alignment: .leading, spacing: 5) {
            HStack(alignment: .firstTextBaseline) {
                Text(title).font(.sign(20, 900))
                Spacer(minLength: 6)
                Text(reward).font(.sign(16, 900)).fixedSize()
            }
            HStack(spacing: 14) {
                Strip(at: target > 0 ? Double(value) / Double(target) : 1, paint: .yellowSign, height: 13)
                Text(target > 0 ? "\(value.formatted()) / \(target.formatted())\(unit)" : "Max level").font(.sign(15, 700)).monospacedDigit().fixedSize()
            }
        }
        .accessibilityElement(children: .combine)
    }

    private func stat(_ title: String, _ value: Int, _ side: HorizontalAlignment) -> some View {
        VStack(alignment: side, spacing: 0) {
            Text(value, format: .number).font(.sign(32, 900))
            Text(title)
        }
        .frame(maxWidth: .infinity, alignment: .init(horizontal: side, vertical: .center))
        .accessibilityElement(children: .combine)
    }
}

struct Guide: View {
    @AppStorage("showFPS") private var showFPS = false
    var career: Hud.Career?
    var close: () -> Void, replay: () -> Void

    var body: some View {
        Board(title: "How to play", close: close) {
            Text("Most points wins. Clear snow to score and upgrade your machine as you drive.").font(.sign(18, 800))
            if let career {
                tip(.circle, "steeringwheel", "Drive through snow", career.touchTip +
                    " Aim near straight up, down, left or right to line up a pass. Lift to hold that course.")
            }
            tip(.circle, "flag.checkered", "Finish zones for big points",
                "The snowball behind you shows what your ground is worth. It pours into your score at 95% clear. Finish the zone for a bonus. Gold zones pay 50% more.")
            tip(.circle, "sun.max.fill", "Catch the final rush",
                "The sun melts the remaining snow. Fires pay double in Gold Rush. Highest score when the snow runs out wins.")
            tip(.square, "scope", "Chute controls",
                "At level 2, tap the strategy button during play to switch. Unlock Manual in the Garage at level 3.")
            tip(.square, "flame.fill", "Feed fires and jam rivals",
                "Throw snow into fires for points or onto rivals to stall them. Keep spraying a stalled rival to bury them.")
            tip(.diamond, "arrow.triangle.2.circlepath", "Steal a patch",
                "Cover a rival’s tracks, then plow the fresh snow within about six seconds. If it melts first, the rival keeps the patch.")
            tip(.diamond, "link", "Chain zones",
                "Help finish another zone within 20 seconds for 10 extra career XP. Each link restarts the clock.")
            Toggle("Show frame rate", isOn: $showFPS).toggleStyle(Tick())
            Push(title: "Coach me next round", action: replay).frame(maxWidth: .infinity)
            HStack(spacing: 24) {
                ForEach(["Support", "Privacy"], id: \.self) { page in
                    if let url = URL(string: "\(Net.site)/\(page.lowercased())") { Link(page, destination: url).underline() }
                }
            }
            .font(.sign(16, 800)).tint(.asphalt).frame(maxWidth: .infinity, minHeight: 44)
        }
    }

    private func tip(_ kind: TrailSign.Kind, _ symbol: String, _ title: String, _ detail: String) -> some View {
        HStack(alignment: .top, spacing: 14) {
            TrailSign(kind, symbol, 42).accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 3) {
                Text(title).font(.sign(19, 900))
                Text(detail)
            }
        }
        .accessibilityElement(children: .combine)
    }

    /// A box to tick, painted like the board.
    private struct Tick: ToggleStyle {
        func makeBody(configuration: Configuration) -> some View {
            Button { configuration.isOn.toggle() } label: {
                HStack(spacing: 14) {
                    Image(systemName: "checkmark").font(.system(size: 17, weight: .black)).opacity(configuration.isOn ? 1 : 0)
                        .frame(width: 30, height: 30).background(configuration.isOn ? Color.yellowSign : .snow)
                        .padding(3).background(Color.asphalt).frame(width: 42)
                    configuration.label.font(.sign(18, 900))
                }
                .frame(minHeight: 44).contentShape(.rect)
            }
            .buttonStyle(Press())
            .accessibilityAddTraits(configuration.isOn ? .isSelected : [])
        }
    }
}
