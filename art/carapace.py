"""Export four sets of articulated fittings with blender -b --factory-startup -P art/carapace.py.

The four original monster GLBs supply the bind transforms. All measurements
below are in metres in game coordinates, with Y up and Z toward the viewer.
"""
import json
from math import sin, cos, pi, tau
from pathlib import Path
import sys

import bpy
from mathutils import Vector as V

ART = Path(__file__).resolve().parent
ASSETS = ART.parent / 'assets'
sys.dont_write_bytecode = True
sys.path.insert(0, str(ART))
from ice import Part, collection, finish, materials, path_samples, scene

materials.clear()
DARK = finish('Carapace / Glass ceramic', (.011,.015,.032), .44, .25)
BLUE = finish('Carapace / Folded steel', (.128,.158,.239), .69, .27)
PEARL = finish('Carapace / Porcelain', (.71,.69,.66), .34, .31, ((.66,.59,.57),.15))
COPPER = finish('Carapace / Rose titanium', (.59,.254,.125), .79, .23, ((.39,.104,.033),.2))
GOLD = finish('Carapace / Aurum', (.85,.49,.135), .75, .21, ((.87,.337,.062),.16))
RUBY = finish('Carapace / Laser Breach', (.93,.006,.043), .12,.19, ((1,.009,.046),4.6))
PINK = finish('Carapace / Ultraviolet Breach', (.638,.023,.28), .17,.21, ((.791,.016,.46),3.1))
LIME = finish('Carapace / Acid Breach', (.753,.89,.035),.1,.21, ((.699,1,.025),4.3))
VIOLET = finish('Carapace / Vesper Breach', (.471,.077,.95),.16,.24, ((.42,.009,1),4.7))
PALE = finish('Carapace / Spark Breach', (.992,.727,.62),.11,.16, ((1,.57,.36),4.))
for m in (DARK, COPPER, GOLD, BLUE):
    inputs = materials[m].node_tree.nodes.get('Principled BSDF').inputs
    inputs['Coat Weight'].default_value = .29
    inputs['Coat Roughness'].default_value = .2
X,Y,Z=V((1.,0.,0.)),V((0.,1.,0.)),V((0.,0.,1.))


def gltf(path):
    data=path.read_bytes()
    return json.loads(data[20:20+int.from_bytes(data[12:16], 'little')])


def convert(v):
    return V((v[0], -v[2], v[1]))


def polar(a, r, d=0):
    return V((r*cos(a),r*sin(a),d))


class Inlay(Part):
    """Closed bevelled plates, conductors and annular sections."""
    def __init__(self,name):
        super().__init__(name)
        self.rounded=set()

    def mount(self,group,loc):
        self.pivot=loc
        self.vertices=[convert(v)-loc for v in self.vertices]
        self.build(group)
        obj=group.objects[self.name]
        for i in self.rounded:
            obj.data.polygons[i].use_smooth=True
        return obj

    def shell(self, material, points, depth=.021, bevel=.004, top=None):
        pts=list(map(V,points))
        if sum(pts[i-1].x*p.y-pts[i-1].y*p.x for i,p in enumerate(pts))<0:
            pts.reverse()
        mid=sum(pts,V())/len(pts)
        rings=[]
        for s,h in ((.96,-depth),(1,0),(.82,bevel)):
            rings.append(self.verts([mid.lerp(p,s)+Z*h for p in pts]))
            if len(rings)>1:
                self.connect(rings[-2],rings[-1],material)
        self.face(rings[0][::-1],DARK if material in (BLUE,PEARL) else material)
        self.face(rings[-1],material if top is None else top)

    def thread(self,m,path,r,sides=4):
        start=len(self.faces)
        self.sweep(m,[(*p,r) for p in path],sides)
        self.rounded.update(range(start+1,len(self.faces)-1))

    def cable(self,path,r,clamps=7,accent=COPPER):
        pts=[V(p) for p in path_samples(path,4)]
        self.thread(DARK,pts,r,7)
        for i in range(clamps):
            p=pts[1+int((len(pts)-3)*(i+.5)/clamps)]
            a=pts.index(p)
            normal=(pts[a+1]-pts[a-1]).normalized()
            self.thread(accent if i in (0,clamps-1) else BLUE,[p-normal*r*.31,p+normal*r*.31],r*1.18,6)

    def rim(self,c,r,m,w,arc=tau,a=0,n=24):
        self.thread(m,[V(c)+polar(a+i*arc/n,r) for i in range(n+1)],w,5)

    def disk(self,c,r,m,n=10):
        c=V(c)
        self.sweep(m,[(*(c-Z*r*.43),r),(*c,r),(*(c+Z*r*.16),r*.78)],n)

    def optic(self,c,r,lamp=RUBY,trim=COPPER):
        c=V(c)
        self.disk(c,r,DARK)
        self.disk(c+Z*r*.26,r*.77,trim)
        self.disk(c+Z*r*.45,r*.64,DARK)
        self.disk(c+Z*r*.55,r*.48,lamp)
        self.disk(c+Z*r*.65,r*.23,DARK,7)
        self.disk(c+V((-.14,.175,.79))*r,r*.116,PALE,6)

    def arc(self,c,r0,r1,a,span,h,mat,segments=5,skew=0):
        c=V(c)
        last=None
        for i in range(segments+1):
            t=a+i*span/segments
            ring=self.verts([c+polar(t+angle,r,d) for r,angle,d in
                             ((r0,0,0),(r1,skew,0),(r1,skew,-h),(r0,0,-h))])
            if last:
                self.connect(last,ring,mat)
            else:
                self.face(ring[::-1],mat)
            last=ring
        self.face(last,mat)

    def rotor(self,r,accent,lamp,teeth):
        for i in range(teeth):
            a=tau*i/teeth
            self.arc(V(),r*.77,r,a,.80*tau/teeth,.066*r,accent,5,.09)
            self.arc(Z*(.014*r),r*.865,r*.96,a+.08,.53*tau/teeth,.05*r,DARK,4,.09)
            self.arc(Z*(.026*r),r*.83,r*.872,a+.12,.3*tau/teeth,.02*r,lamp,4)
            k=a+.14
            self.shell(accent,[polar(k,r*.75),polar(k+.15,r*.77),polar(k+.07,r*.52)],.041*r,.02*r)
        self.rim(V(),r*.69,accent,r*.024,n=32)
        self.rim(V(),r*.66,lamp,r*.013,n=32)

    def ribbon(self,a,b,c,w,mat,lamp):
        points=[V(v) for v in (a,b,c)]
        s=(points[-1]-points[0]).cross(Z).normalized()
        outline=[points[0]-s*w*.66,points[1]-s*w,points[2]-s*w*.11,points[2]+s*w*.12,
                 points[1]+s*w*.41,points[0]+s*w*.58]
        self.shell(mat,outline,w*.38,w*.152)
        self.thread(lamp,[points[0].lerp(points[1],.21)+Z*w*.22,
                          points[1]+Z*w*.22,points[1].lerp(points[2],.70)+Z*w*.20],w*.104)


def ice_kit():
    head=Inlay('IceHead')
    heart=Inlay('IceBody')
    rotor=Inlay('CarapaceRotor')
    arms=[]
    for s in (1,-1):
        head.mirror=heart.mirror=s
        # Articulated jaw clearance is below the small cheek sensors.
        head.shell(DARK,[(.058,1.903,.601),(.092,2.006,.585),(.167,2.089,.434),
                         (.201,1.999,.48),(.189,1.931,.552),(.133,1.926,.574)],.029,.015,BLUE)
        head.shell(COPPER,[(.087,1.931,.612),(.093,1.987,.604),(.17,2.048,.509),
                           (.148,1.962,.567)],.011,.003)
        head.thread(DARK,[(.021,1.936,.601),(.044,1.991,.585),(.037,2.064,.529)],.005)
        head.thread(COPPER,[(.028,1.936,.599),(.049,1.992,.586),(.044,2.061,.534)],.0026)
        head.thread(RUBY,[(.02,1.875,.599),(.119,1.92,.576),(.208,1.925,.528)],.0043)
        head.shell(BLUE,[(.101,1.774,.579),(.169,1.831,.535),(.208,1.86,.499),
                         (.189,1.789,.531),(.112,1.705,.581)],.016,.006,DARK)
        head.optic((.188,1.857,.521),.032)
        head.optic((.169,1.806,.557),.016)
        for i in range(3):
            x=.096+.014*i
            head.thread(COPPER,[(x,1.732+.014*i,.581),(x+.015,1.753+.014*i,.578)],.0026)
        head.cable([(.172,1.922,.484),(.244,1.894,.329),(.251,1.752,.179),
                    (.189,1.613,.074),(.158,1.693,-.019)],.022 if s==1 else .017,9)
        head.thread(RUBY,[(.155,1.933,.484),(.249,1.912,.346),
                          (.268,1.748,.168),(.197,1.61,.081)],.0045)
        for j in range(3):
            head.ribbon((.179,1.958-j*.068,.387),(.263,2.005-j*.082,.337),
                        (.344+.035*j,2.08-j*.103,.248),.037,BLUE,COPPER)
        # Three nested banks of lamellar armor around the existing exposed sternum.
        for j in range(3):
            dx=.03*j
            y=1.241+.093*j
            d=.236+.036*j
            heart.shell(BLUE,[(.085,y,d+.035),(.166+dx,y+.029,d+.051),(.284+dx,y+.117,d-.012),
                              (.292+dx,y+.082,d-.019),(.191+dx,y-.012,d+.036),
                              (.117,y-.047,d+.026)],.022,.006,DARK)
            heart.thread(COPPER,[(.121,y-.029,d+.036),(.196+dx,y,d+.047),
                                 (.251+dx,y+.052,d+.013)],.006)
            heart.thread(RUBY,[(.132,y-.01,d+.048),(.16+dx,y-.004,d+.056)],.0045)
        heart.cable([(.149,1.408,.287),(.247,1.226,.168),(.212,1.069,.104),
                     (.263,.946,.063)],.019,8)
        sleeve=Inlay('IceArm'+('L' if s>0 else 'R'))
        sleeve.mirror=s
        sleeve.shell(BLUE,[(.359,1.701,.218),(.454,1.864,.19),(.571,1.948,.103),
                           (.728,1.834,.085),(.675,1.759,.167),(.567,1.788,.255)],.049,.023,DARK)
        sleeve.thread(COPPER,[(.402,1.759,.239),(.494,1.874,.217),
                              (.575,1.916,.146),(.704,1.831,.119)],.011)
        for j in range(3):
            sleeve.ribbon((.591+j*.019,1.746-j*.091,.248-j*.04),
                          (.702+j*.031,1.714-j*.092,.203-j*.031),
                          (.802+j*.012,1.615-j*.089,.081-j*.017),
                          .065,BLUE if j else PEARL,RUBY if j==1 else COPPER)
        sleeve.optic((.542,1.739,.261),.087 if s>0 else .053)
        if s>0:
            sleeve.cable([(.54,1.71,.22),(.693,1.616,.168),(.766,1.438,.045),(.708,1.257,-.017)],.028,10)
        arms.append(sleeve)
    head.mirror=heart.mirror=1
    head.shell(DARK,[(0,2.119,.515),(.038,2.011,.588),(.021,1.953,.61),
                     (0,1.922,.619),(-.021,1.953,.61),(-.038,2.011,.588)],.011,.006)
    head.optic((0,1.99,.611),.037,RUBY,COPPER)
    pivot=V((0,1.44,.369))
    heart.rim(pivot,.144,DARK,.015,n=32)
    heart.rim(pivot+Z*.012,.159,COPPER,.005,n=32)
    for i in range(30):
        a=i*tau/30
        heart.thread(RUBY if i%5==0 else BLUE,[pivot+polar(a,.148,.011),pivot+polar(a,.167,.011)],.0046)
    rotor.rotor(.132,BLUE,RUBY,7)
    return [head,heart,*arms],rotor,heart,pivot+Z*.026


def wraith_kit():
    body=Inlay('IceEye')
    halo=Inlay('IceHalo')
    rotor=Inlay('CarapaceRotor')
    kit=[body,halo]
    # The free-moving aperture is coaxial with the Wraith's swivel lens.
    c=V((0,0,.239))
    body.rim(c,.209,DARK,.019,n=32)
    body.rim(c+Z*.012,.229,COPPER,.005,n=32)
    rotor.rotor(.213,PEARL,PINK,9)
    for i in range(9):
        a=tau*i/9
        body.arc(c,.224,.269,a,.56,.016,BLUE,5,.083)
        body.arc(c+Z*.009,.23,.26,a+.068,.37,.012,DARK,5,.082)
        body.arc(c+Z*.013,.236,.25,a+.181,.195,.005,RUBY,3)
        halo.arc(-Z*.124,.496,.531,a+.065,.49,.029,BLUE,5,-.18)
        halo.arc(-Z*.108,.513,.52,a+.064,.47,.018,PINK,5,-.04)
        halo.shell(COPPER,[polar(a,.42,-.089),polar(a+.09,.51,-.101),
                           polar(a,.582,-.146),polar(a-.083,.518,-.117)],.023,.008)
    for s in (1,-1):
        body.mirror=s
        body.cable([(.147,-.186,.204),(.26,-.231,.124),(.299,-.157,.091),
                    (.27,.08,.117)],.023,6)
        body.optic((.241,.018,.211),.049,PINK,PEARL)
        wing=Inlay('IceTip'+('L' if s>0 else 'R'))
        wing.mirror=s
        for i in range(5):
            base=V((.497+.033*i,.208-.083*i,.012))
            elbow=V((.774+.072*sin(i*.87),.399-.189*i,.03-.019*i))
            tip=V((1.097+.17*sin(i*.91),.769-.321*i,-.16-.032*i))
            wing.ribbon(base,elbow,tip,.069 if i==0 else .049,PEARL if i in [0,4] else BLUE,PINK)
            wing.thread(COPPER,[base+Z*.041,elbow+Z*.019,tip+Z*.011],.008)
            wing.shell(BLUE,[elbow+V((.045,.04,.01)),tip,
                             tip+V((.078,.031,-.013)),elbow+V((.017,.071,0))],.025,.013,DARK)
            for j in range(3):
                k=elbow.lerp(tip,.18+.186*j)+Z*.03
                wing.thread(RUBY,[k,k+V((.018,-.023,-.007))],.004)
        wing.optic((.624,.086,.102),.085,PINK,BLUE)
        wing.cable([(.564,.049,.055),(.661,-.104,.029),(.727,-.113,.023),(.789,-.077,.022)],.022)
        kit.append(wing)
        tail=Inlay('IceTendril'+('L' if s>0 else 'R'))
        tail.mirror=s
        tail.cable([(.103,-.164,.088),(.169,-.341,.127),(.233,-.5,.025),
                    (.273,-.66,-.077),(.263,-.893,-.114)],.017,9)
        for k in range(4):
            u=k*.123
            tail.ribbon((.126+u*.38,-.282-u,.101-u*.46),
                       (.221+u*.37,-.375-u,.134-u*.48),(.187+u*.31,-.521-u,.107-u*.57),.038,BLUE,PINK)
        kit.append(tail)
    return kit,rotor,body,c+Z*.033


def widow_kit():
    head=Inlay('IceHead')
    sac=Inlay('IceBody')
    rotor=Inlay('CarapaceRotor')
    pivot=V((0,.993,.668))
    rotor.rotor(.128,GOLD,LIME,8)
    kit=[head,sac]
    for s in (1,-1):
        head.mirror=sac.mirror=s
        # Compound eyes mirror the shape of the vulnerable central receptor.
        for j,(x,y,z,r) in enumerate([(.16,1.054,.624,.057),(.208,.97,.566,.043),
                                    (.115,1.132,.609,.037),(.225,1.12,.523,.022)]):
            head.optic((x,y,z),r,LIME if j!=2 else PALE,GOLD)
        head.ribbon((.071,1.144,.617),(.151,1.226,.465),(.248,1.296,.243),.047,GOLD,LIME)
        head.cable([(.132,.923,.595),(.24,.872,.52),(.228,.757,.453),(.154,.694,.455)],.018)
        for j in range(4):
            h=1.078-j*.071
            head.ribbon((.209,h,.5),(.319,h+.071,.459),(.461-j*.016,h+.136,.261),.053,BLUE,LIME)
        for j in range(5):
            y=.90+j*.043
            z=-.07-j*.121
            sac.ribbon((.062,y+.12,z),(.34,y+.136,z-.046),
                       (.507,y-.069,z-.091),.098,BLUE if j%2 else PEARL,GOLD)
            sac.thread(LIME,[(.137,y+.126,z+.033),(.29,y+.16,z+.003),
                             (.394,y+.119,z-.021)],.009)
        sac.cable([(.211,.746,.171),(.42,.725,-.064),(.459,.764,-.43),(.292,.821,-.692)],.029,12)
        for k in range(2):
            name='IceKnee'+('Front' if k==0 else 'Rear')+('L' if s>0 else 'R')
            knee=Inlay(name)
            knee.mirror=s
            c=V((.69,1.112,.49)) if not k else V((.87,1.036,-.374))
            knee.optic(c,.096,LIME,GOLD)
            for j in range(3):
                b=c+V((.015+j*.077,-.049-j*.119,.031*j if not k else -.038*j))
                knee.ribbon(b,b+V((.107,-.033,.009)),b+V((.172,-.161,.008)),.066,
                            BLUE if j!=1 else DARK,LIME)
            kit.append(knee)
    return kit,rotor,head,pivot+Z*.014


def overlord_kit():
    head=Inlay('IceHead')
    heart=Inlay('IceBody')
    crown=Inlay('IceCrown')
    rotor=Inlay('CarapaceRotor')
    core=V((0,1.548,-.275))
    # A second, counter-rotating astrolabe outside the original gilded crown.
    for i in range(12):
        a=tau*i/12
        rotor.arc(V(),1.148,1.194,a,.433,.022,GOLD,6,.08)
        rotor.arc(Z*.018,1.162,1.179,a+.085,.269,.009,VIOLET,5)
        rotor.shell(GOLD,[polar(a,1.06),polar(a-.081,1.186),polar(a+.03,1.36),
                          polar(a+.046,1.156)],.019,.01,DARK)
        rotor.rim(polar(a,1.177,.023),.052,GOLD,.009,n=10)
        rotor.disk(polar(a,1.177,.026),.021,RUBY,7)
        crown.arc(core+Z*.098,.966,1.021,a,.46,.025,BLUE,4,-.16)
        crown.arc(core+Z*.106,.983,.995,a+.065,.24,.022,VIOLET,4)
    for s in (1,-1):
        head.mirror=heart.mirror=s
        head.ribbon((.03,1.906,.626),(.131,1.975,.607),(.238,2.181,.385),.048,GOLD,VIOLET)
        head.ribbon((.143,1.775,.594),(.219,1.706,.535),(.199,1.498,.552),.047,GOLD,RUBY)
        for i in range(3):
            head.optic((.184+.036*i,1.934+.051*i,.549-.051*i),.034-i*.005,VIOLET,GOLD)
        head.cable([(.204,1.94,.454),(.295,1.929,.272),(.261,1.766,.184),
                    (.217,1.722,.006)],.024,9,GOLD)
        for i in range(3):
            z=.389-.018*i
            h=1.37+.083*i
            heart.ribbon((.173,h,z),(.338,h+.064,z-.046),
                         (.473,h+.22,z-.209),.058,GOLD,VIOLET)
            heart.optic((.221,h+.028,z+.007),.025,VIOLET,GOLD)
        for i in range(3):
            start=V((.129,.995,.174))+V((i*.073,i*.041,0))
            heart.cable([start,start+V((.076,-.181,.024)),start+V((.161,-.194,-.022)),
                         start+V((.211,.018,-.132))],.014,5,GOLD)
    return [head,heart,crown],rotor,crown,core-Z*.066


def assemble(name,make,offset):
    src=ASSETS/(name+'.glb')
    nodes={m['name']:m for m in gltf(src)['nodes']}
    bpy.ops.import_scene.gltf(filepath=str(src))
    original=collection(name.capitalize()+' | Bind pose')
    bind={}
    for obj in list(bpy.context.selected_objects):
        bind[obj.name]=obj.location.copy()
        for g in list(obj.users_collection):
            g.objects.unlink(obj)
        original.objects.link(obj)
        obj.name=name+' / base / '+obj.name
    kit=collection(name.capitalize()+' | Carapace')
    panels,rotor,parent,c=make()
    for part in panels:
        part.mount(kit,bind[part.name])
    gyroscope=rotor.mount(kit,V())
    gyroscope.parent=kit.objects[parent.name]
    gyroscope.location=convert(c)-gyroscope.parent.location
    bpy.ops.object.select_all(action='DESELECT')
    total=0
    for obj in kit.objects:
        obj.select_set(True)
        obj.data.calc_loop_triangles()
        total+=len(obj.data.loop_triangles)
    assert total<15000
    assert max(abs(value) for value in gyroscope.data.vertices[0].co) < 1.45
    assert abs(gyroscope.location.z+gyroscope.parent.location.z-c.y)<1.e-5
    print('Exporting',name,len(panels),'joints',total,'triangles',flush=True)
    path=ASSETS/('carapace_'+name+'.glb')
    bpy.ops.export_scene.gltf(filepath=str(path),use_selection=True,export_format='GLB',
          export_yup=True,export_lights=False,export_cameras=False,export_animations=False,
          export_texcoords=False,export_vertex_color='NONE')
    data=gltf(path)
    assert {n['name'] for n in data['nodes']}=={part.name for part in [*panels,rotor]}
    for n in data['nodes']:
        if n['name']!=rotor.name:
            assert n.get('translation')==nodes[n['name']].get('translation'),n
        assert 'rotation' not in n and 'scale' not in n,n
    for obj in kit.objects:
        obj.name=name+' / armor / '+obj.name
    for obj in [*kit.objects,*original.objects]:
        if obj.parent is None:
            obj.location+=convert(offset)
    return original,kit


def make_source():
    for name,builder,location in [('ice',ice_kit,(-4.35,0,0)),('wraith',wraith_kit,(-1.45,1.22,0)),
                                  ('widow',widow_kit,(1.45,.03,0)),('overlord',overlord_kit,(4.35,0,0))]:
        assemble(name,builder,location)
    for screen in bpy.data.screens:
        for area in screen.areas:
            for space in area.spaces:
                if space.type=='FILE_BROWSER' and space.params:
                    space.params.directory=b'//'+b' '*96
                    space.params.directory=b'//'
                if space.type=='VIEW_3D':
                    space.region_3d.view_rotation=(.7071068,.7071068,0,0)
                    space.region_3d.view_location=(0,0,1.4)
                    space.region_3d.view_distance=8.8
                    space.overlay.show_overlays=False
                    space.shading.color_type='MATERIAL'
    scene.render.filepath='//renders/'
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/'carapace.blend'),compress=True)


if __name__=='__main__':
    make_source()
