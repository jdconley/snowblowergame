import SwiftUI
import StoreKit

struct TitleView: View {
    let game: Game
    @State private var garage = false
    @State private var guide = false
    @Environment(\.requestReview) private var requestReview
    @Environment(\.scenePhase) private var scene
    @AppStorage("reviewVersion") private var reviewVersion = ""
    @AppStorage("reviewAt") private var reviewAt = 0.0
    @AppStorage("garageSeen") private var garageSeen = 1
    @AppStorage("learned") private var learned = false

    private var idle: Bool { game.phase == .title && scene == .active && !garage && !guide }

    private static let art: UIImage? = {
        guard let path = Bundle.main.path(forResource: "resort", ofType: "webp") else { return nil }
        return UIImage(contentsOfFile: path)
    }()

    var body: some View {
        GeometryReader { g in
            let wide = g.size.width > g.size.height
            let short = g.size.height < 460
            VStack(spacing: short ? 8 : 16) {
                wordmark(height: g.size.height, short: short)
                if !wide { Spacer(minLength: 0) }
                controls(short)
            }
            .frame(maxWidth: wide ? min(g.size.width * 0.54, 440) : 480)
            .padding(.horizontal, wide ? 14 : 20)
            .padding(.vertical, short ? 6 : 4)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: wide ? .leading : .center)
            .background {
                backdrop(wide: wide).ignoresSafeArea()
            }
        }
        .sheet(isPresented: $garage) {
            if let career = game.career { Garage(career: career, equip: game.equip, strategy: game.strategy) }
        }
        .sheet(isPresented: $guide) {
            Guide(career: game.career) {
                learned = false
                guide = false
            }
        }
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

    private func backdrop(wide: Bool) -> some View {
        GeometryReader { g in
            LinearGradient(colors: [.rallyBlue, .ice, .white, .rallyBlue], startPoint: .top, endPoint: .bottom)
            if let art = Self.art {
                let h = g.size.height, w = g.size.width
                let size = wide ? max(h, w * 9 / 16) : max(h * 0.58, w * 0.95)
                Image(uiImage: art).resizable().scaledToFit()
                    .frame(width: size * 16 / 9, height: size)
                    .mask {
                        LinearGradient(colors: wide ? [.white] : [.clear, .white, .white, .white, .white, .white, .white, .clear],
                                       startPoint: .top, endPoint: .bottom)
                    }
                    .position(x: wide ? w * 0.5 : w * 0.5 - size * 0.35, y: wide ? h * 0.5 : h * 0.48)
            }
        }
        .clipped()
    }

    private func wordmark(height: CGFloat, short: Bool) -> some View {
        VStack(spacing: -4) {
            Image(uiImage: UIImage(named: "Wordmark.png") ?? UIImage()).resizable().scaledToFit()
                .frame(height: short ? max(60, height - (game.note.isEmpty ? 228 : 252)) : min(height * 0.18, 210))
                .accessibilityLabel("Plowdown")
            if !short {
                Text("Clear zones. Bury rivals. Take the crown.")
                    .font(.sign(15, 900)).lineLimit(1).minimumScaleFactor(0.8)
                    .padding(.horizontal, 12).padding(.top, 6).padding(.bottom, 4)
                    .panel(8).rotationEffect(.degrees(-3))
            }
        }
    }

    private func controls(_ short: Bool) -> some View {
        VStack(spacing: short ? 6 : 10) {
            HStack(spacing: 10) {
                if let c = game.career {
                    Text("LV \(c.level)").font(.sign(14, 900)).padding(.horizontal, 9).frame(height: 28)
                        .foregroundStyle(Color.asphalt).background(Color.ice, in: .capsule)
                }
                Text(game.nameText).font(.sign(18, 900)).lineLimit(1).minimumScaleFactor(0.8)
                Spacer(minLength: 0)
                Button { game.reroll() } label: {
                    Image(systemName: "dice.fill").font(.system(size: 20)).frame(width: 44, height: 44)
                        .background(.white.opacity(0.13), in: .rect(cornerRadius: 12))
                }
                .accessibilityLabel("Another name")
                .disabled(game.phase == .connecting)
            }
            .padding(.leading, 4)
            if let c = game.career { LevelBar(career: c) }

            Button { game.play() } label: {
                Label(game.phase == .connecting ? "Connecting…" : "PLAY ONLINE", systemImage: "play.fill")
                    .font(.system(size: short ? 19 : 23, weight: .black, design: .rounded).italic())
                    .frame(maxWidth: .infinity, minHeight: short ? 44 : 60)
                    .foregroundStyle(Color.asphalt)
                    .background {
                        RoundedRectangle(cornerRadius: 15).fill(Color.yellowSign.gradient)
                            .shadow(color: Color(hex: 0xE4870D), radius: 0, y: 4)
                    }
            }
            .padding(.bottom, 4)
            .disabled(game.phase == .connecting)

            if !game.note.isEmpty {
                Text(game.note).foregroundStyle(Color.yellowSign).font(.sign(14, 800)).minimumScaleFactor(0.7)
            }
            HStack(spacing: 6) {
                menuButton("Offline", "person.fill") { game.solo() }
                Group {
                    menuButton("Garage", "wrench.and.screwdriver.fill") {
                        garageSeen = game.career?.level ?? 1
                        garage = true
                    }
                    .overlay(alignment: .topTrailing) {
                        if let c = game.career, (c.strategies.map(\.level) + c.skins.map(\.level))
                            .contains(where: { garageSeen < $0 && $0 <= c.level }) {
                            Circle().fill(Color.redSign).frame(width: 11, height: 11)
                                .overlay(Circle().stroke(.white, lineWidth: 2)).allowsHitTesting(false)
                        }
                    }
                    menuButton("How to play", "questionmark.circle.fill") { guide = true }
                }
                .disabled(game.phase == .connecting)
            }
        }
        .buttonStyle(Press())
        .padding(short ? 10 : 15)
        .background(Color.asphalt.opacity(0.96), in: .rect(cornerRadius: 24))
        .overlay { RoundedRectangle(cornerRadius: 24).strokeBorder(Color.ice.opacity(0.5), lineWidth: 2) }
        .foregroundStyle(Color.snow)
        .shadow(color: .asphalt.opacity(0.35), radius: 8, y: 6)
    }

    private func menuButton(_ title: String, _ icon: String, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            VStack(spacing: 3) {
                Image(systemName: icon).font(.system(size: 16, weight: .bold)).foregroundStyle(Color.ice)
                Text(title).font(.sign(14, 800)).lineLimit(1).minimumScaleFactor(0.8)
            }
            .frame(maxWidth: .infinity, minHeight: 48)
            .background(.white.opacity(0.1), in: .rect(cornerRadius: 12))
        }
    }
}

struct LevelBar: View {
    var career: Hud.Career
    var body: some View {
        HStack(spacing: 10) {
            Bar(value: career.target > 0 ? Double(career.progress) / Double(career.target) : 1, fill: .ice)
            Text(career.target > 0 ? "\(career.progress) / \(career.target) XP" : "Max level")
                .font(.sign(13, 900)).foregroundStyle(Color.ice)
                .fixedSize()
        }
    }
}
