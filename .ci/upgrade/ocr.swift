// ocr <png> <text>...: prints "x y" (pixels) of the first of the texts found on screen.
import AppKit
import Vision
let a = CommandLine.arguments
let cg = NSImage(contentsOfFile: a[1])!.cgImage(forProposedRect: nil, context: nil, hints: nil)!
let req = VNRecognizeTextRequest()
req.usesLanguageCorrection = false
try! VNImageRequestHandler(cgImage: cg).perform([req])
for want in a.dropFirst(2) {
    for o in req.results ?? [] {
        guard let t = o.topCandidates(1).first, let r = t.string.range(of: want) else { continue }
        let b = (try? t.boundingBox(for: r))?.boundingBox ?? o.boundingBox
        print(Int(b.midX * CGFloat(cg.width)), Int((1 - b.midY) * CGFloat(cg.height)), want)
        exit(0)
    }
}
exit(1)
