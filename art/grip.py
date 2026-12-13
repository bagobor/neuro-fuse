"""Ren pinching the ticket on its blue stub. Run blender -b -P art/grip.py."""

from math import exp
from pathlib import Path
import sys
import bpy
ART=Path(__file__).resolve().parent
sys.dont_write_bytecode=True
sys.path.insert(0,str(ART))
from hands import V, X, Y, Z, Part, arm, digit, nail, plate, nails, finalise, BVHTree, export, collection, scene, world

grp=collection("Admission")
p=Part("GripSkin")
q=Part("GripDetails")

# Model the glTF ticket in millimetres. The card spans +/-206.25 and +/-106.25.
wrist=V((275,-145,9))
arm(p,q,wrist,V((.56,-.78,.40)),V((.28,.14,1)))
digit(p,[(283,-156,11,12,13),(277,-146,9,28,19),(267,-134,2,34,22),
         (255,-118,-1,37,22),(242,-106,-6,40,22),(234,-96,-10,39,20),
         (226,-89,-14,33,17),(219,-84,-18,24,14),(212,-83,-19,14,8)],V((-.67,-.75,0)))
# First finger presses against the back of the ticket.
digit(p,[(250,-92,-6,14),(242,-79,-9,14),(232,-66,-12,13),(222,-56,-14,12),
         (211,-49,-15,11.3),(200,-46,-16.4,10.7),(191,-46,-16,10),
         (180,-47,-14,9.4),(170,-49,-13.3,9.2),(166,-50,-13.3,8),
         (162.5,-51,-13.64,5.5),(160.6,-52,-13.8,1.8)])
nail(q,(180,-47,-23.5),(164,-51,-21.5),5.66,(.04,.24,-1))
# Three curled fingers support the outer corner below the coupon.
for delta in range(3):
    x=delta*14
    y=delta*-12
    z=delta*2
    r=1.-delta*.07
    nodes=[(242,-107,-9,14),(232,-96,-18,14),(222,-90,-26,12),
           (202,-87,-34,11.4),(191,-89,-33,10.9),(184,-95,-29,10),
           (179,-105,-24,9.6),(179,-113,-17,9.4),(181,-119,-9,9.35),
           (186,-123,-1,8.9),(190,-125,8,8.1),(196,-126,12,7.4),
           (200,-126,14,5.3),(203,-126,15.4,1.5)]
    digit(p,[(a+x,b+y,c+z,d*r) for a,b,c,d in nodes],Z)
    nail(q,(184+x,-130+y,8+z),(193+x,-128+y,17+z),4.78*r,(-.4,-.83,.53))

# The thumb bends across the face of the stub.
digit(p,[(267,-119,10,9),(251,-115,10,18),(240,-108,12,19.7),
         (228,-98,13.5,17.8),(218,-90,14.7,15.5),(210,-83,16,13.3),
         (200,-75,16.5,12.0),(192,-69,16.6,12.3),(183,-63,16,11.5),
         (176,-58,15.6,11.13),(170,-54.3,15.4,10.15),(166,-52.9,15.5,7.5),
         (163,-52,15.2,4.8),(161.6,-51.6,15,1.45)],Z)
nail(q,(185,-63,27.5),(170,-54,25),7.24,(.015,.13,1.))

skin=finalise(p,grp,True)
for vertex in skin.data.vertices:
    x,y,z=vertex.co*1000
    if x<219 and z>-119:
        t=max(0,min(1,(218-x)/10,(z+118)/10))
        t=t*t*(3-2*t)
        if abs(y)<8:
            d=4.13
            contact=d+(8-d)*exp((abs(y)-8)*3.4/(8-d))
            vertex.co.y=(-1 if y<0 else 1)*(abs(y)+(contact-abs(y))*t)*.001
bvh=BVHTree.FromPolygons([(v.co.x*1000,v.co.z*1000,-v.co.y*1000) for v in skin.data.vertices],[f.vertices[:] for f in skin.data.polygons])
for spec in nails:
    plate(q,bvh,*spec)
details=finalise(q,grp)
skin.select_set(True)
details.select_set(True)
bpy.context.view_layer.objects.active=skin
bpy.ops.object.join()
skin.name="Grip"
export(grp,"grip")
bpy.ops.wm.save_as_mainfile(filepath=str(ART/"grip.blend"),compress=True)

def preview(folder):
    bpy.ops.import_scene.gltf(filepath=str(ART.parent/"assets/ticket.glb"))
    for ob in scene.objects:
        if ob!=skin and not ob.parent:ob.scale=(.25,)*3
    scene.world=bpy.data.worlds.new("Ward")
    scene.world.node_tree.nodes.get("Background").inputs["Color"].default_value = (.037,.072,.145,1)
    scene.render.engine="CYCLES"
    scene.cycles.samples=4
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1024
    scene.render.resolution_y=652
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG'
    camera=bpy.data.cameras.new("View")
    camera.clip_start=.001
    camera.lens=47
    scene.camera=bpy.data.objects.new("View",camera)
    scene.collection.objects.link(scene.camera)
    def point_at(ob,xyz):
        ob.rotation_euler=(V(world(xyz))-ob.location).to_track_quat('-Z','Y').to_euler()
    def area(xyz,rgb,power,size):
        lm=bpy.data.lights.new("Area",'AREA')
        lm.color=rgb;lm.energy=power;lm.shape='DISK';lm.size=size
        obj=bpy.data.objects.new("Light",lm)
        scene.collection.objects.link(obj)
        obj.location=world(xyz)
        point_at(obj,(150,-55,0))
    area((-90,202,270),(1,.84,.72),4.1,.35)
    area((240,120,-244),(.17,.81,1),5.3,.27)
    area((390,-70,275),(.84,.22,.35),1.49,.23)
    def shoot(name,eye,target):
        scene.camera.location=world(eye)
        point_at(scene.camera,target)
        scene.render.filepath=str(folder/(name+'.png'))
        bpy.ops.render.render(write_still=True)
    shoot("front",(6,83,808),(50,-42,0))
    shoot("detail",(84,-214,353),(200,-89,0))
    shoot("back",(311,11,-454),(205,-77,0))
if "--" in sys.argv:
    preview(Path(sys.argv[sys.argv.index("--")+1]))
