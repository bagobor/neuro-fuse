"""Build the neural scanner with blender -b --factory-startup -P vessel.py."""

from math import pi, tau, sin, cos, exp, sqrt
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
from ice import Part, collection, export, finish, materials, scene, X, Y, Z

rng = Random(215)
vessel = collection("Admission")


def surface(name, rgb, metal=.05, rough=.42, light=.1):
    return finish("Admission / "+name, rgb, metal, rough, (rgb,light))


SKIN = surface("Skin", (.667,.303,.183), .021, .48, .42)
BLUSH = surface("Warmth", (.593,.212,.131), .018, .46, .36)
ROSE = surface("Lip", (.52,.094,.077), .04,.34,.34)
MOUTH = surface("Mouth", (.066,.006,.011), .02,.61,.16)
TEETH = surface("Teeth", (.739,.659,.509), .01,.41,.32)
COAL = surface("Lashes", (.009,.005,.008), .04,.51,.16)
HAIR = surface("Hair", (.032,.012,.013), .12,.38,.21)
LOCK = surface("Auburn", (.099,.029,.019), .22,.31,.19)
SCLERA = surface("Sclera", (.811,.779,.663), .02,.28,.427)
IRIS = surface("Iris", (.014,.274,.258), .16,.21,.43)
FOAM = surface("Catchlight", (.573,.933,.975), .17,.16,1.29)
VELVET = surface("Slate", (.016,.041,.056), .16,.54,.23)
SUIT = surface("Scrubs", (.061,.166,.176), .12,.48,.21)
BONE = surface("Porcelain", (.59,.679,.636), .33,.36,.257)
RUBY = surface("Silk Cord", (.94,.009,.008), .14,.36,.64)
ALARM = surface("Warning", (1,.013,.006), .13,.32,3.8)
WICK = surface("Copper", (.817,.381,.111), .73,.24,.22)
GUN = surface("Black steel", (.02,.029,.046), .69,.36,.16)
ALLOY = surface("Brushed alloy", (.153,.189,.226), .78,.28,.14)
TIRE = surface("Seal", (.008,.014,.023), .19,.56,.18)
SEA = surface("Teal", (.009,.232,.236), .34,.38,.37)
CYAN = surface("Pilot", (.008,.809,1), .23,.31,2.94)
ICE = surface("Diffuser", (.034,.53,.588), .27,.24,.86)
IVORY = surface("Bead", (.995,.897,.696), .04,.27,.58)
GLASS = surface("Quartz", (.023,.309,.389), .064,.29,.22)
materials[GLASS].surface_render_method = 'BLENDED'
materials[GLASS].node_tree.nodes.get('Principled BSDF').inputs['Alpha'].default_value=.048


def cubic(points, steps=5):
    """Catmull-Rom samples through every control point."""
    q=[Vector(t) for t in points]
    seq=[q[0],*q,q[-1]]
    path=[]
    for i in range(len(seq)-3):
        a,b,c,d=seq[i:i+4]
        for k in range(steps):
            t=k/steps
            path.append((b*2+(c-a)*t+(a*2-b*5+c*4-d)*t*t+(b*3-a-c*3+d)*t*t*t)*.5)
    return [*path,q[-1]]


class Piece(Part):
    # Use Bevy's X, Y and Z coordinates in the model definitions.
    def __init__(self, name, pivot=(0,0,0)):
        super().__init__(name,(pivot[0],-pivot[2],pivot[1]))

    def verts(self, pts):
        return super().verts((x,-d,h) for x,h,d in pts)

    def pipe(self,mat,points,r,n=8,steps=4):
        q=cubic(points,steps)
        self.sweep(mat,[(*p,r) for p in q],n)

    def bead(self,mat,x,h,d,w,t=None,b=None,n=14):
        depth=b if b is not None else w
        height=t if t is not None else w
        path=[]
        for i in range(9):
            a=(i/8-.5)*pi*.986
            path.append((x,h+sin(a)*height,d,w*cos(a),depth*cos(a)))
        self.sweep(mat,path,n)

    def box(self,mat,x,h,d,w,t,b,r=.009):
        last=None
        r=min(w*.32,t*.32,b*.23,r)
        for a,cut in [(-b/2,r),(-b/2+r,0),(b/2-r,0),(b/2,r)]:
            u,v=w/2-cut,t/2-cut
            c=max(.0001,r-cut*.7)
            pts=[(u,v-c),(u-c,v),(-u+c,v),(-u,v-c),(-u,-v+c),(-u+c,-v),(u-c,-v),(u,-v+c)]
            ring=self.verts([(x+l,h+m,d+a) for l,m in pts])
            if last:
                self.connect(last,ring,mat)
            else:
                self.face(ring[::-1],mat)
            last=ring
        self.face(last,mat)

    def done(self):
        self.build(vessel)
        mesh=vessel.objects[self.name].data
        faceted={GUN,ALLOY,TIRE,SEA,CYAN,ICE,GLASS,BONE,WICK,ALARM}
        mesh.polygons.foreach_set('use_smooth',[m not in faceted for m in self.slots])


CX, EY, D = -.07, 1.96, .323
# Cross-sections use the same taper from the eyes to the chin as the porcelain echo.
FACES = [
    (-.136,.018,.061,-.003),(-.131,.042,.086,-.023),(-.118,.059,.101,-.046),
    (-.1,.079,.108,-.076),(-.082,.088,.115,-.091),(-.058,.099,.11,-.103),
    (-.033,.108,.109,-.117),(-.013,.11,.105,-.119),(.006,.11,.103,-.123),
    (.027,.113,.115,-.127),(.058,.116,.117,-.128),(.091,.112,.111,-.122),
    (.12,.096,.092,-.097),(.146,.068,.062,-.071),(.164,.034,.023,-.033),
    (.167,.006,.002,-.006)
]
rows=cubic(FACES,3)


def relief(x,h):
    def bump(dx,dy,w,v):
        return exp(-((x-dx)/w)**2-((h-dy)/v)**2)
    return (.023*bump(0,-.025,.014,.046) + .026*bump(0,-.043,.017,.013)
            + .012*bump(.018 if x>0 else -.018,-.046,.011,.008)
            + .008*bump(.056 if x>0 else -.056,-.025,.029,.019)
            - .006*bump(.047 if x>0 else -.047,.001,.033,.021)
            + .004*bump(0,-.079,.038,.027))


def depth(x,h):
    for prev,nxt in zip(rows,rows[1:]):
        if h<=nxt[0]:
            _,w,f,b=prev.lerp(nxt,(h-prev[0])/(nxt[0]-prev[0]))
            return D+(b+f)/2+(f-b)*.5*sqrt(max(.001,1-(x/w)**2))+relief(x,h)
    return D


def skin(p):
    last=None
    n=96
    for h,w,f,b in rows:
        ring=[]
        for i in range(n):
            t=tau*i/n
            x=w*sin(t)
            d=(b+f)/2+(f-b)*cos(t)/2
            if cos(t)>0:
                d+=relief(x,h)
            ring.append((CX+x,EY+h,D+d))
        row=p.verts(ring)
        if last:
            p.connect(last,row,SKIN)
        else:
            p.face(row[::-1],SKIN)
        last=row
    p.face(row,SKIN)
    for s in (-1,1):
        x=s*.015
        p.bead(MOUTH,CX+x,EY-.0492,depth(x,-.0492)+.0006,.0043,.00145,.0021,10)
        p.bead(BLUSH,CX+s*.108,EY-.02,.33,.021,.036,.017,16)
        p.bead(SKIN,CX+s*.112,EY-.026,.341,.014,.019,.012,12)
        p.bead(WICK,CX+s*.118,EY-.04,.35,.007,.007,.007)
        for _ in range(12):
            x=s*rng.uniform(.028,.08)
            h=rng.uniform(-.044,-.022)
            p.bead(BLUSH,CX+x,EY+h,depth(x,h),.00093,.00084,.00061,6)


def skin_line(p,m,points,r,s=1,off=.001):
    curve=cubic(points,4)
    p.sweep(m,[(CX+s*x,EY+h,depth(s*x,h)+off,r*min(1,(i+1)/3,(len(curve)-i)/3))
                for i,(x,h) in enumerate(curve)],6)


def face_fan(p, mat, center, outline, get_d, rings=4):
    x,h=center
    mid=p.verts([(CX+x,EY+h,get_d(x,h))])[0]
    for k in range(1,rings+1):
        pts=[]
        for u,v in outline:
            a=x+(u-x)*k/rings
            b=h+(v-h)*k/rings
            pts.append((CX+a,EY+b,get_d(a,b)))
        row=p.verts(pts)
        if k==1:
            for j in range(len(row)):
                p.face((mid,row[j-1],row[j]),mat)
        else:
            for i in range(len(row)):
                p.face((prior[i-1],row[i-1],row[i],prior[i]),mat)
        prior=row


def eyes(p,s):
    # Raise the inner brow and draw the lower lid tight.
    def socket(x,h):
        r=((abs(x)-.048)/.034)**2+((h-.003)/.019)**2
        return depth(x,h)+.003+.0125*(1-r*.76)

    upper=[(.014,-.004),(.023,.009),(.036,.016),(.052,.018),
           (.068,.014),(.078,.007),(.082,.001)]
    lower=[(.082,.001),(.075,-.006),(.059,-.013),(.04,-.013),
           (.024,-.009),(.014,-.004)]
    contour=[(s*x,h) for x,h in cubic(upper)[:-1]+cubic(lower)[:-1]]
    if s==1:
        contour.reverse()
    face_fan(p,SCLERA,(s*.047,.003),contour,socket)
    def lid(line,mat,w,off):
        path=cubic(line,4)
        p.sweep(mat,[(CX+s*x,EY+h,socket(s*x,h)+off,w*(.4+.65*sin(pi*i/len(path))))
                     for i,(x,h) in enumerate(path)],7)
    lid(upper,COAL,.0036,.001)
    lid(lower,BLUSH,.002,.0004)
    lid([(.048,-.013),(.06,-.013),(.069,-.01)],FOAM,.00071,.0016)
    c=s*.046+.0017
    v=.0035
    for r,mat,zoff in [(.0134,COAL,.0008),(.0115,IRIS,.0013),(.00795,COAL,.002)]:
        circle=[(c+r*cos(tau*k/30),v+r*sin(tau*k/30)) for k in range(30)]
        face_fan(p,mat,(c,v),circle,lambda a,b:socket(a,b)+zoff)
    for u,h,r in [(-.0046,.0055,.00285),(.004,-.003,.00107)]:
        p.bead(FOAM,CX+c+u,EY+v+h,socket(c+u,v+h)+.003,r,r,.0011,9)
    brow=cubic([(.016,.052),(.027,.055),(.048,.046),(.07,.037),(.091,.023)],4)
    p.sweep(HAIR,[(CX+s*x,EY+h,depth(x,h)+.003,.0051*min(1,(j+1)/3)*(1-.89*(j/len(brow))**2),.0032)
                  for j,(x,h) in enumerate(brow)],8,Y)
    skin_line(p,BLUSH,[(.018,.031),(.035,.032),(.057,.03),(.075,.018)],.0013,s)
    skin_line(p,COAL,[(.069,.008),(.081,.005),(.09,.009)],.0016,s,.006)



def expression():
    # AdaLids and AdaTear share AdaHead's pivot so a blink follows her gaze.
    p=Piece("AdaTear",(CX,1.869,.304))
    skin_line(p,FOAM,[(.061,-.015),(.064,-.023),(.061,-.036),(.062,-.051)],.00076,-1,.0012)
    p.bead(FOAM,CX-.062,EY-.052,depth(-.062,-.052)+.0016,.0024,.004,.0022,10)
    p.done()
    p=Piece("AdaLids",(CX,1.869,.304))
    for s in (-1,1):
        def cover(x,h):
            rad=((abs(x)-.0507)/.0498)**2+((h-.003)/.0318)**2
            return depth(x,h)+.0218*max(0.,1-rad**1.72)**1.28-.0003
        outline=[(s*.0507+.0502*cos(tau*k/64),.003+.032*sin(tau*k/64)) for k in range(64)]
        face_fan(p,SKIN,(s*.0507,.003),outline,cover,10)
        for mat,w,line in [
            (COAL,.00276,[(.013,-.004),(.033,-.009),(.054,-.01),(.077,-.002),(.093,.006)]),
            (BLUSH,.00103,[(.019,.006),(.044,.011),(.064,.012),(.081,.01)])]:
            path=cubic(line,7)
            p.sweep(mat,[(CX+s*x,EY+h,cover(x,h)+.0012,w*(.11+.94*sin(pi*i/len(path))))
                         for i,(x,h) in enumerate(path)],7)
    p.done()


def lips(p):
    upper=cubic([(-.037,-.087),(-.021,-.077),(-.009,-.073),(0,-.074),(.013,-.073),
                 (.029,-.081),(.036,-.087)])
    lower=cubic([(.036,-.087),(.024,-.089),(.012,-.093),(-.005,-.094),(-.021,-.091),(-.037,-.087)])
    def mouth_d(x,h):
        return depth(x,h)+.004
    shape=[(x,h) for x,h in upper[:-1]+lower[:-1]]
    face_fan(p,MOUTH,(0,-.083),shape[::-1],mouth_d)
    for path,r in [(upper,.0041),(lower,.0048)]:
        p.sweep(ROSE,[(CX+x,EY+h,mouth_d(x,h)+.0016,r*(.17+.87*sin(pi*i/len(path))))
                      for i,(x,h) in enumerate(path)],9,Y)
    skin_line(p,TEETH,[(-.021,-.079),(-.006,-.077),(.009,-.077),(.022,-.08)],.00194,off=.0046)
    skin_line(p,BLUSH,[(-.012,-.09),(.002,-.09),(.017,-.089)],.0016,off=.005)


def hair(p):
    # A curved shell behind the face fills the gaps between the larger locks.
    p.sweep(HAIR,[(CX,1.644,.16,.119,.054),(CX,1.789,.197,.154,.057),
                  (CX,1.917,.22,.162,.077),(CX,2.042,.275,.141,.106),
                  (CX,2.113,.307,.109,.089),(CX,2.146,.319,.047,.049)],24)
    for s in (1,-1):
        for i in range(14):
            t=i/13
            end=1.632+.092*sin(11*t+s)+.014*i/14
            q=cubic([(-.019,2.123,.387-.166*t),(.061*s,2.114,.408-.19*t),
                     (.127*s,2.048,.395-.218*t),(.148*s,1.945,.352-.183*t),
                     ((.148+.012*sin(9*t))*s,1.853,.37-.221*t),
                     ((.176+.013*sin(14*t))*s,1.746,.393-.27*t),
                     ((.167+.036*cos(13*t))*s,end,.417-.318*t)],4)
            p.sweep(LOCK if i in (2,8) else HAIR,
                    [(CX+x,h,d,.031*(1-(j/len(q))**6),.04*(1-(j/len(q))**5))
                     for j,(x,h,d) in enumerate(q)],9)
        for i in range(3):
            q=cubic([(-.025,2.127,.386),(.053*s,2.113,.422-i*.012),
                     ((.101+i*.012)*s,2.044,.403-i*.016),
                     ((.092+i*.018)*s,1.978,.407-i*.017),
                     ((.104+i*.016)*s,1.896,.382-i*.003),
                     ((.128+i*.014)*s,1.836,.41-i*.011)],4)
            p.sweep(LOCK if i==1 else HAIR,[(CX+x,h,d,.012*(1-j/len(q)),.014*(1-j/len(q)))
                                            for j,(x,h,d) in enumerate(q)],8)
    for i in range(6):
        q=cubic([(-.087,2.096,.391-i*.009),(-.031,2.129,.406-i*.006),
                 (.023,2.104,.422-i*.004),(.059,2.073,.434-i*.004),
                 (.089,2.038,.433-i*.006),(.093,1.989+.012*i,.421-i*.005)],5)
        p.sweep(LOCK if i==2 else HAIR,
                [(CX+x,h+i*.003,d,.016*(1-j/len(q)),.02*(1-j/len(q)))
                 for j,(x,h,d) in enumerate(q)],9)


def head():
    p=Piece("AdaHead",(CX,1.869,.304))
    skin(p)
    for s in (-1,1):
        eyes(p,s)
    lips(p)
    hair(p)
    p.done()


R=.688


def quartz(x):
    return sqrt(R*R-x*x)


def smooth_palm(o):
    # Fuse the individual fingers into the palm before baking its single skin surface.
    import bmesh

    def retain(mesh, skin):
        bm=bmesh.new()
        bm.from_mesh(mesh)
        reject=[f for f in bm.faces if (f.material_index==SKIN)!=skin]
        bmesh.ops.delete(bm,geom=reject,context='FACES')
        bm.to_mesh(mesh)
        bm.free()

    shape=o.copy()
    shape.data=o.data.copy()
    vessel.objects.link(shape)
    retain(shape.data,True)
    retain(o.data,False)
    bpy.context.view_layer.objects.active=shape
    shape.select_set(True)
    shape.data.remesh_voxel_size=.0024
    bpy.ops.object.voxel_remesh()
    smooth=shape.modifiers.new("Webbing",'SMOOTH')
    smooth.factor=.73
    smooth.iterations=6
    bpy.ops.object.modifier_apply(modifier=smooth.name)
    decimate=shape.modifiers.new("Game mesh",'DECIMATE')
    decimate.ratio=.225
    bpy.ops.object.modifier_apply(modifier=decimate.name)
    for face in shape.data.polygons:
        face.material_index=SKIN
        face.use_smooth=True
    o.select_set(True)
    bpy.context.view_layer.objects.active=o
    bpy.ops.object.join()
    o.select_set(False)


def bracelet(p):
    up=Vector((0,.836,.549))
    origin=Vector((.23,1.741,.57))
    for index,angle in enumerate((-.498,0,.498)):
        outward=Vector((sin(angle),-.549*cos(angle),.836*cos(angle)))
        along=Vector((cos(angle),.549*sin(angle),-.836*sin(angle)))
        center=origin+outward*.051

        def at(x,h,d):
            return center+along*x+up*h+outward*d

        p.sweep(IVORY,[(*at(0,0,d),r) for d,r in
                [(-.007,.008),(-.005,.0103),(-.002,.0114),(.003,.0114),(.0055,.0107),
                 (.0065,.0096),(.007,.0085)]],32,along)
        # Recessed dark capitals read against the rounded ceramic face.
        if index==1:
            glyph=[[(-.0036,-.00694),(-.0036,.00694)],
                   [(-.0036,.0057),(-.0007,.0057)]+[
                   (-.0007+.00512*cos(pi/2-k*pi/12),.0057*sin(pi/2-k*pi/12))
                   for k in range(1,13)]+[(-.0036,-.0057)]]
        else:
            glyph=[[(-.00471,-.0056),(-.00045,.0055),(.00045,.0055),(.00471,-.0056)],
                   [(-.00327,-.0019),(.00327,-.0019)]]
        for stroke in glyph:
            p.sweep(COAL,[(*at(x,h,.00727),.00136) for x,h in stroke],8,outward)
    for angle in (-.787,-.249,.249,.787):
        center=origin+Vector((sin(angle),-.549*cos(angle),.836*cos(angle)))*.051
        p.bead(WICK,*center,.0037,.0062,.0058,12)


def knocking_hand():
    # Flex about the elbow. The palm hugs the inner surface at zero rotation.
    p=Piece("AdaHand",(.245,1.42,.32))
    p.sweep(SUIT,[(.244,1.403,.299,.074),(.245,1.467,.353,.083),
                  (.239,1.535,.407,.087),(.228,1.636,.491,.068),
                  (.229,1.694,.534,.058)],15)
    p.sweep(VELVET,[(.229,1.661,.514,.063),(.229,1.702,.547,.066)],16)
    p.sweep(BONE,[(.229,1.666,.52,.064),(.229,1.677,.528,.064)],16)
    p.sweep(SKIN,[(.229,1.695,.537,.046),(.23,1.728,.562,.04,.036),
                  (.231,1.771,.592,.038,.035),(.23,1.803,.608,.047,.031)],18)
    for i in range(3):
        h=1.728+i*.012
        d=.562+i*.008
        p.sweep(RUBY,[(.23,h-.007,d-.0045,.048,.043),(.23,h,d,.049,.044),
                      (.23,h+.007,d+.0045,.048,.043)],24)
    bracelet(p)
    p.pipe(RUBY,[(.24,1.714,.61),(.248,1.682,.613),(.276,1.639,.593),
                  (.268,1.615,.585),(.286,1.584,.565)],.004)
    p.pipe(RUBY,[(.245,1.707,.598),(.279,1.685,.591),(.294,1.665,.571)],.003)
    p.bead(WICK,.286,1.584,.565,.005,.009,.005)
    p.bead(WICK,.294,1.665,.571,.005,.009,.005)
    # Palm and metacarpals.
    palm=[(1.769,.037,.029,.058),(1.795,.049,.03,.04),(1.826,.059,.028,.031),
          (1.869,.065,.026,.03),(1.894,.057,.021,.03),(1.902,.041,.011,.031)]
    first=None
    for h,w,thick,off in palm:
        ring=[]
        for j in range(24):
            t=j*tau/24
            x=.232+w*sin(t)
            ring.append((x,h,quartz(x)-off+thick*cos(t)))
        row=p.verts(ring)
        if first is None:
            p.face(row[::-1],SKIN)
        else:
            p.connect(first,row,SKIN)
        first=row
    p.face(first,SKIN)
    for x,h,w in [(.199,1.83,.027),(.264,1.831,.022)]:
        p.bead(SKIN,x,h,quartz(x)-.021,w,.039,.017)
    for i,(start,finish,h) in enumerate([(.183,.148,2.001),(.216,.209,2.018),
                                           (.25,.271,2.007),(.281,.324,1.977)]):
        w=.0144 if i<3 else .0125
        nodes=[]
        for k,r in [(0,1.13),(.22,.995),(.47,.951),(.655,.86),(.825,.81),(.921,.836),(.977,.65),(1,.218)]:
            x=start+(finish-start)*k
            y=1.872+(h-1.872)*k
            off=.003+.011*(1-k)**2
            nodes.append((x,y,quartz(x)-off-w*r,w*r,w*r))
        p.sweep(SKIN,nodes,13)
        for k in (.44,.685):
            x=start+(finish-start)*k
            y=1.872+(h-1.872)*k
            d=quartz(x)-.003-.011*(1-k)**2
            p.pipe(BLUSH,[(x-.005,y-.0007,d-.0004),(x,y,d+.0002),(x+.005,y+.0007,d-.003)],.00068,5,2)
    p.sweep(SKIN,[(.211,1.814,.619,.024),(.184,1.826,.633,.023),
                  (.161,1.832,.638,.017),(.143,1.843,.644,.015),
                  (.121,1.864,.652,.014),(.112,1.87,.654,.0115),(.106,1.874,.654,.005)],14)
    p.done()
    smooth_palm(vessel.objects[p.name])


def patient():
    p=Piece("AdaBody")
    # Lean her head forward, with the shoulder line well clear of the chamber.
    p.sweep(SKIN,[(CX,1.687,.168,.083),(CX,1.784,.235,.072),
                  (CX,1.859,.313,.061),(CX,1.918,.319,.073)],18)
    p.sweep(SUIT,[(-.019,1.033,-.032,.151,.118),(-.033,1.112,-.011,.193,.131),
                  (-.048,1.275,.014,.153,.113),(-.058,1.438,.069,.171,.126),
                  (-.064,1.578,.134,.204,.142),(-.062,1.687,.157,.234,.126),
                  (-.069,1.736,.171,.197,.097),(-.071,1.771,.202,.112,.078)],24)
    p.sweep(VELVET,[(CX,1.717,.181,.102), (CX,1.751,.202,.102),
                    (CX,1.784,.227,.089)],18)
    p.sweep(BONE,[(CX,1.754,.204,.105),(CX,1.765,.213,.101)],18)
    p.sweep(VELVET,[(-.029,1.07,-.021,.179,.139),(-.035,1.15,-.008,.198,.14),
                    (-.036,1.208,.002,.179,.136)],18)
    p.pipe(VELVET,[(CX,1.73,.271),(-.063,1.593,.284),(-.058,1.463,.216),
                  (-.049,1.331,.144),(-.041,1.182,.127)],.012)
    p.bead(ALLOY,CX,1.693,.284,.025,.027,.012)
    p.bead(CYAN,CX,1.693,.296,.013,.015,.004)
    for s in (1,-1):
        # Loose medical suit, knee pads, harness and connectors.
        p.sweep(VELVET,[(s*.109-.026,1.161,-.012,.106,.129),
                        (s*.113-.026,1.045,.008,.122,.137),
                        (s*.121-.026,.893,.086,.102,.117),
                        (s*.124-.026,.761,.118,.082,.095),
                        (s*.123-.026,.649,.063,.089,.089),
                        (s*.123-.026,.455,.018,.054,.063)],18)
        p.sweep(SUIT,[(s*.124-.026,.867,.11,.096,.114),
                      (s*.124-.026,.785,.12,.09,.103),
                      (s*.124-.026,.727,.097,.092,.102)],16)
        p.sweep(TIRE,[(s*.124-.026,.371,.02,.081,.096),
                      (s*.124-.026,.507,.023,.076,.081)],14)
        p.sweep(GUN,[(s*.124-.026,.393,-.023,.083,.068),
                     (s*.124-.026,.368,.065,.093,.079),
                     (s*.135-.026,.344,.193,.084,.056),
                     (s*.139-.026,.332,.245,.065,.048)],14)
        p.pipe(BONE,[(CX+s*.095,1.719,.255),(CX+s*.168,1.663,.244),
                     (-.052+s*.149,1.504,.192),(-.046+s*.116,1.341,.123),
                     (-.036+s*.145,1.163,.092)],.014)
        p.box(ALLOY,-.035+s*.074,1.153,.123,.103,.08,.041,.012)
        for j in range(3):
            p.box(CYAN if j==1 else TIRE,-.035+s*(.051+j*.02),1.152,.146,.013,.04,.011)
        for j in range(3):
            p.pipe(TIRE if j!=1 else SEA,
                    [(-.029+s*.13,1.157,.088),(-.039+s*.278,1.127-.048*j,.058),
                     (-.031+s*.345,.848-.069*j,-.025),(-.02+s*(.432+.052*j),.663,-.036),
                     (s*(.484+.039*j),.235,-.014)],.013+j*.004)
        p.pipe(GUN,[(CX+s*.142,1.95,.257), (CX+s*.208,2.079,.187),
                    (CX+s*.226,2.276,.076), (CX+s*.133,2.508,.004),
                    (CX+s*.153,2.786,-.03)],.022)
        p.pipe(ICE,[(CX+s*.152,1.946,.25), (CX+s*.233,2.077,.19),
                    (CX+s*.259,2.271,.072), (CX+s*.18,2.508,.004),
                    (CX+s*.179,2.788,-.038)],.007)
        p.pipe(TIRE,[(CX+s*.152,1.819,.239), (CX+s*.258,1.766,.127),
                     (CX+s*.326,1.538,.031),(CX+s*.458,1.434,-.019),
                     (s*.56,1.648,-.09)],.017)
    p.sweep(SUIT,[(.064,1.685,.154,.089),(.148,1.666,.18,.094),(.202,1.623,.22,.087),
                  (.235,1.516,.257,.079),(.245,1.415,.325,.073)],18)
    p.sweep(BONE,[(.226,1.557,.239,.084),(.235,1.518,.262,.082)],16)
    p.sweep(SUIT,[(-.194,1.665,.146,.086),(-.281,1.637,.16,.087),
                  (-.334,1.525,.155,.075),(-.351,1.344,.158,.063),
                  (-.312,1.302,.217,.075),(-.248,1.337,.256,.065),
                  (-.161,1.391,.288,.044)],19)
    p.sweep(BONE,[(-.324,1.56,.154,.082),(-.336,1.519,.155,.076)],16)
    p.sweep(VELVET,[(-.218,1.356,.267,.061),(-.163,1.391,.288,.056)],16)
    p.sweep(SKIN,[(-.167,1.387,.288,.042),(-.123,1.411,.293,.051,.03),
                  (-.07,1.419,.286,.049,.025)],14,Y)
    for i in range(4):
        y=1.38+i*.024
        p.sweep(SKIN,[(-.091,y,.286,.014),(-.043,y+.009,.282,.012),
                      (.006-.009*abs(i-2),y+.027,.259,.009),
                      (.024-.009*abs(i-2),y+.032,.245,.003)],9)
    p.sweep(SKIN,[(-.124,1.434,.276,.021),(-.093,1.476,.275,.018),
                  (-.053,1.494,.264,.013),(-.036,1.491,.259,.006)],11)
    p.done()


def arc(p,m,r,h,a,b,w,n=24):
    p.sweep(m,[(r*sin(a+(b-a)*i/n),h,r*cos(a+(b-a)*i/n),w) for i in range(n+1)],6,Y)


def chamber():
    p=Piece("Scanner")
    for h,s in [(0,1),(3,-1)]:
        for m,r,start,end in [
            (TIRE,.9,0,.053),(ALLOY,.896,.053,.079),(GUN,.877,.079,.22),
            (TIRE,.861,.22,.232),(CYAN,.848,.232,.243),(GUN,.832,.243,.292),
            (ALLOY,.788,.292,.31),(TIRE,.733,.31,.322)]:
            p.sweep(m,[(0,h+s*start,0,r),(0,h+s*end,0,r)],56)
        for i in range(24):
            t=tau*i/24
            arc(p,ALLOY,.876,h+s*.151,t-.102,t+.102,.042,4)
            arc(p,RUBY if i%6==0 else TIRE,.913,h+s*.152,t-.077,t+.077,.014,4)
        p.box(TIRE,0,h+s*.145,.918,.561,.16,.056,.021)
        p.box(ALLOY,0,h+s*.145,.95,.528,.134,.039,.012)
        p.box(GUN,0,h+s*.145,.971,.459,.087,.016)
        for i in range(13):
            p.box(ALARM if i<3 else ICE,-.193+.032*i,h+s*.146,.982,.018,.043,.012)
    p.box(GUN,0,1.5,-.615,1.074,2.511,.23,.058)
    p.box(SEA,0,1.5,-.492,.929,2.453,.059,.027)
    p.box(TIRE,0,1.5,-.45,.788,2.449,.061,.021)
    for i in range(17):
        p.box(ALLOY,0,.367+.141*i,-.413,.717,.118,.032)
        p.box(GUN,0,.367+.141*i,-.389,.599,.092,.03)
    for s in (-1,1):
        for i in range(3):
            x=s*(.654+.053*i)
            p.sweep(ALLOY if i!=1 else GUN,[(x,.236,-.067+i*.18,.078),(x,2.764,-.067+i*.18,.078)],12)
            p.pipe(TIRE if i!=1 else RUBY,
                    [(x,.089,.053),(s*(.943+.039*i),.39,.112-i*.14),
                     (s*(.916+.02*i),.731,.129-i*.21),(s*.841,1.19,.094-i*.15),
                     (s*(.86+.064*i),1.83,.023-i*.07),(s*(.943+.039*i),2.438,.006-.121*i),
                     (x,2.694,.042)],.032+.007*i,9)
            p.pipe(TIRE,[(s*.34,2.728,0),(s*(.392+.092*i),2.519,.052),
                         (s*(.433+.083*i),2.217,.004),(s*(.412+.07*i),1.916,-.113),
                         (s*(.491+.051*i),1.591,-.143)],.022)
        p.box(GUN,s*.685,1.51,.264,.245,2.424,.286,.047)
        p.box(TIRE,s*.673,1.514,.416,.195,2.445,.069,.018)
        p.box(SEA,s*.68,1.514,.454,.149,2.427,.022)
        p.box(CYAN,s*.579,1.514,.437,.018,2.369,.036)
        p.box(CYAN,s*.407,1.5,-.333,.021,2.41,.021)
        for i in range(6):
            z=.526+.391*i
            p.box(ALLOY,s*.697,z,.474,.164,.354,.086,.024)
            p.box(GUN,s*.689,z,.518,.13,.303,.064,.013)
            p.box(ALARM if i in (1,4) else ICE,s*.689,z+.076,.553,.057,.023,.012)
            for j in range(4):
                p.box(TIRE,s*.689,z-.024-j*.024,.552,.096,.012,.008)
        for i in range(30):
            z=.496+.068*i
            x=.507*s
            p.box(ICE,x,z,quartz(x)+.003,.049 if i%5==0 else .019,.003,.004)
    p.done()


def windows():
    p=Piece("Quartz")
    a,b=[],[]
    for i in range(97):
        t=(-.72+1.44*i/96)*pi
        a.append((R*sin(t),.253,R*cos(t)))
        b.append((R*sin(t),2.746,R*cos(t)))
    a,b=p.verts(a),p.verts(b)
    for i in range(len(a)-1):
        p.face((a[i],a[i+1],b[i+1],b[i]),GLASS)
    for s in (-1,1):
        x=s*.473
        p.box(ICE,x,1.499,quartz(x)+.003,.003,2.396,.005)
    p.done()
    p=Piece("ScanBand",(0,1.48,0))
    arc(p,CYAN,.694,1.48,-1.035,1.035,.0035,72)
    arc(p,ICE,.695,1.459,-1.035,1.035,.0013,72)
    for s in (-1,1):
        p.box(TIRE,s*.591,1.48,.498,.138,.109,.193,.022)
        p.box(ALLOY,s*.591,1.48,.603,.107,.079,.051)
        p.box(ALARM,s*.591,1.48,.634,.058,.024,.012)
        arc(p,CYAN,.701,1.47,s*.672,s*1.029,.014,9)
    p.done()
    p=Piece("Drift",(0,1.5,0))
    for i in range(68):
        x=rng.uniform(.29,.558)*rng.choice((-1,1))
        y=rng.uniform(.571,2.434)
        if y<1.35 or y>2.227:
            x=rng.uniform(-.441,.441)
        d=rng.uniform(-.18,quartz(x)-.019)
        r=rng.uniform(.0013,.0068)
        p.bead(ICE if i%4 else SEA,x,y,d,r,r*1.17,r,6)
        p.bead(FOAM,x-r*.29,y+r*.52,d+r*.713,r*.305,n=5)
    p.done()


head()
expression()
knocking_hand()
patient()
chamber()
windows()
export(vessel,"vessel")
vessel.objects["AdaLids"].hide_render=True
vessel.objects["AdaLids"].hide_set(True)
for area in bpy.context.screen.areas:
    if area.type=='VIEW_3D':
        space=area.spaces.active
        space.region_3d.view_location=(0,0,1.5)
        space.region_3d.view_distance=4.89
        space.region_3d.view_rotation=(.7071068,.7071068,0,0)
        space.shading.color_type='MATERIAL'
        space.overlay.show_overlays=False
bpy.ops.wm.save_as_mainfile(filepath=str(ART/"vessel.blend"),compress=True)


def preview(folder):
    def point_at(ob,target):
        ob.rotation_euler=(Vector((target[0],-target[2],target[1]))-ob.location).to_track_quat('-Z','Y').to_euler()

    def light(name,xyz,rgb,power,size):
        data=bpy.data.lights.new(name,'AREA')
        data.energy,data.color,data.shape,data.size=power,rgb,'DISK',size
        ob=bpy.data.objects.new(name,data)
        scene.collection.objects.link(ob)
        ob.location=xyz
        point_at(ob,(0,1.751,.31))

    scene.world=bpy.data.worlds.new("Clinic")
    scene.world.node_tree.nodes.get("Background").inputs["Color"].default_value=(.009,.031,.038,1)
    scene.render.engine='CYCLES'
    scene.cycles.samples=4
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1170
    scene.render.resolution_y=860
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG'
    light("Skin",(-1,-1.8,2.9),(1,.759,.562),64,1.5)
    light("Sky",(1,-1.6,1.7),(.28,.71,1),41,1.)
    light("Ice",(-.62,.09,2.32),(.04,.87,1),23,.8)
    light("Red",(.66,.01,1.9),(1,.12,.062),19,.72)
    cam=bpy.data.cameras.new("Shot")
    cam.lens=54
    cam.clip_start=.01
    scene.camera=bpy.data.objects.new("Shot",cam)
    scene.collection.objects.link(scene.camera)
    for name,location,target in [
        ("beads",(.27,-1.101,1.711),(.221,1.74,.576)),
        ("blink",(-.016,-1.162,1.956),(-.07,1.96,.405)),
        ("profile",(.351,-1.025,1.967),(-.07,1.96,.405)),
        ("portrait",(-.021,-1.581,1.951),(.062,1.904,.414)),
        ("wide",(.673,-7.491,1.92),(0,1.496,0))
    ]:
        vessel.objects["AdaLids"].hide_render=name not in {"blink","profile"}
        vessel.objects["AdaHand"].rotation_euler.x=-.196 if name=="beads" else 0
        cam.lens=173 if name=="beads" else 54
        scene.camera.location=location
        point_at(scene.camera,target)
        scene.render.filepath=str(Path(folder)/(name+".png"))
        bpy.ops.render.render(write_still=True)


if "--" in sys.argv:
    preview(sys.argv[sys.argv.index("--")+1])
