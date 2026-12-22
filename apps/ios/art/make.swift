// Makes the web icon from the full-size iOS artwork, and unpacks the web client's copy of Overpass into a font file iOS can
// bundle. Run from apps/ios: swift art/make.swift
import AppKit
import CoreText

let side = 180
guard let art = NSImage(contentsOfFile: "App/Assets.xcassets/AppIcon.appiconset/icon.png"),
      let ctx = CGContext(data: nil, width: side, height: side, bitsPerComponent: 8, bytesPerRow: 0,
                          space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)
else { fatalError("no icon") }
ctx.interpolationQuality = .high
NSGraphicsContext.current = NSGraphicsContext(cgContext: ctx, flipped: false)
art.draw(in: NSRect(x: 0, y: 0, width: side, height: side))
let png = NSBitmapImageRep(cgImage: ctx.makeImage()!).representation(using: .png, properties: [:])!
try png.write(to: URL(filePath: "../web/public/snowblower.png"))

let woff = URL(filePath: "../web/node_modules/@fontsource-variable/overpass/files/overpass-latin-wght-normal.woff2")
guard let all = CTFontManagerCreateFontDescriptorsFromURL(woff as CFURL), CFArrayGetCount(all) > 0 else {
    fatalError("can't read the font")
}
let d = unsafeBitCast(CFArrayGetValueAtIndex(all, 0), to: CTFontDescriptor.self)
let font = CTFontCreateWithFontDescriptor(d, 12, nil)
let found = CTFontCopyAvailableTables(font, [])!
// This array holds bare numbers, not objects.
let tags = (0 ..< CFArrayGetCount(found)).map { UInt32(UInt(bitPattern: CFArrayGetValueAtIndex(found, $0))) }.sorted()
let tables = tags.compactMap { t in CTFontCopyTable(font, t, []).map { (t, $0 as Data) } }
func be<T: FixedWidthInteger>(_ v: T) -> Data { withUnsafeBytes(of: v.bigEndian) { Data($0) } }
func sum(_ d: Data) -> UInt32 {
    var s: UInt32 = 0
    for i in stride(from: 0, to: d.count, by: 4) {
        s &+= (0 ..< 4).reduce(UInt32(0)) { $0 << 8 | (i + $1 < d.count ? UInt32(d[i + $1]) : 0) }
    }
    return s
}
let power = Int(log2(Double(tables.count)))
var head = be(UInt32(0x0001_0000)) + be(UInt16(tables.count)) + be(UInt16(16 << power)) + be(UInt16(power))
head += be(UInt16(tables.count * 16 - (16 << power)))
var body = Data(), at = head.count + tables.count * 16
for (tag, data) in tables {
    head += be(tag) + be(sum(data)) + be(UInt32(at + body.count)) + be(UInt32(data.count))
    body += data + Data(count: (4 - data.count % 4) % 4)
}
try (head + body).write(to: URL(filePath: "App/Fonts/Overpass.ttf"))
print(CTFontCopyPostScriptName(font), tables.count, "tables", CTFontCopyVariationAxes(font) as Any)
