"""Build Deep Cache in metres. Run blender -b --python art/reactor.py.

Set REACTOR_PREVIEW to a PNG path for a test render. The mesh builder
uses Bevy coordinates, with the iris facing +Z. Each assembly pivots at zero.
"""

from math import sin, cos, pi, tau, radians
from pathlib import Path
from random import Random
import os

import bmesh
import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
ASSETS = ART.parent/'assets'
ASSETS.mkdir(exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.filepaths.save_version = 0
scene = bpy.context.scene
rng = Random(2718)
palette = []


def paint(name, rgb, metal, rough, light=0.0):
    base = tuple((int(rgb[i:i+2], 16)/255)**2.2 for i in range(0, 6, 2)) + (1.0,)
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    shader = material.node_tree.nodes.get("Principled BSDF")
    material.diffuse_color = base
    shader.inputs['Base Color'].default_value = base
    shader.inputs['Metallic'].default_value = metal
    shader.inputs['Roughness'].default_value = rough
    shader.inputs['Emission Color'].default_value = base
    shader.inputs['Emission Strength'].default_value = light
    palette.append(material)
    return len(palette)-1


carbon = paint('Black enamel', '111F23', .45, .35, .05)
rubber = paint('Heat shrink', '081115', .1, .58, .05)
steel = paint('Cool steel', '3F5558', .69, .30, .11)
bright = paint('Polished ribs', '879690', .69, .32, .09)
cream = paint('Mineral paint', 'B8C4AD', .32, .50, .18)
yellow = paint('Caution yellow', 'FFB50F', .35, .38, .43)
copper = paint('Oxide', '95512D', .55, .35, .13)
gold = paint('Service lights', 'FFA514', .10, .28, 2.8)
dusk = paint('Reflected plasma', '048963', .40, .33, .59)
jade = paint('Deep jade', '02D882', .10, .28, 1.2)
mint = paint('Confinement', '27FF94', .06, .24, 4.2)
foam = paint('Discharge', 'ADFFBB', .04, .34, 8.0)

verts, faces, ids = [], [], []


def add(mat, points, polygons):
    start = len(verts)
    verts.extend((x, -z, y) for x,y,z in points)
    for p in polygons:
        faces.append(tuple(i + start for i in p))
        ids.append(mat)


def loft(mat, rings, closed=False):
    count = len(rings)
    n = len(rings[0])
    polygons = []
    if not closed:
        polygons = [tuple(reversed(range(n))), tuple(range((count-1)*n, count*n))]
    for j in range(count if closed else count-1):
        for i in range(n):
            u = j*n
            v = ((j+1) % count)*n
            k = (i+1) % n
            polygons.append((u+i, u+k, v+k, v+i))
    add(mat, [v for ring in rings for v in ring], polygons)


def flush(name):
    mesh = bpy.data.meshes.new(name+' geometry')
    mesh.from_pydata(verts, [], faces)
    used = sorted(set(ids))
    for i in used:
        mesh.materials.append(palette[i])
    mesh.polygons.foreach_set('material_index', [used.index(i) for i in ids])
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.to_mesh(mesh)
    bm.free()
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    scene.collection.objects.link(obj)
    verts.clear()
    faces.clear()
    ids.clear()


def polar(r, a, z):
    return (r*cos(a), r*sin(a), z)


def plate(mat, polygon, z, thickness):
    loft(mat, [[(u,v,depth) for u,v in polygon] for depth in (z-thickness/2,z+thickness/2)])


def slab(mat, pos, dims, angle=0, clip=0):
    x,y,z = pos
    w,h,t = dims
    u, v = .5*w, .5*h
    c = min(clip,u*.95,v*.95)
    path = [(-u,-v),(u,-v),(u,v),(-u,v)]
    if c:
        path = [(-u+c,-v),(u-c,-v),(u,-v+c),(u,v-c),(u-c,v),(-u+c,v),(-u,v-c),(-u,-v+c)]
    plate(mat, [(x+a*cos(angle)-b*sin(angle),y+a*sin(angle)+b*cos(angle))
                for a,b in path], z,t)


def radial(mat, radius, a, z, w,h,d, clip=0, tilt=0):
    slab(mat,polar(radius,a,z),(w,h,d),a+tilt,clip)


def arc(mat, inner, outer, z, thickness, a=0, span=tau, steps=96, bevel=0):
    # Sweep a beveled profile along a portion of a ring.
    under = z-thickness*.5
    top = z+thickness*.5
    b = min(bevel,(outer-inner)*.475,thickness*.475)
    profile = [(inner,under),(outer,under),(outer,top),(inner,top)]
    if b:
        profile = [(inner,under),(outer,under),(outer,top-b),
                   (outer-b,top),(inner+b,top),(inner,top-b)]
    closed = abs(span-tau)<1e-5
    loft(mat, [[polar(r,a+span*i/steps,d) for r,d in profile]
               for i in range(steps if closed else steps+1)], closed)


def tube(mat, path, radius, sides=7, closed=False):
    points = [Vector(v) for v in path]
    rings = []
    guide = Vector((0,0,1))
    for i, p in enumerate(points):
        a = points[(i-1)%len(points)] if closed or i else p
        b = points[(i+1)%len(points)] if closed or i+1<len(points) else p
        tangent = (b-a).normalized()
        if abs(guide.dot(tangent))>.99:
            guide = Vector((1,0,0))
        cross = tangent.cross(guide).normalized()
        guide = cross.cross(tangent).normalized()
        r = radius(i/(len(points)-1)) if callable(radius) else radius
        rings.append([p+r*(cos(tau*j/sides)*cross+sin(tau*j/sides)*guide)
                      for j in range(sides)])
    loft(mat, rings, closed)


def boss(mat, pos, r, depth, n=6):
    x,y,z = pos
    plate(mat,[(x+r*cos(i*tau/n), y+r*sin(i*tau/n)) for i in range(n)],z,depth)


def smooth_path(knots, resolution=5):
    pts = [Vector(k) for k in knots]
    seq = [pts[0], *pts, pts[-1]]
    path = []
    for a,b,c,d in zip(seq,seq[1:],seq[2:],seq[3:]):
        for j in range(resolution):
            t = j/resolution
            path.append(.5*(2*b + (c-a)*t + (2*a-5*b+4*c-d)*t*t
                           + (-a+3*b-3*c+d)*t*t*t))
    return path+[pts[-1]]


# The pressure shell extends behind the aperture to keep the vanishing point dark.
arc(carbon,2.7,7.91,-1.42,2.1,steps=72,bevel=.17)
arc(rubber,2.64,4.31,-.71,1.14,bevel=.08)
arc(steel,7.25,8.03,-.54,1.64,steps=48,bevel=.14)
arc(carbon,6.13,7.18,-.35,1.29,steps=72,bevel=.11)
arc(rubber,5.87,6.32,.08,.59,bevel=.08)
arc(steel,5.79,6.11,.27,.55,bevel=.08)
arc(jade,5.77,5.83,.56,.08)
arc(steel,6.19,6.25,.51,.19)
arc(bright,7.75,7.83,.19,.38)
for i in range(24):
    a = i*tau/24
    arc(steel if i%3 else bright,6.21,7.34,.44,.42,a+.012,tau/24-.024,6,.10)
    arc(carbon,6.34,7.18,.67,.13,a+.021,tau/24-.042,5,.045)
    arc(yellow if i%3==1 else steel,6.4,7.1,.755,.105,a+.03,tau/24-.06,4,.04)
    mid = a+tau/48
    if i%3==1:
        for j in range(5):
            radial(carbon,6.75,mid+(j-2)*.036,.822,.655,.115,.05,0,.39)
    else:
        for j in range(4):
            radial(carbon,6.75,mid+(j-1.5)*.033,.83,.31,.137,.11,.035)
            if j==0:
                radial(mint if i%2 else gold,6.75,mid-.0495,.89,.2,.059,.05)
    radial(carbon,6.79,a,.69,1.23,.21,.36,.055)
    for r in (6.36,7.16):
        boss(bright,polar(r,a,.91),.08,.12)
    radial(steel,7.85,a,.29,.62,.65,.68,.14)
    radial(carbon,7.87,a,.67,.48,.43,.14,.07)
    radial(jade,7.84,a,.76,.14,.33,.06)
# Coiled copper and green coolant travel behind the clamping feet.
for r,z,mat,rad in [(7.33,.46,copper,.115),(7.49,.63,steel,.105),(7.64,.50,jade,.056),
                   (8.10,-.32,carbon,.16),(8.33,-.64,steel,.11)]:
    tube(mat,[polar(r,tau*i/112,z) for i in range(112)],rad,8,True)
for s in (-1,1):
    tube(bright if s>0 else carbon,
         [polar(7.48+s*.17*sin(i*tau/16),tau*i/336,.65+s*.16*cos(i*tau/16)) for i in range(336)],
         .054,5,True)

# Gantries, hanging coolant feeds and a stencil on the side towers.
for s in (-1,1):
    def tower(mat, points, z, d):
        plate(mat,[(s*x,y) for x,y in points],z,d)
    tower(carbon,[(6.11,-8.81),(9.77,-8.81),(9.77,6.76),(8.07,8.3),
                  (6.21,8.3),(6.21,5.41),(7.9,2.88),(7.9,-3.33),(6.11,-6.1)],-1.54,1.89)
    for x in [8.22,8.77,9.35]:
        tube(steel if x!=8.77 else copper, [(s*x,-8.68,-.41),(s*x,7.04,-.41)],.21,10)
        for y in (-7.6,-5.2,-1.8,1.8,5.2,6.69):
            slab(carbon,(s*x,y,-.41),(.54,.24,.57),clip=.06)
    for y in [-6.84,6.84]:
        slab(steel,(s*7.96,y,.014),(3.1,2.52,1.16),clip=.43)
        slab(carbon,(s*8.01,y,.55),(2.65,2.08,.27),clip=.32)
        for j in range(7):
            slab(bright if j in [0,6] else steel,(s*8.02,y+(j-3)*.25,.74),
                 (2.21,.12,.25),clip=.04)
        slab(yellow,(s*8.02,y+.92,.82),(2.12,.19,.12))
        slab(gold,(s*8.02,y-.92,.82),(1.57,.087,.12))
    # A pair of articulated shoulders straddle the aperture.
    for sy in (-1,1):
        tower(steel,[(7.8,sy*2.1),(9.7,sy*2.1),(9.7,sy*3.5),(7.6,sy*5.76),
                     (6.12,sy*5.76),(5.26,sy*4.98),(5.92,sy*3.99)],.43,1.07)
        tower(carbon,[(7.79,sy*2.5),(9.47,sy*2.5),(9.47,sy*3.42),(7.45,sy*5.52),
                      (6.28,sy*5.52),(5.61,sy*4.92)],.98,.31)
        tower(yellow,[(8.33,sy*2.67),(9.11,sy*2.67),(9.11,sy*3.03),(7.11,sy*5.07),
                      (6.2,sy*5.07),(6.2,sy*4.78)],1.15,.15)
        for k in range(6):
            x=6.78+k*.377
            y=11.6-x
            tower(carbon,[(x-.155,sy*(y-.31)),(x-.011,sy*(y-.444)),
                          (x+.155,sy*(y+.31)),(x+.011,sy*(y+.444))],1.243,.064)
        slab(bright,(s*7.45,sy*4.95,1.17),(.76,.049,.12),-.785*s*sy)
        for k in range(3):
            slab(steel,(s*(7.15+k*.22),sy*(3.46-k*.22),1.21),(.078,.235,.112),.785*s*sy)
        for k in range(3):
            path = smooth_path([(s*9.22,sy*6.11,.46),(s*9.86,sy*5.39,.83+k*.22),
                                (s*9.43,sy*4.18,1.48+k*.19),(s*8.5,sy*3.41,1.5+k*.19),
                                (s*7.03,sy*3.04,1.47+k*.18),(s*6.46,sy*2.66,1.18+k*.15),
                                (s*6.18,sy*2.12,.61)])
            tube([carbon,jade,steel][k],path,[.15,.069,.092][k],8)
        for x,y in [(7.65,2.98),(6.56,5.26),(9.32,2.77)]:
            boss(bright,(s*x,sy*y,1.21),.12,.21)
            boss(rubber,(s*x,sy*y,1.34),.059,.06)
    slab(carbon,(s*8.75,0,.43),(2.21,4.17,1.35),clip=.32)
    slab(steel,(s*8.76,0,1.03),(2.07,3.75,.54),clip=.23)
    slab(rubber,(s*8.76,0,1.32),(1.77,3.33,.14),clip=.13)
    for k in range(11):
        slab(steel,(s*8.64,(k-5)*.274,1.43),(1.25,.14,.17),clip=.04)
        slab(gold if k<3 else mint,(s*9.42,(k-5)*.274,1.44),(.13,.167,.18))
    for k in (-1,1):
        slab(yellow,(s*8.75,k*1.81,1.42),(1.59,.13,.2))
    # The stencilled bay number gives the camera a scale cue.
    x=s*8.64
    slab(carbon,(x,0,1.57),(1.40,1.67,.21),clip=.128)
    slab(steel,(x,0,1.69),(1.25,1.50,.12),clip=.093)
    slab(carbon,(x,0,1.76),(1.16,1.19,.064),clip=.045)
    for dx,dy,w,h in [(-.3,.35,.388,.11),(-.3,-.35,.388,.11),(-.444,0,.1,.56),
                      (-.151,0,.1,.56),(.3,.35,.38,.11),(.3,0,.38,.11),(.3,-.35,.38,.11),
                      (.44,.17,.10,.26),(.16,-.17,.10,.26)]:
        slab(cream,(x+dx,dy,1.81),(w,h,.043),clip=.018)
    for dy in (-.676,.676):
        slab(yellow,(x,dy,1.773),(.84,.056,.058))
        for dx in (-.494,.494):
            boss(bright,(x+dx,dy,1.785),.042,.076)
    for sy in (-1,1):
        for dx in (-.85,.85):
            slab(carbon,(s*8.01+dx,sy*6.84,1.01),(.23,1.78,.256),clip=.055)
            slab(steel,(s*8.01+dx,sy*6.84,1.15),(.14,1.42,.114),clip=.035)
            for y in (-.54,.54):
                boss(bright,(s*8.01+dx,sy*6.84+y,1.21),.053,.074)
        for k in range(4):
            slab(mint if k==0 else steel,(s*(7.62+.24*k),sy*7.56,.941),(.15,.066,.189))
    # Flexible return lines gathered under the maintenance hatch.
    for k in range(4):
        tube(carbon if k%2 else copper,
             smooth_path([(s*(6.7+k*.19),-7.3,.07),(s*(5.89+k*.17),-7.91,.08),
                          (s*(4.8+k*.13),-8.37,-.44),(s*(3.78+k*.1),-7.65,-.83),
                          (s*(2.48+k*.25),-7.34,-.96)]),.086,7)

# Recessed aperture reflector and steps.
boss(rubber,(0,0,-2.66),3.12,.44,72)
for i in range(6):
    arc(steel if i%2 else dusk,2.16+i*.095,2.40+i*.095,-2.31+i*.38,.51,steps=68,bevel=.044)
    arc(jade,2.13+i*.095,2.21+i*.095,-2.15+i*.38,.083,steps=68)
flush("CacheFrame")

# The outer rotor has three paired heat sinks and a twelve-segment commutator.
arc(carbon,4.43,5.74,.24,1.68,bevel=.12)
arc(mint,5.48,5.61,1.065,.08)
arc(bright,5.24,5.36,1.04,.15)
arc(steel,4.47,4.62,1.09,.21)
arc(dusk,4.37,4.48,.87,.43)
for i in range(12):
    a = i*tau/12
    for j in range(9):
        u = a + (j+.5)*tau/108
        radial(bright if j in [0,8] else steel,4.94,u,1.13,.68,.139,.19,.022,.16)
        if j==4:
            radial(mint,4.94,u,1.247,.43,.094,.06)
    if i%2:
        arc(steel,4.57,5.61,1.15,.55,a+.045,.43,9,.105)
        arc(carbon,4.66,5.51,1.47,.29,a+.06,.4,8,.065)
        arc(yellow if i%4==1 else cream,4.73,5.43,1.62,.15,a+.083,.36,8,.06)
        center=a+tau/24
        for j in (-1,1):
            for k in (-1,1):
                boss(carbon,polar(5.06+k*.212,center+j*.127,1.72),.073,.115)
        for j in range(3):
            radial(carbon,5.07,center+(j-1)*.058,1.72,.51,.17,.081,0,.31)
    else:
        for j in (-1,1):
            radial(carbon,5.04,a+.26+j*.18,1.41,1.21,.24,.71,.05)
            radial(steel,5.04,a+.26+j*.18,1.74,1.08,.17,.18,.06)
        for k in range(3):
            tube([steel,copper,jade][k],
                 [polar(4.82+k*.23,a+.08+i*.0225,1.49+.275*sin(pi*i/16)) for i in range(17)],.083,7)
    arc(mint if i%3 else gold,4.53,4.611,1.23,.08,a+.077,.38,8)
flush("CacheRotor")

# Counter-rotating compressor. Offset tips make an iris in front view.
arc(carbon,2.84,4.34,.37,1.48,bevel=.18)
arc(steel,3.95,4.26,1.07,.29,bevel=.062)
arc(jade,4.14,4.21,1.24,.071)
arc(mint,2.73,2.86,.69,.52)
arc(steel,2.88,3.1,.97,.3,bevel=.042)
for i in range(28):
    a = i*tau/28
    path = [(2.87,.126),(3.51,.009),(4.01,-.059),(4.03,.082),(3.56,.184),(3.15,.252),(2.88,.253)]
    blade = [polar(r,a+o,0)[:2] for r,o in path]
    plate(steel if i%2 else bright,blade,1.12,.28)
    plate(dusk if i%4 else mint,
          [polar(r,a+o,0)[:2] for r,o in [(2.9,.189),(3.56,.046),(3.91,.008),
                                        (3.89,.037),(3.45,.096),(2.9,.23)]],1.28,.05)
    radial(carbon,4.125,a,1.29,.39,.236,.21,.041)
    boss(bright,polar(4.125,a,1.42),.071,.096)
    radial(mint if i%7==0 else steel,2.91,a,.92,.32,.13,.52,.03)
for i in range(7):
    a=i*tau/7
    arc(carbon,2.74,3.045,1.35,.42,a+.032,.833,12,.052)
    arc(jade,2.758,2.84,1.57,.054,a+.085,.717,12)
    for j in range(4):
        radial(cream,2.93,a+.17+j*.13,1.58,.124,.043,.039)
flush('CacheTurbine')

# The vortex consists of spiraling ribbons and narrow, independently tapered arcs.
# Vary the pitch with depth to keep the shape readable from the side.
def vortex(t, a, offset=0, height=0):
    ang = a + t*4.14 + .113*sin(t*14+a*2)
    r = .42+2.27*t**1.33 + .052*sin(t*22+a*3) + offset
    z = .98 - t*1.61 + .32*sin(a*2+t*7) + height
    return polar(r,ang,z)


for i in range(9):
    a=i*tau/9
    rings=[]
    for j in range(41):
        t = j/40
        width = .008+.206*sin(t*pi)**.69
        rings.append([vortex(t,a,p*width,d) for p,d in [(-1,0),(1,0),(.84,.061),(-.71,.048)]])
    loft(dusk if i%2 else jade,rings)
    tube(mint if i%3 else foam,[vortex(j/43,a,.055,.115) for j in range(44)],
         lambda t:.012+.064*sin(t*pi)**.82,5)
    tube(jade if i%3 else mint,[vortex(j/35,a,-.19,.33) for j in range(36)],
         lambda t:.009+.019*t,4)
for i in range(52):
    a = rng.random()*tau
    start = rng.uniform(.23,.86)
    length = rng.uniform(.024,.146)
    rise = rng.uniform(.56,1.26)
    tube(mint if i%4 else foam,[vortex(start+j*length/6,a,0,rise) for j in range(7)],
         lambda t: .004+.021*t,4)
for i in range(6):
    a = tau*i/6
    tube(mint,[polar(.79+.025*sin(j*.6),a+j*.054,1.34+.065*sin(j*.25)) for j in range(17)],.032,5)
boss(jade,(0,0,.76),.73,.81,32)
arc(mint,.49,.675,1.21,.15,steps=64,bevel=.065)
loft(foam,[[polar(r,i*tau/16+z,z) for i in range(16)]
           for r,z in [(.22,.59),(.57,1.15),(.42,1.44),(.14,1.61)]])
flush('CacheVortex')

bpy.ops.wm.save_as_mainfile(filepath=str(ART/'reactor.blend'),compress=True)
bpy.ops.export_scene.gltf(filepath=str(ASSETS/'reactor.glb'),export_format='GLB',
                         export_yup=True,export_animations=False,export_lights=False,export_cameras=False)

# Studio rig for the optional preview. It never enters the file or the export.
if path := os.getenv("REACTOR_PREVIEW"):
    camera = bpy.data.cameras.new('Study')
    camera.lens = 39
    obj = bpy.data.objects.new('Study',camera)
    obj.location = (8,-35,-8)
    obj.rotation_euler = (-obj.location).to_track_quat('-Z','Y').to_euler()
    scene.collection.objects.link(obj)
    scene.camera = obj
    scene.world = bpy.data.worlds.new("Lab")
    scene.world.color = (.006,.012,.022)
    for name, loc, color, power, size in [
        ('Key',(-8,-11,12),(.75,1,.94),4200,12),
        ('Rim',(13,-2,8),(1,.38,.13),5200,8),
        ('Bounce',(-2,-5,-6),(.02,1,.44),660,7),
    ]:
        light = bpy.data.lights.new(name,'AREA')
        light.energy = power
        light.color = color
        light.shape='DISK'
        light.size=size
        ob = bpy.data.objects.new(name,light)
        scene.collection.objects.link(ob)
        ob.location=loc
        ob.rotation_euler=(-Vector(loc)).to_track_quat('-Z','Y').to_euler()
    scene.render.engine='CYCLES'
    scene.cycles.samples=7
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1300
    scene.render.resolution_y=860
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG'
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)
