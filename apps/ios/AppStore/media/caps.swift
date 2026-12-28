// swift caps.swift <font.ttf> <out dir> <width> <height> <size> name=LINE|LINE[@height] ...
// Draws each caption, tilted like the logo, at the bottom left of a clear frame.
// An upright frame is for social apps, which cover its bottom fifth, so captions sit above that.
// @height puts one somewhere else, as a share of the frame from the bottom.
import AppKit
let a = CommandLine.arguments, W = Int(a[3])!, H = Int(a[4])!, size = CGFloat(Double(a[5])!)
CTFontManagerRegisterFontsForURL(URL(fileURLWithPath: a[1]) as CFURL, .process, nil)
let base = NSFontDescriptor(fontAttributes: [.family: "Overpass", .variation: [2003265652: 900]])
let skew = AffineTransform(m11: 1, m12: 0, m21: 0.2, m22: 1, tX: 0, tY: 0)
let font = NSFont(descriptor: base.withMatrix(skew).withSize(size), size: size)!
let navy = NSColor(srgbRed: 0.03, green: 0.10, blue: 0.24, alpha: 1)
for spec in a[6...] {
  let p = spec.split(separator: "=", maxSplits: 1), at = p[1].split(separator: "@"), lines = at[0].split(separator: "|").map(String.init)
  let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: W, pixelsHigh: H, bitsPerSample: 8, samplesPerPixel: 4,
    hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
  NSGraphicsContext.saveGraphicsState(); NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
  let g = NSGraphicsContext.current!.cgContext
  g.translateBy(x: CGFloat(W) * (H > W ? 0.06 : 0.035), y: CGFloat(H) * (at.count > 1 ? Double(at[1])! : H > W ? 0.25 : 0.06)); g.rotate(by: 0.05); g.setLineJoin(.round)
  for pass in 0..<3 {
    for (i, l) in lines.enumerated() {
      let fill: NSColor = i == lines.count - 1 ? NSColor(srgbRed: 1, green: 0.79, blue: 0.2, alpha: 1) : .white
      let s = CTLineCreateWithAttributedString(NSAttributedString(string: l, attributes: [
        .init(kCTFontAttributeName as String): font, .init(kCTForegroundColorFromContextAttributeName as String): true]))
      let y = CGFloat(lines.count - 1 - i) * size * 0.98
      g.textPosition = CGPoint(x: 0, y: y - (pass == 0 ? size * 0.07 : 0))
      if pass < 2 { g.setTextDrawingMode(.fillStroke); g.setLineWidth(size * 0.26); g.setStrokeColor(navy.cgColor); g.setFillColor(navy.cgColor) }
      else { g.setTextDrawingMode(.fill); g.setFillColor(fill.cgColor) }
      CTLineDraw(s, g)
    }
  }
  NSGraphicsContext.restoreGraphicsState()
  try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: "\(a[2])/\(p[0]).png"))
}
