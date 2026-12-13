"""Build the three skyline statues with blender -b --factory-startup -P vistas.py."""

from pathlib import Path
from math import pi, tau, sin, cos
from random import Random
import sys

import bpy
import numpy as np
from mathutils import Vector

ART = Path(__file__).resolve().parent
ASSETS = ART.parent / "assets"
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
from ice import Part, X, Y, Z, collection, finish, materials, path_samples, scene

rng = Random(13709)
models = []


def surface(name, rgb, metal=.2, rough=.33, glow=.15):
    return finish("Vista / "+name, rgb, metal, rough, (rgb,glow))


INK=surface("Night",(.005,.007,.019), .31,.45,.28)
JET=surface("Obsidian",(.022,.026,.066), .61,.29,.42)
IRON=surface("Indigo steel",(.102,.127,.209), .63,.27,.23)
SILVER=surface("Chrome",(.396,.509,.678), .76,.24,.31)
IVORY=surface("Pearlescent glaze",(.833,.858,.89), .36,.32,.57)
GOLD=surface("Ormolu",(.809,.367,.053), .68,.29,.43)
SUN=surface("Ember",(1,.422,.043), .22,.264,2.71)
CYAN=surface("Polar light",(.018,.81,1), .16,.21,4.33)
BLUE=surface("Arc",(.073,.267,1), .31,.25,1.87)
PINK=surface("Ultraviolet",(1,.012,.363), .21,.23,4.02)
ICE=surface("Frost",(.333,.721,.977), .25,.26,1.28)
TEAL=surface("Sea glass",(.013,.37,.306), .36,.23,.72)
JADE=surface("Lagoon",(.014,.109,.129), .57,.28,.56)
AQUA=surface("Plankton",(.016,1,.733), .08,.24,3.17)
PEARL=surface("Nacre",(.707,1,.75), .08,.224,2.53)
GEL=surface("Prism",(.12,.799,.756), .27,.226,1.13)
BLOOD=surface("Garnet",(.368,.009,.015), .36,.327,.774)
SCARLET=surface("Flame",(1,.015,.009), .14,.314,4.16)
LILAC=surface("Violet",(.413,.028,1), .21,.317,2.97)


def radial(t,r=1,h=0):
    return Vector((sin(t)*r,h,cos(t)*r))


class Monument(Part):
    # Build in the game's X right, Y up, Z forward frame.
    def __init__(self, name):
        super().__init__(name)
        self.uv={}
        self.smooth=set()

    def verts(self, pts):
        return super().verts((x,-d,h) for x,h,d in pts)

    def cable(self,mat,nodes,width,n=5,steps=3):
        first=len(self.faces)
        points=path_samples(nodes,steps) if steps>1 else nodes
        self.sweep(mat,[(*p,width) for p in points],n)
        self.smooth.update(range(first+1,len(self.faces)-1))

    def flesh(self,mat,nodes,n=10,steps=3,axis=X):
        first=len(self.faces)
        self.sweep(mat,path_samples(nodes,steps),n,axis)
        self.smooth.update(range(first+1,len(self.faces)-1))

    def gem(self,mat,center,r,w=1,d=1,n=9):
        x,y,z=center
        self.sweep(mat,[(x,y+sin(t)*r*w,z,cos(t)*r,cos(t)*r*d)
                        for t in (-1.52,-.867,0,.867,1.52)],n)

    def box(self,mat,center,w,h,d,a=X,b=Y):
        c=a.cross(b)*(d*.5)
        u=a*w*.5
        v=b*h*.5
        q=Vector(center)
        back=self.verts([q-u-v-c,q+u-v-c,q+u+v-c,q-u+v-c])
        front=self.verts([q-u-v+c,q+u-v+c,q+u+v+c,q-u+v+c])
        self.face(back[::-1],mat)
        self.connect(back,front,mat)
        self.face(front,mat)

    def plate(self,mat,points,thick=.3,crest=.3,focus=None):
        ps=[Vector(v) for v in points]
        q=sum(ps,Vector())/len(ps)
        if sum(ps[i-1].x*v.y-ps[i-1].y*v.x for i,v in enumerate(ps))<0:
            ps.reverse()
        rear=self.verts([q.lerp(v,.948)-Z*thick for v in ps])
        edge=self.verts(ps)
        front=self.verts([q.lerp(v,.914)+Z*min(.067,crest*.5) for v in ps])
        self.face(rear[::-1],mat)
        self.connect(rear,edge,mat)
        self.connect(edge,front,mat)
        peak=self.verts([Vector(focus) if focus else q+Z*crest])[0]
        for j in range(len(front)):
            self.face((front[j-1],front[j],peak),mat)

    def ring(self,mat,center,r,width,t=.16,start=0,angle=tau,n=56,a=X,b=Y):
        q=Vector(center)
        first=None
        for j in range(n+1):
            phase=start+angle*j/n
            v=a*cos(phase)+b*sin(phase)
            normal=a.cross(b)
            row=self.verts([q+v*(r+w*width*.5)+normal*(d*t*.5)
                            for w,d in ((-1,-1),(-1,1),(1,1),(1,-1))])
            if first is None:
                first=row
            else:
                self.connect(prior,row,mat)
            prior=row
        if angle<tau-1e-6:
            self.face(first[::-1],mat)
            self.face(prior,mat)

    def save(self,number):
        m=collection(self.name)
        lo=Vector([min(v[j] for v in self.vertices) for j in range(3)])
        hi=Vector([max(v[j] for v in self.vertices) for j in range(3)])
        ctr=Vector(((lo.x+hi.x)*.5,(lo.y+hi.y)*.5,lo.z))
        self.vertices=[(v-ctr)*(50/(hi.z-lo.z)) for v in self.vertices]
        self.build(m)
        obj=m.objects[self.name]
        geo=obj.data
        geo.polygons.foreach_set("use_smooth",[i in self.smooth for i in range(len(self.faces))])
        if self.uv:
            tex=geo.uv_layers.new(name="Luminescence")
            for loop in geo.loops:
                tex.data[loop.index].uv=self.uv.get(loop.vertex_index,(0.,0.))
        bpy.ops.object.select_all(action='DESELECT')
        obj.select_set(True)
        bpy.ops.export_scene.gltf(filepath=str(ASSETS/f"vista_{number}.glb"),export_format='GLB',
                use_selection=True,export_animations=False,export_cameras=False,export_lights=False,
                export_texcoords=bool(self.uv),export_yup=True)
        obj.select_set(False)
        models.append(obj)


def feather(p,root,tip,w,arc,i,tier):
    # Tapered pneumatic vanes with a polished leading edge and a luminous inlay.
    base=Vector(root)
    diff=Vector(tip)-base
    axis=Vector((-diff.y,diff.x,0)).normalized()
    profile=[(0,.37),(.18,.879),(.38,1.),(.64,.793),(.83,.459),(1,.008)]
    def at(k,u,d):
        q=base+diff*k+axis*(arc*sin(k*pi))
        return q+Z*(d*w+.72*sin(k*pi))+axis*u*w

    prior=None
    for k,scale in profile:
        ring=p.verts([at(k,u*scale,d*scale) for u,d in [
            (-1,0),(-.62,-.34),(.453,-.36),(1,0),(.87,.12),(.234,.436),
            (-.047,.35),(-.403,.401),(-.891,.14)]])
        if prior:
            palette=[SILVER,JET,IRON,JET,ICE if tier==0 else SILVER,
                     IVORY if i%3!=2 else SILVER,IRON,JET,IRON]
            for j,mat in enumerate(palette):
                p.face((prior[j-1],prior[j],ring[j],ring[j-1]),mat)
        else:
            p.face(ring[::-1],JET)
        prior=ring
    p.face(prior,JET)
    p.sweep(PINK if (i+tier*2)%6==4 else CYAN,
            [(*at(k,-.49*scale,.449*scale),w*scale*.097) for k,scale in profile],5)
    p.sweep(BLUE,[(*at(k,.886*scale,.18*scale),w*scale*.054) for k,scale in profile],4)
    for a,b in ((.069,.25),(.265,.387)):
        p.plate(IVORY if a<.1 else JET,
                [at(a,-.4,.436),at(a,.38,.329),at(b,.573,.337),at(b+.026,-.32,.467)],
                w*.182,w*.133)


def plumage(p):
    for tier,n in enumerate([8,7,6]):
        for i in range(n):
            t=i/(n-1)
            if tier==0:
                root=(3.45+3.6*t,32.2+1.93*t,-2.89)
                tip=(11.05+22.8*t,51.1-9.17*t*t,-4.63-2.68*t)
                arc=1.47+.877*t
                w=1.418
            elif tier==1:
                root=(4.64+1.77*t,31.38-4.32*t,-2.231)
                tip=(37.26-.83*t-1.96*t*t,39.97-19.7*t,-3.76+3.38*t)
                arc=-.25+2.5*t
                w=1.537
            else:
                root=(4.64-1.837*t,28.64-4.85*t,-3.67)
                tip=(29.71-18.58*t,17.43-14.11*t,-1.16+2.245*t)
                arc=1.554-2.83*t
                w=1.265
            feather(p,root,tip,w,arc,i,tier)
    for x,y,d,r in [(6.142,31.99,-.787,2.416),(10.974,34.05,-.14,1.44),
                    (8.528,26.418,-.86,1.428)]:
        p.sweep(JET,[(x,y,d-3.2,r),(x,y,d,r)],16)
        p.ring(SILVER,(x,y,d+.12),r*.888,.304,.27,n=20)
        p.ring(CYAN,(x,y,d+.26),r*.633,.145,.14,n=20)
        p.gem(PINK,(x,y,d+.223),r*.283,n=12)
    p.flesh(JET,[(3.15,30.838,-.631,1.847),(7.12,31.571,-1.143,1.294),
                 (12.214,34.311,-.607,1.069),(16.538,35.87,-.379,.484)],10)
    p.cable(SILVER,[(3.2,30.838,.49),(7.172,31.927,.262),
                    (12.823,34.81,.591),(17.89,36.52,-.387)],.235,8)
    p.cable(CYAN,[(3.4,30.126,.58),(7.133,31.01,.484),
                  (12.1,33.65,.713),(17.09,35.692,-.209)],.079,5)
    for i in range(6):
        x=5.87+i*1.268
        y=30.157+i*.523
        p.plate(IRON if i%2==0 else JET,
                [(x,y,.39),(x+1.3,y-.02,.491),(x+7.044,y+.29,.293),
                 (x+4.97,y-.73,.36),(x+1.66,y-1.587,.193)],.56,.392)
    for i in range(3):
        p.cable(IRON if i!=1 else BLUE,
                [(3.218,30.551,-1.642),(4.819,25.634,-1.28),
                 (7.941+i*1.324,20.317,-1.77-i*.6),
                 (13.069+i*.733,20.13+i*.83,-1.173),(16.646,22.843,-.662)],.102,6,6)


def benediction(p):
    # Open palms face the observer.
    p.flesh(JET,[(3.056,30.77,.08,1.32),(4.183,30.063,.259,1.393),
                 (5.489,27.889,.924,1.044),(6.951,26.055,1.192,.882),
                 (9.353,25.613,2.422,.946),(11.752,26.453,3.468,.622)],12)
    p.plate(IVORY,[(3.42,31.761,1.74),(4.262,32.101,1.445),
             (6.887,30.188,1.631),(6.637,29.037,1.45),(4.991,29.739,2.057)],.89,.73)
    p.plate(SILVER,[(4.061,29.665,1.697),(5.338,29.563,1.936),
             (6.94,26.062,2.048),(5.528,27.032,1.989)],.67,.392)
    p.ring(IVORY,(6.922,26.192,2.021),.728,.201,.234,n=18)
    p.gem(PINK,(6.922,26.192,2.189),.251)
    p.plate(IVORY,[(7.228,25.991,2.393),(8.191,26.617,3.017),
             (11.85,26.853,4.129),(10.693,25.612,4.028),(8.627,24.709,3.097)],.79,.554)
    p.cable(CYAN,[(7.861,25.372,3.143),(9.786,25.433,4.116),(11.598,26.211,4.233)],.091,5)
    p.flesh(SILVER,[(11.337,26.279,3.292,.703),(12.284,26.921,3.712,.814),
                    (13.092,27.442,4.112,.851)],10,3)
    for i in range(4):
        z=3.594+i*.424
        p.flesh(IVORY,[(12.901,27.262,z,.263),(13.852,27.618+.156*i,z+.254,.227),
                       (14.406-.103*i,28.651+.112*i,z+.237,.166),
                       (14.311-.154*i,29.324-.162*abs(i-2),z,.059)],7,3)
    p.flesh(IVORY,[(12.46,26.808,4.131,.347),(12.193,27.616,4.626,.236),
                   (12.742,28.247,4.911,.067)],8,4)
    p.gem(INK,(12.916,30.322,3.422),1.131,1,.492,16)
    p.gem(PINK,(12.916,30.322,4.114),.567,1.493,1,12)
    p.ring(CYAN,(12.916,30.322,4.114),1.131,.069,.045,n=30)
    p.ring(SILVER,(12.916,30.322,4.114),1.35,.118,.092,n=30,a=X,b=Vector((0,.312,.95)))


def seraph():
    p=Monument("The Watcher")
    p.flesh(JET,[(0,15.84,-.16,2.69,1.91),(0,20.071,0,3.04,2.097),
                 (0,23.717,.156,2.09,1.652),(0,27.928,.248,3.282,2.061),
                 (0,30.064,.13,4.03,2.096),(0,31.624,.078,2.45,1.635),
                 (0,33.831,.422,1.313,1.407)],16,3)
    p.flesh(INK,[(0,32.933,1.041,.82,1.04),(0,34.606,.851,2.034,2.019),
                 (0,36.328,.779,2.061,2.094),(0,37.905,.543,1.52,1.67),
                 (0,38.274,.513,.828,.863)],19)
    for s in (1,-1):
        p.mirror=s
        plumage(p)
        benediction(p)
        p.plate(IVORY,[(.012,35.486,3.105),(.114,38.907,2.292),
                 (1.225,40.533,.628),(2.318,37.062,1.539),
                 (1.75,35.848,2.622),(.538,35.443,3.076)],.78,.45,(.698,36.818,3.38))
        p.plate(CYAN,[(.091,35.12,3.054),(1.865,35.644,2.738),
                 (1.322,35.03,2.988),(.444,34.837,3.061)],.341,.144)
        p.plate(IVORY,[(.109,34.599,3.102),(1.42,34.773,2.913),
                 (1.893,35.06,2.524),(1.27,33.818,2.712),(.092,32.824,2.631)],.815,.41)
        p.plate(SILVER,[(1.38,36.251,1.911),(2.774,37.779,1.272),
                 (3.331,41.307,.273),(2.814,34.17,1.137),(1.769,32.147,.611)],.901,.61)
        p.cable(PINK,[(2.012,33.401,1.518),(2.331,35.699,1.976),
                 (2.912,37.641,1.768),(3.311,40.553,.739)],.085,5)
        for i in range(3):
            x=1.787+.376*i
            p.flesh(SILVER if i!=1 else JET,[(x,35.173,1.168,.671),
                    (x+.485,33.733,.496,.512),(x+.812,31.681,.691,.271),
                    (x+1.184,30.473,.762,.025)],7)
        p.plate(IVORY,[(.047,30.25,2.373),(.936,31.967,1.835),
                (3.927,31.23,1.566),(3.989,29.616,1.971),(2.446,27.921,2.442),
                (.966,27.742,2.749)],.805,.671,(1.493,29.446,3.096))
        for i in range(4):
            y=23.06+i*1.13
            p.plate(SILVER if i%2 else IRON,
                    [(.161,y,2.013),(2.293+i*.21,y+1.024,1.363),
                    (2.123+i*.128,y-.206,1.418),(.056,y-.831,2.112)],.77,.447)
            p.cable(CYAN,[(.326,y-.536,2.299),(1.193,y+.066,2.166),
                    (2.123+i*.174,y+.601,1.462)],.077,5)
        p.plate(IVORY,[(.281,20.916,2.276),(2.342,23.531,1.963),
                (4.822,17.463,2.609),(3.841,10.616,2.428),
                (2.869,16.288,2.811)],1.435,.868)
        for j in range(5):
            x=1.12+j*.611
            p.flesh(IRON if j%2 else JET,[(x*.661,20.819,1.415-j*.507,.88,.491),
                    (x*1.44,16.141,1.888-j*.776,1.12,.778),
                    (x*2.109,9.703,1.644-j*1.236,1.09,.614),
                    (x*2.304,4.935+.692*j,1.309-j*1.174,.733,.43),
                    (x*2.926,.09+1.058*j,.653-j*1.44,.027,.022)],9)
            p.cable(CYAN if j%2==0 else PINK,[(x,18.918,2.411-j*.414),
                    (x*1.941,12.397,2.598-j*.994),(x*2.141,7.114,2.054-j*1.141),
                    (x*2.685,1.849+1.037*j,1.213-j*1.366)],.089,5,5)
    p.mirror=1
    p.plate(IVORY,[(0,22.533,2.913),(1.902,18.837,3.116),(1.331,7.332,3.723),
            (0,.086,2.871),(-1.331,7.332,3.723),(-1.902,18.837,3.116)],1.972,.819)
    p.plate(JET,[(0,21.218,3.288),(.912,16.994,3.963),(0,3.151,3.877),
            (-.912,16.994,3.963)],.722,.83)
    p.cable(PINK,[(0,19.417,4.078),(0,14.782,4.616),(0,5.442,4.193)],.101,6)
    for y,d,r in [(29.259,3.023,1.544),(36.924,3.187,.624),(21.016,3.152,1.096)]:
        p.gem(JET,(0,y,d),r,.999,.413,16)
        p.ring(SILVER,(0,y,d+.464),r*.94,.168,.251,n=28)
        p.ring(CYAN,(0,y,d+.535),r*.751,.087,.158,n=28)
        p.gem(PINK,(0,y,d+.641),r*.322,1.638,.887,11)
    center=Vector((0,36.48,-3.047))
    for r,w,m in [(7.632,.13,PINK),(8.263,.381,IRON),(8.548,.137,CYAN),
                  (10.172,.12,SILVER),(11.221,.103,BLUE)]:
        p.ring(m,center,r,w,.222,n=82)
    for i in range(36):
        t=tau*i/36
        u,v=Vector((cos(t),sin(t),0)),Vector((-sin(t),cos(t),0))
        length=4.873 if i%9==0 else 1.68 if i%3==0 else .611
        p.box(IVORY if i%3==0 else SILVER,center+u*(9.194+length*.421),length,.256,.581,u,v)
        p.box(PINK if i%3==0 else CYAN,center+u*9.032+Z*.34,1.005,.101,.096,u,v)
        p.gem(PINK,center+u*11.213,.193 if i%3==0 else .107,n=5)
    p.save(1)


def ocean_map():
    # A baked radiance map keeps the bell luminous without layered alpha sorting.
    t,v=np.meshgrid(np.linspace(0,tau,768),np.linspace(0,1,384))
    rng=np.random.default_rng(97)
    finger=16*t+.251*np.sin(13*v+3*t)
    vwave=v+.036*np.cos(finger)*v**3
    flare=(.14+.68*np.cos(v*7.789+.381)**8+.37*(np.sin(finger*2+v*6)*.5+.5)**6)
    rgb=np.zeros((*v.shape,3))
    rgb[:]=(.004,.135,.183)
    rgb+=flare[...,None]*np.array([.012,.499,.334])
    rgb+=np.exp(-((vwave-.931)/.051)**2)[...,None]*np.array([.133,.411,.381])
    rgb+=np.exp(-((vwave-.384)/.193)**2)[...,None]*np.array([.097,.305,.409])
    ribs=(.5+.5*np.cos(finger))**41
    rgb+=ribs[...,None]*np.array([.188,.535,.439])
    for sign in (-1,1):
        curve=np.sin(9*v-.613)*.941+1.573+sign*.33*np.sin(v*37)
        radial=(.5+.5*np.cos(finger+sign*curve))**137
        rgb+=radial[...,None]*np.array([.22,.311,.19])*(v>.211)[...,None]
        rgb+=np.exp(-((vwave-.813+sign*.029)/.0052)**2)[...,None]*np.array([.907,.478,.042])
    # Minute luminous plankton drift beneath the ornate ribs.
    for _ in range(1734):
        x,y=rng.integers(0,768),rng.integers(31,368)
        r=2 if rng.random()<.16 else 1
        rgb[y-r:y+r,x-r:x+r]+=np.array([.557,.814,.423])*rng.uniform(.25,.94)
    rgba=np.concatenate((np.clip(rgb,0,1),np.ones((*t.shape,1))),axis=-1).astype('float32')
    img=bpy.data.images.new("Bioluminescence",768,384,alpha=False)
    img.pixels.foreach_set(rgba.ravel())
    img.update()
    img.pack()
    tree=materials[GEL].node_tree
    tex=tree.nodes.new("ShaderNodeTexImage")
    tex.image=img
    shader=tree.nodes.get("Principled BSDF")
    for socket in ('Base Color','Emission Color'):
        tree.links.new(tex.outputs['Color'],shader.inputs[socket])


def bell_at(t,u,offset=0):
    a=u*pi*.566
    base=16*t+.251*sin(13*u+3*t)
    r=sin(a)*(16.08+.638*cos(base)*sin(u*2.48)**2)+offset
    x=r*sin(t)
    y=36.66+13.42*cos(a)+.683*cos(base)*u**3+.226*sin(7*t)*u**2-x*.112
    return Vector((x,y,r*cos(t)))


def bell(p):
    ocean_map()
    n,m=176,44
    first=len(p.faces)
    for j in range(m):
        u=.001+.999*j/(m-1)
        row=p.verts([bell_at(i*tau/n,u) for i in range(n+1)])
        for i,idx in enumerate(row):
            p.uv[idx]=(i/n,u)
        if j==0:
            p.face(row[:-1],GEL)
        else:
            for i in range(n):
                p.face((row[i],row[i+1],prior[i+1],prior[i]),GEL)
        prior=row
    p.smooth.update(range(first,len(p.faces)))
    for i in range(16):
        t=tau*i/16
        p.cable(GOLD,[bell_at(t,j/19,.136) for j in range(1,20)],.093,6,1)
        p.cable(PEARL,[bell_at(t+.014,j/19,.219) for j in range(1,20)],.059,5,1)
        p.gem(SUN,bell_at(t,.467,.209),.228,n=7)
        p.gem(GOLD,bell_at(t,.994,.158),.573,.782,.833,9)
        p.gem(AQUA,bell_at(t,.993,.555),.236,.836,.917,7)
        for j in range(5):
            a=t+(j+.5)*tau/80
            center=bell_at(a,1,-.056)
            p.gem(TEAL if j%2 else GEL,center,.674,1.548,.815,7)
            p.gem(PEARL,center-Y*.682,.157,n=5)
        for k in range(1,3):
            q=t+k*tau/48
            p.gem(AQUA,bell_at(q,.754,.189),.121,n=5)
    for u,w,mat in [(.927,.165,GOLD),(.96,.148,AQUA),(1.,.211,JADE)]:
        p.cable(mat,[bell_at(tau*i/144,u,.118) for i in range(145)],w,5,1)
    for s in range(8):
        t=tau*s/8
        p.cable(GOLD,[bell_at(t,.987,-.431),radial(t+.043,14.37,33.78),
                      radial(t+.138,11.726,33.124),radial(t+.193,8.226,35.169)],.226,7,3)
    p.gem(JADE,(0,37.06,0),12.68,.443,1,27)
    for h,r,m in [(49.843,2.68,GOLD),(50.,2.028,SUN),(34.017,11.091,JADE),
                  (33.16,8.853,GOLD),(32.97,8.573,AQUA),(32.614,7.35,TEAL),
                  (32.118,6.86,SUN)]:
        p.ring(m,(0,h,0),r,.38,.32,n=48,a=X,b=-Z)


def current(t):
    return Vector((5.068*sin(5.757*t)+4.039*t,0,-2.278*sin(4.173*t)))*t


def jellyfish():
    p=Monument("Aurelia")
    bell(p)
    # Veils twist around a central hydraulic shaft. The edge glows in silhouette.
    for i in range(6):
        phase=tau*i/6
        length=[29.131,26.573,22.12,31.374,28.17,23.67][i]
        path=[]
        for k in range(46):
            f=k/45
            a=phase+1.721*f+.38*sin(f*12.846+2*phase)
            r=(4.382+1.638*sin(phase+f*9.216))*(1-f*.37)
            q=radial(a,r,34.168-f*length)+current(f)
            w=(1.95+.587*sin(k*1.698))*(1-f**1.64)+.049
            v=radial(a+f*7.673)
            t=radial(a+f*7.673+pi/2)
            row=p.verts([q+v*w*tan+t*w*thick for tan,thick in
                         [(-1,.023),(-.707,.198),(-.11,-.042),(.755,.202),(1,.001),
                          (.28,-.181),(-.72,-.14)]])
            path.append(tuple(q+v*w))
            if k:
                for j in range(7):
                    p.face((prior[j-1],prior[j],row[j],row[j-1]),
                           [AQUA,TEAL,JADE,TEAL,PEARL if i%3==1 else GOLD,JADE,TEAL][j])
            else:
                p.face(row[::-1],TEAL)
            prior=row
        p.face(prior,TEAL)
        p.sweep(PEARL if i%3 else SUN,[(*v,.117*(1-k/46)+.018) for k,v in enumerate(path)],5)
    for i in range(26):
        phase=tau*i/26
        length=rng.uniform(16.01,32.32)
        if i==4:
            length=34.08
        r=rng.uniform(7.33,14.334)
        path=[]
        for j in range(31):
            f=j/30
            a=phase+f*(.813*sin(phase)-.287)+.151*sin(14*f+phase)
            radius=r*(1-.536*f)+1.745*sin(9.13*f+phase)*f
            q=radial(a,radius,34.68-length*f)+current(f)
            width=(1-f*.843)*(.231 if i%3==0 else .092)
            path.append((*q,width))
        p.sweep([TEAL,PEARL,AQUA,JADE,SUN][i%5],path,6)
        for k in range(3+i%3,31,8):
            p.gem(GOLD if i%3==0 else AQUA,path[k][:3],.179,1.78,1,5)
        end=Vector(path[-1][:3])
        p.gem(SUN if i%4==0 else AQUA,end,.137,2.406,1,5)
    for i in range(8):
        t=tau*i/8
        p.cable(GOLD if i%2 else JADE,
                [radial(t,5.7,32.86),radial(t+.226,4.56,30.468),radial(t+.67,2.8,28.34),
                 radial(t+.856,2.35,25.717)],.301,6,5)
    p.gem(SUN,(0,29.832,0),3.026,1.497,1,16)
    for h,r,m in [(31.482,5.044,GOLD),(29.017,3.398,JADE),(28.684,3.417,SUN),
                  (26.708,2.412,GOLD)]:
        p.ring(m,(0,h,0),r,.328,.289,n=38,a=X,b=-Z)
    p.save(2)


def tabernacle(p,x,y,z,w,h,lit=SCARLET,trim=GOLD):
    # Narrow lancets have a pair of recessed panes below a single oculus.
    def pointed(width,top,d,m):
        verts=[(x-width,y,d),(x+width,y,d),(x+width,y+top*.74,d),
               (x+.68*width,y+top*.905,d),(x,y+top,d),(x-.68*width,y+top*.905,d),
               (x-width,y+top*.74,d)]
        p.face(p.verts(verts),m)
    pointed(w*.574,h*1.024,z,trim)
    pointed(w*.493,h*.985,z+.057,INK)
    pointed(w*.364,h*.91,z+.088,lit)
    p.box(JET,(x,y+h*.352,z+.133),w*.097,h*.733,.157)
    p.ring(INK,(x,y+h*.747,z+.139),w*.217,w*.103,.095,n=11)
    p.gem(SUN,(x,y+h*.749,z+.209),w*.073,n=5)


def tower(p,x,z,base,height,r,grand=False):
    y=base+height
    neck=y-height*.282
    n=8
    def profile(mat,chart):
        p.sweep(mat,[(x,h,z,w*r) for h,w in chart],n,X,pi/8)
    profile(JET,[(base,1.12),(base+1.3,1.137),(base+1.449,1),
                 (neck-1.271,.932),(neck-.931,1.073),(neck,.893)])
    profile(INK,[(neck-.023,.871),(neck+1.041,.84),(y-.723,.068),(y,.012)])
    for a,b,m in [(base+1.291,1.112,IRON),(neck-1.246,1.075,IRON),
                  (neck-1.038,1.068,GOLD),(neck-.186,.951,IRON),
                  (neck+.262,.922,GOLD)]:
        profile(m,[(a,b),(a+.117,b)])
    tiers=3 if grand else 2
    for k in range(tiers):
        b=base+1.62+(neck-base-3.028)*k/tiers
        h=(neck-base-3.028)/tiers
        for j in (-1,0,1) if grand else (0,):
            tabernacle(p,x+j*.329*r,b+.116,z+r*.936,r*(.249 if grand else .511),
                       h*.836,SCARLET if j==0 else BLOOD,GOLD if grand else IRON)
        profile(IRON,[(b-.127,1.022),(b+.044,1.024)])
        profile(GOLD,[(b-.046,1.038),(b+.038,1.038)])
    for i in range(8 if grand else 4):
        t=tau*i/(8 if grand else 4)
        d=radial(t)
        a=Vector((cos(t),0,-sin(t)))
        q=Vector((x,0,z))+d*r*.964
        if abs(sin(t))>.112:
            p.box(INK,q+Y*((base+neck)*.5),.23,neck-base,.314,a)
            p.box(GOLD if grand else IRON,q+d*.168+Y*((base+neck)*.5),.092,neck-base,.112,a)
        p.sweep(IRON,[(*(q+Y*(neck-.344)),r*.196),(*(q+Y*(neck+1.234)),r*.151),
                      (*(q+Y*(neck+.091*height)),.029)],5)
        p.cable(GOLD if i%2 else BLOOD,
                [(x+d.x*r*.774,neck+.356,z+d.z*r*.774),
                 (x+d.x*r*.59,neck+height*.097,z+d.z*r*.59),
                 (x+d.x*.12,y-.389,z+d.z*.12)],.092 if grand else .059,5,1)
    p.gem(SUN if grand else LILAC,(x,y-.271,z),.191,1.728,1,6)
    p.sweep(GOLD,[(x,y-.761,z,.161),(x,y+1.234,z,.014)],6)
    if grand:
        for i in (-1,1):
            p.cable(GOLD,[(x+i*r*.451,neck+1.941,z+.36*r),
                        (x+i*r*1.271,neck+1.522,z),
                        (x+i*r*1.214,neck+4.835,z), (x+i*r*.388,neck+6.058,z)],.095,5,4)
        p.ring(GOLD,(x,y-3.896,z),r*.808,.161,.127,n=24,a=X,b=-Z)
        p.ring(SCARLET,(x,y-3.743,z),r*.771,.072,.074,n=24,a=X,b=-Z)


def rose(p,center,r):
    x,y,z=center
    p.sweep(INK,[(x,y,z-.603,r),(x,y,z+.039,r)],31)
    for radius,w,m in [(1,.073,GOLD),(.869,.061,BLOOD),(.799,.031,SUN),(.344,.051,GOLD)]:
        p.ring(m,(x,y,z+.116),r*radius,r*w,.25,n=29)
    for j in range(12):
        t=tau*j/12
        v=Vector((cos(t),sin(t),0.))
        a=Vector((-sin(t),cos(t),0.))
        q=Vector(center)+Z*.26
        p.plate(SCARLET if j%2 else LILAC,[q+v*.31*r,q+v*.504*r+a*.093*r,
                q+v*.777*r,q+v*.508*r-a*.093*r],.086,.103)
        p.box(GOLD,q+v*.546*r+a*.113*r,.033*r,.423*r,.128,a,-v)
    p.gem(SUN,(x,y,z+.428),r*.194,1,.553)


def eclipse(p):
    # A dark stellar disc occupies the gap between the two tallest spires.
    c=Vector((0,34.097,-1.051))
    p.gem(INK,c,8.276,1,.289,n=54)
    for r,w,mat in [(8.336,.473,SCARLET),(8.647,.203,SUN),(9.672,.116,GOLD),
                    (10.208,.086,BLOOD),(10.734,.105,GOLD)]:
        p.ring(mat,c+Z*.161,r,w,.395,n=83)
    for j in range(52):
        a=tau*j/52
        v=Vector((cos(a),sin(a),0.))
        f=Vector((-sin(a),cos(a),0.))
        h=rng.uniform(.98,3.381)+(1.113 if j%5==0 else 0)
        r=rng.uniform(.198,.614)
        def at(u,w,d):
            return c+v*(u*h+8.118)+f*w*h+Z*d
        path=[(*at(0,0,.22),r),(*at(.21,-.046,.374),r*.843),
              (*at(.504,.121,.42),r*.682),(*at(.731,.057,.319),r*.351),
              (*at(1,.224,.404),.013)]
        p.sweep(BLOOD if j%3 else SCARLET,path,5,Z)
        p.sweep(SUN if j%5==1 else SCARLET,
                [(*at(0,0,.751),.163),(*at(.297,.033,.868),r*.471),
                 (*at(.575,.162,.76),r*.197),(*at(.904,.169,.533),.012)],5,Z)
        if j%4==0:
            p.box(GOLD,c+v*10.194+Z*.528,1.497,.128,.182,v,f)
            p.gem(SUN,c+v*10.74+Z*.614,.171,n=6)
    # Iris filaments and two engraved arcs of the eyelid.
    for s in (1,-1):
        for k in range(4):
            points=[]
            for j in range(27):
                t=j/26
                x=(t*2-1)*(8.13-.13*k)
                y=sin(t*pi)**.934*(4.505+k*.881)
                points.append((x,c.y+s*y,2.606-.173*k))
            p.cable([GOLD,SCARLET,BLOOD,GOLD][k],points,[.229,.136,.072,.108][k],6,1)
        for j in range(11):
            x=(j/10-.5)*12.678
            y=cos(x/16*pi)
            p.cable(GOLD,[(x,c.y+s*y*5.484,2.334),
                          (x*1.143,c.y+s*y*6.328,2.191),
                          (x*1.196,c.y+s*y*7.196,2.131)],.082,5,1)
    center=Vector((0,c.y,2.642))
    p.gem(BLOOD,center,4.183,1.,.204,n=39)
    p.ring(SCARLET,center+Z*.901,3.947,.316,.28,n=62)
    p.ring(SUN,center+Z*1.042,3.604,.137,.187,n=62)
    for j in range(39):
        a=tau*j/39
        v=Vector((cos(a),sin(a),0))
        f=Vector((-sin(a),cos(a),0))
        p.sweep(SUN if j%4==0 else SCARLET,
                [(*(center+v*3.628+Z*1.132),.124),
                 (*(center+v*2.746+Z*1.167+f*.088),.205),
                 (*(center+v*rng.uniform(.677,1.951)+Z*1.187-f*.21),.036)],5,Z)
    p.gem(SUN,center+Z*1.322,2.21,1.362,.183,n=32)
    p.plate(INK,[(0,c.y+4.171,4.722),(1.18,c.y+.331,4.721),
                 (.71,c.y-2.239,4.719),(0,c.y-4.229,4.727),
                 (-.704,c.y-2.239,4.718),(-1.191,c.y+.331,4.721)],.28,.243)
    p.plate(SCARLET,[(0,c.y+2.121,5.004),(.196,c.y,5.017),
                     (0,c.y-2.434,5.027),(-.164,c.y,5.021)],.133,.12)


def basilica():
    p=Monument("The Red Basilica")
    # The city hangs below its keep in successive fractured tiers.
    for y,r,t,m in [(7.92,11.71,3.54,INK),(8.976,15.712,1.675,JET),
                    (9.552,18.937,1.814,IRON),(10.468,19.228,.24,GOLD),
                    (10.896,19.372,.678,JET),(11.187,19.556,.165,BLOOD)]:
        p.sweep(m,[(0,y-t*.5,-1.781,r,r*.438),(0,y+t*.5,-1.781,r,r*.438)],20)
    for i in range(34):
        t=tau*i/34
        x=16.91*sin(t)
        z=6.744*cos(t)-1.76
        y=1.332+abs(x)*.334+rng.uniform(-.49,2.539)
        p.sweep(INK if i%3 else JET,[(x,10.17,z,2.052),(x*.943,8.461,z*.92,1.852),
                                  (x*.921,y,z*.839,.042)],6)
        p.cable(GOLD if i%3 else LILAC,[(x,9.877,z+1.712),(x*.917,8.136,z*.968+1.106),
                               (x*.921,y+.348,z*.872)],.091,4,1)
    for h,r,mat in [(9.819,19.197,INK),(10.039,19.244,GOLD),(9.507,19.061,BLOOD),
                    (8.523,17.851,GOLD),(8.216,17.741,SCARLET)]:
        p.sweep(mat,[(0,h-.071,-1.781,r,r*.444),(0,h+.081,-1.781,r,r*.444)],36)
    for i in range(38):
        t=tau*i/38
        x,z=18.861*sin(t),8.528*cos(t)-1.781
        p.sweep(JET,[(x,9.52,z,.589),(x*.967,8.882,z*.951,.48),
                    (x*.902,6.147+.936*cos(t*8),z*.849,.011)],5)
        p.gem(SCARLET if i%3 else LILAC,(x,9.556,z),.186,1.06,n=6)
    p.box(INK,(0,14.376,.063),21.151,7.446,9.863)
    p.box(JET,(0,17.625,.533),19.521,1.317,10.293)
    p.box(GOLD,(0,17.989,.979),19.974,.192,10.213)
    for s in (-1,1):
        for i,(x,z,h,r,grand) in enumerate([
             (13.134,-1.139,37.921,2.103,True),(17.331,-4.169,29.898,1.871,True),
             (20.963,-2.051,22.714,1.346,False),(15.284,2.231,21.613,1.617,False),
             (11.086,2.871,17.311,1.676,False),(8.25,4.736,15.077,1.224,False),
             (5.961,5.21,12.311,.974,False),(10.512,-5.666,21.46,1.457,False)]):
            tower(p,x*s,z,10.8,h,r,grand)
        p.box(IRON,(19.531*s,10.701,-1.772),6.094,1.095,4.838)
        p.box(GOLD,(19.631*s,11.089,-1.772),6.458,.122,4.843)
        for k in range(3):
            p.cable(GOLD if k==0 else JET,[(21.09*s,10.811,-.342-k*1.192),
                    (18.917*s,7.503,-.274-k*1.281),(15.356*s,6.411,-.028-k*1.341),
                    (11.963*s,7.194,-.128-k*1.633)],.191 if k==0 else .471,6,3)
        for i in range(3):
            z=2.413-i*.719
            for h,m,w in [(0.,JET,.489),(.453,GOLD,.121),(-.479,LILAC,.068)]:
                p.cable(m,[(12.69*s,36.983+h,z),(13.97*s,33.149+h,z),
                        (17.291*s,29.641+h,z),(20.711*s,28.201+h,z)],w,6,4)
        for x,h,r in [(13.221,36.915,.543),(16.177,30.731,.434),(20.578,28.356,.611)]:
            p.sweep(IRON,[(s*x,20.101,2.427,r),(s*x,h+.132,2.427,r*.934),
                          (s*x,h+3.357,2.427,.022)],6)
            p.sweep(GOLD,[(s*x,h-.314,2.427,r*1.11),(s*x,h+.342,2.427,r*1.096)],7)
            p.gem(LILAC,(s*x,h-2.951,2.431),.122,1.916,n=6)
            p.gem(SCARLET,(s*x,h+.289,2.446+r),.159,2.113,n=6)
        for i in range(9):
            a=(i+.741)/9.9
            x=s*(13.146+7.426*a)
            y=28.265+7.786*(1-a)**2.306
            p.sweep(GOLD,[(x,y-1.351,2.487,.044),(x,y+.072,2.487,.098),
                          (x,y+2.356,2.487,.027)],5)
            p.gem(SUN if i%3==0 else LILAC,(x,y-.897,2.548),.101,1.437,n=5)
        for i in range(4):
            tabernacle(p,s*(3.512+i*1.49),11.94,5.137,1.044,5.481)
        for i in range(3):
            x=4.478+i*1.163
            p.cable(GOLD,[(s*x,11.913,6.431),(s*x,18.773,6.46),
                    (s*x*.741,21.149,6.418),(0,24.799+i*.621,6.562)],.115,6,4)
            p.sweep(JET,[(x*s,11.983,6.377,.564),(x*s,20.412,6.384,.427),
                         (x*s,23.161+i*1.118,6.313,.015)],7)
            p.gem(LILAC,(s*x,21.576,6.59),.166,n=6)
    p.plate(JET,[(-5.374,17.417,5.904),(-5.304,20.391,5.926),
            (0,25.153,5.961),(5.304,20.391,5.926),(5.374,17.417,5.904)],6.128,.489)
    tabernacle(p,0,11.236,5.757,3.967,5.883,SCARLET)
    rose(p,(0,20.046,6.739),2.722)
    eclipse(p)
    p.save(3)


def preview(folder):
    def aim(obj):
        obj.rotation_euler=(Vector((0,0,25))-obj.location).to_track_quat('-Z','Y').to_euler()

    def light(name,xyz,rgb,power,size):
        data=bpy.data.lights.new(name,'AREA')
        data.energy,data.color,data.shape,data.size=power,rgb,'DISK',size
        obj=bpy.data.objects.new(name,data)
        scene.collection.objects.link(obj)
        obj.location=xyz
        aim(obj)

    scene.world=bpy.data.worlds.new("Night")
    scene.world.node_tree.nodes.get("Background").inputs["Color"].default_value=(.012,.022,.059,1)
    scene.render.engine='CYCLES'
    scene.cycles.samples=4
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1280
    scene.render.resolution_y=842
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG'
    light("Key",(-30,-66,75),(.6,.87,1),103000,38)
    light("Horizon",(27,16,44),(1,.061,.215),133000,32)
    light("Sky",(-24,17,56),(.014,.427,1),139000,22)
    cam=bpy.data.cameras.new("Projection")
    cam.lens=48
    scene.camera=bpy.data.objects.new("Projection",cam)
    scene.collection.objects.link(scene.camera)
    scene.camera.location=(-18,-117,12.1)
    aim(scene.camera)
    for obj in models:
        for other in models:
            other.hide_render=other!=obj
        obj.location.x=0
        scene.render.filepath=str(Path(folder)/f"{obj.name}.png")
        bpy.ops.render.render(write_still=True)


def studio():
    for i,obj in enumerate(models):
        obj.location.x=(i-1)*75
    for area in bpy.context.screen.areas:
        if area.type=='VIEW_3D':
            space=area.spaces.active
            space.region_3d.view_location=(-8,0,25)
            space.region_3d.view_distance=192
            space.region_3d.view_rotation=(.7071068,.7071068,0,0)
            space.shading.color_type='MATERIAL'
            space.overlay.show_overlays=False
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/"vistas.blend"),compress=True)
    if "--" in sys.argv:
        preview(sys.argv[sys.argv.index("--")+1])


if __name__ == "__main__":
    seraph()
    jellyfish()
    basilica()
    studio()
