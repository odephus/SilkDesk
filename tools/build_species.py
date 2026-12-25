"""Original SilkDesk Wolf & Jumping Spider specimen models.
Generate both: blender --background --factory-startup --python tools/build_species.py
All geometry, vertex colors and procedural surface details created locally.
"""
from pathlib import Path
import math, random, struct, json
import bpy
from mathutils import Vector

PI = math.pi
TAU = 2*PI
def lerp(a,b,t): return a+(b-a)*t
def clamp(v,a=0,b=1): return max(a,min(b,v))
def mix(a,b,t): return tuple(lerp(x,y,clamp(t)) for x,y in zip(a,b))
def rgba(c): return tuple(int(clamp(v,0,255)+.5) for v in c)+(255,)
def smooth(x): return clamp(x)**2*(3-2*clamp(x))
def linear(v): v=v/255; return v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4

class Mesh:
    def __init__(self): self.v=[];self.c=[];self.f=[]
    def vert(self,p,col):
        self.v.append(tuple(p));self.c.append(rgba(col));return len(self.v)-1
    def tri(self,a,b,c): self.f.append((a,b,c))
    def append(self,other,transform=None,groups=None,group=None):
        idx=len(self.v); self.v.extend(transform(p) if transform else p for p in other.v)
        self.c.extend(other.c);self.f.extend(tuple(i+idx for i in f) for f in other.f)
        if groups is not None: groups.setdefault(group,[]).extend(range(idx,len(self.v)))
    def rings(self,steps,sides,fn):
        # +X longitudinal. Ring order and caps are outward-facing.
        beg=len(self.v)
        for i in range(steps+1):
            for j in range(sides):
                p,c=fn(i/steps,j*TAU/sides)
                self.vert(p,c)
        for i in range(steps):
            for j in range(sides):
                a=beg+i*sides+j;b=beg+i*sides+(j+1)%sides
                self.tri(a,b,a+sides); self.tri(b,b+sides,a+sides)
        for ring,direction in [(0,0),(steps,1)]:
            ids=[beg+ring*sides+j for j in range(sides)]
            p=tuple(sum(self.v[k][axis] for k in ids)/sides for axis in range(3))
            c=tuple(sum(self.c[k][axis] for k in ids)/sides for axis in range(3))
            cap=self.vert(p,c)
            for j in range(sides):
                a,b=ids[j],ids[(j+1)%sides]
                self.tri(cap,a,b) if direction else self.tri(cap,b,a)
    def object(self,name,material=None):
        data=bpy.data.meshes.new(name+" topology")
        data.from_pydata(self.v,[],self.f);data.update()
        color=data.color_attributes.new(name="Bark",type='FLOAT_COLOR',domain='POINT')
        for i,c in enumerate(self.c):
            color.data[i].color=(*(linear(v) for v in c[:3]),1)
        for p in data.polygons:p.use_smooth=True
        obj=bpy.data.objects.new(name,data);bpy.context.collection.objects.link(obj)
        if material: data.materials.append(material)
        return obj

def _hash3(x,y,z):
    q=(x*73856093)^(y*19349663)^(z*83492791)
    q=(q^(q>>13))*1274126177
    return ((q^(q>>16))&0xffffff)/0xffffff

def _value(x,y,z):
    ix,iy,iz=math.floor(x),math.floor(y),math.floor(z)
    fx,fy,fz=smooth(x-ix),smooth(y-iy),smooth(z-iz)
    def row(j,k):return lerp(_hash3(ix,iy+j,iz+k),_hash3(ix+1,iy+j,iz+k),fx)
    return lerp(lerp(row(0,0),row(1,0),fy),lerp(row(0,1),row(1,1),fy),fz)

def marbling(x,y,z):
    # Related-scale stochastic growth of pale scales instead of smooth sinusoidal clouds.
    m=(_value(x*.38,y*.38,z*.38)-.5)*1.04
    m+=(_value(x*.86+11,y*.91,z*.86)-.5)*.71
    m+=(_value(x*1.95,y*2.1+17,z*2.1)-.5)*.42
    return m

def fiber(x,y,z):
    # Tiny elongated surface scales following the longitudinal body axis.
    return _value(x*1.9+4,y*6.1,z*6.1)

def cuticle(col,p,kind):
    x,y,z=p
    f=fiber(x,y,z)
    gray=(180,178,164) if kind=="darwin" else ((202,199,184) if kind=="jumping" else (185,155,117))
    # Remain predominantly substrate-coloured, with broken individual pale setae.
    c=tuple(v*(.80+.31*f) for v in col)
    return mix(c,gray,smooth((f-.70)/.28)*(.23 if kind=="darwin" else .17))


def ellipsoid(mesh,center,radius,col,steps=16,sides=24,pattern=None):
    cx,cy,cz=center;rx,ry,rz=radius
    def sample(t,a):
        q=math.cos(PI*(1-t));r=max(.008,math.sin(PI*t))
        p=(cx+rx*q,cy+ry*r*math.cos(a),cz+rz*r*math.sin(a))
        return (p,pattern(p,t,a) if pattern else col)
    mesh.rings(steps,sides,sample)

def hair(mesh,p,normal,length,col,width=.048):
    p=Vector(p);n=Vector(normal).normalized();a=n.cross(Vector((0,0,1)))
    if a.length<.1:a=n.cross(Vector((1,0,0)))
    a.normalize();b=n.cross(a)
    apex=p+n*length+(a*random.uniform(-.25,.25)+b*random.uniform(-.5,.5))*length
    ids=[mesh.vert(p+a*width,col),mesh.vert(p+b*width,col),mesh.vert(p-a*width,col)]
    d=mesh.vert(apex,mix(col,(178,165,141),.28))
    mesh.tri(ids[0],ids[1],d);mesh.tri(ids[1],ids[2],d);mesh.tri(ids[2],ids[0],d)


# Two taxon-specific original models (Lycosidae and Phidippus audax-inspired Salticidae).
def build_geometry(kind):
    jump=kind=="jumping"
    body=Mesh(); eye_faces=[]; jaw_faces=[]
    def abdominal(t,a):
        x=(-21.8+23.1*t) if jump else (-26.5+30.2*t)
        k=max(.025,math.sin(PI*t))**(.62 if jump else .52)
        y=(9.5 if jump else 10.15)*math.cos(a)*k*(1+.045*math.sin(3*a+t*3))
        z=(8.3 if jump else 8.8)+math.sin(a)*k*(7.0 if jump else 7.2)
        if z<8:z=8+(z-8)*.63
        m=marbling(x,y,z)
        if jump:
            col=mix((10,11,14),(42,38,33),smooth((m+.35)/.85)*.73)
            # Pale abdominal central patch and pair of posterior flecks, as in bold jumping spiders.
            diamond=1-(abs(x+9.1)/3.35+abs(y)/3.45)
            rear=1-((x+16.7)/2.0)**2-((abs(y)-4.0)/1.65)**2
            spot=smooth((max(diamond,rear)+m*.21+.07)*4.2)
            col=mix(col,(223,220,207),spot*clamp((z-9)/3.3)*(.77+.23*fiber(x,y,z)))
        else:
            col=mix((40,31,26),(114,89,63),smooth((m+.55)/1.1)*.76)
            # Narrow dorsal dark spear and transverse camel-hair chevrons.
            spine=math.exp(-(y/(2.7+1.5*math.sin(PI*t)))**2)
            chevron=.5+.5*math.sin(x*1.12-abs(y)*.71+.68*m)
            col=mix(col,(26,23,21),spine*.54)
            col=mix(col,(172,144,107),smooth((chevron-.72)/.24)*(.28+.45*spine)*max(0,math.sin(a)))
            col=mix(col,(154,139,116),smooth((m-.10)/.23)*.24)
        return ((x,y,z),cuticle(col,(x,y,z),kind))
    def head(t,a):
        k=max(.018,math.sin(PI*t))**(.42 if jump else .63)
        x=(-2.85+20.1*t) if jump else (-3.0+21.35*t)
        y=math.cos(a)*k*(10.0 if jump else 8.7)
        # Salticid's upright box-like eye-bearing carapace; lycosid's flatter raised thorax.
        squareness=(math.copysign(abs(math.sin(a))**.53,math.sin(a)) if jump else math.sin(a))
        z=(8.7 if jump else 7.9)+squareness*k*(9.2 if jump else 6.4)
        if z<8:z=8+(z-8)*.54
        m=marbling(x,y,z)
        if jump:
            col=mix((8,10,13),(51,47,39),smooth((m+.5)/1.1)*.48)
            pale=math.exp(-((abs(y)-8.8)/1.15)**2)*(.44+.25*m+.24*fiber(x,y,z))
            col=mix(col,(183,181,166),pale)
        else:
            ro=math.atan2(y,x-5)
            col=mix((34,26,20),(104,78,51),.38+.19*math.sin(ro*10)+.28*m)
            stripe=math.exp(-(y/1.35)**2)
            borders=math.exp(-((abs(y)-6.75)/.84)**2)
            col=mix(col,(181,151,111),clamp(.80*stripe+.65*borders)*max(0,math.sin(a))*(.78+.22*fiber(x,y,z)))
        return ((x,y,z),cuticle(col,(x,y,z),kind))
    body.rings(36,48,abdominal);body.rings(32,48,head)
    ellipsoid(body,(-1.8,0,7.5),(3.0,2.8,2.7),(63,46,32) if not jump else (24,21,20),12,20)
    ellipsoid(body,(6,0,5.6),(8.4,6.8,1.75),(62,47,36) if not jump else (20,20,23),12,22)
    roots=([(11.6,6.3,8),(7.8,8.4,8),(3.4,8.7,7.8),(-.8,6.8,7.4)] if jump else
           [(12.0,5.4,6.9),(7.7,7.2,7.2),(3.0,7.6,7.2),(-1.0,6.0,6.8)])
    def eye(center,r):
        cx,cy,cz=center;rx,ry,rz=r
        # Recess socket behind the exposed black lens; never bury the eye in an opaque sphere.
        ellipsoid(body,(cx-rx*.36,cy,cz-rz*.20),(rx*.80,ry*1.02,rz*.98),(29,27,23) if jump else (66,48,31),10,20)
        begin=len(body.f)
        def pigmentation(p,t,a):
            q=(p[0]-cx)/rx;u=(p[1]-cy)/ry;v=(p[2]-cz)/rz
            shine=math.exp(-((q-.76)/.22)**2-((u+.34)/.27)**2-((v-.83)/.24)**2)
            ring=(max(0,(.7-q))*.065)
            return mix((8,10,13) if jump else (12,10,10),(171,183,180),clamp(shine*.83+ring))
        ellipsoid(body,(cx+rx*.29,cy,cz+rz*.16),(rx*.96,ry,rz),(10,10,12),18,28,pigmentation)
        eye_faces.extend(range(begin,len(body.f)))
    for side in [-1,1]:
        dark=(39,38,33) if jump else (91,66,42)
        for x,y,z in roots:
            ellipsoid(body,(x,side*y,z),(2.2,1.75,1.7),dark,10,16)
        start=len(body.f)
        def iridescence(p,t,a):
            f=smooth(.51+.46*math.sin(a*1.7+t*2.4))
            col=mix((33,91,82),(47,128,143),f)
            return mix(col,(14,48,39),.37*(1-max(0,math.sin(a))))
        ellipsoid(body,(16.1,side*1.6,6.6),(2.45,1.75,1.95),(39,82,79) if jump else (53,32,22),14,20,iridescence if jump else None)
        ellipsoid(body,(17.7,side*1.68,6.4),(1.45,1.17,1.4),(44,101,94) if jump else (54,34,22),14,20,iridescence if jump else None)
        if jump:jaw_faces.extend(range(start,len(body.f)))
        palpc=(17.2 if jump else 17.4,side*(4.6 if jump else 4.0),6.75)
        ellipsoid(body,palpc,(2.4,1.15 if jump else .9,1.6 if jump else .95),(152,144,130) if jump else (110,80,53),12,20)
        tip=(19.0 if jump else 19.0,side*(4.8 if jump else 4.32),6.2)
        ellipsoid(body,tip,(1.4,.8,.8),(83,79,68) if jump else (77,51,35),10,14)
        if jump:
            for x,y,z,rx,ry,rz in [(16.05,2.85,13.2,2.65,2.62,2.95),(14.7,7.05,12.75,1.75,1.60,1.9),(9.20,8.8,15.4,.68,.70,.73),(4.5,8.65,14.6,1.05,1.01,1.1)]:
                eye((x,side*y,z),(rx,ry,rz))
        else:
            # Eye arrangement: four tiny anterior eyes (two each side),
            # two large median eyes and two medium rear-lateral eyes.
            for x,y,z,rx,ry,rz in [(17.25,1.15,9.5,.59,.58,.62),(16.5,3.2,9.85,.68,.65,.69),(14.6,2.50,12.6,1.70,1.47,1.59),(10.8,5.4,12.8,1.06,.98,1.0)]:
                eye((x,side*y,z),(rx,ry,rz))
        spinx=-20.0 if jump else -25.2
        ellipsoid(body,(spinx,side*.9,5.55),(1.6,.65,.82),dark,9,14)
        # Short front palpal bristles and facial setae, delicate rather than cartoon fur.
        for n in range(130 if jump else 55):
            t=random.uniform(-1,1);a=random.random()*TAU
            r=math.sqrt(max(0,1-t*t));pt=(palpc[0]+2.4*t,palpc[1]+1.12*r*math.cos(a),palpc[2]+1.35*r*math.sin(a))
            hair(body,pt,(t,r*math.cos(a),r*math.sin(a)),random.uniform(.36,.76), (194,186,168) if jump else (154,114,75),.045)
    for surf,count in [(abdominal,940 if jump else 720),(head,820 if jump else 550)]:
        for j in range(count):
            t=random.uniform(.035,.96);a=random.uniform(-.25,PI+.25)
            p,col=surf(t,a)
            if surf==head and t>.68 and abs(p[1])<8.6 and p[2]>9:continue
            n=(.25*math.cos(t*PI),math.cos(a),math.sin(a))
            hair(body,p,n,random.uniform(.28,.91 if jump else .72),mix(col,(191,186,168) if jump else (184,152,108),random.uniform(.08,.38)),.038)
    legs=[]
    for i in range(3):
        mesh=Mesh()
        radius=[[(0,.64),(.10,.88),(.27,1),(.60,.87),(.86,.69),(.96,.55),(1,.49)],
                [(0,.66),(.10,.93),(.25,.95),(.55,.80),(.83,.54),(1,.36)],
                [(0,.69),(.12,.83),(.43,.62),(.79,.36),(.96,.20),(1,.10)]][i]
        def sample(t,a):
            r=radius[-1][1]
            for (x1,y1),(x2,y2) in zip(radius,radius[1:]):
                if t<=x2:r=lerp(y1,y2,(t-x1)/(x2-x1));break
            r*=1+.025*math.sin(7*a+t*4)
            p=(t,r*math.cos(a),r*.90*math.sin(a))
            ann=.5+.5*math.sin(TAU*(t*(2.45+i*.55)+.045*math.sin(a*2.7)))
            m=marbling(t*14,p[1]*2.2,p[2]*2.2)
            blot=smooth((ann-.64+.30*m)/.27)
            if jump:
                col=mix((12,14,16),(171,165,150),blot*(.48+.20*m))
            else:
                col=mix((40,30,24),(158,121,78),.15+.60*blot+.15*m)
                col=mix(col,(30,25,22),smooth((.25-ann)/.25)*.56)
            return p,cuticle(col,(t*14,p[1]*3,p[2]*3),kind)
        mesh.rings(16,16,sample);legs.append(mesh)
    return body,legs,eye_faces,jaw_faces,roots


def build(kind):
    jump=kind=="jumping"
    title="Phidippus audax | Jumping spider" if jump else "Lycosidae | Wolf spider"
    random.seed(109 if jump else 102)
    OUT=Path(__file__).resolve().parent.parent/"assets"/kind
    OUT.mkdir(parents=True,exist_ok=True)
    body,legs,eye_faces,jaw_faces,roots=build_geometry(kind)
    parts=[body,*legs]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene=bpy.context.scene
    mat=bpy.data.materials.new("Bark · original vertex pigmentation"); mat.use_nodes=True
    nodes=mat.node_tree.nodes; links=mat.node_tree.links
    bs=nodes.get("Principled BSDF"); bs.inputs["Roughness"].default_value=.76
    bs.inputs["Specular IOR Level"].default_value=.23
    coord=nodes.new("ShaderNodeTexCoord");coord.label="Real local millimetre-scale texture"
    mul=nodes.new("ShaderNodeVectorMath");mul.operation='MULTIPLY';mul.inputs[1].default_value=(1.3,3.6,3.6)
    links.new(coord.outputs["Object"],mul.inputs[0])
    noise=nodes.new("ShaderNodeTexNoise");noise.inputs["Scale"].default_value=4.7;noise.inputs["Detail"].default_value=3.2
    links.new(mul.outputs[0],noise.inputs["Vector"])
    bump=nodes.new("ShaderNodeBump");bump.inputs["Strength"].default_value=.35;bump.inputs["Distance"].default_value=.085
    links.new(noise.outputs["Fac"],bump.inputs["Height"]);links.new(bump.outputs["Normal"],bs.inputs["Normal"])
    rough=nodes.new("ShaderNodeMapRange");rough.inputs["To Min"].default_value=.43;rough.inputs["To Max"].default_value=.85
    links.new(noise.outputs["Fac"],rough.inputs["Value"]);links.new(rough.outputs["Result"],bs.inputs["Roughness"])
    vc=nodes.new('ShaderNodeVertexColor'); vc.layer_name="Bark"
    links.new(vc.outputs["Color"],bs.inputs["Base Color"])
    
    # Runtime export before rigging: no unbound textures; smooth normal data.
    sdm=bytearray(b"SDM1")+struct.pack("<I",len(parts))
    stats=[]
    for index,mesh in enumerate(parts):
        obj=mesh.object("runtime_%d"%index)
        bpy.context.view_layer.objects.active=obj;obj.select_set(True)
        dec=obj.modifiers.new("Low-poly runtime LOD","DECIMATE");dec.ratio=.30 if index==0 else .52
        bpy.ops.object.modifier_apply(modifier=dec.name)
        data=obj.data;data.calc_loop_triangles()
        sdm+=struct.pack("<III",index,len(data.vertices),len(data.loop_triangles)*3)
        color=data.color_attributes["Bark"]
        for v,cattr in zip(data.vertices,color.data):
            c=tuple(int(clamp(k)*255+.5) for k in cattr.color_srgb)
            n=v.normal
            if n.length<.01:n=Vector((1,0,0))
            sdm+=struct.pack("<6f4B",*tuple(v.co),*tuple(n.normalized()),*c)
        for f in data.loop_triangles:sdm+=struct.pack("<III",*f.vertices)
        stats.append({"id":index,"vertices":len(data.vertices),"triangles":len(data.loop_triangles),"bounds":[[min(v.co[k] for v in data.vertices),max(v.co[k] for v in data.vertices)] for k in range(3)]})
        bpy.data.objects.remove(obj,do_unlink=True)
        bpy.data.meshes.remove(data)
    (OUT/(kind+".sdm")).write_bytes(sdm)
    
    # Eight leg chains, each separately poseable. Rest axes follow each limb's real anatomical direction.
    assembly=Mesh();groups={}
    assembly.append(body,groups=groups,group="body")
    paths=[]
    ends=([(29,21),(17,29),(-10,32),(-33,24)] if jump else [(43,27),(24,40),(-15,42),(-40,32)])
    knees=([(19,13,13.5),(13,19,14),(-4,19,13),(-15,15,12)] if jump else [(25,16,14),(15,23,15),(-5,25,13),(-18,18,12)])
    for i,(root,endpoint,knee) in enumerate(zip(roots,ends,knees)):
        mid=(lerp(knee[0],endpoint[0],.62),lerp(knee[1],endpoint[1],.62),6.8 if jump else 7.0)
        paths.append([root,knee,mid,(endpoint[0],endpoint[1],.5)])
    chains=[]
    for si,side in enumerate((1,-1)):
        for li,path in enumerate(paths):
            points=[Vector((x+(.12*li if si else 0),y*side,z)) for x,y,z in path]
            names=["leg_%s%d_%s"%("L" if side==1 else "R",li+1,seg) for seg in ["femur","tibia","tarsus"]]
            chains.append((names,points))
            for k,(start,end,name) in enumerate(zip(points,points[1:],names)):
                d=end-start;axis=d.normalized();y=Vector((0,0,1)).cross(axis).normalized();z=axis.cross(y)
                rad=([2.3,1.7,1.08] if jump else [1.9,1.43,.91])[k]*[1.05,.97,.9,.96][li]
                def xf(p, start=start,d=d,y=y,z=z,rad=rad):return tuple(start+d*p[0]+y*p[1]*rad+z*p[2]*rad)
                assembly.append(legs[k],xf,groups,name)
                # Fine tapered leg setae from the exact tapered mesh surface
                # rather than a constant cylinder. Keep these in the editable rig.
                hairs=Mesh()
                for j in range(126 if jump else 103):
                    ring=random.randint(2,14)
                    sector=random.randrange(16)
                    # Sample barycentric location on ring face for dispersed hairs.
                    pa=legs[k].v[ring*16+sector];pb=legs[k].v[ring*16+(sector+1)%16]
                    pc=legs[k].v[(ring+1)*16+sector]
                    u=random.random();v=random.random()*(1-u)
                    p=tuple(pa[i]+u*(pb[i]-pa[i])+v*(pc[i]-pa[i]) for i in range(3))
                    a=math.atan2(p[2],p[1])
                    pt=Vector(xf(p));n=(y*math.cos(a)+z*math.sin(a)+axis*.22).normalized()
                    col=mix(legs[k].c[ring*16+sector][:3],(187,176,150) if jump else (186,142,99),random.uniform(.25,.62))
                    hair(hairs,pt,n,random.uniform(.43,.98 if jump else 1.04)*(1-.14*k),col,.041)
                assembly.append(hairs,groups=groups,group=name)
    
    model=assembly.object(title+" | Adult female",mat)
    # Glossy ocular lenses, separate from rough exoskeleton. Face ranges match body ordering.
    eyes=bpy.data.materials.new("Ocular lenses");eyes.use_nodes=True
    eb=eyes.node_tree.nodes.get("Principled BSDF");eb.inputs["Roughness"].default_value=.19
    eb.inputs["Specular IOR Level"].default_value=.55;eb.inputs["Coat Weight"].default_value=.32
    ev=eyes.node_tree.nodes.new('ShaderNodeVertexColor');ev.layer_name="Bark"
    eyes.node_tree.links.new(ev.outputs["Color"],eb.inputs["Base Color"])
    model.data.materials.append(eyes)
    for fi in eye_faces:model.data.polygons[fi].material_index=1
    if jump:
        jaw=bpy.data.materials.new("Cheliceral structural iridescence");jaw.use_nodes=True
        jb=jaw.node_tree.nodes.get("Principled BSDF");jb.inputs["Metallic"].default_value=.69
        jb.inputs["Roughness"].default_value=.28;jb.inputs["Coat Weight"].default_value=.26
        # Geometry-baked teal-to-green gradation + metallic reflectance. Artist interpretation
        # of the biological multilayer color; not a claimed spectral simulation.
        jv=jaw.node_tree.nodes.new('ShaderNodeVertexColor');jv.layer_name="Bark"
        jaw.node_tree.links.new(jv.outputs["Color"],jb.inputs["Base Color"])
        model.data.materials.append(jaw)
        for fi in jaw_faces:model.data.polygons[fi].material_index=2
    arm_data=bpy.data.armatures.new("Species anatomical skeleton")
    arm=bpy.data.objects.new("Spider | 8-leg FK + IK rig",arm_data);bpy.context.collection.objects.link(arm)
    bpy.context.view_layer.objects.active=arm;arm.select_set(True); arm.show_in_front=True
    bpy.ops.object.mode_set(mode='EDIT')
    def bone(name,head,tail,parent=None,connected=False,deform=True):
        b=arm_data.edit_bones.new(name);b.head=head;b.tail=tail;b.use_deform=deform
        if parent:b.parent=parent;b.use_connect=connected
        return b
    root=bone("body",(0,0,4),(0,0,12))
    for names,points in chains:
        parent=root
        for k,name in enumerate(names):
            parent=bone(name,points[k],points[k+1],parent,k>0)
        bone("IK_"+names[0][4:6],points[3],points[3]+Vector((0,0,4.0)),root,False,False)
    bpy.ops.object.mode_set(mode='OBJECT')
    for name,indices in groups.items():
        vg=model.vertex_groups.new(name=name);vg.add(indices,1.0,'REPLACE')
    model.parent=arm
    modifier=model.modifiers.new("Anatomical armature","ARMATURE");modifier.object=arm
    # FK by default; individual IK controls can be enabled per chain with influence slider.
    for names,points in chains:
        p=arm.pose.bones[names[-1]]
        constraint=p.constraints.new('IK');constraint.name="Optional foot IK (enable influence)"
        constraint.target=arm;constraint.subtarget="IK_"+names[0][4:6];constraint.chain_count=3
        constraint.use_stretch=False;constraint.influence=0
    arm["Guide"]="Pose any leg's femur/tibia/tarsus bones for FK, or enable that tarsus's optional IK constraint and move its IK control. +X forward, +Z dorsal."
    model["Artist"]="SilkDesk original procedural sculpture — species-specific eyes, individual setae, anatomical segmented legs"
    for ob in bpy.context.selected_objects:ob.select_set(False)
    model.select_set(True);arm.select_set(True);bpy.context.view_layer.objects.active=arm
    bpy.ops.export_scene.gltf(filepath=str(OUT/(kind+".glb")),export_format='GLB',use_selection=True,export_apply=False,export_animations=False)
    
    # Orthographic portrait, diffuse lighting, subdued earthy background.
    world=bpy.data.worlds.new("Studio");scene.world=world;world.use_nodes=True
    world.node_tree.nodes["Background"].inputs[0].default_value=(.24,.28,.30,1)
    world.node_tree.nodes["Background"].inputs[1].default_value=.6
    ground_mat=bpy.data.materials.new('Muted warm slate');ground_mat.diffuse_color=(.095,.086,.072,1);ground_mat.use_nodes=True
    ground_mat.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value=(.075,.067,.058,1)
    ground_mat.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value=.93
    bpy.ops.mesh.primitive_plane_add(size=500,location=(0,0,-.26));ground=bpy.context.object;ground.name="Preview only · slate";ground.data.materials.append(ground_mat)
    def aim(obj,targ):obj.rotation_euler=(Vector(targ)-obj.location).to_track_quat('-Z','Y').to_euler()
    def light(name,loc,power,size,colour):
        data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;data.color=colour
        ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=loc;aim(ob,(0,0,6))
    light("Soft northern daylight",(48,-48,80),125000,45,(1,.94,.87))
    light("Cool bounce",(-60,45,48),76000,70,(.75,.85,1))
    light("Edge",(-35,-2,65),50000,35,(1,.78,.52))
    ca=bpy.data.cameras.new("Specimen portrait");camera=bpy.data.objects.new("Specimen portrait",ca);scene.collection.objects.link(camera)
    camera.location=(95,-48,92) if jump else (68,-60,135);aim(camera,(0,0,6));camera.rotation_euler.rotate_axis('Z',math.radians(-22))
    ca.type='ORTHO';ca.ortho_scale=91 if jump else 114;ca.clip_end=1500;scene.camera=camera
    scene.render.engine='BLENDER_EEVEE'
    scene.render.resolution_x=1000;scene.render.resolution_y=900;scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG';scene.render.filepath=str(OUT/(kind+"_preview.png"))
    scene.view_settings.view_transform='AgX'
    scene.view_settings.exposure=-.25
    bpy.context.preferences.filepaths.save_version=0
    # Editable .blend opens in material view, framing the specimen instead of huge preview floor.
    for ob in bpy.context.selected_objects:ob.select_set(False)
    model.select_set(True);arm.select_set(True);bpy.context.view_layer.objects.active=arm
    for area in bpy.context.screen.areas:
        if area.type=='VIEW_3D':
            area.spaces.active.region_3d.view_distance=145
            area.spaces.active.region_3d.view_location=Vector((0,0,7))
            area.spaces.active.region_3d.view_rotation=camera.rotation_euler.to_quaternion()
            area.spaces.active.shading.type='SOLID'
            area.spaces.active.shading.color_type='VERTEX'
            area.spaces.active.overlay.show_extras=False
            area.spaces.active.overlay.show_relationship_lines=False
    ground.hide_set(True)
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT/(kind+".blend")))
    ground.hide_set(False)
    print("SPECIES ASSETS READY",json.dumps(stats),flush=True)
    (OUT/"model_info.json").write_text(json.dumps({"coordinate_system":"+X anterior, +Y lateral, +Z up","parts":stats,"bones":len(arm_data.bones),"mesh_vertices":len(assembly.v),"mesh_triangles":len(assembly.f)},indent=2))
    try:
        bpy.ops.render.render(write_still=True)
    except Exception as error:
        # Keep usable rig/model even if background EEVEE is unavailable.
        print("EEVEE fallback:",error,flush=True)
        scene.render.engine='BLENDER_WORKBENCH'
        scene.display.shading.light='STUDIO';scene.display.shading.color_type='VERTEX'
        scene.display.shading.show_shadows=True;scene.display.shading.show_cavity=True
        bpy.ops.render.render(write_still=True)
    print("SPECIES PREVIEW READY",flush=True)
    
if __name__=="__main__":
    for kind in ("wolf","jumping"):build(kind)