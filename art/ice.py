"""Build both Black ICE enemies. Run with blender -b --factory-startup -P ice.py."""

import math
import sys
from math import sin, cos, tau
from pathlib import Path
from random import Random

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
ASSETS = ART.parent / "assets"
ASSETS.mkdir(exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.filepaths.save_version = 0
scene = bpy.context.scene
materials = []


def finish(name, color, metal, roughness, glow=None):
    mat = bpy.data.materials.new(name)
    mat.diffuse_color = (*color, 1.0)
    if mat.node_tree is None:
        mat.use_nodes = True
    mat.use_backface_culling = True
    shader = mat.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = (*color, 1)
    shader.inputs["Metallic"].default_value = metal
    shader.inputs["Roughness"].default_value = roughness
    if glow:
        rgb, power = glow
        shader.inputs["Emission Color"].default_value = (*rgb, 1)
        shader.inputs["Emission Strength"].default_value = power
    materials.append(mat)
    return len(materials) - 1


BLACK = finish("ICE / Obsidian", (.024, .026, .052), .58, .31)
STEEL = finish("ICE / Blued steel", (.102, .114, .167), .76, .24)
BONE = finish("ICE / Porcelain", (.81, .74, .65), .27, .36)
FIBRE = finish("ICE / Artery", (.33, .009, .029), .54, .33, ((1, .008, .021), .27))
FIRE = finish("ICE / Breach", (.85, .012, .026), .05, .25, ((1, .007, .033), 7.0))
X = Vector((1, 0, 0))
Y = Vector((0, 1, 0))
Z = Vector((0, 0, 1))


class Part:
    """Collect surfaces in a single mesh with a local pivot for Bevy."""

    def __init__(self, name, pivot=(0, 0, 0)):
        self.name = name
        self.pivot = Vector(pivot)
        self.vertices = []
        self.faces = []
        self.slots = []
        self.mirror = 1

    def verts(self, points):
        start = len(self.vertices)
        for x, y, z in points:
            self.vertices.append(Vector((x * self.mirror, y, z)) - self.pivot)
        return list(range(start, len(self.vertices)))

    def face(self, ids, material):
        self.faces.append(ids if self.mirror > 0 else ids[::-1])
        self.slots.append(material)

    def connect(self, first, second, material):
        for i in range(len(first)):
            self.face((first[i - 1], first[i], second[i], second[i - 1]), material)

    def sweep(self, material, path, sides=7, axis=X, roll=0.0):
        """Form sections perpendicular to a path, with independent radii."""
        points = [Vector(point[:3]) for point in path]
        previous = None
        for i, (node, point) in enumerate(zip(path, points)):
            normal = (points[min(len(path)-1, i+1)] - points[max(0, i-1)]).normalized()
            if abs(axis.dot(normal)) > .997:
                axis = Z if abs(normal.z) < .8 else Y
            b = normal.cross(axis).normalized()
            axis = b.cross(normal)
            a = axis * node[3]
            b *= node[4] if len(node) > 4 else node[3]
            section = []
            for j in range(sides):
                t = roll + math.tau * j / sides
                section.append(point + a * math.cos(t) + b * math.sin(t))
            ring = self.verts(section)
            if previous:
                self.connect(previous, ring, material)
            else:
                self.face(ring[::-1], material)
            previous = ring
        self.face(previous, material)

    def scale(self, material, outline, rise=.03, depth=.055, ridge=None):
        """Build a closed plate with a chamfer around its raised front."""
        ps = [Vector(v) for v in outline]
        middle = sum(ps, Vector()) / len(ps)
        area = sum(ps[i - 1].x * p.z - ps[i - 1].z * p.x for i, p in enumerate(ps))
        if area < 0:
            ps.reverse()
        behind = self.verts([middle.lerp(v, .92) + Y * depth for v in ps])
        edge = self.verts(ps)
        bevel = self.verts([middle.lerp(v, .91) - Y * min(rise * .42, .009) for v in ps])
        self.face(behind[::-1], material)
        self.connect(behind, edge, material)
        self.connect(edge, bevel, material)
        peak = self.verts([Vector(ridge) if ridge else middle - Y * rise])[0]
        for i in range(len(bevel)):
            self.face((bevel[i-1], bevel[i], peak), material)

    def build(self, group):
        mesh = bpy.data.meshes.new(self.name)
        mesh.from_pydata(self.vertices, [], self.faces)
        for slot in materials:
            mesh.materials.append(slot)
        mesh.polygons.foreach_set("material_index", self.slots)
        if mesh.validate(verbose=True):
            raise ValueError("Invalid faces in " + self.name)
        mesh.update()
        obj = bpy.data.objects.new(self.name, mesh)
        obj.location = self.pivot
        group.objects.link(obj)


def side(s):
    return "L" if s > 0 else "R"


# The two enemies use rigid, local joint pivots. Each pivot is a direct scene child.
# Other Blender scripts use Part without this armor or the enemy-specific color pass.
wear = Random(4003)


def path_samples(nodes, steps):
    data = [Vector(line[:3]) for line in nodes]
    path = []
    for i, (b,c) in enumerate(zip(data,data[1:])):
        a, d = data[max(i-1,0)], data[min(i+2,len(data)-1)]
        for j in range(steps):
            t = j/steps
            v = .5*(2*b+(-a+c)*t+(2*a-5*b+4*c-d)*t*t+(-a+3*b-3*c+d)*t**3)
            attrs = [u+(w-u)*t for u,w in zip(nodes[i][3:],nodes[i+1][3:])]
            path.append((*v,*attrs))
    return [*path,nodes[-1]]


class Armor(Part):
    def __init__(self, name, pivot=(0,0,0), mirror=1):
        super().__init__(name,pivot)
        self.mirror = mirror
        self.milled = []
        self.caps = set()
        self.tint = {}

    def sweep(self, material, path, sides=7, axis=X, roll=0.):
        # Cables flex between bends. Hard collars only need two cross sections.
        soft = len(path)>2 and max(row[3] for row in path)>.009
        if soft:
            path = path_samples(path,2)
        self.caps.add(len(self.faces))
        super().sweep(material,path,sides+(2 if soft else 0),axis,roll)
        self.caps.add(len(self.faces)-1)

    def thread(self, mat, path, w=.0045, n=5, steps=1):
        seq = path_samples(path,steps) if steps>1 else path
        self.sweep(mat,[(*p,w) for p in seq],n)

    def bearing(self, x,y,z,r, side_axis=False):
        center = Vector((x,y,z))
        axis = X if side_axis else -Y
        guide = Y if side_axis else X
        for mat,d,w,b,n in [(BLACK,0,1,.56,12),(STEEL,.12,.826,.21,12),
                            (FIBRE,.16,.61,.11,12),(BLACK,.221,.458,.11,10),
                            (STEEL,.232,.272,.046,6)]:
            self.sweep(mat,[(*(center+axis*((d-b)*r)),w*r),
                            (*(center+axis*(d*r)),w*r)],n,guide)

    def cut(self, a,b,c, count, level):
        # Scar triangles stay on the same armor facet, including its depth slope.
        path = []
        for i in range(count):
            t = (i+.2)/count
            m = .2+.13*sin(i*2.63+level)
            path.append(a.lerp(b,m).lerp(c,t*.88)-Y*.0021)
        self.thread(BLACK,path,.0022,4)
        if level%2==0:
            self.thread(FIBRE,[path[0]-Y*.0018,path[1]-Y*.0017,path[2]-Y*.0016],.0012,4)

    def scale(self, material, outline, rise=.03, depth=.055, ridge=None):
        # A closed shoulder, bevel, reveal and chamfer catch separate highlights.
        if material in (FIRE,FIBRE):
            return super().scale(material,outline,rise,depth,ridge)
        first = len(self.vertices)
        ps = [Vector(v) for v in outline]
        center = sum(ps,Vector())/len(ps)
        if sum(ps[i-1].x*p.z-ps[i-1].z*p.x for i,p in enumerate(ps))<0:
            ps.reverse()
        peak = Vector(ridge) if ridge else center-Y*rise
        bevel = min(.009,rise*.38,depth*.21)
        q = []
        for i,p in enumerate(ps):
            for k in (i-1,(i+1)%len(ps)):
                fraction = min(.16,bevel*1.3/max(.0001,(ps[k]-p).length))
                q.append(p.lerp(ps[k],fraction))
        rings = []
        for size,delta in [(.92,depth),(.998,bevel),(1.,0),(.941,-bevel),(.907,-bevel*1.06)]:
            ring = self.verts([center.lerp(p,size)+Y*delta for p in q])
            rings.append(ring)
            if len(rings)==1:
                self.caps.add(len(self.faces))
                self.face(ring[::-1],material)
            else:
                trim = STEEL if len(rings)==4 and material==BLACK else material
                self.connect(rings[-2],ring,trim)
            if len(rings)==5:
                for j in ring:
                    self.tint[j]=.57 if material==BONE else .44
        plate = [center.lerp(v,.907)-Y*(bevel*1.06) for v in q]
        cap = self.verts([peak])[0]
        for i in range(len(ring)):
            self.face((ring[i-1],ring[i],cap),material)
        self.milled.extend(range(first,len(self.vertices)))
        if material==BONE or rise>.042:
            # Tiny salt deposits and gouges break the symmetry on exposed edges.
            for i in range(0,len(plate),2):
                a,b = plate[i-1],plate[i]
                length = (a-b).length
                if length<.034:
                    continue
                for _ in range(2 if material==BONE else 1):
                    t = wear.uniform(.02,.84)
                    w = min(.14,wear.uniform(.003,.014)/length)
                    chip = [a.lerp(b,t),a.lerp(b,t+w),a.lerp(b,t+w*.37).lerp(peak,wear.uniform(.025,.21))]
                    self.face(self.verts([v-Y*.0014 for v in chip]),
                              STEEL if material==BONE else BLACK)
                if length>.095 and wear.random()<(.32 if material==BONE else .12):
                    self.cut(a,b,peak,5,i+int(self.mirror>0))
            for i in range(1,len(plate),2):
                if wear.random()<.41:
                    self.tint[ring[i]]=wear.uniform(.12,.34)

    def build(self,group):
        super().build(group)
        obj = group.objects[self.name]
        mesh = obj.data
        mesh.polygons.foreach_set("use_smooth",[i not in self.caps for i in range(len(self.faces))])
        if self.milled:
            # Weight broad armor faces while retaining the rounded bevel highlights.
            vg=obj.vertex_groups.new(name="Panels")
            vg.add(self.milled,1.0,'REPLACE')
            normal=obj.modifiers.new("Milled normals",'WEIGHTED_NORMAL')
            normal.mode='FACE_AREA_WITH_ANGLE'
            normal.vertex_group=vg.name
            normal.weight=34
            normal.keep_sharp=True
            bpy.context.view_layer.objects.active=obj
            bpy.ops.object.modifier_apply(modifier=normal.name)
            obj.vertex_groups.clear()
        # Color is a multiplicative wear mask. No external image maps are needed.
        mesh=obj.data
        col=mesh.color_attributes.new(name='Patina',type='BYTE_COLOR',domain='POINT')
        for v in mesh.vertices:
            shade=self.tint.get(v.index, wear.uniform(.78,1.))
            col.data[v.index].color=(shade,shade,shade,1)


def joint(name,s,x,y,z):
    return Armor(name+side(s),(s*x,y,z),s)


def blade(p,mat,nodes,width=.12):
    # Longitudinal double bevel with a polished leading edge and a recessed spine.
    seq=path_samples(nodes,2)
    prev=None
    for i,(x,y,z,r) in enumerate(seq):
        near,far=seq[max(0,i-1)],seq[min(len(seq)-1,i+1)]
        along=Vector((far[0]-near[0],0,far[2]-near[2])).normalized()
        edge=Y.cross(along)
        center=Vector((x,y,z))
        coords=[(-1,0),(-.78,-.41),(-.46,-.49),(-.12,-.87),(.53,-.55),
                (.89,-.29),(1,0),(.54,.61),(-.33,.67),(-.835,.323)]
        ring=p.verts([center+edge*(r*u)+Y*(v*r*width) for u,v in coords])
        if prev:
            for k in range(len(ring)):
                p.face((prev[k-1],prev[k],ring[k],ring[k-1]),
                       STEEL if k in (1,6) else mat)
        else:
            p.face(ring[::-1],mat)
        prev=ring
        p.milled.extend(ring)
    p.face(prev,mat)


def ribbed(p,path,r,count=6,mat=STEEL):
    seq=path_samples(path,4)
    p.thread(BLACK,seq,r,8)
    for i in range(count):
        u=(len(seq)-1)*(i+.5)/count
        a,b=Vector(seq[int(u)]),Vector(seq[int(u)+1])
        center=a.lerp(b,u-int(u))
        normal=(b-a).normalized()*min(.009,r*.25)
        p.sweep(mat,[(*(center-normal),r*1.17),(*(center+normal),r*1.17)],7)


def thorax(group):
    p = Armor("IceBody", (0, .06, 1.05))
    # Vertebral power feeds join the lower back to the clavicles.
    for s in (1,-1):
        p.mirror=s
        ribbed(p,[(.143,.131,1.046),(.22,.204,1.281),(.271,.211,1.523),
                  (.309,.198,1.718),(.208,.104,1.893)],.029,9)
        p.thread(FIBRE,[(.132,.169,1.069),(.152,.233,1.227),(.202,.264,1.386),
                        (.238,.28,1.669),(.157,.214,1.797)],.012,6,4)
        for j in range(3):
            x=.148+j*.023
            p.thread(FIBRE if j!=1 else STEEL,
                     [(x,.006,1.05),(x+.013,-.054,1.23),(x+.081,-.122,1.394),
                      (x+.128,-.087,1.473),(x+.185,-.018,1.598)],.011,6,3)
        ribbed(p,[(.105,-.019,1.78),(.129,-.074,1.877),
                  (.149,-.198,1.857),(.094,-.281,1.709)],.022,6)
        p.scale(BLACK,[(.048,-.16,1.126),(.139,-.161,1.196),(.242,-.071,1.207),
                       (.171,-.141,1.085),(.029,-.177,1.064)],.027,.042)
        p.scale(STEEL,[(.144,-.147,1.033),(.286,-.093,1.158),(.354,-.02,.964),
                       (.297,-.087,.871),(.191,-.148,.956)],.027,.067)
        p.bearing(.237,-.172,1.013,.037)
        for i in range(3):
            h=1.07+i*.063
            p.sweep(STEEL,[(.009,-.139,h,.006),(.062,-.189,h+.015,.019),
                           (.129,-.156,h+.064,.009)],7)
        for i in range(4):
            x=.121+.027*i
            p.thread(FIBRE if i%2 else BLACK,
                     [(x,-.091,1.765),(x+.056,-.061,1.869),(x+.031,.026,1.923),
                      (x+.09,.153,1.85),(x+.133,.2,1.726)],.014,6,3)
        p.thread(STEEL,[(.022,-.243,1.281),(.102,-.276,1.411),(.137,-.303,1.532),
                        (.102,-.298,1.656)],.013,6,3)
        for j in range(3):
            p.scale(BONE if j==2 else STEEL,
                    [(.296+j*.033,-.157,1.594+j*.048),
                     (.404+j*.021,-.124,1.691+j*.029),
                     (.425+j*.023,-.105,1.705+j*.032),
                     (.382+j*.014,-.172,1.607+j*.044)],.018,.049)
    p.mirror=1
    p.sweep(BLACK, [(0, .075, .92, .105), (0, .066, 1.045, .226, .18),
                    (0, .054, 1.22, .152, .13), (0, .028, 1.4, .272, .20),
                    (0, -.006, 1.56, .398, .242), (0, .01, 1.73, .412, .245),
                    (0, .067, 1.84, .24, .164), (0, .10, 1.87, .13)], 10)
    p.sweep(STEEL, [(0, .05, 1.64, .203), (0, -.13, 1.83, .18),
                    (0, -.362, 1.833, .115)], 9)
    for i in range(9):
        z = 1.04 + .099 * i
        y = .174 + .10 * math.sin(i * .265)
        p.sweep(STEEL, [(0, y, z, .088, .055), (0, y+.086, z+.029, .068, .044),
                        (0, y+.115+.002*i, z+.11, .009)], 5)
        p.sweep(FIBRE, [(0, y+.088, z+.042, .019), (0, y+.117, z+.084, .013)], 5)
    p.scale(STEEL, [(0, -.19, 1.74), (.168, -.218, 1.57), (0, -.158, 1.21),
                    (-.168, -.218, 1.57)], .091)
    p.scale(FIBRE, [(0, -.274, 1.681), (.12, -.275, 1.53), (0, -.219, 1.259),
                    (-.12, -.275, 1.53)], .05)
    p.scale(FIRE, [(0, -.328, 1.648), (.085, -.321, 1.525), (0, -.265, 1.306),
                   (-.085, -.321, 1.525)], .033)
    p.scale(BLACK, [(0, -.374, 1.58), (.029, -.367, 1.522), (0, -.336, 1.403),
                    (-.029, -.367, 1.522)], .017, .02)
    for s in (1, -1):
        p.mirror = s
        for i in range(3):
            x = .058 + i*.027
            p.sweep(FIBRE if i == 1 else STEEL,
                    [(x, -.09, 1.02, .016), (x-.02, -.121, 1.154, .019),
                     (x+.04, -.15, 1.26, .011), (x+.098, -.183, 1.388, .017)], 5)
        p.scale(BLACK, [(0, -.094, 1.02), (.105, -.104, 1.14), (.243, -.066, 1.124),
                        (.286, -.03, .96), (.134, -.092, .932)], .044)
        p.scale(STEEL, [(.088, -.115, 1.106), (.19, -.13, 1.14), (.279, -.081, 1.178),
                        (.198, -.123, 1.048)], .027)
        p.sweep(FIBRE, [(.145, .017, 1.034, .04), (.173, .073, 1.295, .029),
                        (.354, .057, 1.513, .045), (.47, -.005, 1.68, .046)], 6)
        for i in range(4):
            x, y, z = .21 + .052*i, -.189-.029*i, 1.249+.102*i
            p.scale(STEEL if i == 1 else BLACK,
                    [(.06, y, z-.016), (x-.048, y+.028, z+.066),
                     (x, -.031, z+.163), (x+.025, .038, z+.064),
                     (x-.053, y+.018, z+.012)], .052, .093)
            p.sweep(BONE if i in (1,3) else STEEL,
                    [(.074,y-.021,z-.017,.008),(x-.071,y-.027,z+.009,.022,.011),
                     (x-.008,-.149,z+.059,.017),(x+.025,-.017,z+.118,.006)],6)
            p.sweep(FIRE if i > 0 else FIBRE,
                    [(.086, y-.019, z-.005, .004), (x-.051, y-.009, z+.037, .011),
                     (x+.007, -.08, z+.107, .006)], 5)
        p.sweep(STEEL, [(.041, -.144, 1.666, .04), (.288, -.159, 1.737, .092),
                        (.493, -.052, 1.712, .082)], 7)
        p.scale(BLACK, [(.086, -.268, 1.648), (.232, -.218, 1.797),
                        (.468, -.122, 1.815), (.39, -.239, 1.637),
                        (.202, -.286, 1.559)], .053)
        p.scale(BONE, [(.194, -.279, 1.659), (.311, -.244, 1.706),
                       (.454, -.176, 1.799), (.373, -.253, 1.663),
                       (.268, -.301, 1.624)], .024)
        for i in range(3):
            x = .135 + .113*i
            p.sweep(BLACK, [(x, .1, 1.636, .092), (x+.035, .174, 1.835, .078),
                            (x+.075+i*.042, .28, 2.147-.052*i, .018),
                            (x+.09+i*.07, .351, 2.285-.05*i, .002)], 5)
            p.sweep(FIBRE, [(x, .108, 1.76, .032), (x+.046, .142, 1.926, .016),
                            (x+.063+i*.04, .238, 2.098-.05*i, .003)], 5)
    p.build(group)


def skull(group):
    p = Armor("IceHead", (0, -.266, 1.823))
    p.sweep(BLACK, [(0,-.336,1.673,.127,.119), (0, -.383, 1.733, .173, .153),
                    (0, -.359, 1.875, .207, .192), (0, -.331, 2.007, .149, .134),
                    (0, -.314, 2.047, .056, .067)], 10)
    for s in (1, -1):
        p.mirror = s
        # The two halves of the mask have different fracture patterns.
        p.sweep(BLACK,[(.016,-.391,1.936,.103),(.103,-.364,2.019,.115),
                       (.134,-.216,2.158,.041),(.072,-.225,2.263 if s==1 else 2.234,.001)],7)
        p.thread(STEEL,[(.059,-.527,2.004),(.067,-.49,2.081),
                        (.124,-.342,2.107),(.158,-.217,2.08)],.012,7,3)
        for i in range(4):
            t=i*.029
            p.sweep(STEEL,[(.109+t*.38,-.399+t,1.934+t,.069-t*.24),
                           (.128+t*.37,-.374+t,1.967+t,.068-t*.23)],8)
        p.bearing(.187,-.476,1.862,.041)
        p.sweep(FIRE,[(.191,-.483,1.873,.012),(.191,-.495,1.873,.009)],8)
        for i in range(3):
            x=.151+i*.014
            p.sweep(BLACK,[(x,-.497+i*.012,1.72+i*.019,.008),
                           (x+.039,-.406+i*.014,1.776+i*.023,.007)],6)
        p.sweep(STEEL, [(.112, -.321, 1.868, .109, .121), (.199, -.25, 2.001, .082),
                        (.312, -.182, 2.119, .051), (.318, -.127, 2.258, .026),
                        (.273, -.081, 2.35, .002)], 6)
        p.sweep(FIRE, [(.155, -.39, 1.976, .009), (.22, -.31, 2.03, .015),
                       (.276, -.247, 2.098, .005)], 5)
        p.sweep(BLACK, [(.146, -.313, 1.81, .068), (.27, -.22, 1.893, .041),
                        (.351, -.085, 1.925, .002)], 5)
        p.scale(BONE, [(.008, -.555, 1.855), (.009, -.5, 2.079),
                       (.068, -.394, 2.112), (.166, -.412, 2.018),
                       (.217, -.454, 1.919), (.154, -.532, 1.916)],
                .06, .084, (.082, -.579, 1.967))
        p.scale(FIRE, [(.011, -.556, 1.802), (.041, -.556, 1.843),
                       (.171, -.517, 1.898), (.118, -.548, 1.82),
                       (.05, -.56, 1.793)], .013, .042)
        p.scale(BONE, [(.01, -.538, 1.754), (.13, -.529, 1.785),
                       (.206, -.48, 1.87), (.17, -.459, 1.762),
                       (.109, -.508, 1.678), (.086, -.552, 1.61),
                       (.077, -.568, 1.708)], .046, .055, (.099, -.574, 1.742))
        p.scale(STEEL,[(.009,-.577,1.865),(.167,-.546,1.934),
                       (.171,-.511,1.91),(.035,-.588,1.839)],.014,.023)
        p.scale(BLACK,[(.094,-.579,1.896),(.108,-.583,1.852),
                       (.092,-.592,1.8),(.076,-.587,1.837)],.011,.028)
        p.thread(FIRE,[(.089,-.599,1.863),(.093,-.602,1.84),(.091,-.602,1.819)],.0033)
        p.scale(STEEL,[(.174,-.383,1.775),(.096,-.504,1.701),(.132,-.493,1.62),
                       (.157,-.443,1.701)],.024,.038)
        for x in (.028,.057):
            p.sweep(STEEL,[(x,-.565,1.711,.012),(x,-.557,1.725,.015),
                           (x-.006,-.524,1.754,.008)],7)
        p.sweep(BONE,[(.075,-.563,1.738,.02),(.073,-.584,1.687,.013),
                      (.058,-.581,1.597 if s>0 else 1.63,.002)],7)
        # Narrow fractured grooves run beneath the crown ridge.
        p.thread(BLACK,[(.025,-.571,1.885),(.039,-.576,1.938),(.052,-.57,1.989),
                        (.044,-.511,2.06)],.0046,5)
        if s==-1:
            p.thread(BLACK,[(.139,-.471,2.054),(.127,-.55,2.008),
                            (.089,-.578,1.99),(.105,-.577,1.967),(.094,-.576,1.931)],.004,5)
            p.thread(FIBRE,[(.09,-.582,1.99),(.068,-.582,1.975),(.041,-.566,1.962)],.0024)
        p.sweep(STEEL,[(.158,-.392,1.793,.032),(.207,-.313,1.862,.038),
                       (.259,-.249,1.849,.012)],7)
        for j in range(2):
            p.thread(FIBRE if j else BLACK,[(.154,-.411,1.749+j*.036),(.19,-.342,1.671),
                     (.14,-.217,1.642),(.166,-.188,1.707)],.014,7,3)
        for i in range(3):
            x = .014 + i*.023
            p.sweep(BONE, [(x, -.533, 1.723, .01), (x+.006, -.553, 1.692, .009),
                           (x+.002, -.56, 1.642-.012*i, .001)], 4)
            p.sweep(FIBRE, [(x, -.523, 1.671, .008), (x-.004, -.501, 1.577, .005)], 4)
        for i in range(2):
            p.sweep(FIRE, [(.158, -.449, 1.72+.036*i, .006),
                           (.2, -.389, 1.772+.034*i, .01)], 5)
    p.mirror=1
    p.scale(BONE, [(0, -.562, 1.937), (.034, -.57, 1.835),
                   (0, -.607, 1.725), (-.034, -.57, 1.835)], .034, .058)
    p.scale(FIRE, [(0, -.529, 2.077), (.009, -.592, 1.965),
                   (0, -.602, 1.908), (-.009, -.592, 1.965)], .01)
    p.build(group)
    p=Armor("IceJaw",(0,-.375,1.754))
    p.sweep(BLACK,[(0,-.409,1.503,.044,.064),(0,-.43,1.551,.091,.108),
                   (0,-.434,1.6,.107,.088)],10)
    for s in (1,-1):
        p.mirror=s
        p.scale(BONE,[(.134,-.426,1.752),(.183,-.389,1.783),(.153,-.436,1.618),
                      (.039,-.562,1.477),(.056,-.562,1.568),(.1,-.521,1.633)],.028,.062)
        p.bearing(.152,-.411,1.724,.036)
        p.thread(STEEL,[(.129,-.419,1.748),(.144,-.457,1.643),
                       (.083,-.552,1.535),(.021,-.568,1.524)],.012,7,2)
        p.thread(FIRE,[(.12,-.536,1.61),(.082,-.565,1.562),(.049,-.577,1.53)],.0045)
        for j in range(4):
            x=.011+.018*j
            y=-.546+.005*j
            p.sweep(BONE,[(x,y,1.566,.009),(x-.003,y-.022,1.61,.006),
                          (x-.003,y-.018,1.637+.011*j,.001)],5)
    p.build(group)


def arms(group, s):
    p = Armor("IceArm" + side(s), (s*.461, -.018, 1.696))
    p.mirror = s
    p.sweep(BLACK, [(.39, .008, 1.691, .14), (.48, -.035, 1.7, .184),
                    (.58, .018, 1.542, .132), (.663, .117, 1.28, .076),
                    (.679, .087, 1.195, .092)], 8)
    for i in range(3):
        x = .029*i
        p.sweep(FIBRE if i != 2 else STEEL,
                [(.414+x, -.1, 1.721, .022), (.447+x, -.108, 1.564, .034),
                 (.553+x, -.044, 1.378, .025), (.645+x, .066, 1.223, .017)], 6)
    p.scale(BLACK, [(.352, -.163, 1.688), (.393, -.099, 1.835),
                    (.523, -.056, 1.936), (.672, .005, 1.803),
                    (.729, -.009, 1.526), (.571, -.149, 1.569)],
            .138, .189, (.519, -.258, 1.736))
    p.scale(STEEL, [(.424, -.188, 1.738), (.526, -.202, 1.821),
                    (.661, -.093, 1.759), (.716, -.047, 1.583),
                    (.534, -.226, 1.713)], .038)
    p.scale(FIRE, [(.421, -.197, 1.675), (.532, -.246, 1.701),
                   (.663, -.124, 1.603), (.515, -.232, 1.668)], .018)
    p.bearing(.553,-.254,1.751,.054)
    for i in range(3):
        p.sweep(STEEL,[(.418+i*.055,-.16,1.56,.013),
                       (.463+i*.055,-.147,1.505,.024),(.561+i*.048,-.062,1.353,.006)],5)
        p.thread(BLACK,[(.422+i*.038,-.116,1.624),(.465+i*.04,-.121,1.503),
                        (.535+i*.044,-.076,1.388),(.624+i*.043,.029,1.249)],.009,6,3)
    p.scale(BONE,[(.461,-.225,1.74),(.504,-.181,1.871),(.631,-.091,1.82),
                  (.611,-.172,1.771),(.536,-.257,1.786)],.019,.034)
    p.sweep(STEEL,[(.641,.082,1.275,.093),(.676,.116,1.187,.093)],9)
    p.build(group)
    p=joint("IceFin",s,.479,.005,1.779)
    for i in range(3):
        x, z = .46+.082*i, 1.82-.068*i
        p.sweep(BLACK, [(x, .005, z-.091, .087), (x+.088, .06, z+.056, .088, .061),
                        (x+.162+.032*i, .131, z+.226-.039*i, .031),
                        (x+.173+.054*i, .207, z+.35-.071*i, .001)], 5)
        p.sweep(STEEL, [(x+.052, -.006, z+.036, .024),
                        (x+.153+.03*i, .093, z+.219-.044*i, .007)], 4)
        p.sweep(FIRE if i==1 else FIBRE,
                [(x+.07,-.006,z+.039,.006),(x+.13+.021*i,.035,z+.121,.011),
                (x+.155+.055*i,.124,z+.269-.058*i,.002)],5)
        p.sweep(STEEL,[(x+.067,.025,z+.046,.048),(x+.076,.051,z+.07,.052)],7)
    p.build(group)
    p=joint("IceForearm",s,.668,.113,1.236)
    p.bearing(.732,.09,1.228,.082,True)
    p.sweep(STEEL, [(.65, .042, 1.204, .096), (.69, .138, 1.24, .09),
                    (.766, .353, 1.432, .003)], 6)
    p.sweep(BLACK, [(.668, .113, 1.236, .082), (.693, -.011, 1.097, .129, .153),
                    (.714, -.19, .92, .105), (.741, -.365, .73, .066)], 8)
    p.scale(STEEL, [(.614, -.023, 1.19), (.721, -.039, 1.291), (.818, -.043, 1.147),
                    (.788, -.294, .884), (.748, -.388, .754),
                    (.682, -.312, .902)], .074, .073)
    p.sweep(FIRE, [(.624, -.098, 1.134, .006), (.643, -.19, 1.045, .015),
                   (.688, -.303, .878, .009), (.713, -.398, .73, .003)], 5)
    p.sweep(BONE, [(.718, -.093, 1.192, .044, .026), (.765, -.195, 1.062, .043),
                   (.764, -.312, .908, .018), (.76, -.415, .69, .001)], 5)
    p.scale(BLACK,[(.643,-.17,1.152),(.724,-.135,1.212),(.807,-.17,1.084),
                   (.759,-.323,.897),(.705,-.368,.833)],.051,.086)
    p.scale(BONE,[(.73,-.212,1.154),(.801,-.188,1.13),(.779,-.255,1.01),
                  (.744,-.399,.796),(.706,-.323,.943)],.032,.055)
    for i in range(3):
        x=.684+.042*i
        ribbed(p,[(x,-.011,1.248),(x+.019,-.098,1.104),
                  (x+.009,-.203,.959),(x,-.365,.743)],.013,5)
    for i in range(2):
        p.sweep(STEEL,[(.776,-.061-i*.113,1.012-i*.097,.034),
                       (.844,.026-i*.106,1.137-i*.141,.031),
                       (.864,.135-i*.119,1.207-i*.122,.002)],5)
    p.build(group)
    p=joint("IceClaw",s,.732,-.366,.737)
    p.sweep(BLACK, [(.732, -.317, .787, .066), (.739, -.404, .68, .091),
                    (.725, -.484, .592, .121, .075)], 7)
    p.sweep(FIBRE, [(.718, -.353, .728, .075), (.726, -.382, .697, .083)], 8)
    p.scale(STEEL,[(.626,-.493,.643),(.68,-.459,.724),(.803,-.447,.715),
                   (.834,-.518,.634),(.723,-.567,.579)],.03,.068)
    for i in range(4):
        x=.627+i*.064
        p.thread(BLACK if i%2 else STEEL,[(.702+i*.023,-.414,.743),
                  (x+.022,-.491,.691),(x,-.544,.622)],.012,6,3)
    p.bearing(.738,-.553,.651,.036)
    p.build(group)
    p=joint("IceTalon",s,.723,-.47,.606)
    for i in range(4):
        x = .627 + i*.064
        d = (i-1.5)*.038
        z = .329 + .038 * abs(i-1)
        y = -.69 + .045*i
        p.sweep(STEEL, [(x, -.465, .629, .036), (x+d*.32, -.508, .578, .036),
                        (x+d*.71, y+.08, .51, .021)], 5)
        p.sweep(FIBRE, [(x+d*.67, y+.09, .533, .025), (x+d*.78, y+.067, .497, .025)], 6)
        p.sweep(BONE, [(x+d*.72, y+.08, .514, .024), (x+d, y-.046, .447, .024),
                       (x+d-.035, y-.093, z, .014), (x+d-.115, y-.134, z-.067, .001)], 5)
        p.sweep(STEEL,[(x+d*.58,y+.123,.545,.028),(x+d*.66,y+.09,.523,.029)],7)
        p.thread(FIBRE,[(x+d*.81,y+.048,.503),(x+d-.017,y-.04,.451),
                       (x+d-.031,y-.088,z+.019)],.005,5,3)
    p.build(group)
    p=joint("IceThumb",s,.658,-.397,.675)
    p.sweep(STEEL, [(.658, -.397, .675, .051), (.553, -.47, .598, .039),
                    (.521, -.563, .524, .022)], 5)
    p.sweep(BONE, [(.522, -.553, .541, .025), (.527, -.648, .5, .018),
                   (.579, -.721, .469, .001)], 5)
    p.build(group)


def legs(group, s):
    p = Armor("IceLeg" + side(s), (s*.152, .048, 1.002))
    p.mirror = s
    p.sweep(BLACK, [(.132, .063, 1.02, .111), (.216, -.006, .909, .151),
                    (.267, -.144, .743, .124), (.313, -.205, .641, .085)], 8)
    p.scale(STEEL, [(.127, -.137, .937), (.263, -.07, 1.02), (.358, -.145, .872),
                    (.324, -.276, .693), (.233, -.25, .743)], .062, .091)
    p.sweep(FIBRE, [(.065, -.059, 1.008, .038), (.123, -.121, .88, .027),
                    (.183, -.175, .765, .042), (.257, -.191, .622, .018)], 6)
    p.sweep(FIRE, [(.145, -.199, .923, .005), (.185, -.234, .845, .012),
                   (.245, -.284, .729, .003)], 5)
    p.scale(BLACK,[(.188,-.204,.947),(.301,-.141,.966),(.341,-.26,.743),
                   (.256,-.298,.701),(.221,-.287,.781)],.036,.041)
    for i in range(3):
        x=.211+i*.041
        p.thread(STEEL if i%2 else BLACK,
                 [(x,.082,1.009),(x+.073,.068,.872),(x+.071,-.038,.758),
                  (x+.046,-.13,.671)],.028,8,3)
    ribbed(p,[(.09,-.069,1.059),(.138,-.146,.915),
              (.155,-.197,.806),(.25,-.241,.686)],.019,6)
    p.build(group)
    p=joint("IceShin",s,.315,-.204,.658)
    p.bearing(.391,-.194,.66,.073,True)
    p.sweep(STEEL, [(.315, -.212, .679, .088), (.329, -.095, .555, .114),
                    (.307, .116, .339, .082), (.302, .179, .266, .073)], 7)
    p.sweep(BLACK, [(.344, -.086, .594, .078), (.359, .082, .468, .069),
                    (.408, .301, .592, .002)], 5)
    p.sweep(FIBRE, [(.284, -.273, .621, .021), (.244, -.174, .511, .026),
                    (.222, .051, .336, .015), (.275, .144, .277, .021)], 6)
    p.scale(BLACK, [(.21, -.245, .663), (.31, -.27, .8), (.424, -.228, .665),
                    (.333, -.287, .55)], .092, .123)
    p.scale(BONE, [(.239, -.326, .647), (.319, -.347, .706),
                   (.379, -.293, .655), (.325, -.312, .544)], .039, .043)
    p.sweep(BLACK, [(.302,.167,.291,.072),(.321,.039,.164,.067)],9)
    p.scale(BLACK,[(.237,-.183,.547),(.291,-.237,.619),(.39,-.19,.578),
                   (.381,-.05,.39),(.327,.039,.309),(.264,-.091,.432)],.046,.068)
    p.thread(FIRE,[(.328,-.243,.54),(.299,-.173,.492),(.336,-.082,.367)],.007)
    ribbed(p,[(.346,-.124,.631),(.401,.026,.512),(.392,.16,.384),
              (.324,.215,.291)],.018,6)
    p.sweep(STEEL, [(.31, .228, .334, .016), (.354, .113, .23, .047),
                    (.39, -.081, .081, .04)], 6)
    p.bearing(.34,.148,.279,.051,True)
    p.build(group)
    p=joint("IceFoot",s,.321,.039,.164)
    p.sweep(BLACK,[(.321,.039,.174,.066,.057),(.34,-.057,.097,.097,.078),
                   (.34,-.116,.047,.092,.049)],8)
    p.bearing(.391,.027,.157,.041,True)
    p.scale(BLACK,[(.242,-.059,.152),(.303,-.012,.224),(.394,-.016,.163),
                   (.364,-.139,.101)],.047,.069)
    p.thread(FIBRE,[(.262,-.103,.145),(.321,-.133,.104),(.374,-.085,.141)],.009,6,2)
    p.scale(STEEL,[(.239,-.099,.123),(.306,-.071,.18),(.399,-.093,.136),
                   (.437,-.191,.064),(.343,-.217,.089)],.04,.055)
    for i in range(3):
        x = .283 + .06*i
        p.sweep(STEEL, [(x, -.045, .065, .041), (x, -.155, .085, .044),
                        (x+.015*(i-1), -.241, .041, .037)], 6)
        p.sweep(BONE, [(x+.015*(i-1), -.219, .057, .03),
                       (x+.02*(i-1), -.274, .043, .023),
                       (x+.04*(i-1), -.337+.041*abs(i-1), .002, .001)], 5)
    p.build(group)


def halo(p, radius, y, width, mat, count, gap, offset=0):
    for i in range(count):
        path = []
        steps = max(3, 37//count)
        for j in range(steps+1):
            angle = tau*(i+gap/2+(1-gap)*j/steps)/count+offset
            path.append((sin(angle)*radius,y,cos(angle)*radius,width,width))
        Part.sweep(p,mat,path,5,Y)


def orbital(group):
    p=Armor("IceHalo",(0,.096,0))
    halo(p,.409,.089,.021,STEEL,12,.05)
    halo(p,.414,.059,.007,FIRE,12,.119)
    halo(p,.367,.089,.008,FIBRE,6,.13)
    for i in range(12):
        theta=tau*i/12
        def point(r,t=0,y=.019):
            return (r*sin(theta)+t*cos(theta),y,r*cos(theta)-t*sin(theta))
        high=.502 if i%3==0 else .459
        p.scale(BLACK,[point(.347),point(.416,-.044,.063),point(high,0,.021),
                       point(.427,.034,.046)],.029,.061,point(.416,0,-.014))
        p.thread(FIRE if i%3==0 else FIBRE,
                 [point(.382,0,-.008),point(.424,0,-.019),point(high-.005,0,.011)],.005)
        for d in (-.129,.129):
            t=theta+d
            p.sweep(STEEL,[(.432*sin(t),.086,.432*cos(t),.011),
                           (.466*sin(t),.083,.466*cos(t),.003)],5)
    p.build(group)


def lens(group):
    p=Armor("IceIris",(0,-.21,0))
    p.sweep(BLACK,[(0,-.122,0,.121),(0,-.164,0,.161),(0,-.222,0,.152),
                   (0,-.261,0,.113),(0,-.288,0,.088)],24)
    halo(p,.14,-.244,.009,FIRE,6,.056)
    halo(p,.115,-.268,.007,STEEL,4,.053,.18)
    p.sweep(FIBRE,[(0,-.225,0,.123),(0,-.263,0,.117),(0,-.285,0,.093),
                   (0,-.304,0,.039)],23)
    p.sweep(FIRE,[(0,-.298,0,.069,.111),(0,-.309,0,.062,.098)],19)
    p.scale(BLACK,[(0,-.312,.099),(.031,-.317,0),(0,-.312,-.099),
                   (-.031,-.317,0)],.014,.037)
    p.scale(FIRE,[(0,-.333,.049),(.006,-.335,0),(0,-.333,-.049),
                  (-.006,-.335,0)],.003,.008)
    for i in range(24):
        t=tau*i/24
        length=.078+.012*sin(13*t)+.006*cos(4*t)
        p.sweep(FIRE if i%3 else BLACK,[(.119*sin(t),-.269,.119*cos(t),.004),
                    (length*sin(t+.12),-.3,length*cos(t+.12),.0025)],4)
    p.build(group)


def tendrils(group,s):
    p=joint("IceTendril",s,.098,-.015,-.175)
    for i in range(3):
        x=.043+.059*i
        end=-.889+.104*i+(.046 if s>0 and i>0 else 0)
        path=[(x,-.021,-.172),(x*1.21,-.047,-.299),(x*1.18,-.096,-.423),
              (x*1.65,-.066+.029*i,-.539),(x*1.86,.127,end+.103)]
        ribbed(p,path,.017 if i==0 else .014,7-i,STEEL if i!=1 else FIBRE)
        p.thread(FIBRE if i==0 else STEEL,
                 [(a-.016,b-.007,c) for a,b,c in path],.005,5,3)
        p.sweep(FIRE,[(x*1.237,-.115,-.408-i*.019,.009),
                      (x*1.57,-.091+i*.012,-.476-i*.018,.005)],5)
        p.sweep(STEEL,[(x*1.75,.071,end+.144,.021),
                       (x*1.86,.127,end+.105,.034),(x*1.83,.167,end+.03,.017),
                       (x*1.62,.18,end,.002)],6)
        p.sweep(FIRE,[(x*1.716,.069,end+.138,.006),(x*1.872,.084,end+.096,.009),
                      (x*1.782,.145,end+.034,.001)],5)
    p.build(group)


def eye(group):
    orbital(group)
    lens(group)
    p=Armor("IceEye")
    p.sweep(BLACK,[(0,.286,.021,.076),(0,.15,.025,.21,.253),
                   (0,-.071,0,.255,.265),(0,-.17,0,.184,.189)],18)
    halo(p,.188,-.183,.021,STEEL,10,.111,.157)
    halo(p,.17,-.204,.006,FIRE,10,.141,.157)
    halo(p,.221,.116,.014,STEEL,6,.105)
    halo(p,.15,.219,.011,FIBRE,6,.094)
    for s in (1,-1):
        p.mirror=s
        tendrils(group,s)
        p.sweep(BLACK,[(.087,.081,.138,.082),(.135,.088,.34,.057),
                       (.151,.093,.593,.022),(.118,.128,.731,.002)],7)
        p.sweep(FIRE,[(.119,.031,.286,.012),(.136,.021,.4,.01),(.15,.058,.587,.003)],5)
        p.sweep(STEEL,[(.088,.044,.201,.044),(.133,.053,.302,.051),
                       (.183,.066,.377,.033),(.206,.031,.541,.002)],6)
        p.scale(BONE,[(.006,-.234,.175),(.01,-.084,.356),(.089,-.104,.293),
                      (.274,-.104,.273),(.171,-.205,.136),(.111,-.219,.156)],.049)
        p.scale(BONE,[(.181,-.178,.121),(.327,-.077,.206),(.285,-.133,-.021),
                      (.242,-.127,-.185),(.167,-.189,-.093)],.049)
        p.scale(BONE,[(.026,-.199,-.178),(.129,-.201,-.129),(.205,-.13,-.137),
                      (.108,-.161,-.264),(.059,-.207,-.354)],.034)
        p.bearing(.234,-.188,.023,.039)
        p.thread(FIRE,[(.041,-.204,.239),(.077,-.205,.23),(.175,-.18,.238)],.004)
        for i in range(3):
            x=.123+i*.021
            p.thread(STEEL,[(x,-.116,-.158),(.172+i*.031,-.133,-.247),
                     (.22+i*.038,-.104,-.296),(.267+i*.025,.017,-.13)],.01,6,3)
        ribbed(p,[(.182,.033,-.042),(.237,-.01,.117),
                  (.289,.035,.193),(.311,.178,.024),(.219,.172,-.081)],.018,6)
        for i in range(3):
            t=.038*i
            p.sweep(BLACK,[(.092+t,-.181,-.143,.016),(.089+t,-.221,-.201,.018),
                           (.072+t,-.256,-.249+.011*i,.002)],5)
    p.build(group)


def wing(group,s):
    p=joint("IceWing",s,.25,.091,.037)
    p.sweep(STEEL,[(.177,.097,.021,.05),(.341,.092,.053,.073),
                   (.47,.091,.121,.067),(.549,.068,.105,.051)],7)
    p.bearing(.477,-.038,.098,.094)
    p.scale(BLACK,[(.308,.011,.032),(.397,-.034,.206),(.569,.013,.321),
                   (.564,-.059,.19),(.484,-.131,.137),(.407,-.086,.023)],.017,.082)
    p.scale(BONE,[(.338,-.046,.084),(.421,-.071,.211),(.615,.008,.391),
                  (.524,-.037,.236),(.436,-.091,.101)],.039,.071)
    p.thread(FIRE,[(.332,-.031,.011),(.405,-.098,.059),(.431,-.104,.088)],.006)
    for i in range(3):
        h=-.031-.036*i
        p.thread(FIBRE if i==1 else STEEL,
                [(.253,.08,h),(.341,.012,h+.03),(.462,.009,h+.079),(.528,.035,h+.125)],.012,6,3)
    p.build(group)
    p=joint("IceMandible",s,.414,.038,.01)
    p.sweep(BLACK,[(.386,.066,.047,.054),(.427,.013,-.036,.043),
                   (.489,-.052,-.165,.064),(.459,-.104,-.286,.044),
                   (.376,-.167,-.378,.029),(.261,-.237,-.401,.002)],8)
    p.scale(STEEL,[(.404,-.061,-.027),(.507,-.093,-.081),(.556,-.081,-.207),
                   (.435,-.198,-.387),(.416,-.137,-.276)],.048,.07)
    p.sweep(BONE,[(.446,-.166,-.294,.034),(.393,-.203,-.375,.026),
                  (.297,-.245,-.41,.019),(.214,-.292,-.382,.002)],7)
    p.thread(FIRE,[(.433,-.093,-.068),(.506,-.135,-.184),(.437,-.213,-.327)],.007,5,3)
    p.bearing(.464,-.143,-.154,.041)
    for i in range(3):
        t=i*.037
        p.sweep(STEEL,[(.474-t*.19,-.083,-.14-t,.018),
                       (.417-t*.275,-.104,-.149-t,.012),
                       (.383-t*.56,-.151,-.13-t,.002)],5)
    p.build(group)
    p=joint("IceTip",s,.534,.057,.111)
    # Each bank has a flexible root spar and five independent hooked ceramic edges.
    p.sweep(BLACK,[(.509,.084,.121,.078),(.563,.081,.072,.09),
                   (.606,.089,-.102,.075),(.612,.078,-.229,.033)],8)
    fins=[(1.009,.744,.222,.118),(1.108,.473,.135,.093),
          (1.138,.169,.029,.082),(1.039,-.165,-.067,.072),(.894,-.424,-.161,.069)]
    for i,(tip,h,k,w) in enumerate(fins):
        x=.44+i*.036
        if i>=3:
            dy=-.104 if i==3 else -.181
            x=.499+.019*(i-3)
            blade(p,BLACK,[(x,.079,k+.025,w*.51),(x+.134,.035,k-.011,w*1.06),
                           (x+.242,.047,k+dy*.65,w*.833),(tip-.081,.101,h-.023,w*.57),
                           (tip,.162,h,.001)],.77)
            blade(p,STEEL,[(x+.081,-.004,k+.046,.047),(x+.158,-.014,k+.019,.038),
                           (tip-.143,.061,h+.018,.024),(tip-.02,.148,h+.006,.002)],.69)
            p.sweep(FIRE,[(x+.075,-.011,k-.049,.005),(x+.142,-.029,k-.052,.012),
                          (x+.219,-.006,k+dy*.684-.049,.011),
                          (tip-.081,.071,h-.039,.007),(tip-.01,.149,h-.009,.001)],5)
            p.thread(FIBRE,[(x+.082,-.021,k+.014),(x+.151,-.044,k-.014),
                     (tip-.127,.024,h-.007),(tip-.057,.109,h+.009)],.0045,5,3)
            p.scale(BONE if i==3 else STEEL,
                    [(x+.024,-.047,k+.043),(x+.121,-.055,k+.037),(x+.213,-.026,k+dy*.46),
                     (x+.092,-.068,k-.068)],.026,.042)
            continue
        blade(p,BLACK,[(x,.074,k-.116,w*.62),(x+.132,.022,k,w),
                       ((x+tip)*.5+.059,.037,(h+k)*.5-.024,w*.73),
                       (tip-.138,.078,h-.123+.047*i,w*.62),(tip,.162,h,.001)],.8)
        blade(p,STEEL,[(x+.024,.014,k-.035,.042),(x+.161,-.019,k+.054,.045),
                       (tip-.153,.031,h-.058+.047*i,.036),(tip-.018,.144,h,.002)],.71)
        p.sweep(FIRE,[(x+.029,-.018,k-.082,.004),(x+.122,-.053,k-.041,.014),
                      ((x+tip)*.5+.069,-.009,(h+k)*.5-.051,.01),
                      (tip-.127,.038,h-.144+.047*i,.009),(tip-.045,.127,h-.04+.012*i,.001)],5)
        p.thread(FIBRE,[(x+.023,-.029,k-.003),(x+.142,-.063,k+.034),
                 (tip-.192,-.012,h-.111+.047*i),(tip-.116,.048,h-.051+.033*i)],.005,5,3)
        p.scale(BONE if i==0 else STEEL,
                [(x+.012,-.022,k-.029),(x+.122,-.069,k+.059),
                 (x+.222,-.028,k+.14-.03*i),(x+.15,-.053,k-.036),
                 (x+.046,-.037,k-.083)],.027,.052)
        for j in range(2):
            t=.026*j
            p.sweep(BLACK,[(x+.063+t,-.069,k-.032+t,.006),
                           (x+.095+t,-.077,k-.014+t,.007)],4)
    p.build(group)


def collection(name):
    group = bpy.data.collections.new(name)
    scene.collection.children.link(group)
    return group


def export(group, stem):
    bpy.ops.object.select_all(action='DESELECT')
    for obj in group.objects:
        obj.select_set(True)
    # The enemy builder paints the meshes. Imported scripts control their own materials.
    options = {"export_vertex_color": "ACTIVE"} if __name__ == "__main__" else {}
    bpy.ops.export_scene.gltf(filepath=str(ASSETS / (stem + ".glb")), export_format='GLB',
                              export_yup=True, use_selection=True, export_animations=False,
                              export_cameras=False, export_lights=False, export_texcoords=False, **options)
    bpy.ops.object.select_all(action='DESELECT')


def preview(path):
    # Preview in a blue vault with a magenta rim.
    def point_at(obj, target):
        obj.rotation_euler = (Vector(target) - obj.location).to_track_quat('-Z', 'Y').to_euler()

    def light(name, xyz, rgb, power, size):
        data = bpy.data.lights.new(name, 'AREA')
        data.energy, data.color, data.shape, data.size = power, rgb, 'DISK', size
        ob = bpy.data.objects.new(name, data)
        scene.collection.objects.link(ob)
        ob.location = xyz
        point_at(ob, (0, 0, 1.25))

    scene.world = bpy.data.worlds.new("The Vault")
    scene.world.node_tree.nodes.get("Background").inputs["Color"].default_value = (.016, .025, .057, 1)
    scene.render.engine = 'CYCLES'
    scene.cycles.samples = 5
    scene.cycles.use_denoising = True
    scene.render.resolution_x = 1692
    scene.render.resolution_y = 990
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = 'PNG'
    scene.render.filepath = path
    for obj in walker.objects:
        obj.location.x -= 1.06
    light("Key", (-3, -4, 6), (.68, .86, 1.0), 360, 3.75)
    light("Rim", (2, 1, 3), (1, .02, .13), 440, 2.5)
    light("Tracer", (-2, 2, 2.75), (.02, .65, 1), 510, 1.75)
    camera = bpy.data.cameras.new("Shot")
    camera.lens = 61
    camera.clip_start = .01
    scene.camera = bpy.data.objects.new("Shot", camera)
    scene.collection.objects.link(scene.camera)
    scene.camera.location = (.23, -8.39, 1.65)
    point_at(scene.camera, (0, -.12, 1.18))
    bpy.ops.render.render(write_still=True)


if __name__ == "__main__":
    for index, power in [(BLACK,.072),(STEEL,.067),(BONE,.162)]:
        mat=materials[index]
        shader=mat.node_tree.nodes.get('Principled BSDF')
        shader.inputs["Emission Color"].default_value=mat.diffuse_color
        shader.inputs["Emission Strength"].default_value=power
    walker = collection("Stalker")
    thorax(walker)
    skull(walker)
    for sign in (1, -1):
        arms(walker, sign)
        legs(walker, sign)
    export(walker, "ice")

    floater = collection("Wraith")
    eye(floater)
    for sign in (1, -1):
        wing(floater, sign)
    export(floater, "wraith")

    # In the source file the two models stand side by side.
    for item in floater.objects:
        item.location += Vector((2.26, 0, 1.26))
    for area in bpy.context.screen.areas:
        if area.type == 'VIEW_3D':
            area.spaces.active.region_3d.view_location = (1.01, 0, 1.18)
            area.spaces.active.region_3d.view_distance = 4.6
            area.spaces.active.region_3d.view_rotation = (.7071068, .7071068, 0, 0)
            area.spaces.active.shading.color_type = 'MATERIAL'
            area.spaces.active.overlay.show_overlays = False
    # Multiplicative wear masks are already included as glTF COLOR_0.
    for mat in materials[:3]:
        tree=mat.node_tree
        base=tree.nodes.get('Principled BSDF').inputs["Base Color"]
        color=tree.nodes.new('ShaderNodeVertexColor')
        color.layer_name="Patina"
        mix=tree.nodes.new('ShaderNodeMixRGB')
        mix.blend_type='MULTIPLY'
        mix.inputs[0].default_value=1.
        mix.inputs[1].default_value=base.default_value
        tree.links.new(color.outputs[0],mix.inputs[2])
        tree.links.new(mix.outputs[0],base)
    bpy.ops.wm.save_as_mainfile(filepath=str(ART / "ice.blend"), compress=True)
    if "--" in sys.argv:
        for item in floater.objects:
            item.location.x -= 1.06
        preview(sys.argv[sys.argv.index("--") + 1])
