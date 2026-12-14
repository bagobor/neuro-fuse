// Run swift art/screenplay.swift from the game directory on macOS.
import AppKit

let sheetWidth = 2048, sheetHeight = 1024
let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: sheetWidth*2,
    pixelsHigh: sheetHeight*2, bitsPerSample: 8, samplesPerPixel: 4,
    hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0,
    bitsPerPixel: 0)!
let g = NSGraphicsContext(bitmapImageRep: bitmap)!.cgContext
NSGraphicsContext.current = NSGraphicsContext(cgContext: g, flipped: true)
g.translateBy(x: 0, y: CGFloat(sheetHeight*2))
g.scaleBy(x: 2, y: -2)
var atlas = "", x = 2, y = 2, row = 0
func sprite(_ name:String, _ w:Int, _ h:Int, _ draw:()->Void) {
    if x+w+2 > sheetWidth { x=2; y+=row+4; row=0 }
    precondition(y+h<sheetHeight && w<=980, "Atlas overflow on \(name)")
    atlas+="\(name) \(x) \(y) \(w) \(h)\n"
    g.saveGState()
    g.translateBy(x:CGFloat(x), y:CGFloat(y))
    g.clip(to:CGRect(x:0,y:0,width:w,height:h))
    draw()
    g.restoreGState()
    x+=w+4
    row=max(row,h)
}

let mint = NSColor(srgbRed:0.29, green:1, blue:0.94, alpha:1)
let lilac = NSColor(srgbRed:0.81, green:0.71, blue:1, alpha:1)
let coral = NSColor(srgbRed:1, green:0.18, blue:0.33, alpha:1)
let white = NSColor(srgbRed:0.965, green:0.985, blue:1, alpha:1)
let mono = "Menlo-Bold", medium = "HelveticaNeue-Medium", display = "HelveticaNeue-CondensedBlack"

func letter(_ text:String, _ size:CGFloat, _ color:NSColor, _ spacing:CGFloat,
            _ family:String = mono)->NSAttributedString {
    NSAttributedString(string:text,attributes:[.font:NSFont(name:family,size:size)!,
        .foregroundColor:color, .kern:spacing])
}
func bar(_ x:CGFloat, _ y:CGFloat, _ width:CGFloat, _ height:CGFloat, _ color:NSColor) {
    g.setFillColor(color.cgColor)
    g.fill(CGRect(x:x,y:y,width:width,height:height))
}
func cord(_ x:CGFloat, _ y:CGFloat, _ color:NSColor) {
    // Three small loops stand for the knocks. The return stroke hangs free.
    g.setLineWidth(1.9)
    g.setLineCap(.round)
    g.setStrokeColor(color.cgColor)
    g.beginPath()
    g.move(to:CGPoint(x:x,y:y+1))
    for i in 0..<3 {
        let q=x+CGFloat(i*11)
        g.addCurve(to:CGPoint(x:q+10,y:y),control1:CGPoint(x:q+3,y:y-2),
                   control2:CGPoint(x:q+9,y:y-8))
        g.addCurve(to:CGPoint(x:q+11,y:y+1),control1:CGPoint(x:q+11,y:y+8),
                   control2:CGPoint(x:q+4,y:y+3))
    }
    g.addLine(to:CGPoint(x:x+40,y:y-2))
    g.strokePath()
}

let source = try String(contentsOfFile:"art/screenplay.tsv", encoding:.utf8)
let rows = source.split(whereSeparator:\.isNewline)
precondition(rows.count==36)
for (i,row) in rows.enumerated() {
    let cells=row.split(separator:"\t")
    precondition(cells.count==6)
    let speaker=cells[2].uppercased()
    precondition(["ADA","REN"].contains(speaker))
    let tint=speaker=="ADA" ? mint : lilac
    let name=letter(speaker,17,tint,2.1)
    let line=letter(String(cells[3]),24,.white,0.21,medium)
    sprite("c-line\(i)",Int(ceil(line.size().width))+78,42){
        name.draw(at:NSPoint(x:3,y:11))
        bar(53,13,1.5,17,tint.withAlphaComponent(0.68))
        line.draw(at:NSPoint(x:71,y:5))
    }
}
for (i,top,title) in [(1,"CHAPTER  01","BLACK ICE"),(2,"CHAPTER  02","DEEP CACHE"),
                       (3,"CHAPTER  03","GODHEAD"),(4,"INCOMPLETE MEMORY","END OF THE LINE"),
                       (6,"CODA","ONE MINUTE")] {
    let caption=letter(top,16,mint,3.75)
    let headline=letter(title,61,white,2.63,display)
    let w=Int(ceil(max(headline.size().width,caption.size().width)))+65
    sprite("c-title\(i)",w,108){
        g.setShadow(offset:CGSize(width:0,height:-1),blur:5,
                    color:NSColor.black.withAlphaComponent(0.95).cgColor)
        caption.draw(at:NSPoint(x:49,y:10))
        headline.draw(at:NSPoint(x:46,y:25))
        // The left edge doubles as a strip of timing marks on the recorder.
        for j in 0..<19 {
            let t=CGFloat(j)
            let len=CGFloat(j%5==0 ? 12 : 4)+3.9*(1+sin(t*0.83+CGFloat(i)))
            let hot=(j>=8 && j<=10)
            bar(30-len,13+t*4.3,len,hot ? 2.3 : 1.45,
                hot ? coral : mint.withAlphaComponent(0.49+0.42*abs(cos(t*0.526))))
        }
        let u=caption.size().width+64
        bar(u,20,36,1,mint.withAlphaComponent(0.54))
        cord(u+43,21,coral)
    }
}
for (key,title,size) in [("help","P   PAUSE       SPACE   SKIP",16),
                         ("answer","P   PAUSE       ESC   SKIP",16),
                         ("wait","P   RESUME",16),("reply","TAP SPACE THREE TIMES",20)] {
    let hint=letter(title,CGFloat(size),white,1.45)
    let inset=key=="reply" ? 57 : 3
    sprite("c-"+key,Int(ceil(hint.size().width))+inset+4,32){
        if key=="reply"{cord(4,16,coral)}
        hint.draw(at:NSPoint(x:inset,y:key=="reply" ? 4:6))
    }
}
try bitmap.representation(using:.png,properties:[:])!.write(to:URL(fileURLWithPath:"assets/screenplay.png"))
try atlas.write(toFile:"assets/screenplay.txt",atomically:true,encoding:.utf8)
