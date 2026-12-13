"""Build Ada's keepsakes with blender -b --factory-startup -P evidence.py."""

from math import pi, tau, sin, cos
from pathlib import Path
from random import Random
import sys

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
from ice import Part, collection, export, finish, scene

rng = Random(14)


def coat(name, base, metal=.14, rough=.38, light=.19):
    return finish(name, base, metal, rough, (base, light))


INK = coat("Case / Carbon", (.009,.012,.021), .17,.53,.04)
GUN = coat("Case / Iron", (.061,.072,.089), .66,.32)
CHROME = coat("Case / Alloy", (.51,.542,.548), .84,.24)
CREAM = coat("Case / Enamel", (.781,.717,.562), .34,.33,.28)
WHITE = coat("Case / Legends", (.968,.951,.792), .09,.43,.55)
PAPER = coat("Waiver / Paper", (.97,.812,.526), .02,.61,.79)
BLUE = coat("Waiver / Ballpoint", (.007,.041,.173), .01,.65,.05)
RED = coat("Case / Lacquer", (.89,.018,.013), .23,.29,.41)
STAMP = coat("Waiver / Stamp", (.649,.009,.006), .03,.54,.14)
YELLOW = coat("Recorder / Taxi", (.958,.433,.014), .34,.32,.38)
TAPE = coat("Recorder / Ferrite", (.141,.049,.017), .57,.37)
GOLD = coat("Case / Brass", (.863,.352,.053), .73,.24)
LAMP = coat("Case / Record", (1,.012,.005), .13,.24,4.7)
CYAN = coat("Case / Diode", (.01,.771,1), .11,.23,2.6)
SPARK = coat("Fault / Arc", (1,.384,.036), .07,.21,8.2)


def pos(x,z,d):
    return (x,-d,z)


class Prop(Part):
    # Local frame is X right, Z up and D toward the camera.
    def panel(self, mat, x,z,d, w,h,t, r=.013, edge=.003, rot=0):
        r = min(w*.495,h*.495,r)
        edge = min(edge,t*.43,r*.82)
        seq = [(d-t*.5,edge),(d-t*.5+edge,0),(d+t*.5-edge,0),(d+t*.5,edge)]
        steps=4
        if t<=.011 or min(w,h)<.022:
            steps=1
            seq=[seq[0],seq[-1]]
        elif min(w,h)<.061:
            steps=2
        prev = None
        for depth, cut in seq:
            ring=[]
            for i, (u,v) in enumerate(((1,1),(-1,1),(-1,-1),(1,-1))):
                for j in range(steps+1):
                    a = (i+j/steps)*pi/2
                    px = (w*.5-r)*u + (r-cut)*cos(a)
                    pz = (h*.5-r)*v + (r-cut)*sin(a)
                    ring.append(pos(x+px*cos(rot)-pz*sin(rot), z+px*sin(rot)+pz*cos(rot),depth))
            nxt=self.verts(ring)
            if prev is None:
                self.face(nxt[::-1], mat)
            else:
                self.connect(prev,nxt,mat)
            prev=nxt
        self.face(prev,mat)

    def disk(self, mat,x,z,d,r,t=.008,sides=28):
        self.sweep(mat,[(*pos(x,z,d-t),r),(*pos(x,z,d),r)],sides)

    def line(self,mat,path,r,n=6):
        self.sweep(mat,[(*pos(x,z,d),r) for x,z,d in path],n)

    def screw(self,x,z,d,scale=1):
        self.disk(INK,x,z,d,.02*scale)
        self.disk(CHROME,x,z,d+.004,.016*scale)
        self.panel(GUN,x,z,d+.005,.023*scale,.005*scale,.003,.002,rot=rng.uniform(-pi,pi))

    def label(self,mat,body,x,z,d,w,h,rot=0,weight=0):
        # Bake Blender's built-in typeface so the GLB needs no font files.
        font=bpy.data.curves.new("Type",type='FONT')
        font.body=body
        font.resolution_u=3
        font.offset=weight
        obj=bpy.data.objects.new("Type",font)
        scene.collection.objects.link(obj)
        bpy.context.view_layer.update()
        geo=bpy.data.meshes.new_from_object(obj.evaluated_get(bpy.context.evaluated_depsgraph_get()))
        pts=[v.co for v in geo.vertices]
        lo,hi=min(v.x for v in pts),max(v.x for v in pts)
        bottom,top=min(v.y for v in pts),max(v.y for v in pts)
        out=[]
        for v in pts:
            u=((v.x-lo)/(hi-lo)-.5)*w
            q=((v.y-bottom)/(top-bottom)-.5)*h
            out.append(pos(x+u*cos(rot)-q*sin(rot),z+u*sin(rot)+q*cos(rot),d))
        ids=self.verts(out)
        for tri in geo.polygons:
            self.face([ids[i] for i in tri.vertices],mat)
        bpy.data.objects.remove(obj,do_unlink=True)
        bpy.data.curves.remove(font)
        bpy.data.meshes.remove(geo)

    def sign(self,x,z,d,w,mat):
        # Continuous cubic strokes, including a loop in the ascender and a long crossbar.
        curves=[
            [(0,.034),(.045,-.023),(.09,.069),(.147,.192),(.178,.255),(.197,.24),(.185,.167),
             (.173,.117),(.137,-.028),(.208,.03)],
            [(.029,.076),(.071,.114),(.207,.109),(.232,.121)],
            [(.283,.097),(.261,.135),(.188,.08),(.209,.035),(.239,-.002),(.291,.083),(.317,.146),
             (.367,.284),(.315,.251),(.292,.112),(.265,-.043),(.316,.055),(.337,.078)],
            [(.397,.102),(.354,.147),(.296,.038),(.352,.037),(.382,.034),(.399,.099),(.411,.11),
             (.381,-.027),(.422,.055),(.507,.104)],
            [(.087,-.018),(.182,-.004),(.296,.013),(.451,.018)]
        ]
        if w<.5:
            curves[1]=[(.021,.09),(.047,.04),(.185,.131),(.23,.143)]
            curves.pop()
        for controls in curves:
            pts=[]
            for i in range(0,len(controls)-1,3):
                a,b,c,e=[Vector(pt) for pt in controls[i:i+4]]
                for k in range(13):
                    t=k/13
                    v=(1-t)**3*a+3*(1-t)**2*t*b+3*(1-t)*t*t*c+t**3*e
                    if w<.5:
                        pts.append((x+w*(v.x-.25+.13*v.y),z+w*(v.y-.098-.107*v.x),d))
                    else:
                        pts.append((x+w*(v.x-.25),z+w*(v.y-.111+.055*v.x),d))
            self.line(mat,pts,.0058*w,5)

    def save(self,stem,offset):
        # Center on the actual silhouette, including switches and frayed wires.
        center=Vector((0,0,0))
        for i in range(3):
            vals=[v[i] for v in self.vertices]
            center[i]=(max(vals)+min(vals))*.5
        self.vertices=[v-center for v in self.vertices]
        group=collection(self.name)
        self.build(group)
        export(group,stem)
        group.objects[0].location.x=offset


def waiver(prop=Prop):
    p=prop("Renewal")
    p.panel(GUN,0,0,-.023,1.193,1.65,.115,.113,.019)
    p.panel(INK,0,0,.031,1.184,1.636,.066,.115,.009)
    p.panel(CHROME,0,0,.064,1.082,1.477,.019,.053,.006)
    p.panel(GUN,0,0,.075,1.063,1.457,.021,.049,.005)
    p.panel(PAPER,0,0,.087,1.022,1.409,.014,.032)
    for s in (-1,1):
        for b in (-1,1):
            p.screw(s*.511,b*.768,.068,.86)
            p.panel(GUN,s*.573,b*.458,.065,.024,.351,.016)
            p.panel(CYAN,s*.573,b*.479,.077,.011,.245,.008)
        p.panel(CHROME,s*.597,.184,.006,.029,.157,.051)
        p.panel(GUN,s*.446,0,-.093,.102,1.39,.049,.038)
        for i in range(8):
            p.panel(INK,s*.446,.281+.047*i,-.118,.067,.018,.008)
    p.disk(GUN,0,.776,.073,.026)
    p.disk(CYAN,0,.776,.083,.012)
    p.panel(CYAN,0,-.775,.076,.215,.012,.006)
    p.panel(GUN,0,0,-.086,.674,1.253,.021,.036)
    p.panel(INK,0,-.362,-.108,.376,.205,.026)
    for i in range(8):
        p.panel(GOLD,(i-3.5)*.04,-.36,-.127,.013,.172,.012)
    p.panel(INK,0,.592,.095,.884,.095,.005,.009)
    p.label(WHITE,"NEURO  /  FUSE",-.226,.592,.1,.341,.039)
    p.label(WHITE,"FORM   09",.295,.592,.1,.22,.034)
    p.label(INK,"RENEWAL",-.125,.408,.1,.615,.119,weight=.009)
    p.label(INK,"WAIVER",-.162,.262,.1,.541,.116,weight=.009)
    for i in range(11):
        p.panel(INK,.248+.016*i,.322,.098,.0035+.003*(i%3),.219,.002,.002)
    p.panel(INK,0,.153,.098,.882,.012,.003)
    p.label(INK,"SUBJECT",-.31,.092,.101,.237,.038,weight=.008)
    p.label(INK,"ADA",.351,.093,.101,.16,.05,weight=.008)
    p.label(INK,"CONSENT TO MEMORY RETENTION",-.053,.007,.1,.752,.035,weight=.008)
    for i in range(4):
        w=[.843,.882,.662,.358][i]
        p.panel(GUN,-.44+w*.5,-.051-.029*i,.098,w,.008,.003)
    p.label(INK,"SIGNATURE",-.329,-.202,.1,.219,.03,weight=.008)
    p.sign(-.164,-.375,.106,1.099,BLUE)
    p.panel(INK,0,-.522,.098,.88,.008,.003)
    p.label(INK,"SUBJECT COPY",-.296,-.594,.1,.286,.031,weight=.007)
    p.panel(INK,.24,-.59,.098,.385,.007,.002)
    x,z,theta=.199,-.204,.213
    for h,w,t in [(.149,.43,.012),(.179,.46,.006)]:
        for s in (-1,1):
            p.panel(STAMP,x-s*h*.5*sin(theta),z+s*h*.5*cos(theta),.103,w,t,.003,.001,rot=theta)
            p.panel(STAMP,x+s*w*.5*cos(theta),z+s*w*.5*sin(theta),.103,t,h,.003,.001,rot=theta)
    p.label(STAMP,"+60 SEC",x,z,.107,.381,.088,theta,.012)
    p.save("waiver",-1.56)


def recorder(prop=Prop):
    p=prop("Tape")
    p.panel(INK,0,-.025,0,1.028,1.492,.412,.136,.034)
    p.panel(YELLOW,0,-.021,-.136,1.034,1.47,.18,.113,.025)
    p.panel(YELLOW,0,-.014,.116,1.046,1.514,.235,.117,.036)
    p.panel(GUN,0,-.019,.239,.927,1.389,.052,.081,.012)
    p.panel(INK,0,-.024,.26,.888,1.347,.034,.067,.009)
    p.panel(YELLOW,0,-.424,.28,.879,.551,.056,.072,.015)
    for s in (-1,1):
        for b in (-1,1):
            p.screw(s*.405,b*.593,.291,.84)
            p.screw(s*.424,b*.607,-.229,.94)
        p.panel(GUN,s*.492,.159,-.01,.106,.637,.186,.036,.01)
        for i in range(10):
            p.panel(INK,s*.544,-.099+i*.053,-.006,.014,.021,.145,.006)
    p.panel(YELLOW,0,.327,.275,.795,.536,.049,.05,.008)
    p.panel(GUN,0,.321,.303,.727,.357,.025,.071,.006)
    p.panel(INK,0,.32,.319,.687,.319,.014,.063,.004)
    p.label(INK,"STEREO",-.227,.536,.307,.21,.035)
    p.label(INK,"MC - 60",.233,.536,.307,.19,.034)
    p.label(INK,"A",-.316,.118,.307,.032,.032)
    for i in range(13):
        p.panel(INK,-.181+.03*i,.119,.305,.007,.035 if i%3==0 else .016,.005)
    p.line(TAPE,[(-.19,.447,.331),(.18,.41,.331)],.008)
    for s in (-1,1):
        x=s*.183
        p.disk(TAPE,x,.319,.338,.138 if s<0 else .102,.013,36)
        for r,d,mat in [(.092,.344,CHROME),(.079,.35,WHITE),(.061,.354,GUN),(.026,.357,INK)]:
            p.disk(mat,x,.319,d,r,.01)
        for j in range(6):
            a=tau*j/6+s*.34
            p.panel(WHITE,x+.041*cos(a),.319+.041*sin(a),.359,.042,.018,.007,.005,rot=a)
        p.disk(CHROME,x,.319,.361,.017)
    p.panel(CHROME,0,-.038,.28,.737,.117,.024,.015)
    p.panel(WHITE,0,-.038,.297,.662,.103,.014,.006,rot=-.04)
    p.sign(-.159,-.034,.308,.361,BLUE)
    p.label(INK,"SIDE  A",.174,-.046,.309,.191,.04,-.04)
    for i in range(8):
        p.panel(INK,-.131,-.27-.041*i,.311,.476,.021,.009,.01)
        p.panel(GUN,-.134,-.269-.041*i,.316,.438,.005,.004,.002)
    p.disk(INK,.244,-.415,.331,.127,.03)
    p.disk(CHROME,.244,-.415,.345,.113,.023)
    p.disk(RED,.244,-.415,.384,.094,.053)
    p.disk(STAMP,.244,-.415,.387,.05)
    p.label(INK,"REC",.246,-.589,.318,.142,.055,weight=.009)
    p.disk(INK,.244,-.229,.321,.036)
    p.disk(LAMP,.244,-.229,.337,.02,.016)
    p.label(INK,"MIC",-.299,-.617,.315,.108,.035,weight=.009)
    for i in range(4):
        x=-.304+i*.202
        p.panel(INK,x,.741,.02,.177,.121,.219,.019,.014)
        p.panel(CHROME if i!=3 else RED,x,.79,.02,.151,.121,.197,.021,.012)
        p.panel(GUN,x,.798,.122,.078,.016,.008)
    p.panel(INK,0,-.269,-.234,.817,.809,.024,.044)
    p.panel(YELLOW,0,-.269,-.251,.79,.774,.021,.039)
    for i in range(6):
        p.panel(GUN,0,.286+.047*i,-.229,.566,.016,.008)
    for i in range(55):
        x=rng.choice([-1,1])*rng.uniform(.371,.423)
        z=rng.uniform(-.607,-.236)
        p.panel(CHROME if i%3 else GUN,x,z,.31,rng.uniform(.008,.041),.003,.002,.001,rot=rng.uniform(-1,1))
    p.save("recorder",0)


def intercom(prop=Prop):
    p=prop("Intercom")
    p.panel(GUN,0,.123,-.066,1.094,1.33,.261,.076,.028)
    p.panel(INK,0,.123,.062,1.06,1.284,.074,.067,.008)
    p.panel(CREAM,0,.129,.14,1.02,1.239,.159,.078,.019)
    p.panel(INK,0,.331,.22,.847,.556,.048,.059,.008)
    p.panel(CHROME,0,.33,.244,.79,.511,.029,.039)
    p.panel(GUN,0,.331,.263,.749,.474,.024,.039)
    for i in range(10):
        z=.143+i*.042
        p.panel(INK,0,z,.276,.681,.028,.011,.011)
        p.panel(CHROME,0,z+.013,.289,.689,.014,.014,.006)
    for s in (-1,1):
        for b in (-1,1):
            p.screw(s*.439,.123+b*.542,.231,1.291)
        p.panel(CHROME,s*.542,.011,-.081,.045,.701,.179,.017)
        for i in range(8):
            p.panel(INK,s*.551,-.214+.068*i,-.077,.056,.027,.103,.005)
    p.label(INK,"VOICE   LINK",-.161,.679,.228,.369,.043,weight=.004)
    p.disk(INK,.292,.682,.231,.032)
    p.disk(LAMP,.292,.682,.25,.017,.014)
    p.panel(GUN,-.214,-.194,.229,.374,.363,.067,.048,.007)
    p.panel(INK,-.214,-.194,.261,.344,.33,.026,.041)
    x,z=-.214,-.194
    p.panel(RED,x,z+.043,.281,.073,.154,.017,.036)
    p.line(RED, [(x+.078*cos(t*pi/18),z+.007-.078*sin(t*pi/18),.283) for t in range(19)],.011)
    for s in (-1,1):
        p.line(RED,[(x+s*.078,z+.007,.283),(x+s*.078,z+.043,.283)],.011)
    p.line(RED,[(x,z-.068,.283),(x,z-.117,.283)],.012)
    p.line(RED,[(x-.049,z-.117,.283),(x+.049,z-.117,.283)],.01)
    p.panel(INK,x,z,.304,.371,.062,.023,.021,rot=-.79)
    p.panel(LAMP,x,z,.319,.35,.022,.017,.011,rot=-.79)
    p.label(INK,"MUTE",.203,-.065,.229,.239,.064,weight=.009)
    p.panel(GUN,.209,-.231,.227,.336,.158,.054,.035)
    p.panel(INK,.209,-.231,.266,.29,.114,.037,.02)
    p.panel(RED,.267,-.231,.307,.143,.136,.072,.017,.011)
    for i in range(4):
        p.panel(STAMP,.229+.026*i,-.231,.349,.012,.101,.011)
    p.panel(INK,0,-.461,.207,.651,.105,.083,.02)
    p.panel(GUN,0,.179,-.211,.743,1.04,.065,.053)
    for i in range(5):
        p.panel(INK,0,.298+.057*i,-.248,.358,.032,.015)
    for i,points in enumerate([
        [(-.239,-.44,.2),(-.25,-.563,.224),(-.307,-.625,.294),(-.442,-.64,.291),(-.486,-.734,.317)],
        [(-.092,-.438,.164),(-.099,-.582,.247),(-.043,-.641,.288),(-.089,-.758,.274),(-.209,-.805,.254)],
        [(.059,-.444,.192),(.038,-.595,.25),(.113,-.66,.266),(.219,-.641,.303),(.294,-.711,.324)],
        [(.213,-.44,.184),(.226,-.528,.113),(.317,-.604,.097),(.444,-.572,.145),(.503,-.645,.159)]
    ]):
        x=points[0][0]
        p.panel(CHROME,x,-.482,.237,.096,.061,.107,.019)
        p.line(RED if i!=1 else INK, points,.027,9)
        start=Vector(points[-1])
        for k in range(4):
            a=k*tau/4
            mid=start+Vector((.023*cos(a),-.022,.018*sin(a)))
            end=start+Vector((.039*cos(a),-.05+.019*sin(a),.021*sin(a)))
            p.line(GOLD,[start,mid,end],.0055)
            if (i+k)%2==0:
                p.line(SPARK,[end,end+Vector((.011*cos(a),-.011,.007))],.006)
        if i in (0,2):
            for k in range(6):
                a=rng.uniform(pi,2*pi)
                delta=Vector((cos(a),sin(a),.26))
                p.line(SPARK,[start+delta*.078,start+delta*rng.uniform(.087,.132)],.0026)
    p.save("intercom",1.56)


def preview(path):
    def point_at(obj):
        obj.rotation_euler=(-obj.location).to_track_quat('-Z','Y').to_euler()

    for name,xyz,rgb,power,size in [
        ('Key',(-3,-4,5),(1,.89,.73),299,3.1),
        ('Edge',(3,1,1.5),(1,.17,.063),181,1.9),
        ('Vault',(-2,1,.6),(.05,.71,1),201,1.5)]:
        data=bpy.data.lights.new(name,'AREA')
        data.energy,data.color,data.shape,data.size=power,rgb,'DISK',size
        obj=bpy.data.objects.new(name,data)
        scene.collection.objects.link(obj)
        obj.location=xyz
        point_at(obj)
    scene.world=bpy.data.worlds.new("Gallery")
    scene.world.node_tree.nodes.get("Background").inputs["Color"].default_value=(.011,.012,.036,1)
    scene.render.engine='CYCLES'
    scene.cycles.samples=4
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1710
    scene.render.resolution_y=823
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG'
    scene.render.filepath=path
    cam=bpy.data.cameras.new("Shot")
    cam.lens=68
    scene.camera=bpy.data.objects.new("Shot",cam)
    scene.collection.objects.link(scene.camera)
    scene.camera.location=(.393,-9.54,.72)
    point_at(scene.camera)
    bpy.ops.render.render(write_still=True)


if __name__ == '__main__':
    waiver()
    recorder()
    intercom()
    for area in bpy.context.screen.areas:
        if area.type=='VIEW_3D':
            space=area.spaces.active
            space.region_3d.view_location=(0,0,0)
            space.region_3d.view_distance=5.047
            space.region_3d.view_rotation=(.7071068,.7071068,0,0)
            space.shading.color_type='MATERIAL'
            space.overlay.show_overlays=False
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/"evidence.blend"),compress=True)
    if "--" in sys.argv:
        preview(sys.argv[sys.argv.index("--")+1])
