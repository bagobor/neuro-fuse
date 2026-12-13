// Run "swift art/vault.swift" from the project folder on macOS.
// All layout coordinates are in points, with the origin at the top left.
import AppKit

let white = NSColor(srgbRed: 0.94, green: 0.98, blue: 1, alpha: 1)
let red = NSColor(srgbRed: 1, green: 0.13, blue: 0.25, alpha: 1)
let mint = NSColor(srgbRed: 0.26, green: 1, blue: 0.96, alpha: 1)
let ink = NSColor(srgbRed: 0.013, green: 0.018, blue: 0.046, alpha: 1)
let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 4096, pixelsHigh: 2048, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
let g = NSGraphicsContext(bitmapImageRep: bitmap)!.cgContext
NSGraphicsContext.current = NSGraphicsContext(cgContext:g, flipped:true)
g.translateBy(x:0,y:2048)
g.scaleBy(x:2,y:-2)
var atlas = ""
var x=2, y=2, row=0
func sprite(_ name:String,_ w:Int,_ h:Int,_ draw:()->Void) {
    if x+w+2>2048 { x=2; y+=row+4; row=0 }
    if y+h>=1024 {print("excess",name,y+h);exit(1)}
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
    sprite("v-"+key,Int(ceil(dim.width))+6,Int(ceil(dim.height))+5){
        text(value,2,1,size,NSColor.white,kern,font)
    }
}
label("hub","NEURAL VAULT",24,2.55,bold)
label("title","NEURAL VAULT",67,-2,bold)
label("subtitle","NEURO FUSE     /     RECOVERY SYSTEM",15,2.1)
label("bits","BITS",17,2)
label("small","V   VAULT",16,1.5)
label("balance","BITS",15,1)
label("chapter","Z   CHAPTER")
label("continue","SPACE   CONTINUE")
label("play","SPACE   START")
label("resume","SPACE   RESUME")
label("back","ESC   BACK")
label("archive","TAB   MEMORIES")
label("next","NEXT CHAPTER")
label("current","CHAPTER")
label("saved","SAVED")
label("failed","SAVE FAILED   /   PROGRESS IS TEMPORARY")
label("line","ADA     /     PRIVATE CHANNEL",18,2)
label("found","ECHO RECOVERED",40,0.4,bold)
label("replay","ENTER   REPLAY")
label("skip","SPACE   SKIP")
label("none","SIGNAL MISSING")
label("toggle","ENTER   TOGGLE")
label("level","CHAPTER")
label("hold","C   COLLAPSE")
label("active","C   RETURN")
label("forced","COLLAPSE LOCKED")
label("danger","×2 BITS",16)
label("guard","Q   GUARD")
label("charge","X   PURGE")
label("ready","X   PURGE READY")
label("hook","G   GRAPPLE")
label("cache","ECHO")
label("h0","DECK COLLAPSE   /   MOVE")
label("h1","RISING CURRENT   /   STAY HIGH")
label("h2","SURGE   /   SEEK HIGH GROUND")
label("p0","HOLD Q   /   ABSORB")
label("p1","TAP Q   /   PARRY")
label("p2","DODGE   /   BLIGHT")
label("gear0","−1 HP PER SHOT",15,0.5)
label("gear1","SHIELD DRAINS FASTER",15,0.5)
label("gear2","BLIGHT TAKES 18 HP",15,0.5)
label("earned","BITS EARNED",15,0.5)
for (i,s) in ["1  UPGRADES","2  GEAR","3  ECHOES","4  NIGHTMARE"].enumerated(){ label("tab\(i)",s,18,1.2) }
for (i,s) in ["VITALITY","SHIELD","CAPACITOR","AIR STEP","REFLEX","REBOOT",
              "BLOOD PRICE","AFTERIMAGE","FEEDBACK","THE TICKET","TWO RECORDINGS","THE CHOICE",
              "PURSUIT","DROUGHT","PERMANENCE"].enumerated(){label("name\(i)",s,23,0.7,bold)}
for (i,s) in ["Raise maximum health by 20 HP.","Hold your shield for 45% longer.","Gain 35% more charge from every source.",
              "Jump a third time before landing.","Extend the parry window from 0.20 to 0.30 seconds.","Survive a lethal hit once per chapter.",
              "Deal 35% more damage. Each shot costs 1 HP.","Dash recovers in 1 second. The shield drains 50% faster.","Kills give 25% charge. Each gold hit takes 18 max HP.",
              "Find the gold signal high above the first chamber.","Follow the high route above the pumps.","Grapple above the final court.",
              "Enemies press harder and attack more often.","Healing restores half as much health.","Neural Collapse stays active throughout the run."].enumerated(){
    label("desc\(i)",s,21,0.25,medium)
}
for (i,s) in ["Ren, the name on that ticket was mine. The voice that said yes was yours.",
              "There were two recordings. One of me, and one of you listening.",
              "You came back for me. I can choose what happens next."].enumerated(){
    label("line\(i)",s,25,0.1,medium)
}
for (k,s) in [("buy","ENTER   INSTALL"),("installed","INSTALLED"),("locked","LOCKED"),
 ("need","INSTALL THE NODE ABOVE FIRST"),("purchased","UPGRADE INSTALLED"),("funds","MORE BITS REQUIRED"),
 ("equip","ENTER   EQUIP"),("equipped","EQUIPPED"),("noSwap","LEAVE COLLAPSE TO CHANGE GEAR"),
 ("notFound","FIND THE GOLD SIGNAL DURING COLLAPSE"),("winFirst","COMPLETE THE CAMPAIGN TO UNLOCK"),
 ("trialLock","SET TRIALS BEFORE STARTING A RUN"),("disabled","DISABLED"),("enabled","ENABLED"),
 ("disabledRow","OFF"),("enabledRow","ON"),("listen","ENTER   LISTEN"),("listenRow","PLAY"),
 ("learn","Earn Bits from kills, objectives and parries."),("effects","Gear takes effect during Neural Collapse."),
 ("routes","Press C, then grapple to the highest gold signal."),("trials","Each active trial adds 100% to your Bit rewards."),
 ("enter","COLLAPSE   /   DOUBLE REWARDS"),("leave","SIGNAL STABLE"),("absorbed","ABSORBED"),("return","PARRIED"),
 ("corrupt","BLIGHT   /   MAX HP REDUCED"),("burst","DISCHARGED   /   BLIGHT CLEARED"),("revive","REBOOTED"),("wait","NOT READY")]{
    if ["learn","effects","routes","trials"].contains(k){label(k,s,21,0.22,medium)}
    else {label(k,s,17,0.9)}
}
for i in 0..<6{
    sprite("v-icon\(i)",52,52){
        let w=NSColor.white
        g.setStrokeColor(w.cgColor);g.setLineWidth(3.3);g.setLineJoin(.miter)
        func path(_ points:[CGFloat]){
            g.beginPath();g.move(to:CGPoint(x:points[0],y:points[1]))
            for j in stride(from:2,to:points.count,by:2){g.addLine(to:CGPoint(x:points[j],y:points[j+1]))}
            g.strokePath()
        }
        switch i{
        case 0: box(19,6,14,40,w);box(6,19,40,14,w)
        case 1: path([26,4,44,11,41,32,26,46,11,32,8,11,26,4]);poly([26,10,38,15,36,29,26,39],w)
        case 2: poly([27,4,42,4,29,22,42,22,12,49,21,30,9,30],w)
        case 3: for n in 0..<3{let y=CGFloat(n)*12+6;path([9,y+11,26,y,43,y+11])}
        case 4: path([5,26,26,9,47,26,26,43,5,26]);g.setFillColor(w.cgColor);g.fillEllipse(in:CGRect(x:19,y:19,width:14,height:14))
        default: g.addArc(center:CGPoint(x:26,y:27),radius:18,startAngle:-0.81,endAngle:3.95,clockwise:false);g.strokePath();box(23,3,6,24,w)
        }
    }
}
sprite("v-visor",640,360){
    g.setStrokeColor(NSColor.white.cgColor)
    for i in 0..<2{
        g.saveGState()
        if i==1{g.translateBy(x:640,y:0);g.scaleBy(x:-1,y:1)}
        for r in 0...7{
            let dx=CGFloat(r)*6
            g.setAlpha(0.72/CGFloat(1+r));g.setLineWidth(r==0 ? 1.2 : 0.65)
            g.move(to:CGPoint(x:89+dx,y:0));g.addLine(to:CGPoint(x:22+dx,y:129))
            g.addLine(to:CGPoint(x:22+dx,y:231));g.addLine(to:CGPoint(x:89+dx,y:360));g.strokePath()
        }
        g.restoreGState()
    }
}
print(y+row)
try bitmap.representation(using:.png,properties:[:])!.write(to:URL(fileURLWithPath:"assets/vault.png"))
try atlas.write(toFile:"assets/vault.txt",atomically:true,encoding:.utf8)
