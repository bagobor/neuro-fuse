// Run swift art/chart.swift from the project directory.
import AppKit

let image = NSBitmapImageRep(bitmapDataPlanes:nil,pixelsWide:4096,pixelsHigh:3072,bitsPerSample:8,samplesPerPixel:4,hasAlpha:true,isPlanar:false,colorSpaceName:.deviceRGB,bytesPerRow:0,bitsPerPixel:0)!
let g = NSGraphicsContext(bitmapImageRep:image)!.cgContext
NSGraphicsContext.current = NSGraphicsContext(cgContext:g,flipped:true)
g.translateBy(x:0,y:3072)
g.scaleBy(x:2,y:-2)
let white = NSColor.white
let ink = NSColor(srgbRed:0.018,green:0.036,blue:0.084,alpha:1)
let aqua = NSColor(srgbRed:0.17,green:1,blue:0.94,alpha:1)
let mono = "Menlo-Bold", bold = "HelveticaNeue-Bold", body = "HelveticaNeue-Medium"
var posX = 2, posY = 2, height = 0
var table = ""
func sprite(_ id:String,_ w:Int,_ h:Int,_ body:()->Void) {
    if posX+w+3 > 2048 { posX=2; posY+=height+5; height=0 }
    precondition(posY+h+3 < 1536,"atlas overflow at \(id)")
    table+="m-\(id) \(posX) \(posY) \(w) \(h)\n"
    g.saveGState()
    g.translateBy(x:CGFloat(posX),y:CGFloat(posY))
    g.clip(to:CGRect(x:0,y:0,width:w,height:h))
    body()
    g.restoreGState()
    posX+=w+5
    height=max(height,h)
}
func path(_ points:[CGFloat],_ tint:NSColor,_ width:CGFloat=0){
    g.beginPath()
    g.move(to:CGPoint(x:points[0],y:points[1]))
    for i in stride(from:2,to:points.count,by:2){ g.addLine(to:CGPoint(x:points[i],y:points[i+1])) }
    if width==0{g.closePath();g.setFillColor(tint.cgColor);g.fillPath()}
    else{g.setLineWidth(width);g.setStrokeColor(tint.cgColor);g.strokePath()}
}
func dot(_ x:CGFloat,_ y:CGFloat,_ r:CGFloat,_ tint:NSColor,_ line:CGFloat=0) {
    let rect=CGRect(x:x-r,y:y-r,width:r*2,height:r*2)
    if line==0{g.setFillColor(tint.cgColor);g.fillEllipse(in:rect)}
    else{g.setStrokeColor(tint.cgColor);g.setLineWidth(line);g.strokeEllipse(in:rect)}
}
func write(_ str:String,_ x:CGFloat,_ y:CGFloat,_ size:CGFloat,_ space:CGFloat,_ font:String,_ color:NSColor){
    (str as NSString).draw(at:CGPoint(x:x,y:y),withAttributes:[.font:NSFont(name:font,size:size)!, .kern:space,.foregroundColor:color])
}
func label(_ key:String,_ title:String,_ size:CGFloat=16,_ tracking:CGFloat=1.1,_ font:String="Menlo-Bold") {
    let bounds=(title as NSString).size(withAttributes:[.font:NSFont(name:font,size:size)!, .kern:tracking])
    sprite(key,Int(ceil(bounds.width))+6,Int(ceil(bounds.height))+5){write(title,2,1,size,tracking,font,white)}
}
func halo(_ x:CGFloat,_ y:CGFloat,_ radius:CGFloat,_ c:NSColor) {
    let colors=[c.cgColor,c.withAlphaComponent(0).cgColor]
    let grad=CGGradient(colorsSpace:CGColorSpaceCreateDeviceRGB(),colors:colors as CFArray,locations:[0,1])!
    let p=CGPoint(x:x,y:y)
    g.drawRadialGradient(grad,startCenter:p,startRadius:0,endCenter:p,endRadius:radius,options:[])
}
// Subtle contours and survey crosses sit behind the live bridge geometry.
sprite("paper",1024,720) {
    path([0,0,1024,0,1024,720,0,720],ink.withAlphaComponent(0.68))
    halo(449,307,695,aqua.withAlphaComponent(0.072))
    for v in 0...20 {
        let x=CGFloat(12+v*50)
        path([x,0,x,720],white.withAlphaComponent(0.044),1)
        for h in 0...14 {
            let y=CGFloat(10+h*50)
            if v==0{path([0,y,1024,y],white.withAlphaComponent(0.044),1)}
            if v%2==0 && h%2==0 {
                path([x-3,y,x+3,y],white.withAlphaComponent(0.2),1)
                path([x,y-3,x,y+3],white.withAlphaComponent(0.2),1)
            }
        }
    }
    for (cx,cy) in [(113,73),(945,610),(547,336)] as [(CGFloat,CGFloat)] {
        for j in 0...12 {
            let radius=CGFloat(31+j*16)
            var contour=[CGFloat]()
            for k in 0...180 {
                let a=CGFloat(k)*CGFloat.pi/90
                let r=radius*(1+0.14*sin(a*5+radius/84)+0.1*cos(a*3-radius/65)+0.034*sin(a*11))
                contour += [cx+1.47*r*cos(a),cy+0.83*r*sin(a)]
            }
            path(contour,aqua.withAlphaComponent(0.049),0.97)
        }
    }
    for i in 0...3 {
        g.saveGState()
        g.translateBy(x:i%2==0 ? 0:1024,y:i<2 ? 0:720)
        g.scaleBy(x:i%2==0 ? 1:-1,y:i<2 ? 1:-1)
        path([2,24,2,2,25,2],white.withAlphaComponent(0.56),2)
        g.restoreGState()
    }
}
sprite("card",370,242) {
    path([0,0,344,0,370,26,370,242,0,242],NSColor(srgbRed:0.045,green:0.091,blue:0.149,alpha:0.97))
    halo(0,20,337,aqua.withAlphaComponent(0.079))
    path([2,0,344,0,370,26,370,241,2,241,2,0],white.withAlphaComponent(0.15),2)
    path([23,90,346,90],white.withAlphaComponent(0.18),1)
    for j in 0...5 {
        let x=CGFloat(324+6*j)
        path([x,231,x+5,222],white.withAlphaComponent(0.18),2)
    }
}
sprite("shine",76,76){halo(38,38,38,white.withAlphaComponent(0.47))}
for (i,title) in ["BLACK ICE","DEEP CACHE","GODHEAD"].enumerated(){
    label("ch\(i)",title,53,-1.8,bold)
    label("tag\(i)","WORLD MAP     /     CHAPTER 0\(i+1)",15,1.72)
}
let districts=["FROSTLINE","NEON QUAY","GLASS MARKET","SKYRAIL","WHITEOUT","APEX",
               "SPILLWAY","KELP BEDS","THE WEIR","PELAGIC","THE HOLLOW","PRESSURE LOCK",
               "NARTHEX","WEST CHOIR","NAVE","EAST CHOIR","BELFRY","SANCTUM"]
for (i,name) in districts.enumerated(){ label("d\(i)",name,34,-0.64,bold) }
for (key,value) in [("relay","RELAY"),("log","JOURNAL"),("cache","CACHE"),("gate","CORE GATE"),
                    ("site","SITE"),("visited","VISITED"),("unknown","UNVISITED"),("sealed","LOCKED"),
                    ("ready","OPEN"),("online","ONLINE"),("claimed","COLLECTED"),("active","AVAILABLE"),
                    ("legend","MAP KEY"),("player","YOU"),("pin","PIN"),("selected","SELECTED"),
                    ("range","RANGE"),("m","M"),("charted","SITES VISITED"),("line","PLANNED ROUTE")]{
    label(key,value,15,1.16)
}
for (i,name) in ["Relays","Journals","Caches","Core gate","Your position","Unvisited","Visited"].enumerated(){
    label("row\(i)",name,19,0.22,body)
}
for (i,lines) in [
    ["Press R at the relay terminal.",""],
    ["Stay inside the ring for 5 seconds.",""],
    ["Climb to the elevated terminal","and press R to activate it."],
    ["Destroy the three locks","around the relay."],
    ["Cross all three ground pads","to close the circuit."],
    ["Press R to read this journal.",""],
    ["Walk into the cache to collect","health and charge."],
    ["Activate all five relays to","unlock the core gate."],
    ["Press R at the gate to enter","the core."],
    ["Use this site as a waypoint.",""],
    ["You activated this relay.",""],
    ["You recovered this journal.",""],
    ["You collected this cache.",""],
].enumerated(){
    for (j,line) in lines.enumerated() where !line.isEmpty {
        label("hint\(i)-\(j)",line,19,0.14,body)
    }
}
for (i,pair) in [("← →","LANDMARK"),("↑ ↓","SITE"),("CLICK / ENTER","PIN"),("BACKSPACE","AUTO ROUTE"),("T / ESC","CLOSE")].enumerated(){
    let (key,action)=pair
    let font=NSFont(name:mono,size:15)!
    let width=ceil((key as NSString).size(withAttributes:[.font:font,.kern:0.55]).width)+23
    let w2=ceil((action as NSString).size(withAttributes:[.font:font,.kern:0.89]).width)
    sprite("key\(i)",Int(width+w2+18),36){
        path([2,2,width,2,width,34,2,34],white.withAlphaComponent(0.13))
        path([2,2,width,2,width,34,2,34,2,2],white.withAlphaComponent(0.29),1.2)
        write(key,12,8,15,0.55,mono,white)
        write(action,width+12,8,15,0.89,mono,white)
    }
}
for i in 0...5{
    sprite("sym\(i)",38,38) {
        switch i {
        case 0:
            path([19,3,35,19,19,35,3,19],white)
            path([19,9,29,19,19,29,9,19],ink)
            path([19,14,24,19,19,24,14,19],white)
        case 1:
            path([8,5,29,5,29,32,8,32],white)
            path([12,10,25,10,25,27,12,27],ink)
            path([15,14,22,14,22,17,15,17],white)
            path([15,20,22,20,22,23,15,23],white)
        case 2:
            path([19,4,32,11,32,26,19,34,6,26,6,11],white)
            path([19,8,28,13,19,18,10,13],ink)
            path([10,17,17,21,17,28,10,24],ink)
            path([21,21,28,17,28,24,21,28],ink)
        case 3:
            path([19,1,35,10,35,28,19,37,3,28,3,10],white)
            path([19,6,30,12,30,26,19,32,8,26,8,12],ink)
            path([19,11,25,19,19,27,13,19],white)
        case 4: dot(19,19,8,ink);dot(19,19,7,white,2.8)
        default: dot(19,19,7.6,white)
        }
    }
}
sprite("done",36,36){
    dot(18,18,13,ink); dot(18,18,12,white,2.5)
    path([11,18,16,23,25,13],white,3)
}
sprite("cursor",52,52) {
    for _ in 0...3 {
        path([3,15,3,3,15,3],white,3)
        g.translateBy(x:52,y:0);g.rotate(by:.pi/2)
    }
}
sprite("pinpoint",28,35) {
    path([6,17,22,17,14,31],white);dot(14,13,11,white);dot(14,13,5,ink)
}
for i in 0..<16 {
    sprite("you\(i)",60,60){
        g.translateBy(x:30,y:30)
        g.rotate(by:CGFloat(i)*CGFloat.pi/8)
        dot(0,0,17,ink,6)
        dot(0,0,17,white,3)
        path([-7,-15,0,-29,7,-15],white)
    }
}
for i in 0...1 {
    sprite("north\(i)",66,64){
        write("N",27,1,16,1.2,mono,white)
        g.translateBy(x:33,y:41)
        if i==1 {g.rotate(by:.pi/2)}
        path([0,-17,12,13,0,7,-12,13],white)
        path([0,-9,0,7,-8,10],ink)
    }
}
try image.representation(using:.png,properties:[:])!.write(to:URL(fileURLWithPath:"assets/chart.png"))
try table.write(toFile:"assets/chart.txt",atomically:true,encoding:.utf8)
print("Map atlas height",posY+height)
