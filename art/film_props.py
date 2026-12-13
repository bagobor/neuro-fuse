"""Separate moving parts for the six flashback scenes. Run with Blender."""
from pathlib import Path
import sys

ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT))
sys.dont_write_bytecode=True
from evidence import Prop,Vector,waiver,recorder,intercom,collection,export,BLUE,STAMP,SPARK,bpy
from collections import defaultdict

class Moving(Prop):
    def __init__(self,name):
        super().__init__(name)
        self.paths=[]
    def line(self,mat,path,r,n=6):
        if self.name=='Renewal' and mat==BLUE:
            self.paths.append([Vector((x,-d,y)) for x,y,d in path])
        else:
            super().line(mat,path,r,n)
    def save(self,stem,offset):
        center=Vector((0,0,0))
        for i in range(3):
            axis=[v[i] for v in self.vertices]
            center[i]=(max(axis)+min(axis))*.5
        print("PIVOT",stem,center)
        if self.paths:
            with (ROOT.parent/'assets'/'ink.path').open('w') as out:
                for i,stroke in enumerate(self.paths):
                    for v in stroke:
                        x,y,z=v-center
                        out.write(f"{i} {x:.6f} {z:.6f} {-y:.6f}\n")
        def group(m,f):
            p=sum((self.vertices[j] for j in f),Vector((0,0,0)))/len(f)
            d=-p.y
            if stem=='recorder':
                if d>.34 and (abs(p.x)-.183)**2+(p.z-.319)**2<.095**2:
                    return 'SpoolL' if p.x<0 else 'SpoolR'
                if d>.0 and p.z>.72: return 'TapeKeys'
            if stem=='waiver' and m==STAMP: return 'Approved'
            if stem=='intercom':
                if m==SPARK: return 'FuseSpark'
                if p.z<-.5: return 'LooseWire'
            return 'Film'+self.name
        groups=defaultdict(list)
        for face,mat in zip(self.faces,self.slots):
            groups[group(mat,face)].append((face,mat))
        col=collection("Movie "+stem)
        for name,faces in groups.items():
            origin=Vector((0,0,0))
            if name.startswith("Spool"):origin=Vector((-.183 if name=='SpoolL' else .183,-.34,.319))-center
            if name in ("LooseWire","FuseSpark"):origin=Vector((0,-.215,-.475))-center
            part=Prop(name,origin)
            indices={}
            for f,m in faces:
                for j in f:
                    if j not in indices:
                        indices[j]=len(part.vertices)
                        part.vertices.append(self.vertices[j]-center-origin)
                part.face([indices[j] for j in f],m)
            part.build(col)
        export(col,"film_"+stem)
        for ob in col.objects: ob.location.x+=offset

for generate in [waiver,recorder,intercom]: generate(Moving)
bpy.ops.wm.save_as_mainfile(filepath=str(ROOT/'film_props.blend'),compress=True)
