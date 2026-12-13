"""Build the Widow. Run blender -b -P art/widow.py -- /tmp/widow.png for a preview."""

import sys
from math import sin, cos, pi, tau
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from ice import (ART, BLACK, BONE, STEEL, Part as IcePart, X, Y, Z, collection,
                 export, finish, materials, scene, side)


# Small amounts of self-light keep the enamel and enamel fractures legible in shadow.
for index, power in [(BLACK, .075), (STEEL, .10), (BONE, .23)]:
    mat = materials[index]
    shader = mat.node_tree.nodes.get("Principled BSDF")
    shader.inputs['Emission Color'].default_value = mat.diffuse_color
    shader.inputs['Emission Strength'].default_value = power

ACID = finish('Widow / Corona Breach', (.90, .87, .015), .08, .26, ((.87, 1, .003), 3.4))
EYE = finish('Widow / Fovea Breach', (1, .94, .05), .02, .21, ((1, .82, .001), 7.4))
GOLD = finish('Widow / Nerve', (.53, .28, .025), .4, .32, ((1, .55, .003), .47))
GAP = finish('Widow / Recess', (.002, .001, .005), .05, .78)
GAP_SHADER = materials[GAP].node_tree.nodes.get('Principled BSDF')
GAP_SHADER.inputs['Specular IOR Level'].default_value = 0


VELVET = finish('Widow / Optic glass', (.028, .004, .014), .19, .106)
SINEW = finish('Widow / Myomer', (.157, .007, .026), .18, .27, ((.48,.006,.012),.061))
GLINT = finish('Widow / Corneal glint Breach', (.9,.92,.89), .14, .085, ((1,.91,.68),1.42))
for mat,amount in [(BLACK,.24),(VELVET,.79),(BONE,.22),(SINEW,.48)]:
    shader=materials[mat].node_tree.nodes.get('Principled BSDF')
    shader.inputs['Coat Weight'].default_value=amount
    shader.inputs['Coat Roughness'].default_value=.12


class Part(IcePart):
    """Keep light-catching bevels on the large armor panels and collar edges."""
    def __init__(self,name,pivot):
        super().__init__(name,pivot)
        self.panel=set()

    def scale(self,material,outline,rise=.03,depth=.055,ridge=None):
        first=len(self.vertices)
        super().scale(material,outline,rise,depth,ridge)
        if material in (BLACK,STEEL,BONE) and depth>.024:
            self.panel.update(range(first,len(self.vertices)))

    def build(self,group):
        super().build(group)
        obj=group.objects.get(self.name)
        mesh=obj.data
        bm=bmesh.new()
        bm.from_mesh(mesh)
        bm.normal_update()
        edges=[e for e in bm.edges if e.verts[0].index in self.panel
               and e.calc_length()>.036 and .76<e.calc_face_angle(0)<2.55
               and min(k.calc_length() for v in e.verts for k in v.link_edges)>.007]
        if edges:
            bmesh.ops.bevel(bm,geom=edges,offset=.0038,segments=2,affect='EDGES',
                            clamp_overlap=True,profile=.5)
        bm.normal_update()
        for f in bm.faces:
            f.smooth=True
        for e in bm.edges:
            e.smooth=e.calc_face_angle(0)<1.04
        bm.to_mesh(mesh)
        bm.free()
        mesh.update()
        mod=obj.modifiers.new('Carapace normals','WEIGHTED_NORMAL')
        mod.mode='FACE_AREA_WITH_ANGLE'
        mod.weight=31
        mod.keep_sharp=True
        bpy.context.view_layer.objects.active=obj
        bpy.ops.object.modifier_apply(modifier=mod.name)
        mesh.calc_loop_triangles()
        print(self.name,len(mesh.loop_triangles),'triangles',flush=True)


def oval(p,mat,center,radii,n=12,rows=7):
    x,y,z=center
    rx,ry,rz=radii
    rings=[]
    for j in range(rows):
        a=pi*(.98*j/(rows-1)-.49)
        rings.append((x,y-ry*sin(a),z,rx*cos(a),rz*cos(a)))
    p.sweep(mat,rings,n)


def wire(p,mat,points,radius,n=5):
    p.sweep(mat,[(*v,radius) for v in points],n)


def halo(p,mat,center,r,thick,n=16,arc=tau,start=0):
    x,y,z=center
    wire(p,mat,[(x+r*cos(start+arc*i/n),y,z+r*sin(start+arc*i/n)) for i in range(n+1)],
         thick,5)


def eye(group,p):
    # The primary wet lens swivels inside a deep recess in the mask.
    p.sweep(GAP,[(0,-.494,.993,.139,.12),(0,-.598,.993,.121,.101),
                 (0,-.632,.993,.093,.082)],20)
    halo(p,STEEL,(0,-.627,.993),.091,.011,22)
    halo(p,SINEW,(0,-.642,.993),.082,.009,24)
    for i in range(16):
        a=i*tau/16+.04
        rr=.12 if i%3 else .112
        p.sweep(BLACK if i%3 else GOLD,[(rr*cos(a),-.604,.993+rr*.8*sin(a),.01),
                (.091*cos(a+.087),-.647,.993+.084*sin(a+.087),.009),
                (.078*cos(a+.19),-.656,.993+.069*sin(a+.19),.001)],5)
    iris=Part('IceIris',(0,-.603,.993))
    oval(iris,VELVET,(0,-.611,.993),(.079,.095,.077),24,11)
    halo(iris,GOLD,(0,-.684,.993),.049,.009,26)
    iris.sweep(ACID,[(0,-.679,.993,.049),(0,-.699,.993,.044),
                     (0,-.709,.993,.032)],24)
    iris.sweep(EYE,[(0,-.705,.993,.035),(0,-.712,.993,.027),
                    (0,-.714,.993,.014)],20)
    # A tapered vertical pupil breaks up the brightest surface.
    iris.scale(GAP,[(0,-.708,1.035),(.011,-.716,1.009),(.011,-.718,.985),
                    (0,-.708,.951),(-.011,-.718,.982),(-.011,-.716,1.009)],
               .003,.012,(0,-.721,.993))
    for i in range(12):
        a=i*tau/12
        iris.sweep(GOLD,[(.044*cos(a),-.706,.993+.044*sin(a),.0027),
                         (.034*cos(a+.097),-.71,.993+.034*sin(a+.097),.0007)],4)
    oval(iris,GLINT,(-.014,-.72,1.01),(.009,.004,.006),9,5)
    oval(iris,GLINT,(-.034,-.707,1.002),(.003,.003,.003),7,4)
    iris.build(group)


def cheek(p,s):
    # Satellite eyes sit in an arc outside the central lens. Catchlights stay on
    # the same side of the creature even when the physical socket is mirrored.
    for j,(x,y,z,r) in enumerate([(.153,-.609,1.058,.032),(.192,-.573,1.018,.024),
                                 (.181,-.606,.958,.022),(.133,-.637,.926,.015)]):
        oval(p,BLACK,(x,y+.005,z),(r*1.34,r*.95,r*1.42),10,6)
        oval(p,VELVET,(x,y-r*.39,z),(r,r*1.22,r),12,7)
        halo(p,STEEL,(x,y-r*.54,z),r*1.08,r*.126,12,1.42*pi,.14)
        iris=r*(.53-j*.03)
        oval(p,GOLD,(x,y-r*1.56,z),(iris,.004,iris),9,5)
        oval(p,ACID,(x,y-r*1.66,z),(.65*iris,.004,.72*iris),8,4)
        oval(p,GLINT,(x-s*.38*r,y-r*1.6,z+r*.39),(r*.16,.003,r*.19),7,4)
    # Dark sutures stitch across the injected ceramic. One split trails away.
    wire(p,GAP,[(.010,-.591,1.093),(.012,-.6,1.121),
                (.011,-.582,1.156),(.012,-.557,1.191)],.004)
    for i in range(4):
        y=-.625+i*.014
        z=1.11+i*.024
        wire(p,STEEL,[(.005,y+.05,z),(.006,y+.009,z),
                      (.029,y,z+.005),(.039,y+.044,z+.01)],.0038)
    for i in range(3):
        z=.903-i*.023
        x=.132+i*.003
        y=-.657+i*.002
        wire(p,STEEL,[(x-.009,y+.027,z-.011),(x-.014,y,z-.006),
                      (x+.011,y,z+.004),(x+.013,y+.04,z+.007)],.0034)
    p.sweep(GAP,[(.071,-.637,1.127,.003),(.053,-.637,1.139,.0026),
                 (.045,-.619,1.17,.001)],4)
    p.sweep(SINEW,[(.202,-.517,.983,.016),(.214,-.509,.913,.023),
                   (.184,-.553,.829,.013),(.143,-.571,.745,.006)],7)
    for j in range(2):
        x=.228+j*.029
        wire(p,STEEL if j else SINEW,[(.188,-.375,1.074),
             (x,-.395,.977),(.264+j*.018,-.44,.924),
             (x+.028,-.486,.868),(.195,-.446,.788)],.009)
    # Serrations on the inner rim of the crown.
    for j in range(7):
        a=(.187*j-.43)*pi
        x=.215*cos(a)
        z=.923+.234*sin(a)
        p.sweep(BLACK,[(x,-.407,z,.032),(x+.071*cos(a),-.476,z+.077*sin(a),.025),
                       (x+.101*cos(a),-.542,z+.11*sin(a),.001)],6)


def teeth(p,jaw,s):
    # Independent gum rails carry two staggered rows of asymmetrical teeth.
    for mat,depth,r in [(SINEW,-.631,.019),(VELVET,-.629,.014)]:
        wire(p,mat,[(.001,depth,.866),(.046,depth-.019,.857),(.089,depth,.822)],r,7)
        wire(jaw,mat,[(.001,depth,.568),(.058,depth-.012,.579),(.081,depth,.619)],r,7)
    for i in range(5):
        x=.009+i*.019
        a=.871-.003*i-.002*i*i
        b=.575+.002*i+.0017*i*i
        top=[.066,.088,.071,.128,.095][i]+.006*sin(3*i+s)
        bottom=[.059,.085,.068,.074,.114][i]+.006*cos(2*i+s)
        p.sweep(BONE,[(x,-.629,a+.018,.0115),(x,-.665,a-.012,.011),
                      (x-.004,-.679,a-top*.56,.0079),
                      (x-.011,-.666,a-top,.0007)],7)
        jaw.sweep(BONE,[(x,-.614,b-.013,.012),(x,-.656,b+.019,.011),
                        (x-.005,-.673,b+bottom*.635,.0068),
                        (x-.009,-.659,b+bottom,.0006)],7)
        if i<4:
            p.sweep(BONE,[(x+.009,-.634,a-.015,.008),
                          (x+.006,-.647,a-.058-.009*sin(i),.0006)],5)
            jaw.sweep(BONE,[(x+.009,-.633,b+.018,.008),
                            (x+.005,-.652,b+.048+.012*sin(i),.0006)],5)
    # Thin ligaments run between the jaw plates and the guard fasteners.
    wire(jaw,SINEW,[(.086,-.609,.587),(.103,-.633,.673),
                     (.129,-.603,.74),(.155,-.531,.795)],.009)
    for k in range(3):
        x=.066+.012*k
        y=-.625-.003*k
        jaw.sweep(SINEW,[(x+.013,y,.585,.007),(x+.016,y,.625,.005),
                         (x+.011,y,.712-.019*k,.003),(x+.005,y,.741-.017*k,.0006)],5)
    for j in range(4):
        z=.596+j*.032
        x=.098+j*.009
        wire(jaw,STEEL,[(x-.007,-.625,z), (x,-.646,z-.006),
                        (x+.017,-.632,z+.007),(x+.022,-.604,z+.011)],.0036)
    jaw.sweep(BLACK,[(.086,-.544,.599,.037),(.077,-.571,.532,.034),
                     (.064,-.612,.479,.017),(.059,-.648,.444,.0006)],6)
    jaw.sweep(STEEL,[(.153,-.532,.782,.029),(.159,-.57,.727,.018),
                     (.122,-.569,.521,.002)],6)


def hook_detail(p):
    oval(p,BLACK,(.208,-.449,.764),(.069,.068,.073))
    p.sweep(BONE,[(.23,-.539,.693,.017),(.241,-.563,.627,.017),
                  (.215,-.595,.543,.007),(.176,-.62,.497,.0007)],5)
    for j in range(4):
        y=-.549-.017*j
        z=.676-.041*j
        p.sweep(STEEL,[(.21,y,z,.018),(.172,y-.05,z+.004,.011),
                       (.146,y-.073,z+.023,.0008)],5)
    p.sweep(BLACK,[(.222,-.429,.748,.041),(.28,-.516,.672,.026),
                   (.293,-.586,.584,.024),(.271,-.614,.534,.013),
                   (.227,-.637,.509,.001)],7)
    p.sweep(GOLD,[(.246,-.504,.739,.007),(.278,-.56,.647,.009),
                  (.287,-.603,.589,.002)],5)


def thorax_detail(p):
    for j in range(5):
        y=.012+.133*j
        x=.24+.09*sin(j*.727)
        z=.722+.111*sin(.68*j)
        p.sweep(BLACK,[(.079,y+.03,z+.216,.084,.032),(.181,y,z+.216,.102,.055),
                       (x+.031,y-.023,z+.137,.092,.042),
                       (x+.039,y-.041,z+.012,.029,.031),
                       (x+.081,y-.117,z-.094,.001)],7,Y)
        p.sweep(STEEL,[(.173,y-.057,z+.22,.017),(x+.011,y-.114,z+.204,.015),
                       (x+.041,y-.112,z+.068,.006)],5)
    for i in range(3):
        d=.039*i
        p.sweep(BLACK,[(.097+d,-.023,.716,.034),(.197+d,.158,.605,.021),
                       (.219+d,.406,.52,.019),(.143+d,.619,.539,.031),
                       (.128+d,.703,.607,.006)],6)
    p.sweep(GOLD,[(.101,.661,.999,.009),(.196,.725,.906,.016),
                  (.206,.749,.84,.008),(.163,.743,.768,.001)],6)


def femur_detail(p,root,k):
    for i in range(3):
        u=.236+i*.203
        x,y,z=root.lerp(k,u)
        p.scale(BLACK,[(x-.057,y-.01,z+.016),(x-.031,y+.024,z+.145),
                      (x+.061,y+.035,z+.211),(x+.141,y-.042,z+.095),
                      (x+.04,y-.091,z-.012)],.046,.071,
                (x+.037,y-.124,z+.096))
        p.sweep(STEEL,[(x-.023,y-.069,z+.088,.015),
                       (x+.05,y-.125,z+.122,.013),
                       (x+.073,y-.078,z+.174,.001)],5)
        v=root.lerp(k,u+.05)
        p.sweep(BLACK,[(*(v+Vector((0,-.02,-.019))),.038),
                       (*(v+Vector((.039,-.014,-.102))),.046),
                       (*(v+Vector((.019,-.041,-.217))),.001)],5)
    # The ceramic strip is detachable through the existing fracture material.
    a=root.lerp(k,.32)
    b=root.lerp(k,.64)
    p.scale(BONE,[a+Vector((-.032,-.142,.026)),a+Vector((-.034,-.151,.088)),
                  b+Vector((.021,-.128,.143)),b+Vector((.051,-.142,.072))],
            .022,.032)
    for i in range(2):
        wire(p,STEEL if i else GOLD,
             [root+Vector((.013,.01,-.067-i*.014)),root.lerp(k,.32)+Vector((.01,-.098,-.047-i*.024)),
              root.lerp(k,.62)+Vector((0,-.146,-.037-i*.027)),k+Vector((.005,-.086,-.034))],.008)


def shin_detail(p,k,a):
    x,y,z=k
    halo(p,STEEL,(x,y-.166,z),.08,.006,16)
    for j in range(6):
        r=j*pi/3+.12
        u=x+.069*cos(r)
        v=z+.069*sin(r)
        p.sweep(STEEL,[(u,y-.147,v,.009),(u,y-.178,v,.009)],6)
    # Individual outer plates overlap the main shank and expose a polished edge.
    for i in range(4):
        t=.224+.146*i
        u,v,w=k.lerp(a,t)
        extra=(.166,.164,.142,.116)[i]
        p.sweep(BLACK,[(u+extra-.107,v+.082,w+.062,.045,.043),
                       (u+extra-.026,v+.058,w+.106,.061,.034),
                       (u+extra-.006,v-.031,w+.105,.067,.041),
                       (u+extra-.018,v-.111,w+.039,.054,.032),
                       (u+extra-.027,v-.161,w-.058,.014,.009)],7,Z)
        p.sweep(STEEL,[(u+extra-.003,v+.053,w+.102,.012,.016),
                       (u+extra+.032,v-.026,w+.099,.023,.011),
                       (u+extra+.012,v-.089,w+.049,.011,.009),
                       (u+extra-.017,v-.153,w-.029,.001)],5,Z)
        p.sweep(GOLD,[(u+extra+.017,v+.026,w+.107,.005),
                      (u+extra+.047,v-.027,w+.09,.008),
                      (u+extra+.019,v-.077,w+.061,.002)],5)
        # Small hard fasteners and a nested recess.
        p.sweep(STEEL,[(u+extra-.039,v-.072,w+.085,.022),
                       (u+extra+.022,v-.072,w+.085,.019)],7,Y)
        p.sweep(GAP,[(u+extra+.022,v-.072,w+.085,.012),
                     (u+extra+.026,v-.072,w+.085,.01)],6,Y)
    for j in range(3):
        h=k.lerp(a,.278+j*.174)
        u,v,w=h
        # The outside of the shin is visible during a side lunge.
        p.sweep(BLACK,[(u+.019,v+.066,w+.126,.055,.069),
                       (u+.082,v+.031,w+.087,.047,.073),
                       (u+.08,v-.055,w-.007,.034,.065),
                       (u+.083,v-.053,w-.169,.001)],6,Y)
        p.sweep(STEEL,[(u+.08,v+.061,w+.107,.015),
                       (u+.119,v+.034,w+.059,.014),
                       (u+.108,v-.022,w-.04,.002)],5)
    wire(p,BLACK,[k+Vector((.056,.002,-.016)),k.lerp(a,.28)+Vector((.137,.02,.02)),
                  k.lerp(a,.65)+Vector((.13,-.043,-.018)),a+Vector((.034,-.018,.02))],.019)
    wire(p,ACID,[k+Vector((.093,-.081,.008)),k.lerp(a,.28)+Vector((.144,-.004,.02)),
                 k.lerp(a,.65)+Vector((.135,-.067,-.018)),a+Vector((.036,-.048,.02))],.006)


def talon_detail(p,a,f):
    for j in range(3):
        t=.14+j*.173
        v=a.lerp(f,t)
        u=a.lerp(f,t+.12)
        r=.083-.014*j
        p.sweep(BLACK,[(*v,r*.93),(*v.lerp(u,.29),r),(*u,r*.64)],8)
        p.sweep(STEEL,[(*v,r*.97),(*v.lerp(u,.18),r*1.02)],8)
    p.sweep(BLACK,[(*a.lerp(f,.39),.041),(*(a.lerp(f,.55)+Vector((-.06,-.024,0))),.04),
                   (*(a.lerp(f,.74)+Vector((-.067,-.036,0))),.02),
                   (*(f+Vector((-.041,-.062,.021))),.0006)],7)
    p.sweep(GOLD,[(*(a.lerp(f,.14)+Vector((-.024,-.074,0))),.005),
                  (*(a.lerp(f,.5)+Vector((-.014,-.053,0))),.008),
                  (*(f+Vector((-.002,-.004,.047))),.001)],5)


def joint(part, center, r, mat=BLACK):
    x,y,z = center
    part.sweep(mat,[(x,y,z-r,.2*r),(x,y,z-r*.65,.81*r),(x,y,z,r),
                    (x,y,z+.68*r,.78*r),(x,y,z+r,.27*r)],9)


def head(group):
    p = Part('IceHead',(0,-.40,.90))
    p.sweep(BLACK,[(0,-.352,.63,.078,.079),(0,-.383,.736,.139,.171),
                   (0,-.401,.872,.202,.19),(0,-.387,1.009,.225,.19),
                   (0,-.35,1.122,.194,.176),(0,-.3,1.205,.079,.096)],12)
    eye(group,p)
    jaw=Part('IceJaw',(0,-.518,.789))
    # Recessed open jaw, dark palate and a split chin.
    jaw.sweep(GAP,[(0,-.558,.552,.038,.039),(0,-.574,.592,.079,.061),
                 (0,-.586,.702,.096,.066),(0,-.586,.784,.091,.065),
                 (0,-.58,.846,.063,.053),(0,-.569,.864,.045,.03)],12)
    jaw.scale(BONE,[(-.129,-.495,.589),(-.06,-.603,.602),
                  (.06,-.603,.602),(.129,-.495,.589),(.068,-.564,.512),
                  (0,-.598,.487),(-.068,-.564,.512)],.044,.045,(0,-.659,.543))
    for s in (-1,1):
        p.mirror=s
        jaw.mirror=s
        # Staggered shards radiate from the skull. The tips turn away from the eye.
        for i,(degrees, length, sweep) in enumerate([
            (78,.503,.18),(55,.529,.13),(33,.501,.20),(11,.438,.127),
            (-8,.46,.19),(-29,.488,.121),(-49,.423,.152),(-65,.424,.111)]):
            a=degrees*pi/180
            def ray(radius, tangent, depth):
                return (.94*radius*cos(a)-tangent*sin(a),depth,
                        .91+radius*sin(a)+tangent*cos(a))
            tip=ray(length,.017,-.28+sweep)
            p.scale(BLACK,[ray(.14,-.058,-.391),ray(.255,-.075,-.385),
                           ray(length*.76,-.035,-.305),tip,ray(.281,.072,-.346),
                           ray(.163,.071,-.399)],.07,.085,ray(.289,-.012,-.449))
            p.sweep(STEEL,[(*ray(.203,-.041,-.422),.018),(*ray(.284,-.01,-.459),.022),
                           (*ray(length*.74,.006,-.368),.012),(*tip,.001)],4)
            if i%2==0 or i==1:
                p.sweep(ACID,[(*ray(.243,-.046,-.438),.004),
                              (*ray(.279,-.041,-.444),.01),
                              (*ray(length*.78,-.026,-.339),.004),
                              (*ray(length*.93,.007,-.226),.001)],5)
        # Raised frontal enamel, cheekbone, and stretched lower jaw.
        p.scale(BONE,[(.004,-.594,1.082),(.008,-.511,1.21),(.085,-.465,1.231),
                      (.191,-.464,1.156),(.225,-.462,1.061),(.18,-.557,1.045),
                      (.092,-.618,1.073)],.056,.074,(.085,-.635,1.145))
        p.scale(BONE,[(.103,-.613,1.053),(.19,-.549,1.074),(.224,-.475,.95),
                      (.174,-.554,.879),(.117,-.608,.872),(.058,-.63,.895),
                      (.128,-.601,.973)],.05,.062,(.162,-.632,.948))
        p.scale(BONE,[(.038,-.631,.92),(.106,-.617,.89),(.193,-.56,.912),
                      (.151,-.575,.802),(.106,-.62,.731),(.101,-.64,.816),
                      (.039,-.637,.868)],.031,.07,(.114,-.668,.859))
        jaw.scale(BONE,[(.167,-.527,.828),(.17,-.47,.712),(.12,-.549,.579),
                      (.062,-.609,.54),(.083,-.636,.662),(.108,-.623,.744)],
                .039,.056,(.124,-.631,.674))
        p.scale(BLACK,[(.066,-.619,1.057),(.152,-.609,1.074),(.102,-.635,1.018),
                       (.074,-.644,1.013)],.012,.019)
        p.sweep(GAP,[(.147,-.628,.974,.011),(.158,-.624,.937,.008),
                     (.145,-.641,.891,.004),(.151,-.642,.866,.0005)],5)
        p.sweep(GAP,[(.041,-.626,1.076,.008),(.085,-.641,1.125,.005),
                     (.07,-.625,1.16,.003),(.093,-.59,1.185,.001)],4)
        p.sweep(GAP,[(.035,-.648,.888,.012),(.025,-.662,.934,.003)],5)
        cheek(p,s)
        teeth(p,jaw,s)
        hook=Part('IceMandible'+side(s),(s*.198,-.365,.786))
        hook.mirror=s
        # Paired mandibles fold under the jaw.
        hook.sweep(BLACK,[(.198,-.365,.786,.085,.062),(.214,-.489,.729,.074),
                       (.229,-.55,.615,.045),(.219,-.584,.544,.022),
                       (.152,-.632,.461,.001)],6)
        hook.sweep(STEEL,[(.185,-.54,.757,.031),(.196,-.578,.657,.029),
                       (.186,-.607,.549,.016),(.152,-.632,.461,.001)],5)
        hook.sweep(ACID,[(.233,-.552,.742,.006),(.25,-.565,.669,.011),
                      (.245,-.594,.598,.006),(.217,-.614,.539,.002)],5)
        hook_detail(hook)
        hook.build(group)
    jaw.mirror=1
    jaw.build(group)
    p.mirror=1
    p.scale(BONE,[(0,-.633,.955),(.037,-.632,.923),(.029,-.638,.872),
                  (0,-.659,.855),(-.029,-.638,.872),(-.037,-.632,.923)],
            .044,.057,(0,-.68,.888))
    p.build(group)


def body(group):
    p=Part('IceBody',(0,.04,.69))
    p.sweep(BLACK,[(0,-.39,.748,.175,.158),(0,-.168,.693,.318,.251),
                   (0,.083,.692,.283,.197),(0,.28,.76,.37,.268),
                   (0,.488,.838,.384,.33),(0,.674,.878,.266,.227),
                   (0,.806,.846,.103,.098)],12)
    for i in range(5):
        y=.175+i*.113
        z=.851+.125*sin(.41*i)
        p.sweep(BLACK,[(0,y,z,.122,.102),(0,y+.09,z+.125,.096,.061),
                       (0,y+.206,z+.204,.036),(0,y+.294,z+.259,.001)],6)
        p.sweep(GOLD,[(0,y+.047,z+.112,.027),(0,y+.117,z+.181,.022),
                      (0,y+.282,z+.251,.001)],5)
    for s in (-1,1):
        p.mirror=s
        for i in range(5):
            y=.036+i*.138
            x=.265+.08*sin(i*.73)
            z=.663+.122*sin(i*.56)
            p.sweep(STEEL,[(.055,y+.063,z+.2,.044),(.19,y+.055,z+.209,.079),
                           (x-.01,y,z+.16,.082,.11),(x,y+.006,z,.071),
                           (x-.088,y+.021,z-.164,.034),(.116,y+.072,z-.21,.008)],7,Y)
            p.sweep(ACID if i%2 else GOLD,[(.16,y+.101,z+.238,.011),
                    (x-.026,y+.096,z+.192,.021),(x+.053,y+.083,z+.082,.016),
                    (x+.056,y+.077,z-.012,.009),(x-.029,y+.066,z-.145,.004)],5)
            if i in [1,2,3]:
                p.sweep(BLACK,[(x-.09,y,z+.12,.08),(x+.027,y+.05,z+.209,.046),
                               (x+.103,y+.169,z+.306,.008),(x+.141,y+.249,z+.334,.001)],5)
        thorax_detail(p)
        # Tendrils hang under the chest, where they show between the legs.
        for i in range(3):
            x=.083+i*.061
            p.sweep(STEEL,[(x,-.133,.594,.042),(x+.059,-.199,.483,.034),
                           (x+.076,-.233,.359,.021),(x+.062,-.29,.277,.01),
                           (x+.034,-.351,.232-.032*i,.0005)],6)
            p.sweep(GOLD,[(x+.059,-.233,.476,.014),(x+.081,-.259,.36,.008),
                          (x+.071,-.293,.294,.002)],5)
        for y in (-.15,.22):
            joint(p,(.249,y,.695),.129)
            p.sweep(ACID,[(.228,y,.69,.123),(.263,y,.69,.126)],10,Z)
    p.build(group)


def limb(group, sign, front):
    pivot=(.25,-.15,.7) if front else (.25,.22,.68)
    p=Part(('IceArm' if front else 'IceLeg')+side(sign),(sign*pivot[0],*pivot[1:]))
    p.mirror=sign
    # Stagger the knees to keep the silhouette open when viewed head on.
    if front:
        knee = (.686,-.36,1.101)
        ankle = (.968,-.63,.42)
        foot = (.905,-.918,.002)
        q = -1
    else:
        knee = (.847,.472,1.025)
        ankle = (1.024,.674,.428)
        foot = (.834,.952,.002)
        q = 1
    kx,ky,kz = knee
    ax,ay,az = ankle
    fx,fy,_ = foot
    root = Vector(pivot)
    k = Vector(knee)
    a = Vector(ankle)
    f = Vector(foot)
    # Layered femur and taut luminous sinew.
    p.sweep(BLACK,[(*pivot,.097),(*root.lerp(k,.23),.102,.111),(*root.lerp(k,.68),.087),
                   (*knee,.112)],8,Y)
    for j in range(3):
        p.sweep(GOLD if j==0 else STEEL,
                [(*(root+Vector((.03,-.072,.027*j))),.016),
                 (*(root.lerp(k,.44)+Vector((0,-.118,.042*(j-1)))),.021),
                 (*(root.lerp(k,.82)+Vector((0,-.103,.03*j))),.012)],6)
    p.scale(BLACK,[(.256,pivot[1]-.073,pivot[2]+.036),
                   (kx-.182,ky-.061,kz+.057),(kx+.048,ky-.039,kz+.117),
                   (kx-.054,ky-.086,kz-.088),(.302,pivot[1]-.108,pivot[2]-.063)],
            .075,.159,(kx-.153,ky-.148,kz-.057))
    p.sweep(ACID,[(.307,pivot[1]-.103,pivot[2]+.051,.009),
                  (kx-.175,ky-.096,kz+.029,.019),(kx-.045,ky-.092,kz+.065,.005)],5)
    femur_detail(p,root,k)
    p.build(group)
    kind = 'Front' if front else 'Rear'
    p=Part('IceKnee'+kind+side(sign),(sign*kx,ky,kz))
    p.mirror=sign
    joint(p,knee,.131)
    p.sweep(STEEL,[(kx,ky-.113,kz,.097),(kx,ky-.153,kz,.085)],10)
    p.sweep(GAP,[(kx,ky-.156,kz,.074),(kx,ky-.174,kz,.06)],10)
    p.sweep(GOLD,[(kx,ky-.171,kz,.056),(kx,ky-.181,kz,.036)],8)
    p.sweep(BLACK,[(kx,ky-.176,kz,.031),(kx,ky-.19,kz,.025)],6)
    # Raised crest and sweeping tibia.
    h=1.361 if front else 1.281
    p.sweep(BLACK,[(kx-.07,ky,kz+.028,.062),(kx+.029,ky+.024,kz+.126,.103,.05),
                   (kx+.101,ky+.067,h-.055,.03),(kx+.132,ky+.134,h,.001)],5)
    p.sweep(ACID,[(kx-.023,ky-.079,kz+.109,.004),(kx+.049,ky-.036,kz+.159,.011),
                  (kx+.118,ky+.096,h-.016,.002)],5)
    p.sweep(BLACK,[(*knee,.092),(*k.lerp(a,.23),.135,.106),(*k.lerp(a,.62),.097),
                   (*k.lerp(a,.92),.056),(*ankle,.072)],8,Y)
    p.scale(STEEL,[(kx+.063,ky-.121,kz-.018),(kx+.172,ky-.061,kz+.039),
                   (ax+.081,ay-.058,az+.16),(ax+.008,ay-.087,az+.004),
                   (ax-.117,ay-.069,az+.192),(kx-.016,ky-.115,kz-.178)],.09,.132,
            (kx+.164,ky*.51+ay*.49-.166,kz-.29))
    p.scale(BLACK,[(kx+.128,ky-.129,kz-.051),(kx+.203,ky-.108,kz-.163),
                   (ax+.021,ay-.088,az+.106),(ax-.046,ay-.091,az+.093),
                   (kx+.122,ky-.175,kz-.303)],.05,.064)
    p.sweep(ACID,[(kx+.147,ky-.124,kz+.005,.008),
                  (kx+.198,ky-.136,kz-.178,.018),
                  (ax+.039,ay-.107,az+.218,.011),(ax+.017,ay-.101,az+.12,.002)],5)
    # Broken carapace ridges repeat the blades around the face.
    for j in range(3):
        u=.25+.146*j
        v=k.lerp(a,u)
        x,y,z=v
        p.scale(BLACK,[(x-.071,y-.103,z+.063),(x+.033,y-.169,z+.016),
                       (x+.065,y-.166,z-.031),(x-.019,y-.145,z-.021),
                       (x-.082,y-.094,z-.001)],.034,.058)
        p.sweep(GOLD if j==0 else STEEL,
                [(x-.067,y-.129,z+.047,.006),(x+.017,y-.201,z-.001,.009),
                 (x+.055,y-.173,z-.033,.001)],5)
    for i in range(3):
        v=k.lerp(a,.27+.19*i)
        p.sweep(BLACK,[(*(v+Vector((-.047,0,.048))),.05),
                       (*(v+Vector((-.081,.036,.01))),.041),
                       (*(v+Vector((-.166,.057,-.114))),.001)],6)
    shin_detail(p,k,a)
    p.build(group)
    p=Part('IceTip'+kind+side(sign),(sign*ax,ay,az))
    p.mirror=sign
    joint(p,ankle,.076,STEEL)
    p.sweep(BLACK,[(*ankle,.057),(*a.lerp(f,.23),.074),(*a.lerp(f,.69),.042),
                   (*a.lerp(f,.91),.016),(*foot,.0015)],7)
    p.sweep(GOLD,[(*(a.lerp(f,.06)+Vector((0,-.049,0))),.014),
                  (*(a.lerp(f,.23)+Vector((0,-.064,0))),.02),
                  (*(a.lerp(f,.68)+Vector((0,-.037,0))),.008)],5)
    p.sweep(STEEL,[(ax+.016,ay,az-.071,.036),(fx+.105,fy-q*.108,.144,.039),
                   (fx+.086,fy-q*.028,.064,.016),(fx+.054,fy+q*.009,.008,.001)],5)
    talon_detail(p,a,f)
    low=min(v.z for v in p.vertices)
    for v in p.vertices:
        if v.z<low+.003:
            v.z-=low+p.pivot.z
    p.build(group)


def preview(path):
    def aim(obj,where):
        obj.rotation_euler=(Vector(where)-obj.location).to_track_quat('-Z','Y').to_euler()
    for name,xyz,color,watts,size in [
        ('Key',(-2,-3,3.25),(.52,.72,1),170,2.75),
        ('Rim',(2,.7,2.25),(1,.063,.22),161,1.5),
        ('Back',(-2,2,1.9),(.05,.67,1),238,1.5)]:
        light=bpy.data.lights.new(name,'AREA')
        light.energy=watts
        light.color=color
        light.size=size
        ob=bpy.data.objects.new(name,light)
        scene.collection.objects.link(ob)
        ob.location=xyz
        aim(ob,(0,0,.76))
    cam=bpy.data.cameras.new('Portrait')
    eye=bpy.data.objects.new('Portrait',cam)
    scene.collection.objects.link(eye)
    scene.camera=eye
    cam.lens=31
    eye.location=(.23,-3.21,1.28)
    aim(eye,(0,-.29,.707))
    scene.render.engine='CYCLES'
    scene.cycles.samples=6
    scene.cycles.use_denoising=True
    scene.world=bpy.data.worlds.new("Vault")
    scene.world.node_tree.nodes.get("Background").inputs['Color'].default_value=(.028,.04,.085,1)
    scene.render.resolution_x=1190
    scene.render.resolution_y=750
    scene.render.resolution_percentage=100
    scene.render.filepath=path
    bpy.ops.render.render(write_still=True)
    if len(sys.argv)>sys.argv.index('--')+2:
        scene.render.filepath=sys.argv[sys.argv.index('--')+2]
        eye.location=(2.55,-2.95,1.56)
        aim(eye,(0,0,.695))
        bpy.ops.render.render(write_still=True)
    if len(sys.argv)>sys.argv.index('--')+3:
        scene.render.filepath=sys.argv[sys.argv.index('--')+3]
        eye.location=(.26,-1.93,.955)
        cam.lens=34
        aim(eye,(0,-.544,.913))
        bpy.ops.render.render(write_still=True)


widow=collection('Widow')
body(widow)
head(widow)
for s in (1,-1):
    limb(widow,s,True)
    limb(widow,s,False)
export(widow,'widow')
for area in bpy.context.screen.areas:
    if area.type=='VIEW_3D':
        space=area.spaces.active
        space.region_3d.view_location=(0,0,.73)
        space.region_3d.view_distance=2.85
        space.region_3d.view_rotation=(.7071068,.7071068,0,0)
        space.overlay.show_overlays=False
        space.shading.color_type='MATERIAL'
bpy.ops.wm.save_as_mainfile(filepath=str(ART/'widow.blend'),compress=True)
if '--' in sys.argv:
    preview(sys.argv[sys.argv.index('--')+1])
