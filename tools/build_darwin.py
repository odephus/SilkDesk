"""Original Caerostris darwini field model. No imported geometry or textures.
Build with blender --background --factory-startup --python tools/build_darwin.py
Coordinates: +X anterior, +Y lateral, +Z dorsal. SDM1 is a compact runtime mesh.
"""
from pathlib import Path
import math, random, struct, json
import bpy
from mathutils import Vector

OUT = Path(__file__).resolve().parent.parent / "assets" / "darwin"
OUT.mkdir(parents=True, exist_ok=True)
random.seed(105)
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


def abdomen(t,a):
    x=-28+26*t
    shape=max(.046,math.sin(PI*t))**.60
    y=math.cos(a)*shape*(11.15+2.5*math.exp(-((t-.68)/.17)**2))
    # Angular anterior shoulders + paired dorsal tubercles.
    ridge=1+.070*math.sin(5*a+t*5.7)+.062*math.cos(8*a-6*t)
    lobe=(math.exp(-((a-.54)/.23)**2)+math.exp(-((a-2.60)/.23)**2))*math.exp(-((t-.68)/.13)**2)
    y*=ridge
    z=10.0+math.sin(a)*shape*(7.1+1.75*lobe)*ridge
    if z<10: z=10+(z-10)*.70
    # Slight bumpy roughness, patterned dark central folium.
    z+=.33*math.sin(x*1.1+y*.9)*math.sin(x*.67-y*1.43)*shape
    y+=.2*shape*math.sin(x*1.2+z*1.4)
    m=marbling(x,y,z)
    median=math.exp(-((y/(shape*4.4+.2))**2))
    # Asymmetric pale-setal islands on almost-black live cuticle. The bands
    # break into flecks at their fringes rather than washing across as clouds.
    field=m+.25*math.exp(-((abs(y)-shape*7.0)/2.8)**2)-.15*median
    pale=smooth((field-.02)/.19)*clamp((z-5.5)/5.5)
    col=mix((20,19,18),(52,46,40),smooth((m+.55)/1.05))
    col=mix(col,(192,190,179),pale*(.62+.38*fiber(x,y,z)))
    col=mix(col,(13,14,14),.20*median*clamp((z-11)/4))
    return (x,y,z), cuticle(col,(x,y,z),"darwin")

def ellipsoid(mesh,center,radius,col,steps=16,sides=24,pattern=None):
    cx,cy,cz=center;rx,ry,rz=radius
    def sample(t,a):
        q=math.cos(PI*(1-t));r=max(.008,math.sin(PI*t))
        p=(cx+rx*q,cy+ry*r*math.cos(a),cz+rz*r*math.sin(a))
        return (p,pattern(p,t,a) if pattern else col)
    mesh.rings(steps,sides,sample)

def carapace(t,a):
    x=-1.9+16.2*t; r=max(.035,math.sin(PI*t))**.48
    width=(7.5-.8*t)*(1+.13*math.sin(PI*t))
    y=math.cos(a)*r*width
    z=7.4+math.sin(a)*r*4.9
    if z<7.4:z=7.4+(z-7.4)*.64
    z+=1.4*math.exp(-((t-.69)/.27)**2)*clamp(math.sin(a))
    ro=math.atan2(y,x-5)
    radiate=.5+.5*math.sin(ro*10+.8*math.sin(x))
    col=mix((16,16,16),(58,52,46),.46*radiate+.24*marbling(x,y,z))
    col=mix(col,(163,164,155),.63*smooth((marbling(x,y,z)-.06)/.18))
    stripe=math.exp(-(y/1.0)**2)*max(0,math.sin(PI*t))**.3
    col=mix(col,(28,26,23),stripe*.55)
    return (x,y,z),cuticle(col,(x,y,z),"darwin")

def hair(mesh,p,normal,length,col,width=.048):
    p=Vector(p);n=Vector(normal).normalized();a=n.cross(Vector((0,0,1)))
    if a.length<.1:a=n.cross(Vector((1,0,0)))
    a.normalize();b=n.cross(a)
    apex=p+n*length+(a*random.uniform(-.25,.25)+b*random.uniform(-.5,.5))*length
    ids=[mesh.vert(p+a*width,col),mesh.vert(p+b*width,col),mesh.vert(p-a*width,col)]
    d=mesh.vert(apex,mix(col,(178,165,141),.28))
    mesh.tri(ids[0],ids[1],d);mesh.tri(ids[1],ids[2],d);mesh.tri(ids[2],ids[0],d)

body=Mesh(); eye_faces=[]
body.rings(40,56,abdomen)
body.rings(24,40,carapace)
ellipsoid(body,(-3.4,0,7.1),(3.1,2.25,2.6),(66,49,36),12,20)
ellipsoid(body,(5.5,0,5.35),(6.35,5.7,1.7),(68,47,34),12,24)
# Paired chelicerae, small palps, lateral leg coxal knobs.
for side in [-1,1]:
    ellipsoid(body,(12.65,side*1.9,5.6),(2.75,1.52,2.3),(50,34,26),11,18)
    ellipsoid(body,(14.3,side*3.52,7.1),(2.75,.85,1.24),(100,76,56),11,16)
    ellipsoid(body,(15.9,side*3.78,5.95),(1.45,.68,.8),(61,47,36),10,14)
    for x,y,z in [(10,4.25,6.7),(6.9,5.5,6.5),(3.7,5.35,6.4),(.8,4.2,6.5)]:
        ellipsoid(body,(x,side*y,z),(2.1,1.6,1.42),(83,62,46),9,14)
    ellipsoid(body,(-26.3,side*1.15,6.3),(2.0,.84,1.17),(71,55,45),9,14)
    ellipsoid(body,(-27.2,side*.58,6.05),(1.4,.56,.74),(53,40,33),8,12)
    # Eight small dark eyes across frontal carapace; NOT giant jumping-spider eyes.
    for x,y,z,r in [(12.13,1.10,10.34,.64),(12.08,2.50,9.82,.48),
                      (10.55,1.20,11.60,.49),(10.4,3.12,10.66,.52)]:
        ellipsoid(body,(x-r*.18,side*y,z-r*.22),(r*.86,r*.95,r*.83),(47,42,37),9,14)
        start=len(body.f)
        ellipsoid(body,(x+.26,side*y,z+.29),(r*.86,r*.84,r*.83),(15,15,16),10,16,
          lambda p,t,a: mix((8,9,12),(125,128,119),.54*math.exp(-((t-.76)/.17)**2-((a-1.15)/.36)**2)+.07*max(0,math.sin(a))))
        eye_faces.extend(range(start,len(body.f)))
# Sparse setae on dorsal bark. Individual tapered strands remain physical geometry.
for i in range(780):
    t=random.uniform(.035,.96);a=random.uniform(0,PI)
    p,col=abdomen(t,a)
    n=(0.08*math.cos(t*PI),math.cos(a),math.sin(a))
    hair(body,p,n,random.uniform(.24,.69),mix(col,(211,207,194),random.uniform(.04,.34)),.035)
for i in range(230):
    t=random.uniform(.12,.9);a=random.uniform(0,PI)
    p,col=carapace(t,a)
    hair(body,p,(.10,math.cos(a),math.sin(a)),random.uniform(.18,.44),mix(col,(157,143,112),.32),.035)

def piece(i):
    mesh=Mesh()
    radius=[[(0,.58),(.10,.86),(.27,1.00),(.60,.91),(.84,.70),(.94,.59),(1,.48)],
            [(0,.66),(.09,.89),(.25,.97),(.55,.78),(.82,.55),(1,.38)],
            [(0,.68),(.12,.86),(.40,.62),(.75,.36),(.94,.24),(1,.09)]][i]
    def sample(t,a):
        r=radius[-1][1]
        for (x1,y1),(x2,y2) in zip(radius,radius[1:]):
            if t<=x2:r=lerp(y1,y2,(t-x1)/(x2-x1));break
        r*=1+.04*math.sin(7*a+t*4);p=(t,r*math.cos(a),r*([.9,.68,.86][i])*math.sin(a))
        # Narrow broken rings of pale bark-coloured scales around the dark segments.
        m=marbling(t*13,p[1]*2,p[2]*2)
        ann=.5+.5*math.sin(TAU*(t*(2.65+i*.4)+.075*m))
        pale=smooth((ann-.62+m*.36)/.28)*(.68+.32*fiber(t*13,p[1]*3,p[2]*3))
        base=mix((18,18,17),(72,63,54),.32+.25*m)
        col=mix(base,(163,155,141),pale*.72)
        return p,cuticle(col,(t*13,p[1]*3,p[2]*3),"darwin")
    mesh.rings(16,16,sample)
    return mesh
legs=[piece(i) for i in range(3)]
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
    dec=obj.modifiers.new("Low-poly runtime LOD","DECIMATE");dec.ratio=.43 if index==0 else .55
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
(OUT/"darwin.sdm").write_bytes(sdm)

# Eight leg chains, each separately poseable. Rest axes follow each limb's real anatomical direction.
assembly=Mesh();groups={}
assembly.append(body,groups=groups,group="body")
paths=[
 [(9.8,4.6,7.2),(25.5,17.4,14.5),(39.3,25.2,7.5),(50.4,31.2,.5)],
 [(7.0,5.5,7.2),(15.0,24.2,16.0),(24.5,38.1,8.1),(30.0,48.5,.5)],
 [(3.6,5.6,7.1),(-4.8,22.7,14.0),(-13.8,36.0,6.1),(-20.2,44.7,.5)],
 [(.5,4.1,7.0),(-14.7,17.8,13.1),(-31.0,28.0,6.8),(-43.2,33.6,.5)]]
chains=[]
for si,side in enumerate((1,-1)):
    for li,path in enumerate(paths):
        points=[Vector((x+(.12*li if si else 0),y*side,z)) for x,y,z in path]
        names=["leg_%s%d_%s"%("L" if side==1 else "R",li+1,seg) for seg in ["femur","tibia","tarsus"]]
        chains.append((names,points))
        for k,(start,end,name) in enumerate(zip(points,points[1:],names)):
            d=end-start;axis=d.normalized();y=Vector((0,0,1)).cross(axis).normalized();z=axis.cross(y)
            rad=[1.65,1.27,.79][k]*[1,1,.87,.92][li]
            def xf(p, start=start,d=d,y=y,z=z,rad=rad):return tuple(start+d*p[0]+y*p[1]*rad+z*p[2]*rad)
            assembly.append(legs[k],xf,groups,name)
            # Bark scales and short sparse setae sampled on the real leg profile.
            hairs=Mesh()
            for j in range(84):
                ring=random.randint(2,14);sector=random.randrange(16)
                pa=legs[k].v[ring*16+sector];pb=legs[k].v[ring*16+(sector+1)%16];pc=legs[k].v[(ring+1)*16+sector]
                u=random.random();v=random.random()*(1-u)
                p=tuple(pa[i]+u*(pb[i]-pa[i])+v*(pc[i]-pa[i]) for i in range(3))
                a=math.atan2(p[2],p[1]);pt=Vector(xf(p));n=(y*math.cos(a)+z*math.sin(a)+axis*.22).normalized()
                c=mix(legs[k].c[ring*16+sector][:3],(199,193,178),random.uniform(.25,.58))
                hair(hairs,pt,n,random.uniform(.24,.66)*(1-.13*k),c,.035)
            assembly.append(hairs,groups=groups,group=name)

model=assembly.object("Caerostris darwini | Adult female",mat)
eyes=bpy.data.materials.new("Cuticle lenses");eyes.use_nodes=True
eb=eyes.node_tree.nodes.get("Principled BSDF");eb.inputs["Roughness"].default_value=.19
eb.inputs["Specular IOR Level"].default_value=.45;eb.inputs["Coat Weight"].default_value=.25
ev=eyes.node_tree.nodes.new('ShaderNodeVertexColor');ev.layer_name="Bark"
eyes.node_tree.links.new(ev.outputs["Color"],eb.inputs["Base Color"])
model.data.materials.append(eyes)
for fi in eye_faces:model.data.polygons[fi].material_index=1
arm_data=bpy.data.armatures.new("Darwin anatomical skeleton")
arm=bpy.data.objects.new("Darwin | 8-leg FK + IK rig",arm_data);bpy.context.collection.objects.link(arm)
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
model["Artist"]="SilkDesk original procedural sculpture — bark camouflage, individual setae, anatomical segmented legs"
for ob in bpy.context.selected_objects:ob.select_set(False)
model.select_set(True);arm.select_set(True);bpy.context.view_layer.objects.active=arm
bpy.ops.export_scene.gltf(filepath=str(OUT/"darwin.glb"),export_format='GLB',use_selection=True,export_apply=False,export_animations=False)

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
light("Soft northern daylight",(30,-45,80),125000,65,(1,.90,.80))
light("Cool bounce",(-60,45,48),76000,70,(.75,.85,1))
light("Edge",(-35,-2,65),50000,35,(1,.78,.52))
ca=bpy.data.cameras.new("Specimen portrait");camera=bpy.data.objects.new("Specimen portrait",ca);scene.collection.objects.link(camera)
camera.location=(43,-60,150);aim(camera,(0,0,6));camera.rotation_euler.rotate_axis('Z',math.radians(-22))
ca.type='ORTHO';ca.ortho_scale=124;ca.clip_end=1500;scene.camera=camera
scene.render.engine='BLENDER_EEVEE'
scene.render.resolution_x=1000;scene.render.resolution_y=900;scene.render.resolution_percentage=100
scene.render.image_settings.file_format='PNG';scene.render.filepath=str(OUT/"darwin_preview.png")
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
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"darwin.blend"))
ground.hide_set(False)
print("DARWIN ASSETS READY",json.dumps(stats),flush=True)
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
print("DARWIN PREVIEW READY",flush=True)
