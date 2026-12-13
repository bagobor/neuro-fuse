"""Build the memory chapel. Run with blender -b --factory-startup -P sanctum.py."""

from math import cos, sin, pi, tau
from pathlib import Path
from random import Random
import sys

import bpy
import numpy as np
from mathutils import Matrix, Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
from ice import Part, X, Y, Z, collection, finish, materials, path_samples, scene

rng = Random(17761)
HUB = collection("Sanctum")
HEART = Vector((0,2.8,0))


def surface(name, rgb, metallic, rough, glow=.0):
    return finish("Sanctum / "+name,rgb,metallic,rough,(rgb,glow))


GUNMETAL=surface("Graphite",(.039,.042,.084),.64,.249,.142)
BLACK = surface("Onyx",(.018,.023,.056),.66,.25,.22)
SLATE = surface("Facets",(.068,.097,.191),.74,.27,.15)
SILVER = surface("Palladium",(.471,.548,.72),.88,.23,.135)
MATTE = surface("Rubber",(.004,.006,.015),.21,.51,.37)
FLOOR = surface("Mirror",(.043,.055,.103),.817,.159,.08)
PURPLE = surface("Indigo",(.095,.023,.437),.22,.29,1.3)
VIOLET = surface("Laser",(.337,.075,1),.18,.209,3.2)
ROSE = surface("Pulse",(1,.009,.287),.05,.218,4.1)
BLUE = surface("Current",(.025,.363,1),.17,.24,1.67)
CYAN = surface("Aurora",(.026,.861,1),.09,.233,4.4)
PALE = surface("Nerve",(.442,.919,1),.17,.196,2.68)
DIM = surface("Standby",(.08,.194,.42),.27,.38,.553)
CRYSTAL = surface("Quartz",(.175,.555,.804),.31,.115,.495)
LAPIS = surface("Lapis",(.031,.145,.392),.42,.197,.76)
GLASS = surface("Opal",(.231,.728,.975),.26,.103,.437)
materials[GLASS].surface_render_method='BLENDED'
materials[GLASS].node_tree.nodes.get("Principled BSDF").inputs["Alpha"].default_value=.29


class Chapel(Part):
    """Geometry uses the Bevy frame, including object pivots."""

    def __init__(self, name, center=(0,0,0)):
        super().__init__(name,(center[0],-center[2],center[1]))
        self.uv={}

    def verts(self,points):
        return super().verts((x,-d,h) for x,h,d in points)

    def box(self,mat,center,w,h,d,axis=X,up=Y):
        a=axis*(w*.5)
        b=up*(h*.5)
        c=axis.cross(up)*(d*.5)
        q=Vector(center)
        back=self.verts([q-a-b-c,q+a-b-c,q+a+b-c,q-a+b-c])
        front=self.verts([q-a-b+c,q+a-b+c,q+a+b+c,q-a+b+c])
        self.connect(back,front,mat)
        self.face(back[::-1],mat)
        self.face(front,mat)

    def rail(self,mat,center,radius,width,height,start=0,span=tau,n=72,a=X,b=-Z):
        # Use the same construction for floor grooves, circular moldings and gimbals.
        q=Vector(center)
        normal=a.cross(b)
        first=None
        for i in range(n+1):
            t=start+span*i/n
            v=a*cos(t)+b*sin(t)
            ring=self.verts([q+v*(radius+w*width*.5)+normal*(h*height*.5)
                             for w,h in [(-1,-1),(-1,1),(1,1),(1,-1)]])
            if first is None:
                first=ring
            else:
                self.connect(prev,ring,mat)
            prev=ring
        if span<tau-.00001:
            self.face(first[::-1],mat)
            self.face(prev,mat)

    def cable(self,mat,path,r,n=5,steps=5):
        points=path_samples(path,steps)
        self.sweep(mat,[(*v,r) for v in points],n)

    def orb(self,mat,pos,r,n=8):
        q=Vector(pos)
        self.sweep(mat,[(*(q+Y*(sin(t)*r)),cos(t)*r) for t in [-1.48,-.873,0,.873,1.48]],n)

    def shard(self,q,h,w,tilt):
        up=tilt @ Y
        ring=self.verts([q+tilt @ Vector((w*sin(i*tau/5),(rng.random()-.5)*h*.27,w*cos(i*tau/5))) for i in range(5)])
        top,bot=self.verts([q+up*h*.57,q-up*h*.43])
        for i in range(5):
            self.face((ring[i-1],ring[i],top),[SILVER,CRYSTAL,LAPIS,GLASS,CRYSTAL][i])
            self.face((ring[i],ring[i-1],bot),[LAPIS,BLUE,GLASS,CRYSTAL,PURPLE][i])

    def save(self):
        self.build(HUB)
        mesh=HUB.objects[self.name].data
        smooth={CORTEX,VEIN,GLASS}
        mesh.polygons.foreach_set("use_smooth",[m in smooth for m in self.slots])
        if self.uv:
            uv=mesh.uv_layers.new(name="Filaments")
            for loop in mesh.loops:
                uv.data[loop.index].uv=self.uv.get(loop.vertex_index,(0.,0.))


# Sulci are drawn in an equidistant map of the cortex. The same paths displace
# the shell and drive the embedded emissive material, so the filaments track it.
CREASES = [
    [(-.55,-.549),(-.404,-.307),(-.25,-.246),(-.109,-.111),(.047,-.132),(.228,-.008),(.51,.115)],
    [(.164,1.031),(.163,.84),(.101,.771),(.165,.661),(.067,.499),(-.034,.477),
     (.008,.33),(-.107,.256),(-.082,.129),(-.166,.041),(-.136,-.079)],
    [(-.139,.997),(-.026,.785),(-.115,.62),(-.175,.462),(-.162,.306),(-.245,.218),(-.21,.094),(-.315,-.03)],
    [(-.426,.963),(-.369,.821),(-.247,.767),(-.312,.582),(-.39,.523),(-.357,.417),(-.469,.349),(-.418,.16),(-.54,.028)],
    [(-.718,.718),(-.557,.624),(-.63,.56),(-.546,.511),(-.684,.389),(-.605,.247),(-.742,.144),(-.681,-.022),(-.771,-.184)],
    [(-.997,.273),(-.855,.297),(-.847,.095),(-.901,.01),(-.806,-.106)],
    [(-.992,-.194),(-.841,-.322),(-.69,-.263),(-.615,-.172),(-.504,-.212),(-.415,-.125),(-.262,-.163)],
    [(-.772,-.631),(-.769,-.468),(-.666,-.425),(-.576,-.443),(-.506,-.325)],
    [(-.599,-.101),(-.509,-.041),(-.425,-.081)],
    [(-.355,.209),(-.301,.263),(-.328,.311),(-.256,.401)],
    [(-.247,.756),(-.175,.735),(-.145,.81)],
    [(-.365,-.915),(-.385,-.671),(-.282,-.593),(-.34,-.463),(-.209,-.382),(-.11,-.393),
     (.01,-.296),(.211,-.317),(.255,-.176),(.437,-.132),(.546,-.013),(.732,-.071),(.911,.049)],
    [(-.113,-1.003),(-.196,-.846),(-.081,-.687),(-.187,-.552),(-.043,-.537),
     (.042,-.456),(.202,-.531),(.333,-.418),(.371,-.321),(.553,-.313),(.666,-.199),(.799,-.259),(.933,-.157)],
    [(.13,-.994),(.051,-.81),(.101,-.661),(.226,-.732),(.38,-.592),(.57,-.61),(.726,-.429),(.86,-.473)],
    [(.467,.927),(.367,.759),(.408,.581),(.341,.488),(.224,.459),(.251,.308),(.143,.247),(.149,.077)],
    [(.762,.716),(.641,.642),(.61,.504),(.505,.487),(.549,.368),(.437,.289),(.367,.094)],
    [(.982,.367),(.807,.459),(.719,.289),(.811,.177),(.633,.097)],
    [(.011,.212),(.057,.117),(-.018,.048)],
    [(.224,.459),(.17,.554),(.208,.668)],
    [(-.66,.784),(-.548,.786),(-.519,.704)],
    [(.227,-.733),(.358,-.832),(.377,-.965)],
    [(.614,-.745),(.653,-.612),(.747,-.587)],
    [(.967,.152),(.933,.039),(.994,-.029)]
]
SHAPES=[np.asarray(path_samples(line,6)) for line in CREASES]


def field(x,y):
    # Measure the surface coordinates against the full set of cortical grooves.
    out=np.full(x.shape,.27)
    for curve in SHAPES:
        for (a,b),(c,d) in zip(curve,curve[1:]):
            u,v=c-a,d-b
            s=np.clip(((x-a)*u+(y-b)*v)/(u*u+v*v),0.,1.)
            out=np.minimum(out,(x-a-s*u)**2+(y-b-s*v)**2)
    return np.sqrt(out)


def bake():
    grid=np.linspace(-1.19,1.19,384,dtype='float32')
    x,y=np.meshgrid(grid,grid)
    d=field(x,y)
    # Icy enamel edges, internal blue shadows and a fine white discharge.
    t=(1.-np.exp(-np.square(d/.046)))*(.88+.12*np.sin(9*x+6*y))
    t=np.clip(t*(.83+.13*y-.11*x),0,1)
    dark=np.array([.015,.013,.123])
    aqua=np.array([.125,.715,1.])
    c=dark+t[...,None]*(aqua-dark)
    c+=np.exp(-np.square(d/.0048))[...,None]*np.array([.373,.838,.882])
    c+=np.exp(-np.square((d-.022)/.011))[...,None]*np.array([.016,.054,.17])
    c+=(np.sin(x*78+y*34)**16)[...,None]*np.array([.028,.021,.046])
    c+=np.exp(-np.square((x-.7+y*.33)/.353))[...,None]*np.array([.178,.006,.137])
    # Hairline crystal seams lie beneath the outer glass, independent of the
    # larger curved folds. Separate random streams keep this map repeatable.
    lattice=Random(76)
    near=np.full(x.shape,12.,dtype='float32')
    second=near.copy()
    for _ in range(218):
        dx,dy=lattice.uniform(-1.1,1.1),lattice.uniform(-1.1,1.1)
        delta=(x-dx)**2+(y-dy)**2
        second=np.minimum(second,np.maximum(near,delta))
        near=np.minimum(near,delta)
    seam=np.exp(-np.square((np.sqrt(second)-np.sqrt(near))/.0046))
    wave=np.maximum(0,np.sin(6*x-5*y)+.2)
    c+=seam[...,None]*wave[...,None]*np.array([.187,.224,.184])
    c+=np.exp(-near[...,None]*32000)*np.array([.493,.461,.194])
    c+=np.exp(-np.square((x+.317*y+.14)/.62))[...,None]*np.array([.024,.095,.127])
    c+=np.exp(-np.square((x-.24*y-.613)/.28))[...,None]*np.array([.125,-.065,.292])
    rgba=np.concatenate((np.clip(c,0,1),np.ones((*x.shape,1))),axis=-1).astype('float32')
    img=bpy.data.images.new("Axon atlas",384,384,alpha=False)
    img.pixels.foreach_set(rgba.ravel())
    img.update()
    img.pack()
    mat=materials[CORTEX]
    node=mat.node_tree.nodes.new("ShaderNodeTexImage")
    node.image=img
    shader=mat.node_tree.nodes.get("Principled BSDF")
    links=mat.node_tree.links
    links.new(node.outputs["Color"],shader.inputs["Base Color"])
    links.new(node.outputs["Color"],shader.inputs["Emission Color"])


CORTEX=surface("Axon",(.312,.813,1.),.22,.174,1.09)
VEIN=surface("Fissure",(.049,.137,.611),.44,.248,.419)


def xy_to_cortex(x,y,d,s):
    r=np.maximum(.00001,np.sqrt(x*x+y*y))
    a=r*1.496
    h=y*np.sin(a)/r
    width=x*np.sin(a)/r
    # Taper the base of each hemisphere around the medulla.
    hollow=np.exp(-((width-.39)/.36)**2)*np.maximum(0,-h)**3
    shape=1.-.118*np.exp(-((d/.024)**2))+.019*np.sin(x*21+y*4)*np.cos(y*26-x*11)
    x3=1.145*width*shape-.043*h
    y3=.813*h*shape-.103*width+.148*hollow+.132
    d3=(np.maximum(-.018,np.cos(a))*.808*shape+.032)*s
    return x3,y3,d3


def cortex(p):
    n,m=190,74
    theta=np.linspace(0,tau,n,endpoint=False)
    r=np.linspace(.002,1.064,m)
    a,b=np.meshgrid(theta,r)
    x,y=np.cos(a)*b,np.sin(a)*b
    d=field(x,y)
    tilt=Matrix.Rotation(-.166,3,'Y') @ Matrix.Rotation(.211,3,'X')
    def point(q):
        return HEART+tilt@Vector(q)
    for side in (1,-1):
        px,py,pz=xy_to_cortex(x,y,d,side)
        pz+=.015*np.sin(6*x+19*y)*np.exp(-d*19)
        first=None
        for i in range(m):
            row=p.verts([point(q) for q in zip(px[i],py[i],pz[i])])
            for idx,u,v in zip(row,x[i],y[i]):
                p.uv[idx]=(.5+u/2.38,.5+v/2.38)
            if side<0:
                row=row[::-1]
            if first is None:
                first=row
                p.face(row,CORTEX)
            else:
                for j in range(n):
                    p.face((last[j-1],row[j-1],row[j],last[j]),CORTEX)
            last=row
        p.face(last[::-1],VEIN)
        for i,line in enumerate(SHAPES):
            # Signal flashes sit above selected channels, leaving the recess legible.
            seg=line[i%5::2]
            p0,p1=seg.T
            coords=xy_to_cortex(p0,p1,np.zeros_like(p0),side)
            path=[point((u*1.043,v*1.043,w*1.045)) for u,v,w in zip(*coords)]
            p.sweep(CYAN if i%3!=0 else VIOLET,[(*v,.0046) for v in path],4)
            for j in range(i%6,len(path),13):
                p.orb(PALE,path[j],.015 if j%2 else .012,6)
    # The ridged cerebellum lies behind the trailing optic nerves.
    base=HEART+Vector((.478,-.451,.042))
    for i in range(15):
        t=(i-7)/7.45
        rr=(1-t*t)**.47
        center=base+Vector((.405*t,-.029*t,.034*t))
        p.sweep(CRYSTAL if i%3 else LAPIS,
                [(*(center+X*a),.295*rr*w,.501*rr*w) for a,w in [(-.042,.838),(-.02,1),(.017,1.),(.046,.82)]],18,Y)
    for i in range(21):
        t=tau*i/21
        shift=Vector((.103*cos(t),0,.143*sin(t)))
        points=[HEART+Vector((a,h,d))+shift*scale for a,h,d,scale in
                [(-.019,-.346,.036,1.82),(.091,-.564,.029,1.32),(.119,-.816,.01,.82),
                 (.06,-1.047,-.018,.63),(.028,-1.194,.016,.52)]]
        p.cable([CRYSTAL,BLUE,LAPIS,CYAN,VEIN][i%5],points,.014 if i%2 else .026,6,4)
    for r,h,m in [(.154,1.687,SLATE),(.164,1.663,SILVER),(.157,1.627,VIOLET),(.139,1.593,BLACK)]:
        p.rail(m,(.031,h,.016),r,.073,.034,n=36)
    for i in range(10):
        a=tau*i/10
        p.cable(PALE if i%4==0 else BLUE,
                [HEART+Vector((.097*cos(a)+.084,-.769,.12*sin(a))),
                 HEART+Vector((.084*cos(a+.2)+.025,-1.137,.074*sin(a+.21))),
                 HEART+Vector((.183*cos(a+.4),-1.247,.18*sin(a+.4))),
                 HEART+Vector((.216*cos(a+.81),-1.44,.261*sin(a+.81)))],.0055,4,5)


def gimbals():
    p=Chapel("GyroOuter",HEART)
    x,y=X,Y
    for r,w,t,m in [(1.82,.064,.163,BLACK),(1.862,.015,.125,SILVER),
                    (1.788,.012,.126,SLATE),(1.764,.007,.008,CYAN)]:
        p.rail(m,HEART,r,w,t,n=132,a=x,b=y)
    for i in range(24):
        t=tau*i/24
        height=.11 if i%3==0 else .052
        along=x*cos(t)+y*sin(t)
        up=y*cos(t)-x*sin(t)
        p.rail(SLATE,HEART+Z*.091,1.821,.053,.039,t+.015,tau/24-.03,7,x,y)
        p.rail(VIOLET if i%4 else CYAN,HEART+Z*.115,1.821,.009,.014,t+.022,tau/24-.044,6,x,y)
        p.box(SILVER,HEART+along*1.827+Z*.023,height,.068,.214,along,up)
        p.box(ROSE if i%3==0 else CYAN,HEART+along*1.827+Z*.136,height*.48,.031,.014,along,up)
        if i%3==0:
            p.box(SLATE,HEART+along*1.889,.149,.124,.098,along,up)
            p.box(BLACK,HEART+along*1.97,.072,.091,.072,along,up)
            p.box(ROSE,HEART+along*2.017,.04,.039,.036,along,up)
        for j in range(4):
            phase=t+.051*(j+1)
            e=x*cos(phase)+y*sin(phase)
            p.box(DIM,HEART+e*1.89,.044 if j%2 else .024,.009,.018,e,y*cos(phase)-x*sin(phase))
    p.save()
    p=Chapel("GyroInner",HEART)
    q=Matrix.Rotation(.47,3,'Z') @ Matrix.Rotation(.847,3,'X')
    x,y=q@X,q@Y
    p.rail(SILVER,HEART,1.524,.024,.025,n=128,a=x,b=y)
    for i in range(8):
        t=tau*i/8
        p.rail(PURPLE,HEART,1.487,.008,.01,t+.041,tau/8-.082,18,x,y)
        p.rail(VIOLET if i%3 else ROSE,HEART,1.551,.012,.013,t+.049,tau/8-.098,18,x,y)
        p.rail(BLACK,HEART,1.522,.103,.064,t-.052,.104,6,x,y)
        e=x*cos(t)+y*sin(t)
        p.orb(CYAN if i%3 else ROSE,HEART+e*1.521,.046,8)
    p.save()
    p=Chapel("OrbitShards",HEART)
    for i in range(34):
        t=tau*i/34+rng.uniform(-.044,.044)
        r=rng.uniform(1.38,1.817)
        h=rng.uniform(-.697,.864)
        radius=rng.uniform(.017,.072)
        q=HEART+Vector((cos(t)*r,h,sin(t)*r))
        tilt=Matrix.Rotation(t,3,'Y')@Matrix.Rotation(rng.uniform(-.95,.94),3,'X')
        p.shard(q,radius*3.9,radius,tilt)
        if i%4==0:
            p.orb(ROSE if i%8 else CYAN,q,.019,6)
    p.save()


def plan(t,r=1.,h=0.):
    return Vector((r*sin(t),h,r*cos(t)))


def plinth(p):
    # Double-stepped dais and a levitating collar over the emitter well.
    for r,h,mat in [(2.12,.095,BLACK),(2.078,.125,SILVER),(2.025,.138,SLATE),
                    (1.903,.158,FLOOR),(1.755,.189,VIOLET),(1.712,.259,BLACK),
                    (1.639,.281,SLATE),(1.563,.337,GUNMETAL),
                    (1.452,.435,BLACK),(1.371,.487,SLATE),
                    (1.258,.544,BLACK),(1.196,.563,CYAN),(1.147,.623,FLOOR),
                    (.787,.646,SILVER),(.693,.66,BLACK),(.552,.682,CYAN),
                    (.508,.694,LAPIS),(.39,.698,PALE)]:
        p.sweep(mat,[(0,max(0,h-.19),0,r),(0,h-.023,0,r),(0,h,0,r-.017)],80)
    for r,h,w,m in [(1.968,.167,.012,DIM),(1.858,.164,.027,BLACK),(1.169,.582,.011,BLUE),
                    (.996,.628,.008,BLUE),(.913,.629,.014,SLATE),(.668,.708,.012,CYAN),
                    (.468,.698,.053,SLATE),(.445,.718,.013,ROSE),(.388,.732,.017,VIOLET)]:
        p.rail(m,(0,h,0),r,w,.023)
    for i in range(32):
        a=tau*i/32
        tangent=Vector((cos(a),0,-sin(a)))
        p.rail(SLATE,(0,.077,0),2.116,.041,.085,a+.011,.176,5)
        p.rail(PURPLE if i%4 else BLUE,(0,.089,0),2.139,.011,.013,a+.026,.14,3)
        p.rail(BLACK,(0,.33,0),1.583,.13,.16,a+.016,.164,5)
        p.rail(SLATE,(0,.405,0),1.514,.136,.054,a+.016,.164,5)
        p.rail(SILVER,(0,.451,0),1.463,.041,.075,a+.034,.128,5)
        p.rail(BLUE if i%4 else ROSE,(0,.34,0),1.657,.012,.024,a+.042,.111,3)
        p.rail(SLATE,(0,.63,0),1.083,.135,.024,a+.017,.162,4)
        p.rail(DIM,(0,.662,0),.788,.097,.025,a+.034,.126,4)
        for j in range(3):
            p.box(SLATE,plan(a,1.747,.215)+tangent*(j-1)*.038,.021,.048,.083,tangent)
            p.box(PALE if j==1 else SILVER,plan(a,.854,.683)+tangent*(j-1)*.018,.009,.017,.046,tangent)
        if i%4==0:
            p.box(BLACK,plan(a,1.641,.333),.22,.291,.474,tangent)
            p.box(SLATE,plan(a,1.712,.488),.185,.031,.335,tangent)
            p.box(SILVER,plan(a,1.838,.469),.178,.092,.089,tangent)
            p.box(ROSE,plan(a,1.885,.349),.036,.177,.015,tangent)
            p.box(MATTE,plan(a,.887,.702),.156,.147,.322,tangent)
            p.box(SILVER,plan(a,.887,.762),.161,.044,.294,tangent)
            p.box(BLACK,plan(a,.893,.794),.128,.029,.265,tangent)
            p.box(CYAN,plan(a,.892,.812),.031,.018,.183,tangent)
    for i in range(18):
        t=tau*i/18
        path=[plan(t,.673,.709),plan(t+.168,.521,.948),plan(t+.451,.388,1.022),
              plan(t+.741,.249,1.24),plan(t+.88,.202,1.408)]
        p.cable(PALE if i%5==0 else PURPLE if i%2 else BLUE,path,.005,4,5)
        if i%3==0:
            p.orb(ROSE,path[2],.015)
    for i in range(112):
        t=rng.uniform(0,tau)
        h=rng.uniform(.8,1.557)
        r=rng.uniform(.185,.731)
        p.box(rng.choice((PALE,BLUE,CYAN,PURPLE)),plan(t,r,h),.005,rng.uniform(.009,.057),.005)


def tracery(p):
    # Tall, tapered data conduits on either side leave the frontal orbit open.
    for side in (1,-1):
        for i in range(6):
            q=i*.115
            path=[(side*(1.148+q),.34,-.461),(side*(1.569+q),.593,-.767),
                  (side*(1.813+q),1.269,-1.079),(side*(2.057+q),2.93,-1.462),
                  (side*(1.422+q),4.893,-1.231),(side*(.519+q),5.875,-.946),
                  (side*.373,7.03,-.863)]
            p.cable(BLACK if i!=2 else SLATE,path,.046 if i%2 else .019,7,8)
            if i in (0,3,5):
                p.cable(PURPLE if i!=3 else BLUE,
                        [(x,h,d+.046) for x,h,d in path],.006,4,8)
        # Bundled floor supplies head toward the radial server bays.
        for i in range(6):
            d=.147*i-.123
            path=[(side*1.334,.316,d),(side*1.925,.231,d-.341),(side*2.576,.056,d-.435),
                  (side*3.13,.054,d-.098),(side*3.946,.042,d+.517),(side*5.316,.056,d+.303),
                  (side*6.603,.078,d-1.477),(side*8.53,.274,d-3.322)]
            p.cable(BLACK if i%3 else SLATE,path,.047,7,5)
            if i%3==0:
                p.cable(PURPLE if i==0 else DIM,[(x,y+.039,z) for x,y,z in path],.008,4,4)
    # The suspension fibers disappear into the dark overhead.
    for i in range(15):
        t=tau*i/17
        p.cable([DIM,MATTE,SLATE,PURPLE][i%4],
                [plan(t,.957,7.34),plan(t-.21,.44,5.84),plan(t-.43,.22,5.461),
                 plan(t-.51,.166,4.973)],.008 if i%2 else .015,5,8)
    for r,h,m in [(.32,5.061,BLACK),(.339,5.091,SLATE),(.334,5.157,CYAN),
                  (.339,5.211,BLACK),(.286,5.293,SILVER),(.26,5.337,BLACK)]:
        p.rail(m,(0,h,0),r,.082,.054,n=32)
    for i in range(12):
        t=tau*i/12
        p.sweep(SILVER,[(*plan(t,.31,5.077),.023),(*plan(t,.168,4.941),.009)],6)


def vault(p):
    # Twenty radial bays carry an arcade of pointed ribs and recessed server blades.
    angle=tau/20
    for i in range(20):
        t=pi-.416+(i-10)*angle
        x=Vector((cos(t),0,-sin(t)))
        normal=plan(t)
        def at(u,h,r):
            return normal*r+x*u+Y*h
        def unit(m,u,h,r,w,height,d):
            p.box(m,at(u,h,r),w,height,d,x)
        unit(BLACK,0,5,10.8,3.49,10,.36)
        unit(MATTE,0,4.521,10.48,2.718,8.834,.274)
        unit(SLATE,0,.35,9.826,3.27,.7,.874)
        unit(BLACK,0,.789,9.86,3.132,.331,.665)
        unit(GUNMETAL,0,.918,9.78,3.244,.079,.753)
        unit(PURPLE,0,.969,9.517,3.123,.027,.147)
        # Use continuous service panels on the reverse side of the circular wall.
        full=abs(at(0,0,9.7).x+3.3)<(7.5-at(0,0,9.7).z)*.84+3.1
        if not full:
            unit(BLACK,0,4.25,9.922,2.466,6.522,.355)
            for s in (-1,1):
                unit(SLATE,1.317*s,3.967,8.884,.58,7.934,.965)
                unit(DIM,1.317*s,4.156,8.391,.026,6.137,.051)
                for k in range(6):
                    unit(GUNMETAL,s*.496,1.5+k,9.596,.911,.887,.323)
                    unit(PURPLE,s*.56,1.67+k,9.416,.421,.024,.026)
            continue
        for j in range(5):
            u=(j-2)*.46
            height=6.515-abs(j-2)*.553
            unit(SLATE,u,1.051+height*.5,10.137,.445,height,.386)
            unit(BLACK,u,1.051+height*.5,9.916,.372,height,.131)
            unit(PURPLE if (j+i)%3 else BLUE,u-.172,1.1+height*.48,9.831,.009,height*.94,.016)
            for k in range(21):
                h=1.12+k*(height-.31)/21
                unit(GUNMETAL if k%5==0 else SLATE,u,h,9.828,.267,.083,.074)
                if rng.uniform(0,1)<.779:
                    m=rng.choice((DIM,DIM,PURPLE,SLATE,BLUE if k%5 else ROSE))
                    unit(m,u+.081,h,9.786,.073 if k%3==0 else .031,.019,.011)
                if j==2 and k%3==1:
                    unit(PALE,u-.048,h-.038,9.791,.112,.009,.012)
        for s in (1,-1):
            unit(BLACK,s*1.417,3.58,9.16,.49,7.16,.788)
            unit(SLATE,s*1.397,3.348,8.71,.329,6.696,.223)
            unit(BLACK,s*1.378,3.51,8.48,.185,7.02,.344)
            unit(DIM,s*1.298,3.49,8.318,.019,6.328,.043)
            unit(SLATE,s*1.397,.832,8.629,.624,1.664,.731)
            unit(BLACK,s*1.397,.656,8.33,.395,1.252,.345)
            for j in range(4):
                unit(SLATE,s*1.39,1.642+.164*j,8.518,.467-j*.055,.102,.619)
            for j in range(3):
                u=1.292-j*.144
                d=8.487+j*.127
                top=7.778-j*.293
                seq=[at(s*u,1.104,d),at(s*u,3.364,d),at(s*u,5.146,d),
                     at(s*u*.915,top-.951,d),at(s*u*.609,top-.474,d),
                     at(.004*s,top,d)]
                p.cable([SLATE,BLACK,SLATE][j],seq,.063 if j!=2 else .036,6,5)
                if j==2:
                    p.cable(PURPLE if i%3 else DIM,[v-normal*.041 for v in seq],.013,4,4)
            for j in range(5):
                h=2.651+.726*j
                unit(SILVER,s*1.412,h,8.352,.191,.066,.122)
                unit(ROSE if j==3 else BLUE,s*1.413,h,8.277,.038,.049,.031)
        p.cable(SLATE,[at(1.421,5.464,8.72),at(1.301,6.998,8.352),at(.913,8.1,7.211),
                       at(.414,8.859,4.051),at(0,9.221,.558)],.113,8,5)
    p.sweep(BLACK,[(0,9.238,0,10.973),(0,9.39,0,10.973)],64)


def paving(p):
    p.sweep(MATTE,[(0,-.14,0,11.04),(0,-.036,0,11.04)],96)
    for j,(start,end,count) in enumerate([(1.788,2.523,36),(2.542,3.032,36),
                                          (3.061,4.538,36),(4.563,5.82,36),
                                          (5.844,7.17,48),(7.188,8.944,48),(8.973,10.67,48)]):
        for i in range(count):
            t=tau*i/count
            a=t+.0017
            delta=tau/count-.0034
            p.rail(FLOOR if (i+j)%4 else GUNMETAL,(0,-.017,0),(start+end)*.5,
                   end-start,.036,a,delta,3)
            p.rail(SLATE,(0,.004,0),start+.041,.011,.006,a+.009,delta-.018,3)
            if j in (0,2,5):
                p.rail(BLUE if i%6==0 else PURPLE,(0,.009,0),
                       end-.044,.017,.009,a+.012,delta-.024,5)
            if j in (1,3):
                p.rail(DIM,(0,.008,0),start+.079,.012,.006,a+.051,delta*.35,4)
    for j in range(10):
        t=tau*j/10
        x=Vector((cos(t),0,-sin(t)))
        for s in (-1,1):
            p.box(SLATE,plan(t,5.922,.004)+x*(.166*s),.048,.014,5.581,x)
            p.box(BLUE,plan(t,4.182,.016)+x*(.166*s),.012,.013,1.738,x)
        for k in range(11):
            p.box(SLATE,plan(t,3.364+.465*k,.013),.23,.021,.168,x)
            p.box(GUNMETAL,plan(t,3.364+.465*k,.029),.176,.013,.145,x)
    for i in range(230):
        q=Vector((rng.uniform(-5.91,4.04),rng.uniform(.1,7.021),rng.uniform(-5.439,1.871)))
        r=rng.uniform(.002,.013)
        p.box(rng.choice([PURPLE,DIM,DIM,PALE,BLUE]),q,r,r*1.57,r)


def chapel():
    altar=Chapel("Lectern")
    plinth(altar)
    tracery(altar)
    altar.save()
    room=Chapel("Vault")
    vault(room)
    paving(room)
    room.save()


def preview(folder):
    def aim(ob,target):
        ob.rotation_euler=(Vector((target[0],-target[2],target[1]))-ob.location).to_track_quat('-Z','Y').to_euler()

    def light(name,xyz,rgb,power,size,target=(0,2.4,0)):
        data=bpy.data.lights.new(name,'AREA')
        data.energy,data.color,data.shape,data.size=power,rgb,'DISK',size
        ob=bpy.data.objects.new(name,data)
        scene.collection.objects.link(ob)
        ob.location=xyz
        aim(ob,target)

    scene.world=bpy.data.worlds.new("Midnight")
    scene.world.node_tree.nodes.get("Background").inputs["Color"].default_value=(.004,.006,.021,1)
    scene.render.engine='CYCLES'
    scene.cycles.samples=4
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1536
    scene.render.resolution_y=864
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG'
    light("Sky",(-1.8,-3,5.4),(.45,.83,1.),522,3.2)
    light("Blue",(-2.2,1.8,3.3),(.036,.181,1),663,1.7)
    light("Glow",(.4,-.4,.76),(.05,.69,1),91,1.17)
    light("Rim",(2.9,.9,3.6),(1,.018,.32),376,1.5)
    camera=bpy.data.cameras.new("Projection")
    camera.clip_start=.045
    scene.camera=bpy.data.objects.new("Projection",camera)
    scene.collection.objects.link(scene.camera)
    for name,location,target,lens in [
        ("focus",(-1.91,-5.39,2.66),(0,2.67,0),26),
        ("hub",(-3.3,-7.5,2.15),(-3.3,2.4,0),24.443)]:
        camera.lens=lens
        scene.camera.location=location
        aim(scene.camera,target)
        scene.render.filepath=str(Path(folder)/(name+'.png'))
        bpy.ops.render.render(write_still=True)


if __name__=="__main__":
    (ART.parent/"assets").mkdir(exist_ok=True)
    bake()
    brain=Chapel("Synapse",HEART)
    cortex(brain)
    brain.save()
    gimbals()
    chapel()
    bpy.ops.object.select_all(action='DESELECT')
    for obj in HUB.objects:
        obj.select_set(True)
    bpy.ops.export_scene.gltf(filepath=str(ART.parent/"assets"/"sanctum.glb"),export_format='GLB',
                              use_selection=True,export_lights=False,export_cameras=False,
                              export_animations=False,export_yup=True)
    bpy.ops.object.select_all(action='DESELECT')
    for area in bpy.context.screen.areas:
        if area.type=='VIEW_3D':
            space=area.spaces.active
            space.region_3d.view_location=(0,0,2.3)
            space.region_3d.view_distance=7.3
            space.region_3d.view_rotation=(.7071068,.7071068,0,0)
            space.shading.color_type='MATERIAL'
            space.overlay.show_overlays=False
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/"sanctum.blend"),compress=True)
    if "--" in sys.argv:
        preview(sys.argv[sys.argv.index("--")+1])
