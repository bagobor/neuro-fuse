"""Build the overnight admissions lobby in Bevy metres.

Run blender -b -P art/admissions.py from the project root. Set LOBBY_PREVIEW
to a directory for the camera studies. The moving nodes have local pivots.
"""
from math import sin, cos, tau, pi, radians
from pathlib import Path
from random import Random
import os
import sys

import bpy
from mathutils import Matrix,Vector

sys.dont_write_bytecode = True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from keepsakes import ART, ASSETS, Model, paint, lettering, scene


rubber = paint('Night • seam','090E1B',.26,.57,.025)
navy = paint('Night • blue steel','182742',.46,.34,.085)
metal = paint('Night • anodized alloy','547089',.76,.26,.09)
ivory = paint('Night • ceramic','CEE0DC',.28,.30,.13)
vinyl = paint('Night • blue vinyl','164354',.22,.33,.09)
red = paint('Night • lacquer','D94C43',.27,.29,.23)
tile = paint('Night • basalt','314256',.51,.20,.079,.33)
silver = paint('Night • mist stone','627784',.47,.21,.09,.31)
lcd = paint('Night • screen','032437',.15,.33,.52)
blue = paint('Night • underlight','0681B9',.11,.28,1.58)
mint = paint('Night • biofilm','10EDDA',.1,.28,2.36)
white = paint('Night • cold white','BCFAFF',.06,.31,3.18)
pink = paint('Night • beacon','FF2761',.09,.26,2.74)
amber = paint('Night • amber','FF8827',.15,.27,2.33)
glass = paint('Night • screen glass','63A6C3',.33,.20,.16)
glass.node_tree.nodes.get('Principled BSDF').inputs['Alpha'].default_value=.20
glass.diffuse_color=(*glass.diffuse_color[:3],.20)
glass.surface_render_method='BLENDED'
sky = paint('Night • haze','282D6B',0,.89,.53)
tower = paint('Night • silhouette','0E1431',.37,.45,.35)
far = paint('Night • distant facade','1E2452',.11,.60,.54)
dusk = paint('Night • electric violet','7744E9',.16,.42,1.27)
mist = paint('Night • rain','588CC4',.21,.4,.94)
bold='DIN Condensed Bold'
sans='Arial Bold'
mono='Courier New Bold'
seed = Random(925)
T=Matrix.Translation
I=Matrix.Identity(4)
m=Model()


def rot(degrees,axis='Y'):
    return Matrix.Rotation(radians(degrees),4,axis)


def build(name,pivot=(0,0,0)):
    global m
    x,y,z=pivot
    mesh=bpy.data.meshes.new(name)
    mesh.from_pydata([(p.x-x,z-p.z,p.y-y) for p in m.positions],[],m.faces)
    palette=list(dict.fromkeys(m.finishes))
    slots={mat:i for i,mat in enumerate(palette)}
    for mat in palette:
        mesh.materials.append(mat)
    mesh.polygons.foreach_set('material_index',[slots[k] for k in m.finishes])
    mesh.polygons.foreach_set('use_smooth',m.smooth)
    if mesh.validate(verbose=True):
        raise ValueError('Invalid mesh in '+name)
    mesh.update()
    obj=bpy.data.objects.new(name,mesh)
    obj.location=(x,-z,y)
    scene.collection.objects.link(obj)
    m=Model()
    return obj


def outline(w,h,c):
    x,y=w*.5,h*.5
    if not c:
        return [(-x,-y),(x,-y),(x,y),(-x,y)]
    c=min(c,x*.96,y*.96)
    return [(-x+c,-y),(x-c,-y),(x,-y+c),(x,y-c),(x-c,y),(-x+c,y),(-x,y-c),(-x,-y+c)]


def box(mat,x,y,z,w,h,d,c=0,b=0):
    rings=[(z-d/2,0),(z+d/2,0)]
    if b:
        b=min(w*.22,h*.22,d*.45,b)
        rings=[(z-d/2,b),(z-d/2+b,0),(z+d/2-b,0),(z+d/2,b)]
    m.skin(mat,[[(x+u,y+v,q) for u,v in outline(w-2*r,h-2*r,c)] for q,r in rings],True,False)


def text(mat,value,pos,w,h,font=bold):
    lettering(m,mat,value,font,*pos,w,h)


def segment(mat,a,b,width,d=.012):
    u,v=Vector(a),Vector(b)
    axis=v-u
    old=m.frame
    m.frame=old @ T((u+v)*.5) @ Vector((1,0,0)).rotation_difference(axis.normalized()).to_matrix().to_4x4()
    box(mat,0,0,0,axis.length+.00015,width,d)
    m.frame=old


def ring(mat,x,y,z,r,t,d,segments=64,start=0,span=tau):
    closed=abs(span-tau)<.001
    seq=[]
    for i in range(segments if closed else segments+1):
        a=start+span*i/segments
        seq.append([(x+f*cos(a),y+f*sin(a),z+g) for f,g in
                    [(r-t,-d/2),(r-t,d/2),(r,d/2),(r,-d/2)]])
    m.skin(mat,seq,False,False,closed)


def bolt(x,y,z,r):
    for mat,w,offset in [(rubber,1,0),(metal,.79,.12),(rubber,.4,.17)]:
        m.flat(mat,[(x+w*r*cos(j*tau/8),y+w*r*sin(j*tau/8))
                    for j in range(8)],z+r*offset)


def plus(mat,x,y,z,size):
    box(mat,x,y,z,size*.33,size,.027)
    box(mat,x,y,z-.001,size,size*.33,.027)


def mark(x,y,z,r):
    for i in range(3):
        ring(mint,x,y,z,r*(1-i*.246),r*.091,.009,28)
    box(white,x,y,z,.18*r,.76*r,.013)


def chevron(x,y,z,size,s,mat):
    segment(mat,(x-s*size*.4,y+size*.5,z),(x+s*size*.07,y,z),size*.165)
    segment(mat,(x+s*size*.07,y,z),(x-s*size*.4,y-size*.5,z),size*.165)


def kiosk():
    # All face panels finish behind z=0, leaving the paper's travel unobstructed.
    box(rubber,0,.04,-.239,1.16,.08,.81,.035,.018)
    box(metal,0,.092,-.25,1.01,.067,.74,.023,.013)
    box(mint,0,.133,-.25,.934,.017,.67)
    box(navy,0,.187,-.25,.94,.102,.68,.024,.013)
    box(ivory,0,.672,-.289,.822,1.088,.508,.081,.029)
    box(navy,0,.689,-.039,.623,.837,.036,.043,.009)
    box(rubber,0,.681,-.016,.572,.792,.017,.035)
    box(blue,0,.705,-.005,.005,.508,.005)
    for s in (-1,1):
        box(metal,s*.36,.646,-.032,.054,.724,.051,.01,.007)
        box(mint,s*.36,.658,-.003,.009,.593,.008)
        for k in range(8):
            box(metal,s*.175,.363+k*.019,-.002,.116,.007,.012)
        for y in (.293,.993):
            bolt(s*.264,y,.002,.011)
    box(navy,0,.72,.002,.429,.352,.022,.039,.007)
    plus(mint,0,.778,.023,.115)
    text(ivory,'NEURAL IMAGING',(0,.651,.017),.278,.035)
    text(blue,'BAY   /   04',(0,.598,.017),.179,.018,mono)
    # Split housing. The paper path is a 55 mm dark channel, 550 mm wide.
    box(navy,0,1.194,-.33,1.016,.356,.562,.079,.021)
    box(navy,0,1.567,-.384,.966,.634,.413,.077,.021)
    box(metal,0,1.2,-.048,.876,.223,.055,.044,.014)
    box(ivory,0,1.2,-.028,.818,.181,.035,.033,.008)
    box(rubber,0,1.2,-.006,.646,.099,.012,.014,.002)
    box(lcd,0,1.2,-.001,.553,.056,.004,.004)
    for s in (-1,1):
        box(mint,s*.294,1.2,.003,.013,.048,.006,.003)
        box(metal,s*.369,1.2,-.006,.034,.105,.014,.007,.004)
        for dy in (-.031,.031):
            bolt(s*.369,1.2,.003,.008)
        box(blue,s*.157,1.243,.002,.272,.004,.003)
        box(amber,s*.223,1.157,.002,.139,.004,.003)
    for j in range(3):
        m.flat(white,[(-.013+j*.041-.041,1.166),(.0+j*.041-.041,1.154),
                      (.013+j*.041-.041,1.166)],.003)
    text(mint,'COLLECT TICKET',(0,1.074,-.001),.305,.024,mono)
    for i in range(3):
        box(amber if i==2 else blue,-.422+.031*i,1.072,-.025,.018,.007,.008)
    # Sloping glass face and a printed queue number.
    m.frame=T((0,1.647,-.147)) @ rot(-13,'X')
    box(ivory,0,0,-.097,1.067,.675,.268,.083,.027)
    box(metal,0,0,.035,.99,.596,.031,.043,.008)
    box(rubber,0,0,.053,.949,.563,.018,.032,.006)
    box(lcd,0,0,.063,.876,.489,.012,.016)
    for x in [-.46,.46]:
        for y in [-.236,.236]:
            bolt(x,y,.064,.008)
    for i in range(16):
        m.rect(vinyl,0,-.174+i*.024,.787,.0012,.070)
    for i in range(4):
        m.rect(blue,-.36+i*.24,0,.0012,.349,.071)
    m.rect(mint,0,.135,.786,.003,.072)
    mark(-.362,.187,.077,.035)
    text(white,'PATIENT CHECK-IN',(-.148,.186,.075),.303,.027,sans)
    text(mint,'NF / 009',(.302,.185,.075),.149,.022,mono)
    text(white,'009',(-.202,.001,.075),.314,.182)
    text(mint,'ADA',(.156,.069,.075),.19,.061)
    text(ivory,'NEURAL IMAGING',(.198,.001,.075),.26,.025,mono)
    text(mint,'BAY 04',(.129,-.069,.075),.121,.031,sans)
    for i in range(3):
        chevron(.321+i*.03,-.067,.078,.032,1,mint)
    m.rect(blue,0,-.176,.784,.068,.073)
    text(white,'TAKE YOUR TICKET',(0,-.176,.076),.33,.024,sans)
    m.frame=I
    # The transparent fins catch two thin lines of light.
    for s in (-1,1):
        box(metal,s*.53,1.185,-.315,.091,.661,.32,.031,.014)
        for j in range(7):
            box(rubber,s*.58,1.083+j*.047,-.31,.017,.021,.214)
        box(metal,s*.682,.565,-.247,.071,1.092,.144,.022,.011)
        box(navy,s*.689,.144,-.265,.205,.187,.41,.033,.018)
        box(glass,s*.711,1.46,-.322,.362,1.579,.032,.13)
        for x in (.532,.889):
            box(blue,x*s,1.464,-.303,.008,1.32,.011)
        for j in range(6):
            box(blue if j==0 else vinyl,s*.762,1.93+j*.029,-.30,.135,.009,.012)
        box(metal,s*.711,2.247,-.321,.129,.02,.044)
        box(white,s*.711,2.257,-.304,.095,.006,.023)
    box(metal,0,1.561,-.623,.806,.65,.07,.099,.014)
    box(navy,0,1.558,-.669,.738,.553,.069,.093)
    box(mint,0,1.418,-.706,.277,.013,.01)
    build('CheckIn')


def doors():
    for s,name in [(-1,'GateLeft'),(1,'GateRight')]:
        x=3.05+s*.66
        m.frame=T((x,1.48,-4.80))
        box(metal,0,0,0,1.319,2.93,.16,.033,.018)
        box(ivory,0,.163,.083,1.25,2.489,.044,.047,.009)
        box(navy,0,-1.232,.081,1.241,.329,.055,.022,.007)
        box(navy,0,.536,.106,1.102,1.088,.051,.133,.02)
        box(lcd,0,.536,.136,.984,.954,.019,.089)
        for j in range(11):
            box(vinyl,0,.211+j*.037,.15,.972,.008,.012)
        box(mint,0,.197,.159,.968,.015,.013)
        box(navy,-s*.617,0,.119,.062,2.916,.094,.009)
        box(mint,-s*.614,.197,.17,.021,2.01,.012)
        box(red,0,-.333,.111,1.19,.205,.023)
        for i in range(3):
            chevron(-s*(.284+.111*i),-.333,.131,.113,s,white)
        if s<0:
            text(white,'BAY',(-.176,-.33,.133),.21,.075,sans)
        else:
            text(white,'04',(.176,-.33,.133),.139,.098)
        for i in range(3):
            box(metal,.276*s,-.901+i*.053,.116,.354,.016,.025)
        build(name,(x,1.48,-4.8))


def corridor():
    # A second depth plane appears when the doors slide into their pockets.
    x=3.05
    for s in (-1,1):
        box(navy,x+s*1.83,1.9,-8.42,.22,3.86,7.08)
        for k in range(7):
            z=-5.45-k
            box(ivory,x+s*1.67,1.53,z,.121,2.966,.913)
            box(vinyl,x+s*1.595,.98,z,.064,.434,.906)
            box(blue,x+s*1.56,1.2,z,.037,.031,.919)
            box(metal,x+s*1.63,1.57,z+.46,.22,3.05,.072)
            box(mint,x+s*1.485,2.097,z+.46,.058,.961,.046)
        box(mint,x+s*1.069,.018,-8,.044,.025,6.7)
    box(tile,x,-.076,-8.473,3.591,.144,7.129)
    box(metal,x,3.22,-8.473,3.595,.399,7.124)
    for j in range(8):
        z=-5.4-j*.85
        box(navy,x,3.012,z,3.45,.078,.37)
        box(white,x,2.958,z,2.46,.042,.088)
    box(rubber,x,1.59,-11.91,3.53,3.19,.31)
    for mat,r,t,z,d in [(ivory,1.46,.54,-10.75,.683),(metal,1.36,.29,-10.371,.109),
                         (pink,1.29,.045,-10.302,.06),(navy,1.215,.21,-10.271,.119),
                         (mint,1.014,.062,-10.241,.128),(lcd,.956,.076,-10.76,1.3)]:
        ring(mat,x,1.43,z,r,t,d)
    for i in range(20):
        a=i*tau/20
        box(white if i%4==0 else red,x+1.114*cos(a),1.43+1.114*sin(a),-10.196,.041,.042,.035)
    box(navy,x,.301,-10.32,1.19,.592,1.044,.175,.033)
    box(ivory,x,.787,-10.11,.903,.458,1.404,.143,.051)
    box(vinyl,x,1.056,-9.98,.889,.11,1.756,.046,.039)
    box(mint,x,.823,-9.387,.452,.026,.112)
    build('Bay04')


def reception():
    # Frame the doors with a sealed panel wall, leaving space for the sliding leaves.
    box(navy,3.42,4.58,-5.023,8.91,3.155,.38)
    for x,w in [(.308,2.698),(6.102,3.419)]:
        box(navy,x,1.49,-5.149,w,3.24,.377)
        box(metal,x,1.491,-4.544,w,3.04,.121)
        box(ivory,x,1.53,-4.467,w-.06,2.793,.064,.032)
        box(navy,x,.439,-4.407,w,.6,.109)
        box(mint,x,.154,-4.34,w-.05,.03,.022)
    for s in (-1,1):
        x=3.05+s*1.44
        box(rubber,x,1.565,-4.61,.222,3.185,.548)
        box(metal,x,1.543,-4.339,.164,3.087,.117,.026)
        box(blue,x,1.785,-4.275,.058,2.204,.024)
        box(mint,x,2.452,-4.253,.019,.927,.024)
    box(navy,3.05,3.249,-4.57,3.382,.642,.869,.109,.048)
    box(white,3.05,2.979,-4.124,2.675,.053,.04)
    text(white,'NEURAL IMAGING',(3.05,3.259,-4.118),2.494,.271)
    box(pink,3.05,3.638,-4.38,1.067,.087,.463,.043,.027)
    for j in range(17):
        x=-.944+j*.546
        box(metal,x,4.71,-4.781,.048,2.074,.192)
    box(navy,5.853,1.96,-4.382,1.999,2.361,.112,.143)
    text(white,'04',(5.846,2.057,-4.31),1.365,1.238)
    text(mint,'IMAGING BAY',(5.836,1.164,-4.31),1.392,.123,sans)
    for k in range(4):
        chevron(5.497+k*.22,2.89,-4.298,.141,-1,mint)
    box(navy,.244,1.987,-4.266,2.018,1.39,.274,.116,.023)
    box(rubber,.244,1.987,-4.124,1.94,1.311,.06,.087)
    box(lcd,.244,1.987,-4.086,1.783,1.17,.026,.033)
    text(white,'NOW SERVING',(.235,2.382,-4.064),1.317,.119,sans)
    text(mint,'009',(.252,2.001,-4.061),1.154,.459)
    box(blue,.248,1.738,-4.063,1.57,.014,.023)
    text(white,'ADA',(-.362,1.568,-4.055),.273,.114)
    text(amber,'BAY 04',(.689,1.576,-4.055),.491,.112)
    for i in range(3):
        chevron(-.045+i*.096,1.566,-4.051,.083,1,blue)
    # Primary suspended sign and illuminated medical cross.
    for x in (-2.69,2.69):
        box(metal,x,5.233,-.5,.086,1.37,.087)
        box(navy,x,4.896,-.5,.176,.283,.157)
    box(rubber,0,4.31,-.5,6.282,1.134,.293,.138,.039)
    box(metal,0,4.31,-.338,6.095,1.024,.069,.102,.016)
    box(lcd,0,4.31,-.295,6.011,.968,.048,.081)
    box(mint,0,3.853,-.259,5.666,.019,.032)
    plus(mint,-2.457,4.337,-.216,.651)
    text(white,'ADMISSIONS',(.442,4.333,-.25),4.439,.618)
    for i in range(5):
        box(blue,2.817,4.184+i*.085,-.245,.075,.036,.03)
    box(white,0,3.715,-.496,4.435,.061,.089)
    build('Admissions')


def seats(x,z,n,yaw):
    m.frame=T((x,0,z)) @ rot(yaw)
    length=n*.855
    box(metal,0,.345,0,length-.137,.118,.168)
    for s in (-1,1):
        box(metal,s*(length/2-.379),.181,0,.119,.302,.158)
        box(navy,s*(length/2-.379),.059,0,.198,.092,.76,.026,.018)
    for j in range(n):
        u=(j-(n-1)/2)*.855
        box(metal,u,.444,.017,.792,.112,.601,.043,.023)
        box(vinyl,u,.518,.057,.761,.113,.589,.047,.034)
        box(metal,u,.787,-.272,.767,.657,.112,.069,.026)
        box(vinyl,u,.807,-.198,.747,.604,.125,.072,.033)
        box(navy,u,.813,-.129,.626,.426,.021,.054,.007)
        for k in range(4):
            box(vinyl,u,.671+k*.082,-.116,.532,.028,.031,.011)
        box(mint,u,1.061,-.132,.148,.008,.009)
        box(blue,u,.425,.319,.39,.013,.013)
    for k in range(n+1):
        u=(k-n/2)*.855
        box(metal,u,.579,.158,.046,.268,.074)
        box(navy,u,.711,.063,.077,.064,.369,.02,.013)
    m.frame=I


def plant(x,z,h):
    m.frame=T((x,0,z)) @ Matrix.Scale(h,4)
    m.cord(navy,[(0,.027,0),(0,.409,0)],lambda t:.162+.1*t,16)
    m.cord(metal,[(0,.37,0),(0,.42,0)],.27,16)
    m.cord(mint,[(0,.345,0),(0,.361,0)],.257,16)
    m.cord(rubber,[(0,.407,0),(0,.43,0)],.241,16)
    for j in range(19):
        a=j*2.4
        reach=seed.uniform(.17,.57)
        height=seed.uniform(.48,1.21)-reach*.53
        path=[]
        for k in range(7):
            t=k/6
            r=.063+t*reach
            y=.411+height*(t+1.62*t*(1-t))
            path.append((r*cos(a),y,r*sin(a)))
        m.cord(vinyl,path,.009,5)
        for k in range(6):
            a0=pi*(k+.14)/6.38
            a1=pi*(k+1.14)/6.38
            n=Vector((-sin(a),0,cos(a)))
            p,q=Vector(path[k]),Vector(path[k+1])
            for s in (-1,1):
                v=p+n*(s*.088*sin(a0))+Vector((0,-.043*sin(a0),0))
                w=q+n*(s*.088*sin(a1))+Vector((0,-.043*sin(a1),0))
                m.add(vinyl if (j+s)%4 else metal,[p,v,w,q],[(0,1,2,3)])
    m.frame=I


def lobby():
    box(navy,0,-.146,2.85,15.9,.187,16.1)
    for i in range(-6,7):
        for j in range(-4,9):
            x=i*1.206
            z=j*1.229+.61
            box(silver if abs(i) in (3,6) else tile,x,-.043,z,1.191,.086,1.215)
    # Ground-level directional strip leads from check-in to the chamber.
    for s in (-1,1):
        for j in range(-4,9):
            z=j*1.229+.61
            box(blue,s*4.618,.006,z,.049,.013,1.161)
            box(metal,s*1.64,.005,z,.086,.013,1.194)
            box(mint,s*1.64,.014,z,.016,.009,1.036)
        box(amber,3.05+s*.913,.009,-3.509,.038,.013,2.435)
    m.frame=T((0,.012,-.2)) @ rot(-90,'X')
    for rad,mat in [(1.054,mint),(1.164,metal),(1.221,blue)]:
        for k in range(4):
            ring(mat,0,0,0,rad,.023,.012,16,.071+k*pi/2,1.423)
    for k in range(3):
        chevron(0,-1.671-.3*k,.016,.32,1,metal)
    m.frame=I

    # Tall corner window. The seat and monitor silhouettes contrast against the city.
    box(metal,-4.466,.262,-4.957,6.926,.529,.404)
    box(navy,-4.466,.575,-4.828,6.906,.092,.486)
    box(mint,-4.466,.628,-4.683,6.772,.018,.049)
    for x in (-7.784,-6.161,-4.429,-2.712,-1.052):
        box(navy,x,2.994,-4.94,.114,5.946,.214)
        box(metal,x,2.994,-4.83,.052,5.9,.028)
    for y in (.691,4.661,5.419):
        box(navy,-4.383,y,-4.941,6.775,.094,.157)
    box(navy,-1.007,2.948,-4.612,.292,5.915,.77)
    box(mint,-1.017,2.877,-4.215,.041,5.564,.038)
    for j in range(12):
        z=-4.94+j*1.433
        box(navy,-7.786,2.978,z,.153,5.97,.107)
        box(metal,-7.706,2.978,z,.048,5.89,.052)
    for y,h in [(.276,.565),(.626,.078),(4.95,.089)]:
        box(navy,-7.791,y,2.89,.197,h,15.905)
    box(mint,-7.687,.63,2.89,.032,.022,15.436)
    m.frame=T((7.802,0,2.94)) @ rot(-90)
    box(metal,0,3,0,15.98,6,.29)
    for j in range(13):
        x=(j-6)*1.19
        box(ivory,x,2.296,.168,1.184,3.931,.117,.12)
        box(navy,x,.626,.243,1.182,.631,.067,.047)
        box(blue,x,.952,.278,1.162,.024,.021)
        box(navy,x,4.765,.136,1.169,.905,.224,.087)
        for k in range(5):
            box(metal,x,4.508+.135*k,.253,.935,.041,.032)
    for x in (-5.365,-1.787,1.787,5.365):
        box(metal,x,2.917,.36,.384,5.795,.388,.169)
        box(navy,x,2.957,.571,.233,5.584,.096,.084)
        box(white,x,2.835,.632,.069,4.045,.036)
    box(navy,-3.559,2.367,.323,2.985,1.842,.178,.067)
    text(mint,'SURGERY',(-3.559,2.62,.43),2.049,.318)
    text(white,'IN PROGRESS',(-3.56,2.087,.43),1.912,.151,sans)
    box(pink,-3.537,1.795,.445,2.309,.044,.076)
    box(navy,0,2.403,.323,2.954,1.754,.178,.063)
    plus(pink,-.975,2.45,.45,.517)
    text(white,'MEDICAL',(.318,2.599,.432),1.592,.252)
    text(mint,'CENTER',(.306,2.14,.432),1.559,.259)
    m.frame=I
    # A deep ceiling with recessed rows of luminous strips.
    box(rubber,0,6.01,2.922,15.724,.156,16.116)
    for j in range(9):
        z=-4.077+j*1.781
        for x in (-6,-2,2,6):
            box(navy,x,5.903,z,3.922,.123,1.702)
            box(tile,x,5.816,z,3.637,.069,1.45)
            box(metal,x,5.747,z,3.01,.102,.476)
            box(white,x,5.682,z,2.799,.052,.115)
            box(blue,x,5.693,z+.183,2.888,.034,.046)
        box(metal,0,5.764,z-.833,15.419,.196,.126)
    for x in (-7.577,-3.989,3.989,7.577):
        box(metal,x,5.64,2.876,.401,.463,15.841)
        box(navy,x,5.392,2.876,.311,.106,15.612)
        box(blue,x,5.323,2.876,.079,.041,15.496)
    build('Lobby')
    seats(-4.517,-3.993,5,0)
    for side in (-1,1):
        for z in (-.541,4.741):
            seats(5.762*side,z,4,-90*side)
    for x,z in [(-6.921,-3.851),(-1.975,-3.736),(-5.845,2.083),(5.74,2.051),(6.878,-3.43)]:
        plant(x,z,.933 if x>6 else 1.182)
    build('Waiting')


def skyline():
    # A second illuminated facade turns the corner beyond the glazing.
    for i in (0,1):
        m.frame=I if i==0 else T((-3,0,3)) @ rot(90)
        box(sky,0,2,-37,88,72,.3)
        box(far,0,-10,-18,70,.24,38)
        for row in range(3):
            for j in range(-5,6):
                w=seed.uniform(1.55,3.1)
                x=j*3.3+row*1.73
                z=-11.71-row*6.38+seed.uniform(-1.65,1.35)
                top=seed.uniform(1.71,7.238)+row*3.627
                height=top+10
                if i==0 and j in (-2,-3):
                    top=3.19 if j==-2 else 5.82
                    height=top+10
                if i==0 and row==0 and x>-.66:
                    x+=7.0
                box(tower if row<2 else far,x,top-height*.5,z,w,height,2.45)
                box(navy,x+.1*w,top+.289,z,.674*w,.604,1.674)
                box(metal,x-.19*w,top+.803,z,.058,1.658,.052)
                box(pink,x-.19*w,top+1.65,z,.065,.082,.068)
                col=seed.choice([blue,blue,pink,dusk,mint])
                m.rect(col,x+w*.413,top-height*.5,w*.023,height*.945,z+1.234)
                m.rect(col,x,top-.16,w*.939,.041,z+1.236)
                for u in range(29 if row==0 else 21):
                    a=seed.randrange(5)
                    y=top-.5-seed.randrange(18)*.49
                    ww=w*seed.uniform(.055,.128)
                    c=seed.choice([mist,blue,mist,dusk,col,far,far])
                    m.rect(c,x+(a-2)*w*.154,y,ww,.103,z+1.24)
                for k in range(2 if row<2 else 1):
                    m.rect(col,x-.21*w,top-1.5-k*.231,w*.434,.098,z+1.247)
    m.frame=I
    # Vertical sign across the street.
    box(navy,-8.25,2.324,-10.371,.986,5.672,.27,.156)
    box(pink,-8.25,2.324,-10.224,.897,5.528,.084,.132)
    box(tower,-8.25,2.324,-10.166,.848,5.432,.092,.122)
    plus(pink,-8.25,4.391,-10.089,.633)
    for k,c in enumerate('24H'):
        text(pink,c,(-8.25,3.31-k*.997,-10.101),.51,.762)
    build('NightCity')

    # The same field repeats seamlessly after four metres of vertical travel.
    for plane in range(2):
        m.frame=I if plane==0 else T((-2.97,0,3)) @ rot(90)
        for j in range(281):
            x=seed.uniform(-10.95,.233) if plane==0 else seed.uniform(-8.75,8.733)
            y=seed.uniform(0,4)
            z=seed.uniform(-7.009,-5.079)
            length=seed.uniform(.045,.236)
            width=seed.uniform(.003,.008)
            mat=mist if j%8 else blue
            for k in (-1,0,1,2):
                h=y+4*k
                m.flat(mat,[(x,h),(x+width,h),(x+width+.011,h+length),(x+.011,h+length)],z)
    build('NightRain')


if __name__=='__main__':
    kiosk()
    doors()
    corridor()
    reception()
    lobby()
    skyline()
    bpy.ops.export_scene.gltf(filepath=str(ASSETS/'admissions.glb'),export_format='GLB',
                             export_yup=True,export_animations=False,export_lights=False,
                             export_cameras=False,export_texcoords=False)
    for area in bpy.context.screen.areas:
        if area.type=='VIEW_3D':
            space=area.spaces.active
            space.region_3d.view_location=(0,.35,2.33)
            space.region_3d.view_distance=9.72
            space.region_3d.view_rotation=(.7071068,.7071068,0,0)
            space.overlay.show_overlays=False
            space.shading.color_type='MATERIAL'
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/'admissions.blend'),compress=True)
    if directory:=os.getenv('LOBBY_PREVIEW'):
        folder=Path(directory)
        scene.world=bpy.data.worlds.new('After midnight')
        scene.world.node_tree.nodes.get('Background').inputs['Color'].default_value=(.013,.021,.047,1)
        scene.render.engine='CYCLES'
        scene.cycles.samples=3
        scene.cycles.max_bounces=3
        scene.cycles.use_denoising=True
        scene.render.resolution_x=1224
        scene.render.resolution_y=688
        scene.render.resolution_percentage=100
        for name,p,color,power,r in [
            ('Canopy',(0,3.65,.65),(.63,.93,1),275,1.8),
            ('Kiosk',(-.44,1.86,1.39),(.38,.92,1),53,.6),
            ('Gates',(3.08,3.69,-2.46),(.19,.58,1),267,1.9),
            ('Front',(1.6,5.13,5.21),(.31,.41,1),252,1.7),
            ('Window',(-5.67,3.61,-2.97),(.83,.16,.47),334,1.6),
            ('Surgery',(5.98,2.63,.26),(1,.07,.27),114,1.3),
            ('Scanner',(3.1,2.12,-8.1),(.61,.84,1),144,.6)]:
            data=bpy.data.lights.new(name,'POINT')
            data.energy=power
            data.color=color
            data.shadow_soft_size=r
            ob=bpy.data.objects.new(name,data)
            scene.collection.objects.link(ob)
            ob.location=(p[0],-p[2],p[1])
        camera=bpy.data.cameras.new('Camera study')
        eye=bpy.data.objects.new('Camera study',camera)
        scene.collection.objects.link(eye)
        scene.camera=eye
        for file,p,t,lens in [
            ('lobby',(-1.1,1.76,8.88),(.01,2.19,-.55),28),
            ('kiosk',(.203,1.53,1.69),(0,1.49,-.087),33),
            ('rain',(-1.74,1.201,.752),(-4.565,2.45,-4.85),33),
            ('doors',(2.175,1.572,.638),(3.05,1.68,-5),26)]:
            if file=='doors':
                bpy.data.objects['GateLeft'].location.x-=1.34
                bpy.data.objects['GateRight'].location.x+=1.34
            eye.location=(p[0],-p[2],p[1])
            eye.rotation_euler=(Vector((t[0],-t[2],t[1]))-eye.location).to_track_quat('-Z','Y').to_euler()
            camera.lens=lens
            scene.render.filepath=str(folder/(file+'.png'))
            bpy.ops.render.render(write_still=True)
