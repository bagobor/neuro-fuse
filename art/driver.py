"""Build the NF-09 view model. Run with blender -b -t 4 --python driver.py.

Set DRIVER_PREVIEW to a PNG path to render the intended camera view.
Coordinates in the modeling functions are millimetres, with +Y forward.
"""

from collections import defaultdict
from math import cos, pi, radians, sin, tan, tau
import os
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector


ART = Path(__file__).resolve().parent
ASSETS = ART.parent / "assets"
ASSETS.mkdir(exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.filepaths.save_version = 0
scene = bpy.context.scene
scene.unit_settings.system = 'METRIC'
scene.unit_settings.length_unit = 'MILLIMETERS'


from random import Random
from mathutils.bvhtree import BVHTree
import numpy as np


def surface_map(fabric):
    """The same packed material maps serve the three view models."""
    rng=np.random.default_rng(256 if fabric else 909)
    n=256 if fabric else 512
    v,u=np.mgrid[:n,:n]
    if fabric:
        a=2*pi*(u+v)/16
        c=2*pi*(u-v)/16
        tone=.60+.085*np.sin(2*a)+.18*np.maximum(np.sin(a),np.cos(c))
        tone+=.052*rng.normal(size=(n,n))
    else:
        speckle=rng.normal(size=(n,n))
        stripe=rng.normal(size=(n,1))
        clouds=np.zeros((n,n))
        for step in [4,12,35,66]:
            uu=(u/step).astype(int)
            vv=(v/step).astype(int)
            a,b=(u/step-uu),(v/step-vv)
            p=rng.normal(size=(vv.max()+2,uu.max()+2))
            clouds+=((p[vv,uu]*(1-a)+p[vv,uu+1]*a)*(1-b)
                    +(p[vv+1,uu]*(1-a)+p[vv+1,uu+1]*a)*b)
        tone=.84+.049*speckle+.025*stripe+.026*clouds
        for _ in range(520):
            x,y=rng.uniform(0,n,size=2)
            width=rng.uniform(.16,.64)
            length=rng.exponential(7)+1.5
            angle=rng.uniform(-pi,pi)
            dx,dy=cos(angle),sin(angle)
            count=max(2,int(2*length))
            t=np.linspace(0,length,count)
            X=(x+dx*t).astype(int)%n
            Y=(y+dy*t).astype(int)%n
            value=rng.uniform(-.56,-.14) if rng.random()<.62 else .26
            tone[Y,X]+=np.sin(t*pi/length)*value
    pic=bpy.data.images.new('Twill weave' if fabric else 'Oxide and scratches',
                            width=n,height=n,alpha=False)
    pic.colorspace_settings.name='Non-Color'
    data=np.ones((n,n,4),dtype=np.float32)
    data[:,:,:3]=np.clip(tone,.14,1.)[:,:,None]
    pic.pixels.foreach_set(data.ravel())
    pic.update()
    pic.pack()
    return pic


woven=surface_map(True)
aged=surface_map(False)


def finish_nodes(material,principled,base,fabric=False):
    tree=material.node_tree
    tex=tree.nodes.new('ShaderNodeTexImage')
    tex.image=woven if fabric else aged
    tex.location=(-900,490)
    shade=tree.nodes.new('ShaderNodeVertexColor')
    shade.layer_name="Cavity"
    shade.location=(-900,100)
    def multiply(x,y,at):
        node=tree.nodes.new('ShaderNodeMix')
        node.data_type='RGBA'
        node.blend_type='MULTIPLY'
        node.inputs[0].default_value=1.
        node.location=at
        if isinstance(x,tuple):
            node.inputs[6].default_value=x
        else:
            tree.links.new(x,node.inputs[6])
        tree.links.new(y,node.inputs[7])
        return node.outputs[2]
    color=multiply(shade.outputs[0],tex.outputs[0],(-626,390))
    out=multiply(base,color,(-391,390))
    tree.links.new(out,principled.inputs['Base Color'])


def bake_bvh():
    global hull
    vs,fs=[],[]
    for verts,faces in parts.values():
        start=len(vs)
        vs.extend(verts)
        fs.extend(tuple(start+i for i in f) for f in faces)
    hull=BVHTree.FromPolygons(vs,fs)


def detail_mesh(mesh,offset=Vector((0,0,0)),shade=True):
    """Weight bevel normals by area, shade cavities and project finish UVs."""
    mesh.shade_smooth()
    mesh.set_sharp_from_angle(angle=.94)
    tris=mesh.polygons
    links=mesh.loops
    coords=[v.co+offset for v in mesh.vertices]
    local=[root.inverted() @ co for co in coords]
    vert_ids=np.empty(len(links),dtype=np.int32)
    links.foreach_get('vertex_index',vert_ids)
    widths=np.empty(len(tris),dtype=np.int32)
    tris.foreach_get('loop_total',widths)
    masks=np.repeat(np.arange(len(tris)),widths)
    normals=np.empty(len(tris)*3,dtype=np.float32)
    tris.foreach_get('normal',normals)
    normals=normals.reshape(-1,3)
    # Planar mapping on the most orthogonal local face.
    fwd=np.array(root.to_3x3().normalized())
    face_axis=np.argmax(abs(normals @ fwd),axis=1)[masks]
    coord=np.array(local)[vert_ids]
    tex=np.column_stack([np.where(face_axis==0,coord[:,1],coord[:,0]),
                          np.where(face_axis==2,coord[:,1],coord[:,2])])
    tex/=129.
    uv=mesh.uv_layers.new(name="Surface")
    uv.data.foreach_set('uv',tex.astype(np.float32).ravel())
    areas=np.empty(len(tris),dtype=np.float32)
    tris.foreach_get('area',areas)
    if shade:
        vert_normals=[v.normal.copy() for v in mesh.vertices]
        light=[]
        for p,n in zip(coords,vert_normals):
            if n.length<.9:
                light.append(.92)
                continue
            a=n.orthogonal().normalized()
            b=n.cross(a)
            start=p+n*.00042
            weighted=0.
            for cs,sn in rays:
                r=n*.75+a*cs+b*sn
                dist=hull.ray_cast(start,r,.037)[3]
                if dist is not None:
                    weighted+=1.-dist/.037
            light.append(1.-.73*weighted/len(rays))
        vals=np.array(light)[vert_ids]
    else:
        vals=np.ones(len(links))
    # Narrow exposed bevels pick up a very fine polished highlight.
    bevel=areas[masks] < .000012
    vals=np.minimum(1.,vals*(1. if not shade else .91)+bevel*.055)
    rgba=np.ones((len(links),4),dtype=np.float32)
    rgba[:,:3]=vals[:,None]
    layer=mesh.color_attributes.new(name="Cavity",type='BYTE_COLOR',domain='CORNER')
    layer.data.foreach_set('color',rgba.ravel())
    mesh.update()


rays=[(cos(j*2*pi/9),sin(j*2*pi/9)) for j in range(9)]


def weighted(ob):
    mod=ob.modifiers.new(name="Cast edge normals",type="WEIGHTED_NORMAL")
    mod.keep_sharp=True
    mod.weight=70
    mod.mode='FACE_AREA_WITH_ANGLE'


def paint(name, rgb, metal=0.0, rough=0.4, light=0.0):
    base = tuple((int(rgb[i:i+2], 16)/255)**2.2 for i in range(0,6,2)) + (1.0,)
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    p = m.node_tree.nodes.get("Principled BSDF")
    m.diffuse_color = base
    p.inputs['Base Color'].default_value = base
    p.inputs['Metallic'].default_value = metal
    p.inputs['Roughness'].default_value = rough
    p.inputs['Emission Color'].default_value = base
    p.inputs['Emission Strength'].default_value = light
    if light < .7 and rgb not in ('020107','070B13','0D232D'):
        tone=1.12 if rough<.6 else 1.24
        base=tuple(min(1.,v*tone) for v in base[:3])+(1.,)
        finish_nodes(m,p,base,rough>=.60)
    return m


coal = paint('Carbon gasket', '111721', .15, .52, .055)
tire = paint('Knitted glove', '252837', .08, .63, .055)
steel = paint('Brushed titanium', '7B8692', .79, .29, .06)
steel2 = paint('Satin cobalt', '3C4759', .62, .31, .08)
graphite = paint('DLC plasteel', '252D39', .58, .37, .07)
bone = paint('Fired zirconia', 'DEDBCB', .20, .35, .085)
red = paint('Signal lacquer', 'F13D1B', .30, .28, .27)
black = paint('Recess', '070B13', .1, .34)
ice = paint('NF09 • plasma', '16DEFF', .12, .24, 3.6)
white = paint('NF09 • filament', '8BF6FF', .0, .26, 6.5)
crt = paint('NF09 • display', '37E2FB', .08, .39, 1.7)
amber = paint('NF09 • status', 'FF4A25', .0, .34, 3.0)
glass = paint('Smoked OLED', '0D232D', .26, .26, .35)

# Build separate edit groups. Merge geometry per finish for the game export.
root = (Matrix.Translation((.2535, .334, -.289)) @ Matrix.Rotation(.066, 4, 'Z')
        @ Matrix.Rotation(.174, 4, 'X') @ Matrix.Scale(.001, 4))
frame = Matrix.Identity(4)
group = 'Carrier'
parts = defaultdict(lambda: ([], []))


def rot(a=0, axis='X'):
    return Matrix.Rotation(radians(a), 4, axis)


def form(mat, verts, faces, bevel=0, seg=1, pose=None):
    xform = root @ frame
    if pose is not None:
        xform = xform @ pose
    vs, fs = parts[group, mat]
    bm = bmesh.new()
    points = [bm.verts.new(v) for v in verts]
    for f in faces:
        bm.faces.new([points[i] for i in f])
    if len(faces) > 1:
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    if bevel > 0:
        if bevel>=2.2:seg=max(2,seg)
        if bevel>=4.5:seg=max(3,seg)
        edges = [e for e in bm.edges if e.calc_face_angle(0) > .18]
        bmesh.ops.bevel(bm, geom=edges, offset=bevel, segments=seg,
                        affect='EDGES', clamp_overlap=True, profile=.5)
    bm.verts.index_update()
    first = len(vs)
    vs.extend(tuple(xform @ v.co) for v in bm.verts)
    fs.extend(tuple(first+v.index for v in f.verts) for f in bm.faces)
    bm.free()


def loops(mat, rings, bevel=0, seg=1, pose=None):
    n = len(rings[0])
    faces = [tuple(reversed(range(n))), tuple(range((len(rings)-1)*n, len(rings)*n))]
    for k in range(len(rings)-1):
        for i in range(n):
            a = k*n+i
            b = k*n+(i+1)%n
            faces.append((a,b,b+n,a+n))
    form(mat, [v for ring in rings for v in ring], faces, bevel, seg, pose)


def shape(mat, path, depth, center, plane='XY', b=0, seg=1, pose=None):
    def vtx(u,v,w):
        return {'XY':(u,v,w), 'XZ':(u,w,v), 'YZ':(w,u,v)}[plane]
    rings = [[vtx(u, v, center+s*depth/2) for u,v in path] for s in (-1,1)]
    loops(mat, rings, b, seg, pose)


def tile(w,h,c):
    x, y = w/2, h/2
    if c <= .001:
        return [(-x,-y),(x,-y),(x,y),(-x,y)]
    return [(-x+c,-y),(x-c,-y),(x,-y+c),(x,y-c),(x-c,y),(-x+c,y),(-x,y-c),(-x,-y+c)]


def box(mat, pos, dims, b=0, angle=None, c=0, seg=1):
    pose = Matrix.Translation(pos)
    if angle is not None:
        pose @= angle
    shape(mat, tile(*dims[:2], c), dims[2], 0, b=b, seg=seg, pose=pose)


def shell(mat, rows, b=1.5, seg=1, x=0):
    # Rows give longitudinal position, width, height, clipped corner, centre height.
    rings = [[(u+x,y,v+z) for u,v in tile(w,h,c)] for y,w,h,c,z in rows]
    loops(mat, rings, b, seg)


def cyl(mat, pos, r, d, axis='Z', n=16, b=0, phase=0, scale=1):
    circle = [(r*cos(i*pi*2/n+phase), scale*r*sin(i*pi*2/n+phase)) for i in range(n)]
    pose = Matrix.Translation(pos) @ {'X':rot(90,'Y'), 'Y':rot(-90), 'Z':rot()}[axis]
    shape(mat, circle, d, 0, b=b, pose=pose)


def stud(pos, axis='Z', size=1):
    x,y,z = pos
    sign = 1 if x>0 else -1
    normal = {'X':Vector((sign,0,0)), 'Z':Vector((0,0,1)), 'Y':Vector((0,-1,0))}[axis]
    for mat,r,d,n in [(black,6.2,1,12),(steel,4.8,2,10),(coal,2.65,2.5,6)]:
        cyl(mat, Vector(pos)+normal*d*size*.47, r*size,d*size,axis,n,.2)


# A small angular stencil alphabet keeps the decals independent of local fonts.
glyphs = {
    'N': [[(0,0),(0,1),(.73,0),(.73,1)]],
    'F': [[(0,0),(0,1),(.74,1)],[(0,.54),(.6,.54)]],
    '-': [[(.1,.5),(.58,.5)]],
    '0': [[(.15,0),(0,.15),(0,.85),(.15,1),(.58,1),(.73,.85),(.73,.15),(.58,0),(.15,0)]],
    '9': [[(.73, .46),(.14,.46),(0,.59),(0,.85),(.15,1),(.58,1),(.73,.85),(.73,.14),(.59,0),(.03,0)]],
}


def stamp(text, pos, h, mat, weight=.12):
    for i,ch in enumerate(text):
        for path in glyphs[ch]:
            for (ax,ay),(bx,by) in zip(path,path[1:]):
                from math import atan2, hypot
                a = atan2(by-ay,bx-ax)
                length = hypot(bx-ax,by-ay) + weight*.7
                u = (ax+bx)*.5 + i
                v = (ay+by)*.5
                box(mat,Vector(pos)+Vector((u*h,v*h,0)),(length*h,weight*h,.21),angle=rot(a*180/pi,'Z'))


def lettering(mat,text,pos,w,h,pose=None):
    """Bake a one-sided stencil into the same draw as the other trim."""
    font=bpy.data.curves.new("Stencil",type="FONT")
    font.body=text
    font.resolution_u=2
    font.align_x='CENTER'
    font.align_y='CENTER'
    obj=bpy.data.objects.new("Stencil",font)
    scene.collection.objects.link(obj)
    deps=bpy.context.evaluated_depsgraph_get()
    temp=bpy.data.meshes.new_from_object(obj.evaluated_get(deps))
    low=Vector(min(v.co[k] for v in temp.vertices) for k in range(3))
    high=Vector(max(v.co[k] for v in temp.vertices) for k in range(3))
    origin=(low+high)*.5
    xform=Matrix.Translation(pos)
    if pose is not None:xform @= pose
    xform=root @ frame @ xform @ Matrix.Diagonal((w/(high.x-low.x),h/(high.y-low.y),1.,1.))
    v,f=parts[group,mat]
    base=len(v)
    v.extend(xform @ (p.co-origin) for p in temp.vertices)
    for face in temp.polygons:
        ids=tuple(i+base for i in face.vertices)
        f.append(ids if face.normal.z>0 else ids[::-1])
    bpy.data.objects.remove(obj,do_unlink=True)
    bpy.data.curves.remove(font)
    bpy.data.meshes.remove(temp)


def conduit(mat,path,r,steps=7):
    points=[Vector(p) for p in path]
    zaxis=Vector((0,0,1))
    guide=zaxis
    rings=[]
    for i,p in enumerate(points):
        t=(points[min(i+1,len(points)-1)]-points[max(0,i-1)]).normalized()
        if abs(t.dot(guide))>.97:
            guide=Vector((1,0,0))
        width=guide.cross(t).normalized()
        guide=t.cross(width).normalized()
        rings.append([p+r*(width*cos(q*tau/steps)+guide*sin(q*tau/steps)) for q in range(steps)])
    loops(mat,rings)


def nick(mat,point,length,direction,width=.45):
    angle=radians(direction)
    u=Vector((cos(angle),sin(angle),0))*length
    v=Vector((-sin(angle),cos(angle),0))*width
    a=Vector(point)
    pts=[a,a+u*.3+v*1.2,a+u*.55+v*.82,a+u,a+u*.32-v*.45]
    # Use triangles for the irregular edge of each paint chip.
    vs,fs=parts[group,mat]
    n=len(vs)
    vs.extend(root @ frame @ p for p in pts)
    fs.extend((n+4,n+i+1,n+i) for i in range(3))


def patina(x,y,z,w,h,n,mat,seed):
    rng=Random(seed)
    for _ in range(n):
        a=x+rng.uniform(-.5,.5)*w
        b=y+rng.uniform(-.5,.5)*h
        nick(mat,(a,b,z),rng.uniform(.6,5.6),rng.uniform(-27,35),rng.uniform(.13,.48))


def kites(mat,x,y,z,n,space,length,yaw=0):
    for i in range(n):
        box(mat,(x+i*space,y,z),(space*.5,length,.23),angle=rot(yaw,'Z'))


# Split accelerator and exposed filament.
shell(coal,[(-93,180,160,32,-10),(-40,222,197,40,-8),(187,228,190,36,-10),
            (237,197,146,30,-13),(566,162,122,29,-12),(616,138,116,27,-5)],3)
shell(steel2,[(-77,195,170,34,-5),(-49,229,195,39,-4),(39,233,202,38,-5)],3)
shell(black,[(23,235,202,37,-4),(55,235,202,37,-4)],2)
shell(graphite,[(48,231,198,36,-6),(76,247,206,40,-8),(165,247,206,40,-8),
                (231,214,170,32,-7)],3,2)
for y in (-58,-34,-12,9):
    shell(coal,[(y,234,203,37,-4),(y+9,234,203,37,-4)],1.7)
group = 'Pulse well'
shell(black,[(170,173,114,26,18),(488,158,108,21,19)],2)
cyl(steel2,(0,329,50),42,321,'Y',16,1,pi/16,.93)
cyl(ice,(0,332,78),38,303,'Y',20,1,pi/20,.98)
cyl(white,(0,332,85),32,289,'Y',24,1,pi/16)
for s in (-1,1):
    box(steel2,(s*27,333,105),(10,289,12),2,c=3)
    box(coal,(s*12,333,115),(5,289,6),1.2)
for i,y in enumerate([194,214,274,339,400,445,467]):
    cyl(graphite,(0,y,74),49,13,'Y',14,1.8,pi/14)
    cyl(steel,(0,y+1,74),50,5,'Y',14,.8,pi/14)
for s in (-1,1):
    shell(steel2,[(185,51,75,10,50),(258,47,72,9,55),(426,42,70,9,48),
                  (495,45,68,8,46)],2,x=s*69)
    box(black,(s*66,346,88),(23,245,10),2,c=6)
    box(ice,(s*66,346,93),(8,224,3),.8,c=2)
    for y in (235,256,429,453):
        box(coal,(s*66,y,96),(20,6,6),1)
    for y in (267,331,394):
        box(graphite,(s*94,y,50),(29,49,75),3,c=6)

group = 'Fork'
shell(steel2,[(457,184,159,36,5),(479,202,178,35,6),(559,200,170,34,2),
              (603,159,141,31,0)],3)
for mat,y,w,h,d in [(coal,454,194,172,20),(red,470,207,183,12),(bone,488,210,179,57),
                    (coal,549,194,170,17),(ice,567,184,161,8),(steel,577,187,163,9),
                    (graphite,588,178,156,42)]:
    shell(mat,[(y,w,h,34,4),(y+d,w,h,34,4)],2)
for s in (-1,1):
    box(black,(s*56,519,92),(18,67,17),2,c=5)
    box(graphite,(s*52,561,95),(34,123,23),3,c=9)
    box(ice,(s*52,579,106.5),(7,62,3),.8,c=3)
    box(red,(s*52,530,107),(35,12,5),1)
    shape(steel2,[(543,-47),(555,30),(569,48),(647,40),(653,22),(634,-46)],37,s*73,'YZ',3)
    box(ice,(s*73,637,43),(12,21,6),1)
    stud((s*53,501,107),'Z',.85)
box(coal,(0,522,97),(51,56,11),2,c=6)
for i in range(4):
    box(steel,(0,505+i*11,103),(38,5,4),.8)
cyl(black,(0,627,0),59,29,'Y',16,1)
cyl(ice,(0,642,0),46,6,'Y',16,.8)
cyl(white,(0,645,0),24,4,'Y',16,.7)

# Side armor.
group = 'Ceramic shields'
for s in (-1,1):
    shape(bone,[(212,-15),(242,-51),(323,-55),(349,-34),(433,-31),(472,8),(468,50),
                (427,72),(288,73),(266,56),(230,56)],27,s*103,'YZ',3.7,2)
    shape(steel2,[(231,-42),(257,-69),(415,-61),(457,-32),(403,-37),(353,-39),
                  (331,-56),(254,-54)],14,s*100,'YZ',2.5)
    shape(coal,[(255,16),(291,56),(414,56),(429,45),(401,15)],3,s*117,'YZ',1)
    for i in range(6):
        y = 276+i*21
        shape(steel2,[(y,19),(y+8,19),(y+33,53),(y+25,53)],7,s*118,'YZ',1.25)
        if i in (0,1):
            shape(ice,[(y+9,22),(y+13,22),(y+33,49),(y+29,49)],2,s*119,'YZ')
    for y,z in [(238,33),(438,41),(280,-31)]:
        stud((s*116.6,y,z),'X',.9)
    box(graphite,(s*104,363,72),(14,136,8),1.5,c=5)
    for y in (309,395,407):
        box(red,(s*104,y,76),(14,6,3),.3)
    # Recessed power braid.
    cyl(black,(s*104,135,-53),23,174,'Y',10,1)
    cyl(red,(s*110,143,-55),19,186,'Y',12)
    for y in range(74,225,14):
        cyl(coal,(s*110,y,-55),21.5,8,'Y',12,1)

group = 'Rear casing'
for s in (-1,1):
    shape(steel2,[(-55,-46),(-54,35),(-31,64),(62,66),(105,34),(100,-38),
                  (58,-62),(-33,-62)],21,s*118,'YZ',3.5)
    shape(coal,[(-44,-31),(-44,23),(-24,52),(39,52),(74,19),(74,-31),
                (54,-51),(-21,-51)],6,s*129,'YZ',2.4)
    # Exposed, concentric telemetry disk.
    for mat,r,d,n in [(graphite,46,15,12),(steel,39,17,18),(black,37,19,18),
                      (crt,32,20,24),(coal,27,21,20),(steel2,20,24,10),(black,11,25,8)]:
        cyl(mat,(s*(127+d*.5),12,1),r,d,'X',n,1)
    for i in range(3):
        a = pi*(.5+i*2/3)
        box(steel2,(s*149,12+32*cos(a),1+32*sin(a)),(8,17,10),1.5,rot(a*180/pi))
    # Crimson fairing and broad upper porcelain brow.
    shape(red,[(65,-25),(76,30),(65,65),(101,72),(145,33),(138,-4),(114,-29)],
          21,s*125,'YZ',3,2)
    for i in range(3):
        y = 85+i*12
        shape(black,[(y,-6),(y+6,-6),(y+14,25),(y+8,25)],4,s*135,'YZ',1)
    stud((s*136,89,47),'X',1)
    stud((s*136,119,35),'X',.8)
    shape(bone,[(121,64),(145,40),(151,-26),(181,-36),(209,-36),
                (251,16),(244,54),(207,76),(144,76)],26,s*117,'YZ',3.7)
    shape(coal,[(157,43),(165,-10),(194,-11),(232,36),(219,50),(175,50)],
          3,s*131,'YZ',1.25)
    for i in range(4):
        y = 158+i*13
        shape(steel2,[(y+11,-4),(y+19,-4),(y+34,41),(y+26,41)],6,s*133,'YZ',1)
    stud((s*130.5,151,61),'X',1)
    stud((s*130.5,189,-21),'X',1)
    box(graphite,(s*99,146,83),(39,167,43),4,c=13)
    box(steel,(s*99,155,103),(30,123,10),2.2,c=9)
    box(black,(s*99,160,108),(16,86,4),.7,c=5)
    box(ice,(s*99,160,110),(8,71,2),.6,c=3)
    for y in [106,207]:
        stud((s*99,y,108),'Z',.84)
    for y in [85,94,193]:
        box(coal,(s*99,y,109),(28,4,5),.65)

shell(bone,[(102,155,61,16,81),(142,166,70,13,85),(196,159,67,14,78),
            (231,135,55,12,72)],3)
for s in (-1,1):
    box(graphite,(s*53,179,115),(17,69,11),1.7,rot(-7),c=4)
    box(red,(s*53,167,122),(17,21,3),.85,rot(-7),c=2)
for y in (165,178,191,204):
    box(coal,(0,y,121-(y-145)*.169),(69,7,4),1,rot(-9),c=2)
group = 'Terminal'
box(coal,(0,38,79),(183,145,56),6,c=22)
box(steel2,(0,77,105),(175,108,55),5,c=16)
for s in (-1,1):
    shape(graphite,[(-41,62),(-30,112),(73,154),(97,147),(134,110),(117,62)],
          31,s*91,'YZ',3)
    shape(steel2,[(-38,61),(-28,97),(35,123),(80,129),(66,79),(11,56)],
          22,s*107,'YZ',3)
    stud((s*118,10,87),'X',1.25)
    for i in range(4):
        y = 24+i*10
        shape(black,[(y,85),(y+5,86),(y+14,113),(y+9,111)],2,s*118,'YZ')
    box(red,(s*93,69,147),(19,50,13),2,rot(15),c=4)
    box(coal,(s*93,81,158),(11,14,3),.5,rot(15),c=2)
    box(bone,(s*86,6,112),(24,53,14),3,rot(16),c=5)
    for y in [2,10]:
        box(graphite,(s*86,y,119+(y-2)*.3),(25,4,4),.65,rot(16))
    for y in [8,19,30,41]:
        box(steel2,(s*84,y-34,92),(31,6,18),1,rot(9))
frame = Matrix.Translation((0,51,123)) @ rot(38) @ Matrix.Scale(.84, 4)
box(graphite,(0,0,0),(192,128,35),5,c=17,seg=2)
box(steel,(0,0,17),(182,117,9),2.5,c=13)
box(coal,(0,0,22),(176,111,9),1.5,c=11)
box(glass,(0,5,26),(148,71,4),.8,c=8)
box(coal,(0,4,28),(143,65,1),.3,c=7)

# NF-09 wordmark and live carrier trace.
stamp("NF-09",(-45,-1,28.65),18,crt,.15)
for i in range(29):
    h = 3 if i%7 else 6
    box(steel2,(-56+i*4,28-h*.5,28.7),(1.6,h,.26))
for i in range(13):
    x = -57+i*9.5
    shape(crt if i<10 else steel2,[(x,-18),(x+5,-18),(x+8,-10),(x+3,-10)],.25,28.8)
for s in (-1,1):
    for y in [-36,36]:
        stud((s*81,y,26.6),'Z',.72)
    box(black,(s*59,-43,27),(31,8,2),.5,c=2)
    for i in range(3):
        box(amber if s < 0 else steel2,(s*(51+i*8),-43,28.2),(5,4,1),.25)
    box(crt,(s*60,7,28.7),(2,21,.26))
for i in range(10):
    box(graphite,(-25+5.6*i,-43,27),(3,10,2),.65,rot(17,'Z'))
box(steel2,(0,61,25),(86,13,10),1.5,c=4)
box(ice,(0,58,30),(56,4,2),.35)

# Instrument bezel, layered illuminated glass and the bars of the carrier meter.
for s in [-1,1]:
    box(steel2,(s*75,4,27.35),(4.6,49,3),.63,c=1)
    box(black,(s*75,3.5,29.01),(2,38,.51),.18)
    box(crt,(s*75,12.7,29.38),(1.1,18,.47),.1)
    for i in range(4):
        box(steel,(s*75,-3-i*3.8,29.41),(2.3,1,.43))
    for i in range(5):
        box(steel2,(s*(83+i*1.61),-18+i*3,25.2),(3.43,1.4,1),.23,rot(24,'Z'))
    for y in (-24,32):
        box(steel2,(s*65,y,28.66),(7,.51,.35))
        box(steel2,(s*68,y-2 if y>0 else y+2,28.66),(.51,4,.35))
    box(coal,(s*61,47,26.6),(33,6,1.65),.5,c=1)
    kites(bone,s*61-11.4,47,27.61,8,3.25,3.3,-21)
    for y in (-17,-11,-5,1,7,13,19):
        box(steel2,(s*89,y,17.64),(3,3,.35),angle=rot(45,'Z'))
for x in (-41,41):
    box(steel2,(x,-43,28),(3.3,9,1.5),.3)
lettering(crt,'PULSE',(-39,-23.9,28.84),24,3.23)
lettering(crt,'LINK', (44,-23.9,28.84),16,3.23)
box(steel2,(0,-23.85,28.78),(40,.51,.38))
for i in range(17):
    box(crt,(-53+i*6.3,31.2,28.72),(1.19,1.19,.35))
for s in [-1,1]:
    for y in [-49,49]:
        stud((s*33,y,26.3),'Z',.48)
    for i in range(4):
        box(black,(s*84,-24+16*i,27.14),(3.1,8.4,2.1),.35,c=.72)
    patina(66*s,43,26.8,30,8,19,steel,70+s)
    patina(51*s,-32,26.9,29,4,12,steel,200+s)
# Three thin transverse contact rails under the OLED.
frame=Matrix.Identity(4)
for s in (-1,1):
    box(coal,(s*104,66,146.3),(10.8,51,13),1.7,rot(15),c=3)
    for j in range(6):
        box(steel,(s*104,47+j*6.8,148.2+j*1.8),(9.4,2.85,1.27),.29,rot(15))
    box(black,(s*93,56,151),(9,15,2.35),.5,rot(15),c=2)
    box(amber,(s*93,56,152.3),(4.3,8.1,1.),.3,rot(15))
    box(steel,(s*93,47,149.5),(12,.87,.87),.1,rot(15))
    for j in [62,77]:
        box(steel,(s*93,j,153.8+(j-62)*.25),(15,1.45,1.27),.28,rot(15))
    shape(steel2,[(-30,81),(-26,96),(25,115),(24,92),(-9,72)],6,s*109,'YZ',1.75)
    box(steel2,(s*95,-31,95),(45,34,21),3.1,rot(10),c=6)
    stud((s*101,-31,105),'Z',.85)
    for j in range(3):
        box(steel,(s*94,-3-j*8,102-j*2),(18,1.7,2.4),.5,rot(15))
    for y in (251,396):
        stud((s*104,y,75.7),'Z',.51)
    for j in range(5):
        box(steel,(s*103,333+j*8,76.4),(10,1,1),.21)
    for i in range(15):
        box(steel2,(s*66,278+i*8,94.89),(17,1.36,.92),.17)

# Helical collars turn around the same axis as the emissive core.
group='PulseRotor'
pivot=root @ Vector((0,333,78))
for y in (243,305,369,423):
    for i in range(6):
        path=[]
        for j in range(10):
            ang=(i+j*.09)*tau/6
            path.append((43.1*cos(ang),y-13+j*27/9,78+43.1*sin(ang)))
        conduit(steel,path,2.55,6)
group='Keying'
for s in (-1,1):
    box(black,(s*46,349,96),(9,245,9),1.35,c=3)
    for j in range(9):
        box(steel,(s*46,260+j*21,100.8),(7,11.1,1.5),.5,c=2)
    for y in (281,345,407):
        box(red,(s*45,y,102.1),(11,3.3,2.2),.5)
    box(black,(s*38,157,121),(8,47,5),.73,rot(-9))
    box(amber,(s*38,158,124),(3.6,31,2.),.5,rot(-9))
    box(steel,(s*108,418,63),(13,10,7),1.)
    patina(104*s,368,76.2,10,90,42,steel,62+s)
# The back edge is visible on most aspect ratios.
frame=Matrix.Translation((0,-46,94))@rot(15)
box(black,(0,0,0),(163,34,7),1.9,c=8)
box(steel2,(0,0,2),(156,28,5),1.3,c=5)
box(graphite,(0,0,4),(149,25,3),1,c=5)
box(coal,(0,0,6),(85,19,2),.6,c=2)
lettering(bone,'N E U R A L   //   0 9',(0,.2,7.11),66,5.6)
for s in (-1,1):
    stud((s*65,0,5.7),'Z',.74)
    kites(red,48*s-3,0,5.94,3,3.5,12,23)
frame=Matrix.Identity(4)

frame = Matrix.Identity(4)
# Serial markings remain on the body during coil rotation.
group='Service markings'
box(steel2,(0,-21,106),(136,26,6),1.46,rot(8),c=6)
box(coal,(0,-21,109.8),(130,21,4),1.14,rot(8),c=5)
frame=Matrix.Translation((0,-21,112.1))@rot(8)
kites(graphite,-22,0,.26,10,4.8,10,17)
for s in [-1,1]:
    kites(red,s*49-8,0,.12,5,4,10,18)
frame=Matrix.Identity(4)
for s in [-1,1]:
    box(black,(s*105,273,80),(19,42,5),.71,c=4)
    kites(steel,s*105-6,272,82.59,4,4,29,0)
    for y in (255,291):
        box(amber,(s*105,y,82.8),(13,1.46,.33))
    for y in [52,82]:
        box(steel,(s*94,y,156+(y-80)*.26),(16,2,1),.3,rot(15))
    for y in [254,310,369,425]:
        stud((s*84,y,90),'Z',.69)
    for i in range(9):
        box(steel,(s*104,304+i*12,76.51),(11,2,1.3),.21)
    for q in (0,1,2):
        x=s*102
        box(black,(x,90+q*7,109),(23,3.2,2.2),.36,c=1)
        box(amber,(x,90+q*7,110.24),(11,1.26,.76),.24)
for j in range(11):
    box(steel2,(-50+j*10,0,109.3),(7.4,13,5),.75,c=1.8)

group = 'Glove'
# Thumb and segmented knuckles wrap the lower edge of the ceramic shield.
shell(tire,[(231,113,96,28,-116),(290,153,123,35,-94),
            (364,156,124,38,-90),(420,124,101,26,-93)],6,2,x=-79)
for i in range(4):
    y = 281 + i*38
    box(coal,(-42,y,-110),(161,35,61),8,rot(-8,'Y'),c=10,seg=2)
    box(graphite,(-119,y,-112),(54,31,58),5,rot(-19,'Y'),c=7)
    box(steel2,(-148,y,-106),(13,27,37),2.7,rot(-19,'Y'),c=6)
frame = Matrix.Translation((-143,310,-54)) @ rot(12,'Z') @ rot(-9,'Y') @ Matrix.Translation((143,-310,54))
shape(tire,[(233,-109),(227,-59),(245,-19),(275,0),(331,11),(375,3),
            (390,-11),(381,-32),(324,-55),(298,-98)],55,-143,'YZ',7,3)
shape(graphite,[(234,-88),(227,-56),(245,-24),(275,-2),(305,-3),(316,-48),(280,-82)],
      21,-163,'YZ',4.5,2)
shape(steel2,[(238,-66),(251,-29),(272,-13),(294,-15),(304,-42),(275,-64)],9,-175,'YZ',2.8)
stud((-179,272,-38),'X',1.2)
shape(graphite,[(311,-2),(331,7),(364,5),(378,-7),(375,-24),(327,-43)],
      16,-166,'YZ',3.3,2)
shape(bone,[(319,-5),(335,2),(360,0),(368,-6),(365,-17),(332,-30)],
      8,-174,'YZ',2.8)
box(red,(-179,338,-13),(3,7,22),.7,rot(-24))
for i in range(3):
    box(coal,(-149,302+i*6,-8+i),(49,4,37),1.3,rot(14),c=1)
shape(steel2,[(326,2),(335,14),(359,10),(373,1),(374,-9),(354,-2),(331,-5)],36,-147,'YZ',2.75)
box(red,(-147,352,11),(33,9,5),.9,rot(-9),c=3)
shape(graphite,[(228,-61),(231,-34),(255,-6),(286,6),(294,-2),(276,-22),(246,-45),
                (245,-69)],49,-149,'YZ',4.0,2)
box(steel2,(-149,247,-20),(40,29,10),2.9,rot(46),c=5)
for y in [241,250,259]:
    box(coal,(-149,y-5,-14+(y-247)),(32,4,4),1,rot(46))
box(graphite,(-148,277,2),(36,24,10),1.8,rot(16),c=5)
box(crt,(-148,278,8),(19,4,3),.65,rot(16),c=1)
# Padded extension patches, wrist gasket ribs and inset woven seams.
for side in (-1,1):
    for k in range(7):
        y=248+k*6.8
        x=-155+side*14
        z=-9+(y-245)*.57
        box(steel2,(x,y,z),(2.45,3.85,1.7),.41,rot(31))
for j in range(8):
    box(coal,(-151+j*3.,271,5.79),(1.5,10,1),.27,rot(16))
for i in range(5):
    y=324+i*7.9
    box(steel2,(-150,y,11+(y-338)*.08),(25,2.8,3.2),.59,rot(9))
stud((-147,329,12.4),'Z',.53)
box(coal,(-141,274,4.7),(18,7,3.3),.46,rot(16))
box(crt,(-141,274,6.9),(10,3,1.6),.26,rot(16))
for y in [239,253,267]:
    stud((-176,y,-53+(y-240)*1.15),'X',.41)

group = 'Cuff'
frame = Matrix.Translation((-140,263,-117)) @ rot(-44,'Z') @ rot(30)
shell(tire,[(-497,208,210,48,0),(-270,167,172,38,0),(-111,155,150,35,0),
            (-10,123,128,35,0),(40,125,125,29,0)],5,2)
for i in range(4):
    cyl(coal,(0,-10-i*14,0),75+i*2,10,'Y',12,2,pi/12)
cyl(steel2,(0,-70,0),89,37,'Y',12,3,pi/12)
cyl(ice,(0,-76,0),90,8,'Y',12,.8,pi/12)
shell(graphite,[(-388,219,228,54,0),(-131,197,201,40,0),(-87,185,187,42,0)],4)
shape(steel2,[(-46,-362),(46,-362),(56,-241),(49,-146),(28,-117),
              (-31,-117),(-56,-146),(-65,-289)],26,101,'XY',3)
box(coal,(0,-221,117),(80,178,14),2,c=20)
for i in range(7):
    box(steel2 if i>1 else red,(0,-152-i*21,125),(61,12,7),1.4,rot(-5),c=3)
for s in (-1,1):
    shape(graphite,[(-341,-31),(-151,-52),(-107,-20),(-114,37),(-171,53),
                    (-310,47)],22,s*102,'YZ',4)
    for i in range(4):
        box(black,(s*114,-150-i*32,4),(5,15,52),1,rot(25))
    stud((s*115,-283,9),'X',1.25)
for i in range(4):
    h=-9-i*14
    radius=76+i*2
    for j in range(-3,5):
        t=pi*.5+j*pi/12
        box(steel2 if j%4 else graphite,(radius*cos(t),h,radius*sin(t)),
            (5.4,9.3,2.9),.56,rot(90-t*180/pi,'Y'),c=.92)
for j in range(-7,8):
    a=pi*.52+j*.11
    xx=90*cos(a)
    zz=90*sin(a)
    box(coal,(xx,-65,zz),(3.1,13,3.8),.5,rot(90-a*180/pi,'Y'))
    if j%3==0:
        box(steel,(xx,-65,zz),(3.4,8,4.3),.5,rot(90-a*180/pi,'Y'))
for side in [-1,1]:
    for k in range(11):
        box(bone,(side*(55+k*.21),-135-10*k,112.6),(1.6,5.2,1.7),.44,rot(side*25,'Z'))
    stud((side*39,-147,114.4),'Z',.8)
    box(steel2,(side*34,-109,98),(35,25,11),1.73,c=5)
    kites(coal,side*34-11,-110,103.7,6,4.1,15,14)
for k,y in enumerate([-76,-82]):
    cyl(coal,(0,y,0),91.5,1.5,'Y',20,.28,pi/20)


frame = Matrix.Identity(4)


def build(name, vertices, faces, mat, collection,shade=False):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices, [], faces)
    mesh.materials.append(mat)
    mesh.update()
    detail_mesh(mesh,shade=shade)
    obj = bpy.data.objects.new(name, mesh)
    weighted(obj)
    collection.objects.link(obj)
    return obj


# Keep the source file editable by component.
groups = {}
for (label, finish), (verts, faces) in parts.items():
    if label not in groups:
        groups[label] = bpy.data.collections.new(label)
        scene.collection.children.link(groups[label])
    ob=build(label+' • '+finish.name, verts, faces, finish, groups[label])
    if label=='PulseRotor':
        ob.data.transform(Matrix.Translation(-pivot))
        ob.location=pivot

studio = bpy.data.collections.new('View model test')
scene.collection.children.link(studio)
cam = bpy.data.cameras.new('70° vertical')
camera = bpy.data.objects.new('First person',cam)
studio.objects.link(camera)
camera.rotation_euler = (pi*.5,0,0)
scene.camera = camera
cam.sensor_fit='VERTICAL'
cam.lens=cam.sensor_height/(2*tan(radians(35)))
cam.clip_start=.025
cam.clip_end=40
scene.world = bpy.data.worlds.new("Lookdev")
scene.world.color = (.05,.08,.15)
scene.world.use_nodes = True
scene.world.node_tree.nodes['Background'].inputs[0].default_value = (.028,.037,.064,1)
for name, loc, color, power, size in [
    ('Key',(-.75,0,1.25),(.64,.82,1),44,1.5),
    ('Rim',(.95,.82,.22),(1,.08,.14),23,.68),
    ('Bounce',(-.58,1.17,-.39),(.06,.56,1),17,.83),
]:
    light = bpy.data.lights.new(name,'AREA')
    light.energy = power
    light.color = color
    light.shape='DISK'
    light.size=size
    ob = bpy.data.objects.new(name,light)
    studio.objects.link(ob)
    ob.location=loc
    ob.rotation_euler=(Vector((.2,.45,-.2))-Vector(loc)).to_track_quat('-Z','Y').to_euler()
scene.render.engine='CYCLES'
scene.cycles.samples=9
scene.cycles.use_denoising=True
scene.render.resolution_x=1600
scene.render.resolution_y=900
scene.render.resolution_percentage=100
scene.render.image_settings.file_format='PNG'
for area in bpy.context.screen.areas:
    if area.type=='VIEW_3D':
        space=area.spaces.active
        space.overlay.show_overlays=False
        space.region_3d.view_perspective='CAMERA'
        space.shading.color_type='MATERIAL'
if __name__ == '__main__':
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/'driver.blend'), compress=True)
    if path := os.getenv("DRIVER_PREVIEW"):
        scene.render.filepath = path
        bpy.ops.render.render(write_still=True)

    # Batch identical finishes for export.
    bpy.ops.object.select_all(action='DESELECT')
    bake_bvh()
    batches = defaultdict(lambda: ([], []))
    for (key, finish), (verts, faces) in parts.items():
        v, f = batches[key=='PulseRotor',finish]
        offset=len(v)
        v.extend(verts)
        f.extend([tuple(offset+i for i in poly) for poly in faces])
    for (rotor,finish), (v,f) in batches.items():
        part = build('NF09 • '+finish.name,v,f,finish,scene.collection,True)
        if rotor:
            part.name='PulseRotor'
            part.data.transform(Matrix.Translation(-pivot))
            part.location=pivot
        part.select_set(True)
        bpy.context.view_layer.objects.active=part
    bpy.ops.export_scene.gltf(filepath=str(ASSETS/'driver.glb'),use_selection=True,
                             export_format='GLB', export_yup=True, export_apply=True,
                             export_all_vertex_colors=False,
                             export_animations=False, export_lights=False, export_cameras=False)
    print('FX anchor (Blender)',root @ Vector((0,647,0)))
