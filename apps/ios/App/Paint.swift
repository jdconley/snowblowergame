import SwiftUI

/// Sign lettering painted straight on the scene. Its rim keeps it legible over snow, paint and road alike, so
/// nothing in the HUD needs a panel behind it.
final class PaintView: UIView {
    var text = "" { didSet { if text != oldValue { changed() } } }
    var font = UIFont.sign(18, 900) { didSet { if font != oldValue { changed() } } }
    var colour = UIColor(Color.snow) { didSet { if colour != oldValue { setNeedsDisplay() } } }
    var rim: CGFloat = 5 { didSet { if rim != oldValue { changed() } } }

    init() {
        super.init(frame: .zero)
        isOpaque = false
        isUserInteractionEnabled = false
        contentMode = .redraw
        isAccessibilityElement = true
        accessibilityTraits = .staticText
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    private func changed() {
        accessibilityLabel = text
        invalidateIntrinsicContentSize()
        setNeedsDisplay()
    }

    private func line(_ c: UIColor) -> NSAttributedString {
        NSAttributedString(string: text, attributes: [.font: font, .foregroundColor: c])
    }
    override var intrinsicContentSize: CGSize {
        let s = line(colour).size()
        return CGSize(width: ceil(s.width + rim), height: ceil(font.capHeight + rim) + 2 * drop)
    }
    /// Room for the tails of letters like g, above as well as below so the capitals stay in the middle.
    var drop: CGFloat { ceil(-font.descender) }

    override func draw(_ rect: CGRect) {
        guard !text.isEmpty, let c = UIGraphicsGetCurrentContext() else { return }
        let size = intrinsicContentSize
        // Long names shrink to fit.
        let k = min(1, bounds.width / size.width)
        c.translateBy(x: (bounds.width - size.width * k) / 2, y: (bounds.height - size.height * k) / 2)
        c.scaleBy(x: k, y: k)
        // Laid out as tall as the capitals (see Painted), so numbers sit exactly where they're put.
        let at = CGPoint(x: rim / 2, y: drop + rim / 2 + font.capHeight - font.ascender)
        c.setLineJoin(.round)
        c.setLineWidth(rim)
        c.setTextDrawingMode(.stroke)
        c.setStrokeColor(UIColor(Color.asphalt).cgColor)
        line(UIColor(Color.asphalt)).draw(at: at)
        c.setTextDrawingMode(.fill)
        line(colour).draw(at: at)
    }
}

struct Painted: View {
    var text: String, size: CGFloat
    var colour = Color.snow, weight: CGFloat = 900

    init(_ text: String, _ size: CGFloat, _ colour: Color = .snow, weight: CGFloat = 900) {
        (self.text, self.size, self.colour, self.weight) = (text, size, colour, weight)
    }
    var body: some View {
        let font = UIFont.sign(size, weight)
        Lettering(text: text, font: font, rim: max(4, size * 0.2), colour: colour)
            .padding(.vertical, -ceil(-font.descender))
    }
}

private struct Lettering: UIViewRepresentable {
    var text: String, font: UIFont, rim: CGFloat, colour: Color

    func makeUIView(context: Context) -> PaintView { PaintView() }
    func updateUIView(_ v: PaintView, context: Context) {
        v.font = font
        v.rim = rim
        v.colour = UIColor(colour)
        v.text = text
    }
    func sizeThatFits(_ p: ProposedViewSize, uiView: PaintView, context: Context) -> CGSize? {
        let s = uiView.intrinsicContentSize
        return CGSize(width: min(s.width, p.width ?? s.width), height: s.height)
    }
}

/// Snow, and the part of it that's been plowed.
struct Strip: View {
    var at: Double, paint: Color, height: CGFloat = 11
    var body: some View {
        GeometryReader { g in
            ZStack(alignment: .leading) {
                Color.snow
                HStack(spacing: 0) {
                    paint
                    Color.asphalt.frame(width: 2.5)
                }
                .frame(width: max(0, min(1, at)) * g.size.width)
            }
        }
        .frame(height: height - 5)
        .padding(2.5)
        .background(Color.asphalt)
        .transformEffect(.init(a: 1, b: 0, c: -0.45, d: 1, tx: height * 0.22, ty: 0))
        .animation(.linear(duration: 0.12), value: at)
        .accessibilityHidden(true)
    }
}

/// Ski trail signs: green circle, blue square, black diamond, and patrol orange.
struct TrailSign: View {
    enum Kind { case circle, square, diamond, patrol }
    var kind: Kind, symbol: String, size: CGFloat

    init(_ kind: Kind, _ symbol: String, _ size: CGFloat) { (self.kind, self.symbol, self.size) = (kind, symbol, size) }
    /// The sign for a way of aiming the chute.
    init(chute: String, _ size: CGFloat) {
        switch chute {
        case "offense": self.init(.diamond, "flag.fill", size)
        case "defense": self.init(.circle, "shield.fill", size)
        case "manual": self.init(.patrol, "steeringwheel", size)
        default: self.init(.square, "scope", size)
        }
    }

    var body: some View {
        ZStack {
            switch kind {
            case .circle: sign(Circle(), Color(hex: 0x11834F))
            case .square: sign(Rectangle(), Color(hex: 0x1763C4))
            case .diamond: sign(Rectangle(), Color(hex: 0x10151D)).scaleEffect(0.8).rotationEffect(.degrees(45))
            case .patrol: sign(RoundedRectangle(cornerRadius: size * 0.26), .orangeSign)
            }
            Image(systemName: symbol).font(.system(size: size * 0.42, weight: .heavy)).foregroundStyle(.white)
        }
        .frame(width: size, height: size)
    }

    private func sign(_ shape: some InsettableShape, _ fill: Color) -> some View {
        shape.fill(fill).overlay { shape.strokeBorder(Color.snow, lineWidth: max(2, size * 0.055)) }
            .padding(max(2, size * 0.045)).background { shape.fill(Color.asphalt) }
    }
}

/// A shape cut on the strip's slant. The left end can be square, for a path that starts off the screen.
struct Slant: Shape {
    static let lean: CGFloat = 0.45
    /// How far the right end stops short, and how far every edge is pulled in.
    var short: CGFloat = 0, inset: CGFloat = 0, square = false
    var animatableData: CGFloat {
        get { short }
        set { short = newValue }
    }
    nonisolated func path(in r: CGRect) -> Path {
        let side = inset * 1.1, lean = r.height * 0.45
        func x(_ y: CGFloat) -> CGFloat { lean * (1 - (y - r.minY) / max(1, r.height)) }
        let (top, foot) = (r.minY + inset, r.maxY - inset)
        let right = r.maxX - lean - side - short
        let left = r.minX + side
        return Path { p in
            p.move(to: CGPoint(x: square ? r.minX : left + x(top), y: top))
            p.addLine(to: CGPoint(x: max(r.minX, right + x(top)), y: top))
            p.addLine(to: CGPoint(x: max(r.minX, right + x(foot)), y: foot))
            p.addLine(to: CGPoint(x: square ? r.minX : left, y: foot))
            p.closeSubpath()
        }
    }
}

/// A path through the snow, plowed up to `short` of its end.
struct Plowed: View {
    var short: CGFloat = 0, edge: CGFloat = 4, square = false
    var body: some View {
        ZStack {
            Slant(square: square).fill(Color.asphalt)
            Slant(inset: edge, square: square).fill(Color.snow)
            Slant(short: short, inset: edge, square: square).fill(Color.asphalt)
            Slant(short: short + (short > 0 ? edge * 1.1 : 0), inset: edge, square: square).fill(Color.yellowSign)
        }
    }
}

/// The one thing to press on a board.
struct Push: View {
    var title: String, action: () -> Void
    var body: some View {
        Button(action: action) {
            Text(title).font(.sign(17, 900)).foregroundStyle(Color.asphalt)
                .padding(.horizontal, 34).frame(minHeight: 46)
                .background { Plowed(short: 9, edge: 3) }
        }
        .buttonStyle(Press())
    }
}

extension View {
    /// A board from the race hut: snow white with a painted edge.
    func plate() -> some View {
        padding(5).background(Color.snow).padding(5).background(Color.asphalt).foregroundStyle(Color.asphalt)
    }
    /// A plate with its name painted across the top edge, like the clock on the trail map.
    func board(_ title: String, _ size: CGFloat, _ colour: Color = .snow) -> some View {
        plate().overlay(alignment: .topLeading) {
            Painted(title, size, colour)
                .accessibilityAddTraits(.isHeader)
                .padding(.horizontal, 14)
                .alignmentGuide(.top) { $0[VerticalAlignment.center] }
        }
    }
    /// The rim, for a symbol.
    func rimmed(_ w: CGFloat = 1.5) -> some View {
        shadow(color: .asphalt, radius: 0, x: w).shadow(color: .asphalt, radius: 0, x: -w)
            .shadow(color: .asphalt, radius: 0, y: w).shadow(color: .asphalt, radius: 0, y: -w)
    }
}

extension Int {
    /// 1st, 2nd, 3rd.
    var place: String { Self.places.string(from: self as NSNumber) ?? "\(self)" }
    private static let places: NumberFormatter = {
        let f = NumberFormatter()
        f.numberStyle = .ordinal
        return f
    }()
}
