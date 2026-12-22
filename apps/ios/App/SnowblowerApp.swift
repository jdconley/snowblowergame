import SwiftUI

@main
struct SnowblowerApp: App {
    @State private var game = Game()
    @Environment(\.scenePhase) private var phase

    var body: some Scene {
        WindowGroup {
            RootView(game: game)
                .statusBarHidden()
                .persistentSystemOverlays(.hidden)
                .onChange(of: phase) { game.active = phase == .active }
        }
    }
}

struct RootView: View {
    let game: Game

    var body: some View {
        ZStack {
            GameView(game: game)
                .ignoresSafeArea()
            if game.playing {
                HudView(game: game)
                    .transition(.opacity)
            } else {
                TitleView(game: game)
                    .transition(.opacity)
            }
        }
        .animation(.easeOut(duration: 0.25), value: game.playing)
        #if DEBUG
        .overlay { if game.slate { Color(hex: 0xFF00FF).ignoresSafeArea() } }
        #endif
        .font(.sign(15))
        .foregroundStyle(Color.asphalt)
        // Signs are laid out like signs; text doesn't reflow them.
        .dynamicTypeSize(.large)
        .preferredColorScheme(.light)
    }
}
