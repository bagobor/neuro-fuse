"""Export the late service carriage via blender -b --factory-startup -P art/nighttrain.py.

Append -- --sign-only to rebuild just the alternate destination panel.
"""
from contextlib import contextmanager
from math import pi, tau, cos, sin, exp, radians
from pathlib import Path
from random import Random
import os
import sys

import bpy
from mathutils import Matrix, Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
from keepsakes import ASSETS, Model, lettering, paint, scene

import numpy as np
import json
rng=Random(314)
black=paint('Seal','101A1D',.25,.43,.09)
steel=paint('Gauge steel','506166',.76,.25,.09)
patina=paint('Bottle green','125B59',.27,.3,.13,.31)
deep=paint('Skirt','163639',.28,.33,.17)
warm=paint('Ivory','D8BA82',.09,.46,.26,.07)
gold=paint('Bronze','CA8240',.72,.28,.15,.17)
bright=paint('Champagne','EAB971',.62,.24,.23)
clay=paint('Cordovan','74312B',.08,.48,.25)
silk=paint('Raised piping','B65843',.07,.49,.23)
lacquer=paint('Cabernet','611826',.17,.47,.13)
coal=paint('Vent','050A0E',.08,.72,.12)
bulb=paint('Tube','FFCF87',.08,.27,3.7)
amber=paint('Meter','FFAC34',.07,.32,2.46)
mint=paint('Transfer','83FFDE',.08,.38,1.83)
red=paint('Alarm','FE3423',.07,.39,3.12)
paper=paint('Print','EACFA1',.04,.55,.34)
bold='DIN Condensed Bold'
carbon=coal
ink=black
tile={}
N=512
noise=np.random.default_rng(243)
Y,X=np.mgrid[0:N,0:N]/N
pixels=np.ones((2*N,2*N,4),np.float32)
atlas=bpy.data.images.new('Leather and metal',2*N,2*N,alpha=False)
def texture(name,col,metal,roughness,glow,pattern):
    i=len(tile)
    a,b=i%2,i//2
    m=paint(name,col,metal,roughness,glow,.32 if name=='Jade' else .045)
    tile[m]=(a,b)
    tint=np.array(m.diffuse_color[:3])**(1/2.2)
    variation=np.clip(1+pattern-.14*(abs(X-.5)**3+abs(Y-.5)**3)*4,.23,1.7)
    pixels[b*N:(b+1)*N,a*N:(a+1)*N,:3]=np.clip(tint*variation[:,:,None],0,1)**2.2
    node=m.node_tree.nodes.new('ShaderNodeTexImage')
    node.image=atlas
    m.node_tree.links.new(node.outputs['Color'],m.node_tree.nodes['Principled BSDF'].inputs['Base Color'])
    return m
grain=noise.normal(0,.065,X.shape)
velvet=texture('Velvet','AB2033',.016,.72,.17,grain+.084*np.sin(X*166*tau)*np.sin(Y*156*tau))
jade=texture('Jade','146966',.33,.335,.18,grain*.4+.028*np.sin(31*X+np.sin(26*Y)))
bronze=texture('Gilded rail','C89453',.68,.27,.16,grain*.6+noise.normal(0,.062,(N,1)))
floor=texture('Midnight cork','253539',.13,.44,.16,grain*2+.046*np.sin(15*X)*np.sin(18*Y))
atlas.pixels.foreach_set(pixels.ravel());atlas.update();atlas.pack()

class Assembly(Model):
    def __init__(self, name, pivot=(0,0,0)):
        super().__init__()
        self.name=name
        self.pivot = Vector(pivot)

    @contextmanager
    def at(self, x,y,z, deg=0,axis='X'):
        save=self.frame
        self.frame=save @ Matrix.Translation((x,y,z)) @ Matrix.Rotation(radians(deg),4,axis)
        yield
        self.frame=save

    def block(self,m,x,y,z,w,h,d,c=0,b=0,steps=1):
        # Cut the front and back rims in profile so the controls catch raking light.
        c=min(max(c,b),w*.48,h*.48)
        b=min(b,d*.44,c*.9)
        rings=[]
        for t,k in ([(-d/2,0),(d/2-b,0),(d/2,b)] if b else [(-d/2,0),(d/2,0)]):
            if c:
                points=[]
                for i,(u,v) in enumerate([(1,1),(-1,1),(-1,-1),(1,-1)]):
                    for j in range(steps+1):
                        a=(i+j/steps)*pi/2
                        points.append((x+u*(w/2-c)+(c-k)*cos(a),y+v*(h/2-c)+(c-k)*sin(a),z+t))
            else:
                points=[(x+i*w/2,y+j*h/2,z+t) for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]]
            rings.append(points)
        self.skin(m,rings,True,False)

    def trim(self,m,x,y,z,w,h,r,b):
        rings=[]
        for q in [0,b]:
            pts=[]
            for i,(u,v) in enumerate([(1,1),(-1,1),(-1,-1),(1,-1)]):
                for j in range(7):
                    a=(i+j/6)*pi/2
                    pts.append((x+u*(w/2-r)+(r-q)*cos(a),y+v*(h/2-r)+(r-q)*sin(a),z))
            rings.append(pts)
        self.skin(m,rings,False,False)

    def rect(self,m,x,y,w,h,z):
        assert w>0 and h>0
        super().rect(m,x,y,w,h,z)

    def disk(self,m,x,y,z,r,depth=.014,n=16):
        self.skin(m,[[(x+cos(i*tau/n)*r,y+sin(i*tau/n)*r,z+t) for i in range(n)]
                     for t in [-depth,0]], True, False)

    def label(self,m,text,x,y,z,w,h,font=bold):
        lettering(self,m,text,font,x,y,z,w,h)

    def lead(self,m,path,r,n=7):
        pts=[]
        for k in range(0,len(path)-1,3):
            a,b,c,d=[Vector(p) for p in path[k:k+4]]
            for j in range(13):
                t=j/13.
                pts.append((1-t)**3*a+3*t*(1-t)**2*b+3*t*t*(1-t)*c+t**3*d)
        self.cord(m,pts+[Vector(path[-1])],r,n)

    def screw(self,x,y,z,r=.012):
        self.disk(carbon,x,y,z+.001,r*1.4,.006,8)
        self.disk(steel,x,y,z+.003,r,.005,8)
        with self.at(x,y,z+.004,rng.uniform(-80,80),'Z'):
            self.rect(ink,0,0,r*1.55,r*.31,0)

    def build(self):
        mesh=bpy.data.meshes.new(self.name)
        mesh.from_pydata([(x,-z,y) for x,y,z in [p-self.pivot for p in self.positions]],[],self.faces)
        palette=list(dict.fromkeys(self.finishes))
        for mat in palette:
            mesh.materials.append(mat)
        slots={mat:i for i,mat in enumerate(palette)}
        mesh.polygons.foreach_set('material_index',[slots[m] for m in self.finishes])
        mesh.polygons.foreach_set('use_smooth',self.smooth)
        if mesh.validate(verbose=True):
            raise RuntimeError('Invalid surface '+self.name)
        mesh.update()
        uv=mesh.uv_layers.new(name='Stamp')
        data=np.zeros((len(mesh.loops),2),np.float32)
        for f,m in zip(mesh.polygons,self.finishes):
            if m not in tile:continue
            axis=max(range(3),key=lambda i:abs(f.normal[i]))
            u,v=[i for i in range(3)if i!=axis]
            points=np.array([(mesh.vertices[j].co[u],mesh.vertices[j].co[v])for j in f.vertices])
            dims=points.max(0)-points.min(0)
            data[list(f.loop_indices)]=.5*(np.asarray(tile[m])+.013+.973*(points-points.min(0))/np.maximum(.45,dims))
        uv.data.foreach_set('uv',data.ravel())
        mesh.calc_loop_triangles()
        print(self.name,len(mesh.loop_triangles),'triangles')
        obj=bpy.data.objects.new(self.name,mesh)
        x,y,z=self.pivot
        obj.location=(x,-z,y)
        scene.collection.objects.link(obj)
        return obj



def destination():
    # Preserve the bronze frame and conceal the previous legend at oblique angles.
    panel=Assembly('TrainHome')
    panel.block(black,0,2.698,-6.548,2.282,.34,.004,.044,0,6)
    panel.label(amber,'03:15  /  HOME',0,2.698,-6.54,1.481,.245)
    obj=panel.build()
    bpy.ops.object.select_all(action='DESELECT')
    obj.select_set(True)
    bpy.context.view_layer.objects.active=obj
    bpy.ops.export_scene.gltf(filepath=str(ASSETS/'next_stop.glb'),export_format='GLB',
                              use_selection=True,export_yup=True,export_animations=False,
                              export_cameras=False,export_lights=False,export_texcoords=False,
                              export_vertex_color='NONE')


m=Assembly('TrainCar')
objects=[m]
with m.at(0,0,0,-90):
    m.block(coal,0,0,-.067,4.68,14.2,.12)
    for row in range(14):
        p=row-6.5
        for x,w in [(0,1.66),(-1.585,1.505),(1.585,1.505)]:
            m.rect(floor,x,p,w,.993,0.)
        for s in [-1,1]:
            m.rect(steel,s*1.313,p,.033,.982,.002)
            for j in range(3):
                m.rect(gold,s*(.89+.017*j),p,.009,.983,.002)
            for j in range(7):
                m.rect(black,s*1.13,p+.075*(j-3),.217,.038,.001)
            m.rect(gold,s*.79,p,.036,.094,.003)
            m.rect(bright,s*.79,p,.008,.114,.004)
    for s in (-1,1):
        m.block(bronze,s*.836,0,.002,.023,13.88,.003)
        m.block(amber,s*1.359,0,.001,.012,13.88,.003)
    for z in [-5.72,-2.7,.32,3.32,6.32]:
        for s in (-1,1):
            for q in (0,.071):
                m.cord(gold,[(s*.124,z+q,.003),(0,z+.098+q,.003)],.007,4)
with m.at(0,3.1,0,90):
    m.block(steel,0,0,-.07,4.68,14.4,.12)
    for i in range(7):
        z=i*2-6
        m.block(warm,0,z,-.04,1.373,1.99,.08,.08,.012)
        m.block(patina,0,z,.012,.844,1.862,.074,.123,.021,3)
        m.trim(bright,0,z,.05,.757,1.754,.132,.015)
        m.block(black,0,z,.066,.54,1.559,.051,.172,.012,4)
        for j in range(16):
            m.rect(steel,0,z+.081*(j-7.5),.451,.03,.093)
        for side in (-1,1):
            m.block(deep,side*1.41,z,-.041,1.402,1.988,.097,.076,.027)
            m.block(black,side*.936,z,.04,.394,1.91,.128,.124,.034)
            m.block(bronze,side*.936,z,.109,.337,1.824,.084,.104,.016)
            m.block(bulb,side*.936,z,.157,.278,1.732,.042,.089,.013)
            for k in range(5):
                m.rect(warm,side*.936,z+(k-2)*.303,.281,.008,.18)
            m.block(steel,side*1.637,z,.026,.722,1.84,.028,.074,.011)
            m.trim(gold,side*1.637,z,.042,.638,1.743,.062,.014)
            for k in range(4):
                m.rect(black,side*(1.544+.069*k),z,.039,1.48,.043)
    for x in (-1,1):
        m.block(gold,x*1.214,0,.024,.041,14.,.045)
        m.block(mint,x*1.257,0,.026,.013,14.,.036)
        for z in [-6.9,-5,-3,-1,1,3,5,6.9]:
            m.block(bronze,x*1.6,z,.058,1.16,.039,.064)


def seat(u,width):
    # The ticket lies on the flat top of the upholstered cushion.
    w=width-.011
    with m.at(u,.465,.516,-90):
        m.block(lacquer,0,0,0,w,.707,.128,.081,.019)
        m.block(velvet,0,0,.012,w-.012,.697,.106,.067,.028,3)
        m.trim(silk,0,0,.0658,w-.101,.597,.064,.006)
        m.trim(clay,0,0,.0663,w-.124,.574,.052,.003)
    m.block(velvet,u,.81,.177,w,.625,.152,.067,.021,3)
    m.trim(silk,u,.81,.254,w-.087,.555,.054,.005)
    for j in range(4):
        x=u+(j-1.5)*w*.218
        m.block(velvet,x,.81,.255,w*.207,.494,.042,.038,.014,2)
    for x in (u-w*.32,u+w*.32):
        m.disk(silk,x,.887,.282,.012,.014,7)
    m.rect(clay,u,.462,w*.81,.019,.871)


def handles(side):
    a=Assembly('TrainStraps'+('L' if side<0 else 'R'),(1.27*side,2.666,0))
    objects.append(a)
    m.cord(bronze,[(side*1.27,2.666,-6.88),(side*1.27,2.666,6.88)],.026,10)
    for z in (-5.98,-5.11,-3.79,-3.02,-2.29,-1.34,-.55,.31,1.11,2.33,3.08,3.91,4.99,5.89):
        x=side*1.27
        swing=rng.uniform(-14,14)
        m.cord(gold,[(x,2.666,z-.055),(x,2.666,z+.055)],.041,10)
        with a.at(x,2.666,z,swing,'X'):
            for dx in (-.011,.011):
                a.block(clay,dx,-.162,0,.032,.275,.071)
            a.block(bronze,0,-.25,0,.063,.069,.086,.009,.004)
            poly=[(0,-.233,0),(-.104,-.392,0),(-.087,-.424,0),(.087,-.424,0),(.104,-.392,0)]
            a.cord(warm,poly,.016,7,True)
            a.cord(gold,[(-.073,-.424,0),(.073,-.424,0)],.018,8)
    for z in (-6.79,-4.33,-1.85,1.85,4.33,6.79):
        x=1.27*side
        m.cord(bronze,[(x,.026,z),(x,2.975,z)],.027,10)
        for y in (.045,.33,.37,1.214,1.248,2.557,2.669,2.94):
            m.cord(gold,[(x,y-.027,z),(x,y+.027,z)],.041,8)
        m.cord(bright,[(x,.351,z),(1.48*side,.724,z),(1.959*side,.75,z),
                        (2.106*side,1.117,z)],.019,7)


def wall(side):
    with m.at(side*2.30,0,0,-side*90,'Y'):
        m.block(jade,0,.548,-.041,14.06,1.096,.122)
        m.block(jade,0,2.774,-.041,14.06,.708,.122)
        for x,w in [(-6.78,.44),(-4.33,.42),(-1.85,.38),(1.85,.38),(4.33,.42),(6.78,.44)]:
            m.block(jade,x,1.758,-.041,w,1.324,.122)
            m.block(deep,x,1.735,.046,w-.16,1.47,.061,.064,.01)
            m.block(bronze,x,1.744,.083,.094,1.415,.033,.039,.009)
            for y in (1.29,2.19):
                m.disk(patina,x,y,.104,.064,.021)
                m.disk(bulb,x,y,.113,.033,.016)
        for x,w in [(0,3.32),(-3.08,2.08),(3.08,2.08),(-5.55,2.02),(5.55,2.02)]:
            for a,d,metal,rim in [(.18,.029,deep,.20),(.14,.041,bronze,.18),(.087,.052,bright,.154),
                                   (.062,.054,black,.154),(.02,.067,steel,.136)]:
                m.trim(metal,x,1.76,d,w+a,1.32+a,rim,.065)
            m.block(gold,x,1.074,.119,w+.19,.056,.202,.021,.007)
            m.block(deep,x,2.679,.086,w+.16,.283,.147,.064,.01)
            m.trim(bright,x,2.679,.161,w+.068,.219,.031,.006)
            m.block(black,x,2.546,.122,w,.109,.232,.042,.013)
            m.rect(bulb,x,2.548,w-.103,.052,.241)
            if x==0:
                m.label(amber,'NIGHT LINE    /    09',0,2.719,.166,1.151,.094)
            else:
                m.rect(paper,x,2.696,w*.81,.009,.166)
                for j in range(9):
                    xx=x+w*(j-4)*.099
                    m.disk(mint if j<6 else amber,xx,2.695,.168,.017,.003,8)
            m.block(deep,x,.211,.436,w+.158,.413,.741,.05,.02)
            m.block(bronze,x,.384,.468,w+.211,.049,.815,.019,.008)
            m.rect(amber,x,.059,w+.078,.011,.81)
            for k in range(21):
                m.rect(black,x+w*(k-10)*.045,.214,.037,.164,.809)
            count=5 if x==0 else 3
            width=(w+.074)/count
            for j in range(count):
                seat(x+(j-(count-1)/2)*width,width)
        m.block(warm,0,2.97,.124,14.06,.239,.351,.089,.034)
        m.block(gold,0,2.866,.297,14.,.049,.046)
        for i in range(70):
            m.rect(steel,.2*(i-34.5),2.97,.127,.048,.302)
    handles(side)
for sign in (-1,1):
    wall(sign)


def doors():
    for side in [-1,1]:
        x=side*.48
        a=Assembly('TrainDoor'+('L' if side<0 else 'R'),(x,1.20,-6.94))
        objects.append(a)
        with a.at(x,0,-6.94):
            a.block(jade,0,1.2,0,.96,2.4,.077,.034,.009)
            a.block(bronze,0,.585,.043,.827,1.002,.017,.048,.005)
            a.block(deep,0,.585,.056,.793,.961,.023,.044,.009)
            a.trim(bright,0,.585,.071,.719,.867,.056,.008)
            a.block(bronze,0,1.727,.047,.808,1.097,.036,.135,.012,4)
            a.block(black,0,1.727,.061,.75,1.034,.038,.131,.009,4)
            a.block(deep,0,1.727,.075,.702,.985,.026,.126,.009,4)
            a.trim(mint,0,1.727,.09,.639,.922,.116,.006)
            a.block(black,-side*.433,1.2,.056,.065,2.39,.063)
            for j in range(9):
                a.rect(gold,(j-4)*.055,.277,.028,.124,.072)
            a.rect(bright,0,1.159,.90,.039,.07)
            a.cord(bright,[(-side*.31,.819,.061),(-side*.31,.857,.15),
                           (-side*.31,1.061,.15),(-side*.31,1.105,.06)],.021,8)
            a.label(paper,'09',0,1.71,.098,.404,.376)
        m.block(black,side*.984,1.21,-6.835,.104,2.42,.078)
        m.block(jade,side*1.648,1.55,-6.814,1.348,3.1,.125)
        m.block(bronze,side*1.05,1.207,-6.71,.124,2.45,.151,.031,.018)
        m.block(amber,side*1.109,1.268,-6.618,.017,2.152,.046)
        m.block(deep,side*1.679,1.62,-6.728,.774,1.49,.09,.086,.027)
        m.trim(bright,side*1.679,1.62,-6.676,.725,1.434,.068,.014)
        m.block(lacquer,side*1.679,1.722,-6.666,.615,1.083,.044,.032,.017)
        for j in range(14):
            xx=side*1.679+(j-6.5)*.036
            h=.099+.539*(.5+.5*cos(j*.708))**2
            m.rect(bright,xx,1.333+h/2,.016,h,-6.639)
        m.disk(amber,side*1.679,1.896,-6.64,.19,.003,32)
        m.label(paper,'A R C',side*1.679,1.062,-6.633,.409,.071)
        m.block(gold,side*1.669,.565,-6.733,1.096,.085,.073)
        for j in range(12):
            m.rect(coal,side*1.62+(j-5.5)*.064,.339,.026,.232,-6.745)
    m.block(patina,0,2.773,-6.838,2.005,.746,.21)
    m.block(bronze,0,2.698,-6.708,2.526,.508,.215,.134,.028,5)
    m.block(black,0,2.698,-6.593,2.438,.433,.041,.106,.016,5)
    m.trim(bright,0,2.698,-6.569,2.36,.385,.086,.009)
    m.label(amber,'03:14  /  LAST SERVICE',0,2.698,-6.555,2.167,.245)
    for s in (-1,1):
        m.disk(red,s*.614,2.383,-6.698,.033,.079)
        m.block(black,s*.481,2.395,-6.816,.962,.061,.069)
    m.block(jade,0,1.55,7.03,4.63,3.16,.118)
    with m.at(0,0,6.963,180,'Y'):
        m.block(deep,0,1.739,0,3.284,1.614,.066,.148,.02)
        m.trim(gold,0,1.739,.046,3.179,1.511,.12,.021)
        m.label(paper,'NIGHT LINE',0,1.847,.05,1.978,.362)
        m.label(mint,'R O U T E    0 9',0,1.438,.05,1.04,.083)
        for s in (-1,1):
            m.block(bulb,s*1.88,1.559,.055,.054,2.51,.046,.026,.006)


if '--sign-only' not in sys.argv:
    doors()
    for part in objects:
        part.build()
    for font in list(bpy.data.fonts):
        if 'DIN Condensed' in font.filepath:
            bpy.data.fonts.remove(font,do_unlink=True)
    for screen in bpy.data.screens:
        for area in screen.areas:
            for space in area.spaces:
                if space.type=='FILE_BROWSER' and space.params:
                    space.params.directory=b'//'+b' '*96
                    space.params.directory=b'//'
                if space.type=='VIEW_3D':
                    space.region_3d.view_rotation=(.7071068,.7071068,0,0)
                    space.region_3d.view_location=(0,2,1.58)
                    space.region_3d.view_distance=4.95
                    space.overlay.show_overlays=False
                    space.shading.color_type='MATERIAL'
    scene.render.filepath='//renders/'
    path=ASSETS/'nighttrain.glb'
    bpy.ops.export_scene.gltf(filepath=str(path),export_format='GLB',export_yup=True,export_animations=False,
                              export_cameras=False,export_lights=False,export_texcoords=True,export_vertex_color='NONE')
    data=path.read_bytes()
    gltf=json.loads(data[20:20+int.from_bytes(data[12:16],'little')])
    print('Train nodes',gltf['nodes'])
    print('Triangles',sum(gltf['accessors'][p['indices']]['count']//3 for mesh in gltf['meshes'] for p in mesh['primitives']))
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/'nighttrain.blend'),compress=True)


destination()
