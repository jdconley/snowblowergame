import SwiftUI

struct HudView: View {
    let game: Game
    @Environment(\.horizontalSizeClass) private var width
    @Environment(\.verticalSizeClass) private var height
    @State private var faces = false

    var body: some View {
        let big = width == .regular && height == .regular
        let portrait = height == .regular && !big
        ZStack {
            if let hud = game.hud {
                // Pressure closes in from the edges.
                RadialGradient(colors: [.clear, .redSign.opacity(0.75)], center: .center, startRadius: 180, endRadius: 560)
                    .opacity((hud.me?.status == 1 ? 1 : hud.me?.jam ?? 0) * 0.9)
                    .ignoresSafeArea()
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)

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

                Corner(hud: hud, map: game.map).frame(width: big ? 180 : 118).allowsHitTesting(false)
                    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topTrailing)

                Group {
                    if let me = hud.me { Machine(me: me) }
                }
                .frame(width: portrait ? 300 : 260)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)

                VStack(spacing: 6) {
                    ForEach(game.news.reversed()) { News(news: $0, colors: hud.colors) }
                }
                .padding(.top, portrait ? 176 : 0)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
                .animation(.snappy(duration: 0.25, extraBounce: 0.15), value: game.news.map(\.id))
                .allowsHitTesting(false)

                if hud.over, !hud.results.isEmpty {
                    Results(hud: hud, short: height == .compact)
                        .transition(.scale(scale: 0.9).combined(with: .opacity))
                        .allowsHitTesting(false)
                }
                if game.waiting {
                    Text("Reconnecting").font(.sign(21, 900)).padding(.horizontal, 30).padding(.vertical, 20)
                        .sign(.yellowSign, line: .asphalt)
                }
            }
        }
        .padding(.horizontal, 8)
        .padding(.vertical, height == .compact ? 10 : 4)
        .animation(.snappy(duration: 0.3), value: game.hud?.over)
        .animation(.snappy(duration: 0.2), value: faces)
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
                    Text("\(i + 1)").opacity(0.65).frame(width: 15, alignment: .trailing)
                    Chip(css: hud.colors[r.slot])
                    Text(r.name).font(.sign(13, r.you ? 900 : 600)).lineLimit(1)
                    Spacer(minLength: 2)
                    if r.bot { Text("bot").font(.sign(11, 600)).opacity(0.6) }
                    Text(r.score, format: .number).font(.sign(13, 800)).monospacedDigit()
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
    var me: Hud.Me

    var body: some View {
        VStack(spacing: 6) {
            if me.jam > 0.02 {
                HStack(spacing: 8) {
                    Text("Jam").offset(y: 1)
                    Bar(value: me.jam, fill: .white, track: .black.opacity(0.25))
                }
                .font(.sign(13, 800))
                .foregroundStyle(.white)
                .padding(.horizontal, 12)
                .frame(height: 26)
                .background(Color.redSign, in: .rect(cornerRadius: 9, style: .continuous))
            }
            VStack(spacing: 5) {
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
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(me.tierName), \(Int(me.xp * 100)) percent to the next machine")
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
        case .good: (.orangeSign, .asphalt)
        case .bad: (.redSign, .white)
        case .info: (.snow, .asphalt)
        case .tier: (.yellowSign, .asphalt)
        case .round: (.asphalt, .snow)
        }
        HStack(spacing: 7) {
            if news.slot > 0, news.kind == .info || news.kind == .bad { Chip(css: colors[news.slot]) }
            Text(news.text).offset(y: 1)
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
    var hud: Hud, short: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: short ? 5 : 10) {
            Text(hud.results.first?.you == true ? "You won" : "\(hud.results.first?.name ?? "") won")
                .font(.sign(short ? 22 : 30, 900))
            VStack(spacing: 0) {
                ForEach(Array(hud.results.enumerated()), id: \.element.slot) { i, r in
                    HStack(spacing: 8) {
                        Text("\(i + 1)").opacity(0.7).frame(width: 20, alignment: .trailing)
                        Chip(css: hud.colors[r.slot]).padding(2).background(.white, in: .rect(cornerRadius: 5))
                        Text(r.name).font(.sign(short ? 14 : 17, r.you ? 900 : 600)).lineLimit(1)
                        Spacer()
                        if r.bot { Text("bot").font(.sign(12, 600)).opacity(0.7) }
                        Text(r.score, format: .number).font(.sign(short ? 14 : 17, 800)).monospacedDigit()
                    }
                    .padding(.horizontal, 8)
                    .frame(height: short ? 22 : 30)
                    .foregroundStyle(r.you ? Color.greenSign : .white)
                    .background(r.you ? .white : .clear, in: .rect(cornerRadius: 7))
                }
            }
            Text("Next round in \(hud.left)").monospacedDigit()
        }
        .font(.sign(short ? 14 : 17))
        .foregroundStyle(.white)
        .padding(.horizontal, 24)
        .padding(.vertical, short ? 16 : 24)
        .frame(maxWidth: 420)
        .sign(.greenSign, line: .white)
    }
}
