"""Build the additive Neural Collapse meshes. Run blender -b -P art/mutations.py.

Keep the host GLBs beside these exports. Each imported joint supplies its own
bind pivot. Coordinate triples below are in the game's +Y up, +Z front axes.
"""
import json
from math import sin, cos, pi, tau
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector as V

ART = Path(__file__).resolve().parent
ASSETS = ART.parent / 'assets'
sys.path.insert(0,str(ART))
sys.dont_write_bytecode=True
from ice import Part, materials, finish, scene, collection

materials.clear()
INK=finish("Collapse / Black glass",(.010,.005,.024),.54,.20,((.027,.005,.042),.13))
FACET=finish("Collapse / Hematite",(.154,.026,.049),.67,.30,((.124,.008,.025),.20))
PULSE=finish("Collapse / Breach",(.98,.006,.018),.12,.28,((1.,.002,.019),6.8))
for idx in [INK,FACET]:
    shader=materials[idx].node_tree.nodes.get("Principled BSDF")
    shader.inputs['Coat Weight'].default_value=.46
    shader.inputs['Coat Roughness'].default_value=.18

X,Y,Z=V((1,0,0)),V((0,1,0)),V((0,0,1))
rng=Random(306)

def filedata(p):
    data=p.read_bytes()
    return json.loads(data[20:20+int.from_bytes(data[12:16],'little')])

def to_blender(q):
    x,y,z=q
    return V((x,-z,y))

class Growth(Part):
    def __init__(self,name):
        super().__init__(name)

    def add_to_rig(self,group,pivot):
        self.pivot=pivot
        self.vertices=[to_blender(v)-pivot for v in self.vertices]
        self.build(group)

    def strand(self, points, r, mat=PULSE, sides=5):
        nodes=[(*p,r*(.31+.69*sin(pi*(i+.5)/len(points)))) for i,p in enumerate(points)]
        self.sweep(mat,nodes,sides)

    def facet(self, start, tip, width, bend=(0,0,0), crack=True, face=Z):
        """One split hexagonal spear of glass with a torn luminous edge."""
        a,b=V(start),V(tip)
        axis=(b-a).normalized()
        if abs(axis.dot(face))>.97: face=Y
        lateral=axis.cross(face).normalized()
        front=lateral.cross(axis)
        rings=[]
        fissure=[]
        phase=rng.uniform(-.21,.21)
        for k,(u,w) in enumerate([(0,.59),(.23,1.),(.59,.65),(.91,.17),(1.,.009)]):
            center=a.lerp(b,u)+V(bend)*sin(u*pi)
            pts=[]
            for i in range(6):
                angle=phase+i*tau/6
                radius=width*w*rng.uniform(.89,1.11)
                pts.append(center+(front*(.76*cos(angle))+lateral*sin(angle))*radius)
            rings.append(self.verts(pts))
            fissure.append(pts[0])
        self.face(rings[0][::-1],INK)
        self.face(rings[-1],FACET)
        for k,(lo,hi) in enumerate(zip(rings,rings[1:])):
            for j in range(6):
                mat=FACET if (j==2 or (j==5 and k==1)) else INK
                self.face((lo[j-1],lo[j],hi[j]),mat)
                self.face((lo[j-1],hi[j],hi[j-1]),mat)
        if crack:
            self.sweep(PULSE,[(*p,width*r) for p,r in zip(fissure,[.08,.131,.083,.041,.009])],4)
            root=fissure[1].lerp(fissure[2],.24)
            fork=root.lerp(self.vertices[rings[2][1]],.55)
            self.sweep(PULSE,[(*root,width*.05),(*fork,width*.04),
                              (*self.vertices[rings[3][1]],width*.008)],4)

    def cyst(self,center,radius,sides=12,open_eye=False):
        """A lightless center trapped between a burning iris and a cracked outer rim."""
        c=V(center)
        r=radius
        def at(a,w,z):
            return c+r*V((cos(a)*w,sin(a)*w,z))
        if not open_eye:
            self.sweep(INK,[(*(c+Z*z*r),r*w) for z,w in
                            [(-.91,.27),(-.68,.77),(-.19,1.03),(.20,.96),(.5,.74),(.70,.42),(.77,.10)]],sides,X)
        for h,w,thick,m in [(.38,.94,.167,FACET),(.54,.856,.077,PULSE),(.57,.702,.089,INK)]:
            self.sweep(m,[(*at(i*tau/sides,w,h),thick*r) for i in range(sides+1)],6,Z)
        for i in range(sides):
            a=i*tau/sides
            span=rng.uniform(.11,.28)
            depth=rng.uniform(.46,.70)
            tip=.76 if open_eye else rng.uniform(.37,.68)
            prongs=[at(a-span,1.11,-.13),at(a+span*.21,1.12,depth),
                    at(a+span,1.,-.09),at(a+span*.88,tip,.83)]
            corners=self.verts(prongs)
            for face,mat in [((0,1,2),INK),((1,0,3),INK),((1,3,2),FACET),((0,2,3),INK)]:
                self.face(tuple(corners[k] for k in face),mat)
            if i%3==0:
                self.strand([prongs[1],prongs[3]],r*.043,PULSE,4)
        if not open_eye:
            for i in range(4):
                a=tau*i/4+.1
                self.strand([at(a,.56,.67),at(a+.29,.45,.76),
                             at(a+.31,.22,.78),at(a+.87,.085,.78)],r*.035,PULSE,4)

            # Cooling fragments bridge fractured edges around the central aperture.
            for i in range(11):
                a=i*tau/11+.143
                if i%4==1:continue
                self.facet(at(a,.98,.25),at(a+.33,rng.uniform(.42,.73),rng.uniform(.74,1.1)),
                           r*rng.uniform(.117,.197),(0,0,.1*r),i%4==2)

    def eruption(self,roots,ends,widths,bends):
        for idx,(a,b,w,k) in enumerate(zip(roots,ends,widths,bends)):
            self.facet(a,b,w,k)
            branch=V(a).lerp(V(b),.34)+V(k)*.83
            dx=V((w*(-1 if idx%2==0 else 1),.01,w*.27))
            self.facet(branch,V(a).lerp(V(b),.8)+dx,w*.33,dx*.4,False)

    def spill(self, base, scale, sign, count):
        """Droplets curve away from the core in a disturbed gravity field."""
        for k in range(count):
            t=(k+1)/(count+1)
            phase=rng.uniform(-.6,.61)
            length=(.48+.36*sin(k*6.76+.41))*scale
            radius=scale*rng.uniform(.016,.048)
            path=[]
            for j in range(7):
                a=j/6
                curl=phase*a+.12*sin(k+.7*a*pi)
                px=sign*scale*(.3+.41*t+curl+.22*a)
                py=scale*(.16+.23*sin(pi*t))-length*(a**.96)
                pz=scale*(.17+.27*a+.13*cos(t*6.3))
                pos=V(base)+V((px,py,pz))
                path.append((*pos,radius*(1.5-.95*a+.20*sin(a*pi*4))))
            self.sweep(INK,path,6)
            if k%2==0:
                self.strand([V(q[:3])+Z*(q[3]*.93) for q in path[:-1]],radius*.32,PULSE,4)
            loc=V(path[-1][:3])-Y*.013
            self.sweep(FACET if k%2==0 else INK,[(*(loc+Y*(f*radius)),radius*r) for f,r in
                ((-.98,.17),(-.44,.84),(.06,1.),(.57,.61),(.89,.22))],6)
            if k%3==1:
                self.facet(loc-V((.022,.052,.013)),loc+V((.012,-.027,.025)),radius*.68,crack=False)

    def nerve(self,points,r):
        self.strand(points,r,INK,6)
        self.strand([V(p)+Z*(r*.77) for p in points],r*.27,PULSE,4)


def ice():
    core=Growth('IceBody')
    core.cyst((.069,1.368,.383),.171)
    for s in (1,-1):
        for j in range(3):
            y=1.39+j*.069
            core.facet((s*.11,y,.26),(s*(.37+.057*j),y+.19,.15),
                       .078,(s*.011,-.029,.077),j!=1)
        core.nerve([(.06,1.38,.39),(s*.17,1.25,.289),(s*.10,1.139,.264),
                    (s*.209,1.036,.198),(s*.256,.947,.107)],.031)
        core.facet((s*.14,1.18,.116),(s*.35,.747,.184),.073,(s*.105,-.027,.027))
    # Bulging parasitic mantle over the left shoulder. The right stays lean.
    arm=Growth('IceArmL')
    arm.cyst((.537,1.758,.232),.135)
    arm.eruption([(.438+.045*i,1.69,.039) for i in range(6)],
        [(.485,2.409,-.116),(.689,2.416,-.096),(.884,2.199,.079),
         (1.052,2.055,.039),(1.102,1.802,-.028),(.921,1.419,.025)],
        [.124,.127,.113,.146,.119,.113],[(.02,.068,.075),(.116,.05,.055),
           (.082,.026,.026),(.042,.066,.062),(.045,-.015,.038),(.023,-.026,.11)])
    for k in (-1,1):
        arm.nerve([(.52+k*.058,1.76,.234),(.592+k*.069,1.623,.203),
                   (.56+k*.069,1.46,.134),(.639+k*.052,1.266,-.021)],.023)
    skull=Growth('IceHead')
    skull.facet((-.066,1.96,.50),(-.305,2.424,.208),.119,(-.14,.049,.033))
    skull.facet((-.121,1.93,.448),(-.461,2.182,.314),.087,(-.071,-.021,.052))
    skull.facet((-.175,1.836,.396),(-.24,1.551,.563),.066,(-.062,-.012,.041))
    skull.nerve([(-.194,1.904,.48),(-.106,1.956,.581),(-.036,2.02,.564),(-.09,2.124,.481)],.014)
    brace=Growth('IceForearmR')
    brace.eruption([(-.66-.023*j,1.08-.059*j,.09+.064*j) for j in range(4)],
                   [(-.81,1.594,-.173),(-1.008,1.346,.012),(-1.041,1.147,.207),(-.951,.787,.418)],
                   [.093,.12,.099,.078],[(-.074,0,.082)]*4)
    brace.nerve([(-.73,1.19,.104),(-.693,1.017,.259),(-.806,.885,.338),(-.75,.76,.423)],.034)
    arm.spill((.462,1.557,.055),.437,1,5)
    core.spill((.036,1.249,.218),.34,-1,4)
    core.facet((-.228,1.415,.117),(-.475,1.003,.234),.086,(-.122,0,.048))
    return core,arm,skull,brace


def wraith():
    p=Growth('IceEye')
    p.cyst((0,0,.19),.252,15,True)
    for s in (-1,1):
        p.facet((s*.145,.19,.064),(s*.396,.627,.03),.092,(s*.11,.014,.115))
        p.facet((s*.127,-.174,.04),(s*.048,-.568,.13),.087,(s*.133,-.016,.111))
    halo=Growth('IceHalo')
    for i in range(18):
        a=tau*(i+.13)/18
        def point(r,h,z):
            return V((r*cos(a+h),r*sin(a+h),z))
        radius=.63+.155*sin(a*3.0)**2
        halo.facet(point(.385,0,-.096),point(radius,.366,-.164),.092,
                   (.07*cos(a),.07*sin(a),.048),i%3!=0)
        if i%3!=0:
            halo.strand([point(.526,u,.008) for u in (0,.092,.185,.275,.337)],.010,PULSE,4)
    p.spill((-.051,-.177,.137),.561,1,6)
    p.facet((-.121,.123,.123),(-.593,.381,.117),.111,(-.067,.089,.075))
    halo.facet((-.201,.35,-.095),(-.388,.889,-.21),.144,(-.146,.023,.052))
    result=[p,halo]
    for s in (-1,1):
        tip=Growth('IceTip'+('L' if s>0 else 'R'))
        for i in range(5):
            k=.16*i
            tip.facet((s*(.55+k*.13),.176-k*.37,.027),
                (s*(.795+.309*sin(i*.74)+.091*s),.866-.38*i,.03-k*.3),.069+.015*(i%3),
                (s*.164,.049,.086),i!=1)
        tip.nerve([(s*.54,.128,.104),(s*.709,.10,.107),(s*.913,-.032,.08),(s*1.111,.042,.03)],.019)
        tip.cyst((s*.665,.114,.097),.084 if s==1 else .106,8)
        result.append(tip)
    return result


def widow():
    sac=Growth('IceBody')
    sac.cyst((-.183,1.23,-.218),.249)
    for xyz,r in [((.151,1.24,-.38),.147),((-.437,1.067,-.21),.124),
                  ((-.282,1.48,-.232),.069),((.24,1.09,-.27),.079)]:
        sac.cyst(xyz,r,8)
    for i in range(7):
        a=.02+.51*i
        sac.facet((-.153,.966,-.32),(-.154+.61*cos(a),1.173+.54*sin(a),-.507),
                  .118,(.08*cos(a),.058*sin(a),-.041),i%2==0)
    for s in (1,-1):
        sac.nerve([(s*.18,1.21,-.19),(s*.373,1.083,-.124),
                   (s*.345,.891,.06),(s*.232,.722,.15)],.035)
    skull=Growth('IceHead')
    for i in range(4):
        a=-.63+.55*i
        skull.facet((.19,1.004,.442),(.19+.311*cos(a),1.077+.39*sin(a),.271),
                    .077,(.03,.023,.082),True)
    skull.nerve([(.146,1.14,.599),(.038,1.19,.611),(-.081,1.164,.642),(-.164,1.07,.573)],.019)
    skull.cyst((.184,1.069,.562),.089,9)
    for s in (-1,1):
        skull.facet((s*.174,.834,.478),(s*.254,.425,.737),.059,(s*.064,-.023,.046))
    skull.spill((.10,.862,.523),.383,1,4)
    sac.eruption([(-.26,1.09,-.19),(-.31,.98,-.28),(-.22,1.21,-.36)],
                 [(-.862,1.388,-.192),(-.713,.96,-.138),(-.697,1.53,-.126)],
                 [.125,.081,.072],[(-.073,.077,.064)]*3)
    result=[sac,skull]
    for s in (-1,1):
        knee=Growth('IceKneeFront'+('L' if s>0 else 'R'))
        depth=.105*s
        knee.cyst((s*.698,1.102,.482),.106,8)
        for i in range(4):
            knee.facet((s*.733,1.064-.105*i,.389+.046*i),
                       (s*(.762+.133*i),1.506-.223*i+depth,.235+.085*i),
                       .072+(.044 if i==1 else .0),(s*.112,.032,.083),i!=2)
        knee.nerve([(s*.728,1.092,.491),(s*.792,.927,.598),
                    (s*.915,.801,.661),(s*.946,.569,.701),(s*.992,.419,.714)],.026)
        result.append(knee)
    return result


def overlord():
    body=Growth('IceBody')
    body.cyst((0,1.386,.486),.234,16)
    for s in (-1,1):
        for i in range(4):
            h=1.24+.093*i
            body.facet((s*.087,h,.299),(s*(.424+.027*i),h+.27,.247),.079,
                        (s*.082,-.015,.073),i%2==0)
        body.nerve([(0,1.396,.49),(s*.123,1.184,.354),(s*.097,1.08,.316),
                    (s*.206,.906,.259),(s*.128,.609,.242),(s*.147,.43,.217)],.034)
    skull=Growth('IceHead')
    for s in (1,-1):
        skull.facet((s*.143,1.988,.391),(s*.547,2.483,.253),.113,(s*.147,.013,.029))
        skull.facet((s*.182,1.943,.407),(s*.703,2.211,.144),.093,(s*.132,.011,.009))
        skull.facet((s*.173,1.834,.371),(s*.377,1.547,.56),.079,(s*.078,-.012,.072))
        skull.nerve([(s*.061,2.01,.627),(s*.165,2.046,.5),
                     (s*.321,2.234,.41),(s*.538,2.471,.269)],.021)
    crown=Growth('IceCrown')
    c=V((0,1.548,-.275))
    for i in range(25):
        a=tau*(i+.07)/25
        h=1.10+.18*sin(a*5.+.8)**2+.085*cos(a*4.)
        def at(r,k=0.,z=0.):
            return c+V((r*cos(a+k),r*sin(a+k),z))
        crown.facet(at(.78),at(h,.417,.064),.098+.017*(i%3),
                    (.169*cos(a),.169*sin(a),.034),i%4!=0)
        if i%3!=0:
            crown.strand([at(1.063,t,.136) for t in [0,.062,.124,.185,.24]],.01,PULSE,4)
    arm=Growth("IceArmR")
    for i in range(4):
        arm.facet((-.496,1.622+.041*i,.207),
                  (-1.088+i*.161,1.681+.171*i,.194-i*.032),.115,
                  (-.11,.096,.056))
    arm.cyst((-.547,1.712,.337),.117,9)
    body.spill((.026,1.195,.154),.55,1,7)
    arm.spill((-.435,1.531,.233),.554,-1,4)
    crown.facet((-.204,2.442,-.275),(.452,2.781,-.324),.152,(.075,.124,.027))
    return body,skull,crown,arm


def assemble(name,builder,shift):
    src=filedata(ASSETS/(name+".glb"))
    host_nodes={n["name"]:n for n in src["nodes"]}
    bpy.ops.import_scene.gltf(filepath=str(ASSETS/(name+'.glb')))
    reference=collection(name.upper()+" | Original rig")
    binds={}
    for ob in list(bpy.context.selected_objects):
        assert ob.name in host_nodes and ob.type=="MESH",ob.name
        binds[ob.name]=ob.location.copy()
        for coll in list(ob.users_collection):coll.objects.unlink(ob)
        reference.objects.link(ob)
        ob.name='Base / '+name+' / '+ob.name
    assert len(binds)==len(host_nodes)
    armor=collection(name.upper()+" | Mutation")
    additions=builder()
    for part in additions:
        part.add_to_rig(armor,binds[part.name])
    bpy.ops.object.select_all(action='DESELECT')
    total=0
    for ob in armor.objects:
        ob.select_set(True)
        ob.data.calc_loop_triangles()
        total+=len(ob.data.loop_triangles)
    assert total<15000, (name,total)
    path=ASSETS/("mutant_"+name+".glb")
    bpy.ops.export_scene.gltf(filepath=str(path),use_selection=True,export_format='GLB',
            export_yup=True,export_cameras=False,export_lights=False,export_animations=False,
            export_texcoords=False,export_vertex_color='NONE')
    data=filedata(path)
    assert set(n['name'] for n in data['nodes'])==set(v.name for v in additions)
    for node in data["nodes"]:
        assert node.get("translation")==host_nodes[node["name"]].get("translation"),node
        assert 'rotation' not in node and 'scale' not in node
    print('Validated',name,len(additions),'joints',total,'triangles',flush=True)
    for ob in list(armor.objects):
        ob.name='Growth / '+name+' / '+ob.name
    for ob in [*reference.objects,*armor.objects]:
        ob.location+=to_blender(shift)
    return reference,armor


def preview(out):
    def point_at(ob,q):
        ob.rotation_euler=(to_blender(q)-ob.location).to_track_quat('-Z','Y').to_euler()
    def area(name,xyz,rgb,power,size):
        d=bpy.data.lights.new(name,'AREA')
        d.energy=power;d.color=rgb;d.shape='DISK';d.size=size
        ob=bpy.data.objects.new(name,d)
        scene.collection.objects.link(ob)
        ob.location=to_blender(xyz)
        point_at(ob,(0,1.35,0))

    scene.world=bpy.data.worlds.new("Breach")
    scene.world.node_tree.nodes['Background'].inputs['Color'].default_value=(.014,.026,.066,1)
    scene.render.engine='CYCLES'
    scene.cycles.samples=5
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1800
    scene.render.resolution_y=1060
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG'
    camera=bpy.data.cameras.new("Study")
    camera.type='ORTHO';camera.ortho_scale=6.42
    scene.camera=bpy.data.objects.new("Study",camera)
    scene.collection.objects.link(scene.camera)
    def shoot(stem,pos):
        scene.camera.location=to_blender(pos)
        point_at(scene.camera,(0,1.37,0))
        scene.render.filepath=str(out/(stem+'.png'))
        bpy.ops.render.render(write_still=True)
    area("Key",(-3,5,5),(.64,.82,1),1100,5.)
    area("Halo",(2,2.4,-3),(1,.076,.23),760,4.1)
    area("Ice",(-4,.7,-1),(.06,.49,1),520,3.4)
    for i,(m,other) in enumerate((('beasts',[0,3]),('flight',[1,2]))):
        for j,pair in enumerate(groups):
            for c in pair:c.hide_render=j not in other
            if j in other:
                for c in pair:
                    for ob in c.objects:ob.location.x+=1.42 if j in [0,2] else -1.42
        shoot(m,(.11,1.87,10))
        shoot(m+'-side',(5.4,3.4,9.))
        for j in other:
            for c in groups[j]:
                for ob in c.objects:ob.location.x+=-1.42 if j in [0,2] else 1.42


groups=[]
for name,builder,shift in [('ice',ice,(-2.84,0,0)),('wraith',wraith,(.055,1.905,0)),
                            ('widow',widow,(0,.02,0)),('overlord',overlord,(2.84,0,0))]:
    groups.append(assemble(name,builder,shift))
# Offsets are for the editable source lineup only.
for i, pair in enumerate(groups):
    if i not in (1,2):continue
    for coll in pair:
        for obj in coll.objects:obj.location.z+=.785 if i==1 else 0.
for area in bpy.context.screen.areas:
    if area.type=='VIEW_3D':
        s=area.spaces.active
        s.region_3d.view_rotation=(.7071068,.7071068,0,0)
        s.region_3d.view_location=(0,0,1.36)
        s.region_3d.view_distance=7.9
        s.overlay.show_overlays=False
        s.shading.color_type='MATERIAL'
bpy.ops.wm.save_as_mainfile(filepath=str(ART/'mutations.blend'),compress=True)
if '--' in sys.argv:
    for coll in groups[1]:
        for ob in coll.objects:ob.location.z-=.785
    preview(Path(sys.argv[sys.argv.index('--')+1]))
