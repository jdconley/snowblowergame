import Foundation

/// The socket: joins, rejoins when the line drops, and says when it can't.
final class Net {
    enum End { case idle, crowded, lost }

    var onText: (String) -> Void = { _ in }
    var onBinary: (Data) -> Void = { _ in }
    /// Trying to get back in.
    var onWaiting: () -> Void = {}
    /// Given up, or been let go.
    var onGone: (End) -> Void = { _ in }

    var arena = "", resume = ""
    var botLevel = 1
    private var name = 0
    private var socket: URLSessionWebSocketTask?
    private var work: Task<Void, Never>?
    private static let tries = 6

    /// `-server ws://localhost:8787` plays somewhere else.
    static let server = UserDefaults.standard.string(forKey: "server") ?? "wss://plowdown.conleychaos.com"
    static var site: String { server.replacing("ws", with: "http", maxReplacements: 1) }

    func join(name: Int) {
        leave()
        self.name = name
        (arena, resume) = ("", "")
        work = Task { await run() }
    }

    func leave() {
        work?.cancel()
        work = nil
        socket?.cancel(with: .goingAway, reason: nil)
        socket = nil
    }

    func send(_ d: Data) {
        socket?.send(.data(d)) { _ in }
    }

    private func run() async {
        var failures = 0
        while !Task.isCancelled {
            guard var url = URLComponents(string: Self.server + "/ws") else { return onGone(.lost) }
            url.queryItems = [.init(name: "n", value: String(name)), .init(name: "b", value: String(botLevel))]
            if !arena.isEmpty { url.queryItems?.append(.init(name: "a", value: arena)) }
            if !resume.isEmpty { url.queryItems?.append(.init(name: "r", value: resume)) }
            guard let at = url.url else { return onGone(.lost) }
            let s = URLSession.shared.webSocketTask(with: at)
            // The whole snow grid and the map come in one piece each.
            s.maximumMessageSize = 1 << 20
            socket = s
            s.resume()
            do {
                while true {
                    let m = try await s.receive()
                    if Task.isCancelled { return }
                    failures = 0
                    switch m {
                    case let .string(t): onText(t)
                    case let .data(d): onBinary(d)
                    @unknown default: break
                    }
                }
            } catch {
                if Task.isCancelled { return }
            }
            failures += 1
            let code = s.closeCode.rawValue
            if code == 4000 { return onGone(.idle) }
            // Someone with a machine to get back to keeps trying: room may only just have been made.
            let crowded = code == 4003
            if crowded && resume.isEmpty || failures > Self.tries { return onGone(crowded ? .crowded : .lost) }
            onWaiting()
            let wait = min(4, 0.25 * pow(2, Double(failures))) * .random(in: 0.7 ... 1.3)
            try? await Task.sleep(for: .seconds(wait))
        }
    }
}
