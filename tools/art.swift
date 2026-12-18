// Shared source for the in-game sprite sheet and launcher artwork.
import Foundation
import CoreGraphics
import ImageIO

let space = CGColorSpace(name: CGColorSpace.sRGB)!
func image(_ name: String, _ w: Int, _ h: Int, opaque: Bool = false, draw: (CGContext) -> Void) {
    let alpha: CGImageAlphaInfo = opaque ? .noneSkipLast : .premultipliedLast
    let ctx = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: 4*w,
                        space: space, bitmapInfo: alpha.rawValue)!
    ctx.translateBy(x: 0, y: CGFloat(h))
    ctx.scaleBy(x: 1, y: -1)
    draw(ctx)
    let file = URL(fileURLWithPath: "assets/art/" + name + ".png")
    let dst = CGImageDestinationCreateWithURL(file as CFURL, "public.png" as CFString, 1, nil)!
    CGImageDestinationAddImage(dst, ctx.makeImage()!, nil)
    precondition(CGImageDestinationFinalize(dst))
}

func rgb(_ n: Int, _ a: CGFloat = 1) -> CGColor {
    CGColor(red: CGFloat(n >> 16)/255, green: CGFloat((n >> 8) & 255)/255,
            blue: CGFloat(n & 255)/255, alpha: a)
}
func white(_ a: CGFloat) -> CGColor { rgb(0xffffff,a) }
func dark(_ a: CGFloat) -> CGColor { rgb(0x060f22,a) }
func box(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat, _ r: CGFloat) -> CGPath {
    CGPath(roundedRect: CGRect(x:x,y:y,width:w,height:h), cornerWidth:r,cornerHeight:r,transform:nil)
}
func panel(_ points: [(CGFloat,CGFloat)]) -> CGPath {
    let path = CGMutablePath()
    path.addLines(between: points.map { CGPoint(x:$0.0, y:$0.1) })
    path.closeSubpath()
    return path
}

extension CGContext {
    func paint(_ path: CGPath, _ color: CGColor) {
        setFillColor(color)
        addPath(path)
        fillPath()
    }

    func wash(_ path: CGPath, _ colors: [CGColor], from: CGPoint, to: CGPoint, rim: CGFloat = 0) {
        saveGState()
        addPath(path)
        if rim > 0 {
            setLineWidth(rim)
            replacePathWithStrokedPath()
        }
        clip()
        let gradient = CGGradient(colorsSpace:space, colors:colors as CFArray, locations:nil)!
        drawLinearGradient(gradient, start:from, end:to, options:[.drawsBeforeStartLocation,.drawsAfterEndLocation])
        restoreGState()
    }
}

// Light falls from the upper left. Opposing arcs catch the light without a solid outline.
func glaze(_ c: CGContext, _ shape: CGPath, depth: CGFloat) {
    let bounds = shape.boundingBox
    let start = CGPoint(x:bounds.minX, y:bounds.minY)
    let end = CGPoint(x:bounds.maxX, y:bounds.maxY)
    c.saveGState()
    c.addPath(shape)
    c.clip()
    c.wash(shape, [white(0.35),white(0.05),dark(0.02),dark(0.17),white(0.13)],
           from:start,to:CGPoint(x:bounds.minX + bounds.width*0.23,y:bounds.maxY))
    c.wash(shape, [white(0.4),dark(0.12),dark(0.24),white(0.34)],
           from:start,to:end,rim:depth*2)
    c.wash(shape, [white(1),white(0.72),white(0),white(0.14),white(0.98)],
           from:start,to:end,rim:depth*0.72)
    let reflection = CGRect(x:bounds.minX - bounds.width*0.38, y:bounds.minY - bounds.height*0.71,
                            width:bounds.width*1.62,height:bounds.height*1.1)
    c.wash(CGPath(ellipseIn:reflection,transform:nil),[white(0.38),white(0.02)],
           from:start,to:CGPoint(x:bounds.maxX,y:bounds.midY))
    c.restoreGState()
}

let body = box(4,2,44,92,13)
let mirrors = box(0,32,52,6,3)
func paintCar(_ c: CGContext, _ tint: CGColor) {
    c.paint(body,tint)
    c.paint(mirrors,tint)
}

func carDetails(_ c: CGContext) {
    for x: CGFloat in [2,45] {
        for y: CGFloat in [15,64] { c.paint(box(x,y,5,16,2),rgb(0x0d1523)) }
    }
    glaze(c,body,depth:3.6)
    for x: CGFloat in [0,46] {
        c.wash(box(x,32,6,6,3),[white(0.63),white(0.05),dark(0.38)],
               from:CGPoint(x:0,y:32),to:CGPoint(x:0,y:38))
    }
    let windscreen = panel([(8,25),(17,22),(35,22),(44,25),(40,40),(12,40)])
    let rear = panel([(12,65),(40,65),(43,77),(35,80),(17,80),(9,77)])
    for window in [windscreen, rear] {
        let b = window.boundingBox
        c.wash(window, [rgb(0x455673,0.9),dark(0.95),rgb(0x11213f,0.89)],
               from:CGPoint(x:b.minX,y:b.minY),to:CGPoint(x:b.midX,y:b.maxY))
        c.wash(window, [white(0.48),white(0.12),white(0.34)],
               from:CGPoint(x:9,y:0),to:CGPoint(x:42,y:0),rim:0.55)
    }
    c.paint(panel([(12,42),(12,62),(8,68),(8,34)]),dark(0.84))
    c.paint(panel([(40,42),(44,34),(44,68),(40,62)]),dark(0.86))
    c.wash(panel([(9,26),(17,23),(29,23),(16,39),(13,39)]),[white(0.32),white(0.02)],
           from:CGPoint(x:10,y:24),to:CGPoint(x:24,y:37))
    c.wash(box(13,41,26,23,4),[white(0.28),white(0.02),dark(0.08)],
           from:CGPoint(x:14,y:42),to:CGPoint(x:31,y:63))
    c.paint(box(8,81,36,5,2.5),dark(0.14))
    for x: CGFloat in [10,32] {
        c.paint(box(x,6,10,3.4,1.7),white(0.93))
        c.paint(box(x,87,10,2.8,1.4),dark(0.78))
    }
}

// Each half is 92 x 96 design units at 4x. The left takes the lane tint,
// the right adds colour-independent highlights and windows in the same batch.
image("car",736,384) { c in
    c.scaleBy(x:4,y:4)
    paintCar(c,white(0.96))
    let pieces = [box(56,4,32,32,16), box(56,44,32,32,4.5)]
    for piece in pieces { c.paint(piece,white(0.95)) }
    c.translateBy(x:92,y:0)
    carDetails(c)
    for piece in pieces { glaze(c,piece,depth:3.1) }
}

func logo(_ c: CGContext, left:Int = 0xff554f,right:Int = 0x29baff) {
    let tilt = atan(9.0/22.0)
    for (x,ink) in [(330,left),(694,right)] {
        c.saveGState()
        let center = CGPoint(x:x,y:512)
        let glow = CGGradient(colorsSpace:space, colors:[rgb(ink,0.36),rgb(ink,0)] as CFArray,locations:nil)!
        c.drawRadialGradient(glow, startCenter:center, startRadius:0, endCenter:center, endRadius:480,options:[])
        c.translateBy(x:center.x,y:center.y)
        c.rotate(by:tilt)
        c.scaleBy(x:5.7,y:5.7)
        c.translateBy(x:-26,y:-48)
        c.saveGState()
        c.setShadow(offset:CGSize(width:0,height:18),blur:30,color:dark(0.65))
        paintCar(c,rgb(ink))
        c.restoreGState()
        carDetails(c)
        c.restoreGState()
    }
}

image("icon",1024,1024,opaque:true) { c in
    c.wash(box(0,0,1024,1024,0),[rgb(0x242c40),rgb(0x10131c),rgb(0x090d19)],
           from:.zero,to:CGPoint(x:820,y:1024))
    logo(c)
}
// 108 dp Android adaptive foreground at xxxhdpi, with room for launcher masks.
image("launcher",432,432) { c in
    c.translateBy(x:216,y:216)
    c.scaleBy(x:0.3,y:0.3)
    c.translateBy(x:-512,y:-512)
    logo(c)
}

// Palette order follows Theme::new in src/ui/theme.rs.
for (name,bg,left,right) in [
    ("paper",0xf4f6fa,0xe23d47,0x1767d6), ("mint",0x102521,0x54e6b1,0xffce73),
    ("monochrome",0x111111,0xffffff,0xb9b9b9), ("sunset",0x251828,0xff9068,0xd6a0ff),
    ("ocean",0x081d32,0x40e0d0,0xffdb70)] {
    image("launcher_"+name,432,432) { c in
        c.translateBy(x:216,y:216)
        c.scaleBy(x:0.3,y:0.3)
        c.translateBy(x:-512,y:-512)
        logo(c,left:left,right:right)
    }
    image("icon_"+name,1024,1024,opaque:true) { c in
        c.setFillColor(rgb(bg))
        c.fill(CGRect(x:0,y:0,width:1024,height:1024))
        logo(c,left:left,right:right)
    }
}
