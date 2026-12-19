import SwiftUI

/// A road sign over a game the bots are already playing.
struct TitleView: View {
    let game: Game
    @Environment(\.verticalSizeClass) private var tall

    var body: some View {
        let short = tall == .compact
        VStack(spacing: short ? 9 : 16) {
            VStack(spacing: 0) {
                Text("Snowblower")
                    .font(.sign(short ? 66 : 84, 900))
                    .tracking(-2)
                    .lineLimit(1)
                    .minimumScaleFactor(0.5)
                Text("Clear the most snow. Throw it at everyone else.")
                    .font(.sign(16, 700))
                    .multilineTextAlignment(.center)
            }
            .padding(.horizontal, short ? 34 : 28)
            .padding(.top, short ? 16 : 26)
            .padding(.bottom, short ? 14 : 22)
            .sign(.orangeSign, line: .asphalt)

            HStack(spacing: 2) {
                Text(game.nameText).font(.sign(18, 800)).padding(.leading, 18).offset(y: 1)
                Button { game.reroll() } label: {
                    Image(systemName: "dice.fill").font(.system(size: 19, weight: .bold)).frame(width: 48, height: 44)
                        .contentShape(.rect)
                }
                .buttonStyle(Press())
                .accessibilityLabel("Another name")
            }
            .background(Color.snow, in: .rect(cornerRadius: 12, style: .continuous))

            Button { game.play() } label: {
                Text(game.phase == .connecting ? "Connecting" : "Play")
                    .font(.sign(26, 900))
                    .offset(y: 2)
                    .frame(minWidth: 200)
                    .padding(.horizontal, 26)
                    .padding(.vertical, short ? 13 : 18)
                    .foregroundStyle(Color.snow)
                    .sign(.asphalt, line: .snow)
            }
            .buttonStyle(Press())
            .disabled(game.phase == .connecting)

            if !game.note.isEmpty {
                Text(game.note).padding(.horizontal, 14).padding(.vertical, 8).foregroundStyle(.white)
                    .background(Color.redSign, in: .rect(cornerRadius: 8))
            }
            Button { game.solo() } label: {
                Text("Play offline").font(.sign(15, 800)).padding(.horizontal, 16).frame(minHeight: short ? 36 : 44)
                    .background(Color.snow.opacity(0.85), in: .rect(cornerRadius: 10, style: .continuous))
                    .contentShape(.rect)
            }
            .buttonStyle(Press())
        }
        .padding(16)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
