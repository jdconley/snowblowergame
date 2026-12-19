import GameController
import MetalKit
import SwiftUI

/// The picture, the thumbs on it, and the labels pinned to the world.
struct GameView: UIViewRepresentable {
    let game: Game
    func makeUIView(context: Context) -> Stage { Stage(game: game) }
    func updateUIView(_ v: Stage, context: Context) {}
}

final class Stage: UIView, MTKViewDelegate {
    private let game: Game
    private let canvas = MTKView()
    private let marks: Marks
    private let pad: Pad
    private var renderer: Renderer?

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
        canvas.preferredFramesPerSecond = 120
        canvas.delegate = self
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {}
    func draw(in view: MTKView) {
        guard bounds.width > 0 else { return }
        pad.gamepad()
        game.frame(bounds.size)
        renderer?.draw(view, game.core)
        marks.update()
        pad.update()
    }
}

/// Left thumb steers, right thumb points the chute. Either can come down anywhere on its half.
final class Pad: UIView {
    private let game: Game
    private var stick: (touch: UITouch, base: CGPoint)?
    private var aim: (touch: UITouch, base: CGPoint)?
    private let base = CAShapeLayer(), knob = CAShapeLayer()
    private let wedges = (0 ..< 5).map { _ in CAShapeLayer() }
    private let dial = CALayer()
    private var knobAt = CGPoint.zero
    private var padAimed = false
    private static let dead: CGFloat = 10, reach: CGFloat = 46

    init(game: Game) {
        self.game = game
        super.init(frame: .zero)
        isMultipleTouchEnabled = true
        base.path = UIBezierPath(ovalIn: CGRect(x: -56, y: -56, width: 112, height: 112)).cgPath
        base.fillColor = UIColor(Color.asphalt).withAlphaComponent(0.15).cgColor
        base.strokeColor = UIColor(Color.asphalt).withAlphaComponent(0.4).cgColor
        base.lineWidth = 4
        knob.path = UIBezierPath(ovalIn: CGRect(x: -28, y: -28, width: 56, height: 56)).cgPath
        knob.fillColor = UIColor(Color.asphalt).withAlphaComponent(0.8).cgColor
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
        accessibilityLabel = "Left thumb steers. Right thumb aims the chute."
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
        let rest = rest
        base.position = stick?.base ?? rest.stick
        knob.position = stick == nil ? rest.stick : knobAt
        dial.position = aim?.base ?? rest.dial
        let mine = game.hud.flatMap { h in h.me.map { h.colors[$0.slot] } } ?? "#ff6a13"
        for (k, w) in wedges.enumerated() {
            let on = k == game.chute
            w.fillColor = on ? UIColor(Color(css: mine)).cgColor : UIColor(Color.asphalt).withAlphaComponent(0.6).cgColor
            w.strokeColor = on ? UIColor(Color.snow).cgColor : nil
            w.lineWidth = on ? 3 : 0
        }
    }

    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) {
        for t in touches {
            let p = t.location(in: self)
            if p.x < bounds.midX, stick == nil {
                stick = (t, p)
                knobAt = p
            } else if p.x >= bounds.midX, aim == nil { aim = (t, p) }
        }
    }

    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) {
        for t in touches {
            let p = t.location(in: self)
            if t === stick?.touch, var from = stick?.base {
                let (dx, dy) = (p.x - from.x, p.y - from.y)
                let d = hypot(dx, dy)
                if d > Self.dead { game.steer(dx, dy) }
                // The base trails a thumb that wanders, so a turn is always a short flick away.
                if d > Self.reach {
                    from.x += dx / d * (d - Self.reach)
                    from.y += dy / d * (d - Self.reach)
                    stick?.base = from
                }
                knobAt = p
            } else if t === aim?.touch, let from = aim?.base {
                point(p.x - from.x, p.y - from.y, past: Self.dead)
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
            if t === aim?.touch { aim = nil }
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
    private let fire = FireMark()

    init(game: Game) {
        self.game = game
        super.init(frame: .zero)
        addSubview(fire)
        isAccessibilityElement = false
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    func update() {
        isHidden = !game.playing
        guard game.playing, let hud = game.hud else { return }
        let m = game.core.floats(.marks)
        var seen = Set<Int>(), shown = Set<Int>(), lit = false
        for i in stride(from: 0, to: m.count, by: 6) {
            let id = Int(m[i + 1])
            let at = CGPoint(x: CGFloat(m[i + 2]) * bounds.width, y: CGFloat(m[i + 3]) * bounds.height)
            switch m[i] {
            case 1:
                seen.insert(id)
                let t = tags[id] ?? {
                    let t = Tag()
                    addSubview(t)
                    tags[id] = t
                    return t
                }()
                t.center = at
                t.show(name: hud.names[id], colour: hud.colors[id], you: id == hud.me?.slot,
                       bot: hud.board.first { $0.slot == id }?.bot ?? false, jam: CGFloat(m[i + 4]), face: Int(m[i + 5]) - 1)
            case 2:
                lit = true
                fire.center = at
                fire.turn = CGFloat(m[i + 4])
            default:
                shown.insert(id)
                let z = zones[id] ?? {
                    let z = ZoneMark()
                    insertSubview(z, at: 0)
                    zones[id] = z
                    return z
                }()
                z.center = at
                z.show(name: id < hud.zones.count ? hud.zones[id].name : "", progress: CGFloat(m[i + 4]))
            }
        }
        fire.isHidden = !lit
        for (id, t) in tags where !seen.contains(id) {
            t.removeFromSuperview()
            tags[id] = nil
        }
        for (id, z) in zones where !shown.contains(id) {
            z.removeFromSuperview()
            zones[id] = nil
        }
    }
}

private final class Plate: UILabel {
    override var intrinsicContentSize: CGSize {
        let s = super.intrinsicContentSize
        return CGSize(width: s.width + 14, height: s.height + 5)
    }
    override func drawText(in r: CGRect) { super.drawText(in: r.offsetBy(dx: 0, dy: 1)) }
}

private final class Tag: UIView {
    private let name = Plate(), under = UIView(), track = UIView(), fill = UIView(), face = CAShapeLayer(), tile = UIView()
    private var text = "", kind = -1

    init() {
        super.init(frame: .zero)
        name.textAlignment = .center
        name.textColor = UIColor(Color.asphalt)
        name.backgroundColor = UIColor(Color.snow).withAlphaComponent(0.9)
        name.layer.cornerRadius = 5
        name.clipsToBounds = true
        name.addSubview(under)
        track.frame = CGRect(x: -22, y: -2, width: 44, height: 6)
        track.backgroundColor = .white
        track.layer.cornerRadius = 3
        track.clipsToBounds = true
        fill.backgroundColor = UIColor(Color.redSign)
        track.addSubview(fill)
        tile.frame = CGRect(x: -24, y: -80, width: 48, height: 48)
        tile.backgroundColor = UIColor(Color.snow)
        tile.layer.cornerRadius = 13
        tile.layer.cornerCurve = .continuous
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

    func show(name n: String, colour: String, you: Bool, bot: Bool, jam: CGFloat, face k: Int) {
        if n + colour != text {
            text = n + colour
            name.text = n
            name.font = .sign(12, bot ? 600 : 800)
            name.alpha = bot ? 0.75 : 1
            let s = name.intrinsicContentSize
            name.frame = CGRect(x: -s.width / 2, y: -8 - s.height, width: s.width, height: s.height)
            under.frame = CGRect(x: 0, y: s.height - 3, width: s.width, height: 3)
            under.backgroundColor = UIColor(Color(css: colour))
        }
        name.isHidden = you
        track.isHidden = jam < 0.05
        fill.frame = CGRect(x: 0, y: 0, width: 44 * jam, height: 6)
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
    private let ring = CAShapeLayer(), back = CAShapeLayer(), name = Plate()
    private var text = ""

    init() {
        super.init(frame: .zero)
        let path = UIBezierPath(arcCenter: .zero, radius: 16, startAngle: -.pi / 2, endAngle: .pi * 1.5, clockwise: true).cgPath
        back.path = path
        back.fillColor = UIColor(Color.asphalt).cgColor
        back.strokeColor = UIColor(Color.asphalt).withAlphaComponent(0.5).cgColor
        back.lineWidth = 7
        ring.path = path
        ring.fillColor = nil
        ring.strokeColor = UIColor(Color.yellowSign).cgColor
        ring.lineWidth = 7
        layer.addSublayer(back)
        layer.addSublayer(ring)
        name.font = .sign(13, 800)
        name.textColor = UIColor(Color.snow)
        name.textAlignment = .center
        name.backgroundColor = UIColor(Color.asphalt).withAlphaComponent(0.88)
        name.layer.cornerRadius = 6
        name.clipsToBounds = true
        addSubview(name)
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    func show(name n: String, progress: CGFloat) {
        if n != text {
            text = n
            name.text = n
            let s = name.intrinsicContentSize
            name.frame = CGRect(x: 26, y: -s.height / 2, width: s.width, height: s.height)
        }
        ring.strokeEnd = progress
    }
}

private final class FireMark: UIView {
    private let arrow = CAShapeLayer()
    var turn: CGFloat = 0 { didSet { arrow.setAffineTransform(.init(rotationAngle: turn)) } }

    init() {
        super.init(frame: .zero)
        arrow.path = UIBezierPath(points: [.init(x: 22, y: -8), .init(x: 31, y: 0), .init(x: 22, y: 8)]).cgPath
        arrow.fillColor = UIColor(Color.orangeSign).cgColor
        arrow.actions = ["transform": NSNull()]
        layer.addSublayer(arrow)
        let icon = UIImageView(image: UIImage(systemName: "flame.fill"))
        icon.tintColor = UIColor(Color.asphalt)
        icon.contentMode = .center
        icon.backgroundColor = UIColor(Color.orangeSign)
        icon.frame = CGRect(x: -20, y: -20, width: 40, height: 40)
        icon.layer.cornerRadius = 20
        addSubview(icon)
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }
}
