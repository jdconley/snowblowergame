import SwiftUI

// Ski resort signs and rally graphics.
extension Color {
    static let orangeSign = Color(hex: 0xFF6A13)
    static let asphalt = Color(hex: 0x0D2345)
    static let yellowSign = Color(hex: 0xFFCC36)
    static let snow = Color(hex: 0xF3FBFF)
    static let ice = Color(hex: 0x84EAFF)
    static let rallyBlue = Color(hex: 0x1161BA)
    static let redSign = Color(hex: 0xC8202C)
    static let greenSign = Color(hex: 0x0B6B44)

    init(hex: UInt32) {
        self.init(red: Double(hex >> 16 & 255) / 255, green: Double(hex >> 8 & 255) / 255, blue: Double(hex & 255) / 255)
    }
    /// "#rrggbb", as the core sends them.
    init(css: String) { self.init(hex: UInt32(css.dropFirst(), radix: 16) ?? 0xFFFFFF) }
}

extension UIFont {
    /// Overpass, the open highway-sign face, at any weight from 100 to 900. One variable font, whose file is
    /// named for its lightest.
    static func sign(_ size: CGFloat, _ weight: CGFloat = 700) -> UIFont {
        let wght = 0x7767_6874
        let d = UIFontDescriptor(fontAttributes: [
            .name: "OverpassRoman-Thin", UIFontDescriptor.AttributeName(rawValue: kCTFontVariationAttribute as String): [wght: weight],
        ])
        return UIFont(descriptor: d, size: size)
    }
}

extension Font {
    static func sign(_ size: CGFloat, _ weight: CGFloat = 700) -> Font { Font(UIFont.sign(size, weight) as CTFont) }
}

extension View {
    /// A sign: coloured sheet, with a line just inside the edge.
    func sign(_ plate: Color, line: Color, radius: CGFloat = 14) -> some View {
        background {
            RoundedRectangle(cornerRadius: radius, style: .continuous).fill(plate)
                .overlay {
                    RoundedRectangle(cornerRadius: radius - 4, style: .continuous).strokeBorder(line, lineWidth: 3).padding(4)
                }
                .shadow(color: Color(hex: 0x1B2A44).opacity(0.25), radius: 14, y: 8)
        }
    }
    func panel(_ radius: CGFloat = 12) -> some View {
        background(Color.asphalt.opacity(0.88), in: .rect(cornerRadius: radius, style: .continuous))
            .foregroundStyle(Color.snow)
    }
}

/// A square button on a dark tile.
struct Tool: View {
    var symbol: String, label: LocalizedStringKey, action: () -> Void
    var body: some View {
        Button(action: action) { Image(systemName: symbol).tile() }
            .buttonStyle(Press())
            .accessibilityLabel(label)
    }
}

extension Image {
    func tile() -> some View {
        font(.system(size: 17, weight: .bold)).frame(width: 44, height: 44).panel(10)
    }
}

struct Press: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(configuration.isPressed ? 0.93 : 1)
            .animation(.snappy(duration: 0.12), value: configuration.isPressed)
    }
}

struct Bar: View {
    var value: Double, fill: Color, track = Color.white.opacity(0.2)
    var body: some View {
        GeometryReader { g in
            ZStack(alignment: .leading) {
                Capsule().fill(track)
                Capsule().fill(fill).frame(width: max(0, min(1, value)) * g.size.width)
            }
        }
        .frame(height: 7)
    }
}

/// The four faces: laugh, angry, shocked, love.
struct Face: Shape {
    var kind: Int
    static let words: [LocalizedStringKey] = ["Laugh", "Angry", "Shocked", "Love it"]

    static func path(_ kind: Int) -> UIBezierPath {
        let p = UIBezierPath()
        func line(_ a: CGPoint, _ b: CGPoint) {
            p.move(to: a)
            p.addLine(to: b)
        }
        func at(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: x, y: y) }
        if kind == 3 {
            p.move(to: at(12, 20))
            p.addCurve(to: at(3.5, 9), controlPoint1: at(6, 15.5), controlPoint2: at(3.5, 12.5))
            p.addCurve(to: at(12, 7.7), controlPoint1: at(3.5, 4), controlPoint2: at(9.8, 2.6))
            p.addCurve(to: at(20.5, 9), controlPoint1: at(14.2, 2.6), controlPoint2: at(20.5, 4))
            p.addCurve(to: at(12, 20), controlPoint1: at(20.5, 12.5), controlPoint2: at(18, 15.5))
            return p
        }
        p.append(UIBezierPath(ovalIn: CGRect(x: 3, y: 3, width: 18, height: 18)))
        switch kind {
        case 0:
            line(at(8.5, 9.3), at(8.5, 10)); line(at(15.5, 9.3), at(15.5, 10))
            p.move(to: at(7.5, 13.5))
            p.addCurve(to: at(16.5, 13.5), controlPoint1: at(9, 18.2), controlPoint2: at(15, 18.2))
            p.close()
        case 1:
            line(at(7.5, 8.5), at(10.5, 10.2)); line(at(16.5, 8.5), at(13.5, 10.2))
            p.move(to: at(8.5, 16.5))
            p.addCurve(to: at(15.5, 16.5), controlPoint1: at(10, 13.8), controlPoint2: at(14, 13.8))
        default:
            line(at(8.5, 9), at(8.5, 9.6)); line(at(15.5, 9), at(15.5, 9.6))
            p.append(UIBezierPath(ovalIn: CGRect(x: 10, y: 13.2, width: 4, height: 4.8)))
        }
        return p
    }
    nonisolated func path(in rect: CGRect) -> Path {
        MainActor.assumeIsolated { Path(Self.path(kind).cgPath) }.applying(.init(scaleX: rect.width / 24, y: rect.height / 24))
    }
}
