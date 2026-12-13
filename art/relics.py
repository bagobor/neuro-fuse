"""Build Volt Loom and Null Star. Run blender -b --python art/relics.py.

Set RELIC_PREVIEW to a directory to render both poses. The two models share
the NF-09 camera, support arm and millimetre coordinate system.
"""

from collections import defaultdict
from math import cos, sin, pi, tau, radians
from pathlib import Path
from random import Random
import os
import sys

import bpy
from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import driver as d
from driver import (paint, rot, box, shell, shape, cyl, stud, loops, form,
                    coal, graphite, steel, steel2, bone, black, red)


# Keep the lookdev studio and the arm geometry.
for label, collection in d.groups.items():
    for obj in list(collection.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    bpy.data.collections.remove(collection)
arm = {key:v for key,v in d.parts.items() if key[0] in {'Glove', 'Cuff'}}
d.parts.clear()
d.scene.name = 'Volt Loom'
scenes = [d.scene, d.scene.copy()]
scenes[1].name = 'Null Star'
for scene in scenes:
    scene.use_fake_user = True
    scene.cycles.samples = 7

copper = paint('Brushed copper', 'CE633C', .68, .29, .15)
brass = paint('Antique gold', 'E6AC5C', .8, .26, .18)
ochre = paint('Enamel • chartreuse', 'C6D71D', .3, .32, .31)
iron = paint('Gunmetal olive', '414841', .53, .35, .08)
green = paint('Loom • conductor', '23FF09', .14, .29, 3.0)
lime = paint('Loom • arc', 'CBFF61', .02, .29, 6.0)
jade = paint('Loom • capacitor', '1CA71F', .19, .28, 1.12)
snow = paint('Alabaster', 'F9F3E7', .25, .30, .2)
indigo = paint('Lacquer • midnight', '271A40', .59, .29, .14)
onyx = paint('Event horizon', '020107', .02, 1)
onyx.node_tree.nodes.get('Principled BSDF').inputs['Specular IOR Level'].default_value = 0
violet = paint('Null • corona', '8328FF', .05, .28, 4.3)
lilac = paint('Null • starfire', 'F09BFF', .01, .29, 5.7)
plum = paint('Null • interference', '5514C4', .38, .25, 1.5)
IDENTITY = Matrix.Identity(4)
animated = {}


def point(p):
    return d.root @ d.frame @ Vector(p)


def ball(mat, center, radius, sides=20, rows=12):
    x,y,z = center
    rings = []
    for j in range(rows+1):
        a = (j/rows-.5)*.98*pi
        r = radius*cos(a)
        rings.append([(x+r*cos(i*tau/sides),y+r*sin(i*tau/sides),z+radius*sin(a))
                      for i in range(sides)])
    loops(mat,rings)


def beam(mat, path, r, n=7):
    line = [Vector(p) for p in path]
    guide = Vector((0,0,1))
    rings=[]
    for j,p in enumerate(line):
        tangent = (line[min(j+1,len(line)-1)]-line[max(j-1,0)]).normalized()
        if abs(guide.dot(tangent))>.98:
            guide = Vector((1,0,0))
        side = guide.cross(tangent).normalized()
        guide = tangent.cross(side).normalized()
        rad = r(j/(len(line)-1)) if callable(r) else r
        rings.append([p+rad*(cos(i*tau/n)*side+sin(i*tau/n)*guide) for i in range(n)])
    loops(mat,rings)


def arc(mat, inner, outer, z, depth, start, span, steps=16, b=0):
    rings=[]
    for i in range(steps+1):
        t=start+span*i/steps
        rings.append([(r*cos(t),r*sin(t),z+w) for r,w in (
            (inner,-depth*.5),(outer,-depth*.5),(outer,depth*.5),(inner,depth*.5))])
    loops(mat,rings,b)


def stud_ring(mat, radius, z, n, width, length, depth, offset=0):
    for i in range(n):
        a = i*tau/n+offset
        box(mat,(radius*cos(a),radius*sin(a),z),(length,width,depth),.3,rot(a*180/pi,'Z'))


def save_model(scene, filename, arm_color, trim):
    # One draw per finish and pivot in the exported file.
    d.parts.update({(group,arm_color if mat in [d.crt,d.ice] else trim if mat==red else mat):geo
                    for (group,mat),geo in arm.items()})
    edit = {}
    batches = defaultdict(lambda: ([],[],[]))
    for (label,finish),(verts,faces) in d.parts.items():
        if label not in edit:
            edit[label]=bpy.data.collections.new(filename+' • '+label)
            scene.collection.children.link(edit[label])
        edit_obj=d.build(label+' • '+finish.name, verts,faces,finish,edit[label])
        pivot = animated.get(label, Vector((0,0,0)))
        if label in animated:
            edit_obj.data.transform(Matrix.Translation(-pivot))
            edit_obj.location=pivot
        name = label if label in animated else scene.name
        v,f,materials = batches[name]
        offset = len(v)
        v.extend(Vector(p)-pivot for p in verts)
        f.extend(tuple(i+offset for i in face) for face in faces)
        materials.extend([finish]*len(faces))
    d.bake_bvh()
    # Export all batches from the active scene, then discard the flattened copies.
    bpy.ops.object.select_all(action='DESELECT')
    tmp=[]
    for name,(v,f,materials) in batches.items():
        mesh=bpy.data.meshes.new(name)
        mesh.from_pydata(v,[],f)
        palette = list(dict.fromkeys(materials))
        for mat in palette:
            mesh.materials.append(mat)
        slots={mat:i for i,mat in enumerate(palette)}
        mesh.polygons.foreach_set('material_index',[slots[mat] for mat in materials])
        mesh.update()
        d.detail_mesh(mesh,animated.get(name,Vector((0,0,0))))
        ob=bpy.data.objects.new(name,mesh)
        d.weighted(ob)
        d.scene.collection.objects.link(ob)
        if name in animated:
            ob.location = animated[name]
        ob.select_set(True)
        bpy.context.view_layer.objects.active=ob
        tmp.append(ob)
    bpy.ops.export_scene.gltf(filepath=str(d.ASSETS/(filename+'.glb')),
                             use_selection=True, use_active_scene=True,
                             export_format='GLB', export_yup=True, export_apply=True,
                             export_all_vertex_colors=False, export_animations=False,
                             export_lights=False, export_cameras=False)
    for ob in tmp:
        mesh = ob.data
        bpy.data.objects.remove(ob, do_unlink=True)
        bpy.data.meshes.remove(mesh)
    animated.clear()
    d.parts.clear()
    d.frame = IDENTITY


# Volt Loom. A laminated U-shaped core cradles two split resonators.
d.group = 'Inductor'
shell(coal,[(-116,176,175,44,-31),(-58,206,187,37,-19),(123,228,201,39,-9),
            (244,247,184,33,-18),(310,235,136,30,-29),(390,205,113,30,-36)],4,2)
shell(iron,[(-83,209,188,37,-18),(-55,236,204,48,-13),(87,248,211,45,-11),
            (138,224,194,39,-8)],4,2)
for y in (-72,-34,11,65):
    shell(black,[(y,245,216,47,-12),(y+24,245,216,47,-12)],2)
    shell(steel2,[(y+3,249,219,47,-12),(y+10,249,219,47,-12)],1)
shell(ochre,[(55,251,221,49,-12),(77,251,221,49,-12)],2)
for s in (-1,1):
    shape(iron,[(32,-48),(34,49),(77,78),(228,71),(271,42),(262,-65),(121,-78)],
          26,115*s,'YZ',4.5,2)
    shape(coal,[(61,-31),(70,22),(106,59),(217,55),(239,36),(229,-35),
                (126,-49)],14,128*s,'YZ',3,2)
    shape(copper,[(108,42),(133,54),(198,52),(221,39),(213,-26),(147,-29),
                  (125,-14)],6,135*s,'YZ',2)
    for j in range(7):
        y=112+14*j
        box(black,(s*141,y,13),(10,7,75),1.2,rot(17))
    for y in [69,225]:
        stud((s*133,y,5),'X',1.25)
    box(graphite,(s*100,193,71),(44,209,51),5,c=12)
    box(ochre,(s*101,189,95),(38,136,16),3,c=8)
    for y in [134,157,180,203,226]:
        box(coal,(s*103,y,104),(39,9,5),.8,rot(s*22,'Z'))
    box(steel2,(s*108,34,65),(40,99,56),3,c=12)
    stud((s*108,16,93),'Z',1.25)
    for k in range(2):
        path=[(s*(104+34*sin(t*pi)), 32+155*t, 58+56*sin(t*pi)+k*16) for t in [i/21 for i in range(22)]]
        beam(copper if k==0 else coal,path,8)
        for i in [4,9,14,19]:
            beam(steel2,path[i-1:i+1],9)
    # Suspension cheeks and flexible return lines.
    shape(graphite,[(176,-76),(230,-79),(364,-62),(414,-28),(430,19),
                    (413,47),(304,49),(245,29)],51,96*s,'YZ',5,2)
    shape(iron,[(214,-32),(310,-26),(380,-24),(411,16),(376,49),
                (289,49),(254,33)],23,120*s,'YZ',4)
    for i in range(6):
        box(black,(s*134,268+i*20,13),(8,12,50),1.4,rot(-18))
        box(jade,(s*138,268+i*20,13),(2,3,36),.5,rot(-18))
box(iron,(0,248,63),(154,155,48),6,c=21)
for j in range(6):
    box(black,(0,207+18*j,87),(116,11,8),2,c=4)
    box(green if j<=2 else copper,(0,207+18*j,91),(74,4,3),.6,c=1)

d.group='Split resonators'
d.frame = Matrix.Translation((0,240,0)) @ rot(-7) @ Matrix.Translation((0,-240,0))
for s in (-1,1):
    x=121*s
    shell(iron,[(237,93,103,21,13),(354,91,114,24,20),(426,83,109,22,26),
                (524,75,88,16,34),(646,58,71,16,39)],3,2,x=x)
    box(black,(x,304,66),(82,158,53),5,c=13)
    box(steel2,(x,308,91),(74,135,23),3,c=12)
    box(ochre,(x,324,102),(71,74,9),2,c=6)
    for dy in [-16,0,16]:
        box(coal,(x,324+dy,107),(54,7,3),.6,rot(21*s,'Z'))
    for dy in [-52,52]:
        stud((x,310+dy,103),'Z',1.12)
    cyl(jade,(x,443,55),43,119,'Y',16,1)
    for i in range(8):
        cyl(copper,(x,393+14*i,55),46,9,'Y',16,1.25)
    for y in (381,497):
        cyl(graphite,(x,y,55),54,16,'Y',12,2)
        cyl(steel,(x,y+1,55),55,7,'Y',12,.7)
    for k in (-1,1):
        box(steel2,(x+36*k,450,84),(12,143,14),1.6)
        box(green,(x+36*k,453,91),(5,91,6),.74)
    shell(ochre,[(507,84,94,24,48),(528,92,106,23,48),
                (562,81,91,21,52)],2,x=x)
    for y in (512,538):
        box(coal,(x,y,99),(44,9,8),1)
    cyl(graphite,(x,611,58),51,97,'Z',12,3,pi/12)
    cyl(copper,(x,611,96),55,14,'Z',12,2,pi/12)
    cyl(black,(x,611,111),50,20,'Z',12,2,pi/12)
    cyl(green,(x,611,119),47,9,'Z',12,1.5,pi/12)
    cyl(steel2,(x,611,126),54,9,'Z',12,1.5,pi/12)
    ball(green,(x,611,145),38)
    ball(lime,(x-5*s,602,153),26.7)
    for z,r in [(161,36),(139,39)]:
        beam(copper,[(x+r*cos(j*tau/24),611+r*sin(j*tau/24),z) for j in range(25)],2.6)
    for k in (-1,1):
        box(iron,(x+39*k,295,40),(13,102,54),2.1,c=5)
        for y in [262,281,300,319]:
            box(black,(x+46*k,y,38),(4,11,45),.5,rot(-12))
    for j in range(3):
        a = j*tau/3 + pi/3 * (s+1)/2
        if abs(cos(a))>.9:
            continue
        box(iron,(x+43*cos(a),611+43*sin(a),132),(16,12,51),2,rot(a*180/pi,'Z'),c=4)

d.group='VoltArc'
animated[d.group]=point((0,611,147))
print('Volt anchor',animated[d.group])
for path,rad,mat in [
    ([(-119,611,145),(-78,596,150),(-57,611,167),(-46,615,153),(-21,605,163),
      (-27,600,138),(6,605,154),(25,617,147),(39,620,165),(86,609,137),(122,611,145)],4,lime),
    ([(-88,620,145),(-72,620,120),(-47,609,116),(-61,612,106),(-17,616,79)],2.1,green),
    ([(6,605,154),(-10,632,180),(10,634,178),(32,641,197)],1.8,green),
    ([(47,620,159),(67,605,119),(51,621,126),(56,618,101),(37,620,93)],1.7,lime),
]:
    beam(mat,path,lambda t:rad*(1-.61*t) if rad<4 else rad,5)

d.group='Flux dial'
d.frame=Matrix.Translation((0,99,115)) @ rot(29) @ Matrix.Scale(.851,4)
cyl(steel2,(0,0,0),100,52,'Z',12,4,pi/12)
cyl(black,(0,0,23),93,18,'Z',24,2)
cyl(copper,(0,0,30),86,13,'Z',32,2)
cyl(coal,(0,0,35),81,14,'Z',32,2)
cyl(graphite,(0,0,42),55,11,'Z',16,2)
cyl(black,(0,0,48),48,6,'Z',18,1.3)
stud_ring(steel,54,49,40,1.9,6,2.5)
for i in range(4):
    arc(copper,40,42,52,2,i*pi*.5+.13,1.31,8)
stud_ring(steel,91,36,12,7,14,8,pi/12)
for i in range(28):
    a = tau*i/28+.025
    arc(green if i<21 else jade,62,73,44,5,a,.164,3)
for i in range(4):
    a=tau*i/4+pi/4
    stud((87*cos(a),87*sin(a),39),'Z',1.15)
shape(ochre,[(-26,-3),(-3,34),(22,34),(3,8),(27,8),(-21,-36),(-6,-3)],4,53,'XY',.8)
shape(lime,[(-17,1),(0,29),(13,29),(-5,4),(17,4),(-12,-23),(0,1)],2,56,'XY',.6)
# Copper coil monitor. Nested graduations and chamfered hall sensor housings.
for i in range(28):
    a=i*tau/28+.025
    arc(coal,65,68,46.67,.55,a-.004,.172,4)
    arc(lime if i<21 else copper,71,72,46.85,.34,a+.006,.142,3)
    if i%2==0:
        arc(brass,57,60,46.2,1.6,a,.152,3)
for i in range(4):
    arc(steel,76,77,45,1.5,pi*i/2+.02,1.52,12)
    arc(steel2,33,36,51.4,.74,pi*i/2+.11,1.3,12)
    arc(copper,38,42,52.14,1.93,pi*i/2+.04,.045,1)
for s in (-1,1):
    for j in range(3):
        a=pi*.5*(s+1)+.21+j*.154
        box(steel,(34*cos(a),34*sin(a),52.18),(6,1.15,.94),.23,rot(a*180/pi,'Z'))
    stud((s*32,-8,51.83),"Z",.38)
    for j in range(5):
        a=pi*.5*(s+1)-.29-.05*j
        box(brass,(87*cos(a),87*sin(a),41),(13,1.42,6),.43,rot(a*180/pi,'Z'))
    d.patina(30*s,-16,51.26,7,9,9,steel,682+s)
d.frame=IDENTITY
d.group='Rectifier'
for s in (-1,1):
    box(iron,(s*102,-3,92),(28,72,20),3,c=6)
    box(coal,(s*102,-2,103),(25,58,6),1.5,c=5)
    for j in range(4):
        box(brass,(s*102,-21+j*13,107),(18,5,3),.67,c=1)
    box(black,(s*65,-23,113),(35,33,10),2,c=6)
    for i in range(3):
        box(jade if i==2 else green,(s*65,-33+i*8,118.4),(23,4,1.72),.53,c=1)
    stud((s*96,64,101),"Z",1.1)
    box(steel,(s*102,183,104),(5,126,2),.32,c=1)
    stud((s*100,127,104.31),"Z",.55)
    stud((s*100,247,104.31),"Z",.55)
    # Thin anodized braids follow the rounded flexible conduit.
    for i in range(8):
        t=(i+1)/9
        path=[(s*(104+34*sin(q*pi)),32+155*q,58+56*sin(q*pi)) for q in [t-.006,t+.006]]
        beam(brass,path,8.56)
    for i in range(5):
        y=117+i*14
        box(steel,(s*147,y,17),(2.51,2.2,38),.3,rot(17))
    box(ochre,(s*143,106,10),(4,23,58),.97,rot(12))
    for j in range(4):
        box(black,(s*146,105+(j-2)*4,7+j*4),(1.8,10,3.4),.42,rot(-18))
    box(steel,(s*141,106,49),(6,28,4),.91)
    for y in [144,201]:
        box(steel2,(s*141,y,-3),(9,17,51),1.63,rot(12),c=3)
        box(coal,(s*146,y,-3),(4,12,46),.99,rot(12))
        box(jade,(s*148,y,-3),(3,5,32),.47,rot(12))
    d.patina(101*s,175,103.2,30,116,48,steel2,89+s)
d.frame=Matrix.Translation((0,-12,109))@rot(17)
box(coal,(0,0,0),(78,28,11),2,c=5)
box(steel2,(0,0,6),(75,25,5),1,c=4)
box(black,(0,0,9),(70,21,2),.6,c=3)
d.kites(graphite,-24,.5,10.33,11,4.8,10,-18)
d.frame=Matrix.Translation((0,240,0)) @ rot(-7) @ Matrix.Translation((0,-240,0))
for s in (-1,1):
    x=121*s
    box(iron,(x,273,108),(68,24,10),1.7,c=7)
    box(black,(x,273,113.67),(53,17,3),.61,c=5)
    d.lettering(bone,'A  /  1' if s<0 else 'B  /  2',(x,273,115.53),36,7)
    for i in range(4):
        box(brass,(x-18+i*12,358,109),(8,3,2.65),.53)
    for i in range(8):
        k=i*tau/8+pi/8
        cyl(steel,(x+46*cos(k),611+46*sin(k),135),3.6,9,'Z',8,.37)
    for h in [126,146]:
        for j in range(4):
            a=j*pi/2+.14
            d.frame = Matrix.Translation((0,240,0))@rot(-7)@Matrix.Translation((0,-240,0))@Matrix.Translation((x,611,0))
            arc(brass,40,44,h,4,a,1.22,8,.25)
    d.frame=Matrix.Translation((0,240,0)) @ rot(-7) @ Matrix.Translation((0,-240,0))
d.frame=IDENTITY

save_model(scenes[0],'volt',green,ochre)

# Null Star. Interlocking ceramic petals rise around the compact gravity well.
d.group='Cradle'
shell(indigo,[(-123,165,191,52,-41),(-42,184,205,47,-32),(143,229,199,52,-40),
              (260,229,186,43,-71),(349,200,133,31,-94),(396,127,89,32,-93)],4)
shell(bone,[(-89,172,185,42,-9),(-59,202,193,51,-16),(96,220,199,61,-22),
            (196,219,172,39,-39),(240,204,121,31,-69)],4,2)
for y,w,z in [(-22,213,-16),(11,216,-18),(59,223,-20)]:
    shell(indigo,[(y,w,200,51,z),(y+13,w,200,51,z)],1.6)
    shell(brass,[(y+2,w+4,204,51,z),(y+7,w+4,204,51,z)],1)
for s in (-1,1):
    # Fluted upper fins and exposed struts.
    shape(snow,[(-71,-39),(-45,48),(-8,65),(58,67),(120,44),(183,12),
                (242,8),(294,44),(266,-16),(234,-59),(182,-78),(28,-63)],
          39,110*s,'YZ',5,2)
    shape(indigo,[(-44,-27),(-29,18),(4,39),(54,37),(101,21),(137,-4),
                  (188,-22),(234,-17),(215,-43),(164,-59),(46,-44)],8,132*s,'YZ',2.25)
    shape(brass,[(-24,-18),(-17,4),(6,22),(54,21),(94,8),(136,-13),
                 (174,-31),(213,-31),(172,-42),(117,-27),(81,-6),(34,3)],
          5,138*s,'YZ',1.1)
    for i in range(3):
        box(violet,(142*s,34+i*16,7),(6,5,24),1,rot(-31))
    shape(indigo,[(95,-71),(130,7),(165,43),(214,54),(256,32),(301,8),
                  (369,32),(401,9),(405,-81),(285,-122),(174,-105)],37,85*s,'YZ',5)
    shape(bone,[(127,-68),(144,15),(169,46),(206,46),(257,22),
              (305,-3),(380,0),(441,21),(401,-48),(307,-84),(226,-94)],
          31,114*s,'YZ',4,2)
    shape(brass,[(177,25),(215,16),(251,-4),(278,-19),(366,-14),
                 (306,-27),(261,-28),(232,-10),(195,4)],5,131*s,'YZ',1)
    for i in range(3):
        y=168+i*17
        shape(indigo,[(y,-15),(y+8,-15),(y+17,-51),(y+8,-45)],5,131*s,'YZ',.8)
    path = [(s*(89+32*sin(t*pi)),60+295*t,64+14*sin(t*2*pi)-44*t)
            for t in [i/24 for i in range(25)]]
    beam(indigo,path,13)
    beam(brass,[(x,y,z+10) for x,y,z in path],5)
    beam(violet,[(x+7*s,y,z+7) for x,y,z in path],3)
    # Tall orbital guards rise around the star.
    shape(snow,[(190,-30),(234,32),(308,8),(354,26),(405,98),(481,135),
                (457,70),(424,10),(377,-34),(294,-46)],28,151*s,'YZ',4,2)
    shape(indigo,[(228,-16),(243,18),(301,-1),(360,12),(410,87),(456,111),
                  (420,45),(390,5),(344,-16),(275,-24)],8,166*s,'YZ',2)
    shape(violet,[(258,3),(315,-7),(352,-1),(382,24),(416,78),
                  (442,97),(415,54),(379,5),(336,-12),(302,-13)],3,171*s,'YZ',.7)
    shape(brass,[(335,19),(358,28),(403,100),(479,136),(465,115),(409,85),(362,20)],
          32,151*s,'YZ',1.4)
    shape(indigo,[(408,104),(474,136),(461,124),(413,99)],
          20,151*s,'YZ',.8)
    shape(lilac,[(421,111),(464,134),(455,125),(424,109)],
          7,151*s,'YZ',.5)
    box(indigo,(s*151,235,2),(31,19,42),3,rot(17),c=5)
    box(brass,(s*151,233,3),(19,15,30),2,rot(17),c=5)
    box(violet,(s*151,228,3),(6,13,24),2,rot(17),c=2)
    for k in range(4):
        y=285+12*k
        box(brass,(s*151,y,11+(k-2)*2),(30,4,7),1,rot(11))
    # Rear shroud.
    shape(snow,[(-78,30),(-60,54),(-6,87),(54,96),(118,108),(191,93),
                (241,56),(174,59),(105,62),(35,60),(-43,36)],39,s*76,'YZ',4,2)
    for i in range(4):
        box(indigo,(s*79,44+i*14,95+i*2),(39,6,9),1,rot(8),c=2)
    box(brass,(s*79,109,105),(39,8,9),1,rot(3))
    box(plum,(s*79,127,105),(39,18,9),1,rot(-6))
    for x,t in [(81,12),(66,9)]:
        box(brass,(s*x,2,88),(3,63,3),.6,rot(t))
    for y in (-23,-15,-7):
        box(indigo,(s*73,y,88+y*.17),(12,3,4),.5,rot(11))
    path = [(s*(115-5*t),-30+126*t,54+sin(t*pi)*11-15*t)
            for t in [i/19 for i in range(20)]]
    beam(brass,path,2.8)

# The sigil echoes the negative space inside the hovering star.
d.group='Occultation'
d.frame=Matrix.Translation((0,90,90)) @ rot(24)
shape(indigo,[(-81,44),(-49,87),(0,112),(49,87),(81,44),(65,-18),
              (0,-120),(-65,-18)],48,0,'XY',5,2)
for mat,z,k in [(brass,24,1),(snow,30,.89),(indigo,36,.74),(brass,42,.63),(black,47,.54)]:
    shape(mat,[(x*k,y*k) for x,y in [(-73,36),(0,103),(73,36),(63,-14),
                  (0,-109),(-63,-14)]],9,z,'XY',2.1)
for mat,z,k in [(plum,54,1.0),(violet,56,.84),(lilac,59,.47)]:
    shape(mat,[(x*k,y*k) for x,y in [(0,46),(8,12),(28,5),(7,-4),(0,-45),
              (-7,-4),(-28,5),(-8,12)]],4,z,'XY',.8)
for s in (-1,1):
    for i in range(3):
        box(brass,(s*(41+i*5),-17+i*9,33),(11,3,4),.5,rot(-s*32,'Z'))

# Fine inlaid enamel work, nested constellations with bright star points.
d.group='Astrolabe'
d.frame=Matrix.Translation((0,90,90)) @ rot(24)
for a0 in [0,pi]:
    for off in [-.16,.17]:
        arc(brass,29,30,53,.34,a0+off-.36,.69,11)
    for i in range(-3,4):
        a=a0+i*.145
        r=33+4*cos(a*2)
        box(lilac if i==0 else brass,(r*cos(a),r*sin(a),53.35),(1.65,1.65,.5),angle=rot(45,'Z'))
    for i in range(-7,8):
        a=a0+i*.063
        box(snow if i in (-4,4) else brass,(40*cos(a),40*sin(a),52.76),
            (5 if i%4==0 else 2.6,.93,.56),angle=rot(a*180/pi,'Z'))
for s in [-1,1]:
    path=[(s*x,y,44) for x,y in [(24,39),(40,28),(43,21),(35,-4),(10,-44)]]
    beam(indigo,path,1.12)
    path=[(s*x,y,38) for x,y in [(6,71),(52,27),(42,-17),(13,-60)]]
    beam(brass,path,.95)
    for x,y in [(8,71),(54,28),(28,-44)]:
        box(indigo,(x*s,y,38),(8,8,2),.46,rot(45,'Z'),c=1)
        box(brass,(x*s,y,39.15),(5.21,5.21,.89),.33,rot(45,'Z'),c=1)
        box(violet,(x*s,y,39.9),(2.29,2.29,.7),.22,rot(45,'Z'))
    for j in range(7):
        y=9+6*j
        x=52-j*3.65
        box(brass,(s*x,y,38.4),(3.5,1.02,.85),angle=rot(-s*32,'Z'))
    for j in range(3):
        box(snow,(s*(12+j*6),58-j*7,43.4),(5.3,2.3,1.92),.45,rot(-s*42,'Z'))
    d.patina(44*s,21,42.7,8,11,8,snow,96+s)
d.lettering(brass,'N U L L',(0,-61,40),22,4.3)
d.frame=IDENTITY
for s in (-1,1):
    box(indigo,(s*76,16,94),(29,23,9),1.12,rot(6),c=4)
    box(brass,(s*76,16,99),(27,20,3),.59,rot(6),c=3)
    box(coal,(s*76,16,101),(23,17,2),.58,rot(6),c=3)
    box(lilac,(s*76,16,102.62),(8,8,2),.45,rot(45,'Z'),c=1)
    for j in range(5):
        box(brass,(s*78,39+j*14,95+j*2),(33,1.44,2.2),.34,rot(8))
    for i in range(4):
        y=-55+i*7.5
        box(brass,(s*78,y,60+1.1*(y+56)),(25,2.2,5),.35,rot(36))
    for i in range(12):
        t=i/12+.03
        path=[(s*(89+32*sin(u*pi)),60+295*u,64+14*sin(u*2*pi)-44*u) for u in [t-.006,t+.006]]
        beam(brass if i%3==0 else indigo,path,14.5)
    for i in range(6):
        y=265+i*18
        box(brass,(s*172,y,2+i*.9),(1.62,9.,3.21),.39,rot(-44))
    for c,w,m in [(16,2,brass),(11,2.5,indigo),(6,3,violet)]:
        box(m,(s*171,394,34),(w,c,c),.47,rot(45),c=.45)
    for j in range(4):
        box(brass,(s*151,315+j*8,10+j*.83),(27,2.32,3.1),.37,rot(15))
    for i in range(5):
        y=138+i*12
        box(indigo,(s*113,y,44+i*1.1),(29,4,3.6),.92,rot(4),c=1)
    for j in range(5):
        box(indigo,(s*142,196+j*18,-23-j*1.87),(3.48,7.5,12),.73,rot(25))
    d.patina(77*s,72,97.,32,52,28,indigo,129+s)
    d.patina(152*s,240,24.,22,26,26,indigo,14+s)


origin = Matrix.Translation((0,444,70)) @ rot(-19,'Z') @ rot(68)
d.frame=origin
print('Null anchor',point((0,0,0)),'axis',(point((0,0,1))-point((0,0,0))).normalized())
d.group='Singularity'
ball(onyx,(0,0,0),47,32,20)
for i in range(6):
    a=i*pi/3
    arc(lilac,46,50,0,8,a+.005,pi/3-.01,14)
    arc(violet,49,56,-3,10,a+.005,pi/3-.01,14)
    arc(plum,55,62,-7,6,a+.01,pi/3-.02,14)
# A narrow accretion disc crosses the spherical shadow.
d.frame=origin @ rot(17,'Z') @ rot(79)
for i in range(4):
    arc(violet,58,66,0,2.2,i*pi/2,.5*pi-.003,15)
    arc(lilac,66,68,0,2,i*pi/2,.5*pi-.004,15)
    arc(plum,69,75,0,1.5,i*pi/2,.5*pi-.018,15)
d.frame=origin
d.group='NullOrbit'
animated[d.group] = point((0,0,0))
for i in range(6):
    a = i*tau/6+.12
    span = .76 if i%2 else .91
    arc(indigo,74,94,0,24,a,span,14,2.0)
    arc(violet,72,76,10,8,a,span,14,1)
    arc(snow if i%2 else brass,79,89,12,8,a+.03,span-.06,14,1.2)
    arc(lilac,89,92,6,4,a+.04,span-.08,14)
    for j in range(3):
        t=a+.16+j*.091
        box(indigo,(84*cos(t),84*sin(t),17),(10,3,4),.4,rot(t*180/pi,'Z'))
    t=a+span+.071
    box(violet,(83*cos(t),83*sin(t),0),(16,12,15),2,rot(t*180/pi+38,'Z'),c=3)

d.group='NullHalo'
animated[d.group]=point((0,0,0))
for i in range(4):
    a = i*pi*.5+.17
    arc(indigo,103,131,-11,29,a,.94,17,2)
    arc(snow,109,128,3,16,a,.94,17,2)
    arc(brass,105,109,8,8,a,.94,14,.6)
    arc(violet,129,134,-6,19,a,.95,17,.8)
    arc(lilac,101,104,-3,5,a-.11,1.14,17,.4)
    arc(plum,115,122,-7,6,a+1, .36,7)
    t = a+1.22
    for mat,r,z in [(brass,18,4),(indigo,13,8),(lilac,8,13)]:
        box(mat,(119*cos(t),119*sin(t),z),(r,r,10),1,rot(45+t*180/pi,'Z'),c=1.6)
    for j in range(4):
        t=a+.35+j*.082
        box(brass,(119*cos(t),119*sin(t),13),(17,4,6),1,rot(t*180/pi+12,'Z'))
    for j in range(2):
        t=a+.121+j*.7
        cyl(indigo,(119*cos(t),119*sin(t),12),5,4,'Z',8,.5)
        cyl(violet,(119*cos(t),119*sin(t),15),3,3,'Z',8,.4)
rng=Random(1366)
for i in range(38):
    t=rng.uniform(0,tau)
    r=rng.choice((68,98,142))+rng.uniform(-5,5)
    k=rng.uniform(2,6)
    box(lilac if i%4==0 else violet,(r*cos(t),r*sin(t),rng.uniform(-34,27)),
        (k,k*.75,k*1.88),.4,rot(rng.uniform(0,180)) @ rot(rng.uniform(0,180),'Y'))

save_model(scenes[1],'null',violet,brass)
bpy.ops.wm.save_as_mainfile(filepath=str(d.ART/'relics.blend'), compress=True)
if path := os.getenv('RELIC_PREVIEW'):
    for scene,model in zip(scenes,['volt','null']):
        scene.render.filepath=str(Path(path)/(model+'.png'))
        bpy.ops.render.render(write_still=True, scene=scene.name)
