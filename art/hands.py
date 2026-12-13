"""Ren's hand inserts for the scanner and signature. Blender -b -P art/hands.py."""
from math import sin,cos,pi,tau,exp
from mathutils.bvhtree import BVHTree
from pathlib import Path
import bpy, sys
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0,str(ART))
sys.dont_write_bytecode=True
from ice import Part, finish, collection, materials, export, scene
materials.clear()
V=Vector
X,Y,Z=V((1,0,0)),V((0,1,0)),V((0,0,1))

def coat(name,col,rough=.5,metal=.015,lit=.11):
    return finish("Ren / "+name,col,metal,rough,(col,lit))

SKIN=coat("Warm skin",(.486,.211,.131),.61,0,.12)
NAIL=coat("Nail bed",(.66,.334,.235),.37,0,.15)
TIP=coat("Nail tip",(.786,.548,.409),.43,0,.14)
RUST=coat("Knot shadow",(.219,.001,.005),.62)
CORD=coat("Vermilion thread",(.72,.005,.013),.56,.04,.58)
LIT=coat("Thread edge",(.971,.028,.012),.46,.12,.39)
GOLD=coat("Oxidised brass",(.65,.292,.077),.38,.68,.18)
LINEN=coat("Atlantic",(.019,.071,.095),.83,.005,.17)
FOLD=coat("Indigo crease",(.014,.037,.058),.85)
SEAM=coat("Selvage",(.075,.148,.163),.79)
GRAPH=coat("Carbon case",(.019,.023,.039),.39,.5)
STEEL=coat("Steel",(.173,.218,.291),.28,.67)
ENAMEL=coat("Paper white",(.722,.708,.654),.32,.31)
DIODE=coat("Signal glass",(.018,.77,.855),.22,.11,3.73)
CREASE=coat("Crease",(.304,.107,.067),.75)
PAD=coat("Rubber",(.016,.026,.041),.71)

def world(pos):
    x,y,z=pos
    return (x*.001,-z*.001,y*.001)

def finalise(p,group,skin=False):
    p.vertices=[V(world(v)) for v in p.vertices]
    p.build(group)
    o=group.objects[-1]
    bpy.ops.object.select_all(action='DESELECT')
    o.select_set(True)
    bpy.context.view_layer.objects.active=o
    if skin:
        # Fuse the palm, digit roots and forearm into an unbroken surface.
        o.data.remesh_voxel_size=.00116
        o.data.remesh_voxel_adaptivity=0
        bpy.ops.object.voxel_remesh()
        m=o.modifiers.new("Contour","SMOOTH")
        m.factor=.72
        m.iterations=12
        bpy.ops.object.modifier_apply(modifier=m.name)
        if p.name=="PalmSkin":
            web=o.vertex_groups.new(name="Web")
            for v in o.data.vertices:
                x,z,y=v.co*1000
                delta=min((x+44)**2+(y-73)**2,(x+42)**2+(y-81)**2,(x-24)**2+(y-101)**2)
                if delta<225: web.add([v.index],1.-delta/225,'REPLACE')
            m=o.modifiers.new("Thenar web","SMOOTH")
            m.vertex_group=web.name
            m.factor=.76
            m.iterations=43
            bpy.ops.object.modifier_apply(modifier=m.name)
            o.vertex_groups.clear()
        m=o.modifiers.new("Facets","DECIMATE")
        m.ratio=.15
        bpy.ops.object.modifier_apply(modifier=m.name)
        if p.name=="PenSkin":
            for vertex in o.data.vertices:
                if vertex.co.z<.008:
                    vertex.co.z=.008*exp((vertex.co.z-.008)/.008)
        for poly in o.data.polygons: poly.material_index=0
    for poly in o.data.polygons: poly.use_smooth=True
    o.select_set(False)
    return o

def line(p,m,pts,r,sides=8):
    p.sweep(m,[(*v,r) for v in pts],sides)

def digit(p,path,axis=X):
    p.sweep(SKIN,path,16,axis)

nails=[]
def nail(q,base,tip,width,normal):
    nails.append((base,tip,width,normal))

def plate(q,bvh,base,tip,width,normal):
    a=V(base)
    d=V(tip)-a
    side=d.cross(V(normal)).normalized()
    up=side.cross(d).normalized()
    previous=None
    for t,rad in [(0,.22),(.05,.62),(.14,.87),(.26,.96),(.36,.99),(.47,1),(.55,.996),(.64,.98),(.72,.972),(.78,.958),(.87,.924),(.96,.77),(1,.25)]:
        center=a+d*t
        points=[]
        for j in range(24):
            angle=tau*j/24
            k=cos(angle)
            pos=center+side*(width*rad*k)
            cast=bvh.ray_cast(pos+up*11,-up,30)[0]
            if cast is None:cast=pos
            l=.84*sin(angle)+.23*rad-.20
            points.append(cast+up*l)
        ring=q.verts(points)
        if previous:q.connect(previous,ring,TIP if t>.9 else NAIL)
        else:q.face(ring[::-1],NAIL)
        previous=ring
    q.face(previous,TIP)

def arm(p,q,start,down,front):
    down=down.normalized()
    cross=down.cross(front).normalized()
    front=cross.cross(down)
    def at(h,x=0,z=0):
        return start+down*h+cross*x+front*z
    tube=[(*at(h),w,d) for h,w,d in [(-21,17,11),(-13,26,18),(1,30,20),(7,29.6,19.9),(19,30.1,20.9),(49,31.3,24.1),(87,35.6,28.6),(135,39,34),(190,43,37.9),(232,43.5,37.)]]
    digit(p,tube,cross)
    def circle(h,w,d,fn=lambda t:0,off=lambda t:0,n=72):
        return [at(h+fn(t),(w+off(t))*cos(t),(d+off(t))*sin(t)) for t in (tau*j/n for j in range(n+1))]
    for i in (0,1):
        for j,mat in enumerate((RUST,CORD,LIT)):
            ph=j*tau/3+i*.32
            line(q,mat,circle(16+5*i,31.4+.15*i,21.99+.32*i,
                lambda t: 1.75*sin(t+.6)+.65*cos(34*t+ph),
                lambda t:.65*sin(34*t+ph),210),1.22,7)
    for i in range(4):
        local=at(16+i*1.7,7,23.1)
        q.sweep(CORD, [(*(local+cross*u),r) for u,r in [(-4,1.3),(-2.7,2.1),(1.5,2.2),(3,1.3)]],9)
    for sign in (-1,1):
        tail=[at(20,7,23.3),at(25,7+sign*3,23.7),at(29,7+sign*4,24.8),at(36,8+sign*5,25.9),at(41,10+sign*6,26)]
        line(q,CORD,tail,1.07)
        q.sweep(GOLD, [(*tail[-2].lerp(tail[-1],a),r) for a,r in [(0,1.1),(.1,1.76),(.86,1.76),(1,1.26)]],10)
    prev=None
    for h,r,b,col in [(171,39,36,FOLD),(168,44,39,FOLD),(170,49,44,SEAM),(175,50,45,LINEN),(194,51,46,LINEN),(199,49,45,FOLD),(201,52,47,LINEN),(217,54,49,LINEN),(221,52,48,FOLD),(224,56,50,SEAM),(228,57,51,LINEN),(256,59,51,LINEN),(271,55,49,FOLD),(294,58,49,LINEN),(360,59,51,LINEN)]:
        ring=q.verts(circle(h,r,b,lambda t:3.9*sin(2*t+.5)+2.1*sin(4*t+.01*h),lambda t:1.67*sin(5*t+h*.009)+.6*sin(9*t),26)[:-1])
        if prev:q.connect(prev,ring,col)
        else:q.face(ring[::-1],col)
        prev=ring
    q.face(prev,LINEN)
    for h,w,d in [(175,50.4,45.5),(191,51.45,46.23),(226,57,51)]:
        line(q,SEAM,circle(h,w,d,lambda t:3.9*sin(2*t+.5)+2.1*sin(4*t+.01*h),lambda t:1.67*sin(5*t+h*.009)+.6*sin(9*t)),.68)

def open_hand(p,q):
    arm(p,q,V((0,0,0)),V((.045,-1,.17)),Z)
    digit(p,[(0,-16,0,17,11),(0,0,0,30,20),(0,18,.2,33,19),(0,32,-.9,38,18),(0,50,-1,42,17),(0,68,-.55,45.7,15.5),(0,85,.8,45.2,14.6),(-4,94,.7,39.9,13.3),(-8,99,.7,34.8,11),(-9,105,.5,22,7)])
    # Extensor tendons rise from the wrist towards each knuckle.
    for x,y,tip,dx,sz,z0 in [(-33,97,186,-18,1,2),(-10,101,199,-4,1.05,3),(13,98,188,10,.975,2),(35,90,162,21,.84,-1)]:
        digit(p,[(x*.36,13,8.,4,2.5),(x*.76,64,10.6,7.8,4.8),(x, y-4,8.1,10.3*sz,6.7),(x,y+6,5.7,8.2*sz,5.4),(x,y+11,4.5,4.2,2.4)])
        def point(u):
            return V((x+dx*(u*.94+.06*u*u),y+(tip-y)*u,z0-10.5*u+3.1*sin(u*pi)))
        nodes=[(-.21,6.9,8),(-.085,10.5,12.45),(-.025,11.85,12.66),(.09,10.6,11.3),(.21,10.08,10.4),(.345,9.08,9.69),(.43,9.86,9.91),(.49,9.57,9.81),(.56,8.57,8.64),(.673,8.61,8.33),(.73,8.93,8.19),(.81,8.12,7.81),(.89,8.22,7.89),(.935,7.7,7.38),(.976,5.85,5.55),(1,1.75,2.04)]
        digit(p,[(*point(u),a*sz,b*sz) for u,a,b in nodes])
        normal=V((0,.181,1)).normalized()
        nail(q,point(.79)+normal*7.51*sz,point(.966)+normal*6.72*sz,6.01*sz,normal)
        for j,u in enumerate([.424,.46,.728]):
            d=9.75 if j==0 else 9.51 if j==1 else 8.05
            joint=point(u)
            line(q,CREASE,[joint+V((a*5.35*sz,-.48*a*a-dx*.056*a,d*sz-.16-1.67*a*a)) for a in (-1,-.6,0,.6,1)],.26,6)
    digit(p,[(-35,64,0,9,8),(-34,74,0,10,10),(-33,80,0,10.69,10.8),(-33,85,0,10.3,11),(-33,92,0,10.4,9.4),(-33,96,0,8.5,8.7)])
    # Thenar pad and metacarpal.
    digit(p,[(-12,18,-6,16,13),(-25,30,-6,18,14),(-39,44,-5,15,12),(-52,55,-5,14.6,12.6),(-60,62,-6,12.75,11.7),(-72,76,-6.8,11.4,10.9),(-76,82,-7,11.5,10.1),(-82,92,-8.5,10.2,9.7),(-85,99,-9,9.2,9.1),(-86,102,-9,7.8,7.6),(-87.5,106,-9.4,4.7,4.1),(-88.4,107,-9.7,1.8,1.6)],Z)
    digit(p,[(-23,52,-4,10.4,9),(-38,56,-3,10.8,8.8),(-47,60,-5,7.6,7.8),(-53,61,-5,3.3,4.3)])
    nail(q,(-82.7,85.3,1.15),(-89.5,100.7,-.69),6.77,(-.32,.018,1))

def grip(p,q):
    wrist=V((143,32.8,78))
    axis=V((.89,.155,.53)).normalized()
    arm(p,q,wrist,axis,V((-.23,.76,.6)))
    # Four metacarpals, with a high index knuckle.
    digit(p,[(164,36,92,17,13),(151,35,83,27,19),(137,32,74,32,21),(122,32,64,35,23),(104,34,49,39,23),(90,35,38,41,23),(79,37,28,40,22),(66,38,17,35,19),(58,43,8,25,15),(53,46,4,13,11)],V((0,1,.21)))
    # Middle finger supports the pen shaft.
    digit(p,[(83,44,24,14),(68,45,6,14),(54,42,-7,12),(42,36,-15,10.6),(32,28,-12,10.1),(24,21,-5,9.5),(22,18,3,9.1),(24,15,10,8.7),(27,14.5,14,6.8),(29,14,16,2)])
    for i in [0,1]:
        x=i*21
        digit(p,[(70+x,31-i*8,13+13*i,13-i),(58+x,24-i*8,-1+12*i,11.7-i),(44+x,16-i*4,-7+11*i,10.3-i),(39+x,10.5-i*1.3,1+10*i,9.1-i),(40+x,9.75-i,12+10*i,8.73-i),(48+x,10.5-i,20+10*i,8.2-i),(55+x,13-i,24+10*i,7.82-i),(62+x,14-i,26+10*i,5-i),(65+x,14-i,27+10*i,1.9)])
    # Index curls around the front of the grip.
    digit(p,[(92,54,47,15),(76,62,37,14),(64,66,25,13.1),(51,66,15,11.1),(37,62,5,10.5),(29,57,.2,10),(21,47,-.7,9.2),(16,39,-.1,9.1),(11,32,1.85,8.4),(9,28,6,7.94),(9,26,9.2,6.9),(10,24,12,4.7),(11,23.2,13.5,1.4)])
    nail(q,(6.7,39.7,6.3),(4.25,25.4,11.2),5.67,(-.80,.18,.63))
    # Thumb opposes the index finger.
    digit(p,[(143,33,75,8),(129,33,70,16.6),(113,34,67,20.2),(99,34,61,22),(74,35,52,16),(62,35,48,14.05),(49,37,43,12.9),(36,36,36,11.9),(28,35,31,11.6),(21,32,25,10.8),(18,31,22.6,9.4),(16,30,20.4,7.4),(14.7,29.5,19.4,4.4),(14.1,29,18.4,2)])
    nail(q,(26.1,38.6,39.5),(13.2,32.4,27.9),6.56,(-.61,.59,.63))
    d=V((.527,.782,.335)).normalized()
    casing=[(0,.06,STEEL),(3,1.18,GRAPH),(6,1.4,STEEL),(7,2.55,STEEL),(9,3.15,GRAPH),(10,3.3,DIODE),(11,3.45,GRAPH),(18,4.75,STEEL),(19,4.9,GRAPH),(22,5.31,GOLD),(60,5.71,PAD),(62,5.68,STEEL),(64,5.53,DIODE),(65,5.42,GRAPH),(69,5.32,STEEL),(70,5.24,ENAMEL),(125,5.24,ENAMEL),(127,5.14,GRAPH),(129,4.98,DIODE),(131,4.87,STEEL),(134,4.75,GRAPH),(142,4.72,GRAPH),(144,4.36,GOLD),(145,3.41,STEEL),(145.2,2.99,DIODE)]
    for (a,r,_),(b,w,m) in zip(casing,casing[1:]):
        q.sweep(m,[(*(d*a),r),(*(d*b),w)],20)
    for i in range(10):
        u=22+i*3.64
        q.sweep(GRAPH,[(*(d*u),5.47),(*(d*(u+.57)),5.47)],20)
    ortho=V((0,0,1)).cross(d).normalized()
    normal=d.cross(ortho).normalized()
    for u in [0,pi/2,pi,pi*1.5]:
        v=ortho*cos(u)+normal*sin(u)
        line(q,GRAPH,[d*76+v*5.23,d*122+v*5.23],.36)
    line(q,DIODE,[d*79+normal*5.45,d*96+normal*5.45],.26)

def pose(name,builder):
    group=collection(name)
    p=Part(name+"Skin")
    q=Part(name+"Details")
    builder(p,q)
    a=finalise(p,group,True)
    bvh=BVHTree.FromPolygons([(v.co.x*1000,v.co.z*1000,-v.co.y*1000) for v in a.data.vertices],[f.vertices[:] for f in a.data.polygons])
    for spec in nails:plate(q,bvh,*spec)
    nails.clear()
    b=finalise(q,group)
    bpy.ops.object.select_all(action="DESELECT")
    a.select_set(True);b.select_set(True)
    bpy.context.view_layer.objects.active=a
    bpy.ops.object.join()
    a.name=name
    export(group,name.lower())
    return a

if __name__=="__main__":
    palm=pose("Palm",open_hand)
    pen=pose("Pen",grip)
    pen.location.x=.19
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/"hands.blend"),compress=True)

def preview(out):
    scene.world=bpy.data.worlds.new("Ward")
    scene.world.node_tree.nodes.get("Background").inputs["Color"].default_value = (.037,.072,.145,1)
    scene.render.engine="CYCLES"
    scene.cycles.samples=4
    scene.cycles.use_denoising=True
    scene.render.resolution_x=920
    scene.render.resolution_y=742
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG'
    camera=bpy.data.cameras.new("View")
    camera.clip_start=.001
    camera.lens=51
    scene.camera=bpy.data.objects.new("View",camera)
    scene.collection.objects.link(scene.camera)
    pen.location.x=0
    def point_at(ob,xyz):
        ob.rotation_euler=(V(world(xyz))-ob.location).to_track_quat('-Z','Y').to_euler()
    def area(xyz,rgb,power,size):
        lm=bpy.data.lights.new("Area",'AREA')
        lm.color=rgb;lm.energy=power;lm.shape='DISK';lm.size=size
        obj=bpy.data.objects.new("Light",lm)
        scene.collection.objects.link(obj)
        obj.location=world(xyz)
        point_at(obj,(10,30,4))
    area((-235,252,260),(1,.84,.72),3.9,.35)
    area((150,120,-209),(.055,.81,1),4.9,.27)
    area((100,-70,375),(.84,.22,.35),1.49,.23)
    def shoot(name,eye,target,show):
        palm.hide_render=show!=palm
        pen.hide_render=show!=pen
        scene.camera.location=world(eye)
        point_at(scene.camera,target)
        scene.render.filepath=str(out/(name+'.png'))
        bpy.ops.render.render(write_still=True)
    shoot("palm",(86,92,692),(-11,45,0),palm)
    shoot("pen",(-72,276,296),(71,36,17),pen)
    shoot("penlow",(-126,139,237),(64,41,15),pen)
if __name__=="__main__" and "--" in sys.argv:
    preview(Path(sys.argv[sys.argv.index("--")+1]))
