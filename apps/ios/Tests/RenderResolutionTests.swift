import MetalKit
import XCTest
@testable import Snowblower

nonisolated final class RenderResolutionTests: XCTestCase {
    @MainActor func testRepeatedResizingUnderLoad() {
        let view = MTKView(frame: CGRect(x: 0, y: 0, width: 390, height: 844), device: MTLCreateSystemDefaultDevice())
        view.autoResizeDrawable = false
        view.isPaused = true
        view.contentScaleFactor = 3
        var resolution = RenderResolution()

        // A single slow sample changes the resolution once. Drawing the next 59
        // frames must not compound that reduction, even if Metal updates the view scale.
        resolution.apply(to: view, displayScale: 3, gpuLoad: 1.2)
        for _ in 1..<60 {
            resolution.apply(to: view, displayScale: 3, gpuLoad: 0)
            XCTAssertEqual(view.drawableSize, CGSize(width: 1053, height: 2279))
        }
        for _ in 0..<10 { resolution.apply(to: view, displayScale: 3, gpuLoad: 1.2) }
        XCTAssertEqual(view.drawableSize, CGSize(width: 702, height: 1519))

        view.frame.size = CGSize(width: 844, height: 390)
        resolution.apply(to: view, displayScale: 3, gpuLoad: 0)
        XCTAssertEqual(view.drawableSize, CGSize(width: 1519, height: 702))
        for _ in 0..<10 { resolution.apply(to: view, displayScale: 3, gpuLoad: 0.3) }
        XCTAssertEqual(view.drawableSize, CGSize(width: 2532, height: 1170))
    }
}
