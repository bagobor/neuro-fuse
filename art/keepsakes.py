"""Build Ada's keepsakes. Run blender -b -P art/keepsakes.py.

Set KEEPSAKE_PREVIEW to a directory for front-view PNGs. All coordinates
below use the game axes, with +Z towards the viewer and +Y up.
"""

from math import cos, sin, pi, tau, radians, exp
from pathlib import Path
from random import Random
import os

import bpy
from mathutils import Matrix, Vector

ART = Path(__file__).resolve().parent
ASSETS = ART.parent/'assets'
ASSETS.mkdir(exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.filepaths.save_version = 0
scene = bpy.context.scene


def rgb(code):
    return tuple((int(code[j:j+2],16)/255)**2.2 for j in (0,2,4))


def paint(name, color, metal=.07, rough=.44, glow=.0, coat=0, tinted=False):
    mat = bpy.data.materials.new(name)
    if not mat.node_tree:
        mat.use_nodes=True
    shader = mat.node_tree.nodes.get('Principled BSDF')
    shader.inputs['Base Color'].default_value = (*rgb(color),1)
    shader.inputs['Metallic'].default_value = metal
    shader.inputs['Roughness'].default_value = rough
    shader.inputs['Coat Weight'].default_value = coat
    shader.inputs['Coat Roughness'].default_value = .19
    shader.inputs['Emission Color'].default_value = (*rgb(color),1)
    shader.inputs['Emission Strength'].default_value = glow
    mat.diffuse_color = (*rgb(color),1)
    if tinted:
        data = mat.node_tree.nodes.new('ShaderNodeVertexColor')
        data.layer_name='Pigment'
        mat.node_tree.links.new(data.outputs['Color'],shader.inputs['Base Color'])
    return mat


def mix(a,b,t):
    t=max(0,min(t,1))
    return tuple(x+(y-x)*t for x,y in zip(a,b))


class Model:
    def __init__(self):
        self.positions=[]
        self.colors=[]
        self.faces=[]
        self.smooth=[]
        self.finishes=[]
        self.frame=Matrix.Identity(4)

    def add(self,mat,points,polys,smooth=False,tints=None):
        offset=len(self.positions)
        pts=[self.frame @ Vector(p) for p in points]
        self.positions.extend(pts)
        self.colors.extend(tints if tints is not None else [(1,1,1)]*len(pts))
        for f in polys:
            self.faces.append(tuple(i+offset for i in f))
            self.finishes.append(mat)
            self.smooth.append(smooth)

    def skin(self,mat,rings,caps=False,smooth=True,closed=False):
        count=len(rings)
        n=len(rings[0])
        faces=[]
        if caps:
            faces.extend([tuple(reversed(range(n))),tuple(range((count-1)*n,count*n))])
        for row in range(count if closed else count-1):
            a=row*n
            b=((row+1)%count)*n
            for i in range(n):
                j=(i+1)%n
                faces.append((a+i,a+j,b+j,b+i))
        self.add(mat,[v for ring in rings for v in ring],faces,smooth)

    def cord(self,mat,points,radius,n=7,closed=False):
        path=[Vector(p) for p in points]
        rings=[]
        guide=Vector((0,0,1))
        for j,p in enumerate(path):
            before=path[j-1] if closed or j else path[0]
            after=path[(j+1)%len(path)] if closed or j+1<len(path) else path[-1]
            axis=(after-before).normalized()
            if abs(guide.dot(axis))>.98:
                guide=Vector((1,0,0))
            cross=axis.cross(guide).normalized()
            guide=cross.cross(axis).normalized()
            r=radius(j/(len(path)-1)) if callable(radius) else radius
            rings.append([p+r*(cos(i*tau/n)*guide+sin(i*tau/n)*cross) for i in range(n)])
        self.skin(mat,rings,not closed,True,closed)

    def bead(self,mat,xyz,rad,n=10,rows=7):
        x,y,z=xyz
        rx,ry,rz=rad
        rings=[]
        for j in range(rows):
            a=pi*.98*(j/(rows-1)-.5)
            rings.append([(x+rx*cos(a)*cos(tau*i/n),y+ry*cos(a)*sin(tau*i/n),
                           z+rz*sin(a)) for i in range(n)])
        self.skin(mat,rings,True,True)

    def flat(self,mat,points,z):
        self.add(mat,[(x,y,z) for x,y in points],[tuple(range(len(points)))])

    def rect(self,mat,x,y,w,h,z):
        self.flat(mat,[(x-w*.5,y-h*.5),(x+w*.5,y-h*.5),(x+w*.5,y+h*.5),
                       (x-w*.5,y+h*.5)],z)

    def save(self,name,title):
        # Normalise around the actual silhouette, including the frayed cord ends.
        bottom=Vector(min(v[i] for v in self.positions) for i in range(3))
        top=Vector(max(v[i] for v in self.positions) for i in range(3))
        scale=1.65/max(top-bottom)
        middle=(top+bottom)*.5
        mesh=bpy.data.meshes.new(title)
        mesh.from_pydata([(x,-z,y) for x,y,z in [(v-middle)*scale for v in self.positions]],
                         [],self.faces)
        if any(c!=(1,1,1) for c in self.colors):
            col=mesh.color_attributes.new('Pigment','FLOAT_COLOR','POINT')
            col.data.foreach_set('color',[val for c in self.colors for val in (*c,1)])
        palette=list(dict.fromkeys(self.finishes))
        for mat in palette:
            mesh.materials.append(mat)
        slots={mat:i for i,mat in enumerate(palette)}
        mesh.polygons.foreach_set('material_index',[slots[m] for m in self.finishes])
        mesh.polygons.foreach_set('use_smooth',self.smooth)
        if mesh.validate(verbose=True):
            raise RuntimeError('Invalid geometry in '+name)
        mesh.update()
        obj=bpy.data.objects.new(title,mesh)
        scene.collection.objects.link(obj)
        bpy.ops.object.select_all(action='DESELECT')
        obj.select_set(True)
        bpy.context.view_layer.objects.active=obj
        bpy.ops.export_scene.gltf(filepath=str(ASSETS/(name+'.glb')),use_selection=True,
                                 export_format='GLB',export_yup=True,export_animations=False,
                                 export_lights=False,export_cameras=False,export_texcoords=False,
                                 export_vertex_color='MATERIAL')
        print(name,'extents',tuple(round(v,5) for v in (top-bottom)*scale))
        return obj


def shell():
    m=Model()
    rng=Random(22)
    pearl=paint('Shell • nacre','FFFFFF',.17,.29,.03,.21,True)
    cream=paint('Shell • lip','FFEDC9',.2,.32,.09,.22)
    tide=paint('Shell • trapped light','60F5FF',.08,.31,1.65)
    pink=paint('Shell • hinge','EF9384',.12,.36,.085)
    sand=[paint('Sand • quartz','FFD69D',.34,.36,.06),
          paint('Sand • ochre','BD7740',.55,.42,.12),
          paint('Sand • mica','FFF4DF',.34,.23,.19)]
    ivory,blush,coral,plum = [rgb(s) for s in ('FFF2D5','FFB495','E56768','9E4264')]

    def profile(u,t):
        a=u*1.51 + .013*sin(4*t)*u
        phase=8.5*tau*u+.09*sin(u*13+t*4)+.15*sin(7*u)
        rib=.5+.5*cos(phase)
        lip=.019*cos(phase)+.006*sin(phase*2)+.005*sin(u*17)
        x=.829*sin(a)*t**.94 + t**4*lip*sin(a)
        y=-.712+(.567+.888*cos(a))*t+lip*t**4*cos(a)
        y+=.014*sin(5*u)*t
        z=.249*sin(pi*t)**.83*(1-.865*u*u)
        z+=(.016+.054*abs(sin(t*2.1)))*t**.34*pow(rib,.84)
        z+=.008*sin(phase*2)*t**1.45+.003*sin(u*17+t*40)
        z+=.0027*sin(175*t+rib*.4+2*u)+.0016*sin(t*96+3*u)
        return (x,y,z),rib

    # Closely spaced pigment bands and small variations in the radial ridges.
    n=204
    rows=78
    front=[]
    colors=[]
    polys=[]
    for j in range(rows+1):
        t=.018+.982*j/rows
        for i in range(n+1):
            u=2*i/n-1
            p,rib=profile(u,t)
            front.append(p)
            growth=.5+.5*sin(43*t+u*2.6+.48*sin(7*u)+.7*rib)
            band=.36+.22*cos(u*9-2*t)+.2*sin(t*14+1.5*u)
            shade=mix(ivory,blush,.18+.89*band+.14*growth+.23*(1-t))
            shade=mix(shade,coral,(1-rib)*(.29+.56*band)+.11*growth)
            shade=mix(shade,plum,.38*(1-rib)**2*(1-t))
            shade=mix(shade,ivory,.31*rib**2+.58*exp(-((t-.907)/.04)**2))
            shade=mix(shade,coral,.34*exp(-((t-.865)/.019)**2))
            shade=mix(shade,ivory,.69*max(0,(t-.94)/.06))
            colors.append(shade)
            if i<n and j<rows:
                a=j*(n+1)+i
                polys.append((a,a+1,a+n+2,a+n+1))
    m.add(pearl,front,polys,True,colors)
    back=[(x,y,z-.049-.014*cos(x*17)) for x,y,z in front]
    m.add(pearl,back,[p[::-1] for p in polys],True,[mix(c,ivory,.65) for c in colors])
    edge=[*range(n), *[(j+1)*(n+1)-1 for j in range(rows)],
          *range(len(front)-1,len(front)-1-n,-1), *[j*(n+1) for j in range(rows,0,-1)]]
    m.skin(cream,[[back[i] for i in edge],[front[i] for i in edge]],False)
    rim=[profile(i*2/n-1,1)[0] for i in range(n+1)]
    m.cord(cream,rim,.013,8)
    m.cord(tide,[(x,y+.002,z+.01) for x,y,z in rim],.0068,7)
    for i in (-1,1):
        side=[profile(i,j/45)[0] for j in range(1,46)]
        m.cord(cream,side,.009)
        m.cord(tide,[(x,y,z+.009) for x,y,z in side],lambda t:.005*t**.35)
        # Fluted ears on either side of the umbo.
        path=[(.012,-.704),(.302,-.709),(.328,-.68),(.267,-.596),
              (.193,-.476),(.052,-.441)]
        if i<0:
            path=path[::-1]
        m.skin(pink,[[(i*x,y,z) for x,y in path] for z in (-.08,-.016)],True,False)
        for k in range(6):
            m.cord(cream if k%3 else pink,[(i*.055,-.48,-.006),
                   (i*(.064+.023*k),-.588,.005),(i*(.069+.047*k),-.697,-.012)],
                   lambda t:.004+.009*t,7)
    m.bead(pink,(0,-.696,.01),(.102,.067,.058),22,10)
    m.bead(cream,(0,-.719,.026),(.069,.049,.048),22,10)
    for i in range(92):
        u=rng.uniform(-.99,.99)
        t=rng.uniform(.08,.38) if i<39 else rng.uniform(.28,.99)
        p,_=profile(u,t)
        size=rng.uniform(.0028,.0097)
        m.bead(sand[i%3],p,(size,1.21*size,.8*size),6,4)
    return m.save('shell','The tide')


FONTS={}


def lettering(m,mat,text,font,x,y,z,width,height,angle=0):
    if font not in FONTS:
        face=Path('/System/Library/Fonts/Supplemental')/(font+'.ttf')
        if not face.exists():
            alternate='DejaVuSansMono' if 'Courier' in font else 'DejaVuSans-Bold'
            face=Path('/usr/share/fonts/truetype/dejavu')/(alternate+'.ttf')
        FONTS[font]=bpy.data.fonts.load(str(face)) if face.exists() else bpy.data.fonts['Bfont']
    curve=bpy.data.curves.new('Stamp',type='FONT')
    curve.body=text
    curve.font=FONTS[font]
    curve.resolution_u=5 if height>.13 else 3
    curve.fill_mode='FRONT'
    obj=bpy.data.objects.new('Stamp',curve)
    scene.collection.objects.link(obj)
    data=obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    mesh=data.to_mesh()
    xs=[v.co.x for v in mesh.vertices]
    ys=[v.co.y for v in mesh.vertices]
    l,r,b,t=min(xs),max(xs),min(ys),max(ys)
    points=[]
    for v in mesh.vertices:
        u=width*((v.co.x-l)/(r-l)-.5)
        w=height*((v.co.y-b)/(t-b)-.5)
        points.append((x+u*cos(angle)-w*sin(angle),y+u*sin(angle)+w*cos(angle),z))
    m.add(mat,points,[list(p.vertices) if p.normal.z>0 else list(p.vertices)[::-1]
                      for p in mesh.polygons])
    data.to_mesh_clear()
    bpy.data.objects.remove(obj,do_unlink=True)
    bpy.data.curves.remove(curve)


def ticket():
    m=Model()
    rng=Random(9)
    paper=paint('Ticket • cotton paper','F8E7C2',0,.81,.18)
    shadow=paint('Ticket • paper edge','A88165',0,.75,.14)
    ink=paint('Ticket • carbon ink','102932',.03,.46,.025)
    black=paint('Ticket • thermal print','19191B',0,.78,0)
    teal=paint('Ticket • aqua ink','159A9C',.14,.46,.21)
    seal=paint('Ticket • stamp','D12223',.02,.63,.24)
    pale=paint('Ticket • watermark','E2CFA9',.14,.65,.15)
    aqua=paint('Ticket • scan strip','53E6DF',.21,.37,.43)
    silver=paint('Ticket • foil','DAFFFF',.68,.21,.48)
    font='DIN Condensed Bold'
    label='Arial Bold'
    mono='Courier New Bold'
    # Punch scalloped notches where the coupon tears off.
    cx=.411
    notch=.036
    top=[(cx+notch*cos(j*pi/16), .425-notch*sin(j*pi/16)) for j in range(17)]
    bot=[(x,-y) for x,y in reversed(top)]
    perimeter=[(-.793,-.425),*bot,(.798,-.425),(.825,-.398),(.825,.311),(.711,.425),
               *top,(-.791,.425),(-.825,.391),(-.825,-.392)]
    m.skin(shadow,[[(x,y,z) for x,y in perimeter] for z in (-.014,.011)],True,False)
    m.flat(paper,perimeter,.012)
    m.flat(paper,perimeter[::-1],-.015)
    m.flat(aqua,[(.427,-.387),(.456,-.425),(.798,-.425),(.825,-.398),
                 (.825,.31),(.71,.425),(.456,.425),(.427,.386)],.014)
    for j in range(24):
        m.rect(shadow,cx,(j-11.5)*.031,.008,.018,.015)
    m.rect(teal,-.778,.002,.019,.741,.014)
    m.rect(aqua,-.795,.002,.006,.741,.014)
    for j in range(9):
        m.rect(ink,-.779,-.36+j*.034,.026,.012,.016)
    m.rect(ink,-.195,.216,1.063,.006,.017)
    m.rect(ink,-.195,-.177,1.063,.004,.017)

    # Top rail and a nested aperture seal.
    m.rect(ink,-.674,.312,.108,.113,.014)
    for j in range(3):
        n=24
        r=.041-j*.011
        m.cord(aqua,[(-.674+r*cos(k*tau/n),.312+r*sin(k*tau/n),.017) for k in range(n)],.0026,5,True)
    m.rect(paper,-.674,.312,.014,.037,.019)
    lettering(m,ink,'NEURAL IMAGING',font,-.335,.324,.016,.502,.078)
    lettering(m,ink,'A D M I S S I O N    /    S I N G L E   E N T R Y',mono,
              -.338,.259,.017,.506,.014)
    lettering(m,ink,'NF / 009',label,.219,.332,.017,.221,.041)
    lettering(m,teal,'MEMORY LAB',label,.219,.269,.017,.223,.026)
    # Interlaced security guilloche.
    for k in range(7):
        path=[]
        for j in range(94):
            t=j/93
            y=.019+.087*sin(t*tau*4.5+.28*k)*sin(pi*t)+.009*(k-3)
            path.append((-.739+1.081*t,y,.0145))
        m.cord(pale,path,.0018,4)
    for x in [-.715,.32]:
        for y in [-.144,.18]:
            m.rect(teal,x,y,.035,.003,.016)
            m.rect(teal,x,y,.003,.035,.016)
    # A skewed vermilion overprint with worn double rules.
    m.frame=Matrix.Translation((-.201,.019,0)) @ Matrix.Rotation(radians(4.9),4,'Z')
    lettering(m,seal,'ONE SCAN','Arial Black',0,.002,.022,.796,.146)
    for s in (-1,1):
        for y,t in [(.13,.014),(.112,.004)]:
            m.rect(seal,0,s*y,.929,t,.021)
        m.rect(seal,.459*s,0,.013,.258,.021)
        m.rect(seal,.441*s,0,.004,.226,.021)
        for i in range(42):
            x=rng.uniform(-.45,.45)
            m.rect(paper,x,s*rng.uniform(.11,.136),rng.uniform(.001,.013),
                   rng.uniform(.001,.004),.023)
    for i in range(133):
        m.rect(paper,rng.uniform(-.4,.4),rng.uniform(-.073,.073),
               rng.uniform(.001,.009),rng.uniform(.001,.0035),.023)
    m.frame=Matrix.Identity(4)
    # Machine-readable markings, manual checks and patient identifier.
    x=-.722
    while x<-.214:
        w=rng.choice([.003,.0035,.005,.008,.011])
        m.rect(black,x+w*.5,-.268,w,.106 if rng.random()>.17 else .118,.016)
        x+=w+rng.choice([.003,.003,.005,.008])
    lettering(m,ink,'0  0  9   7  2  0  4   1  1  8  9',mono,-.468,-.359,.018,.462,.016)
    for x,key,value in [(-.086,'SUBJECT','ADA'),(.104,'BAY','04'),(.266,'USE','1/1')]:
        lettering(m,teal,key,label,x,-.233,.017,.019*len(key),.022)
        lettering(m,ink,value,font,x,-.317,.017,.046*len(value),.079)
    for x in [.013,.185]:
        m.rect(ink,x,-.29,.002,.128,.016)

    # Printed foil on the detachable right-hand coupon.
    m.rect(ink,.624,.294,.263,.006,.018)
    lettering(m,ink,'KEEP STUB',label,.596,.344,.017,.203,.03)
    lettering(m,ink,'09',font,.617,.11,.018,.256,.263)
    lettering(m,ink,'NF - 009 - A',mono,.617,-.085,.018,.264,.029)
    m.rect(ink,.619,-.139,.256,.007,.018)
    for i in range(15):
        x=.493+i*.0177
        m.flat(silver if i%3==0 else teal,[(x,-.259),(x+.007,-.259),
                (x+.026,-.19),(x+.019,-.19)],.018)
    lettering(m,ink,'RETURN TO STAFF',label,.622,-.324,.018,.274,.025)
    m.rect(ink,.623,-.372,.27,.003,.018)
    for i in range(10):
        y=-.303+i*.066
        m.rect(teal,.793,y,.015,.039,.017)
    # Keep the back face legible if a cutscene exposes it.
    m.frame=Matrix.Rotation(pi,4,'Y')
    m.rect(ink,0,.248,1.634,.14,.018)
    m.rect(aqua,0,.245,1.62,.008,.02)
    lettering(m,ink,'NF / 009',font,0,-.066,.018,.481,.109)
    lettering(m,teal,'NEURAL IMAGING',label,0,-.214,.018,.469,.033)
    m.frame=Matrix.Identity(4)
    return m.save('ticket','One scan')


def bracelet():
    m=Model()
    cord=[paint('Bracelet • garnet','AA081A',.04,.33,.24,.19),
          paint('Bracelet • lacquer','EB1930',.06,.31,.21,.23),
          paint('Bracelet • oxblood','CC1023',.06,.35,.23,.21)]
    glint=paint('Bracelet • silk glint','FF4C3B',.07,.34,.34,.14)
    gold=paint('Bracelet • brass','FBB96B',.72,.26,.18,.15)
    ceramic=paint('Bracelet • ceramic','FFF4DC',.04,.21,.24,.38)
    print_ink=paint('Bracelet • black inlay','251627',.03,.37,.04,.07)
    brass_edge=paint('Bracelet • catchlight','FFD28E',.51,.23,.46)
    rng=Random(62)

    def center(t):
        return Vector((.764*sin(t),-.503*cos(t)+.017*sin(2*t),.168*cos(t)-.027*sin(t)))

    # A plait follows a figure-eight across the cross section of the bracelet.
    for j in range(3):
        path=[]
        glints=[]
        for k in range(508):
            t=tau*k/508
            a=t*25+j*tau/3
            n=Vector((sin(t),-cos(t),0)).normalized()
            z=Vector((0,0,1))
            q=center(t)+n*(.034*sin(a))+z*(.021*sin(2*a))
            path.append(q)
            glints.append(q+.0215*(cos(t*68+.42*j)*n+sin(t*68+.42*j)*z))
        m.cord(cord[j],path,.0225,8,True)
        m.cord(glint,glints,.0029,4,True)

    def winding(mat,center_x,width,rad,turns,thickness):
        path=[]
        n=turns*18
        for j in range(n+1):
            t=j/n
            a=t*tau*turns
            r=rad*(.93+.07*sin(pi*t))
            path.append((center_x+(t-.5)*width,r*cos(a),r*sin(a)))
        m.cord(mat,path,thickness,7)

    def tie(t,large=False):
        # The winding compresses the plait where it meets each fitting.
        v=center(t)
        slope=.65*t if abs(t)<1 else 0
        m.frame=Matrix.Translation(v) @ Matrix.Rotation(slope,4,'Z')
        m.bead(cord[0],(0,0,0),(.108 if large else .076,.062,.059),16,9)
        winding(cord[1],0,.181 if large else .108,.055,7 if large else 5,.0165)
        if large:
            m.cord(cord[2],[(-.133,.012,.021),(-.08,-.032,.064),(-.016,-.048,.075),
                            (.04,-.049,.073),(.109,-.009,.062),(.128,.046,0)],.015)
        for s in (-1,1):
            x=s*(.117 if large else .081)
            m.cord(gold,[(x-.012,0,0),(x+.012,0,0)],.067,16)
            m.cord(brass_edge,[(x-.003,0,0),(x+.003,0,0)],.068,16)
        m.frame=Matrix.Identity(4)

    tie(pi,True)
    for s in (-1,1):
        tie(.88*s)
        x=.175*s
        # Flattened spacers between the letters.
        m.frame=Matrix.Translation(center(.231*s)) @ Matrix.Rotation(.151*s,4,'Z')
        m.bead(gold,(0,0,0),(.043,.08,.079),16,12)
        winding(brass_edge,0,.029,.079,2,.0054)
        m.frame=Matrix.Identity(4)
        # Knotted free ends with individually stranded tassels.
        end=Vector((.407*s,.737 if s<0 else .636,-.106))
        start=Vector((.048*s,.54,-.139))
        exit=Vector((.171*s,.706 if s<0 else .692,-.064))
        ctrl=Vector((.29*s,.606 if s<0 else .747,-.135))
        path=[]
        for j in range(50):
            t=j/49
            path.append(start*(1-t)**3+exit*3*t*(1-t)**2+ctrl*3*t*t*(1-t)+end*t**3)
        for i in range(2):
            strand=[v+.012*Vector((0,cos(j*.86+pi*i),sin(j*.86+pi*i))) for j,v in enumerate(path)]
            m.cord(cord[1+i],strand,.017,7)
        m.frame=Matrix.Translation(end) @ Matrix.Rotation(-.46 if s>0 else 2.61,4,'Z')
        m.bead(cord[0],(0,0,0),(.057,.054,.055),12,8)
        winding(cord[1],0,.066,.044,3,.0156)
        m.cord(gold,[(.035,0,0),(.081,0,0)],.039,14)
        winding(brass_edge,.058,.019,.037,2,.004)
        for i in range(6):
            y=(i-2.5)*.006
            m.cord(cord[i%3],[(.078,y,.009*sin(i)),(.113,y*1.36,.017*cos(i)),
                    (rng.uniform(.144,.183),y*1.88,rng.uniform(-.027,.027))],
                    lambda t:.0092-.005*t,6)
        m.frame=Matrix.Identity(4)

    # Ceramic letter beads. Rounded shoulders enclose a flat inlaid face.
    for t,letter in zip([-.468,0,.468],'ADA'):
        ang=.622*t+.018
        m.frame=Matrix.Translation(center(t)) @ Matrix.Rotation(ang,4,'Z')
        section=[(.106,-.09),(.128,-.087),(.145,-.077),(.154,-.061),
                 (.16,-.035),(.16,.035),(.154,.061),(.145,.077),
                 (.128,.087),(.108,.09)]
        m.skin(ceramic,[[(r*cos(tau*k/48),r*sin(tau*k/48),z) for k in range(48)]
                        for r,z in section],True)
        lettering(m,print_ink,letter,'Arial Black',0,0,.092,.164 if letter=='A' else .151,.176)
        m.frame=m.frame @ Matrix.Rotation(pi,4,'Y')
        lettering(m,print_ink,letter,'Arial Black',0,0,.092,.164 if letter=='A' else .151,.176)
        m.frame=Matrix.Identity(4)
    return m.save('bracelet','Ada')


def preview(folder,models):
    def aim(obj):
        obj.rotation_euler=(-obj.location).to_track_quat('-Z','Y').to_euler()

    scene.world=bpy.data.worlds.new('Keepsakes')
    scene.world.node_tree.nodes.get("Background").inputs['Color'].default_value=(.014,.02,.047,1)
    for name,pos,color,power,size in [
        ('Window',(-1.7,-2.4,2.3),(1,.923,.836),145,1.73),
        ('Sky',(1.96,-1.55,.78),(.48,.71,1),75,1.28),
        ('Edge',(.3,.78,1.5),(1,.42,.53),102,1.58)]:
        data=bpy.data.lights.new(name,'AREA')
        data.energy=power
        data.size=size
        data.color=color
        ob=bpy.data.objects.new(name,data)
        scene.collection.objects.link(ob)
        ob.location=pos
        aim(ob)
    cam=bpy.data.cameras.new('Archive')
    cam.lens=69
    eye=bpy.data.objects.new('Archive',cam)
    scene.collection.objects.link(eye)
    scene.camera=eye
    scene.render.engine='CYCLES'
    scene.cycles.samples=7
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1060
    scene.render.resolution_y=950
    scene.render.resolution_percentage=100
    for model in models:
        model.location.x=0
        model.hide_render=True
    for model,key,angle in zip(models,['shell','ticket','bracelet'],[-.18,.073,.136]):
        model.hide_render=False
        eye.location=(3.78*sin(angle),-3.78*cos(angle),.23)
        aim(eye)
        scene.render.filepath=str(Path(folder)/(key+'.png'))
        bpy.ops.render.render(write_still=True)
        model.hide_render=True


if __name__=='__main__':
    models=[shell(),ticket(),bracelet()]
    for i,ob in enumerate(models):
        ob.location.x=(i-1)*1.99
    bpy.ops.object.select_all(action='DESELECT')
    for area in bpy.context.screen.areas:
        if area.type=='VIEW_3D':
            space=area.spaces.active
            space.region_3d.view_location=(0,0,0)
            space.region_3d.view_distance=5.23
            space.region_3d.view_rotation=(.7071068,.7071068,0,0)
            space.overlay.show_overlays=False
            space.shading.color_type='MATERIAL'
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/'keepsakes.blend'),compress=True)
    if directory := os.getenv('KEEPSAKE_PREVIEW'):
        preview(directory,models)
