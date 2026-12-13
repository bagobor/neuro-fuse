"""Rebuild the cove and gull with blender -b --factory-startup -P art/cove.py."""

from math import cos, sin, tau, radians
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
from ice import Part, collection, export, finish, materials, scene, X, Y, Z

materials.clear()
rng = Random(3216)
pick, uniform = rng.choice, rng.uniform


def paint(name, rgb, rough=.86, light=.095, metal=0.):
    return finish("Cove / " + name, rgb, metal, rough, (rgb, light))


INK = paint("Basalt", (.022,.019,.047))
SHADE = paint("Deep slate", (.051,.036,.071))
SLATE = paint("Blue slate", (.093,.068,.103))
RUST = paint("Oxide", (.204,.078,.058))
ROSE = paint("Dry granite", (.258,.143,.133))
SILT = paint("Shale", (.141,.092,.126))
FLINT = paint("Blue flint", (.066,.083,.108), .29)
GREY = paint("Pumice", (.285,.245,.251))
OCHRE = paint("Lichen", (.264,.168,.035))
BARK = paint("Cedar", (.127,.055,.036))
CEDAR = paint("Salt cedar", (.339,.194,.125))
SAGE = paint("Marram", (.092,.089,.042))
OAT = paint("Sea oats", (.433,.229,.089), light=.18)
CHALK = paint("Whitewash", (.774,.667,.503), .76,.15)
CREAM = paint("Alabaster", (.97,.815,.61), .64,.13)
STRIPE = paint("Vermilion", (.487,.043,.018), .74,.12)
IRON = paint("Wrought iron", (.038,.028,.037), .57,.1,.48)
PATINA = paint("Patinated copper", (.043,.102,.113), .38,.12,.54)
BRASS = paint("Brass", (.46,.207,.05), .38,.18,.67)
WINDOW = finish("Cove / Lamps", (.54,.169,.019), .08,.3, ((1.,.209,.039),1.3))
LAMP = finish("Cove / Fresnel", (.91,.342,.062), .02,.16, ((1.,.482,.118),9.5))
FEATHER = paint("Feather", (.652,.655,.722), .74,.19)
SNOW = paint("Down", (.95,.88,.826), .78,.18)
WING = paint("Wing shadow", (.294,.332,.414), .71,.17)
BEAK = paint("Bill", (.972,.383,.027), .48,.26)
STONE = [SHADE,SHADE,SLATE,SILT,INK]


def ledge(p,x,y,z,a,b,h,mat=None,tilt=0.,steps=7):
    """Carve an irregular outcrop from successive offset rings."""
    mat = pick(STONE) if mat is None else mat
    ang = uniform(0,tau)
    ox,oy = uniform(-.29,.29),uniform(-.2,.2)
    shape = [uniform(.81,1.12) for _ in range(steps)]
    last = None
    for j,(r,t) in enumerate(((.75,-.58),(1.,-.215),(.91,.243),(.64,.501))):
        section = []
        for i in range(steps):
            theta = ang + tau*(i + uniform(-.074,.074))/steps
            u = cos(theta)*r*shape[i] + t*ox
            v = sin(theta)*r*shape[i] + t*oy
            section.append((x+a*u,y+b*v,z+ h*(t + uniform(-.045,.045))+tilt*u))
        ring = p.verts(section)
        if last is None:
            p.face(ring[::-1], SHADE if h>.2 else mat)
        else:
            for i in range(steps):
                c = mat
                if h>.28 and rng.random()<.22:
                    c = pick(STONE) if j<3 else pick([SILT,SLATE,ROSE])
                p.face([last[i-1],last[i],ring[i],ring[i-1]], c)
        last = ring
    p.face(ring,mat if h<.4 else pick([SLATE,SILT,SHADE]))


def capes(p):
    # Columns perpendicular to the arch span. A shoal hides the deep bases.
    edges = [
        (-16.92,-.7,3.2),(-15.51,-.66,5.8),(-14.57,-.85,6.02),(-13.81,-.6,6.84),
        (-12.57,-.71,6.75),(-11.94,-.69,6.25),(-11.49,-.72,6.28),
        (-11.07,1.21,6.13),(-11.18,2.86,6.23),(-10.65,3.44,6.26),(-10.64,4.07,6.11),
        (-9.96,4.69,6.07),(-9.77,4.75,5.93),(-8.96,5.10,5.95),(-8.24,5.09,6.14),
        (-7.69,5.13,6.19),(-6.91,4.97,5.85),(-6.54,4.83,5.9),(-6.02,4.81,5.64),
        (-5.73,4.49,5.73),(-5.26,4.29,5.57),(-5.14,3.92,5.28),(-4.81,3.33,4.19),
        (-4.52,2.30,3.64),(-4.44,1.29,2.45),(-4.61,.63,1.33),(-4.93,-.71,.72),
    ]
    # Open the crown above the path of the sun.
    edges = [(x,lo+min(1.,max(0.,(lo-2.6)*.65))*.54,
              hi+.45*min(1.,max(0.,(lo-2.6)*.65))) for x,lo,hi in edges]
    # Give the narrow end a solid buttress on the inside edge.
    outer = {21:-4.44,22:-4.03,23:-3.86,24:-3.82,25:-3.92,26:-3.74}
    previous = None
    profile=[(0.,0.),(.14,-.79),(.48,-1.),(.77,-.87),(.95,-.65),(1.,0.),
             (.95,.62),(.61,.87),(.25,.84),(.067,.57)]
    for i,(x,bottom,top) in enumerate(edges):
        width = outer.get(i,x)-x
        depth = (1.72 if i<9 else .97 if i<17 else .81)*uniform(.77,1.19)
        y = 9.75 + .24*sin(x*1.3)
        coords=[]
        for j,(f,d) in enumerate(profile):
            drift = uniform(-.075,.075)
            coords.append((x+width*f+drift,y+depth*d, bottom + f*(top-bottom)+drift))
        ring=p.verts(coords)
        if previous:
            for j in range(len(ring)):
                slot=pick([INK,INK,SHADE]) if j<2 else pick([SHADE,SLATE,SHADE,SILT])
                p.face([previous[j],previous[j-1],ring[j-1]],slot)
                p.face([ring[j-1],ring[j],previous[j]],slot if rng.random()<.62 else pick(STONE))
        else:
            p.face(ring,SHADE)
        previous=ring
    p.face(ring[::-1],INK)
    for x in [-13.7,-14.9,-16.2,-18.4]:
        ledge(p,x,9.67,2.77,2.43,2.91,6.98,tilt=uniform(-1.4,1.2))
    for x,y,z,a,b,h in [
        (-4.27,9.79,1.59,.48,.68,4.06),(-4.30,9.6,3.33,.46,.73,1.53),
        (-4.56,9.75,4.03,.617,.76,1.55),(-5.12,9.84,4.65,.724,.72,1.21),
        (-4.35,9.1,.4,.74,.78,1.42),(-4.62,8.98,.17,.92,.82,.83)]:
        ledge(p,x,y,z,a,b,h,SHADE,.055)
    for x,b,t in edges[4:21]:
        for _ in range(3):
            ledge(p,x+uniform(-.34,.16),9.34,t-.16,uniform(.31,.79),uniform(.31,.76),
                  uniform(.21,.59),tilt=uniform(-.18,.21))
    for x,y in [(-12.6,9.1),(-13.4,7.2),(-11.95,8.6),(-16.04,3.4)]:
        for j in range(7):
            ledge(p,x+uniform(-.44,.29),y+uniform(-.41,.57),.345+j*.555,
                  (1.6-.112*j),1.4-.062*j,1.05,tilt=-.1)
    # Breakwater and the raised terrace under the light.
    for x,y,h in [(5.3,11.7,.46),(6.54,12.4,.93),(7.74,11.62,1.08),
                  (9.,12.,1.44),(10.41,11.84,1.28),(11.51,12.,1.8),
                  (12.7,12.3,2.27),(14.1,12.4,2.83),(15.7,11.04,3.31),
                  (18.56,10.23,5.5),(19.91,6.7,6.32),(19.11,2.21,5.)]:
        ledge(p,x,y,(h-.9)*.5,1.72,2.57,h+.9,tilt=.12*h)
        for i in range(4):
            ledge(p,x+uniform(-.39,.41),y-1.3,.06+h*i*.154,1.31-.126*i,
                  1.24-.13*i,h*.59,tilt=.092*h)
    for x,y,h,a in [(-7.,23.,.73,1.5),(-18.8,28.,.81,2.58),
                    (4.9,23.,.57,.74),(14.1,27.,2.14,2.2),(21.,26.,4.34,3.9)]:
        ledge(p,x,y,.46*h,a,1.3,1.49*h,SILT,.12*h)
    for x,y,r in [(-4.55,9.03,.78),(-12.02,7.66,1.48),(-9.47,4.21,.8),
                  (-6.25,2.49,.43),(6.31,2.21,.62),(7.84,6.42,.74),
                  (5.65,9.89,.82),(11.75,7.55,1.41),(15.7,6.28,1.83)]:
        for _ in range(19):
            a=uniform(.12,1.)*r
            sx=x+uniform(-1.5,1.5)*r
            if abs(sx)-a*1.22<3.23: continue
            ledge(p,sx,y+uniform(-1.,1.)*r,.03*a,a,a*.82,uniform(.45,1.25)*a)


def tower(group):
    p=Part("NorthLight")
    x,y=9.,12.
    def cylinder(mat,za,zb,r,rb=None,sides=20):
        p.sweep(mat,[(x,y,za,r),(x,y,zb,r if rb is None else rb)],sides)
    def bar(a,b,w,mat=IRON):
        p.sweep(mat,[(*a,w),(*b,w)],6)
    def radial(t,r,z):
        return x+r*sin(t),y-r*cos(t),z
    cylinder(SLATE,.36,1.39,1.52,1.34,12)
    cylinder(ROSE,1.383,1.452,1.37,1.37,12)
    cylinder(CHALK,1.44,1.56,1.08)
    cylinder(SILT,1.55,1.73,.936,.875)
    def radius(z):
        return .864-(z-1.72)*.101
    for mat,lo,hi in [(CHALK,1.72,2.84),(STRIPE,2.84,3.49),(CHALK,3.49,4.846)]:
        cylinder(mat,lo,hi,radius(lo),radius(hi))
        for _ in range(32):
            z=uniform(lo,hi)
            theta=uniform(-1.71,1.08)
            size=uniform(.007,.055)
            r=radius(z)+.003
            p.sweep(ROSE if mat==STRIPE else GREY,
                    [(*radial(theta-size,r,z),.003),
                     (*radial(theta,r,z+.004),uniform(.003,.015)),
                     (*radial(theta+size*2,r,z+.01),.004)],4)
    for z in [1.78,2.82,3.5,4.78]:
        cylinder(CHALK if z>2 else ROSE,z,z+.037,radius(z)+.017)
    for t in [-1.24,.41,1.74]:
        for z in [2.51,3.89,4.42]:
            r=radius(z)
            bar(radial(t,r-.009,z-.092),radial(t,r-.025,z+.10),.084,IRON)
            bar(radial(t,r+.044,z-.072),radial(t,r+.029,z+.081),.042,WINDOW if z>4 else INK)
            bar(radial(t-.171,r+.026,z-.1),radial(t+.171,r+.026,z-.1),.028,CHALK)
    p.scale(IRON,[(x-.181,y-.872,1.563),(x+.181,y-.872,1.563),
                  (x+.169,y-.823,2.07),(x,y-.811,2.159),(x-.169,y-.823,2.07)],.014,.18)
    for z in (1.834,1.943):
        bar((x-.097,y-.874,z),(x+.097,y-.874,z),.038,WINDOW)
    for i in range(5):
        a=y-1.-i*.153
        bar((x-.29,a,1.492-i*.08),(x+.29,a,1.492-i*.08),.116,ROSE)
    cylinder(CHALK,4.84,5.059,.553,.802)
    cylinder(IRON,5.046,5.121,.862)
    cylinder(PATINA,5.121,5.169,.84,.797)
    cylinder(IRON,5.163,5.358,.529)
    cylinder(STRIPE,5.181,5.287,.545)
    cylinder(PATINA,5.336,5.391,.584)
    cylinder(IRON,5.92,5.995,.605)
    cylinder(STRIPE,5.995,6.252,.692,.129)
    cylinder(BRASS,6.252,6.315,.15,.089)
    cylinder(IRON,6.305,6.76,.035,.011,8)
    for i in range(18):
        t=tau*i/18
        bar(radial(t,.784,5.111),radial(t,.784,5.458),.016)
        for z in (5.313,5.452):
            bar(radial(t,.784,z),radial(t+tau/18,.784,z),.013)
        if not i%2:
            bar(radial(t,.49,5.382),radial(t,.49,5.933),.026)
            bar(radial(t,.684,6.013),radial(t,.14,6.257),.012,BRASS)
            bar(radial(t,.526,4.776),radial(t,.831,5.069),.031,IRON)
    p.build(group)
    p=Part("Beacon",(x,y,5.65))
    cylinder(WINDOW,5.411,5.897,.261,.262,12)
    for z in (5.428,5.516,5.609,5.705,5.798,5.888):
        cylinder(BRASS,z,z+.015,.285,.286,14)
    p.sweep(BRASS,[(x,y+.071,5.65,.155),(x,y-.27,5.65,.221)],16)
    p.sweep(LAMP,[(x,y-.268,5.65,.196),(x,y-.309,5.65,.18),
                  (x,y-.353,5.65,.117),(x,y-.373,5.65,.056)],20)
    for i in range(5):
        bar(radial(2.7+i*.2,.285,5.402),radial(2.7+i*.2,.285,5.915),.043,PATINA)
    p.build(group)


def stone(p,x,y,a,detail):
    mat=pick([GREY,SLATE,FLINT,SILT,INK,ROSE,BARK,CHALK])
    b=a*uniform(.48,.94)
    h=b*uniform(.28,.72)
    t0=uniform(0,tau)
    u,v=cos(t0),sin(t0)
    n=10 if detail else 6
    outline=[uniform(.88,1.09) for _ in range(n)]
    last=None
    rows=[(.93,-.2),(1.,.21),(.81,.63),(.53,.91),(.23,1.)] if detail else [(1.,-.1),(.81,.51),(.38,.97)]
    for r,z in rows:
        pts=[]
        for i,s in enumerate(outline):
            t=i*tau/n
            dx,dy=(r*s*cos(t)+.16*z)*a,r*s*sin(t)*b
            pts.append((x+u*dx-v*dy,y+v*dx+u*dy,(z+.062*cos(t))*h))
        ring=p.verts(pts)
        if last:
            p.connect(last,ring,mat)
        else:
            p.face(ring[::-1],mat)
        last=ring
    p.face(ring,mat)
    if detail and rng.random()<.28:
        ridge=[]
        for j in range(7):
            z=.82-.055*(3-j)**2
            dx=(.172+.061*sin(j))*a
            dy=(j-3)*.273*b
            ridge.append((x+u*dx-v*dy,y+v*dx+u*dy,(z+.18)*h,a*.032))
        p.sweep(GREY if mat!=GREY else INK,ridge,4)


def beach(p):
    for sign in (-1,1):
        for _ in range(245):
            a=uniform(.017,.121)
            x=sign*(3.44+6.4*rng.random()**2)
            y=uniform(-7.4,1.5)
            stone(p,x,y,a,False)
    # A crescent of worn pebbles around the shell position.
    placed=[]
    for j in range(351):
        theta=uniform(-.43,4.6)
        r=uniform(.344,.874)
        x,y=2.2+r*cos(theta),-2.2+r*.79*sin(theta)
        a=uniform(.009,.081)*max(.27,1.-j/265)
        if (x-2.2)**2+(y+2.2)**2<(.30+a*1.34)**2:
            continue
        if any((x-u)**2+(y-v)**2<(.88*(a+b))**2 for u,v,b in placed):
            continue
        placed.append((x,y,a))
        stone(p,x,y,a,a>.018)
    # Wind-scoured logs. The pale worn bark follows each branch.
    for x,y,sg in [(-4.09,-.68,-1),(5.64,-1.08,1),(-4.71,-4.67,-1),(7.24,-3.32,1)]:
        def limb(path):
            shape=[(x+sg*u,y+v,w,r) for u,v,w,r in path]
            p.sweep(BARK,shape,9,Y)
            for i in range(3):
                s=(i-1)*.68
                p.sweep(CEDAR,[(u,v+r*s,w+r*(.98-.54*s*s),r*.082) for u,v,w,r in shape],4,Y)
        limb([(-.69,-.14,.047,.039),(-.41,-.08,.069,.082),
              (.24,.09,.128,.143),(.91,.31,.167,.119),(1.13,.49,.115,.084)])
        limb([(.63,.24,.194,.073),(.93,.49,.351,.048),(1.18,.56,.384,.01)])
        limb([(.23,.01,.131,.059),(.53,-.12,.168,.041),(.91,-.25,.054,.018)])
        limb([(.94,.36,.189,.048),(1.07,.26,.34,.031),(1.28,.28,.447,.011)])
    for sign in (-1,1):
        for _ in range(18):
            x=sign*uniform(3.81,7.4)
            y=uniform(-5.7,-1.88)
            a=uniform(.28,.93)
            for _ in range(12):
                h=a*uniform(.46,1.36)
                u,v=x+uniform(-.136,.136),y+uniform(-.162,.162)
                dx=uniform(-.43,.126)
                blade=pick([SAGE,SAGE,SAGE,OCHRE])
                p.sweep(blade,[(u,v,-.013,.009),(u+dx*.17,v,.358*h,.016),
                          (u+dx*.51,v+.02,h*.771,.011),(u+dx,v+.05,h,.001)],4)
                if rng.random()<.22:
                    p.sweep(OAT,[(u+.94*dx,v+.047,h*.934,.005),
                                 (u+dx,v+.05,h,.015),(u+dx-.042,v+.039,h+.086,.001)],5)


def gull(group):
    p=Part("Gull")
    p.sweep(SNOW,[(0,-.194,.032,.036,.034),(0,-.127,.015,.068,.071),
                  (0,-.043,-.004,.079,.077),(0,.041,-.012,.073,.066),
                  (0,.157,.012,.038,.028),(0,.231,.011,.024,.012)],12)
    p.sweep(SNOW,[(0,-.218,.072,.027,.029),(0,-.184,.076,.052,.055),
                  (0,-.149,.061,.058,.062),(0,-.10,.033,.039,.04)],11)
    p.sweep(BEAK,[(0,-.197,.068,.023,.023),(0,-.229,.061,.021,.017),
                  (0,-.276,.059,.013,.014),(0,-.291,.045,.002)],8)
    p.sweep(FEATHER,[(0,-.061,.036,.057,.029),(0,.036,.039,.066,.015),
                     (0,.133,.03,.046,.024),(0,.191,.027,.023,.01)],10)
    for s in (-1,1):
        p.mirror=s
        p.sweep(INK,[(.038,-.196,.083,.007),(.049,-.193,.083,.009),(.051,-.192,.083,.007)],8)
        p.sweep(BEAK,[(.021,.087,-.05,.008),(.027,.143,-.04,.006),(.034,.172,-.034,.009)],6)
        for i in range(5):
            p.sweep(FEATHER if i<4 else SNOW,
                    [(.003+i*.005,.139,.012,.016,.007),
                     (.003+i*.018,.261,.009,.023,.006),
                     (.006+i*.021,.306-i*.006,.003,.012,.004)],7)
    p.build(group)
    for s in (-1,1):
        p=Part("GullL" if s==1 else "GullR",(.047*s,-.038,.012))
        p.mirror=s
        p.sweep(FEATHER,[(.033,-.013,.019,.105,.032),(.139,-.031,.056,.104,.029),
                  (.262,-.034,.097,.094,.024),(.315,-.053,.107,.083,.022),
                  (.384,-.063,.099,.072,.014),(.468,-.014,.083,.066,.013),
                  (.55,.061,.066,.044,.012),(.596,.114,.054,.037,.006)],9,Y)
        for j in range(10):
            u=(j+1)/10
            x=.041+.327*u
            z=.014+.084*sin(1.44*u)
            p.sweep(WING if j%3==1 else FEATHER,
                    [(x,-.041,z,.025,.013),(x+.017,.055,z-.017,.025,.008),
                     (x+.025,.134-.064*u,z-.042,.022,.006),
                     (x+.027,.141-.066*u,z-.048,.009,.004)],6)
        for j in range(6):
            u=j/5
            p.sweep(INK if j>1 else WING,
                [(.351+.065*u,-.038-.051*u,.092,.022,.009),
                 (.409+.107*u,.021-.031*u,.076,.029,.009),
                 (.453+.129*u,.083-.035*u,.052,.025,.007),
                 (.49+.149*u,.144-.047*u,.034,.018,.004),
                 (.504+.149*u,.157-.04*u,.031,.003,.002)],7,Y)
            if j in (3,4):
                p.sweep(SNOW,[(.478+.144*u,.127-.041*u,.044,.016,.005),
                              (.491+.147*u,.146-.045*u,.037,.012,.004)],6,Y)
        p.build(group)


def preview(path):
    from math import sqrt
    scene.world=bpy.data.worlds.new("Peach light")
    bg=scene.world.node_tree.nodes["Background"].inputs
    bg["Color"].default_value=(1.,.367,.204,1.)
    bg["Strength"].default_value=1.2
    scene.render.engine="CYCLES"
    scene.cycles.samples=4
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1408
    scene.render.resolution_y=792
    scene.render.resolution_percentage=100
    scene.render.filepath=path
    def place(data,p,target):
        obj=bpy.data.objects.new(data.name,data)
        scene.collection.objects.link(obj)
        obj.location=p
        obj.rotation_euler=(Vector(target)-obj.location).to_track_quat('-Z','Y').to_euler()
        return obj
    def light(loc,power,color):
        data=bpy.data.lights.new("Last light","AREA")
        data.energy,data.color,data.size=power,color,4.3
        place(data,loc,(0,0,.95))
    light((3.8,7.6,6.1),179,(1.,.47,.168))
    light((-1,-5.,8.),232,(.133,.23,1.))
    camera=bpy.data.cameras.new("Wide")
    camera.lens=23.8
    scene.camera=place(camera,(0,-8.3,1.4),(0,1.4,1.3))
    for ob in bird.objects:
        ob.location+=Vector((2.9,2.,2.95))
    bpy.ops.mesh.primitive_plane_add(size=210)
    floor=finish("Ocean",(.194,.081,.109),.25,.35)
    bpy.context.object.data.materials.append(materials[floor])
    bpy.ops.mesh.primitive_uv_sphere_add(radius=3.1,location=(-17.55,-8.3+45*sqrt(1.-.39**2-.1**2),5.9))
    sun=finish("Sun",(.96,.67,.33),.1,.4,((1.,.47,.172),13.))
    bpy.context.object.data.materials.append(materials[sun])
    bpy.ops.import_scene.gltf(filepath=str(ART.parent/"assets"/"siblings.glb"))
    bpy.ops.render.render(write_still=True)
    scene.render.filepath=str(Path(path).with_name("flight.png"))
    scene.camera.location=(3.23,.94,2.68)
    scene.camera.rotation_euler=(Vector((2.9,2.,2.95))-scene.camera.location).to_track_quat('-Z','Y').to_euler()
    bpy.ops.render.render(write_still=True)


cove=collection("Moonrise Point")
p=Part("Arch")
capes(p)
p.build(cove)
p=Part("Shoreline")
beach(p)
p.build(cove)
tower(cove)
export(cove,"cove")
bird=collection("Herring gull")
gull(bird)
export(bird,"gull")
for ob in bird.objects:
    ob.location += Vector((1.8,0.,2.1))
for area in bpy.context.screen.areas:
    if area.type=="VIEW_3D":
        space=area.spaces.active
        space.region_3d.view_location=(0,5,1.92)
        space.region_3d.view_distance=20.
        space.region_3d.view_rotation=(.7071068,.7071068,0,0)
        space.shading.color_type='MATERIAL'
        space.overlay.show_overlays=False
bpy.ops.wm.save_as_mainfile(filepath=str(ART/"cove.blend"),compress=True)
if "--" in sys.argv:
    for ob in bird.objects:
        ob.location -= Vector((1.8,0.,2.1))
    preview(sys.argv[sys.argv.index("--")+1])
