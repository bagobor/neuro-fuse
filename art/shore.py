"""Build the siblings for the last memory. Run blender -b -P art/shore.py."""

from math import cos, sin, tau
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
from ice import Part, collection, export, finish, materials, scene

materials.clear()
rng = Random(909)


def fabric(name, rgb):
    return finish("Shore / " + name, rgb, .03, .78, (rgb, .27))


INK = fabric("Hair", (.009, .008, .022))
WAVE = fabric("Strands", (.024, .015, .035))
SAND = fabric("Sienna", (.078, .038, .053))
DENIM = fabric("Denim", (.018, .025, .059))
COAT = fabric("Deep indigo", (.023, .033, .083))
FOLD = fabric("Twill", (.046, .056, .102))
SHIRT = fabric("Slate", (.049, .064, .108))
CUFF = fabric("Faded linen", (.081, .081, .119))
SCARF = fabric("Madder", (.204, .016, .031))
LIGHT = finish("Shore / The last sun", (.581, .119, .029), .12, .55, ((1., .211, .034), .75))
THREAD = finish("Shore / Thread", (.62, .008, .006), .1, .5, ((1., .009, .004), 2.55))


def loft(p, mat, rows, n=16, pleat=0.):
    """Join horizontal cross sections. Each lists height, center and radii."""
    prev = None
    for k, (z, x, y, a, b) in enumerate(rows):
        pts = []
        for i in range(n):
            t = i*tau/n
            bend = pleat*(1.-k/len(rows))**1.4
            roll = 1. + bend*(cos(5*t+.6) + .65*sin(8*t-.5))
            pts.append((x + a*cos(t)*roll, y + b*sin(t)*roll,
                        z + .105*bend*sin(4*t) + .22*bend*cos(t)))
        ring = p.verts(pts)
        if prev:
            p.connect(prev, ring, mat)
        else:
            p.face(ring[::-1], mat)
        prev = ring
    p.face(ring, mat)


def line(p, points, r=.003, mat=LIGHT):
    p.sweep(mat, [(x, y, z, r*(.23 if j in (0, len(points)-1) else 1.))
                  for j, (x, y, z) in enumerate(points)], 5)


def shoes(p, x, y, sign):
    def ring(z, dx, dy, a, b):
        return (z, x+sign*dx, y+dy, a, b)
    loft(p, INK, [ring(0,.016,.037,.052,.108), ring(.014,.017,.038,.059,.118),
                  ring(.027,.019,.039,.059,.119)], 12)
    loft(p, DENIM, [ring(.025,.018,.038,.058,.117), ring(.049,.016,.032,.057,.114),
                    ring(.072,.006,.009,.054,.086), ring(.105,.001,0,.052,.06),
                    ring(.127,0,0,.046,.053)], 12)
    line(p, [(x+sign*.071,y+.048,.025),(x+sign*.057,y-.04,.024),
             (x+sign*.017,y-.082,.022),(x-sign*.02,y-.048,.023)], .0028, CUFF)


def legs(p, ada):
    for s in (-1, 1):
        if ada:
            ankle = -.39 + s*.099 + .018
            y = .068*s
            shoes(p,ankle,y,s)
            loft(p, DENIM, [
                (.089,ankle,y,.041,.048),(.152,ankle,y-.003,.035,.043),
                (.212,ankle-.008,y-.01,.039,.046),(.317,-.385+s*.092,y-.02,.052,.067),
                (.404,-.389+s*.079,y*.73,.046,.055),(.451,-.395+s*.077,y+.022,.053,.064),
                (.49,-.397+s*.082,y+.029,.056,.067),(.578,-.391+s*.084,y*.67,.064,.077),
                (.672,-.39+s*.083,y*.4,.073,.094),(.843,-.395+s*.072,0,.081,.108)], 10)
            loft(p, INK, [(.117,ankle,y,.045,.051),(.146,ankle,y,.042,.047)], 10)
            line(p,[(ankle-s*.039,y,.155),(-.389+s*.038,y-.015,.313),
                    (-.391+s*.03,y+.01,.407)], .0022)
        else:
            ankle = .405 + s*.141
            y = .008 - s*.067
            shoes(p,ankle,y,s)
            loft(p, DENIM, [
                (.113,ankle,y,.056,.065),(.139,ankle,y,.066,.072),
                (.167,ankle-s*.008,y+.003,.061,.067),(.191,ankle,y+.01,.07,.073),
                (.271,ankle-s*.011,y-.013,.064,.075),(.36,.404+s*.117,y-.008,.071,.077),
                (.456,.409+s*.104,y+.016,.066,.082),(.49,.409+s*.103,y+.019,.075,.086),
                (.515,.41+s*.105,y+.026,.072,.082),(.553,.41+s*.104,y+.029,.078,.093),
                (.609,.408+s*.096,y+.027,.076,.09),(.72,.405+s*.097,y*.51,.085,.106),
                (.832,.41+s*.081,0,.087,.112),(.898,.403+s*.067,0,.072,.084),(.941,.403+s*.04,0,.063,.071)], 11)
            loft(p, FOLD, [(.108,ankle,y,.057,.066),(.127,ankle,y,.064,.07),
                           (.15,ankle,y,.068,.074)], 11)
            line(p, [(ankle-s*.056,y,.148),(.409+s*.048,y,.326),
                     (.409+s*.036,y+.018,.452)], .0021)
            line(p, [(.399+s*.169,y+.033,.584),(.407+s*.178,y*.63,.723),
                     (.41+s*.161,y*.4,.838)], .0024)
            line(p,[(.406+s*.156,y-.039,.507),(.405+s*.082,y-.058,.478),
                    (.405+s*.049,y-.025,.457)],.004,FOLD)


def overcoat(p):
    loft(p,COAT,[
        (.601,-.434,-.016,.242,.168),(.629,-.432,-.015,.238,.161),
        (.716,-.415,-.014,.212,.142),(.844,-.397,-.006,.177,.125),
        (.966,-.39,-.004,.139,.106),(1.028,-.39,0,.119,.089),
        (1.123,-.385,.005,.136,.1),(1.204,-.378,.008,.153,.113),
        (1.279,-.377,.009,.168,.097),(1.326,-.376,.013,.197,.084),
        (1.355,-.374,.019,.112,.073),(1.377,-.376,.018,.063,.051)], 32,.099)
    loft(p,DENIM,[(1.003,-.39,-.003,.133,.106),
                  (1.039,-.389,-.003,.131,.104)], 18)
    p.scale(FOLD,[(-.525,-.061,1.24),(-.52,-.066,1.307),(-.38,-.072,1.349),
                  (-.223,-.059,1.317),(-.228,-.07,1.253),(-.37,-.13,1.194)],.008,.042)
    for dx in (-.077,.091):
        x=-.395+dx
        p.scale(FOLD,[(x-.019,-.095,1.016),(x+.018,-.095,1.016),
                      (x+.044,-.174,.622),(x-.03,-.16,.614)],.008,.057)
    p.sweep(DENIM,[(-.431,-.105,1.03,.016),(-.448,-.142,.932,.023),
                   (-.524,-.176,.802,.014),(-.566,-.189,.784,.002)],6)
    line(p,[(-.25,.0,1.001),(-.238,-.015,.948),(-.205,-.018,.76),
            (-.192,-.01,.652)],.0024)
    line(p,[(-.451,-.196,.599),(-.352,-.18,.614),(-.293,-.146,.611),
            (-.207,-.085,.61)],.0021,CUFF)
    loft(p,SCARF,[(1.321,-.367,.019,.117,.095),(1.366,-.366,.014,.119,.09),
                  (1.396,-.371,.023,.085,.084)], 12)


def blouse(p):
    loft(p,SHIRT,[
        (.856,.41,-.001,.191,.142),(.907,.411,-.005,.194,.134),
        (.942,.413,.0,.177,.129),(.979,.417,.003,.178,.131),
        (1.006,.413,.006,.165,.12),(1.076,.411,.002,.157,.115),
        (1.175,.401,.002,.168,.12),(1.293,.393,.01,.183,.134),
        (1.367,.392,.018,.199,.136),(1.43,.391,.012,.222,.114),
        (1.462,.392,.01,.184,.103),(1.507,.388,.014,.093,.071)], 20,.036)
    p.scale(FOLD,[(.202,-.053,1.373),(.228,-.068,1.455),(.387,-.087,1.497),
                  (.556,-.057,1.447),(.583,-.061,1.363),(.464,-.12,1.343),
                  (.368,-.121,1.338),(.258,-.098,1.36)], .009,.045)
    loft(p,FOLD,[(1.462,.39,.019,.129,.094),(1.484,.384,.02,.106,.096),
                 (1.528,.382,.029,.098,.089)],12)
    line(p,[(.353,-.123,1.331),(.372,-.135,1.356),(.379,-.126,1.303),
            (.384,-.111,1.193),(.387,-.118,1.146)],.005,DENIM)
    for s in (-1,1):
        line(p,[(.417+s*.171,-.044,.932),(.416+s*.081,-.123,.976),
                (.42+s*.026,-.124,.973)],.006,FOLD)
        line(p,[(.411+s*.151,-.048,1.018),(.412+s*.106,-.1,1.071),
                (.398+s*.098,-.107,1.124)],.004,FOLD)
    line(p,[(.228,.004,1.235),(.241,-.012,1.156),(.251,-.016,1.036),
            (.235,-.051,.962)],.0024)
    line(p,[(.548,-.016,1.458),(.483,-.063,1.481),(.45,-.066,1.488)],.002)


def free_hand(p,x,y,z,s):
    p.sweep(SAND, [(x,y,z+.026,.031,.04),(x,y,z-.012,.028,.038),
                   (x+s*.004,y-.005,z-.059,.024,.038),
                   (x+s*.005,y-.009,z-.086,.017,.033)], 8)
    for j in range(4):
        d=y-.033 + j*.016
        tip=z-.140+.005*abs(2-j)+.008*(j==0)
        p.sweep(SAND,[(x+s*.005,d,z-.072,.011),(x+s*.004,d+.002,tip+.023,.009),
                      (x-s*.008,d+.008,tip,.006)],6)
    p.sweep(SAND,[(x,y+.024,z-.018,.018),(x-s*.014,y+.049,z-.047,.012),
                  (x-s*.023,y+.04,z-.077,.009)],6)


def sleeves(p,ada):
    if ada:
        for s,x,mid,wrist in [(-1,-.529,-.59,-.641),(1,-.228,-.152,-.055)]:
            y=.01 if s==1 else -.034
            loft(p,COAT,[
                (.905,wrist-s*.017,y,.039,.042),(.946,wrist-s*.029,y,.04,.046),
                (1.044,mid+s*.013,-.026,.046,.051),(1.068,mid+s*.005,-.033,.051,.055),
                (1.095,mid,-.031,.049,.052),(1.205,x+s*.026,-.004,.053,.058),
                (1.266,x+s*.019,.004,.062,.068),(1.298,x+s*.009,.008,.062,.065),
                (1.324,x-s*.017,.008,.059,.055),(1.342,x-s*.046,.006,.034,.032)],11)
            p.sweep(FOLD,[(wrist-s*.022,y,.934,.042,.046),
                          (wrist-s*.009,y,.896,.039,.043)],10)
            line(p,[(x+s*.037,.015,1.322),(x+s*.078,.004,1.276),
                    (x+s*.079,.008,1.201)],.002)
        free_hand(p,-.634,-.036,.889,-1)
    else:
        for s,x,elbow,wrist in [(-1,.21,.142,.049),(1,.565,.647,.679)]:
            y=.01 if s==-1 else .053
            loft(p,SHIRT,[
                (1.135,elbow+s*.011,-.034,.056,.059),(1.163,elbow,-.038,.066,.067),
                (1.201,elbow,-.035,.059,.068),(1.307,x+s*.043,-.017,.065,.069),
                (1.389,x+s*.024,.001,.074,.082),(1.422,x+s*.009,.004,.073,.078),
                (1.448,x-s*.015,.006,.067,.071),(1.466,x-s*.039,.006,.052,.049),
                (1.473,x-s*.056,.008,.022,.035)],12)
            p.sweep(SAND,[(elbow,-.029,1.17,.052,.059),
                          (elbow+s*.016,-.023,1.104,.052,.057),
                          (elbow+s*.025,-.015,1.059,.049,.052),
                          (wrist-s*.013,y*.66,.946,.034,.04),
                          (wrist,y,.883,.03,.038)],12)
            for i in range(2):
                p.sweep(CUFF,[(elbow+s*.01*i,-.038,1.188-i*.037,.065,.071),
                              (elbow+s*.011*i,-.041,1.165-i*.037,.071,.074),
                              (elbow+s*.014*i,-.038,1.145-i*.037,.063,.069)],11)
            line(p,[(elbow+s*.067,-.04,1.185),(elbow+s*.072,-.045,1.151),
                    (elbow+s*.074,-.031,1.122)],.0024)
            line(p,[(elbow+s*.068,-.013,1.106),(elbow+s*.073,-.013,1.053),
                    (wrist+s*.026,y,.921)],.0021)
        free_hand(p,.681,.055,.885,1)


def clasp(p):
    p.sweep(SAND,[(-.075,.006,.925,.03,.034),(-.057,.005,.882,.03,.035),
                  (-.036,.006,.843,.034,.039),(-.019,.004,.808,.032,.042),
                  (-.008,.009,.787,.023,.032)],10)
    p.sweep(SAND,[(.055,.012,.906,.031,.039),(.043,.01,.862,.034,.042),
                  (.026,.012,.822,.037,.043),(.012,.013,.79,.032,.038),
                  (-.003,.013,.78,.018,.03)],10)
    for i in range(4):
        y=-.022+i*.019
        p.sweep(SAND,[(-.034,y,.815,.012),(-.022,y,.783,.012),
                      (-.006,y,.767,.01),(.015,y,.766,.009),(.029,y,.782,.006)],6)
    p.sweep(SAND,[(.037,-.014,.841,.016),(.018,-.033,.825,.014),
                  (-.012,-.034,.816,.013),(-.029,-.027,.826,.009)],6)
    p.sweep(SAND,[(-.047,.026,.831,.013),(-.027,.049,.818,.012),
                  (-.002,.039,.819,.009)],6)
    p.sweep(THREAD,[(-.061,.006,.894,.036,.041),(-.054,.006,.874,.036,.041)],12)
    p.sweep(THREAD,[(-.058,-.026,.881,.008),(-.083,-.046,.853,.006),
                    (-.088,-.055,.811,.005),(-.109,-.052,.778,.002)],6)
    p.sweep(THREAD,[(-.067,-.034,.875,.007),(-.092,-.035,.856,.006),
                    (-.117,-.06,.842,.002)],6)
    line(p,[(-.061,-.035,.891),(-.053,-.036,.886),(-.046,-.027,.882)],.003)
    line(p,[(-.048,-.008,.791),(-.029,-.024,.767),(.001,-.024,.754),
            (.028,-.014,.766)],.0023)


def head(p,ada):
    start = len(p.vertices)
    loft(p,SAND,[(-.236,0,0,.057,.056),(-.144,0,.009,.046,.048),
                 (-.079,0,.016,.052,.054)],12)
    loft(p,SAND,[(-.125,0,.076,.021,.026),(-.116,0,.055,.045,.052),
                 (-.082,0,.043,.066,.07),(-.043,0,.018,.079,.09),
                 (.014,0,.009,.082,.102),(.048,0,.006,.081,.094),
                 (.083,0,0,.058,.06)],14)
    for s in (-1,1):
        p.sweep(SAND,[(s*.077,.001,-.064,.014,.012),
                      (s*.081,.003,-.031,.016,.024),
                      (s*.083,-.001,-.009,.01,.012)],8)
    p.sweep(SAND,[(0,.103,-.061,.016),(0,.114,-.047,.016),(0,.099,-.016,.009)],7)
    loft(p,INK,[(-.109,0,-.03,.05,.041),(-.081,0,-.038,.075,.062),
                (-.04,0,-.031,.09,.079),(.017,0,-.009,.103,.108),
                (.059,0,-.006,.094,.102),(.096,0,-.006,.068,.075),
                (.114,0,-.004,.025,.031)],16)
    if ada:
        loft(p,INK,[(-.251,-.076,-.086,.057,.031),(-.226,-.043,-.078,.098,.049),
                    (-.183,-.022,-.062,.106,.068),(-.104,-.007,-.046,.102,.073),
                    (-.025,0,-.036,.101,.081),(.054,0,-.006,.091,.102)],18)
        for i in range(21):
            t=i/20*tau*.7-.35*tau
            x=sin(t)*.093
            y=-cos(t)*.106
            dx=rng.uniform(-.16,-.04)
            dz=rng.uniform(-.291,-.207)
            p.sweep(INK if i%4 else WAVE,[(x*.62,y*.58,.075,.023),
                    (x,y,-.013,.022),(x-.013,y-.011,-.11,.026),
                    (x-.033,y-.026,-.178,.018),
                    (x+dx*.7,y-.032,dz+.044,.013),(x+dx,y-.031,dz,.0015)],6)
        for i in range(6):
            angle = .013*i
            length = rng.uniform(.18,.33)
            wave = rng.uniform(.032,.084)
            locks = []
            for j in range(11):
                u = j/10
                locks.append((-.045-length*u,.007+.03*sin(u*3),
                              -.022-(.14-angle)*u-wave*sin(u*3.8)))
            line(p,locks,.0025 if i!=3 else .0019, INK if i!=3 else LIGHT)
        line(p,[(.01,-.017,.116),(.068,-.016,.094),(.098,-.015,.04),
                (.105,-.031,-.033)],.0035)
        line(p,[(-.068,-.06,.088),(-.098,-.059,.045),(-.119,-.062,-.035)],.0022)
    else:
        for i in range(39):
            t=tau*i/39
            z=rng.uniform(-.027,.065)
            x=cos(t)*.077
            y=sin(t)*.097
            length=rng.uniform(.02,.057)
            p.sweep(INK if i%6 else WAVE,[(x*.82,y*.8,z,.024),
                    (x,y,z+.016,.023),(x*1.22-.024,y*1.05,z+length,.002)],5)
        for i in range(20):
            x=rng.uniform(-.042,.074)
            y=rng.uniform(-.063,.059)
            p.sweep(INK if i%4 else WAVE,[(x,y,.053,.026),
                    (x-.018,y,.088,.027),
                    (x-.054,y+.013,.111,.016),
                    (x-.078,y+.016,rng.uniform(.113,.148),.001)],5)
        line(p,[(-.098,.002,-.036),(-.107,.013,-.008),(-.105,.015,.011)],.0025)
        line(p,[(.095,-.008,-.02),(.101,-.022,.014),(.089,-.029,.061)],.002)
        line(p,[(-.097,.005,.098),(-.067,-.011,.114),(-.048,.022,.131)],.003)
    from mathutils import Euler
    rot=Euler((-.025 if ada else -.08,.109 if ada else -.091,-.18 if ada else .18)).to_matrix()
    origin=Vector((-.361,.028,1.52) if ada else (.374,.028,1.664))
    for i in range(start,len(p.vertices)):
        p.vertices[i]=origin + rot @ p.vertices[i]


def scarf(group):
    p=Part("SeaScarf",(-.478,-.06,1.343))
    for i in range(2):
        rows=[]
        for j in range(29):
            u=j/28
            x=-.455-u*(.63-i*.23)
            y=-.083-.071*u-.032*sin(1.2*tau*u)+i*.019
            z=1.347-.112*u-i*.104*u + .044*sin(1.22*tau*u+i*.4)
            w=.041-.025*u*i
            h=.013*cos(tau*u)
            rows.append((x,y,z,w,h))
        prev=None
        for x,y,z,w,h in rows:
            ring=p.verts([(x,y-h,z-w),(x,y-.011,z),(x,y+h,z+w),
                          (x,y+h+.008,z+w),(x,y+.001,z),(x,y-h+.008,z-w)])
            if prev:
                p.connect(prev,ring,SCARF)
            else:
                p.face(ring[::-1],SCARF)
            prev=ring
        p.face(ring,SCARF)
        line(p,[(x,y+h,z+w) for x,y,z,w,h in rows],.0021)
        line(p,[(x,y-h,z-w+.006) for x,y,z,w,h in rows],.002,SCARF)
    p.build(group)


def preview(path):
    scene.world=bpy.data.worlds.new("Evening")
    bg=scene.world.node_tree.nodes["Background"].inputs
    bg["Color"].default_value=(1.,.306,.093,1.)
    bg["Strength"].default_value=1.8
    scene.render.engine="CYCLES"
    scene.cycles.samples=4
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1280
    scene.render.resolution_y=960
    scene.render.resolution_percentage=100
    scene.render.filepath=path
    def place(data,p,target):
        obj=bpy.data.objects.new(data.name,data)
        scene.collection.objects.link(obj)
        obj.location=p
        obj.rotation_euler=(Vector(target)-obj.location).to_track_quat('-Z','Y').to_euler()
        return obj
    for loc,power,color in [((0,3,1.3),240,(1,.23,.062)),((1,-2,2),34,(.15,.28,1))]:
        data=bpy.data.lights.new("Fading sun","AREA")
        data.energy,data.color,data.size=power,color,1.7
        place(data,loc,(0,0,.95))
    camera=bpy.data.cameras.new("Sea")
    camera.lens=60
    scene.camera=place(camera,(0,-4.7,1.11),(-.1,0,.9))
    bpy.ops.render.render(write_still=True)


shore=collection("Last memory")
for ada in (True,False):
    p=Part("SeaAda" if ada else "SeaRen")
    legs(p,ada)
    sleeves(p,ada)
    head(p,ada)
    if ada:
        overcoat(p)
        clasp(p)
    else:
        blouse(p)
    p.build(shore)
scarf(shore)
for area in bpy.context.screen.areas:
    if area.type == 'VIEW_3D':
        space=area.spaces.active
        space.region_3d.view_location=(-.1,0,.875)
        space.region_3d.view_distance=2.97
        space.region_3d.view_rotation=(.7071068,.7071068,0,0)
        space.shading.color_type='MATERIAL'
        space.overlay.show_overlays=False
export(shore,"siblings")
bpy.ops.wm.save_as_mainfile(filepath=str(ART/"shore.blend"),compress=True)
if "--" in sys.argv:
    preview(sys.argv[sys.argv.index("--")+1])
