import SwiftUI
import StoreKit

/// The lobby, in the same hand as the HUD: lettering painted on the scene, trail signs and plowed snow. The web's
/// lobby.css follows the same plan.
struct TitleView: View {
    enum Board { case garage, missions, guide }
    let game: Game
    @State private var board: Board?
    /// Rows have slid in, and Play's path is plowed.
    @State private var arrived = false
    @Environment(\.accessibilityReduceMotion) private var calm
    @Environment(\.requestReview) private var requestReview
    @Environment(\.scenePhase) private var scene
    @AppStorage("reviewVersion") private var reviewVersion = ""
    @AppStorage("reviewAt") private var reviewAt = 0.0
    @AppStorage("garageSeen") private var garageSeen = 1
    @AppStorage("learned") private var learned = false

    private var idle: Bool { game.phase == .title && scene == .active && board == nil }
    private var busy: Bool { game.phase == .connecting }

    private static let art: UIImage? = {
        guard let path = Bundle.main.path(forResource: "resort", ofType: "webp") else { return nil }
        return UIImage(contentsOfFile: path)
    }()

    /// Sizes for one screen. Lettering is measured in `k`, which is about a line of small text.
    private struct Plan {
        var wide: Bool, short: Bool, k: CGFloat
        init(_ s: CGSize) {
            let (w, h) = (s.width, s.height)
            wide = w > h
            short = wide && h < 520
            k = !wide ? min(25, max(14, min(w * 0.041, h * 0.019)))
                : short ? min(15, max(10.5, h * 0.031))
                : min(24, max(12, min(w * 0.0145, h * 0.021)))
        }
    }

    var body: some View {
        GeometryReader { full in
            let size = CGSize(width: full.size.width + full.safeAreaInsets.leading + full.safeAreaInsets.trailing,
                              height: full.size.height + full.safeAreaInsets.top + full.safeAreaInsets.bottom)
            let plan = Plan(size)
            ZStack {
                scenery(plan, size, logoFoot: full.safeAreaInsets.top + 8 + logo(plan, full.size) * 0.54)
                    .frame(width: full.size.width, height: full.size.height, alignment: .topLeading)
                    .offset(x: -full.safeAreaInsets.leading, y: -full.safeAreaInsets.top)
                if board == nil {
                    menu(plan, full.size).transition(.move(edge: .leading))
                    options(plan)
                } else {
                    Color.clear.contentShape(.rect).ignoresSafeArea()
                        .onTapGesture(perform: close).accessibilityHidden(true)
                    boards
                        .frame(maxWidth: plan.wide ? min(plan.short ? 480 : 560, full.size.width * 0.62) : 560)
                        .padding(.top, 22).padding(.bottom, plan.short ? 4 : 12)
                        .padding(.leading, plan.wide && !plan.short ? 34 : 12).padding(.trailing, 14)
                        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: plan.wide ? .leading : .center)
                        // Without this a board that scrolls shows its contents in place before the board slides in.
                        .geometryGroup()
                        .transition(.move(edge: .leading))
                }
            }
        }
        .animation(calm ? nil : .snappy(duration: 0.26), value: board)
        .onAppear { arrived = true }
        // Rounds restart automatically. Ask only back at a quiet lobby after actual play.
        .task(id: idle) {
            guard idle, game.finishedSession, game.note.isEmpty, (game.career?.rounds ?? 0) >= 2,
                  let version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String,
                  version != reviewVersion, Date().timeIntervalSince1970 - reviewAt > 120 * 86400 else { return }
            do { try await Task.sleep(for: .seconds(2)) } catch { return }
            guard idle else { return }
            reviewAt = Date().timeIntervalSince1970
            reviewVersion = version
            requestReview()
        }
    }

    private func open(_ to: Board) {
        game.tick()
        if to == .garage { garageSeen = game.career?.level ?? 1 }
        board = to
    }
    private func close() { board = nil }

    @ViewBuilder private var boards: some View {
        switch board {
        case .garage:
            if let c = game.career { Garage(career: c, equip: game.equip, strategy: game.strategy, close: close) }
        case .missions:
            if let c = game.career { Missions(career: c, close: close) }
        case .guide:
            Guide(career: game.career, close: close) {
                learned = false
                close()
            }
        case nil: EmptyView()
        }
    }

    // MARK: The scene

    /// The picture, cropped to suit the screen, with my name pinned over my machine as names are in play.
    private func scenery(_ plan: Plan, _ s: CGSize, logoFoot: CGFloat) -> some View {
        let w = plan.wide ? max(s.width, s.height * 16 / 9) : max(s.width, s.height * 0.66 * 16 / 9)
        let h = w * 9 / 16
        let ratio = s.width / s.height
        let x = (s.width - w) * (!plan.wide ? 0.83 : ratio < 1.45 ? 0.58 : 0.5)
        let y = plan.wide ? (s.height - h) * (ratio >= 2 ? 0 : 0.3) : max(s.height * 0.19, logoFoot + plan.k * 3.4 - h * 0.125)
        return ZStack(alignment: .topLeading) {
            LinearGradient(colors: [Color(hex: 0x0260D4), Color(hex: 0x499CFF), Color(hex: 0xEEF7FF), Color(hex: 0xC2DCFF)],
                           startPoint: .top, endPoint: .bottom)
            if let art = Self.art {
                Image(uiImage: art).resizable().frame(width: w, height: h)
                    .mask {
                        if plan.wide { Color.white } else {
                            LinearGradient(stops: [.init(color: .clear, location: 0), .init(color: .white, location: 0.12),
                                                   .init(color: .white, location: 0.72), .init(color: .clear, location: 0.97)],
                                           startPoint: .top, endPoint: .bottom)
                        }
                    }
                    .accessibilityHidden(true)
                    .offset(x: x, y: y)
            }
            if board == nil || (plan.wide && !plan.short) {
                who(plan)
                    .frame(width: 340, height: 100, alignment: .bottom)
                    .offset(x: x + w * 0.666 - 170, y: y + h * 0.125 - 100)
            }
        }
        .frame(width: s.width, height: s.height, alignment: .topLeading)
        .clipped()
    }

    private func who(_ plan: Plan) -> some View {
        let k = plan.k
        let level = Painted("Lv \(game.career?.level ?? 1)", k * (plan.short ? 1.3 : 1), .yellowSign)
        return VStack(spacing: k * 0.3) {
            HStack(spacing: k * 0.5) {
                if plan.short { level }
                Painted(game.nameText, k * 1.6)
            }
            .overlay(alignment: .trailing) {
                Button {
                    game.tick()
                    game.reroll()
                } label: {
                    Image(systemName: "dice.fill").font(.system(size: max(20, k * 1.35))).foregroundStyle(Color.snow).rimmed()
                        .rotationEffect(.degrees(10)).frame(width: 48, height: 48).contentShape(.rect)
                }
                .buttonStyle(Press())
                .accessibilityLabel("Another name")
                .disabled(busy)
                .offset(x: 48)
            }
            if !plan.short, let c = game.career {
                HStack(spacing: k * 0.7) {
                    level
                    Strip(at: c.target > 0 ? Double(c.progress) / Double(c.target) : 1, paint: .yellowSign).frame(width: k * 7)
                }
                .accessibilityElement(children: .combine)
            }
        }
        .fixedSize()
    }

    // MARK: The menu

    private func options(_ plan: Plan) -> some View {
        let layout = plan.wide && !plan.short ? AnyLayout(HStackLayout(spacing: 4)) : AnyLayout(VStackLayout(spacing: 0))
        func mark(_ symbol: String) -> some View {
            Image(systemName: symbol).font(.system(size: max(23, plan.k * 1.5), weight: .heavy)).foregroundStyle(Color.snow)
                .rimmed().frame(width: 48, height: 48).contentShape(.rect)
        }
        return layout {
            Button { open(.guide) } label: { mark("questionmark.circle") }
                .accessibilityLabel("How to play").disabled(busy)
            Button {
                game.sound.toggle()
                game.tick()
            } label: { mark(game.sound ? "speaker.wave.2.fill" : "speaker.slash.fill") }
                .accessibilityLabel("Sound").accessibilityValue(game.sound ? "On" : "Off")
        }
        .buttonStyle(Press())
        .padding(.trailing, plan.short ? 0 : 8).padding(.top, 6)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topTrailing)
    }

    private func logo(_ plan: Plan, _ s: CGSize) -> CGFloat {
        !plan.wide ? min(s.width * 0.68, s.height * 0.34)
            : plan.short ? min(s.width * 0.38, (s.height - 214) * 1.85) : min(plan.k * 35, s.width * 0.44)
    }

    private func menu(_ plan: Plan, _ s: CGSize) -> some View {
        let k = plan.k
        let fresh = game.career.map { c in
            (c.strategies.map(\.level) + c.skins.map(\.level)).contains { garageSeen < $0 && $0 <= c.level }
        } ?? false
        return VStack(alignment: .leading, spacing: 0) {
            Image(uiImage: UIImage(named: "Wordmark.png") ?? UIImage()).resizable().scaledToFit()
                .frame(width: logo(plan, s)).accessibilityLabel("Plowdown")
                // The picture has a sliver of nothing on its left: this puts the wordmark's foot in line with the rows.
                .padding(.leading, -logo(plan, s) * 0.015)
            if !plan.wide { Spacer(minLength: 0) }
            if plan.wide, !plan.short {
                Painted("Clear zones. Bury rivals. Take the crown.", k * 1.15).padding(.top, k * 0.6).padding(.bottom, k * 1.7)
            }
            VStack(alignment: .leading, spacing: 0) {
                play(k).modifier(Arrive(row: 0, on: arrived || calm))
                row(1, k, "Play offline", .init(.circle, "person.fill", 0), game.solo)
                row(2, k, "Garage", .init(.square, "wrench.and.screwdriver.fill", 0), fresh: fresh) { open(.garage) }
                    .disabled(busy)
                row(3, k, "Missions", .init(.diamond, "trophy.fill", 0)) { open(.missions) }
                    .disabled(busy)
            }
            if !game.note.isEmpty {
                Text(game.note).font(.sign(16, 800)).padding(.horizontal, 8).plate().padding(.top, 6)
            }
        }
        .padding(.leading, plan.short ? 12 : plan.wide ? max(24, s.width * 0.042) : s.width * 0.06)
        .padding(.top, plan.wide ? 0 : 8).padding(.bottom, plan.wide ? 0 : 12)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
    }

    /// A path plowed in from the edge of the screen. It's finished when the server answers.
    private func play(_ k: CGFloat) -> some View {
        let size = k * 3.1
        let short: CGFloat = busy ? 0 : arrived || calm ? size * 0.6 : size * 6
        return Button {
            game.tick()
            game.play()
        } label: {
            Painted(busy ? "Connecting" : "Play online", size)
                .frame(minHeight: max(48, size * 1.45))
                .padding(.trailing, size * 1.25)
                .background {
                    Plowed(short: short, edge: max(3, size * 0.09), square: true).padding(.leading, -500)
                        .animation(calm ? nil : .easeOut(duration: busy ? 6 : 0.7), value: short)
                }
                .contentShape(.rect)
        }
        .buttonStyle(Press())
        .accessibilityLabel(busy ? "Connecting" : "Play online")
        .disabled(busy)
        .padding(.bottom, size * 0.14)
    }

    private func row(_ i: Int, _ k: CGFloat, _ title: String, _ sign: TrailSign, fresh: Bool = false,
                     _ action: @escaping () -> Void) -> some View {
        let size = k * 1.95
        return Button {
            game.tick()
            action()
        } label: {
            HStack(spacing: size * 0.45) {
                TrailSign(sign.kind, sign.symbol, size * 1.5)
                Painted(title, size)
                if fresh { Painted("NEW", size * 0.6, .yellowSign) }
            }
            .frame(minHeight: max(44, size * 1.9))
            .padding(.trailing, size * 1.3)
            .contentShape(.rect)
        }
        .buttonStyle(Row())
        .accessibilityLabel(title)
        .modifier(Arrive(row: i, on: arrived || calm))
    }

    /// The path is plowed in under the row you're pressing.
    private struct Row: ButtonStyle {
        func makeBody(configuration: Configuration) -> some View {
            configuration.label
                .background {
                    if configuration.isPressed { Plowed(edge: 3.5, square: true).padding(.vertical, 3).padding(.leading, -500) }
                }
                .scaleEffect(configuration.isPressed ? 0.97 : 1, anchor: .leading)
        }
    }

    /// Rows slide in one after another.
    private struct Arrive: ViewModifier {
        var row: Int, on: Bool
        func body(content: Content) -> some View {
            content.offset(x: on ? 0 : -500)
                .animation(.snappy(duration: 0.32, extraBounce: 0.1).delay(Double(row) * 0.045), value: on)
        }
    }
}
