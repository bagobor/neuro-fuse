"""Build the engine of the Red Basilica with Blender's bundled Python.

    blender -b --factory-startup --python-exit-code 1 -P art/pendulum.py
"""
from math import sin, cos, pi, tau, radians
from pathlib import Path
import sys

import bpy
from mathutils import Vector as V

ART = Path(__file__).resolve().parent
ASSETS = ART.parent / "assets"
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
from vistas import Monument, X, Y, Z, finish, materials, collection, scene

materials.clear()
for mat in list(bpy.data.materials):
    if not mat.users:
        bpy.data.materials.remove(mat)


def metal(label, shade, glow, rough=.31, alloy=.78):
    return finish("Meridian / " + label, shade, alloy, rough, (shade,glow))


BLACK=metal("Raven",(.008,.009,.021),.23,.27)
STEEL=metal("Night steel",(.047,.052,.093),.34)
BRONZE=metal("Oxidized bronze",(.27,.082,.024),.37)
GOLD=metal("Antique gilt",(.776,.348,.059),.61,.26)
IVORY=metal("Sunlit bevel",(1.,.757,.364),.73,.21)
AMBER=metal("Fire enamel",(1.,.392,.042),2.32,.26,.18)
RUBY=metal("Garnet",(.414,.002,.043),.88,.22,.33)
CRIMSON=metal("Carmine circuit",(1.,.003,.022),4.05,.29,.1)
VIOLET=metal("Amethyst",(.258,.015,.704),.7,.24,.37)
IRIS=metal("Aether",(.642,.119,1.),1.94,.22,.33)
ENAMEL=metal("Porcelain",(1.,.83,.45),1.71,.29,.17)
for i in (GOLD,IVORY,RUBY,VIOLET,BLACK):
    mat=materials[i].node_tree.nodes.get('Principled BSDF')
    mat.inputs['Coat Weight'].default_value=.45
    mat.inputs['Coat Roughness'].default_value=.12

# Coordinates use the Bevy XY dial. Angles advance clockwise from noon.
O=V((0.,0.,0.))
def ray(a): return V((sin(a),cos(a),0))
def side(a): return V((cos(a),-sin(a),0))
def point(a,r,x=0,z=0): return ray(a)*r+side(a)*x+Z*z

body=collection("Red Basilica · Chapter III")
pieces=[]
class Piece(Monument):
    def __init__(self,name,pivot=O):
        super().__init__(name)
        self.pivot=V((pivot.x,-pivot.z,pivot.y))
        pieces.append(self)

    def publish(self):
        self.build(body)
        obj=body.objects[self.name]
        mesh=obj.data
        assert not mesh.validate(), self.name
        mesh.polygons.foreach_set("use_smooth",[i in self.smooth for i in range(len(self.faces))])
        mesh.calc_loop_triangles()
        print("PIVOT",self.name,tuple(round(q,3) for q in (self.pivot.x,self.pivot.z,-self.pivot.y)),len(mesh.loop_triangles))

    def band(self,mat,r,w,z,t=.09,n=128,origin=O):
        self.ring(mat,origin+Z*z,r,w,t,n=n)

    def bar(self,mat,p,q,w,d=None):
        u=q-p
        assert u.length>1e-5
        self.box(mat,(p+q)*.5,w,u.length,d or w,u.cross(Z).normalized(),u.normalized())

    def jewel(self,mat,c,w,h,d,angle=0,n=8):
        edge=[ray(angle)*h*cos(tau*j/n)+side(angle)*w*sin(tau*j/n) for j in range(n)]
        self.plate(mat,[c+v for v in edge],d*.43,d)

    def teeth(self,mat,r,w,z,n,depth,origin=O):
        # Four cuts per tooth, with one continuous solid rim.
        profile=[]
        for k in range(n):
            for u,off in ((-.48,0),(-.34,0),(-.23,1),(.23,1),(.34,0)):
                profile.append((ray(tau*(k+u)/n),off))
        rows=[]
        for v,off in profile:
            local=origin+Z*z
            rows.append(self.verts([local+v*(r+s*w)+Z*height*depth
                                    for s,height in ((off,-.5),(off,.5),(-.58,.5),(-.58,-.5))]))
        for j,row in enumerate(rows):
            self.connect(rows[j-1],row,mat)


def numerals(dial):
    # Cut the hour labels from individual strokes so no font is needed.
    for i,s in enumerate(("XII","I","II","III","IV","V","VI","VII","VIII","IX","X","XI")):
        a=i*tau/12
        widths=[.21 if ch=="I" else .51 for ch in s]
        x=-(sum(widths)+.102*(len(s)-1))/2
        for ch,w in zip(s,widths):
            def at(u,v,z): return point(a,8.784+v,x+w*u,z)
            strokes={"I":[(.5,.48,.5,-.48)],
                     "V":[(0,.48,.5,-.48),(.5,-.48,1,.48)],
                     "X":[(0,.48,1,-.48),(1,.48,0,-.48)]}[ch]
            for j,(u,y,v,b) in enumerate(strokes):
                dial.bar(BRONZE,at(u,y,.142),at(v,b,.142),.157,.085)
                dial.bar(ENAMEL,at(u,y,.193+j*.003),at(v,b,.193+j*.003),.079 if j else .11,.028)
            for v in [-.48,.48]:
                dial.bar(IVORY,at(-.07,v,.186),at(1.07,v,.186),.069,.04)
            x+=w+.102


def weights(dial):
    # Alternating oval links, swivel collars and a paired ruby plummet.
    for sign in (-1,1):
        dock=V((10.49*sign,-3.43,-.975))
        dial.band(BRONZE,.65,.26,0,.41,32,dock)
        dial.jewel(RUBY,dock,.48,.48,.29,n=10)
        for j in range(15):
            q=dock+V((0,-.456*(j+.87),0))
            axis=V((.43,0,.903)) if j%2 else V((.957,0,-.291))
            dial.ring(GOLD if j%2==0 else BRONZE,q,.236,.093,.083,n=12,a=axis*.67,b=Y*1.46)
        c=q-Y*1.02
        dial.sweep(BRONZE,[(*(c+Y*y),r) for y,r in [
            (-1.398,.018),(-.487,.337),(-.143,.49),(.301,.49),(.558,.113),(.858,.085)]],8)
        for j in range(3):
            dial.sweep(GOLD,[(*(c+Y*(.183*j+y)),r) for y,r in [
                (-.18,.52),(-.113,.591),(-.083,.517)]],10)
        dial.jewel(GOLD,c+V((0,-.526,.337)),.435,.792,.143,0,4)
        dial.jewel(RUBY,c+V((0,-.526,.543)),.348,.659,.134,0,4)
        dial.jewel(CRIMSON,c+V((0,-.526,.682)),.164,.42,.121,0,4)
        for z in [-1.347,-1.889]:
            strand=[]
            for i in range(33):
                a=i/32
                strand.append(V((sign*(10.5-6.8*a),-6.93-3.1*sin(2.22*a)-1.3*a,z)))
            dial.cable(GOLD if z<-1.6 else BRONZE,strand,.039,5,1)
            for j in range(2,32,3):
                dial.jewel(GOLD,strand[j],.111,.141,.085,n=4)
        for i in range(9):
            v=V((sign*(10.72-i*.649),-6.94-3.2*sin(2.22*i/10)-.126*i,-1.7))
            d=V((0,-.39-.129*(i%3),0))
            dial.bar(BRONZE,v,v+d,.046)
            dial.jewel(AMBER if i%2 else IRIS,v+d,.076,.174,.086,0,4)


def face():
    dial=Piece('ClockDial')
    for mat,r,w,z,t in [
        (BLACK,8.98,2.45,-.42,.98),(BRONZE,9.98,.46,.028,.19),
        (GOLD,10.18,.098,.16,.17),(IVORY,10.09,.032,.19,.08),
        (STEEL,9.64,.59,.1,.075),(GOLD,9.866,.04,.192,.06),
        (GOLD,9.43,.065,.15,.087),(BRONZE,8.059,.42,.017,.22),
        (GOLD,8.198,.082,.127,.13),(AMBER,7.936,.042,.142,.07),
        (GOLD,7.754,.091,.04,.145),(BRONZE,2.24,.36,.274,.77),
        (IVORY,2.115,.084,.691,.093),(CRIMSON,2.241,.052,.696,.088),
        (GOLD,2.431,.128,.56,.244),(BLACK,2.38,.194,.788,.09),
        (AMBER,2.395,.02,.842,.033)]:
        dial.band(mat,r,w,z,t)
    numerals(dial)
    weights(dial)
    for i in range(240):
        a=tau*i/240
        mat,length,width= (AMBER,.54,.073) if i%20==0 else (IVORY,.326,.053) if i%4==0 else (GOLD,.126,.025)
        dial.box(mat,point(a,9.836-length/2,0,.172),width,length,.057,side(a),ray(a))
    for i in range(120):
        a=i*tau/120
        dial.box(BRONZE,point(a,9.29,0,.12),.089,.041,.06,side(a),ray(a))
        dial.box(IVORY,point(a,8.304,0,.12),.043,.024,.055,side(a),ray(a))
    for i in range(60):
        a=tau*i/60
        dial.box(IVORY,point(a,8.0,0,.167),.04,.136,.06,side(a),ray(a))
        dial.box(IVORY if i%5==0 else BRONZE,point(a,2.329,0,.864),.042,.107,.04,side(a),ray(a))
        if i%5==0:
            c=point(a+pi/12,8.78,0,.142)
            dial.jewel(GOLD,c,.202,.43,.096,a,4)
            dial.jewel(IRIS if i%10==0 else CRIMSON,c+Z*.109,.118,.243,.091,a,4)
    core=Piece('ClockEscapement')
    core.teeth(GOLD,2.758,.168,.223,60,.297)
    core.band(BLACK,2.603,.32,.397,.085)
    core.band(AMBER,2.65,.036,.47,.053)
    for i in range(24):
        core.box(IVORY,point(i*tau/24,2.563,0,.489),.05,.146,.05,side(i*tau/24),ray(i*tau/24))
    drive=Piece('ClockDrive')
    drive.teeth(BRONZE,7.476,.35,-.049,84,.58)
    drive.band(GOLD,7.459,.153,.246,.136)
    drive.band(STEEL,7.204,.278,.086,.194)
    drive.band(AMBER,7.255,.03,.237,.076)
    for i in range(84):
        a=i*tau/84
        drive.box(GOLD if i%3 else IVORY,point(a,7.64,0,.266),.12,.207,.056,side(a),ray(a))
    outer=Piece('ClockCrown')
    outer.band(BRONZE,10.44,.53,-.394,.47)
    outer.teeth(STEEL,10.65,.26,-.165,96,.37)
    outer.band(GOLD,10.516,.084,.067,.149)
    outer.band(AMBER,10.341,.029,.058,.094)
    for i in range(48):
        a=(i+.5)*tau/48
        outer.jewel(STEEL,point(a,11.376,0,-.572),.114,.284,.25,a,4)
        outer.jewel(IVORY,point(a,11.38,0,-.338),.044,.087,.071,a,4)
    for i in range(48):
        a=tau*i/48
        long=i%4==0
        h=12.32 if long else 11.835 if i%2==0 else 11.18
        w=.56 if long else .4
        xy=lambda x,y,z: point(a,y,x,z)
        outer.plate(GOLD if long else BRONZE,[xy(-w,10.57,-.12),xy(-w*.72,11.02,-.1),
                    xy(0,h,-.09),xy(w*.72,11.02,-.1),xy(w,10.57,-.12)],.49,.25)
        if i%2==0:
            c=xy(0,11.13,.155)
            outer.jewel(RUBY if long else VIOLET,c,.255,.6 if long else .46,.2,a,6)
            outer.jewel(CRIMSON if long else IRIS,c+Z*.18,.067,.295,.08,a,4)
            for s in [-1,1]:
                outer.bar(IVORY,xy(.46*s,10.73,.022),xy(0,h,.022),.049,.082)
        if i%4!=0:
            outer.box(GOLD,xy(0,10.43,.13),.075,.203,.057,side(a),ray(a))


def tracery():
    glass=Piece("ClockOrbit")
    glass.band(GOLD,3.065,.091,-.32,.16)
    glass.band(IRIS,3.185,.033,-.37,.08)
    glass.band(GOLD,6.88,.14,-.52,.258)
    glass.band(BRONZE,6.717,.043,-.495,.105)
    for k in range(12):
        a=k*tau/12
        xy=lambda u,r,z: point(a,r,u,z)
        # Each pierced petal is made of two colours of glass divided by a gilt vein.
        pts=[(0,3.03),(.553,3.76),(1.055,5.27),(1.,5.71),(.73,6.03),(0,6.936)]
        for sign in [-1,1]:
            for j,((x,y),(xx,yy)) in enumerate(zip(pts,pts[1:])):
                if j>0:
                    poly=[xy(x*sign*.96,y,-.791),xy(xx*sign*.96,yy,-.791),xy(xx*sign*.76,yy,-.791),xy(x*sign*.76,y,-.791)]
                    if xx==0:poly.pop(2)
                    glass.plate(VIOLET if k%2 else RUBY,poly,.138,.06)
            glass.cable(GOLD,[xy(x*sign,y,-.47) for x,y in pts],.073,6,3)
            glass.cable(IVORY,[xy(x*sign*.84,y,-.503) for x,y in pts],.024,5,3)
            glass.cable(BRONZE,[xy(x*sign,y,-.62) for x,y in [(.11,3.),
                (.86,4.18),(1.07,4.56),(1.48,5.56),(1.71,6.39)]],.093,5,3)
            glass.cable(VIOLET,[xy(sign*.22,3.14,-.65),xy(sign*.59,4.14,-.67),xy(sign*.655,5.27,-.68),
                            xy(sign*.435,6.11,-.68),xy(0,6.85,-.68)],.036,5,3)
        c=xy(0,5.228,-.537)
        glass.band(GOLD,.71,.112,0,.125,32,c)
        glass.band(AMBER,.602,.026,.014,.083,28,c)
        glass.band(BRONZE,.521,.06,.011,.101,28,c)
        glass.jewel(IRIS if k%2 else CRIMSON,c+Z*.045,.215,.427,.172,a,6)
        glass.bar(GOLD,xy(0,3.16,-.286),xy(0,4.45,-.286),.096,.083)
        glass.bar(IVORY,xy(0,5.995,-.376),xy(0,6.91,-.376),.058,.073)


def gears():
    for i in range(4):
        center=ray((1+i*2)*pi/4)*5.051
        gear=Piece("ClockPinion"+str(i),center)
        gear.teeth(GOLD,1.641,.209,.003,20,.231,center)
        for col,r,w,z in [(BLACK,1.504,.211,.079),(IVORY,1.584,.044,.137),(GOLD,.51,.228,.105),(IVORY,.41,.041,.214)]:
            gear.band(col,r,w,z,.139,40,center)
        for j in range(8):
            a=tau*j/8
            gear.bar(BRONZE,center+point(a,.47,0,.055),center+point(a,1.47,.31,.055),.206,.153)
            gear.bar(GOLD,center+point(a,.47,0,.145),center+point(a,1.47,.31,.145),.044,.044)
            gear.jewel(AMBER,center+point(a,1.481,0,.196),.046,.046,.055,a,6)
        gear.jewel(RUBY,center+Z*.18,.37,.37,.204,0,12)
        gear.jewel(CRIMSON,center+Z*.382,.116,.116,.066)


def hands():
    for hand,angle,length,w,z in [('Hour',97,6.52,.336,.98),('Minute',84,7.86,.211,1.32)]:
        a=radians(angle)
        p=Piece('Clock'+hand)
        def xy(u,r,depth=0):return point(a,r,u,z+depth)
        p.band(BRONZE,2.173,.104,z,.081)
        p.band(IVORY,2.179,.037,z+.062,.048)
        p.plate(GOLD,[xy(-w,2.19),xy(-w*.36,length-1.04),xy(0,length),xy(w*.36,length-1.04),xy(w,2.19)],.121,.082)
        p.bar(ENAMEL,xy(0,2.43,.096),xy(0,length-.16,.096),.078,.058)
        c=xy(0,length-1.02,.091)
        p.band(BLACK,w*1.42,w*.471,0,.17,28,c)
        p.band(IVORY,w*1.59,w*.165,.098,.074,28,c)
        p.jewel(CRIMSON if hand=='Hour' else AMBER,c+Z*.077,w*.88,w*.88,.148,a,8)
        for s in [-1,1]:
            p.bar(IVORY,xy(s*w*.22,2.24,.036),xy(s*w*1.63,length-1.02,.036),.061)
            p.bar(IVORY,xy(s*w*1.63,length-1.02,.036),xy(0,length,.036),.061)


def tethers():
    for s,side_name in [(-1,"L"),(1,"R")]:
        base=V((10.5*s,-3.48,.68))
        p=Piece("ClockTether"+side_name,base)
        def at(t):
            return V((s*(2.18+8.32*t),-.96-2.52*t-.49*sin(2*pi*t),.79-.11*t-.27*sin(pi*t)))
        for j in range(3):
            path=[]
            for i in range(64):
                t=i/63
                a=t*8*pi+j*tau/3
                path.append(at(t)+V((0,.151*cos(a),.144*sin(a))))
            p.cable(CRIMSON if j==0 else RUBY,path,.085 if j==0 else .096,7,1)
        p.cable(CRIMSON,[at(i/63)+Z*.21 for i in range(64)],.062,6,1)
        for t in (.036,.083,.28,.536,.754,.918,.973):
            q=at(t)
            d=(at(t+.05)-at(t-.05)).normalized()
            p.sweep(BRONZE,[(*(q+d*i),w)for i,w in [(-.115,.27),(-.083,.327),(.083,.327),(.115,.27)]],10,axis=Y)
            p.ring(GOLD,q,.337,.069,.063,n=10,a=Z,b=d.cross(Z).normalized())
        for j in range(12):
            t=j/11
            c=at(t)
            p.jewel(CRIMSON,c+Z*.229,.086,.102,.086,n=6)


def persist():
    for obj in pieces:
        obj.publish()
    for workspace in bpy.data.screens:
        for area in workspace.areas:
            for space in area.spaces:
                if space.type=='FILE_BROWSER' and space.params:
                    space.params.directory=b"//"+b" "*128
                    space.params.directory=b"//"
                if space.type=='VIEW_3D':
                    space.region_3d.view_location=(0,0,0)
                    space.region_3d.view_distance=34
                    space.region_3d.view_rotation=(.7071068,.7071068,0,0)
                    space.shading.color_type='MATERIAL'
                    space.overlay.show_overlays=False
    scene.render.filepath="//renders/"
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/'pendulum.blend'),compress=True)
    bpy.ops.export_scene.gltf(filepath=str(ASSETS/'pendulum.glb'),export_format='GLB',
       export_animations=False,export_cameras=False,export_lights=False,export_texcoords=False,export_yup=True)


if __name__=="__main__":
    face()
    tracery()
    gears()
    hands()
    tethers()
    persist()
