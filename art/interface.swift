// Run "swift art/interface.swift" from the project folder on macOS.
// All layout coordinates are in points, with the origin at the top left.
import AppKit

let white = NSColor(srgbRed: 0.94, green: 0.98, blue: 1, alpha: 1)
let red = NSColor(srgbRed: 1, green: 0.13, blue: 0.25, alpha: 1)
let mint = NSColor(srgbRed: 0.26, green: 1, blue: 0.96, alpha: 1)
let ink = NSColor(srgbRed: 0.013, green: 0.018, blue: 0.046, alpha: 1)
let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 4736, pixelsHigh: 7920, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
let g = NSGraphicsContext(bitmapImageRep: bitmap)!.cgContext
NSGraphicsContext.current = NSGraphicsContext(cgContext:g, flipped:true)
g.translateBy(x:0,y:7920)
g.scaleBy(x:2,y:-2)
var atlas = ""
var x=2, y=2, row=0
func sprite(_ name:String,_ w:Int,_ h:Int,_ draw:()->Void) {
    if x+w+2>2368 { x=2; y+=row+4; row=0 }
    if y+h>=3960 {print("excess",name,y+h);exit(1)}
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
let letter:[Character:[[CGFloat]]] = [
    "N":[[0,100,0,0,27,0,64,53,64,0,91,0,91,100,64,100,27,47,27,100]],
    "E":[[0,100,0,0,84,0,76,22,28,22,28,39,74,39,67,59,28,59,28,78,84,78,76,100]],
    "U":[[0,0,28,0,28,75,62,75,62,0,90,0,90,81,71,100,18,100,0,82]],
    "R":[[0,100,0,0,76,0,91,15,91,52,75,65,96,100,62,100,42,65,28,65,28,100],[28,22,28,43,61,43,63,41,63,24,61,22]],
    "O":[[0,18,18,0,73,0,91,18,91,82,73,100,18,100,0,82],[28,26,32,22,60,22,63,25,63,74,59,78,32,78,28,74]],
    "F":[[0,100,0,0,87,0,79,23,29,23,29,42,76,42,68,65,29,65,29,100]],
    "S":[[2,17,19,0,90,0,82,23,31,23,31,36,73,40,89,55,89,82,71,100,0,100,8,77,60,77,60,63,17,59,2,44]]
]
func word(_ s:String,_ x:CGFloat,_ y:CGFloat,_ scale:CGFloat,_ c:NSColor) {
    g.saveGState();g.translateBy(x:x,y:y)
    g.concatenate(CGAffineTransform(a:scale,b:0,c:-0.193*scale,d:scale,tx:0,ty:0))
    for ch in s {
        g.setFillColor(c.cgColor);g.beginPath()
        for p in letter[ch]!{
            g.move(to:CGPoint(x:p[0],y:p[1]))
            for i in stride(from:2,to:p.count,by:2){g.addLine(to:CGPoint(x:p[i],y:p[i+1]))}
            g.closePath()
        }
        g.fillPath(using:.evenOdd)
        g.translateBy(x:ch=="E" || ch=="F" ? 91:99,y:0)
    }
    g.restoreGState()
}
sprite("logo",634,260){
    func logo(){
        word("NEURO",56,6,1.175,white)
        word("FUSE",32,132,1.175,red)
        for i in 0..<3{
            let start=CGFloat(i)*25+486
            poly([start,132,start+16,132,start-47,249.5,start-63,249.5],red)
        }
    }
    logo()
    // Offset a few narrow scanlines through both rows of lettering.
    for (yy,dx,hh) in [(43,-8,2),(91,13,3),(152,-5,2),(212,11,4),(233,-9,1)] {
        g.saveGState()
        let r=CGRect(x:0,y:yy,width:634,height:hh)
        g.clip(to:r);g.clear(r);g.translateBy(x:CGFloat(dx),y:0);logo()
        g.restoreGState()
    }
    box(36,51,58,1,mint);box(594,96,34,2,white);box(0,218,42,2,red)
    box(311,253,72,1,red);box(404,118,37,1,ink)
}
sprite("bindings",625,488) {
    text("CONTROLS",1,0,59,white,1.5,"HelveticaNeue-Bold")
    let rows=[("MOVE  /  LOOK","WASD  /  MOUSE OR ARROWS"),("FIRE  /  SWAP","LMB OR J  /  1  2  3"),("SHATTER","RMB  /  E  /  K"),("INTERACT","R"),("DOUBLE JUMP  /  DASH","SPACE × 2  /  SHIFT"),("GRAPPLE","G  /  MIDDLE MOUSE"),("ABSORB CYAN","HOLD Q"),("RETURN RED","TAP Q AT IMPACT"),("DODGE GOLD","DASH TO AVOID BLIGHT"),("DISCHARGE + CLEANSE","X AT FULL CHARGE"),("NEURAL COLLAPSE","C   /   8 SEC LOCK"),("VAULT / MEMORIES / MAP","V  /  TAB  /  T"),("AIM  /  MUSIC","−  +   /   [  ]"),("PAUSE / SCENIC VIEW","ESC  /  F8 OUTDOORS")]
    for (i,row) in rows.enumerated(){
        let yy=CGFloat(i)*26+81
        box(4,yy-4,612,1,white.withAlphaComponent(0.18))
        text(row.0,6,yy,16,white,0.8)
        text(row.1,271,yy,16,mint,0.7)
    }
    text("Kills within 5 m restore 12 HP.",5,460,19,white,0.6,"HelveticaNeue-Medium")
}
sprite("fade",384,252){
    let cs=CGColorSpaceCreateDeviceRGB()
    let grad=CGGradient(colorsSpace:cs, colors:[ink.withAlphaComponent(0.99).cgColor,ink.withAlphaComponent(0.88).cgColor,ink.withAlphaComponent(0.0).cgColor] as CFArray, locations:[0,0.24,0.62])!
    g.drawLinearGradient(grad,start:.zero,end:CGPoint(x:384,y:0),options:.drawsAfterEndLocation)
}
sprite("edges",384,252){
    let colors=[NSColor.white.withAlphaComponent(0).cgColor,NSColor.white.withAlphaComponent(0.05).cgColor,NSColor.white.cgColor]
    let grad=CGGradient(colorsSpace:CGColorSpaceCreateDeviceRGB(),colors:colors as CFArray, locations:[0,0.56,1])!
    g.translateBy(x:192,y:126);g.scaleBy(x:1.524,y:1)
    g.drawRadialGradient(grad,startCenter:.zero,startRadius:20,endCenter:.zero,endRadius:175,options:.drawsAfterEndLocation)
}
sprite("sector",494,32) {
    bars(2,6,3,red)
    text("SECTOR  09",53,4,16,white,3.1)
    box(202,14,60,1,white.withAlphaComponent(0.49))
    text("BLACK ICE",283,4,16,red,3.3)
}
sprite("action",346,60){
    poly([2,0,346,0,346,41,327,60,2,60],NSColor.white)
    g.clear(CGRect(x:0,y:47,width:14,height:2))
    g.clear(CGRect(x:332,y:13,width:14,height:2))
}
sprite("arrows",42,24) {arrow(2,2,NSColor.white);arrow(16,2,NSColor.white)}
for (key,s) in [("archive","MEMORIES"),("seek","FIND THE REST"),("start","START RUN"),("controls","CONTROLS"),("quit","QUIT"),("back","BACK"),("return","MAIN MENU"),("resume","RESUME"),("again","RETRY"),("replay","NEW RUN")] {
    sprite(key,260,40){ text(s,1,4,24,NSColor.white,2.55,"HelveticaNeue-Bold") }
}
for (key,s) in [("paused","PAUSED"),("lost","SIGNAL LOST"),("won","ICE BROKEN"),("trueEnd","HOME AGAIN")] {
    sprite(key,628,102){text(s,0,2,79,NSColor.white,-2.3,"HelveticaNeue-Bold")}
}
for (key,s) in [("music","MUSIC"),("mute","SOUND OFF"),("sound","SOUND ON"),("screen","FULLSCREEN"),("wave","LEVEL"),("total","/ 03"),("score","SCORE"),("dash","DASH"),("shatter","SHATTER"),("hostiles","HOSTILES"),("boss","ICE  /  OVERLORD"),("kills","KILLS"),("link","INTEGRITY"),("shift","SHIFT"),("rmb","RMB"),("sensitivity","LOOK"),("warning","LOW INTEGRITY"),("critical","CRITICAL"),("legs","LEGS"),("arm","ARM"),("wing","WING"),("core","CORE")] {
    sprite(key,Int(CGFloat(s.count)*11.72)+4,25){text(s,1,3,15,NSColor.white,2.4)}
}
for (key,s) in [("m","M"),("f","F")] {
    sprite(key,30,26){
        g.setStrokeColor(white.withAlphaComponent(0.52).cgColor);g.setLineWidth(1.1)
        g.stroke(CGRect(x:1,y:1,width:28,height:24))
        text(s,10,3,15,white,0)
    }
}
for i in 0...9{
    sprite("d\(i)",46,76){text(String(i),3,-2,68,NSColor.white,0,"HelveticaNeue-Bold")}
}
sprite("reticle",54,54){
    for i in 0..<4 {
        g.saveGState()
        g.translateBy(x:27,y:27);g.rotate(by:CGFloat(i)*CGFloat.pi/2)
        box(-2,8,4,10,ink.withAlphaComponent(0.74))
        box(-1,9,2,8,white)
        g.restoreGState()
    }
    box(25,25,4,4,mint)
}
sprite("hit",54,54) {
    for i in 0..<4 {
        g.saveGState()
        g.translateBy(x:27,y:27);g.rotate(by:CGFloat(i)*CGFloat.pi/2+CGFloat.pi/4)
        box(-1.5,10,3,14,NSColor.white);g.restoreGState()
    }
}
sprite("plus",40,40){box(12,1,16,38,NSColor.white);box(1,12,38,16,NSColor.white)}
sprite("radar",158,158) {
    let center=CGPoint(x:79,y:79)
    g.setFillColor(ink.withAlphaComponent(0.68).cgColor)
    g.fillEllipse(in:CGRect(x:7,y:7,width:144,height:144))
    for d in [70,144] {
        g.setStrokeColor(mint.withAlphaComponent(d==70 ? 0.22:0.52).cgColor);g.setLineWidth(1)
        g.strokeEllipse(in:CGRect(x:79-d/2,y:79-d/2,width:d,height:d))
    }
    for i in 0..<48{
        g.saveGState();g.translateBy(x:center.x,y:center.y);g.rotate(by:CGFloat(i)*CGFloat.pi/24)
        box(-0.7,67,1.4,i%12==0 ? 10:3,mint.withAlphaComponent(i%12==0 ? 0.89:0.42))
        g.restoreGState()
    }
    poly([79,79,31,26,51,13,79,7,107,13,127,26],mint.withAlphaComponent(0.11))
    poly([79,70,85,85,79,82,73,85],mint)
}
sprite("blip",20,20){poly([10,1,19,10,10,19,1,10],NSColor.white)}
sprite("segment",32,18){poly([5,1,32,1,27,17,0,17],NSColor.white)}
sprite("pixel",8,8){box(0,0,8,8,NSColor.white)}
sprite("burst",48,38){
    for i in 0..<3{
        let a=CGFloat(i)*CGFloat.pi*2/3
        g.saveGState();g.translateBy(x:24,y:20);g.rotate(by:a)
        poly([-4,-8,0,-18,4,-8,0,0],NSColor.white);g.restoreGState()
    }
}
sprite("skip",194,26){text("SPACE  /  SKIP",1,4,15,white,2)}
for (id,title) in [("sector2","DEEP CACHE"),("sector3","GODHEAD")] {
    sprite(id,440,32){
        bars(2,6,3,red);text(id=="sector2" ? "SECTOR  10":"SECTOR  11",53,4,16,white,3.1)
        box(202,14,60,1,white.withAlphaComponent(0.49));text(title,283,4,16,red,3.3)
    }
}
for (i,title) in ["BLACK ICE","DEEP CACHE","GODHEAD"].enumerated(){
    let key=["ice","cache","god"][i]
    let sub=["Choose your first key. Recover both and escape.","Board the platform, then destroy the pump cores.","Break the Overlord’s tethers when its shield rises."][i]
    sprite(key,644,164){
        bars(0,6,3,mint);text("LEVEL   /   0"+String(i+1),47,3,17,mint,3)
        text(title,0,33,66,white,0.4,"HelveticaNeue-Bold")
        text(sub,2,122,22,white,0.32,"HelveticaNeue-Medium")
    }
}
sprite("clear",292,52){text("SECTOR CLEAR",0,4,30,NSColor.white,2.1,"HelveticaNeue-Bold")}
let dialogue=[
    "Ren? It’s your sister. I’m still inside the scanner.",
    "They copied my fear. That’s what’s hunting you.",
    "Find both memory keys. Get me out of here.",
    "I can see the tanks. One of them is mine.",
    "The reactor feeds on us. It resets us every night.",
    "Stop both pumps before I forget your name.",
    "That face in the sky. That’s my last copy.",
    "Cut both tethers. Then kill the Overlord.",
    "I remember the beach, Ren. I can feel the sun."
]
for (i,line) in dialogue.enumerated(){
    sprite("ada"+String(i),780,42){
        text("ADA",2,9,18,mint,2.2)
        text(line,70,4,24,white,0.12,"HelveticaNeue-Medium")
    }
}
let hints=[
    ("equip1","01    PULSE"),("equip2","02    VOLT LOOM"),("equip3","03    NULL STAR"),
    ("objective1","MEMORY KEYS"),("objective2","PUMP ONE"),("objective3","OVERLORD"),
    ("dais","JUMP ONTO THE GOLD PLATFORM"),
    ("rotating","SHOOT THE THREE MOVING CORES"),("seize","DISABLE COOLANT"),
    ("exfil","ESCAPE"),("break","SHOOT THE GOLD ANCHOR"),("exfiltip","REACH THE GREEN EXIT"),
    ("dodge","JUMP OR DASH OUT"),("beam","JUMP THE RED BEAM"),("pumping","HOLD THE PLATFORM"),
    ("survive","SHIELD DOWN"),("phase1","I     /     SENTINEL"),("phase2","II     /     TEMPEST"),("phase3","III     /     FRENZY"),
    ("haste","OVERCLOCK"),("siphon","SIPHON"),("barrier","SHIELDED"),("shatter1","TETHER EXPOSED"),
    ("drain","SIPHON   /   +7 HP PER KILL"),("speed","OVERCLOCK   /   FASTER FIRE AND DASH"),
    ("path","CHOOSE YOUR FIRST KEY"),("crypt","WEST   /   HEAL ON KILL"),("server","EAST   /   FIRE FASTER"),
    ("finish","SHIFT   /   DASH THROUGH TO HEAL"),("refund","FUSED   /   +30 HP   /   SKILLS READY"),
    ("swipe","DASH"),("leap","SIDESTEP"),("strafe","STRAFE"),("hop","JUMP"),("behind","BEHIND"),("fan","DODGE"),
    ("near","TAKE THE VIOLET GATE BACK"),("take","FIND THE OTHER KEY"),("spots","SHOOT THE GLOWING CORES"),
    ("warning2","POWER SURGE"),("breach","BREACH"),("hidden","DORMANT"),
    ("key1","[ R ]   RECOVER KEY"),
    ("unlock","RETURN GATE ONLINE"),("portal","ENTER THE VIOLET GATE"),

    ("relics","1   2   3     /     SWITCH"),("echo","ADA   /   SIGNAL FOUND")]
for (key,s) in hints{
    sprite(key,Int(CGFloat(s.count)*12.77)+8,32){text(s,2,5,17,NSColor.white,2.45)}
}
// Memory archive. Keep the transcription visible after each voice finishes.
let lilac=NSColor(srgbRed:0.793,green:0.628,blue:1,alpha:1)
let scenes=["THREE TAPS","THE BARGAIN","BEHIND GLASS","ONE MORE MINUTE","THE ALARM","DEAD AIR","LOST SIGNAL"]
let place=["01    /    LOW TIDE     +     ELEVEN YEARS AGO","02    /    ADMISSIONS     +     08:42","03    /    SCANNER 04     +     09:16","04    /    CONTROL BOOTH     +     09:17","05    /    PLAYBACK     +     09:18","06    /    INTERCOM     +     09:19"]
let clue=["Black Ice   /   On the avenue between the launch pads.","Black Ice   /   Across from the tanks in the west ward.","Deep Cache   /   Near the entrance to the pump hall.","Deep Cache   /   Behind the three moving cores.","Godhead   /   Along the western edge of the inner ring.","Godhead   /   Between the eastern obelisks."]
let dialogueLog=[
    ("ADA","We had a code when we swam past the rocks."),
    ("REN","Three taps on my wrist meant, pull me out."),
    ("ADA","Mum needed surgery. The lab offered to pay for one scan."),
    ("REN","We picked the beach. It was your happiest memory."),
    ("ADA","I tapped three times on the glass."),
    ("REN","I heard you. I put my hand over yours."),
    ("REN","They wanted one more minute. Mum was still in surgery."),
    ("REN","I signed your name, Ada."),
    ("ADA","They turned that minute into an alarm."),
    ("ADA","Every time it rings, I wake up in the tank."),
    ("REN","I pulled the wire so I could stop hearing you."),
    ("ADA","I kept tapping long after the sound went dead."),
    ("REN","I heard you the first time. I should have let you out."),
    ("ADA","Then answer me, Ren."),
    ("REN","I’ve got you. Come on. Let’s go home."),
    ("ADA","I remember the beach, Ren. I can feel the sun.")
]
for (i,s) in scenes.enumerated(){
    sprite("heading"+String(i),764,104){
        text(s,0,0,80,white,-1.8,"HelveticaNeue-CondensedBlack")
    }
}
for (i,s) in place.enumerated(){
    sprite("where"+String(i),659,32){text(s,0,3,16,lilac,2.55)}
    sprite("clue"+String(i),715,50){text(clue[i],0,6,22,white,0.2,"HelveticaNeue-Medium")}
}
for (i,pair) in dialogueLog.enumerated(){
    let (speaker,phrase)=pair
    if i<12{
        sprite("line"+String(i),728,110){
            text(speaker,1,1,17,speaker=="ADA" ? mint:lilac,3.7)
            var line=""
            var yy:CGFloat=34
            let font=NSFont(name:"HelveticaNeue-Medium",size:26)!
            for word in phrase.components(separatedBy:" "){
                let next=line.isEmpty ? word : line+" "+word
                if (next as NSString).size(withAttributes:[.font:font]).width > 692{
                    text(line,0,yy,26,white,0,"HelveticaNeue-Medium")
                    yy+=34
                    line=word
                }else{line=next}
            }
            text(line,0,yy,26,white,0,"HelveticaNeue-Medium")
        }
    }else{
        let font=NSFont(name:"HelveticaNeue-Medium",size:25)!
        let measured=(phrase as NSString).size(withAttributes:[.font:font]).width
        sprite("line"+String(i),Int(measured)+84,44){
            text(speaker,0,9,18,speaker=="ADA" ? mint:lilac,2.2)
            text(phrase,72,4,25,white,0,"HelveticaNeue-Medium")
        }
    }
}
let tags=[("mem","MEMORY ARCHIVE"),("returnKey","[ ESC ]   BACK"),("recovered","RECOVERED"),
    ("rotate","Q / E   ROTATE"),("helpNav","←  →    SELECT"),("helpReplay","ENTER   PLAY FILM"),
    ("readKey","[ R ]   RECOVER MEMORY"),("hintTab","[ TAB ]   MEMORIES"),("locked","FRAGMENT MISSING"),
    ("inventory","MEMORIES"),("seekHint","FIND THE MISSING MEMORIES"),("send","[ ENTER ]   CALL ADA"),
    ("finishCall","[ ENTER ]   FINISH WITHOUT THE FULL RECORDING"),("taps","TAP SPACE THREE TIMES"),("release","SCAN ENDED"),
    ("connected","SIGNAL RECOVERED"),("miss","SOME MEMORIES ARE STILL MISSING"),("respond","KNOCK ON THE GLASS"),
    ("saveError","MEMORIES AVAILABLE THIS SESSION ONLY"),("restored","ALL SIX MEMORIES RECOVERED"),("newPiece","MEMORY RECOVERED"),
    ("shell","SHELL"),("ticket","TICKET"),("bracelet","BRACELET"),("waiver","WAIVER"),("recorder","RECORDER"),("intercom","INTERCOM")]
for (key,s) in tags{
    sprite(key,Int(CGFloat(s.count)*14)+9,34){text(s,2,4,18,NSColor.white,2.78)}
}
sprite("glyph",44,52){
    poly([21,1,39,18,25,51,28,20],NSColor.white)
    poly([18,4,4,23,19,48,23,20],NSColor.white)
    poly([29,3,40,14,36,2],NSColor.white)
}
sprite("unknown",186,205){
    poly([93,2,182,85,93,200,5,85],lilac.withAlphaComponent(0.4))
    poly([93,6,178,85,93,196,9,85],ink)
    text("?",68,46,80,lilac,0,"HelveticaNeue-Bold")
}
let script=try String(contentsOfFile:"art/flashbacks.tsv",encoding:.utf8)
for (i,row) in script.split(separator:"\n").enumerated() {
    let cols=row.components(separatedBy:"\t")
    let line=cols[3].replacingOccurrences(of:"'",with:"’")
    let subtitleFont=NSFont(name:"HelveticaNeue-Medium",size:26)!
    let measured=(line as NSString).size(withAttributes:[.font:subtitleFont]).width
    sprite("voice"+String(i),Int(measured.rounded(.up))+89,48){
        text(cols[2].uppercased(),4,12,18,cols[2]=="Ada" ? mint:lilac,2.26)
        text(line,79,6,26,white,0,"HelveticaNeue-Medium")
    }
}
for (i,tag) in ["THREE TAPS","THE BARGAIN","BEHIND GLASS","ONE MORE MINUTE","THE ALARM","DEAD AIR"].enumerated() {
    sprite("reel"+String(i),504,40){
        bars(0,12,2,lilac)
        text("0"+String(i+1)+"   /   "+tag,39,7,19,white,2.5)
    }
}
sprite("movieHelp",369,38){text("P   PAUSE      SPACE   SKIP",1,7,17,white,2)}
sprite("movieHold",260,38){text("P   RESUME",5,7,18,white,2)}
print("Atlas height",y+row)
try bitmap.representation(using:.png,properties:[:])!.write(to:URL(fileURLWithPath:"assets/interface.png"))
try atlas.write(toFile:"assets/interface.txt",atomically:true,encoding:.utf8)
