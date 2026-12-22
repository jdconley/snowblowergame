import MetalKit
import Synchronization

// Metal invokes completion and presentation handlers on its own threads.
private nonisolated struct FrameSamples: Sendable {
    var gpuTime = 0.0
    var completed = 0
    var start = 0.0
    var presented = 0
    var fps = 0

    mutating func recordPresentation(_ t: Double) {
        guard t > start else { return }
        if start == 0 {
            start = t
            return
        }
        presented += 1
        if t - start >= 1 {
            fps = Int((Double(presented) / (t - start)).rounded())
            start = t
            presented = 0
        }
    }
}

struct RenderResolution {
    private var scale: CGFloat = 1

    /// GPU time as a fraction of the frame budget, or zero between samples.
    mutating func apply(to view: MTKView, displayScale: CGFloat, gpuLoad: Double) {
        // Leave headroom for compositing. Separate thresholds avoid oscillating
        // around the frame budget. The HUD and touch layer stay at native scale.
        if gpuLoad > 0.82 {
            scale = max(0.6, scale - 0.1)
        } else if gpuLoad > 0 && gpuLoad < 0.55 {
            scale = min(1, scale + 0.05)
        }
        // Setting drawableSize also changes MTKView.contentScaleFactor. Using it
        // as the next frame's baseline would repeatedly shrink the same image.
        let pixels = displayScale * scale
        let size = CGSize(width: (view.bounds.width * pixels).rounded(), height: (view.bounds.height * pixels).rounded())
        if size != view.drawableSize { view.drawableSize = size }
    }
}

/// Draws what the core lays out: shadows, ground, buildings, machines, snow, spray.
final class Renderer {
    private let device: MTLDevice
    private let queue: MTLCommandQueue
    private let pipelines: Pipelines
    private let draws: MTLDepthStencilState, paints: MTLDepthStencilState, tests: MTLDepthStencilState, over: MTLDepthStencilState
    private let models: MTLBuffer
    private let ranges: [UInt32]
    private var world: MTLBuffer?
    private var worldVersion = UInt32.max
    private let snow: MTLTexture
    private var snowWhole = true
    private let shadows: MTLTexture
    private let turns = DispatchSemaphore(value: 3)
    private var turn = 0
    private var samples = FrameMeter()
    private var resolution = RenderResolution()
    var targetFPS = 60.0
    private(set) var fps = 0

    // A new box on resume keeps callbacks from the previous match out of these samples.
    private nonisolated final class FrameMeter: Sendable {
        let frames = Mutex(FrameSamples())
    }

    func resetTiming() {
        samples = FrameMeter()
        resolution = RenderResolution()
        fps = 0
    }

    private func sizeDrawable(_ view: MTKView, displayScale: CGFloat) {
        let (rate, load) = samples.frames.withLock { data -> (Int, Double) in
            guard data.completed >= 60 else { return (data.fps, 0) }
            let average = data.gpuTime / Double(data.completed)
            data.completed = 0
            data.gpuTime = 0
            return (data.fps, average)
        }
        fps = rate
        resolution.apply(to: view, displayScale: displayScale, gpuLoad: load * targetFPS)
    }

    /// Per frame in flight: uniforms, instances, particles, snow rows.
    private var pools: [[MTLBuffer?]] = Array(repeating: Array(repeating: nil, count: 4), count: 3)

    private struct Pipelines {
        var model, cast, ground, wall, wallCast, snow, bits: MTLRenderPipelineState
    }
    private static let vertexSize = 16

    init?(view: MTKView, core: Core) {
        guard let device = MTLCreateSystemDefaultDevice(), let queue = device.makeCommandQueue(),
              // Compiled here rather than by Xcode, so building needs no Metal toolchain. iOS keeps the result.
              let source = Bundle.main.url(forResource: "Shaders", withExtension: "msl"),
              let text = try? String(contentsOf: source, encoding: .utf8)
        else { return nil }
        let library: MTLLibrary
        do { library = try device.makeLibrary(source: text, options: nil) } catch { fatalError("shaders: \(error)") }
        (self.device, self.queue) = (device, queue)
        view.device = device
        view.colorPixelFormat = .bgra8Unorm
        view.depthStencilPixelFormat = .depth32Float
        view.depthStencilStorageMode = .memoryless
        view.autoResizeDrawable = false
        view.sampleCount = device.supportsTextureSampleCount(2) ? 2 : 4
        view.clearColor = MTLClearColor(red: 0.87, green: 0.91, blue: 0.96, alpha: 1)

        func pipeline(_ v: String, _ f: String?, blends: Bool = false) throws -> MTLRenderPipelineState {
            let d = MTLRenderPipelineDescriptor()
            d.vertexFunction = library.makeFunction(name: v)
            d.depthAttachmentPixelFormat = .depth32Float
            if let f {
                d.fragmentFunction = library.makeFunction(name: f)
                d.rasterSampleCount = view.sampleCount
                let c = d.colorAttachments[0]
                c?.pixelFormat = .bgra8Unorm
                if blends {
                    c?.isBlendingEnabled = true
                    c?.sourceRGBBlendFactor = .one
                    c?.sourceAlphaBlendFactor = .one
                    c?.destinationRGBBlendFactor = .oneMinusSourceAlpha
                    c?.destinationAlphaBlendFactor = .oneMinusSourceAlpha
                }
            }
            return try device.makeRenderPipelineState(descriptor: d)
        }
        func depth(_ test: MTLCompareFunction, writes: Bool) -> MTLDepthStencilState? {
            let d = MTLDepthStencilDescriptor()
            d.depthCompareFunction = test
            d.isDepthWriteEnabled = writes
            return device.makeDepthStencilState(descriptor: d)
        }
        let snowShape = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .rgba8Unorm, width: 256, height: 256, mipmapped: false)
        snowShape.storageMode = .private
        let shadowShape = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .depth32Float, width: 2048, height: 2048, mipmapped: false)
        shadowShape.storageMode = .private
        shadowShape.usage = [.renderTarget, .shaderRead]
        let art = core.bytes(.models)
        guard let p = try? Pipelines(
            model: pipeline("modelVertex", "modelFragment"), cast: pipeline("modelVertex", nil),
            ground: pipeline("worldVertex", "groundFragment"), wall: pipeline("worldVertex", "wallFragment"),
            wallCast: pipeline("worldVertex", nil), snow: pipeline("snowVertex", "snowFragment"),
            bits: pipeline("bitVertex", "bitFragment", blends: true)),
            let draws = depth(.lessEqual, writes: true), let paints = depth(.always, writes: true),
            let tests = depth(.lessEqual, writes: false), let over = depth(.always, writes: false),
            let snow = device.makeTexture(descriptor: snowShape), let shadows = device.makeTexture(descriptor: shadowShape),
            let start = art.baseAddress, let models = device.makeBuffer(bytes: start, length: art.count)
        else { return nil }
        (pipelines, self.draws, self.paints, self.tests, self.over) = (p, draws, paints, tests, over)
        (self.snow, self.shadows, self.models) = (snow, shadows, models)
        ranges = Array(core.ints(.ranges))
    }

    /// Copies into this frame's own buffer, growing it as needed.
    private func fill(_ slot: Int, _ bytes: UnsafeRawBufferPointer) -> MTLBuffer? {
        if (pools[turn][slot]?.length ?? -1) < bytes.count {
            pools[turn][slot] = device.makeBuffer(length: max(4096, bytes.count * 3 / 2))
        }
        let b = pools[turn][slot]
        if let from = bytes.baseAddress, bytes.count > 0 { b?.contents().copyMemory(from: from, byteCount: bytes.count) }
        return b
    }

    func draw(_ view: MTKView, _ core: Core) {
        guard let screen = view.window?.windowScene?.screen, !view.bounds.isEmpty else {
            snowWhole = true
            return
        }
        let info = core.info
        if info.world != worldVersion {
            worldVersion = info.world
            let b = core.bytes(.world)
            world = b.baseAddress.flatMap { device.makeBuffer(bytes: $0, length: b.count) }
            snowWhole = true
        }
        // Don't block thumb input if the GPU is still using all three buffers.
        guard turns.wait(timeout: .now()) == .success else {
            snowWhole = true
            return
        }
        sizeDrawable(view, displayScale: screen.scale)
        turn = (turn + 1) % 3
        guard let cmd = queue.makeCommandBuffer(), let world else {
            turns.signal()
            return
        }
        cmd.addCompletedHandler { [turns, samples] command in
            turns.signal()
            let seconds = command.gpuEndTime - command.gpuStartTime
            guard seconds > 0 else { return }
            samples.frames.withLock {
                $0.gpuTime += seconds
                $0.completed += 1
            }
        }
        defer { cmd.commit() }

        let scene = fill(0, core.bytes(.uniforms))
        let instances = fill(1, core.bytes(.instances))
        let particles = core.bytes(.particles)
        let bits = fill(2, particles)

        let (from, to) = snowWhole ? (0, 256) : (Int(info.snowFrom), Int(info.snowTo))
        if to > from {
            let rows = UnsafeRawBufferPointer(rebasing: core.bytes(.snow)[from * 1024 ..< to * 1024])
            if let b = fill(3, rows), let blit = cmd.makeBlitCommandEncoder() {
                blit.copy(from: b, sourceOffset: 0, sourceBytesPerRow: 1024, sourceBytesPerImage: rows.count,
                          sourceSize: MTLSize(width: 256, height: to - from, depth: 1), to: snow, destinationSlice: 0,
                          destinationLevel: 0, destinationOrigin: MTLOrigin(x: 0, y: from, z: 0))
                blit.endEncoding()
                snowWhole = false
            }
        }

        let ground = Int(info.ground)
        let walls = world.length / Self.vertexSize - ground
        let batches = core.ints(.batches)
        func machines(_ e: MTLRenderCommandEncoder, _ pipeline: MTLRenderPipelineState, where wanted: (UInt32) -> Bool) {
            e.setRenderPipelineState(pipeline)
            e.setVertexBuffer(models, offset: 0, index: 0)
            e.setVertexBuffer(instances, offset: 0, index: 1)
            for b in stride(from: 0, to: batches.count, by: 3) where wanted(batches[b]) {
                let m = Int(batches[b]) * 2
                e.drawPrimitives(type: .triangle, vertexStart: Int(ranges[m]), vertexCount: Int(ranges[m + 1]),
                                 instanceCount: Int(batches[b + 2]), baseInstance: Int(batches[b + 1]))
            }
        }
        func solids(_ e: MTLRenderCommandEncoder, wall: MTLRenderPipelineState, model: MTLRenderPipelineState) {
            e.setRenderPipelineState(wall)
            e.setVertexBuffer(world, offset: 0, index: 0)
            e.drawPrimitives(type: .triangle, vertexStart: ground, vertexCount: walls)
            machines(e, model) { $0 != info.aim }
        }

        let cast = MTLRenderPassDescriptor()
        cast.depthAttachment.texture = shadows
        cast.depthAttachment.loadAction = .clear
        cast.depthAttachment.storeAction = .store
        var casting = true
        if let e = cmd.makeRenderCommandEncoder(descriptor: cast) {
            e.setDepthStencilState(draws)
            e.setVertexBuffer(scene, offset: 0, index: 2)
            e.setVertexBytes(&casting, length: 1, index: 3)
            solids(e, wall: pipelines.wallCast, model: pipelines.cast)
            e.endEncoding()
        }

        guard let pass = view.currentRenderPassDescriptor, let drawable = view.currentDrawable,
              let e = cmd.makeRenderCommandEncoder(descriptor: pass)
        else { return }
        casting = false
        e.setVertexBuffer(scene, offset: 0, index: 2)
        e.setFragmentBuffer(scene, offset: 0, index: 2)
        e.setVertexBytes(&casting, length: 1, index: 3)
        e.setVertexTexture(snow, index: 0)
        e.setFragmentTexture(snow, index: 0)
        e.setFragmentTexture(shadows, index: 1)

        // The ground is layers of paint on one plane, so order decides and depth stays out of it.
        e.setDepthStencilState(paints)
        e.setRenderPipelineState(pipelines.ground)
        e.setVertexBuffer(world, offset: 0, index: 0)
        e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: ground)
        e.setDepthStencilState(draws)
        solids(e, wall: pipelines.wall, model: pipelines.model)

        let squares = Int(info.snowColumns * info.snowRows)
        if squares > 0 {
            e.setRenderPipelineState(pipelines.snow)
            e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: squares * 6)
        }
        e.setDepthStencilState(over)
        machines(e, pipelines.model) { $0 == info.aim }
        if particles.count > 0 {
            e.setDepthStencilState(tests)
            e.setRenderPipelineState(pipelines.bits)
            e.setVertexBuffer(bits, offset: 0, index: 1)
            e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 6, instanceCount: particles.count / 32)
        }
        e.endEncoding()
        #if !targetEnvironment(simulator)
        drawable.addPresentedHandler { [samples] shown in
            let time = shown.presentedTime
            samples.frames.withLock { $0.recordPresentation(time) }
        }
        #endif
        cmd.present(drawable)
    }
}
