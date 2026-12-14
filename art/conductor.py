"""Build Ren and his independently posed joints with Blender's Python.

    blender -b --factory-startup -P art/conductor.py

All dimensions are in metres. +Y is up, +Z is forward and left is +X.
"""
import json
from math import cos, sin, exp, pi, tau, sqrt
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
from ice import Part, Y, collection, finish, materials, scene, side

materials.clear()
rig = collection("Ren")
rng = Random(714)


def paint(name, rgb, metal=.05, rough=.49, glow=.1):
    return finish("Ren / " + name, rgb, metal, rough, (rgb, glow))


SKIN = paint("Warm skin", (.624, .292, .171), .005, .52, .29)
BLUSH = paint("Cheek", (.564, .191, .119), .008, .52, .25)
SHADOW = paint("Warm shadow", (.344, .106, .070), .006, .58, .22)
LIP = paint("Lip", (.451, .116, .083), .007, .45, .22)
LIGHT = paint("Lip light", (.652, .264, .192), .009, .42, .32)
MOUTH = paint("Mouth", (.056, .005, .008), 0, .67, .17)
TEETH = paint("Ivory", (.65, .583, .439), .01, .42, .22)
HAIR = paint("Espresso", (.019, .009, .016), .07, .53, .15)
MID = paint("Chestnut", (.041, .015, .017), .06, .49, .18)
LOCK = paint("Mahogany sheen", (.118, .046, .028), .19, .44, .21)
LASH = paint("Lash", (.006, .003, .006), .04, .42, .09)
SCLERA = paint("Sclera", (.726, .692, .579), .02, .28, .37)
IRIS = paint("Jade", (.022, .192, .183), .04, .29, .45)
GLINT = paint("Sea green", (.089, .406, .325), .03, .31, .6)
CATCH = paint("Catchlight", (.813, .956, .98), .1, .15, 1.5)
CARBON = paint("Rubber", (.011, .017, .031), .12, .55, .103)
WOOL = paint("Felt", (.031, .058, .091), .07, .69, .14)
NAVY = paint("Oilskin", (.023, .052, .089), .13, .45, .16)
SLATE = paint("Facings", (.054, .096, .142), .12, .49, .21)
EDGE = paint("Piping", (.147, .216, .264), .21, .42, .18)
STEEL = paint("Blackened steel", (.139, .173, .194), .63, .28, .14)
INK = paint("Thread", (.006, .013, .022), .09, .49, .14)
TEAL = paint("Aqua", (.014, .237, .231), .14, .39, .27)
BEAM = paint("Glass fibre", (.027, .762, .819), .2, .28, 1.65)
CORD = paint("Red cotton", (.945, .009, .012), .08, .53, .5)
KNOT = paint("Vermilion", (.50, .007, .006), .03, .45, .34)
BRASS = paint("Brass", (.792, .416, .153), .63, .27, .22)


def spline(nodes, steps=4):
    points = [tuple(x) for x in nodes]
    q = [points[0], *points, points[-1]]
    out = []
    for i in range(len(q) - 3):
        for j in range(steps):
            t = j / steps
            out.append(tuple(b + .5*t*((c-a)+t*(2*a-5*b+4*c-d+t*(3*(b-c)+d-a)))
                             for a,b,c,d in zip(*q[i:i+4])))
    return [*out, points[-1]]


class Joint(Part):
    def __init__(self, tag, pivot=(0, 0, 0)):
        x, h, z = pivot
        super().__init__("Ren"+tag, (x, -z, h))
        self.hard = set()

    def verts(self, points):
        return super().verts((x,-d,h) for x,h,d in points)

    def done(self):
        self.build(rig)
        obj = rig.objects[self.name]
        for f in obj.data.polygons:
            f.use_smooth = f.index not in self.hard and len(f.vertices) < 6
        return obj

    def line(self, mat, points, w, steps=3, n=6, taper=.2):
        path = spline(points, steps)
        self.sweep(mat, [(*p,w*(taper+(1-taper)*sin(pi*i/(len(path)-1))**.42))
                        for i,p in enumerate(path)], n)

    def bead(self, mat, x, h, z, a, b, c, n=12):
        rows = []
        for i in range(9):
            t = (i/8-.5)*.989*pi
            rows.append((x,h+b*sin(t),z,a*cos(t),c*cos(t)))
        self.sweep(mat, rows, n)

    def loft(self, mat, rows, n=22, crease=0.):
        prev=None
        for k,(h,x,z,w,d) in enumerate(rows):
            ring=[]
            for j in range(n):
                t=tau*j/n
                fold=1.+crease*(.6*sin(5*t+k*.87)+.4*cos(9*t+k*.72))
                ring.append((x+w*sin(t)*fold,h,z+d*cos(t)*fold))
            row=self.verts(ring)
            if prev is None:
                self.face(row[::-1],mat)
            else:
                self.connect(prev,row,mat)
            prev=row
        self.face(prev,mat)

    def box(self, mat, x,h,z,w,b,d,r=.003):
        first=len(self.faces)
        r=min(r,w*.25,b*.25,d*.25)
        prev=None
        for dd,cut in [(-d/2,r),(-d/2+r,0),(d/2-r,0),(d/2,r)]:
            u,v=w/2-cut,b/2-cut
            c=max(.00001,r-cut*.7)
            pts=[(u,v-c),(u-c,v),(-u+c,v),(-u,v-c),(-u,-v+c),(-u+c,-v),(u-c,-v),(u,-v+c)]
            row=self.verts((x+dx,h+dh,z+dd) for dx,dh in pts)
            if prev is None:
                self.face(row[::-1],mat)
            else:
                self.connect(prev,row,mat)
            prev=row
        self.face(prev,mat)
        self.hard.update(range(first,len(self.faces)))

    def patch(self, mat, outline, center, depth, steps=4):
        if sum(outline[i-1][0]*y-outline[i-1][1]*x for i,(x,y) in enumerate(outline))<0:
            outline=outline[::-1]
        x,y=center
        mid=self.verts([(x,y,depth(x,y))])[0]
        for i in range(1,steps+1):
            ring=[]
            for a,b in outline:
                u=x+(a-x)*i/steps
                v=y+(b-y)*i/steps
                ring.append((u,v,depth(u,v)))
            row=self.verts(ring)
            if i==1:
                for j in range(len(row)):
                    self.face((mid,row[j-1],row[j]),mat)
            else:
                for j in range(len(row)):
                    self.face((prev[j-1],row[j-1],row[j],prev[j]),mat)
            prev=row

    def disc(self, mat, x,h,w,b,depth, n=24):
        self.patch(mat, [(x+w*cos(i*tau/n),h+b*sin(i*tau/n)) for i in range(n)], (x,h),depth)


# Facial contours follow Ada's broad eye plane, but give Ren a longer,
# angular chin, a low brow shelf, and a slightly broken bridge.
EYE=1.672
ROWS=spline([
    (-.118,.007,.071,.052),(-.115,.027,.088,.036),(-.105,.047,.096,.006),
    (-.092,.065,.097,-.031),(-.071,.078,.098,-.067),(-.051,.085,.096,-.089),
    (-.029,.09,.099,-.104),(-.009,.092,.097,-.109),(.007,.093,.096,-.112),
    (.026,.094,.101,-.114),(.051,.095,.101,-.107),(.076,.09,.093,-.099),
    (.104,.076,.072,-.083),(.122,.052,.048,-.057),(.13,.028,.026,-.033),
    (.133,.003,.001,-.008)],5)


def relief(x,h):
    def g(u,v,w,b):
        return exp(-((x-u)/w)**2-((h-v)/b)**2)
    a=abs(x)
    def pair(u,v,w,b):
        return exp(-((a-u)/w)**2-((h-v)/b)**2)
    return (.024*g(-.001,-.018,.013,.041)
            + .018*g(.001,-.038,.016,.014)
            + .011*pair(.014,-.043,.009,.007)
            + .008*pair(.047,-.024,.028,.015)
            - .007*pair(.041,.001,.025,.016)
            + .005*pair(.03,.023,.024,.016)
            + .006*g(0,-.065,.031,.017)
            + .002*pair(.006,-.055,.003,.01)
            + .002*g(0,-.098,.032,.011)
            - .002*g(0,-.083,.027,.006))


def skin(x,y):
    h=y-EYE
    for prev,nxt in zip(ROWS,ROWS[1:]):
        if h<=nxt[0]:
            u=(h-prev[0])/(nxt[0]-prev[0])
            _,w,f,b=(a+(z-a)*u for a,z in zip(prev,nxt))
            return .015+(f+b)/2+(f-b)/2*sqrt(max(.0001,1-(x/w)**2))+relief(x,h)
    return .015


def trace(p, m, xy, width, offset=.00072, steps=5, n=6):
    pts=spline(xy,steps)
    p.line(m,[(x,y,skin(x,y)+offset) for x,y in pts],width,1,n)


def face():
    p=Joint("Head",(0,1.550,.010))
    prev=None
    for h,w,f,b in ROWS:
        ring=[]
        for i in range(128):
            a=tau*i/128
            x=w*sin(a)
            z=.015+(f+b)/2+(f-b)/2*cos(a)
            if cos(a)>0: z+=relief(x,h)
            ring.append((x,EYE+h,z))
        row=p.verts(ring)
        if prev is None: p.face(row[::-1],SKIN)
        else: p.connect(prev,row,SKIN)
        prev=row
    p.face(prev,SKIN)
    for s in [-1,1]:
        # Ears, nostrils, a smattering of freckles, and fine shadow under the jaw.
        p.bead(BLUSH,.091*s,1.648,.018,.016,.032,.012,18)
        p.bead(SHADOW,.096*s,1.651,.026,.008,.019,.005,14)
        p.line(SKIN,[(s*x,h,z) for x,h,z in [(.087,1.666,.023),(.094,1.677,.021),
              (.104,1.67,.016),(.102,1.644,.027),(.096,1.628,.026),(.09,1.633,.025)]],.0043,4,8)
        p.line(SKIN,[(s*.091,1.656,.029),(s*.096,1.654,.032),(s*.094,1.638,.031)],.0036,4)
        trace(p,MOUTH,[(s*.007,1.6258),(s*.011,1.6265),(s*.0152,1.6264),(s*.017,1.6286)],.00148,.00088)
        trace(p,BLUSH,[(s*.018,1.625),(s*.02,1.628),(s*.021,1.632)],.00077)
        for _ in range(15):
            x=s*rng.uniform(.027,.071)
            y=rng.uniform(1.633,1.653)
            radius=rng.uniform(.00042,.00114)
            p.bead(BLUSH,x,y,skin(x,y)+.00019,radius,radius*.86,.00042,6)
        for _ in range(41):
            x=s*rng.uniform(.003,.067)
            y=rng.uniform(1.566,1.597)
            if y<1.558+x*x*7.1 or (abs(x)<.031 and y>1.592): continue
            trace(p,SHADOW,[(x,y),(x+s*.0003,y-.0015)],.00034,.00044,1,4)
        trace(p,BLUSH,[(s*.016,1.653),(s*.033,1.653),(s*.053,1.655),(s*.066,1.662)],.00091)
        trace(p,BLUSH,[(s*.019,1.683),(s*.028,1.69),(s*.048,1.691),(s*.066,1.68)],.00091)
    # His asymmetrical ear loop and ear stud distinguish the two sides of his face.
    p.bead(STEEL,-.096,1.625,.027,.004,.004,.0025)
    p.bead(BEAM,-.096,1.625,.029,.0021,.0021,.0015)
    p.line(BRASS,[(-.1+.008*cos(i*tau/18),1.619+.009*sin(i*tau/18),.023) for i in range(19)],.0016,1,7,1.)
    p.done()
    for s in [-1,1]:
        eyes(s)
    lips()


def eyes(s):
    cx=s*.041
    pivot=(cx,EYE,.089)
    p=Joint('Eye'+side(s),pivot)
    def cornea(x,y):
        q=((x-cx)/.030)**2+((y-EYE)/.019)**2
        return skin(x,y)+.00184+.012*max(0.,1.-q*.87)
    high=spline([(.016,-.003),(.023,.0042),(.033,.0109),(.046,.0118),
                 (.057,.009),(.066,.003),(.068,.001)],5)
    low=spline([(.068,.001),(.062,-.004),(.049,-.009),(.036,-.0097),(.024,-.0076),(.016,-.003)],5)
    shape=[(s*x,EYE+h) for x,h in high[:-1]+low[:-1]]
    p.patch(SCLERA,shape,(cx,EYE),cornea,6)
    ix=cx-.0016*s
    iy=EYE+.0005
    for r,m,offset in [(.0108,LASH,.00054),(.0096,IRIS,.00095),(.0074,GLINT,.0015),(.0066,LASH,.00188)]:
        p.disc(m,ix,iy,r,r*.99,lambda x,y:cornea(x,y)+offset,32)
    for i in range(12):
        a=i*pi/13+pi
        p.line(GLINT,[(ix+d*cos(a),iy+d*sin(a),cornea(ix+d*cos(a),iy+d*sin(a))+.00145)
                      for d in [.0069,.009]],.0004,1,4)
    for dx,dy,r in [(-.0036,.0042,.00244),(.0033,-.0034,.0011),(.0066,.0018,.00061)]:
        x,y=ix+dx,iy+dy
        p.bead(CATCH,x,y,cornea(x,y)+.0025,r,r,.00087,9)
    p.line(BLUSH,[(s*x,EYE+h,cornea(s*x,EYE+h)+.00089) for x,h in low],.00157,1,6)
    p.done()
    p=Joint('Lid'+side(s),pivot)
    p.line(LASH,[(s*x,EYE+h,cornea(s*x,EYE+h)+.00173) for x,h in high],.0025,1,8)
    p.line(SHADOW,[(s*x,EYE+h+.0021,cornea(s*x,EYE+h)+.00102) for x,h in high],.00148,1,6)
    p.done()
    p=Joint('Brow'+side(s),(s*.043,1.700,.101))
    path=spline([(.014,1.702),(.022,1.705),(.04,1.702),(.061,1.696),(.078,1.688)],5)
    q=[(s*x,y+.0018*s) for x,y in path]
    for j,(m,w) in enumerate([(HAIR,.00415),(MID,.0025)]):
        p.sweep(m,[(x,y+j*.0017,skin(x,y)+.00171+j*.00136,w*(.73+.42*sin(i*pi/len(q)))*(1.-.83*(i/len(q))**2),.0021)
                   for i,(x,y) in enumerate(q)],8,Y)
    for n in range(15):
        x=.017+.00348*n
        y=1.703+sin(n/11*pi)*.0013-.009*(n/15)**2+.0018*s
        trace(p,HAIR,[(s*x,y-.0022),(s*(x+.005),y+.0029)],.00059,.00362,2,6)
    p.done()


def lips():
    p=Joint("Mouth",(0,1.608,.110))
    high=spline([(-.031,-.004),(-.021,.0007),(-.008,.0034),(0,.0031),(.008,.0036),(.021,.0001),(.031,-.005)])
    low=spline([(.031,-.005),(.02,-.0038),(.009,-.0066),(-.004,-.0069),(-.018,-.0048),(-.031,-.004)])
    def depth(x,y):
        return skin(x,y)+.00285
    shape=[(x,y+1.608) for x,y in high[:-1]+low[:-1]]
    p.patch(MOUTH,shape,(0,1.606),depth)
    for path,mat,r in [(high,LIP,.00249),(low,LIGHT,.00315)]:
        p.line(mat,[(x,y+1.608,depth(x,y+1.608)+.00089) for x,y in path],r,1,8)
    trace(p,TEETH,[(-.019,1.608),(-.009,1.6092),(.009,1.6091),(.018,1.608)],.00131,.00331)
    trace(p,BLUSH,[(-.016,1.6003),(0,1.5995),(.015,1.6003)],.00079,.00536)
    p.done()


def hair():
    p=Joint("Hair",(0,1.735,.010))
    p.loft(HAIR,[(1.58,0,-.052,.053,.035),(1.604,0,-.055,.076,.048),
        (1.646,0,-.042,.092,.073),(1.687,0,-.031,.103,.096),
        (1.733,0,-.009,.106,.115),(1.77,0,.004,.096,.105),
        (1.80,-.01,.008,.067,.074),(1.808,-.018,.014,.027,.037)],36,.027)

    def tuft(mat,nodes,width,depth,accent=False):
        path=spline(nodes,4)
        def width_at(i):
            f=i/(len(path)-1)
            return (.56+.62*sin(pi*f))*(1.-.98*f**3)
        p.sweep(mat,[(*q,width*width_at(i),depth*width_at(i)) for i,q in enumerate(path)],9,Y)
        if accent:
            p.line(LOCK,[(x,y+width*width_at(i)*.77,z+depth*width_at(i)*.57)
                        for i,(x,y,z) in enumerate(path)],.00069,1,5,.12)
    for s in [1,-1]:
        for j in range(14):
            u=j/13
            h=1.599+.059*u+.008*cos(j*2.)
            v=-.11+.174*u
            tuft(MID if j%5==1 else HAIR,[(-.014,1.793,v*.51),(.061*s,1.757+.008*u,v*.76),
                ((.078+.021*u)*s,1.719+.013*u,v*.88),((.086+.021*u-.007*sin(j))*s,1.67+.015*u,v*.93-.009),
                ((.058+.034*u+.008*cos(j*2.))*s,h+.011*cos(12*u),v*.89-.009)],.014,.018,j%4==1)
        for j in range(3):
            tuft(MID if j==1 else HAIR,[(.06*s,1.749,.076),(.085*s,1.711,.072+j*.004),
                (.087*s,1.68,.068),(.084*s,1.646+j*.009,.068+j*.003)],.009,.009,j==1)
    # Off-centre part with a low side-swept fringe.
    for j in range(13):
        u=j/12
        q=[(.047-u*.025,1.776+.013*u,.046-u*.069),(.008-u*.038,1.792+.004*sin(j),.102-u*.042),
            (-.04-.033*u,1.776-.016*u,.121-.044*u),
            (-.072-.030*u,1.742-.0035*j,.113-u*.055),
            (-.086-.031*u,1.69+.07*u,.093-.051*u)]
        tuft(HAIR if j%3 else MID,q,.016,.014,j%3==1)
    for j in range(10):
        u=j/9
        q=[(.039,1.779,.064-.028*u),(.072,1.77,.096-u*.041),
           (.086+.018*u,1.73-.012*u,.097-.043*u),(.087+.011*u,1.683+.031*u,.072-.035*u)]
        tuft(MID if j%3==1 else HAIR,q,.013,.011,j%4==0)
    for j in range(11):
        u=j/10
        q=[(.033+.018*u,1.764,.087),(.042-.039*u,1.756+.009*cos(j),.11),
           (.031-.081*u,1.739+.008*sin(j*3),.121),
           (.027-.103*u,1.719+.009*cos(j),.126-.008*u),
           (.019-.106*u,1.695+(.022*u)+.009*sin(3*j),.124-.019*u)]
        tuft(HAIR if j%3 else MID,q,.012,.010,j%4==0)
    for j in range(14):
        u=j/13
        q=[(.066,1.77,.062-.107*u),(.016,1.807+.004*cos(3*j),.071-.14*u),
           (-.028,1.809+.002*sin(j),.081-.13*u),(-.093,1.784-.008*u,.073-.147*u)]
        tuft(HAIR if j%3 else MID,q,.010,.009,j%3==0)
    # Several thinner arcs help the light break across the part in close-ups.
    for j in range(26):
        u=j/25
        dx=rng.uniform(-.004,.004)
        a=.043-.048*u
        path=[(.037,1.77,.083),(a+dx,1.763,.116),(.025-.069*u,1.744,.128-.004*u),
              (.026-.091*u,1.731+.006*sin(13*u),.133-.007*u),
              (.014-.096*u,1.71+.006*cos(18*u),.126-.019*u)]
        p.line(LOCK if j%6==1 else HAIR,path,rng.uniform(.00043,.00112),3,5)
    p.done()


def jacket():
    p=Joint('Body',(0,1.,0))
    p.loft(SKIN,[(1.424,0,.006,.081,.056),(1.483,0,.008,.068,.065),
                  (1.543,0,.013,.056,.051),(1.604,0,.015,.059,.06)],24)
    # Boxy outer shell with compression creases and dropped shoulders.
    p.loft(NAVY,[(.874,0,.001,.185,.132),(.914,0,.004,.198,.134),(.988,0,.001,.203,.14),
                 (1.018,0,.005,.201,.133),(1.055,0,.003,.194,.134),
                 (1.08,0,.006,.198,.139),(1.176,0,0,.189,.136),
                 (1.265,0,.001,.207,.134),(1.36,0,.002,.231,.145),
                 (1.422,0,.003,.248,.124),(1.463,0,.002,.232,.104),
                 (1.487,0,.002,.191,.084),(1.509,0,.004,.102,.077)],36,.032)
    p.loft(CARBON,[(.87,0,0,.189,.133),(.887,0,.003,.197,.139),(.919,0,.006,.202,.139)],36)
    p.loft(SLATE,[(.912,0,.006,.203,.141),(.918,0,.007,.204,.141)],28)
    p.loft(WOOL,[(1.422,0,.016,.119,.102),(1.502,0,.024,.08,.086),(1.526,0,.023,.071,.076)],24)
    p.loft(CARBON,[(1.502,0,.021,.079,.091),(1.532,0,.023,.07,.08)],24)
    p.loft(TEAL,[(1.524,0,.024,.072,.082),(1.528,0,.024,.072,.082)],24)
    p.line(INK,[(0,.877,.136),(0,.988,.147),(0,1.05,.143),(0,1.25,.14),
                (0,1.362,.151),(0,1.435,.126),(0,1.49,.114)],.011,3,8,1.)
    for n in range(63):
        u=n/62
        y=.895+.53*u
        z=.147+.004*cos(u*6.)+.008*exp(-((y-1.33)/.08)**2)-.012*exp(-((y-1.425)/.03)**2)
        p.box(STEEL,0,y,z,.009,.003,.007,.001)
    p.box(STEEL,0,1.373,.154,.021,.031,.008,.002)
    p.box(TEAL,0,1.35,.163,.012,.041,.008,.002)
    for s in (-1,1):
        def thread(mat,points,w):
            p.line(mat,[(s*x,y,z) for x,y,z in points],w)
        fold=[(.018,1.386,.149),(.062,1.452,.122),(.102,1.509,.09),(.109,1.521,.02),
              (.097,1.52,-.056),(.031,1.521,-.105)]
        thread(SLATE,fold,.035)
        thread(TEAL,[(x,y+.016,z+.026) for x,y,z in fold],.009)
        thread(EDGE,[(x,y+.005,z+.031) for x,y,z in fold],.002)
        thread(CARBON,[(.087,1.479,.093),(.136,1.452,.109),(.158,1.38,.116),
                  (.165,1.324,.107),(.177,1.249,.086),(.153,1.171,.093)],.017)
        thread(SLATE,[(.087,1.49,.108),(.13,1.452,.124),(.155,1.38,.131),
                      (.163,1.324,.122),(.175,1.249,.101)],.006)
        thread(TEAL,[(.031,1.30,.143),(.088,1.289,.136),(.15,1.303,.109)],.0037)
        thread(INK,[(.047,1.228,.14),(.082,1.21,.134),(.149,1.214,.098)],.0058)
        thread(EDGE,[(.055,.995,.148),(.122,1.062,.115),(.151,1.119,.098)],.0061)
        thread(CARBON,[(.05,.995,.15),(.116,1.061,.118),(.145,1.117,.105)],.003)
        p.box(STEEL,s*.136,1.104,.112,.012,.032,.012)
        for j in range(3):
            thread(WOOL,[(.153,1.042+j*.027,.087),(.122,1.035+j*.029,.117),(.066,1.037+j*.032,.14)],.0034)
        thread(SLATE,[(.14,1.487,-.064),(.19,1.426,-.088),(.156,1.346,-.11),(.13,1.23,-.119)],.008)
    p.box(CARBON,.095,1.345,.137,.093,.054,.038,.005)
    p.box(TEAL,.095,1.346,.158,.079,.039,.007,.003)
    for j in range(4):
        p.box(BEAM if j==0 else EDGE,.067+j*.015,1.347,.165,.005,.021-.002*j,.004,.001)
    p.box(BRASS,-.103,1.359,.134,.047,.011,.026)
    p.line(CARBON,[(.063,1.527,-.11),(0,1.543,-.112),(-.063,1.527,-.11)],.034)
    p.done()


def bracelet(p):
    # Wind separate cotton strands around the left wrist, just above the hand.
    x,h,z=.249,.924,.091
    for j in range(3):
        q=[]
        for n in range(125):
            a=n*tau/124
            twist=10*a+tau*j/3
            r=.0473+.0021*cos(twist)
            q.append((x+r*cos(a),h+.0024*sin(twist)+.0012*sin(a),z+r*sin(a),.00233))
        p.sweep(CORD if j<2 else KNOT,q,6)
    for idx in range(2):
        p.bead(CORD,x+.008*idx,h+.005*idx,z+.048,.006,.006,.006)
        p.line(CORD,[(x+.006*idx,h,z+.046),(x+.013*idx,h-.015,z+.05),
               (x-.011+.031*idx,h-.038-idx*.008,z+.055)],.0025,4,6,1.)
        p.bead(BRASS,x-.011+.031*idx,h-.038-idx*.008,z+.055,.0036,.005,.0036)
    p.bead(TEETH,x-.017,h,z+.045,.01,.009,.006)
    p.line(KNOT,[(x-.021,h-.005,z+.05),(x-.017,h+.006,z+.051),(x-.013,h-.005,z+.05)],.0011,1,5,1.)
    p.line(KNOT,[(x-.019,h,z+.051),(x-.015,h,z+.051)],.001,1,5,1.)


def arms(s):
    suf=side(s)
    p=Joint("Arm"+suf,(s*.202,1.459,0))
    p.loft(NAVY,[(1.111,.259*s,.021,.043,.056),(1.143,.261*s,.02,.061,.067),
                  (1.157,.263*s,.018,.066,.073),(1.182,.265*s,.015,.059,.071),
                  (1.213,.258*s,.007,.07,.078),(1.274,.251*s,-.004,.064,.075),
                  (1.389,.237*s,-.012,.072,.077),(1.45,.214*s,-.009,.075,.081),
                  (1.484,.203*s,-.004,.049,.048),(1.50,.196*s,0,.025,.028)],20,.03)
    p.loft(SLATE,[(1.34,.246*s,-.007,.079,.085),(1.35,.246*s,-.007,.083,.091),(1.422,.229*s,-.01,.087,.098),
                  (1.461,.21*s,-.007,.082,.089),(1.49,.20*s,-.005,.067,.075),(1.502,.192*s,0,.044,.048),(1.507,.193*s,0,.022,.025),(1.509,.193*s,0,.007,.009)],26)
    for y in [1.311,1.327]:
        p.loft(TEAL if y>1.312 else INK,[(y-.005,.245*s,-.008,.079,.086),(y+.005,.243*s,-.008,.079,.086)],20)
    p.line(EDGE,[(.29*s,1.40,.039),(.30*s,1.352,.036),(.29*s,1.275,.057),(.303*s,1.237,.062)],.003)
    p.box(CARBON,.252*s,1.386,.086,.055,.053,.016)
    p.box(TEAL,.252*s,1.386,.095,.04,.036,.006)
    for j in range(2):
        y=1.375+.012*j
        p.line(TEETH,[(.239*s,y,.099),(.252*s,y+.008,.099),(.265*s,y,.099)],.002,1,5,1.)
    p.done()
    p=Joint("Forearm"+suf,(.261*s,1.153,.020))
    p.loft(WOOL,[(.91,.246*s,.097,.029,.035),(.942,.25*s,.086,.038,.039),
                 (1.008,.254*s,.069,.061,.064),(1.07,.256*s,.046,.066,.077),
                 (1.101,.259*s,.04,.074,.079),(1.126,.26*s,.033,.069,.072),
                 (1.161,.262*s,.018,.059,.063),(1.184,.261*s,.011,.049,.054)],20,.035)
    p.loft(CARBON,[(.892,.246*s,.101,.039,.041),(.942,.25*s,.086,.044,.046),(.958,.251*s,.082,.047,.05)],20)
    p.loft(TEAL,[(.949,.25*s,.085,.051,.055),(.956,.25*s,.083,.051,.055)],20)
    p.line(SLATE,[(.292*s,.967,.092),(.313*s,1.015,.09),(.324*s,1.089,.063),(.325*s,1.146,.026)],.009)
    for i in range(3):
        y=1.062+i*.018
        p.line(NAVY,[(.316*s,y,.059),(.286*s,y+.007,.114),(.218*s,y,.106)],.005)
    if s==1: bracelet(p)
    p.done()
    p=Joint("Hand"+suf,(.246*s,.895,.101))
    p.loft(SKIN,[(.798,.246*s,.111,.018,.032),(.808,.251*s,.11,.022,.042),
        (.838,.252*s,.11,.026,.044),(.869,.249*s,.107,.024,.033),
        (.899,.246*s,.101,.027,.033),(.92,.248*s,.096,.029,.033)],18)
    for k in range(4):
        z=.140-.02*k
        curl=.019+.002*k
        tip=.722+.008*abs(1-k)+.012*(k==3)
        p.sweep(SKIN,spline([(.247*s,.82,z,.0118),(.251*s,.793,z,.011),
               (.246*s,.772,z-.001,.010),((.244-curl)*s,tip+.009,z+.001,.0086),
               ((.24-curl)*s,tip,z+.005,.005)],3),9)
        p.bead(BLUSH,.257*s,.798,z,.005,.01,.008)
    p.sweep(SKIN,spline([(.247*s,.861,.129,.019),(.234*s,.842,.149,.018),
               (.224*s,.816,.157,.015),(.215*s,.801,.151,.011),(.213*s,.797,.149,.006)],3),11)
    p.done()


def legs():
    p=Joint("Legs")
    p.loft(WOOL,[(.775,0,-.021,.112,.071),(.82,0,-.022,.164,.116),(.964,0,-.014,.164,.102)],24)
    for s in [-1,1]:
        x=.143*s
        d=.041*s
        rows=[(.127,x,d,.062,.068),(.171,x,d,.068,.072),(.205,x,d,.066,.069),
              (.234,x,d-.008,.07,.079),(.251,x,d,.067,.076),(.299,x,d,.073,.086),
              (.399,.129*s,d+.017,.072,.082),(.45,.128*s,.031+d,.068,.083),(.492,.126*s,d+.038,.074,.081),
              (.54,.124*s,d+.03,.076,.087),(.574,.117*s,.032+d,.078,.095),(.703,.106*s,.024+d*.53,.093,.104),
              (.783,.097*s,.006,.099,.115),(.88,.096*s,-.01,.099,.114),(.915,.093*s,-.011,.091,.11)]
        p.loft(WOOL,rows,20,.056)
        p.line(SLATE,[(u+s*(w-.001),y,z) for y,u,z,w,b in rows],.004)
        p.box(CARBON,.133*s,.48,d+.109,.117,.143,.028,.011)
        p.box(SLATE,.133*s,.48,d+.121,.089,.125,.023,.01)
        for j in range(3):p.box(INK,.133*s,.46+j*.013,d+.133,.073,.004,.004,.001)
        p.box(NAVY,.146*s,.687,d*.53+.109,.095,.111,.024,.009)
        p.box(EDGE,.146*s,.707,d*.53+.122,.08,.008,.004)
        p.loft(CARBON,[(0.,x,d+.042,.074,.155),(.025,x,d+.043,.075,.157),
                  (.056,x,d+.042,.071,.152),(.085,x,d+.015,.065,.122),(.126,x,d,.067,.092),
                  (.21,x,d,.067,.079)],18)
        p.loft(STEEL,[(.019,x,d+.044,.075,.158),(.035,x,d+.044,.075,.158)],18)
        for j in range(5):
            y=.067+j*.018
            z=d+.133-.013*j
            p.line(SLATE,[(x-.044,y,z-.022),(x,y+.009,z+.006),(x+.044,y,z-.022)],.004)
        p.box(TEAL,x,.158,d+.087,.047,.021,.004)
    p.done()


def render(out):
    def aim(ob,p):
        ob.rotation_euler=(Vector((p[0],-p[2],p[1]))-ob.location).to_track_quat('-Z','Y').to_euler()
    def light(x,y,z,color,power,size):
        d=bpy.data.lights.new("Key",'AREA')
        d.energy, d.color, d.shape, d.size=power,color,'DISK',size
        ob=bpy.data.objects.new("Key",d)
        scene.collection.objects.link(ob)
        ob.location=(x,-z,y)
        aim(ob,(0,1.47,0))
    scene.world=bpy.data.worlds.new("Studio")
    scene.world.node_tree.nodes['Background'].inputs['Color'].default_value=(.013,.023,.042,1.)
    scene.render.engine='CYCLES'
    scene.cycles.samples=4
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1080
    scene.render.resolution_y=936
    scene.render.resolution_percentage=100
    light(-.61,2.42,1.1,(1,.784,.65),36,.98)
    light(1.3,1.51,.95,(.34,.59,1),19,1.)
    light(-.45,1.95,-.7,(.17,.84,1),49,.83)
    light(.81,1.36,-.64,(1,.18,.09),38,.8)
    light(.36,.3,.98,(.49,.54,.93),17,1.)
    camera=bpy.data.cameras.new("Lens")
    camera.lens=60
    camera.clip_start=.009
    scene.camera=bpy.data.objects.new("Lens",camera)
    scene.collection.objects.link(scene.camera)
    out.mkdir(exist_ok=True)
    for name,x,h,z,target in [('face',-.106,1.67,.83,1.62),('profile',.634,1.669,.568,1.621),
                               ('body',.975,1.48,3.84,.911),('cord',.312,.944,.385,.916)]:
        scene.camera.location=(x,-z,h)
        aim(scene.camera,(.249,target,.098) if name=='cord' else (0,target,.026))
        scene.render.filepath=str(out/(name+'.png'))
        bpy.ops.render.render(write_still=True)


def build():
    face()
    hair()
    jacket()
    arms(1)
    arms(-1)
    legs()
    bpy.ops.object.select_all(action="DESELECT")
    for obj in rig.objects:
        obj.select_set(True)
    path=ART.parent/"assets"/"ren.glb"
    bpy.ops.export_scene.gltf(filepath=str(path),use_selection=True,export_format="GLB",
        export_yup=True,export_lights=False,export_cameras=False,export_animations=False,
        export_texcoords=False, export_vertex_color='NONE')
    raw=path.read_bytes()
    data=json.loads(raw[20:20+int.from_bytes(raw[12:16],"little")])
    assert len(data["nodes"])==len(rig.objects)
    for n in data['nodes']:
        assert not any(key in n for key in ('rotation','scale','children'))
    height=max((obj.location+v.co).z for obj in rig.objects for v in obj.data.vertices)
    print("Ren",len(data['nodes']),"joints, height",round(height,4),flush=True)
    for screen in bpy.data.screens:
        for area in screen.areas:
            for space in area.spaces:
                if space.type=='FILE_BROWSER' and space.params:
                    space.params.directory=b'//'+b' '*128
                    space.params.directory=b'//'
                if space.type=='VIEW_3D':
                    space.region_3d.view_rotation=(.7071068,.7071068,0,0)
                    space.region_3d.view_location=(0,0,1.20)
                    space.region_3d.view_distance=2.78
                    space.overlay.show_overlays=False
                    space.shading.color_type='MATERIAL'
    scene.render.filepath='//renders/'
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/'conductor.blend'),compress=True)
    if '--' in sys.argv:
        render(Path(sys.argv[sys.argv.index('--')+1]).resolve())


if __name__=='__main__':
    build()
