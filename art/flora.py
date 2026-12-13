"""Grow six decorative assets. Run blender -b --factory-startup -P art/flora.py.

Pass -- /path/to/preview-directory for two renders of each assembly.
Model in metres. Blender Z becomes Bevy Y on export.
"""
from pathlib import Path
from math import pi, tau, sqrt, cos, sin
from random import Random
import json
import sys

import bpy
from mathutils import Vector as V

ART=Path(__file__).resolve().parent
OUT=ART.parent/'assets'
OUT.mkdir(exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.filepaths.save_version=0
scene=bpy.context.scene
Z=V((0,0,1))
X=V((1,0,0))
Y=V((0,1,0))
O=V((0,0,0))
rng=Random(9)
u=rng.uniform
pick=rng.choice


def polar(a,r,z=0.):
    return V((r*cos(a),r*sin(a),z))


def color(code):
    return tuple((int(code[k:k+2],16)/255.)**2.2 for k in (0,2,4))+(1.,)


def surface(name,base,metal,rough,light=None,power=0.):
    mat=bpy.data.materials.new(name)
    mat.diffuse_color=color(base)
    if mat.node_tree is None:mat.use_nodes=True
    mat.use_backface_culling=False
    sh=mat.node_tree.nodes.get('Principled BSDF')
    sh.inputs['Base Color'].default_value=color(base)
    sh.inputs['Metallic'].default_value=metal
    sh.inputs['Roughness'].default_value=rough
    if light:
        sh.inputs['Emission Color'].default_value=color(light)
        sh.inputs['Emission Strength'].default_value=power
    return mat


BARK=surface("Tempered bark","342839",.61,.43,"27152E",.23)
EDGE=surface("Copper ridges","81505D",.72,.29,"562739",.23)
PINK=surface("Sakura / Dusk","BC246E",.065,.73,"D81364",.37)
ROSE=surface("Sakura / Petal","FF6590",.045,.54,"FE306F",1.09)
SNOW=surface("Sakura / Dust","FFF1F2",.028,.32,"FF83C8",3.15)
STEM=surface("Cache / Leaves","124847",.26,.59,"0B7763",.32)
DEEP=surface("Cache / Veins","1E9288",.33,.40,"00A789",.8)
GLOW=surface("Cache / Lumen","61FFDB",.14,.31,"21FFD2",2.35)
CITRUS=surface("Cache / Spots","FFC161",.16,.39,"FF8A22",2.28)
CROWN=surface("Cache / Gills","1083B0",.36,.38,"1764C4",.56)
COAL=surface("Godhead / Cinder","302734",.43,.58,"300E1C",.21)
OXIDE=surface("Godhead / Ash","874138",.57,.37,"842318",.26)
RED=surface("Godhead / Crystals","DC122B",.37,.35,"FF0418",1.34)
GOLD=surface("Godhead / Globe","FF851D",.11,.34,"FF610D",3.2)
EMBER=surface("Godhead / Flame","FFDA64",.05,.24,"FFB02D",5.4)


class Mesh:
    def __init__(self):
        self.verts=[]
        self.faces=[]
        self.mats=[]

    def points(self,pts):
        start=len(self.verts)
        self.verts.extend(V(p) for p in pts)
        return list(range(start,len(self.verts)))

    def face(self,indices,mat):
        self.faces.append(tuple(indices))
        self.mats.append(mat)

    def polygon(self,mat,points):
        self.face(self.points(points),mat)

    def link(self,a,b,mat):
        for j in range(len(a)):
            m=mat(j) if callable(mat) else mat
            self.face([a[j-1],a[j],b[j],b[j-1]],m)

    def bark(self,mat,rows,n=7,edge=None,roll=0.,close=True):
        centers=[V(row[:3]) for row in rows]
        guide=X
        prev=None
        for i,(c,row) in enumerate(zip(centers,rows)):
            d=(centers[min(len(rows)-1,i+1)]-centers[max(0,i-1)]).normalized()
            if abs(d.dot(guide))>.97:guide=Z if abs(d.z)<.76 else Y
            side=d.cross(guide).normalized()
            guide=side.cross(d).normalized()
            ring=[]
            for j in range(n):
                a=tau*j/n+roll*i
                r=row[3]*(1.+.12*sin(j*2.129+i*.29) if edge else 1.)
                ring.append(c+(guide*cos(a)+side*sin(a))*r)
            v=self.points(ring)
            if prev:
                self.link(prev,v,(lambda j:edge if j%5==1 else mat) if edge else mat)
            elif close:self.face(v[::-1],mat)
            prev=v
        if close:self.face(prev,mat)

    def rod(self,mat,a,b,r,n=4):
        self.bark(mat,[(*a,r),(*b,r)],n,close=False)

    def thorn(self,mat,root,tip,width,edge=None,n=4):
        root,tip=V(root),V(tip)
        axis=(tip-root).normalized()
        d=axis.orthogonal().normalized()*width
        e=axis.cross(d)
        verts=self.points([root+d*cos(i*tau/n)+e*sin(i*tau/n) for i in range(n)])
        end=self.points([tip])[0]
        for i in range(n):
            self.face([verts[i-1],verts[i],end],edge if edge and i==1 else mat)

    def gem(self,mat,p,w,h=None,edge=None,n=4):
        h=h if h is not None else w*1.34
        ring=self.points([V(p)+polar(i*tau/n,w) for i in range(n)])
        up,down=self.points([V(p)+Z*h,V(p)-Z*h])
        for i in range(n):
            self.face([ring[i-1],ring[i],up],edge if edge and i%2==0 else mat)
            self.face([ring[i],ring[i-1],down],mat)

    def row(self,mat,rows,n=9,close=True):
        prev=None
        for i,(p,r) in enumerate(rows):
            v=self.points([V(p)+polar(j*tau/n,r) for j in range(n)])
            if prev:self.link(prev,v,mat if not isinstance(mat,list) else mat[i-1])
            elif close:self.face(v[::-1],mat if not isinstance(mat,list) else mat[0])
            prev=v
        if close:self.face(prev,mat if not isinstance(mat,list) else mat[-1])

    def save(self,name,scale=None):
        if scale:
            height=max(p.z for p in self.verts)
            for p in self.verts:p*=scale/height
        for p in self.verts:
            p.z=max(0.,p.z)
        mesh=bpy.data.meshes.new(name)
        mesh.from_pydata(self.verts,[],self.faces)
        used=list(dict.fromkeys(self.mats))
        for m in used:mesh.materials.append(m)
        mesh.polygons.foreach_set('material_index',[used.index(m) for m in self.mats])
        assert not mesh.validate()
        mesh.update()
        mesh.calc_loop_triangles()
        print(name,"triangles",len(mesh.loop_triangles),"materials",len(used),flush=True)
        obj=bpy.data.objects.new(name,mesh)
        scene.collection.objects.link(obj)
        bpy.ops.object.select_all(action='DESELECT')
        obj.select_set(True)
        bpy.context.view_layer.objects.active=obj
        path=OUT/(name+'.glb')
        bpy.ops.export_scene.gltf(filepath=str(path),export_format='GLB',export_yup=True,
            use_selection=True,export_cameras=False,export_lights=False,export_animations=False,
            export_texcoords=False,export_vertex_color='NONE')
        b=path.read_bytes()
        doc=json.loads(b[20:20+int.from_bytes(b[12:16],'little')])
        prim=doc['meshes'][0]['primitives']
        n=sum(doc['accessors'][pr['indices']]['count'] for pr in prim)//3
        xyz=[pr['attributes']['POSITION'] for pr in prim]
        low=[min(doc['accessors'][i]['min'][j] for i in xyz) for j in range(3)]
        high=[max(doc['accessors'][i]['max'][j] for i in xyz) for j in range(3)]
        assert n < (1500 if name.startswith('bloom') else 8000)
        assert 3<=len(prim)<=5 and low[1]==0
        print(name,"glTF",n,"bounds",*[tuple(round(v,2) for v in p) for p in [low,high]],flush=True)
        return obj


def foot(m,radius,mat,edge,count=7):
    for i in range(count):
        angle=i*tau/count+u(-.14,.14)
        length=radius*u(.62,1.15)
        m.bark(mat,[(0,0,.89,radius*.156),
                    (*polar(angle,.31*length,.37),radius*.14),
                    (*polar(angle+.21,.59*length,.15),radius*.084),
                    (*polar(angle+.29,.84*length,.11),radius*.039),
                    (*polar(angle+.17,length,.027),.014)],6,edge,.19)


def petals(m,p,w,small=False):
    yaw=u(0,tau)
    axis=polar(yaw,1)
    side=Z.cross(axis)
    for j in range(4 if small else 5):
        a=tau*j/(4 if small else 5)
        tip=p+(axis*cos(a)+side*sin(a)+Z*u(.16,.91))*w*u(.81,1.1)
        stem=p.lerp(tip,.67)
        half=(axis*sin(a)-side*cos(a))*w*.36
        m.polygon(pick([ROSE,SNOW,ROSE]),[p,stem-half,tip,stem+half])


def tuft(m,p,r,n=107):
    # Large wind-shaped cushions support irregular layers of loose blooms.
    for j in range(4):
        a=j*2.31
        c=p+polar(a,r*u(.19,.61),r*u(-.16,.16))
        spread=r*u(.36,.70)
        verts=m.points([c+V((cos(k*tau/8)*spread*1.18,sin(k*tau/8)*spread,
                             u(-.16,.16)*spread))*u(.82,1.21) for k in range(8)])
        top,bottom=m.points([c+V((.13,.08,.48))*spread,c-V((.14,.10,.36))*spread])
        for k in range(8):
            m.face((verts[k-1],verts[k],top),pick((ROSE,ROSE,PINK,ROSE)))
            m.face((verts[k],verts[k-1],bottom),pick((PINK,PINK,ROSE)))
    for k in range(n):
        a=u(0,tau)
        f=sqrt(rng.random())
        base=p+V((1.34*cos(a)*f,sin(a)*f,
                  u(-.39,.47)*(1.-f*.52)+.10*cos(3*a)))*r
        w=r*u(.093,.28)
        v=polar(u(0,tau),w,u(-w*.41,w*.78))
        b=Z.cross(v)*.60+Z*u(-w*.47,w*.53)
        m.polygon(pick((ROSE,ROSE,PINK,SNOW) if k%3 else (ROSE,ROSE,PINK)),
                  [base-v,base+b,base+v])
    for _ in range(4):
        a=u(0,tau)
        petals(m,p+polar(a,r*u(.55,.94),r*u(-.22,.28)),r*.142)


def curtain(m,p,r):
    length=u(.68,2.69)*r
    finish=p+V((length*.046,length*.012,-length))
    m.rod(ROSE,p,finish,.0078*r,3)
    for i in range(4):
        spot=p.lerp(finish,(i+.90)*.256)
        m.gem(SNOW,spot,r*(.022+.006*i),r*(.069+.01*i),n=3)
    m.gem(ROSE,finish-Z*.21*r,r*.053,r*.092,SNOW,4)


def sakura(m):
    foot(m,2.09,BARK,EDGE)
    trunk=[(0,0,0,.84),(-.22,.06,.6,.61),(-.19,.23,1.36,.502),
           (.46,.14,2.45,.422),(.62,-.016,3.16,.35),(.04,-.12,4.18,.29),
           (.28,-.25,5.14,.26),(1.19,.09,6.12,.175),(1.43,.22,7.13,.117),
           (2.22,.07,7.58,.04)]
    m.bark(BARK,trunk,11,EDGE,.284)
    for i in range(4):
        trace=[]
        for j,row in enumerate(trunk[:-1]):
            c=V(row[:3])
            v=polar(i*pi*.5+j*.44,row[3]*.95)
            trace.append((*(c+v),(.133 if i%2 else .085)*(1-j*.099)))
        m.bark(EDGE if i%2 else BARK,trace,n=5,roll=.26)
        if not i%2:
            m.bark(ROSE,[(*(V(node[:3])+polar(i*pi*.5+j*.44,node[3])),.013) for j,node in enumerate(trace)],n=3)
    # A windswept, asymmetric crown in three overlapping tiers.
    ends=[(3,(-3.85,-.76,4.66),1.16),(4,(4.15,-.91,4.87),1.21),
          (4,(-.15,2.92,5.06),1.37),(4,(.87,-2.68,5.17),1.14),
          (5,(-2.34,.44,5.97),1.38),(6,(3.39,1.65,6.22),1.18),
          (6,(2.39,-1.54,6.56),1.17),(7,(-.32,-.15,7.33),1.36),
          (7,(2.25,.16,7.77),1.23),(5,(-1.76,-2.06,5.71),1.1)]
    for k,(joint,goal,r) in enumerate(ends):
        start=V(trunk[joint][:3])
        end=V(goal)
        along=(end-start).normalized()
        sideways=Z.cross(along).normalized()
        c=start.lerp(end,.324)+Z*.45+sideways*u(-.46,.46)
        d=start.lerp(end,.664)-Z*.27+sideways*u(-.57,.57)
        width=.23-.0105*k
        m.bark(BARK,[(*start,width),(*c,width*.69),(*d,width*.44),
                     (*end.lerp(d,.21),width*.21),(*end,.021)],6,EDGE,.24)
        tuft(m,end,r,118)
        secondary=d+sideways*u(.64,1.12)*(-1 if k%2==0 else 1)+Z*u(.51,1.22)
        m.bark(BARK,[(*c,width*.61),(*c.lerp(secondary,.48)+sideways*.24,width*.39),
                     (*secondary,.027)],5,EDGE,.23)
        tuft(m,secondary,r*.76,77)
        for _ in range(3):
            source=end.lerp(d,u(.26,.81))
            extra=source+polar(u(0,tau),u(.44,1.09),u(.35,.88))
            m.bark(BARK,[(*source,.044),(*source.lerp(extra,.58)+sideways*.12,.027),
                         (*extra,.007)],3,close=False)
            petals(m,extra,.117)
        curtain(m,end-Z*.12,1.)
        if k%2:curtain(m,secondary-Z*.16,.84)
    for i in range(2):
        winding=[]
        for k in range(3,31):
            t=k/6
            n=int(t)
            a,b=trunk[n:n+2]
            center=V(a[:3]).lerp(V(b[:3]),t-n)
            span=a[3]+(b[3]-a[3])*(t-n)
            winding.append((*(center+polar(.294*k+i*.38,span*1.12)),.029-.008*i))
        m.bark(EDGE if i==0 else SNOW,winding,4 if not i else 3,close=False)
    for angle,length,height in ((2.28,1.65,3.47),(-.83,1.51,2.99)):
        hub=V(trunk[2][:3])
        elbow=polar(angle,length*.53,height-.6)
        tip=polar(angle+.3,length,height)
        m.bark(BARK,[(*hub,.126),(*elbow,.072),(*tip,.022)],5,EDGE,.19)
        for i in range(6):
            base=elbow.lerp(tip,i/7)
            p=base+polar(i*2.61,.19,.24)
            m.rod(EDGE,base,p,.015,3)
            petals(m,p,.128)
        curtain(m,tip,.611)
    for j in range(78):
        p=polar(u(0,tau),u(1.,4.45),u(.5,5.))
        w=u(.025,.083)
        m.polygon(pick((PINK,ROSE,SNOW)),[p-X*w,p+Y*w+Z*w,p+X*w*.66])


def iris(m,p,r):
    for i in range(7):
        a=i*tau/7
        tip=p+polar(a,r*u(.68,1.24),r*u(.56,1.32))
        mid=p.lerp(tip,.53)+Z*.091
        flank=polar(a+pi*.5,r*.22)
        m.polygon(ROSE,[p,mid-flank,tip,mid])
        m.polygon(SNOW,[p,mid,tip,mid+flank])
    m.gem(SNOW,p+Z*r*.68,r*.166,r*.69)


def sakura_bloom(m):
    for i in range(9):
        a=i*tau/9
        base=polar(a,u(.07,.46),.015)
        top=base+polar(a+.54,u(.08,.48),u(.45,1.24))
        elbow=base.lerp(top,.43)+polar(a+.56,.18)
        m.bark(BARK,[(*base,.045),(*elbow,.031),(*top,.016)],4,EDGE,.22)
        iris(m,top,u(.17,.31))
        for j in (-1,1):
            mid=elbow.lerp(top,.41)
            tip=mid+polar(a+j*.85,.35,.22)
            m.polygon(PINK,[elbow,mid,tip,mid-Z*.069])
            petals(m,tip,.104,True)
    for i in range(39):
        a=i*2.41
        m.thorn(pick([BARK,EDGE,PINK]),polar(a,u(0,.38),.08),polar(a,u(.57,.94),u(.18,.77)),.080,PINK,3)


def fungus(m,p,h,r,angle,n):
    bend=polar(angle,h*.136)
    top=p+Z*h+bend
    m.bark(STEM,[(*p,r*.29),(*p+Z*h*.22-bend*.22,r*.16),
                 (*p+Z*h*.56+bend*.21,r*.10),(*top-Z*r*.28,r*.185),
                 (*top,r*.21)],6,DEEP,.27)
    m.row([CROWN,GLOW,DEEP,CROWN,GLOW],[(top-Z*r*.24,r*.12),(top-Z*r*.054,r*.94),
            (top,r),(top+Z*r*.166,r*.87),(top+Z*r*.32,r*.50),(top+Z*r*.41,r*.104)],n)
    for j in range(n):
        a=tau*j/n
        center=top+polar(a,r*.25,-r*.31)
        m.polygon(DEEP if j%3 else CITRUS,[center,top+polar(a-.11,r*.94,-r*.047),
                    top+polar(a+.11,r*.94,-r*.047),top-Z*r*.21])
        if j%2==0:
            b=top+polar(a,r*.62,r*.282)
            m.gem(CITRUS,b,r*.076,r*.047,n=3)
            if n>=12:
                spot=top+polar(a+.33,r*.902,-r*.32)
                m.rod(DEEP,spot,top+polar(a+.33,r*.90,0),r*.012,3)
                m.gem(GLOW,spot,r*.026,r*.072,n=3)
    m.gem(CITRUS,top+Z*r*.43,r*.11,r*.105)


def frond(m,base,a,h,w,steps,leaves):
    out=polar(a,1.)
    across=Z.cross(out)
    # Unfold a fiddlehead. The stalk curls over its outermost leaf.
    arch=base+Z*(h*.764)+out*w*.68
    path=[]
    for j in range(steps):
        t=j/(steps-1)
        p=base+Z*h*(.741*t+.023*t**3)+out*w*(.68*t*t-.181*sin(pi*t))+across*h*.028*sin(4*t)
        path.append((*p,h*(.028-.017*t)))
    for j in range(1,16):
        t=j/15
        theta=5.73*t
        b=h*(.117-.092*t)
        p=arch+out*(h*.117-b*cos(theta))+Z*b*sin(theta)
        path.append((*p,h*(.011-.006*t)))
    m.bark(DEEP,path,5,STEM,.115)
    m.bark(GLOW,[(*(V(q[:3])+across*q[3]),q[3]*.218) for q in path],3,close=False)
    m.gem(CITRUS,V(path[-1][:3]),h*.023,h*.034,n=5)
    for j in range(1,leaves+1):
        t=j/(leaves+1)
        p=V(path[round(t*(steps-1))][:3])
        width=h*.238*(.24+.76*sin(pi*(.10+t*.86)))
        for s in (-1,1):
            tip=p+across*width*s+out*width*.32+Z*h*(.049+.033*t)
            mid=p.lerp(tip,.55)+Z*width*.078
            d=(out*.66+Z*.41)*width*.245
            front=p.lerp(tip,.75)+Z*width*.035
            m.polygon(STEM,[p,mid-d,front,tip])
            m.polygon(DEEP,[p,mid,tip,mid+d])
            m.polygon(GLOW,[p,tip,mid+d*.18])
            m.polygon(CITRUS if j>leaves-2 else GLOW,[mid-d,tip,front])
            if j%3==0:m.gem(CITRUS,tip,.039,.061,n=3)


def garden(m):
    for i,(a,h,w) in enumerate([(3.1,8.95,2.97),(.31,8.06,2.52),(1.73,7.21,2.49),
                                (4.82,5.76,2.07),(2.21,5.38,3.87),(-.77,4.43,3.08)]):
        frond(m,polar(a,.27,.012),a,h,w,15,13)
    for i in range(8):
        a=i*2.398
        size=1.-.074*i
        fungus(m,polar(a,.31+.28*i,.01),5.3*size**1.67,1.34*size,a,14 if i<4 else 9)
    for i in range(47):
        a=i*2.38
        p=polar(a,u(.1,1.1),.022)
        m.thorn(STEM,p,p+polar(a,u(.46,1.66),u(1.34,2.61)),u(.081,.21),DEEP)
    for i in range(55):
        m.gem(GLOW if i%3 else CITRUS,polar(i*2.4,u(.19,2.73),u(.85,6.85)),u(.016,.047),n=3)


def patch(m):
    for i in range(3):
        a=i*2.3
        fungus(m,polar(a,.21+i*.115,.012),1.31-i*.302,.482-i*.074,a,7)
    for i in range(2):
        frond(m,polar(i*2.31,.39,.023),i*2.31,u(.92,1.23),.58,6,4)
    for j in range(12):
        a=j*2.36
        m.thorn(STEM,polar(a,.33,.06),polar(a,.72,u(.33,.68)),.052,DEEP)


def lantern(m,attach,length,r,n=8):
    loc=attach-Z*length
    m.rod(OXIDE,attach,loc+Z*r,r*.071,3)
    m.row([COAL,OXIDE,GOLD,EMBER,GOLD,OXIDE,COAL],[(loc-Z*r*1.48,r*.32),(loc-Z*r*1.17,r*.48),
            (loc-Z*r*1.05,r*.72),(loc-Z*r*.34,r),(loc+Z*r*.34,r),(loc+Z*r*1.02,r*.71),
            (loc+Z*r*1.14,r*.93),(loc+Z*r*1.51,r*.28)],n)
    for j in range(n):
        a=tau*j/n
        m.polygon(COAL,[loc+polar(a-.101,r*.722,r*1.05),loc+polar(a+.101,r*.722,r*1.05),
                           loc+polar(a+.069,r*1.084),loc+polar(a-.069,r*1.084)])
        m.polygon(COAL,[loc+polar(a-.101,r*.722,-r*1.05),loc+polar(a+.101,r*.722,-r*1.05),
                           loc+polar(a+.069,r*1.084),loc+polar(a-.069,r*1.084)])
    for z in [-.37,.37]:
        m.row(COAL,[(loc+Z*r*(z-.057),r*1.025),(loc+Z*r*(z+.057),r*1.025)],n,False)
    m.gem(RED,loc-Z*r*1.72,r*.23,r*.32)
    m.thorn(RED,loc-Z*r*1.83,loc+polar(.4,.21*r,-r*3.54),r*.129,GOLD,3)


def spire(m,base,angle,h,r):
    peak=base+polar(angle,h*.41,h)
    elbow=base.lerp(peak,.59)+Z*h*.071
    m.bark(RED,[(*base,r*.57),(*elbow,r),(*peak,.002)],5,COAL,.21)
    m.thorn(GOLD,base+polar(angle+.8,r*.42,h*.025),peak-Z*h*.17,r*.25,OXIDE,3)


def spirit(m,p,h):
    rows=[]
    for j in range(7):
        t=j/6
        point=p+polar(4.4*t,h*.17*t,h*t)
        rows.append((*point,h*(.119*(1.-t)+.004)))
    m.bark(GOLD,rows,4,RED,.36)
    m.gem(EMBER,p+Z*h*.128,h*.145,h*.21,n=5)


def revenant(m):
    foot(m,2.8,COAL,OXIDE,9)
    trunk=[(0,0,0,.884),(.078,.018,1.22,.671),(-.61,.14,2.57,.516),
           (-.36,-.11,3.28,.473),(.58,.052,4.51,.361),(.45,.22,5.52,.29),
           (.81,.25,6.42,.183),(.61,.26,7.72,.14),(.82,.11,8.65,.084),(.60,-.1,9.25,.002)]
    m.bark(COAL,trunk,10,OXIDE,.241)
    for j in range(4):
        trace=[(*(V(row[:3])+polar(.53*i+j*pi*.5,row[3]*.977)),.038-i*.0022)
               for i,row in enumerate(trunk[:-1])]
        m.bark(RED if j%2 else OXIDE,trace,4,roll=.33)
    # Forks surround an empty space above the trunk, like cracked antlers.
    for j,(joint,az,rise,reach) in enumerate([
        (2,3.29,3.61,3.78),(3,.13,3.12,3.79),(3,1.89,1.93,3.27),
        (4,4.67,2.38,2.72),(5,2.66,2.63,2.74),(6,.26,1.77,2.27),
        (6,4.26,2.14,1.57),(5,1.29,2.02,2.23),(3,5.83,1.24,3.16)]):
        p=V(trunk[joint][:3])
        a=az
        c=p+polar(a,reach*.43,rise*.23)
        d=p+polar(a+.11,reach*.84,rise*.361)
        e=p+polar(a-.04,reach,rise*.774)
        tip=p+polar(a+.059,reach*.946,rise)
        m.bark(COAL,[(*p,.258),(*c,.19),(*d,.134),(*e,.078),(*tip,.002)],7,OXIDE,.19)
        m.bark(RED,[(*p+Z*.19,.047),(*c+Z*.16,.03),(*d+Z*.101,.021),
                    (*e+Z*.043,.009)],3,close=False)
        lantern(m,d,u(.78,1.54),u(.153,.273))
        for k in range(4):
            s=1 if k%2 else -1
            root=[c,d,e,e][k]
            a2=a+u(.17,1.2)*s
            mid=root+polar(a2,reach*u(.1,.29),u(.28,.74))
            top=mid+polar(a2+s*.43,u(.34,.78),u(.234,.83))
            if top.z>9.52:top.z=9.52
            m.bark(COAL,[(*root,.087),(*mid,.044),(*top,.001)],4,OXIDE,.15)
            m.thorn(RED,mid,mid+polar(a2+.49*s,.375,.486),.048,OXIDE)
            m.thorn(COAL,mid.lerp(root,.44),mid+polar(a2-.41*s,.25,.148),.067,OXIDE)
            if k==0 and j%3==0: lantern(m,mid,.73,.113,6)
        for k in range(5):
            q=p.lerp(c,k*.16+.14)
            m.thorn(COAL,q,q+polar(a+pi*.5*(-1)**k,.193,.553),.121,RED)
    for i in range(3):
        a=1.88*i
        root=V(trunk[2][:3])
        mid=root+polar(a,.63,.02)
        m.bark(OXIDE,[(*root,.109),(*mid,.083),(*mid+polar(a+.3,.6,-.16),.021)],4,COAL)
        lantern(m,mid+polar(a+.3,.6,-.16),.716,.125,5)
    for j in range(26):
        a=j*tau/26
        base=polar(a,u(.16,1.69),.021)
        spire(m,base,a,u(.41,1.94),u(.104,.264))
    for i in range(11):
        spirit(m,polar(i*2.48,u(1.31,3.1),u(.48,4.44)),u(.28,.68))
    for i in range(99):
        m.gem(RED if i%2 else EMBER,polar(i*2.4,u(.19,3.73),u(.35,7.55)),u(.008,.036),n=3)


def brazier(m):
    for j in range(12):
        a=j*2.4
        spire(m,polar(a,.12+.026*j,.015),a,u(.39,1.21),u(.089,.194))
    m.bark(COAL,[(0,0,0,.181),(0,0,1.08,.117)],6,OXIDE)
    lantern(m,Z*1.73,.56,.276)
    for i in range(4):
        spirit(m,polar(i*2.38,.41,u(.56,.97)),u(.35,.67))
    for i in range(20):
        m.gem(EMBER,polar(i*2.4,u(.24,.89),u(.15,1.21)),.019,n=3)


def preview(out,models):
    def face(ob,goal):
        ob.rotation_euler=(V(goal)-ob.location).to_track_quat('-Z','Y').to_euler()
    def area(xyz,energy,color,size):
        d=bpy.data.lights.new('Sky','AREA')
        d.energy=energy
        d.color=color
        d.size=size
        obj=bpy.data.objects.new('Sky light',d)
        scene.collection.objects.link(obj)
        obj.location=xyz
        face(obj,(0,0,3.7))
    scene.world=bpy.data.worlds.new("Twilight")
    scene.world.node_tree.nodes['Background'].inputs['Color'].default_value=(.009,.017,.060,1)
    scene.render.engine='CYCLES'
    scene.cycles.samples=4
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1160
    scene.render.resolution_y=875
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG'
    cam=bpy.data.cameras.new("Portrait")
    camera=bpy.data.objects.new("Portrait",cam)
    scene.camera=camera
    scene.collection.objects.link(camera)
    cam.type="ORTHO"
    cam.ortho_scale=13.7
    area((-5,-4,11),1200,(.56,.71,1.),6.)
    area((4,4,7),1450,(1.,.09,.35),4.)
    area((7,-1,2),680,(.12,.64,1.),3.)
    for i in range(3):
        big,small=models[i]
        for k,pair in enumerate(models):
            for item in pair:item.hide_render=i!=k
        big.location=(0,0,0)
        small.location=(-3.4,-1.7,0)
        for j,(loc,goal) in enumerate([((.5,-16,6.31),(0,0,4.51)),((11,-10,2.1),(0,0,4.1))]):
            camera.location=loc;face(camera,goal)
            scene.render.filepath=str(out/(f'world{i+1}_{j}.png'))
            bpy.ops.render.render(write_still=True)


models=[]
for j,(a,b,h) in enumerate([(sakura,sakura_bloom,8.4),(garden,patch,8.25),(revenant,brazier,9.38)]):
    rng.seed(991+j)
    hero=Mesh()
    a(hero)
    tree=hero.save('flora_'+str(j+1),h)
    small=Mesh()
    b(small)
    accent=small.save('bloom_'+str(j+1),1.5)
    tree.location.x=11.5*(j-1)
    accent.location=(11.5*(j-1)-2.36,-2.04,0.)
    models.append((tree,accent))
for area in bpy.context.screen.areas:
    if area.type=='VIEW_3D':
        space=area.spaces.active
        space.region_3d.view_rotation=(.7071068,.7071068,0,0)
        space.region_3d.view_location=(0,0,4.65)
        space.region_3d.view_distance=28
        space.overlay.show_overlays=False
        space.shading.color_type='MATERIAL'
bpy.ops.wm.save_as_mainfile(filepath=str(ART/'flora.blend'),compress=True)
if '--' in sys.argv:preview(Path(sys.argv[sys.argv.index('--')+1]),models)
