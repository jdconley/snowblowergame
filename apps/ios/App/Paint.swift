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
        return CGSize(width: ceil(s.width + rim), height: ceil(font.capHeight + rim))
    }

    override func draw(_ rect: CGRect) {
        guard !text.isEmpty, let c = UIGraphicsGetCurrentContext() else { return }
        let size = intrinsicContentSize
        // Long names shrink to fit.
        let k = min(1, bounds.width / size.width)
        c.translateBy(x: (bounds.width - size.width * k) / 2, y: (bounds.height - size.height * k) / 2)
        c.scaleBy(x: k, y: k)
        // The box is as tall as the capitals, so numbers sit exactly where they're put.
        let at = CGPoint(x: rim / 2, y: rim / 2 + font.capHeight - font.ascender)
        c.setLineJoin(.round)
        c.setLineWidth(rim)
        c.setTextDrawingMode(.stroke)
        c.setStrokeColor(UIColor(Color.asphalt).cgColor)
        line(UIColor(Color.asphalt)).draw(at: at)
        c.setTextDrawingMode(.fill)
        line(colour).draw(at: at)
    }
}

struct Painted: UIViewRepresentable {
    var text: String, size: CGFloat
    var colour = Color.snow, weight: CGFloat = 900

    init(_ text: String, _ size: CGFloat, _ colour: Color = .snow, weight: CGFloat = 900) {
        (self.text, self.size, self.colour, self.weight) = (text, size, colour, weight)
    }
    func makeUIView(context: Context) -> PaintView { PaintView() }
    func updateUIView(_ v: PaintView, context: Context) {
        v.font = .sign(size, weight)
        v.rim = max(4, size * 0.2)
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

extension View {
    /// A board from the race hut: snow white with a painted edge.
    func plate() -> some View {
        padding(5).background(Color.snow).padding(5).background(Color.asphalt).foregroundStyle(Color.asphalt)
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
