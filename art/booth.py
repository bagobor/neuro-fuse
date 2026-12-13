"""Build the Bay 04 observation booth with blender -b -P art/booth.py.

Coordinates use metres and Bevy axes. Set BOOTH_PREVIEW to a directory
to render the control desk and the two instrument close-ups.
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

rng = Random(2004)
carbon = paint('Booth / Viton', '0C1018', .18, .63, .12)
ink = paint('Booth / Ebonite', '171E24', .14, .42, .15)
steel = paint('Booth / Brushed nickel', '85959C', .81, .29, .10)
pewter = paint('Booth / Black steel', '313E48', .68, .36, .11)
deck = paint('Booth / Enamel', '47565D', .32, .49, .14)
mat = paint('Booth / Blotter', '213338', 0, .78, .13)
ivory = paint('Booth / Bakelite', 'C0B395', .08, .44, .19)
white = paint('Booth / Porcelain', 'EEE1BE', .15, .34, .30)
ochre = paint('Booth / Stripe', 'F0882C', .15, .44, .18)
wine = paint('Booth / Cable', '852822', .19, .51, .21)
red = paint('Booth / Standby', 'FF341B', .1, .22, 4.2)
amber = paint('Booth / Record', 'FFAB42', .1, .26, 2.9)
aqua = paint('Booth / Monitor', '66F7D4', .15, .24, 2.15)
dim = paint('Booth / Reticle', '267C70', .1, .47, .93)
blue = paint('Booth / Tungsten', 'CAFAFF', .11, .25, 3.6)
glass = paint('Booth / CRT', '092B2C', .21, .19, .4, .36)
rust = paint('Booth / Amber CRT', '401E12', .15, .23, .37, .24)
warm = paint('Booth / Decay', '934323', .14, .28, .52)
mono = 'Courier New Bold'
bold = 'DIN Condensed Bold'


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
        obj=bpy.data.objects.new(self.name,mesh)
        x,y,z=self.pivot
        obj.location=(x,-z,y)
        scene.collection.objects.link(obj)
        return obj


a=Assembly('BoothBlinkA')
b=Assembly('BoothBlinkB')
m=Assembly('BoothRoom')


def knob(x,y,z,r):
    m.disk(carbon,x,y,z+.006,1.25*r,.02)
    m.disk(steel,x,y,z+.012,r,.02)
    m.disk(ink,x,y,z+.052,.93*r,.04,20)
    m.disk(pewter,x,y,z+.054,.79*r,.01)
    with m.at(x,y,z+.055,rng.uniform(-125,125),'Z'):
        m.rect(white,0,.49*r,.112*r,.72*r,0)
    for j in range(11):
        t=(j-5)*.42
        m.rect(ivory,x+r*1.47*sin(t),y+r*1.47*cos(t),.004,.005,z+.001)


def caution(x,y,z,count,pitch):
    for i in range(count):
        u=x+(i-(count-1)/2)*pitch
        m.flat(ochre,[(u-.45*pitch,y-.36*pitch),(u,y-.36*pitch),(u+.45*pitch,y+.36*pitch),(u,y+.36*pitch)],z)


def crt(x,y,z,scope=False):
    # Glass face, a heavy bezel, analog graticule and two independent phosphor traces.
    with m.at(x,y,z):
        m.block(pewter,0,0,-.29,1.34,1.065,.55,.097,.035,4)
        m.block(steel,0,0,-.063,1.29,1.015,.109,.094,.024,4)
        m.block(ink,0,0,-.025,1.258,.986,.084,.083,.026,5)
        m.block(carbon,0,.058,.022,1.116,.732,.042,.093,.014,6)
        m.block(glass if scope else rust,0,.058,.041,1.048,.675,.032,.080,.012,7)
        lit,sub=(aqua,dim) if scope else (amber,warm)
        for i in range(-5,6):
            m.rect(sub,i*.082,.046,.0015,.416,.058)
        for i in range(-3,4):
            m.rect(sub,0,.046+i*.061,.904,.0015,.058)
        m.label(lit,'04   /   EEG' if scope else '04   /   TRANSFER',-.277,.316,.059,.302,.042,mono)
        m.label(lit,'+00:59.8' if scope else '00:01:00',.284,.31,.059,.32,.049,mono)
        if scope:
            for k in range(2):
                points=[]
                for i in range(195):
                    t=i/194
                    wave=.017*sin(t*81+k)+.008*cos(t*110+k*3)+.006*sin(t*257)
                    for peak in (.21,.55,.81):
                        wave+=(.105*exp(-((t-peak)/.011)**2)-.045*exp(-((t-peak-.014)/.015)**2))*(1.-k*.3)
                    points.append(((t-.5)*.902,.11-.175*k+wave,.063))
                m.cord(lit,points,.0032,4)
            m.label(lit,'ADA    /    LINK ACTIVE',-.21,-.199,.062,.45,.03,mono)
            m.label(lit,'62 Hz',.34,-.199,.062,.144,.03,mono)
        else:
            m.label(lit,'RENEW',-.032,.086,.063,.664,.170)
            for i in range(27):
                xx=(i-13)*.032
                m.rect(lit if i<19 else sub,xx,-.089,.022,.04,.063)
            m.label(lit,'WAIVER    09',-.281,-.199,.062,.302,.034,mono)
            m.label(lit,'STANDBY',.303,-.199,.062,.214,.034,mono)
        for i in range(54):
            m.rect(sub,0,.058+(i-26.5)*.0116,.986,.0005,.061)
        for sign in (-1,1):
            m.screw(sign*.579,.423,.018)
            m.screw(sign*.579,-.417,.018)
        for i in range(15):
            m.rect(carbon,-.474+i*.031,-.385,.016,.059,.019)
        m.label(ivory,'S Y N C',.062,-.391,.02,.12,.021)
        for i in range(6):
            m.disk(lit if i in (0,3) else sub,.178+.031*i,-.389,.023,.009,.009,8)
        knob(.434,-.385,.019,.05)
    a.disk(red,x+.052,y+.321,z+.063,.014,.007)


def racks():
    # Four slotted instrument cabinets flank the sliding observation port.
    for s in (-1,1):
        for col in [2.2,3.64]:
            inner=col<3
            dz=-.93 if inner else -1.09
            x=s*col
            m.block(ink,x,1.935,dz,1.4,3.87,.71,.088,.046,2)
            face=dz+.37
            for k in (-1,1):
                m.block(steel,x+k*.664,1.94,face,.035,3.68,.058,.009,.007)
                for n in range(17):
                    m.disk(carbon,x+k*.664,.19+n*.217,face+.031,.008,.005,6)
            if inner:
                if s<0:
                    crt(-2.2,1.826,-.365,True)
                    crt(-2.2,2.963,-.372)
                    for k in range(4):
                        m.block(pewter,-2.2,1.026+k*.059,-.449,1.23,.046,.132,.01,.008)
                else:
                    crt(2.2,2.965,-.37,True)
                    m.block(carbon,2.2,1.70,-.523,1.318,1.478,.14,.085,.025,3)
                    m.block(deck,2.2,1.70,-.48,1.237,1.399,.060,.057,.017,3)
                    for h in [-1,1]:
                        for v in [-1,1]:
                            m.screw(2.2+h*.58,1.70+v*.633,-.45,.016)
                            m.rect(ochre,2.2+h*.51,1.70+v*.636,.060,.009,-.449)
                    m.label(ivory,'V O I C E     /     0 4',2.2,2.358,-.449,.41,.029)
                m.block(pewter,x,3.616,-.5,1.29,.184,.16,.021,.014)
                m.label(white,'MONITOR  A' if s<0 else 'AUDIO  B',x-.318,3.612,-.419,.41,.065)
                for j in range(12):
                    u=x+.124+.039*j
                    m.rect(carbon,u,3.622,.021,.067,-.416)
                    if j%5!=0:
                        (a if j%2 else b).rect(amber,u,3.622,.019,.034,-.414)
                continue
            for j in range(8):
                yy=.323+j*.447
                m.block(pewter,x,yy,face,1.22,.416,.071,.021,.013)
                for h in [-1,1]:
                    m.block(ink,x+h*.566,yy,face+.068,.044,.28,.12,.011,.008)
                if j%3==0:
                    for i in range(8):
                        m.block(ink,x-.441+i*.128,yy,face+.044,.11,.324,.05,.011,.008)
                        m.rect(steel,x-.441+i*.128,yy+.064,.069,.014,face+.070)
                        (a if i%3 else b).rect(red if i%7==0 else aqua,x-.441+i*.128,yy-.063,.041,.009,face+.071)
                elif j%3==1:
                    m.block(carbon,x,yy+.045,face+.04,1.00,.192,.025,.018)
                    for i in range(33):
                        for k in range(3):
                            m.rect(rng.choice([ink,ink,ink,amber,dim,dim,aqua]),x+(i-16)*.029,yy+.089-.045*k,.018,.024,face+.055)
                    m.label(ivory,('MEMORY     '+str(24+j)) if s<0 else 'INHIBIT    '+str(24+j),x-.28,yy-.114,face+.039,.36,.036,mono)
                    for i in range(4):
                        m.disk(red if i==1 else ink,x+.19+i*.078,yy-.11,face+.06,.024,.028,10)
                else:
                    for i in range(9):
                        m.rect(carbon,x-.185,yy-.128+i*.032,.57,.016,face+.04)
                    for i in range(3):
                        knob(x+.191+i*.138,yy-.011,face+.039,.041)
        # Patch cords sag between steel sockets on the outer racks.
        for j in range(5):
            x=s*(3.26+j*.154)
            y=2.637-j*.042
            for py in (y,y-.941):
                m.disk(carbon,x,py,-.534,.047,.142)
                m.disk(steel,x,py,-.454,.026,.093)
            m.lead(wine if j%2 else carbon,[(x,y,-.454),(x+s*.15,y,-.195),(x+s*.41,y-.83,-.206),(x+s*.154,y-1.083,-.284),
                                        (x-s*.11,y-1.31,-.361),(x,y-.94,-.244),(x,y-.941,-.454)],.022)


def desk():
    # A low apron keeps the central paper rest at exactly .95 m.
    m.block(ink,0,.834,0,5.,.204,1.4,.046,.021,3)
    m.block(pewter,0,.793,.701,4.88,.087,.014,.02,.005)
    m.block(mat,0,.943,0,1.748,.014,1.318,.003)
    m.block(carbon,0,.44,-.51,3.5,.68,.16,.067,.025)
    for j in range(7):
        m.rect(pewter,0,.16+j*.076,2.03,.044,-.428)
    for s in (-1,1):
        m.block(pewter,1.843*s,.369,-.008,1.136,.74,1.235,.101,.027,2)
        m.block(carbon,1.843*s,.081,-.014,1.19,.164,1.264,.033,.012)
        for j in range(3):
            y=.26+j*.167
            m.block(ink,s*1.843,y,.614,1.003,.148,.032,.015,.006)
            m.block(steel,s*1.843,y+.007,.644,.27,.044,.05,.012,.009)
            m.rect(aqua if j==2 else dim,s*1.843-.411,y,.052,.014,.632)
        with m.at(0,.95,0,-90):
            for k in (-1,1):
                m.rect(steel,.802*s,.595*k,.045,.002,.001)
                m.rect(steel,.822*s,.58*k,.002,.03,.001)
            for j in range(33):
                m.rect(pewter,.819*s,.033*(j-16),.012 if j%4 else .026,.0016,.001)
            for j in range(20):
                x=s*rng.uniform(.432,.745)
                y=rng.uniform(-.52,.51)
                with m.at(x,y,.0004,rng.uniform(-40,40),'Z'):
                    m.rect(pewter,0,0,rng.uniform(.006,.051),.0007,0)
            m.block(deck,s*1.67,0,.002,1.554,1.326,.044,.054,.016,2)
            m.block(steel,s*.889,0,.003,.02,1.29,.02,.005)
            m.block(carbon,s*1.665,.153,.023,1.46,.457,.032,.018,.006)
            for i in range(12):
                x=s*(1.022+.118*i)
                m.block(pewter,x,.153,.039,.109,.423,.023,.011,.004)
                m.rect(ink,x,.126,.022,.199,.051)
                for k in range(7):
                    m.rect(steel,x-.034,.048+.027*k,.011,.003,.052)
                m.block(ivory if i%4 else ochre,x,.06+.018*((i*17)%9),.065,.072,.032,.035,.006,.005)
                for k in range(3):
                    t=.258+.03*k
                    m.rect(carbon,x,t,.066,.019,.051)
                    if (i+k)%5!=1:
                        m.rect(amber if i%3 else dim,x,t,.059,.012,.052)
            for k in (-1,1):
                m.screw(s*2.391,k*.601,.024)
                m.screw(s*.948,k*.601,.024)
    with m.at(0,.95,0,-90):
        # Staggered high-profile key caps and a wider return key.
        m.block(ink,-1.665,-.346,.027,1.453,.477,.047,.048,.014,3)
        for row,letters in enumerate(['1234567890','QWERTYUIOP','ASDFGHJKL','ZXCVBNM']):
            for col,ch in enumerate(letters):
                x=-2.239+col*.117+row*.029
                y=-.186-.098*row
                m.block(ink,x,y,.066,.109,.089,.04,.013,.007)
                m.block(ivory if row else deck,x,y,.088,.101,.081,.031,.009,.007)
                m.label(ink if row else white,ch,x,y,.104,.017,.024,mono)
        for i in range(4):
            m.block(wine if i==3 else deck,-1.072,-.186-.098*i,.082,.136,.081,.042,.011,.006)
        m.block(ivory,-1.298,-.48,.077,.257,.082,.047,.011,.008)
        m.label(ink,'ENTER',-1.298,-.48,.102,.127,.025)
        m.label(ivory,'RELAY      04',-1.709,-.621,.025,.314,.022,mono)
        for j in range(2):
            u=1.19+.488*j
            m.block(ink,u,-.24,.033,.442,.281,.046,.024,.01,2)
            m.block(rust,u,-.234,.056,.396,.203,.025,.023,.006)
            for k in range(21):
                t=(k-10)*.092
                m.rect(red if k>16 else ivory,u+.174*sin(t),-.346+.163*cos(t),.007,.017 if k%5==0 else .009,.071)
            t=.45 if not j else -.63
            m.cord(amber,[(u,-.326,.073),(u+.161*sin(t),-.33+.163*cos(t),.073)],.004,5)
            m.disk(steel,u,-.318,.077,.016,.006)
            m.label(white,'RX' if j else 'TX',u,-.246,.072,.037,.024)
        for k in range(8):
            x=1.033+k*.116
            y=-.49
            m.disk(carbon,x,y,.031,.045,.021,10)
            m.disk(steel,x,y,.044,.032,.012,8)
            dy=-.033 if k in [1,3,4] else .028
            m.cord(steel,[(x,y,.04),(x,y+dy,.105)],.009,7)
            m.cord(ochre if k in [0,1,4] else ivory,[(x,y+dy*.9,.084),(x,y+dy,.12)],.017,8)
        m.label(ivory,'OVERRIDE',2.15,-.598,.025,.328,.034,mono)
        m.block(ink,2.147,-.32,.044,.383,.452,.05,.021,.01)
        for s in (-1,1):
            m.rect(carbon,2.147+s*.074,-.32,.042,.329,.071)
            for j in range(11):
                m.rect(ivory,2.147+s*.143,-.46+.028*j,.038 if j%5==0 else .022,.003,.072)
        for s in (-1,1):
            x=s*1.254
            m.block(carbon,x,.505,.036,.592,.182,.024,.027,.008)
            for j in range(6):
                m.block(rng.choice([wine,ivory,pewter]),x+(j-2.5)*.089,.505,.073,.068,.098,.05,.01,.009)
            for j in range(5):
                knob(s*(1.661+j*.153),.505,.029,.044)
    m.label(ivory,'NEURO    /    FUSE',0,.799,.711,.592,.034,mono)
    for s in [-1,1]:
        for i in range(19):
            x=s*(.537+.089*i)
            m.rect(carbon,x,.794,.061,.024,.710)
            (a if (i%3==1) else b).rect(amber if s>0 else aqua,x,.794,.053,.011,.711)
    lever=Assembly('BoothOverride',(2.147,1.019,.32))
    for s in [-1,1]:
        x=2.147+s*.074
        lever.cord(steel,[(x,1.01,.32),(x,1.178,.253)],.015,8)
    lever.cord(wine,[(2.014,1.178,.253),(2.28,1.178,.253)],.037,14)
    for i in range(6):
        x=2.042+.04*i
        lever.cord(red if i==1 else carbon,[(x,1.178,.253),(x+.009,1.178,.253)],.038,14)
    lever.build()


def aperture():
    m.block(pewter,0,.485,-1.5,3.38,1.005,.213,.025,.009)
    m.block(ink,0,3.711,-1.5,3.43,1.089,.195,.044,.021)
    m.block(steel,0,1.003,-1.362,3.067,.066,.212,.017,.009)
    m.block(deck,0,3.232,-1.341,3.147,.146,.29,.031,.013)
    m.block(ink,0,3.422,-1.268,2.221,.353,.19,.05,.027,3)
    m.label(white,'OBSERVATION  BAY',-.204,3.422,-1.171,1.186,.153)
    m.rect(ochre,.703,3.422,.495,.239,-1.169)
    m.label(ink,'04',.703,3.422,-1.168,.258,.163,'DIN Alternate Bold')
    m.block(ink,0,3.117,-1.183,1.98,.099,.101,.022,.009)
    m.rect(blue,0,3.109,1.789,.019,-1.131)
    m.block(ink,0,1.047,-1.169,2.78,.089,.069,.012,.005)
    m.rect(dim,0,1.045,2.646,.018,-1.133)
    for s in [-1,1]:
        m.block(steel,s*1.544,2.10,-1.429,.139,2.213,.302,.034,.013)
        m.block(carbon,s*1.503,2.10,-1.242,.101,2.171,.118,.021,.014)
        m.rect(amber,s*1.475,2.10,.008,1.961,-1.181)
        for i in range(10):
            m.block(ink,s*1.494,1.19+i*.202,-1.171,.061,.063,.026,.007)
            m.screw(s*1.493,1.193+i*.202,-1.156)
        for j in range(7):
            x=s*(.21+j*.141)
            m.block(pewter,x,1.157,-1.087,.131,.109,.159,.011,.005)
            for k in range(3):
                m.rect(ink,x,.124*k/3+1.114,.083,.019,-1.006)
                if j%3==k:
                    (a if k==2 else b).rect(red if j%2==0 else amber,x,.124*k/3+1.114,.071,.011,-1.004)
        x=s*2.25
        panel=Assembly('BoothShutter'+('L' if s<0 else 'R'),(x,2.1,-1.63))
        panel.block(carbon,x,2.1,-1.631,1.5,2.24,.052,.016)
        for i in range(8):
            y=1.166+i*.267
            panel.block(pewter,x,y,-1.601,1.456,.259,.037,.017,.008)
            panel.rect(ink,x,y-.081,1.368,.025,-1.58)
            panel.rect(steel,x,y+.084,1.368,.009,-1.58)
        for i in (-1,1):
            panel.block(deck,x+i*.638,2.1,-1.56,.084,2.13,.062,.019,.013)
            for j in range(10):
                panel.screw(x+i*.638,1.169+j*.206,-1.526)
        panel.block(carbon,x,2.1,-1.566,1.1,.437,.091,.04,.012)
        panel.label(ochre,'BAY' if s<0 else '04',x,2.1,-1.518,.54,.232)
        panel.rect(red,x-.708*s,2.1,.014,2.105,-1.522)
        panel.build()
    m.block(ink,0,1.02,-.813,2.89,.102,.209,.028,.01)
    for s in [-1,1]:
        caution(.859*s,1.02,-.706,9,.088)
    m.label(ivory,'KEEP CLEAR',0,1.018,-.707,.487,.041,mono)


def room():
    m.block(ink,0,-.087,1.2,9.5,.166,13.85)
    m.block(ink,0,4.328,1.2,9.5,.165,13.85)
    m.block(ink,0,2.1,-5.96,9.5,4.32,.22)
    m.block(ink,0,2.1,7.94,9.5,4.32,.22)
    for j in range(9):
        x=(j-4)*1.024
        m.block(pewter,x,2.1,-5.801,1.004,4.18,.145,.071,.018)
        m.block(ink,x,2.1,-5.724,.91,3.86,.063,.10,.019)
        for i in range(23):
            m.rect(carbon,x,0.329+i*.155,.82,.028,-5.688)
        if j!=4:
            m.rect(red if j in (2,6) else dim,x,2.11,.015,3.14,-5.686)
        for k in range(9):
            m.block(pewter,x,-.028,-5.+k*1.5,1.003,.063,1.482,.02)
    for s in [-1,1]:
        m.block(ink,s*4.684,2.1,1.,.21,4.32,13.6)
        for j in range(8):
            z=-5.25+j*1.73
            m.block(pewter,s*4.514,2.11,z,.168,4.12,1.706,.044,.012)
            m.block(carbon,s*4.345,2.11,z,.213,4.12,.17,.029,.009)
            m.block(steel,s*4.275,2.11,z,.106,3.74,.093,.019,.007)
            m.block(amber if j%2 else dim,s*4.212,2.11,z,.025,2.85,.029)
            if j>=4:
                for k in range(6):
                    m.block(ink,s*4.381,1.+k*.18,z+.816,.155,.12,1.228)
        for i in range(5):
            x=s*(1.915+i*.415)
            m.cord(pewter if i!=2 else wine,[(x,4.09,-5.801),(x,4.09,7.689)],.072+.029*(i%3),12)
        for i in range(4):
            x=s*(2.68+.105*i)
            m.lead(wine if i==2 else carbon,[(x,3.38,-.901),(x,4.196,-.719),(x+s*.91,3.7,-.391),(x+s*1.098,4.14,.072)],.03)
        for i in range(3):
            x=s*(2.5+.26*i)
            m.lead(ink if i%2 else carbon,[(x,3.98,-5.755),(x-s*.55,3.833,-4.121),(x+s*.54,1.732,-4.1),(x,0.,-3.384)],.04)
        for j in range(8):
            z=-4.83+j*1.623
            m.block(pewter,s*.823,4.13,z,.335,.205,1.389,.043,.013)
            m.block(blue if j%3!=0 else dim,s*.823,4.009,z,.234,.042,1.242)
        m.block(carbon,s*1.11,.004,2.23,.045,.012,4.36)
        m.block(ochre,s*1.16,.004,2.23,.017,.012,4.36)
        for k in range(11):
            m.block(ink,s*1.4,.002,.7+k*.33,.159,.008,.165)
    # Overhead cable trays cross the operator booth above the camera.
    for z in (-1.13,1.75,5.43):
        m.block(ink,0,4.063,z,9.12,.278,.243,.074,.026)
        m.block(pewter,0,3.936,z,8.69,.104,.305,.041,.016)
        for i in range(31):
            m.rect(steel,(i-15)*.26,3.944,.107,.013,z+.156)


room()
racks()
desk()
aperture()
for part in [m,a,b]:
    part.build()

bpy.ops.export_scene.gltf(filepath=str(ASSETS/'booth.glb'),export_format='GLB',
    export_yup=True,export_cameras=False,export_lights=False,export_texcoords=False,
    export_animations=False)
for area in bpy.context.screen.areas:
    if area.type=='VIEW_3D':
        space=area.spaces.active
        space.region_3d.view_location=(0,.8,1.9)
        space.region_3d.view_distance=7.9
        space.region_3d.view_rotation=(.7071068,.7071068,0,0)
        space.overlay.show_overlays=False
        space.shading.color_type='MATERIAL'
bpy.ops.wm.save_as_mainfile(filepath=str(ART/'booth.blend'),compress=True)


def preview(folder):
    def xyz(p):
        return Vector((p[0],-p[2],p[1]))

    def point(ob,position,target):
        ob.location=xyz(position)
        ob.rotation_euler=(xyz(target)-ob.location).to_track_quat('-Z','Y').to_euler()

    scene.world=bpy.data.worlds.new('Observation')
    scene.world.node_tree.nodes.get('Background').inputs['Color'].default_value=(.012,.014,.028,1)
    for label,position,target,rgb,power,size in [
        ('Bay',(0,3.43,-3.45),(0,1.88,-5.81),(.026,.52,1.),140.,2.7),
        ('Pilot',(.31,3.7,.32),(0,.8,0),(1.,.74,.51),108.,2.8),
        ('Handset',(3.57,2.44,1.38),(2.2,1.6,-.45),(1.,.09,.053),42.,1.79),
        ('Data',(-3.3,2.41,1.25),(-1.62,1.4,-.73),(.04,.71,.9),95.,1.65),
        ('Rim',(0,2.3,4.21),(0,1.,0.),(.23,.41,.56),112.,3.22)
    ]:
        light=bpy.data.lights.new(label,'AREA')
        light.energy,light.color,light.size=power,rgb,size
        obj=bpy.data.objects.new(label,light)
        scene.collection.objects.link(obj)
        point(obj,position,target)
    # Only preview the player's actual props after the clean scene has been exported.
    for name,position,scale,tilt in [('intercom',(2.2,1.7,-.241),.68,0),('waiver',(0,1.034,.06),.655,-90)]:
        original=set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(ASSETS/(name+'.glb')))
        for obj in set(bpy.data.objects)-original:
            if not obj.parent:
                obj.location=xyz(position)
                obj.scale=(scale,)*3
                obj.rotation_mode='XYZ'
                obj.rotation_euler=(radians(tilt),0,0)
    cam=bpy.data.cameras.new('Camera')
    camera=bpy.data.objects.new('Camera',cam)
    scene.collection.objects.link(camera)
    scene.camera=camera
    scene.render.engine='CYCLES'
    scene.cycles.samples=2
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1280
    scene.render.resolution_y=720
    scene.render.resolution_percentage=100
    for name,origin,target,lens in [
        ('booth',(-.31,2.46,5.7),(0,1.76,-.36),31),
        ('scope',(-1.34,1.64,1.68),(-2.12,1.78,-.331),45),
        ('desk',(-.6,2.56,1.35),(-.32,.97,-.03),39),
        ('link',(1.15,1.76,1.61),(2.23,1.69,-.29),35),
        ('closed',(.21,1.92,2.65),(0,2.08,-1.33),35)
    ]:
        if name=='closed':
            bpy.data.objects['BoothShutterL'].location.x=-.75
            bpy.data.objects['BoothShutterR'].location.x=.75
        cam.lens=lens
        point(camera,origin,target)
        scene.render.filepath=str(Path(folder)/(name+'.png'))
        bpy.ops.render.render(write_still=True)


if folder:=os.getenv('BOOTH_PREVIEW'):
    preview(folder)
