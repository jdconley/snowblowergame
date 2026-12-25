import GameController
import MetalKit
import SwiftUI

/// The picture, the thumbs on it, and the labels pinned to the world.
struct GameView: UIViewRepresentable {
    let game: Game
    @Environment(\.scenePhase) private var phase
    func makeUIView(context: Context) -> Stage { Stage(game: game) }
    func updateUIView(_ v: Stage, context: Context) { v.playing = game.playing && phase == .active }
}

final class Stage: UIView, MTKViewDelegate {
    private let game: Game
    private let canvas = MTKView()
    private let marks: Marks
    private let pad: Pad
    private var renderer: Renderer?
    private var link: CADisplayLink?
    private var previousTarget: CFTimeInterval?
    var playing = false {
        didSet {
            guard playing != oldValue else { return }
            previousTarget = nil
            link?.isPaused = !playing
            if playing { renderer?.resetTiming() }
            if !playing {
                marks.isHidden = true
                pad.update()
            }
        }
    }

    init(game: Game) {
        self.game = game
        marks = Marks(game: game)
        pad = Pad(game: game)
        super.init(frame: .zero)
        for v in [canvas, marks, pad] {
            v.frame = bounds
            v.autoresizingMask = [.flexibleWidth, .flexibleHeight]
            addSubview(v)
        }
        marks.isUserInteractionEnabled = false
        renderer = Renderer(view: canvas, core: game.core)
        canvas.isPaused = true
        canvas.enableSetNeedsDisplay = false
        canvas.delegate = self
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        link?.invalidate()
        link = nil
        previousTarget = nil
        guard let screen = window?.windowScene?.screen else { return }
        let peak = Float(min(120, screen.maximumFramesPerSecond))
        renderer?.targetFPS = Double(peak)
        let display = CADisplayLink(target: self, selector: #selector(tick(_:)))
        display.preferredFrameRateRange = CAFrameRateRange(minimum: min(60, peak), maximum: peak, preferred: peak)
        display.isPaused = !playing
        display.add(to: .main, forMode: .common)
        link = display
    }

    // Callback arrival varies with input and UI work. Sample motion for the intended display time.
    @objc private func tick(_ display: CADisplayLink) {
        guard playing, game.playing, bounds.width > 0, bounds.height > 0 else { return }
        let target = display.targetTimestamp
        let dt = target - (previousTarget ?? display.timestamp)
        guard dt > 0 else { return }
        previousTarget = target
        pad.gamepad()
        game.frame(bounds.size, dt: dt)
        if game.playing { canvas.draw() }
        marks.update()
        pad.update()
    }

    func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {}
    func draw(in view: MTKView) {
        guard playing, let renderer else { return }
        renderer.draw(view, game.core)
        if game.fps != renderer.fps { game.fps = renderer.fps }
    }
}

/// A floating stick under the first thumb. A second drag can take over the chute.
final class Pad: UIView {
    private let game: Game
    private var stick: (touch: UITouch, base: CGPoint)?
    private var aim: (touch: UITouch, base: CGPoint)?
    private let base = CAShapeLayer(), knob = CAShapeLayer()
    private let wedges = (0 ..< 5).map { _ in CAShapeLayer() }
    private let dial = CALayer()
    private var dialChute = -1, dialColour = ""
    private let direction = CAShapeLayer()
    private var stickAngle: CGFloat?
    private var knobAt = CGPoint.zero
    private var padAimed = false
    private static let steerDead: CGFloat = 13, aimDead: CGFloat = 10, reach: CGFloat = 42

    init(game: Game) {
        self.game = game
        super.init(frame: .zero)
        isMultipleTouchEnabled = true
        base.path = UIBezierPath(ovalIn: CGRect(x: -56, y: -56, width: 112, height: 112)).cgPath
        base.fillColor = nil
        base.strokeColor = UIColor(Color.snow).withAlphaComponent(0.7).cgColor
        base.lineWidth = 5
        // The tip stays beyond the thumb and shows the course held after lift-off.
        direction.path = UIBezierPath(points: [.init(x: 68, y: -11), .init(x: 87, y: 0),
                                              .init(x: 68, y: 11), .init(x: 72, y: 0)]).cgPath
        direction.fillColor = UIColor(Color.yellowSign).cgColor
        direction.strokeColor = UIColor(Color.asphalt).cgColor
        direction.lineWidth = 2
        direction.lineJoin = .round
        base.addSublayer(direction)
        knob.path = UIBezierPath(ovalIn: CGRect(x: -28, y: -28, width: 56, height: 56)).cgPath
        knob.fillColor = UIColor(Color.snow).cgColor
        knob.strokeColor = UIColor(Color.asphalt).cgColor
        knob.lineWidth = 4
        for (k, w) in wedges.enumerated() {
            // Straight ahead is at the top; the five stops fan out either side.
            let mid = CGFloat(k - 2) * .pi / 4 - .pi / 2
            let p = UIBezierPath(arcCenter: .zero, radius: 64, startAngle: mid - 0.35, endAngle: mid + 0.35, clockwise: true)
            p.addArc(withCenter: .zero, radius: 30, startAngle: mid + 0.33, endAngle: mid - 0.33, clockwise: false)
            p.close()
            w.path = p.cgPath
            dial.addSublayer(w)
        }
        let nose = CAShapeLayer()
        nose.path = UIBezierPath(points: [.init(x: 0, y: -13), .init(x: 10, y: 7), .init(x: -10, y: 7)]).cgPath
        nose.fillColor = UIColor(Color.asphalt).withAlphaComponent(0.7).cgColor
        dial.addSublayer(nose)
        for l in [base, knob, dial] { layer.addSublayer(l) }
        isAccessibilityElement = true
        accessibilityTraits = .allowsDirectInteraction
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    /// Where the controls wait when nobody's touching them.
    private var rest: (stick: CGPoint, dial: CGPoint) {
        let i = safeAreaInsets
        let up = max(i.bottom, 10) + (bounds.height > bounds.width ? 150 : 84)
        return (CGPoint(x: max(i.left, 12) + 76, y: bounds.height - up), CGPoint(x: bounds.width - max(i.right, 12) - 80, y: bounds.height - up + 14))
    }

    func update() {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        layer.isHidden = !game.playing
        guard game.playing else {
            (stick, aim) = (nil, nil)
            return
        }
        if let tip = game.career?.touchTip, accessibilityLabel != tip { accessibilityLabel = tip }
        base.isHidden = game.oneThumb && stick == nil
        knob.isHidden = base.isHidden
        dial.isHidden = game.oneThumb && aim == nil
        let rest = rest
        base.position = stick?.base ?? rest.stick
        knob.position = stick == nil ? rest.stick : knobAt
        direction.isHidden = stick == nil || stickAngle == nil
        if let stickAngle { direction.setAffineTransform(.init(rotationAngle: stickAngle)) }
        guard !dial.isHidden else { return }
        dial.position = aim?.base ?? rest.dial
        let mine = game.hud.flatMap { h in h.me.map { h.colors[$0.slot] } } ?? "#ff6a13"
        guard game.chute != dialChute || mine != dialColour else { return }
        (dialChute, dialColour) = (game.chute, mine)
        for (k, w) in wedges.enumerated() {
            let on = k == game.chute
            w.fillColor = UIColor(on ? Color(css: mine) : .snow).cgColor
            w.strokeColor = UIColor(Color.asphalt).cgColor
            w.lineWidth = 3
        }
    }

    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) {
        guard game.playing else { return }
        for t in touches.sorted(by: { $0.timestamp < $1.timestamp }) {
            let p = t.location(in: self)
            let steer = game.oneThumb ? stick == nil : p.x < bounds.midX
            if steer, stick == nil {
                if aim == nil { game.resumeChute() }
                stick = (t, p)
                stickAngle = nil
                knobAt = p
            } else if !steer, aim == nil, game.career?.manualReady == true { aim = (t, p) }
        }
    }

    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) {
        for t in touches {
            let p = t.location(in: self)
            if t === stick?.touch, var from = stick?.base {
                let (dx, dy) = (p.x - from.x, p.y - from.y)
                let d = hypot(dx, dy)
                if d > Self.steerDead { stickAngle = game.steer(dx, dy) }
                // The base trails a thumb that wanders, so a turn is always a short flick away.
                if d > Self.reach {
                    from.x += dx / d * (d - Self.reach)
                    from.y += dy / d * (d - Self.reach)
                    stick?.base = from
                }
                if let stickAngle, d > Self.steerDead {
                    let length = min(d, Self.reach)
                    knobAt = CGPoint(x: from.x + length * cos(stickAngle), y: from.y + length * sin(stickAngle))
                } else {
                    knobAt = p
                }
            } else if t === aim?.touch, let from = aim?.base {
                point(p.x - from.x, p.y - from.y, past: Self.aimDead)
            }
        }
    }

    private func point(_ dx: CGFloat, _ dy: CGFloat, past: CGFloat) {
        guard hypot(dx, dy) > past else { return }
        game.aim(Int((atan2(dx, -dy) / (.pi / 4)).clamped(-2, 2).rounded()) + 2)
    }

    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) {
        for t in touches {
            if t === stick?.touch { stick = nil }
            if t === aim?.touch {
                aim = nil
                game.resumeChute()
            }
        }
    }
    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) { touchesEnded(touches, with: event) }

    /// A controller: left stick steers, right stick aims, shoulders step the chute. Keys: WASD or arrows, Q and E.
    func gamepad() {
        guard game.playing else { return }
        var step = 0
        if let g = GCController.current?.extendedGamepad {
            let (l, r) = (g.leftThumbstick, g.rightThumbstick)
            if hypot(l.xAxis.value, l.yAxis.value) > 0.3 { game.steer(CGFloat(l.xAxis.value), CGFloat(-l.yAxis.value)) }
            point(CGFloat(r.xAxis.value), CGFloat(-r.yAxis.value), past: 0.4)
            step += (g.rightShoulder.isPressed ? 1 : 0) - (g.leftShoulder.isPressed ? 1 : 0)
        }
        if let k = GCKeyboard.coalesced?.keyboardInput {
            func down(_ a: GCKeyCode, _ b: GCKeyCode) -> CGFloat {
                k.button(forKeyCode: a)?.isPressed == true || k.button(forKeyCode: b)?.isPressed == true ? 1 : 0
            }
            let (dx, dy) = (down(.keyD, .rightArrow) - down(.keyA, .leftArrow), down(.keyS, .downArrow) - down(.keyW, .upArrow))
            if dx != 0 || dy != 0 { game.steer(dx, dy) }
            step += Int(down(.keyE, .keyC) - down(.keyQ, .keyZ))
        }
        if step != 0, !padAimed { game.aim(game.chute + step.signum()) }
        padAimed = step != 0
    }
}

extension Comparable {
    func clamped(_ lo: Self, _ hi: Self) -> Self { min(max(self, lo), hi) }
}

private extension UIBezierPath {
    convenience init(points: [CGPoint]) {
        self.init()
        for (i, p) in points.enumerated() { i == 0 ? move(to: p) : addLine(to: p) }
        close()
    }
}

/// Names, jams and faces over machines; progress over zones; the way to the nearest fire.
final class Marks: UIView {
    private let game: Game
    private var tags: [Int: Tag] = [:]
    private var zones: [Int: ZoneMark] = [:]
    private let fire = FireMark(), pot = PotMark(), arrow = ArrowMark()
    private var flakes: [UIView] = []

    init(game: Game) {
        self.game = game
        super.init(frame: .zero)
        [fire, arrow, pot].forEach(addSubview)
        game.throwSnowballs = { [weak self] in self?.throwSnowballs($0) }
        isAccessibilityElement = false
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    func update() {
        isHidden = !game.playing
        guard game.playing, let hud = game.hud else { return }
        let m = game.core.floats(.marks)
        var seen = Set<Int>(), shown = Set<Int>(), lit = false, rolling = false, pointing = false, jammed = false
        for i in stride(from: 0, to: m.count, by: 6) {
            let id = Int(m[i + 1])
            let at = CGPoint(x: CGFloat(m[i + 2]) * bounds.width, y: CGFloat(m[i + 3]) * bounds.height)
            switch m[i] {
            case 1:
                seen.insert(id)
                let t = tags[id] ?? {
                    let t = Tag()
                    insertSubview(t, belowSubview: arrow)
                    tags[id] = t
                    return t
                }()
                t.center = at
                t.show(name: hud.names[id], you: id == hud.me?.slot,
                       bot: hud.board.first { $0.slot == id }?.bot ?? false, jam: CGFloat(m[i + 4]), face: Int(m[i + 5]) - 1)
                if id == hud.me?.slot { jammed = m[i + 4] > 0.05 }
                if id == hud.me?.slot, let f = hud.focus, !f.inside, !hud.over {
                    // Circles my machine. The label's anchor is above it, so the middle is a little below that.
                    pointing = true
                    let far = min(132, min(bounds.width, bounds.height) * 0.2)
                    arrow.center = CGPoint(x: at.x + cos(f.angle) * far, y: at.y + 34 + sin(f.angle) * far)
                    arrow.show(turn: f.angle, gold: hud.zones.contains { $0.gold && $0.name == f.name })
                }
            case 2:
                lit = true
                fire.center = at
                fire.turn = CGFloat(m[i + 4])
            case 5:
                rolling = true
                pot.center = at
                // My jam bar and the place on my snowball want the same spot. Trouble comes first.
                pot.show(worth: Int(m[i + 4]), place: jammed ? 0 : Int(m[i + 5]))
            default:
                shown.insert(id)
                let z = zones[id] ?? {
                    let z = ZoneMark()
                    insertSubview(z, at: 0)
                    zones[id] = z
                    return z
                }()
                z.center = at
                if hud.zones.indices.contains(id) {
                    let zone = hud.zones[id]
                    z.show(gold: zone.gold, progress: CGFloat(m[i + 4]))
                    // The strip below already has the zone I'm in, and none go under the standing or the map.
                    let mine = hud.focus?.inside == true && hud.focus?.name == zone.name
                    let top = safeAreaInsets.top + 130
                    z.isHidden = mine || at.y < top && (at.x < 210 || at.x > bounds.width - 170)
                }
            }
        }
        // Fires pay double in the sun, which is when finding one matters.
        fire.isHidden = !lit || !hud.sunny
        pot.isHidden = !rolling
        arrow.isHidden = !pointing
        for (id, t) in tags where !seen.contains(id) {
            t.removeFromSuperview()
            tags[id] = nil
        }
        for (id, z) in zones where !shown.contains(id) {
            z.removeFromSuperview()
            zones[id] = nil
        }
    }

    /// A payout: snowballs arc from the big one to my score, landing in time with the notes.
    private func throwSnowballs(_ count: Int) {
        flakes.forEach { $0.removeFromSuperview() }
        flakes = []
        let from = pot.center, to = convert(game.scoreSpot, from: nil)
        let colour = game.hud.flatMap { h in h.me.map { UIColor(Color(css: h.colors[$0.slot])) } }
        for k in 0 ..< count {
            let ball = UIView(frame: CGRect(x: 0, y: 0, width: 20, height: 20))
            ball.backgroundColor = .white
            ball.layer.cornerRadius = 10
            ball.layer.borderWidth = 3
            ball.layer.borderColor = colour?.cgColor
            ball.center = to
            ball.alpha = 0
            addSubview(ball)
            flakes.append(ball)
            let side = CGFloat(k % 2 == 0 ? -1 : 1) * CGFloat(26 + k * 9)
            let path = UIBezierPath()
            path.move(to: from)
            path.addQuadCurve(to: to, controlPoint: CGPoint(x: (from.x + to.x) / 2 + side * 2, y: (from.y + to.y) / 2))
            let fly = CAKeyframeAnimation(keyPath: "position")
            fly.path = path.cgPath
            let shrink = CABasicAnimation(keyPath: "transform.scale")
            (shrink.fromValue, shrink.toValue) = (1.6, 0.6)
            let show = CABasicAnimation(keyPath: "opacity")
            (show.fromValue, show.toValue) = (1, 1)
            let all = CAAnimationGroup()
            all.animations = [fly, shrink, show]
            all.duration = 0.42
            all.beginTime = CACurrentMediaTime() + Double(k) * 0.075
            all.timingFunction = CAMediaTimingFunction(controlPoints: 0.45, 0.05, 0.75, 0.6)
            CATransaction.begin()
            CATransaction.setCompletionBlock { [weak self, weak ball] in
                // A newer payout has already cleared these away and is counting its own.
                guard let self, let ball, let at = flakes.firstIndex(of: ball) else { return }
                flakes.remove(at: at)
                ball.removeFromSuperview()
                game.land()
            }
            ball.layer.add(all, forKey: "fly")
            CATransaction.commit()
        }
    }
}

/// What my snowball is worth, on the ball, and the place it would take me to.
private final class PotMark: UIView {
    private let worth = PaintView(), place = PaintView()
    private var shown = (-1, -1)

    init() {
        super.init(frame: .zero)
        worth.font = .sign(20, 900)
        worth.rim = 5
        place.font = .sign(14, 900)
        place.rim = 4
        place.colour = UIColor(Color.yellowSign)
        [worth, place].forEach(addSubview)
        isHidden = true
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    func show(worth w: Int, place p: Int) {
        guard shown != (w, p) else { return }
        shown = (w, p)
        worth.text = w.formatted()
        let s = worth.intrinsicContentSize
        worth.frame = CGRect(x: -s.width / 2, y: -s.height / 2, width: s.width, height: s.height)
        place.isHidden = p == 0
        guard p > 0 else { return }
        place.text = "▲ \(p.place)"
        let t = place.intrinsicContentSize
        place.frame = CGRect(x: -t.width / 2, y: s.height / 2 + 4, width: t.width, height: t.height)
    }
}

/// Points at the next zone.
private final class ArrowMark: UIView {
    private let shape = CAShapeLayer(), rim = CAShapeLayer()

    init() {
        super.init(frame: .zero)
        let path = UIBezierPath(points: [.init(x: -15, y: -6), .init(x: -1, y: -6), .init(x: -1, y: -16), .init(x: 17, y: 0),
                                         .init(x: -1, y: 16), .init(x: -1, y: 6), .init(x: -15, y: 6)]).cgPath
        for l in [rim, shape] {
            l.path = path
            l.lineJoin = .round
            l.actions = ["transform": NSNull(), "fillColor": NSNull()]
            layer.addSublayer(l)
        }
        rim.strokeColor = UIColor(Color.asphalt).cgColor
        rim.lineWidth = 8
        isHidden = true
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    func show(turn: Double, gold: Bool) {
        shape.fillColor = UIColor(gold ? Color.yellowSign : Color(hex: 0x1FC0FB)).cgColor
        for l in [rim, shape] { l.setAffineTransform(.init(rotationAngle: turn)) }
    }
}

private final class Tag: UIView {
    private let name = PaintView(), track = UIView(), fill = UIView(), face = CAShapeLayer(), tile = UIView()
    private var kind = -1

    init() {
        super.init(frame: .zero)
        name.font = .sign(13, 900)
        name.rim = 4
        track.backgroundColor = .white
        track.layer.borderColor = UIColor(Color.asphalt).cgColor
        track.layer.borderWidth = 2
        track.clipsToBounds = true
        fill.backgroundColor = UIColor(Color.redSign)
        track.addSubview(fill)
        tile.frame = CGRect(x: -24, y: -80, width: 48, height: 48)
        tile.backgroundColor = UIColor(Color.snow)
        tile.layer.cornerRadius = 24
        tile.layer.borderColor = UIColor(Color.asphalt).cgColor
        tile.layer.borderWidth = 3
        face.frame = CGRect(x: 8, y: 8, width: 32, height: 32)
        face.setAffineTransform(.init(scaleX: 32 / 24, y: 32 / 24))
        face.frame = CGRect(x: 8, y: 8, width: 32, height: 32)
        face.fillColor = nil
        face.strokeColor = UIColor(Color.asphalt).cgColor
        face.lineWidth = 2.2
        face.lineCap = .round
        face.lineJoin = .round
        tile.layer.addSublayer(face)
        tile.isHidden = true
        [name, track, tile].forEach(addSubview)
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    func show(name n: String, you: Bool, bot: Bool, jam: CGFloat, face k: Int) {
        // People get names. Bots are their colour.
        name.isHidden = you || bot
        if name.text != n {
            name.text = n
            let s = name.intrinsicContentSize
            name.frame = CGRect(x: -s.width / 2, y: -8 - s.height, width: s.width, height: s.height)
        }
        // Mine is the only jam meter I get, so it's the big one.
        let size = you ? CGSize(width: 78, height: 13) : CGSize(width: 46, height: 9)
        track.isHidden = jam < 0.05
        track.frame = CGRect(x: -size.width / 2, y: -3, width: size.width, height: size.height)
        fill.frame = CGRect(x: 2, y: 2, width: (size.width - 4) * jam, height: size.height - 4)
        if k != kind {
            kind = k
            tile.isHidden = k < 0
            if k >= 0 {
                face.path = Face.path(k).cgPath
                tile.transform = .init(scaleX: 0.5, y: 0.5)
                UIView.animate(springDuration: 0.3, bounce: 0.4) { tile.transform = .identity }
            }
        }
    }
}

private final class ZoneMark: UIView {
    private let ring = CAShapeLayer(), back = CAShapeLayer(), bonus = PaintView()

    init() {
        super.init(frame: .zero)
        let path = UIBezierPath(arcCenter: .zero, radius: 14, startAngle: -.pi / 2, endAngle: .pi * 1.5, clockwise: true).cgPath
        let edge = CAShapeLayer()
        edge.path = UIBezierPath(arcCenter: .zero, radius: 20, startAngle: 0, endAngle: .pi * 2, clockwise: true).cgPath
        edge.fillColor = UIColor(Color.asphalt).cgColor
        back.path = path
        back.fillColor = nil
        back.strokeColor = UIColor(Color.snow).cgColor
        ring.path = path
        ring.fillColor = nil
        for l in [back, ring] { l.lineWidth = 7 }
        for l in [edge, back, ring] { layer.addSublayer(l) }
        bonus.font = .sign(18, 900)
        bonus.colour = UIColor(Color.yellowSign)
        bonus.text = "1.5×"
        bonus.frame = CGRect(origin: CGPoint(x: 24, y: -bonus.intrinsicContentSize.height / 2), size: bonus.intrinsicContentSize)
        addSubview(bonus)
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    func show(gold: Bool, progress: CGFloat) {
        bonus.isHidden = !gold
        ring.strokeColor = UIColor(gold ? Color.yellowSign : Color(hex: 0x1FC0FB)).cgColor
        ring.strokeEnd = progress
    }
}

private final class FireMark: UIView {
    private let arrow = CAShapeLayer()
    var turn: CGFloat = 0 { didSet { arrow.setAffineTransform(.init(rotationAngle: turn)) } }

    init() {
        super.init(frame: .zero)
        arrow.path = UIBezierPath(points: [.init(x: 23, y: -9), .init(x: 33, y: 0), .init(x: 23, y: 9)]).cgPath
        arrow.fillColor = UIColor(Color.asphalt).cgColor
        arrow.actions = ["transform": NSNull()]
        layer.addSublayer(arrow)
        let icon = UIImageView(image: UIImage(systemName: "flame.fill"))
        icon.tintColor = UIColor(Color.asphalt)
        icon.contentMode = .center
        icon.backgroundColor = UIColor(Color.orangeSign)
        icon.frame = CGRect(x: -20, y: -20, width: 40, height: 40)
        icon.layer.cornerRadius = 20
        icon.layer.borderColor = UIColor(Color.asphalt).cgColor
        icon.layer.borderWidth = 3
        addSubview(icon)
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }
}
