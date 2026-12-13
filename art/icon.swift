import AppKit

let output = URL(fileURLWithPath:CommandLine.arguments[1])
for base in [16,32,128,256,512] {
    for factor in 1...2 {
        let width=base*factor
        let rep=NSBitmapImageRep(bitmapDataPlanes:nil,pixelsWide:width,pixelsHigh:width,bitsPerSample:8,samplesPerPixel:4,hasAlpha:true,isPlanar:false,colorSpaceName:.deviceRGB,bytesPerRow:0,bitsPerPixel:0)!
        let g=NSGraphicsContext(bitmapImageRep:rep)!.cgContext
        g.translateBy(x:0,y:CGFloat(width))
        g.scaleBy(x:CGFloat(width)/1024,y:-CGFloat(width)/1024)
        let outline=CGPath(roundedRect:CGRect(x:58,y:58,width:908,height:908),cornerWidth:208,cornerHeight:208,transform:nil)
        g.addPath(outline); g.clip()
        let top=NSColor(srgbRed:0.06,green:0.07,blue:0.17,alpha:1).cgColor
        let dark=NSColor(srgbRed:0.01,green:0.008,blue:0.041,alpha:1).cgColor
        let mint=NSColor(srgbRed:0.1,green:1,blue:0.94,alpha:1).cgColor
        let hot=NSColor(srgbRed:1,green:0.08,blue:0.22,alpha:1).cgColor
        let bg=CGGradient(colorsSpace:CGColorSpaceCreateDeviceRGB(),colors:[top,dark] as CFArray,locations:[0,1])!
        g.drawLinearGradient(bg,start:.zero,end:CGPoint(x:472,y:1012),options:.drawsAfterEndLocation)
        g.setStrokeColor(hot)
        g.setShadow(offset:.zero,blur:52,color:hot)
        g.setLineWidth(15)
        g.strokeEllipse(in:CGRect(x:172,y:172,width:680,height:680))
        g.setLineWidth(5)
        g.strokeEllipse(in:CGRect(x:145,y:145,width:734,height:734))
        g.setShadow(offset:.zero,blur:26,color:mint.copy(alpha:0.42))
        g.setFillColor(mint)
        g.beginPath()
        g.move(to:CGPoint(x:361,y:307))
        for (x,y) in [(498,307),(624,527),(666,307),(797,307),(719,717),(582,717),(455,495),(412,717),(281,717)]{
            g.addLine(to:CGPoint(x:x,y:y))
        }
        g.closePath()
        g.fillPath()
        g.setShadow(offset:.zero,blur:0,color:nil)
        g.setFillColor(dark);g.fill(CGRect(x:219,y:557,width:590,height:13))
        g.setFillColor(hot);g.fill(CGRect(x:181,y:554,width:284,height:13))
        let suffix=factor==2 ? "@2x":""
        let file="icon_\(base)x\(base)\(suffix).png"
        try rep.representation(using:.png,properties:[:])!.write(to:output.appendingPathComponent(file))
    }
}
