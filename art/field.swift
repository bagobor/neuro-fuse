// Run "swift art/field.swift" from the project folder on macOS.
// All layout coordinates are in points, with the origin at the top left.
import AppKit

let white = NSColor(srgbRed: 0.94, green: 0.98, blue: 1, alpha: 1)
let red = NSColor(srgbRed: 1, green: 0.13, blue: 0.25, alpha: 1)
let mint = NSColor(srgbRed: 0.26, green: 1, blue: 0.96, alpha: 1)
let ink = NSColor(srgbRed: 0.013, green: 0.018, blue: 0.046, alpha: 1)
let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 4096, pixelsHigh: 1024, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
let g = NSGraphicsContext(bitmapImageRep: bitmap)!.cgContext
NSGraphicsContext.current = NSGraphicsContext(cgContext:g, flipped:true)
g.translateBy(x:0,y:1024)
g.scaleBy(x:2,y:-2)
var atlas = ""
var x=2, y=2, row=0
func sprite(_ name:String,_ w:Int,_ h:Int,_ draw:()->Void) {
    if x+w+2>2048 { x=2; y+=row+4; row=0 }
    if y+h>=512 {print("excess",name,y+h);exit(1)}
    atlas+="\(name) \(x) \(y) \(w) \(h)\n"
    g.saveGState()
    g.translateBy(x:CGFloat(x), y:CGFloat(y))
    g.clip(to:CGRect(x:0,y:0,width:w,height:h))
    draw()
    g.restoreGState()
    x+=w+4
    row=max(row,h)
}
func box(_ x:CGFloat,_ y:CGFloat,_ w:CGFloat,_ h:CGFloat,_ c:NSColor) {
    g.setFillColor(c.cgColor);g.fill(CGRect(x:x,y:y,width:w,height:h))
}
func poly(_ p:[CGFloat], _ c:NSColor) {
    g.setFillColor(c.cgColor);g.beginPath();g.move(to:CGPoint(x:p[0],y:p[1]))
    for i in stride(from:2,to:p.count,by:2) { g.addLine(to:CGPoint(x:p[i],y:p[i+1])) }
    g.closePath();g.fillPath()
}
func text(_ s:String,_ x:CGFloat,_ y:CGFloat,_ size:CGFloat,_ c:NSColor,_ space:CGFloat=1.2,_ font:String="Menlo-Bold") {
    let f=NSFont(name:font,size:size)!
    let attr:[NSAttributedString.Key:Any]=[.font:f,.foregroundColor:c,.kern:space]
    (s as NSString).draw(at:NSPoint(x:x,y:y),withAttributes:attr)
}
func bars(_ x:CGFloat,_ y:CGFloat,_ n:Int,_ c:NSColor) {
    for i in 0..<n{
        let l=x+CGFloat(i)*10
        poly([l,y+16,l+7,y,l+13,y,l+6,y+16],c)
    }
}
func arrow(_ x:CGFloat,_ y:CGFloat,_ c:NSColor) {
    poly([x,y,x+7,y,x+16,y+10,x+7,y+20,x,y+20,x+9,y+10],c)
}

let bold = "HelveticaNeue-Bold", mono = "Menlo-Bold", medium = "HelveticaNeue-Medium"
func label(_ key:String,_ value:String,_ size:CGFloat=17,_ kern:CGFloat=1.1,_ font:String="Menlo-Bold"){
    let f=NSFont(name:font,size:size)!
    let dim=(value as NSString).size(withAttributes:[.font:f,.kern:kern])
    sprite("f-"+key,Int(ceil(dim.width))+6,Int(ceil(dim.height))+5){
        text(value,2,1,size,NSColor.white,kern,font)
    }
}

for (key,value) in [
 ("deflect","ARMORED   /   AIM LOW OR USE VOLT"),("unlocked","GUARD BROKEN"),
 ("rush","RUSH   /   SIDESTEP"),("sweep","SWEEP   /   JUMP"),("spin","SPIRAL   /   STRAFE"),("quake","SLAM   /   MOVE"),("pulse","SHOCKWAVE   /   JUMP"),
 ("try","F6   COMBAT LAB"),("lab0","HUNTING PACK"),("lab1","ICE"),("lab2","WRAITH"),("lab3","WIDOW"),("lab4","OVERLORD"),
 ("next","F6   NEXT ENEMY"),("slow","F7   SLOW MOTION"),("real","F7   NORMAL SPEED"),("leaveLab","ESC  EXIT LAB"),("replay","RESETTING SIMULATION"),
 ("route","RELAYS"),("map","T   DISTRICT MAP"),("side","VIOLET TRAIL   /   OPTIONAL"),("up","G   GRAPPLE TO THE TOWER"),
 ("interact","R   RESTORE RELAY"),("read","R   READ ADA’S JOURNAL"),("leave","R   ENTER THE CORE"),
 ("access","FIVE RELAYS REQUIRED"),("shield","STAND IN THE GOLD RING"),("touch","CROSS ALL THREE GOLD PLATES"),
 ("shoot","SHATTER THE THREE GOLD LOCKS"),("rel","RELAY RESTORED   /   CHECKPOINT"),
 ("open","ALL RELAYS ONLINE   /   CORE OPEN"),("cache","CACHE FOUND   /   HEALTH AND CHARGE"),
 ("return","CHECKPOINT RESTORED"),("gate","CORE GATE"),("clue","FOLLOW THE GOLD SIGNAL   /   T FOR MAP"),
 ("link","RELAY"),("pin","PIN"),("log","ADA   /   FIELD JOURNAL"),("data","JOURNAL"),("supply","CACHE"),("meter","M")
]{label(key,value,17,1.1)}
for (i,line) in [
    "I used to count the trains from our bedroom window. Ren counted the seconds between them.",
    "At seven we hid our names in a station timetable. There’s a train for Ada at 03:14.",
    "The scanner gave the city a sky. I chose the last night before the hospital.",
    "I kept a pink petal in my coat. They copied the coat down to the loose thread.",
    "Someone drew a door on the last platform. Ren’s handwriting says it opens from my side.",
    "All these empty towers are running the same minute of my life.",
    "The first thing I heard under the water was my heartbeat. Then a second, slower one.",
    "I named the big one Aurelia. Her tentacles follow the rhythm of the ventilator.",
    "Ren played the tide through a speaker by my bed. I could tell when the tape started over.",
    "The pumps went quiet for nine seconds. I heard the nurse ask who signed for the copy.",
    "My chart says I was asleep. The recording says I asked them to wait.",
    "I sent a pulse up the cable. Three little knocks, like we used to do through the wall.",
    "The bells ring once for every time they’ve restored me from a backup.",
    "One version of me knows how to swim. I never learned.",
    "There’s a room in here where Ren is still waiting to hear the answer.",
    "The red eye opens when I try to leave. Last night it blinked first.",
    "I found the original recording. Behind Ren’s voice, I can hear myself breathing.",
    "Ren, if you hear the knocks, give me time to answer."
].enumerated(){
    label("journal\(i)",line,21,0.12,medium)
}
for (i,s) in ["BLACK ICE","DEEP CACHE","GODHEAD"].enumerated(){label("region\(i)",s,38,0.2,bold)}
try bitmap.representation(using:.png,properties:[:])!.write(to:URL(fileURLWithPath:"assets/field.png"))
try atlas.write(toFile:"assets/field.txt",atomically:true,encoding:.utf8)
