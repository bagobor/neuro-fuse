"""Build the host of the Oracle with blender -b --factory-startup -P overlord.py."""

import math
import sys
from pathlib import Path

import bpy

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
from ice import BLACK, STEEL, BONE as GOLD, FIBRE as ARC, FIRE, X, Y, Z
from ice import Part, collection, export, materials, scene, side, finish
from mathutils import Vector


def coat(slot, rgb, metal, rough, brightness=0, glow=None):
    # The runtime keys damage and armor loss by the original material names.
    mat = materials[slot]
    mat.diffuse_color = (*rgb, 1)
    nodes = mat.node_tree.nodes.get('Principled BSDF').inputs
    nodes['Base Color'].default_value = (*rgb, 1)
    nodes['Metallic'].default_value = metal
    nodes['Roughness'].default_value = rough
    nodes['Emission Color'].default_value = (*(glow or rgb), 1)
    nodes['Emission Strength'].default_value = brightness


coat(BLACK, (.014,.012,.027), .49,.32)
coat(STEEL, (.124,.044,.033), .74,.31,.1)
coat(GOLD, (.687,.285,.067), .78,.26,.17)
coat(ARC, (.29,.008,.86), .12,.24,2.86,(.37,.024,1))
coat(FIRE, (.99,.048,.004), .05,.27,5.9,(1,.063,.009))
IVORY=finish("ICE / Fossil",(.691,.496,.286),.21,.32,((.693,.217,.071),.117))


def diamond(p, mat, x, y, z, w, h, relief=.01):
    p.scale(mat, [(x,y,z+h),(x+w,y,z),(x,y,z-h),(x-w,y,z)], relief, .042)



# Every joint remains a root with its pivot in the bind pose.
def plate_mesh(group):
    import bmesh
    for obj in group.objects:
        mesh=obj.data
        bm=bmesh.new()
        bm.from_mesh(mesh)
        bm.normal_update()
        # Leave the chain links, luminous grooves and filigree sharp.
        edges=[e for e in bm.edges if e.is_manifold and e.calc_length()>.046
               and e.calc_face_angle(0.)>.6
               and all(face.material_index in (BLACK,STEEL,GOLD,IVORY)
                       and face.calc_area()>.00049 for face in e.link_faces)]
        if edges:
            bmesh.ops.bevel(bm,geom=edges,offset=.0024,segments=1,
                            affect='EDGES',clamp_overlap=True,profile=.5)
        bm.normal_update()
        for f in bm.faces:
            f.smooth=True
        for e in bm.edges:
            e.smooth=e.calc_face_angle(0.)<1.28
        bm.to_mesh(mesh)
        bm.free()
        if mesh.validate(verbose=True):
            raise ValueError('Malformed surface in '+obj.name)
        mesh.update()
        modifier=obj.modifiers.new("Forged facets",'WEIGHTED_NORMAL')
        modifier.keep_sharp=True
        modifier.weight=50
        bpy.context.view_layer.objects.active=obj
        bpy.ops.object.modifier_apply(modifier=modifier.name)


def loop(p,mat,center,a,b,width,n=14,segments=5):
    """Closed ring with a flattened or oval profile in any plane."""
    a,b,c=Vector(a),Vector(b),Vector(center)
    normal=a.cross(b).normalized()
    rings=[]
    for i in range(n):
        t=math.tau*i/n
        q=c+a*math.cos(t)+b*math.sin(t)
        axis=(a*math.sin(t)-b*math.cos(t)).cross(normal).normalized()
        rings.append(p.verts([q+width*(axis*math.cos(j*math.tau/segments)
                                     +normal*math.sin(j*math.tau/segments)) for j in range(segments)]))
    for i,r in enumerate(rings): p.connect(rings[i-1],r,mat)


def jewelry(p,mat,lo,hi,bend,count):
    a,b=Vector(lo),Vector(hi)
    bend=Vector(bend)
    def position(t):
        return a.lerp(b,t)+bend*(4*t*(1-t))
    for i in range(count):
        u=i/count
        v=(i+1)/count
        s=position(u)
        e=position(v)
        d=(e-s).normalized()
        turn=(d.cross(Y)).normalized()
        w=turn*.91+Y*.415 if i%2 else turn*(-.22)+Y*.978
        r=(e-s).length
        loop(p,mat,(s+e)/2,d*(r*.71),w*(r*.413),r*.127,8,4)


def strip(p,mat,w,*path):
    p.sweep(mat,[(*pt,w) for pt in path],5)


def thorn(p,mat,w,*path):
    p.sweep(mat,[(*pt,max(.00062,w*(1.-j/(len(path)-1))**.77)) for j,pt in enumerate(path)],7)


def jewel(p,x,y,z,r,glow=FIRE):
    loop(p,GOLD,(x,y,z),X*r,Z*r,r*.21,10,4)
    p.sweep(glow,[(x,y+.012,z,r*.88),(x,y-r*.33,z,r*.71),(x,y-r*.57,z,r*.19)],8)


def reliquary(p):
    # A suspended eye at the heart of a mechanical orrery.
    c=Vector((0,-.354,1.399))
    for m,r,w,y in [(IVORY,.181,.008,.014),(GOLD,.16,.014,-.006),
                     (BLACK,.142,.012,-.019),(ARC,.132,.004,-.031)]:
        loop(p,m,c+Y*y,X*r,Z*r,w,40,5)
    for i in range(18):
        t=math.tau*i/18
        axis=X*math.sin(t)+Z*math.cos(t)
        tang=X*math.cos(t)-Z*math.sin(t)
        a=c+axis*.171
        b=c+axis*.199
        p.scale(GOLD if i%3 else IVORY,[a-Y*.019-tang*.019,b-Y*.013,
                  a-Y*.019+tang*.019,a-axis*.021-Y*.03],.008,.026)
    p.sweep(BLACK,[(0,-.343,1.399,.145),(0,-.395,1.399,.127),
                   (0,-.419,1.399,.097)],18)
    p.scale(FIRE,[(-.125,-.411,1.399),(-.078,-.435,1.446),
                  (0,-.451,1.474),(.078,-.435,1.446),(.125,-.411,1.399),
                  (.078,-.435,1.352),(0,-.451,1.324),(-.078,-.435,1.352)],
            .012,.027,(0,-.461,1.399))
    for s in (1,-1):
        thorn(p,IVORY,.012,(-.116*s,-.425,1.408),(-.064*s,-.455,1.48),
              (.014*s,-.468,1.486),(.10*s,-.431,1.447),(.144*s,-.401,1.412))
    diamond(p,BLACK,0,-.472,1.4,.043,.081,.013)
    diamond(p,ARC,0,-.49,1.399,.012,.052,.003)
    for s in (-1,1):
        p.mirror=s
        # An engraved line sweeps around each rib.
        for i in range(4):
            path=[]
            for j in range(10):
                t=j/9.
                path.append((.183+.19*t,-.367+.071*t-.016*math.sin(t*math.pi),
                             1.492+i*.024+.028*t+.115*t*t,.0031))
            p.sweep(GOLD if i%2 else STEEL,path,5)
        jewelry(p,GOLD,(.15,-.341,1.49),(.408,-.304,1.659),(0,-.039,-.084),9)
        jewelry(p,STEEL,(.094,-.231,1.06),(.341,-.132,.953),(.016,-.12,-.163),11)
        for i in range(4):
            x=.044+.047*i
            z=1.082+.024*i
            jewel(p,x,-.2+.014*i,z,.011,ARC)
        for i in range(4):
            x=.063+.047*i
            z=.86-.027*i
            p.scale(BLACK,[(x-.042,-.166,z+.128),(x+.026,-.169,z+.135),
                           (x+.073,-.082,z-.195),(x+.032,-.119,z-.25)],.041,.056)
            thorn(p,STEEL,.007,(x,-.194,z+.065),(x+.026,-.174,z-.081),
                  (x+.033,-.123,z-.221))
    p.mirror=1


def diadem(group):
    p=Part("IceCrown",(0,.275,1.548))
    c=Vector((0,.275,1.548))
    for r,w,mat,y in [(.712,.024,BLACK,.0),(.713,.009,ARC,-.024),(.761,.013,GOLD,-.01),
                      (.836,.009,STEEL,.0),(.891,.0054,FIRE,.0),(.924,.012,GOLD,.033)]:
        loop(p,mat,c+Y*y,X*r,Z*r,w,72,5)
    for i in range(24):
        t=i*math.tau/24
        radial=X*math.sin(t)+Z*math.cos(t)
        tangent=X*math.cos(t)-Z*math.sin(t)
        def at(r,d,y):
            return c+radial*r+tangent*d+Y*y
        h=1.01+.135*(i%2==0)+.049*(i%6==0)
        p.scale(STEEL,[at(.65,0,-.03),at(.748,-.052,-.044),at(.886,-.039,-.033),
                       at(h,.0,.012),at(.888,.045,-.053),at(.742,.05,-.052)],.02,.053)
        p.scale(GOLD,[at(.704,0,-.078),at(.755,-.027,-.063),
                      at(h-.021,.0,-.026),at(.759,.025,-.07)],.011,.046)
        p.scale(FIRE if i%2 else ARC,[at(.731,0,-.089),at(.886,-.022,-.127),
                                      at(h-.027,0,-.077),at(.882,.022,-.125)],.005,.01)
        for j in (-1,1):
            a=at(.757,j*.055,-.014)
            b=at(.832,j*.066,-.019)
            thorn(p,GOLD,.009,a,b,at(.857,j*.089,.002))
        if i%3==0:
            jewel(p,*at(.694,0,-.071),.017)
        if i%2==0:
            for side_sign in (-1,1):
                thorn(p,IVORY,.016,at(.866,.037*side_sign,-.055),
                      at(.956,.051*side_sign,-.039),at(1.032,.028*side_sign,-.021))
        loop(p,STEEL,at(.925,0.,-.097),radial*.047,tangent*.034,.006,10,4)
    p.build(group)


def face(p):
    for s in (1,-1):
        p.mirror=s
        # A second set of recessed eyes and narrow vertical pupils.
        p.scale(BLACK,[(.021,-.578,1.838),(.083,-.596,1.878),(.178,-.535,1.889),
                       (.139,-.555,1.793),(.038,-.582,1.795)],.016,.044)
        p.scale(ARC,[(.025,-.601,1.836),(.104,-.609,1.862),(.149,-.563,1.864),
                     (.109,-.612,1.815),(.054,-.606,1.812)],.012,.043)
        diamond(p,BLACK,.078,-.623,1.835,.007,.036,.004)
        p.scale(BLACK,[(.107,-.583,1.793),(.179,-.541,1.841),(.146,-.57,1.779),
                      (.086,-.605,1.772)],.008,.039)
        p.scale(FIRE,[(.106,-.604,1.785),(.16,-.571,1.822),(.132,-.598,1.779),
                       (.09,-.618,1.774)],.005,.03)
        thorn(p,IVORY,.026,(.018,-.594,1.858),(.071,-.625,1.9),
              (.149,-.571,1.935),(.232,-.501,1.969),(.284,-.444,2.031))
        for i in range(4):
            dx=.018*i
            dy=.015*i
            thorn(p,STEEL,.008,(.091+dx,-.579+dy,1.952),
                   (.121+dx,-.557+dy,1.983),(.142+dx,-.538+dy,2.013))
        p.scale(IVORY,[(.021,-.615,1.802),(.076,-.61,1.784),(.145,-.566,1.757),
                       (.109,-.592,1.691),(.066,-.628,1.726),(.026,-.634,1.761)],.013,.065)
        for i in range(5):
            x=.01+.021*i
            y=-.636+.022*(i/4)**2
            z=1.752-.022*(i/4)
            tip=1.673-.022*(i%2)-.067*(i==4)
            p.sweep(IVORY,[(x,y+.017,z+.013,.013), (x,y,z-.004,.013),
                          (x+.004,y-.012,z-.023,.012),
                          (x+.003,y-.019,tip+.016,.006),(x-.003,y-.014,tip,.0007)],7)
            if i!=4:
                thorn(p,FIRE,.007,(x,y-.017,z-.017),(x+.005,y-.025,z-.031),
                      (x+.002,y-.023,tip+.014))
        # Jaw hinge and thin hanging votive seals.
        jewel(p,.166,-.555,1.733,.022)
        loop(p,GOLD,(.193,-.478,1.688),X*.048,Z*.078,.007)
        jewelry(p,STEEL,(.208,-.47,1.634),(.201,-.49,1.516),(.016,-.029,0.),5)
        diamond(p,GOLD,.201,-.506,1.501,.018,.054,.007)
        diamond(p,FIRE,.201,-.518,1.503,.006,.026,.005)
        for i in range(3):
            x=.235+.038*i
            z=1.966+.026*i
            loop(p,GOLD,(x,-.274,z),Y*(.091-.006*i),
                 Vector((-.044,0,.062)),.006,12,5)
        thorn(p,STEEL,.066,(.127,-.411,1.819),(.235,-.407,1.773),
              (.3,-.363,1.838),(.384,-.305,1.932))
        thorn(p,GOLD,.013,(.151,-.463,1.852),(.222,-.463,1.814),(.292,-.408,1.86))
    p.mirror=1
    diamond(p,IVORY,0,-.619,1.792,.031,.067,.023)
    for j in range(3):
        t=.051+j*.013
        loop(p,STEEL if j!=1 else GOLD,(0,-.588+j*.006,2.046),X*t,Z*(t*1.66),.0035)


def jaw(group):
    p=Part("IceJaw",(0,-.375,1.754))
    p.sweep(BLACK,[(0,-.484,1.532,.031,.05),(0,-.537,1.564,.105,.084),
                   (0,-.572,1.599,.126,.061)],12)
    p.sweep(ARC,[(0,-.496,1.599,.098,.084),(0,-.524,1.626,.088,.064)],10)
    p.scale(STEEL,[(-.084,-.603,1.576),(0,-.629,1.594),
                   (.084,-.603,1.576),(0,-.591,1.486)],.036,.1)
    diamond(p,FIRE,0,-.663,1.549,.013,.037,.005)
    for s in (-1,1):
        p.mirror=s
        p.sweep(GOLD,[(.015,-.601,1.56,.028),(.089,-.564,1.58,.047),
                       (.129,-.497,1.633,.047),(.13,-.39,1.743,.037)],8)
        thorn(p,IVORY,.031,(.072,-.585,1.556),(.117,-.586,1.593),
              (.129,-.599,1.645),(.136,-.607,1.708))
        for i in range(4):
            x=.012+.022*i
            y=-.61+.017*i/4
            thorn(p,IVORY,.014,(x,y,1.573),(x,y-.021,1.596),
                  (x-.002,y-.028,1.631+.012*(i%2)))
    p.build(group)


def elbows(p):
    # Motion sleeves cover the bend between the upper plate and the gauntlet.
    p.sweep(BLACK,[(.676,.073,1.121,.062),(.668,.105,1.219,.113),
                   (.661,.111,1.301,.078)],10)
    for r,x in [(.084,.786),(.053,.8),(.028,.805)]:
        loop(p,GOLD if r>.06 else ARC,(x,.112,1.235),Y*r,Z*r,.008,14)
    for i in range(4):
        t=i/3.
        x=.695+.025*t
        y=-.09-.228*t
        z=1.095-.226*t
        axis=Vector((0,-.79,.64))
        loop(p,STEEL if i%2 else GOLD,(x,y,z),X*(.158-.018*t),axis*(.152-.014*t),.009,16)
    for i in (0,1):
        v=i*.068
        thorn(p,STEEL,.051,(.811-v*.41,-.143-v,1.118-v),
              (.928-.009*i,-.082-v,1.158-v),(.971,-.038-v,1.259-v),
              (.967,.024-v,1.363-v))
        thorn(p,GOLD,.014,(.854,-.179-v,1.138-v),(.945,-.127-v,1.196-v),
              (.967,-.057-v,1.276-v))
    jewelry(p,GOLD,(.842,-.143,1.153),(.807,-.402,.802),(.114,-.086,.0),11)
    diamond(p,STEEL,.731,-.414,1.019,.045,.113)
    diamond(p,ARC,.731,-.436,1.026,.013,.076)


def hand(p):
    for i in range(4):
        t=i-1.5
        x=.581+.071*i
        dx=t*.033
        z=.46
        loop(p,STEEL,(x+dx*.47,-.579,.566),X*.046,
             Vector((0,.03,-.032)),.008,10,4)
        p.sweep(BLACK,[(x-.014,-.556,.64,.028),(x+dx*.21,-.615,.598,.032),
                       (x+dx-.003,-.69,.5,.029)],6)
        thorn(p,IVORY,.014,(x+dx*.22,-.644,.593),(x+dx-.006,-.712,.515),
              (x+dx-.008,-.716,.489))
        jewel(p,x+dx*.22,-.642,.585,.011,ARC)
        thorn(p,STEEL,.013,(x+dx+.012,-.729,z), (x+dx-.022,-.781,.375),
              (x+dx-.102,-.82,.293+.032*abs(i-1)))
        for j in range(2):
            v=j*.051
            a=x-.01+t*.013*j
            strip(p,STEEL,.006,(a-.027,-.553-v,.702-v),
                  (a,-.58-v,.674-v),(a+.026,-.548-v,.689-v))
    loop(p,GOLD,(.722,-.438,.714),X*.106,Vector((0,.092,-.068)),.014,16,5)
    p.scale(BLACK,[(.597,-.557,.681),(.717,-.57,.768),
                  (.832,-.522,.684),(.718,-.625,.613)],.037,.111)
    diamond(p,GOLD,.718,-.634,.678,.072,.071,.014)
    diamond(p,BLACK,.718,-.654,.678,.038,.04,.011)
    jewel(p,.718,-.667,.678,.019,FIRE)


def rear(group,s):
    p=Part("IceRear"+side(s),(s*.414,.198,1.617))
    p.mirror=s
    # These two additional hands hold a miniature image of the sun.
    p.sweep(BLACK,[(.396,.201,1.611,.117),(.568,.247,1.398,.109),
                   (.731,.155,1.252,.089),(.872,.129,1.303,.093),
                   (.94,.073,1.441,.081),(.978,.067,1.659,.047)],10)
    p.sweep(STEEL,[(.752,.152,1.254,.093),(.872,.13,1.29,.106),
                   (.971,.088,1.481,.083),(.987,.04,1.639,.049)],9)
    thorn(p,GOLD,.027,(.745,.052,1.236),(.901,.015,1.315),
          (.951,-.013,1.484),(.984,-.041,1.638))
    thorn(p,ARC,.016,(.793,.038,1.228),(.927,.042,1.302),(.997,-.004,1.498))
    for j in range(3):
        loop(p,STEEL if j==0 else GOLD,(.984,.043,1.613+.025*j),
             X*(.075-.009*j),Y*(.071-.008*j),.009,13)
    p.sweep(BLACK,[(.985,.045,1.634,.057),(.985,-.035,1.731,.078),
                   (.977,-.092,1.784,.102,.054)],10)
    for i in range(4):
        u=i-1.5
        x=.98+.045*u
        p.sweep(STEEL,[(x,-.08,1.746,.024),(x+.026*u,-.097,1.814,.026),
                      (x+.044*u,-.116,1.918,.021)],8)
        thorn(p,GOLD,.023,(x+.044*u,-.116,1.918),
              (x+.034*u,-.152,1.984),(x+.015*u,-.203,2.023),
              (x+.005*u,-.253,2.014))
        jewel(p,x+.026*u,-.13,1.821,.013)
    thorn(p,GOLD,.037,(.943,-.02,1.733),(.864,-.077,1.797),
          (.836,-.168,1.846),(.863,-.213,1.9))
    diamond(p,GOLD,.978,-.155,1.769,.063,.075)
    diamond(p,ARC,.978,-.175,1.769,.034,.051)
    jewel(p,.992,-.214,1.92,.057,FIRE)
    loop(p,GOLD,(.992,-.215,1.92),Vector((.079,.028,.043)),
         Vector((-.034,.043,.055)),.005,19)
    p.build(group)


def sabatons(p):
    for x in [.251,.336,.421]:
        p.sweep(STEEL,[(x,-.112,.103,.049),(x,-.177,.128,.047),
                       (x,-.238,.078,.044)],6)
        strip(p,GOLD,.008,(x-.034,-.192,.151),(x,-.216,.165),(x+.036,-.209,.151))
        p.scale(BLACK,[(x,-.221,.154),(x+.034,-.253,.116),
                      (x,-.276,.074),(x-.034,-.253,.116)],.014,.036)
        diamond(p,ARC,x,-.265,.12,.009,.017,.005)
    for j in range(3):
        loop(p,GOLD if j==1 else STEEL,(.332,.002,.136+j*.018),X*.099,Y*.11,.008,14)


def greaves(p):
    for i in range(3):
        t=i/2
        x=.318+.009*t
        y=-.153+.136*t
        z=.528-.237*t
        loop(p,STEEL,(x,y,z),X*(.133-.019*t),Y*(.126-.013*t),.016,17)
    thorn(p,GOLD,.018,(.425,-.24,.58),(.402,-.19,.469),
          (.382,-.147,.34),(.358,-.16,.199))
    thorn(p,STEEL,.046,(.374,.053,.461),(.402,.122,.517),
          (.411,.242,.651))
    for i in range(4):
        x=.272+i*.029
        f=abs(1.5-i)
        jewel(p,x,-.338+.016*f,.553-.028*f,.009)


def torso(group):
    p=Part("IceBody",(0,.06,1.05))
    p.sweep(BLACK, [(0,.04,.91,.167,.131),(0,.031,1.068,.243,.183),
                    (0,.029,1.227,.181,.156),(0,.018,1.37,.32,.222),
                    (0,0,1.586,.446,.26),(0,.006,1.729,.462,.222),
                    (0,.062,1.846,.211,.177)],12)
    p.sweep(STEEL,[(0,.039,1.644,.187),(0,-.133,1.785,.176),
                   (0,-.321,1.842,.148)],9)
    for i in range(7):
        z=1.015+.109*i
        p.sweep(STEEL,[(0,.152,z,.087),(0,.244,z+.047,.094,.042),
                       (0,.405,z+.176,.005)],6)
    p.sweep(STEEL,[(0,-.183,1.399,.178),(0,-.261,1.399,.195),
                   (0,-.342,1.399,.172)],12)
    reliquary(p)
    for s in (1,-1):
        p.mirror=s
        for i in range(3):
            z=1.047+.064*i
            p.scale(STEEL,[(.004,-.182,z),(.148,-.126,z+.094),(.201,-.048,z+.116),
                           (.139,-.106,z+.019),(.008,-.177,z-.048)],.042,.075)
            p.sweep(ARC,[(.013,-.195,z-.021,.003),(.074,-.184,z+.004,.009),
                         (.164,-.139,z+.071,.002)],4)
        p.scale(GOLD,[(.017,-.174,1.043),(.156,-.143,1.136),(.298,-.061,1.166),
                      (.234,-.089,1.051),(.041,-.191,.993)],.029,.087)
        p.scale(BLACK,[(.139,-.147,1.038),(.283,-.07,1.147),(.399,-.005,.907),
                       (.388,.002,.739),(.273,-.139,.898)],.071,.116)
        p.sweep(GOLD,[(.226,-.139,1.068,.022),(.303,-.143,.952,.038),
                      (.386,-.055,.764,.003)],5)
        p.scale(STEEL,[(.029,-.26,1.63),(.263,-.232,1.75),(.408,-.19,1.731),
                       (.442,-.178,1.502),(.216,-.273,1.386)],.106,.213,
                (.236,-.348,1.576))
        p.scale(BLACK,[(.056,-.294,1.602),(.244,-.298,1.693),(.431,-.214,1.723),
                       (.376,-.256,1.562),(.204,-.328,1.474)],.079,.14,
                (.24,-.395,1.582))
        p.sweep(GOLD,[(.083,-.316,1.596,.007),(.241,-.374,1.644,.024),
                      (.375,-.279,1.704,.033),(.499,-.132,1.845,.001)],6)
        for i in range(3):
            z=1.379+.066*i
            p.sweep(ARC if i!=1 else GOLD,
                    [(.176,-.319,z-.029,.006),(.267,-.297,z-.006,.018),
                     (.381,-.227,z+.058,.01),(.429,-.131,z+.134,.003)],5)
        for i in range(4):
            x=.12+.048*i
            p.sweep(BLACK,[(x,.145,1.399,.038),(x+.11,.243,1.036,.034),
                           (x+.178,.286,.815,.027),(x+.267,.18,.644,.023),
                           (x+.237,.091,.466+.042*i,.016),(x+.174,.051,.28+.091*i,.003)],6)
            p.sweep(ARC,[(x+.245,.216,.703,.007),(x+.275,.151,.61,.012),
                         (x+.249,.1,.521+.029*i,.002)],4)
    p.mirror=1
    diamond(p,STEEL,0,-.212,.909,.143,.221,.054)
    diamond(p,GOLD,0,-.267,.928,.067,.139)
    diamond(p,ARC,0,-.284,.931,.024,.091)
    p.build(group)


def mask(group):
    p=Part("IceHead",(0,-.266,1.823))
    p.sweep(BLACK,[(0,-.414,1.671,.114,.101),(0,-.413,1.753,.174,.152),
                   (0,-.394,1.882,.202,.177),(0,-.357,2.03,.171,.143),
                   (0,-.298,2.107,.102,.121)],12)
    for s in (1,-1):
        p.mirror=s
        # Forward-flaring horns each have a fissured orange edge.
        p.sweep(STEEL,[(.119,-.302,1.877,.105),(.224,-.276,1.954,.083),
                       (.347,-.269,2.046,.066),(.398,-.287,2.168,.047),
                       (.381,-.337,2.272,.022),(.331,-.399,2.34,.001)],7)
        p.sweep(FIRE,[(.157,-.403,1.92,.015),(.23,-.37,1.976,.035),
                      (.342,-.339,2.063,.033),(.394,-.337,2.169,.028),
                      (.373,-.371,2.272,.018),(.331,-.398,2.34,.002)],6)
        p.sweep(GOLD,[(.134,-.356,1.972,.033),(.227,-.318,2.066,.043),
                      (.262,-.353,2.152,.022),(.236,-.38,2.252,.003)],6)
        p.sweep(BLACK,[(.071,-.348,2.046,.062),(.108,-.349,2.146,.041),
                       (.122,-.385,2.29,.004)],5)
        p.sweep(ARC,[(.067,-.416,2.05,.011),(.113,-.392,2.156,.012),
                     (.12,-.386,2.267,.002)],5)
        p.scale(GOLD,[(.009,-.584,1.857),(.057,-.57,1.958),
                      (.195,-.481,2.014),(.234,-.438,1.955),
                      (.132,-.558,1.897)],.052,.092,(.09,-.603,1.939))
        p.scale(GOLD,[(.03,-.579,1.78),(.124,-.573,1.788),
                      (.208,-.5,1.866),(.181,-.514,1.745),
                      (.116,-.552,1.702),(.09,-.572,1.618)],.027,.053,
                (.103,-.598,1.751))
        p.scale(STEEL,[(.014,-.57,1.956),(.124,-.54,1.982),
                       (.195,-.439,2.072),(.089,-.393,2.112),
                       (.014,-.473,2.179)],.041,.14)
    p.mirror=1
    diamond(p,GOLD,0,-.569,2.019,.109,.2,.034)
    diamond(p,BLACK,0,-.613,2.014,.088,.163,.021)
    diamond(p,FIRE,0,-.642,2.014,.064,.127,.011)
    diamond(p,BLACK,0,-.661,2.014,.017,.082)
    face(p)
    p.build(group)


def arms(group,s):
    p=Part("IceArm"+side(s),(s*.461,-.018,1.696))
    p.mirror=s
    p.sweep(BLACK,[(.391,.011,1.702,.167),(.539,-.013,1.646,.193),
                   (.588,.039,1.414,.144),(.65,.087,1.234,.11)],9)
    p.scale(STEEL,[(.287,-.101,1.725),(.346,.013,1.891),(.55,.034,2.009),
                   (.718,-.006,1.851),(.779,-.03,1.552),(.624,-.134,1.452),
                   (.438,-.188,1.58)],.164,.237,(.529,-.294,1.739))
    p.scale(BLACK,[(.349,-.189,1.723),(.498,-.201,1.905),(.679,-.139,1.809),
                   (.726,-.168,1.612),(.554,-.223,1.531)],.107,.105,
            (.536,-.336,1.749))
    p.scale(GOLD,[(.351,-.202,1.736),(.463,-.242,1.9),(.614,-.171,1.963),
                  (.69,-.166,1.808),(.492,-.304,1.815)],.037,.112)
    p.sweep(GOLD,[(.401,-.257,1.658,.014),(.53,-.292,1.555,.029),
                  (.677,-.203,1.545,.023),(.769,-.111,1.658,.003)],5)
    diamond(p,STEEL,.561,-.345,1.727,.104,.14,.018)
    diamond(p,ARC,.561,-.37,1.727,.064,.091,.013)
    diamond(p,BLACK,.561,-.394,1.727,.019,.055,.007)
    for i in range(2):
        x=.399+.121*i
        p.sweep(STEEL,[(x,.064,1.759,.077),(x+.088,.098,1.915,.057),
                       (x+.133,.125,2.091-.037*i,.003)],5)
        p.sweep(GOLD,[(x+.061,.025,1.89,.021),(x+.136,.124,2.091-.037*i,.002)],5)
    for i in range(3):
        x=.482+.046*i
        p.sweep(ARC if i==1 else STEEL,[(x,-.147,1.541,.022),
                (x+.058,-.105,1.393,.021),(x+.111,-.022,1.218,.012)],5)
    for i in range(4):
        x=.465+.048*i
        z=1.8-.078*abs(i-1.66)
        jewel(p,x,-.319+.022*abs(i-1.83),z+.075,.013)
        thorn(p,GOLD,.012,(x,-.184,1.569),(x+.052,-.139,1.452),
              (x+.091,-.093,1.336))
    jewelry(p,GOLD,(.452,-.242,1.862),(.679,-.189,1.792),(.031,-.106,-.22),11)
    p.build(group)
    p=Part("IceForearm"+side(s),(s*.668,.113,1.236))
    p.mirror=s
    elbows(p)
    p.sweep(STEEL,[(.651,.079,1.273,.124),(.701,-.076,1.104,.152),
                   (.725,-.286,.883,.129),(.713,-.416,.716,.091)],8)
    p.scale(BLACK,[(.598,-.057,1.183),(.741,-.064,1.334),(.871,-.095,1.179),
                   (.821,-.368,.86),(.723,-.492,.657),(.617,-.328,.89)],
            .138,.155,(.733,-.41,1.014))
    p.sweep(GOLD,[(.718,-.13,1.254,.041),(.733,-.354,1.074,.063),
                  (.754,-.459,.89,.033),(.723,-.498,.68,.004)],5)
    p.sweep(ARC,[(.655,-.188,1.163,.009),(.627,-.298,1.07,.022),
                 (.678,-.424,.913,.016),(.682,-.471,.808,.003)],5)
    p.build(group)
    p=Part("IceClaw"+side(s),(s*.732,-.366,.737))
    p.mirror=s
    hand(p)
    p.sweep(BLACK,[(.73,-.397,.772,.091),(.723,-.483,.672,.111),
                   (.692,-.537,.578,.131,.085)],8)
    for i in range(4):
        x=.581+.071*i
        d=(i-1.5)*.033
        p.sweep(STEEL,[(x,-.517,.613,.043),(x+d,-.633,.527,.039),
                       (x+d,-.697,.46,.031)],6)
        p.sweep(GOLD,[(x+d,-.696,.471,.033),(x+d-.027,-.748,.381,.027),
                      (x+d-.113,-.823,.282+.032*abs(i-1),.002)],5)
        p.sweep(FIRE,[(x+d,-.677,.491,.037),(x+d,-.701,.461,.035)],6)
    p.sweep(GOLD,[(.634,-.489,.692,.046),(.531,-.565,.592,.041),
                  (.516,-.636,.519,.018),(.559,-.727,.485,.003)],6)
    p.build(group)


def legs(group,s):
    p=Part("IceLeg"+side(s),(s*.152,.048,1.002))
    p.mirror=s
    p.sweep(BLACK,[(.133,.061,1.019,.131),(.224,-.001,.946,.166),
                   (.267,-.139,.755,.151),(.31,-.188,.644,.121)],9)
    p.scale(STEEL,[(.129,-.132,.98),(.234,-.147,1.023),(.375,-.135,.879),
                   (.354,-.247,.716),(.188,-.247,.753)],.081,.094)
    p.sweep(ARC,[(.119,-.162,.927,.009),(.158,-.239,.824,.019),
                 (.238,-.276,.731,.006)],6)
    for i in range(3):
        x=.196+.046*i
        thorn(p,GOLD,.007,(x,-.217,.941),(x+.031,-.243,.861),(x+.045,-.284,.782))
    p.build(group)
    p=Part("IceShin"+side(s),(s*.315,-.204,.658))
    p.mirror=s
    greaves(p)
    p.sweep(BLACK,[(.316,-.151,.677,.104),(.334,-.098,.53,.139),
                   (.337,.034,.37,.104),(.328,.048,.215,.077),
                   (.324,-.049,.123,.108)],8)
    p.scale(STEEL,[(.22,-.261,.648),(.396,-.254,.684),(.452,-.141,.457),
                   (.393,-.074,.172),(.318,-.191,.084),(.228,-.121,.31)],.069,.091)
    p.scale(GOLD,[(.187,-.241,.663),(.292,-.276,.793),(.434,-.226,.659),
                  (.364,-.327,.553),(.322,-.274,.409)],.061,.101,(.308,-.379,.636))
    diamond(p,BLACK,.313,-.382,.649,.061,.082)
    diamond(p,ARC,.313,-.399,.649,.036,.06)
    diamond(p,FIRE,.313,-.413,.649,.012,.033)
    p.sweep(ARC,[(.344,-.242,.481,.011),(.379,-.211,.368,.019),
                 (.331,-.199,.201,.003)],6)
    p.build(group)
    p=Part("IceFoot"+side(s),(s*.321,.039,.164))
    p.mirror=s
    sabatons(p)
    p.sweep(BLACK,[(.33,.079,.089,.097,.082),(.34,-.054,.109,.136,.092),
                   (.338,-.241,.058,.143,.049)],9)
    for i in range(3):
        x=.248+.086*i
        p.sweep(GOLD,[(x,-.168,.079,.054), (x,-.258,.067,.049),
                      (x+.039*(i-1),-.395+.043*abs(i-1),.004,.003)],6)
    p.build(group)


def preview(path):
    def orient(obj):
        obj.rotation_euler=(Vector((0,0,1.183))-obj.location).to_track_quat('-Z','Y').to_euler()

    for name,xyz,rgb,power,size in [
        ('Sky',(-2,-4,5),(.67,.84,1),320,3.1),
        ('Rim',(2,1,2.5),(1,.122,.011),215,1.9),
        ('Thunder',(-2,1,1.5),(.36,.029,1),156,1.7)]:
        data=bpy.data.lights.new(name,'AREA')
        data.energy,data.color,data.shape,data.size=power,rgb,'DISK',size
        obj=bpy.data.objects.new(name,data)
        scene.collection.objects.link(obj)
        obj.location=xyz
        orient(obj)
    scene.world = bpy.data.worlds.new("Sanctum")
    scene.world.node_tree.nodes.get("Background").inputs["Color"].default_value=(.011,.012,.036,1)
    scene.render.engine='CYCLES'
    scene.cycles.samples=4
    scene.cycles.use_denoising=True
    scene.render.resolution_x=900
    scene.render.resolution_y=1080
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG'
    scene.render.filepath=path
    cam=bpy.data.cameras.new("Shot")
    cam.lens=55
    scene.camera=bpy.data.objects.new("Shot",cam)
    scene.collection.objects.link(scene.camera)
    scene.camera.location=(.23,-4.98,1.29)
    orient(scene.camera)
    bpy.ops.render.render(write_still=True)
    scene.camera.location=(.371,-2.141,1.669)
    scene.camera.rotation_euler=(Vector((0,-.25,1.786))-scene.camera.location).to_track_quat('-Z','Y').to_euler()
    scene.render.filepath=str(Path(path).with_name("mask.png"))
    scene.render.resolution_x=1024
    scene.render.resolution_y=956
    bpy.ops.render.render(write_still=True)


host=collection("Overlord")
torso(host)
diadem(host)
mask(host)
jaw(host)
for sign in (1,-1):
    arms(host,sign)
    legs(host,sign)
    rear(host,sign)
plate_mesh(host)
print("Tri count",sum(len(p.vertices)-2 for obj in host.objects for p in obj.data.polygons))
export(host,"overlord")
for area in bpy.context.screen.areas:
    if area.type=='VIEW_3D':
        space=area.spaces.active
        space.region_3d.view_location=(0,0,1.18)
        space.region_3d.view_distance=3.53
        space.region_3d.view_rotation=(.7071068,.7071068,0,0)
        space.shading.color_type='MATERIAL'
        space.overlay.show_overlays=False
bpy.ops.wm.save_as_mainfile(filepath=str(ART/"overlord.blend"),compress=True)
if "--" in sys.argv:
    preview(sys.argv[sys.argv.index("--")+1])
