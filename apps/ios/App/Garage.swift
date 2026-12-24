import SwiftUI

private struct Sheet<Content: View>: View {
    var title: String
    @ViewBuilder var content: () -> Content
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        VStack(spacing: 6) {
            HStack {
                Text(title).font(.system(size: 28, weight: .black, design: .rounded).italic())
                Spacer()
                Tool(symbol: "xmark", label: "Close") { dismiss() }
            }
            .padding(.horizontal, 18)
            .padding(.top, 16)
            ScrollView {
                VStack(alignment: .leading, spacing: 16, content: content)
                    .frame(maxWidth: 560).padding(18)
            }
        }
        .frame(maxWidth: .infinity)
        .foregroundStyle(.white)
        .background(LinearGradient(colors: [.rallyBlue, .asphalt, .asphalt], startPoint: .topLeading, endPoint: .bottom))
        .presentationDragIndicator(.visible)
    }
}

struct Garage: View {
    var career: Hud.Career, equip: (Int) -> Void, strategy: (Int) -> Void
    var body: some View {
        Sheet(title: "GARAGE") {
            VStack(spacing: 12) {
                HStack {
                    Text("Level \(career.level)").font(.sign(21, 900))
                    Spacer()
                    Text("\(career.xp) XP").font(.sign(17, 800))
                }
                LevelBar(career: career)
                HStack {
                    stat("Rounds", career.rounds)
                    stat("Wins", career.wins)
                    stat("Best score", career.best)
                }
            }
            .padding(16).panel(18)

            Text("Chute controls").font(.sign(20, 900))
            VStack(spacing: 9) {
                ForEach(Array(career.strategies.enumerated()), id: \.offset) { index, choice in
                    let selected = choice.id == career.strategy
                    let locked = choice.level > career.level
                    Button { strategy(index) } label: {
                        HStack(spacing: 10) {
                            Image(systemName: symbol(choice.id)).font(.system(size: 21, weight: .bold))
                                .frame(width: 28).foregroundStyle(selected ? Color.yellowSign : .ice)
                            VStack(alignment: .leading, spacing: 2) {
                                Text(choice.name).font(.sign(17, 900))
                                Text(choice.detail).font(.sign(14, 600)).fixedSize(horizontal: false, vertical: true)
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                            if locked {
                                VStack(spacing: 2) {
                                    Image(systemName: "lock.fill")
                                    Text("Lv \(choice.level)").font(.sign(14, 900))
                                }.foregroundStyle(Color.ice)
                            } else if selected {
                                Image(systemName: "checkmark.circle.fill").foregroundStyle(Color.yellowSign)
                            }
                        }
                        .padding(12)
                        .background(.white.opacity(selected ? 0.18 : 0.09), in: .rect(cornerRadius: 14))
                        .overlay { RoundedRectangle(cornerRadius: 14).strokeBorder(selected ? Color.yellowSign : .clear, lineWidth: 2) }
                    }
                    .accessibilityAddTraits(selected ? .isSelected : [])
                    .disabled(locked)
                    .buttonStyle(Press())
                }
            }
            .sensoryFeedback(.selection, trigger: career.strategy)
            Text(career.touchTip + (career.nextStrategy == nil ? "" : " Tap the strategy button during play to switch."))
                .font(.sign(15, 700)).foregroundStyle(Color.ice)
            Text("Machine paint").font(.sign(20, 900))
            LazyVGrid(columns: [GridItem(.adaptive(minimum: 132), spacing: 10)], spacing: 10) {
                ForEach(Array(career.skins.enumerated()), id: \.offset) { i, skin in
                    let locked = skin.level > career.level
                    let selected = career.skin == i
                    Button { equip(i) } label: {
                        VStack(spacing: 5) {
                            HStack(spacing: 4) {
                                ForEach(0 ..< 3) { _ in
                                    Rectangle().fill(Color(css: skin.accent)).frame(width: 10)
                                }
                            }
                            .rotationEffect(.degrees(24))
                            .frame(maxWidth: .infinity, minHeight: 40, maxHeight: 40)
                            .padding(.vertical, 6)
                            .background(Color(css: skin.color).gradient)
                            .clipShape(.rect(cornerRadius: 9))
                            Text(skin.name).font(.sign(16, 900))
                            Label(locked ? "Level \(skin.level)" : selected ? "Equipped" : "Equip",
                                  systemImage: locked ? "lock.fill" : selected ? "checkmark.circle.fill" : "paintbrush.fill")
                                .font(.sign(13, 800))
                                .foregroundStyle(locked ? Color.snow.opacity(0.75) : selected ? .yellowSign : .ice)
                        }
                        .padding(8)
                        .background(.white.opacity(0.1), in: .rect(cornerRadius: 16))
                        .overlay { RoundedRectangle(cornerRadius: 16).strokeBorder(selected ? Color.yellowSign : .clear, lineWidth: 2) }
                    }
                    .disabled(locked || selected)
                    .buttonStyle(Press())
                }
            }
            .sensoryFeedback(.selection, trigger: career.skin)
            Text("Paint changes your machine on this device. Your trail keeps its match color.")
                .font(.sign(14, 600)).foregroundStyle(Color.snow.opacity(0.85))

            Text("Missions").font(.sign(20, 900))
            ForEach(career.missions, id: \.title) { mission in
                VStack(spacing: 6) {
                    HStack {
                        Text(mission.title)
                        Spacer(minLength: 4)
                        Text("+\(mission.xp) XP").foregroundStyle(Color.yellowSign).fixedSize()
                    }
                    HStack {
                        Bar(value: Double(mission.value) / Double(max(1, mission.target)), fill: .ice)
                        Text("\(mission.value) / \(mission.target)").font(.sign(13, 800)).fixedSize()
                    }
                }
                .padding(14).background(.white.opacity(0.1), in: .rect(cornerRadius: 14))
            }
            Text("Finish a round to bank XP and mission rewards.").font(.sign(14, 600)).foregroundStyle(Color.ice)
        }
    }

    private func symbol(_ id: String) -> String {
        switch id {
        case "offense": "flag.checkered"
        case "defense": "shield.lefthalf.filled"
        case "manual": "steeringwheel"
        default: "scope"
        }
    }

    private func stat(_ title: String, _ value: Int) -> some View {
        VStack(spacing: 0) {
            Text(value, format: .number).font(.sign(20, 900))
            Text(title).font(.sign(13)).foregroundStyle(Color.ice)
        }
        .frame(maxWidth: .infinity)
    }
}

struct Guide: View {
    @AppStorage("showFPS") private var showFPS = false
    var career: Hud.Career?
    var replay: () -> Void

    var body: some View {
        Sheet(title: "HOW TO PLAY") {
            Text("Most points wins. Clear snow to score and upgrade your machine as you drive.")
                .font(.sign(19, 800))
            if let career {
                tip("steeringwheel", "Drive through snow", career.touchTip +
                    " Aim near straight up, down, left or right to line up a pass. Lift to hold that course.")
            }
            tip("scope", "Chute controls",
                "At level 2, tap the strategy button during play to switch. Unlock Manual in the Garage at level 3.")
            tip("flag.checkered", "Finish zones for big points",
                "The snowball behind you shows what your ground is worth. It pours into your score at 95% clear. Finish the zone for a bonus. Gold zones pay 50% more.")
            tip("arrow.triangle.2.circlepath", "Steal a patch",
                "Cover a rival’s tracks, then plow the fresh snow within about six seconds. If it melts first, the rival keeps the patch.")
            tip("link", "Chain zones",
                "Help finish another zone within 20 seconds for 10 extra career XP. Each link restarts the clock.")
            tip("flame.fill", "Feed fires and jam rivals",
                "Throw snow into fires for points or onto rivals to stall them. Keep spraying a stalled rival to bury them.")
            tip("sun.max.fill", "Catch the final rush",
                "The sun melts the remaining snow. Fires pay double in Gold Rush. Highest score when the snow runs out wins.")
            Toggle("Show frame rate", isOn: $showFPS)
                .font(.sign(17, 800))
            Button(action: replay) {
                Label("Coach me next round", systemImage: "arrow.counterclockwise")
                    .font(.sign(18, 900)).frame(maxWidth: .infinity, minHeight: 52)
                    .foregroundStyle(Color.asphalt).background(Color.yellowSign, in: .rect(cornerRadius: 13))
            }
            .buttonStyle(Press())
            HStack(spacing: 24) {
                ForEach(["Support", "Privacy"], id: \.self) { page in
                    if let url = URL(string: "\(Net.site)/\(page.lowercased())") { Link(page, destination: url) }
                }
            }
            .font(.sign(16, 800)).foregroundStyle(Color.ice).frame(maxWidth: .infinity, minHeight: 44)
        }
    }

    private func tip(_ icon: String, _ title: String, _ detail: String) -> some View {
        HStack(alignment: .top, spacing: 14) {
            Image(systemName: icon).font(.system(size: 22, weight: .bold)).foregroundStyle(Color.yellowSign)
                .frame(width: 44, height: 44).background(.white.opacity(0.12), in: .circle)
            VStack(alignment: .leading, spacing: 3) {
                Text(title).font(.sign(18, 900)).foregroundStyle(Color.ice)
                Text(detail).font(.sign(16, 600))
            }
        }
    }
}
