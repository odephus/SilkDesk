"""Original SDH1 surface-rooted setae guides for SilkDesk. No external image data.
Regenerate with: python tools/build_setae.py (no Blender or third-party dependencies).
Samples the three existing original SDM1 mesh LODs, then assigns species-specific
physical bristle lengths, orientations, radii and RGBA. See assets/SETAE.md.
"""
import bisect
import json
import math
import random
import struct
from pathlib import Path

ASSETS = Path(__file__).resolve().parent.parent / "assets"
def vec_add(a,b): return tuple(x+y for x,y in zip(a,b))
def vec_sub(a,b): return tuple(x-y for x,y in zip(a,b))
def mul(a,s): return tuple(x*s for x in a)
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def cross(a,b): return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def norm(a): return math.sqrt(dot(a,a))
def unit(a): return mul(a,1/max(norm(a),1e-10))
def clamp(x,lo=0.,hi=1.):return max(lo,min(hi,x))
def mix(a,b,t):return tuple(x+(y-x)*t for x,y in zip(a,b))
def rgba(c,a):return (*tuple(round(clamp(x,0,255)) for x in c),round(clamp(a,0,255)))
def interpolate(values, weights):
    return tuple(sum(v[i]*w for v,w in zip(values,weights)) for i in range(len(values[0])))

# Each tuple: body count, per-segment count, base dark/coarse pale scale colours,
# length spread, leg radial reach in canonical units, occasional sensory bristle fraction.
PROFILES={
    "darwin":{"seed":109023,"body":950,"leg":48,"low":(46,45,40),"high":(200,196,185),
              "len":(.55,1.15),"leg_len":(.25,.67),"long":.065,"width":(.045,.092)},
    "wolf":{"seed":109031,"body":1250,"leg":60,"low":(60,47,35),"high":(190,161,119),
            "len":(.83,1.65),"leg_len":(.37,.86),"long":.11,"width":(.045,.10)},
    "jumping":{"seed":109040,"body":1550,"leg":72,"low":(36,37,38),"high":(202,196,180),
               "len":(.72,1.48),"leg_len":(.36,.77),"long":.095,"width":(.052,.108)}
}
# Eye-lens centres and radii exactly match build_darwin/build_species scripts.
# Broad margins prevent sampled fibres occluding optical surfaces.
EYES={
 "darwin":[(12.13,1.10,10.34,.64,.64,.64),(12.08,2.50,9.82,.48,.48,.48),
           (10.55,1.20,11.60,.49,.49,.49),(10.4,3.12,10.66,.52,.52,.52)],
 "wolf":[(17.25,1.15,9.5,.59,.58,.62),(16.5,3.2,9.85,.68,.65,.69),
         (14.6,2.50,12.6,1.70,1.47,1.59),(10.8,5.4,12.8,1.06,.98,1.0)],
 "jumping":[(16.05,2.85,13.2,2.65,2.62,2.95),(14.7,7.05,12.75,1.75,1.60,1.9),
            (9.20,8.8,15.4,.68,.70,.73),(4.5,8.65,14.6,1.05,1.01,1.1)]
}

def is_opaque_lens(species,p,margin=1.16):
    for x,y,z,rx,ry,rz in EYES[species]:
        if species=="darwin":x+=.26;z+=.29
        else:x+=rx*.29;z+=rz*.16
        v=((p[0]-x)/(rx*margin+.13))**2+((abs(p[1])-y)/(ry*margin+.13))**2+((p[2]-z)/(rz*margin+.13))**2
        if v<=1.0:return True
    return False

def is_jaw(species,p,c):
    # All mouthpieces are relatively glabrous cuticle; palps are NOT excluded.
    # Salticid's saturated structural-green chelicerae distinctly identify their outer surfaces.
    x,y,z=p
    return x>13.1 and abs(y)<(3.48 if species=="jumping" else 2.90) and z<8.5 or \
        (species=="jumping" and x>13.0 and z<9.0 and c[1]>c[0]+18 and c[2]>c[0]+13)

def load_sdm(p):
    data=p.read_bytes()
    assert data[:4]==b"SDM1"
    parts,=struct.unpack_from("<I",data,4);assert parts==4
    offset=8;meshes={}
    for _ in range(parts):
        ident,nv,ni=struct.unpack_from("<III",data,offset);offset+=12
        assert ident not in meshes and ident<4 and nv>2 and ni>2 and ni%3==0
        verts=[]
        for _ in range(nv):
            val=struct.unpack_from("<6f4B",data,offset);offset+=28
            assert all(math.isfinite(q) for q in val[:6])
            verts.append((val[:3],unit(val[3:6]),val[6:9]))
        tris=[]
        for _ in range(ni//3):
            ts=struct.unpack_from("<III",data,offset);offset+=12
            assert max(ts)<nv
            tris.append(ts)
        meshes[ident]=(verts,tris)
    assert offset==len(data)
    return meshes

def make_candidates(species, ident, mesh):
    verts,triangles=mesh
    choices=[];cumulative=[];total=0.
    for ids in triangles:
        va,vb,vc=[verts[i] for i in ids]
        p=[v[0] for v in (va,vb,vc)]
        # Canonical leg longitudinal coordinate is normalized to [0,1]; use a
        # length/radius metric representative of actual desktop limbs for area weighting.
        pp=[(q[0]*7.8,q[1],q[2]) for q in p] if ident else p
        edges=(vec_sub(pp[1],pp[0]),vec_sub(pp[2],pp[0]),vec_sub(pp[2],pp[1]))
        twice_area=norm(cross(edges[0],edges[1]))
        longest_sq=max(dot(e,e) for e in edges)
        # The original body LOD contains a few thin setal triangles. Reject such
        # needles and low-area debris rather than growing new hairs from their shafts.
        if twice_area < (.004 if ident else .022) or longest_sq/twice_area > (14. if ident else 7.0):
            continue
        mid=interpolate(p,(1/3,1/3,1/3))
        n=unit(interpolate([v[1] for v in (va,vb,vc)],(1/3,1/3,1/3)))
        c=interpolate([v[2] for v in (va,vb,vc)],(1/3,1/3,1/3))
        if ident==0:
            if mid[2]<5.0 or n[2]<-.48 or is_opaque_lens(species,mid) or is_jaw(species,mid,c):continue
            # Prioritize vertical lateral surfaces; this produces genuinely visible silhouette setae.
            weight=1.0+.75*(1-abs(n[2]))
            if species=="jumping" and mid[0]>9.0 and abs(mid[1])>3.0 and mid[2]>7.5:
                weight*=1.4 # cephalic fringe, not a coating over eyes
            if species=="jumping" and mid[0]>15.2 and abs(mid[1])>3.3 and mid[2]<9.6:
                weight*=1.75 # densely setose palps
        else:
            if mid[0]<.065 or mid[0]>.97 or abs(n[0])>.95:continue
            # On canonical legs favour cylindrical sides instead of capped end joints.
            weight=.65+.35*(1-abs(n[0]))
        total+=twice_area*weight
        cumulative.append(total);choices.append((va,vb,vc))
    if not choices:raise ValueError("No available cuticle surface")
    return choices,cumulative,total

def pick_surface(species,ident,choices,cumulative,total,rng):
    for _ in range(80):
        tri=choices[min(len(choices)-1,bisect.bisect_left(cumulative,rng.random()*total))]
        # Uniform area barycentrics instead of clustering at triangle corners.
        t=math.sqrt(rng.random());u=rng.random()
        weights=(1-t,t*(1-u),t*u)
        p=interpolate([v[0] for v in tri],weights)
        n=unit(interpolate([v[1] for v in tri],weights))
        c=interpolate([v[2] for v in tri],weights)
        if ident==0:
            if p[2]<5.2 or n[2]<-.5 or is_opaque_lens(species,p) or is_jaw(species,p,c):continue
        else:
            if p[0]<.065 or p[0]>.97 or abs(n[0])>.95:continue
            # The skin normals near ends have a strong normalized axial component.
            # In canonical segment space a radial guide direction is stable after
            # nonuniform segment-length/radius transforms.
            n=unit((0,n[1],n[2]))
            if norm(n)<.9:continue
        return p,n,c
    raise RuntimeError("Failed surface point")

def guide_colour(species, profile, c, rng, short, sensory, palp):
    luma=.24*c[0]+.65*c[1]+.11*c[2]
    # Markings flow along the original vertex pigments. Pale cuticular islands
    # and white flecks have a higher pale-seta fraction, charcoal areas retain dark fibres.
    scale=clamp((luma-35)/128)
    probability=(.08+.74*scale)*(1.3 if palp else 1.)
    pale=rng.random()<probability or palp and rng.random()<.65
    target=profile["high"] if pale else profile["low"]
    if sensory and not pale:target=mix(target,(78,65,51),.4)
    base=mix(c,target,rng.uniform(.39,.84) if pale else rng.uniform(.30,.68))
    if not pale:
        base=tuple(x*rng.uniform(.80,1.18) for x in base)
    if sensory:
        alpha=rng.randint(210,252)
    elif short:
        alpha=rng.randint(156,218)
    else:
        alpha=rng.randint(196,251) if pale else rng.randint(182,239)
    return rgba(base,alpha)

def make_guides(species,ident,mesh,rng):
    profile=PROFILES[species]
    candidates,cumulative,total=make_candidates(species,ident,mesh)
    count=profile["body"] if ident==0 else profile["leg"]
    guides=[]
    while len(guides)<count:
        p,n,c=pick_surface(species,ident,candidates,cumulative,total,rng)
        sensory=rng.random()<profile["long"]
        short=not sensory and rng.random()<(.36 if species=="darwin" else .27)
        radius=rng.uniform(*profile["width"])
        if ident==0:
            palp=p[0]>15.2 and abs(p[1])>3.2 and p[2]<9.6
            cephalic_fringe=species=="jumping" and p[0]>6.5 and abs(p[1])>5.6 and p[2]>8.1
            length=rng.uniform(*profile["len"])
            if short:length*=.77
            if sensory:length*=1.34;radius*=.82
            if palp or cephalic_fringe:
                length*=1.15
            length=min(length,2.18)
            # Integumentary setae generally recline toward the posterior.
            tangent=vec_sub((-1.,0.,0.),mul(n,dot(n,(-1.,0.,0.))))
            if norm(tangent)<.05:tangent=vec_sub((0.,1.,0.),mul(n,n[1]))
            tangent=unit(tangent)
            side=unit(cross(n,tangent))
            # Longer sensory bristles are erect; short scales recline.
            direction=unit(vec_add(vec_add(mul(n,.87 if sensory else rng.uniform(.61,.84)),mul(tangent,.36 if sensory else rng.uniform(.40,.65))),mul(side,rng.uniform(-.28,.28))))
            root=vec_add(p,mul(n,.012))
            tip=vec_add(root,mul(direction,length))
            # Do not let shafts from the brow cross the actual eye. Reject if
            # root or end lies in enlarged lens exclusion volume, nor across polished mouthparts.
            if is_opaque_lens(species,tip,1.20) or is_jaw(species,tip,c): continue
        else:
            palp=False
            length=rng.uniform(*profile["leg_len"])
            if short:length*=.82
            if sensory:length*=1.45;radius*=.85
            # Reduced distal reach for fine terminal segments; projected world
            # lengths depend on actual runtime limb radius.
            length*= [0.,1.,.94,.92][ident]
            tangent=unit((0.,-n[2],n[1]))
            radial=unit(vec_add(n,mul(tangent,rng.uniform(-.32,.32))))
            sweep=rng.uniform(.011,.048)*(1.15 if sensory else .85)
            root=vec_add(p,mul(n,.007))
            tip=(root[0]+sweep,root[1]+radial[1]*length,root[2]+radial[2]*length)
        if norm(vec_sub(tip,root))<.05:continue
        col=guide_colour(species,profile,c,rng,short,sensory,palp)
        guides.append((root,tip,radius,col))
    return guides

def build(species):
    directory=ASSETS/species
    meshes=load_sdm(directory/(species+".sdm"))
    rng=random.Random(PROFILES[species]["seed"])
    data=bytearray(b"SDH1")+struct.pack("<I",4)
    stats={}
    for ident in range(4):
        guides=make_guides(species,ident,meshes[ident],rng)
        data+=struct.pack("<II",ident,len(guides))
        for root,tip,radius,col in guides:
            data+=struct.pack("<7f4B",*root,*tip,radius,*col)
        stats[ident]=len(guides)
    target=directory/(species+".sdh")
    target.write_bytes(data)
    verify(target)
    print(species,stats,"instanced",stats[0]+8*sum(stats[k] for k in (1,2,3)),"size",len(data))

def verify(p):
    data=p.read_bytes();assert data[:4]==b"SDH1"
    assert struct.unpack_from("<I",data,4)==(4,)
    o=8
    for wanted in range(4):
        ident,n=struct.unpack_from("<II",data,o);o+=8
        assert ident==wanted and n>0
        for j in range(n):
            x,y,z,tx,ty,tz,w,r,g,b,a=struct.unpack_from("<7f4B",data,o);o+=32
            assert all(math.isfinite(q) for q in (x,y,z,tx,ty,tz,w))
            assert .015<w<.2 and a>=100
            assert norm((tx-x,ty-y,tz-z))>.05
            if ident>0:assert -.01<=x<=1.01 and -.01<=tx<=1.10 and abs(y)<1.25 and abs(z)<1.25 and abs(ty)<2.8 and abs(tz)<2.8
            else:assert all(abs(q)<45 for q in (x,y,z,tx,ty,tz))
    assert o==len(data)

if __name__=="__main__":
    for species in PROFILES:build(species)
