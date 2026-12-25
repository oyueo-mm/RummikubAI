"""The 3D scene of the home page: python scripts/art/hero.py <Rubik Bold .ttf> <output folder>  (needs bpy 5.3 and shapely; about 25 minutes on 4 cores)
Then scripts/art/hero_webp.py turns the frames into art/hero-still.webp and art/hero-move.webp."""
import bpy,math,sys,random
from mathutils import Euler,Vector
from shapely.geometry import Polygon,LineString,Point
from shapely.ops import unary_union
from shapely import affinity
font,out=sys.argv[-2:]
bpy.ops.wm.read_factory_settings(use_empty=True);S=bpy.context.scene;C=bpy.context.collection
def lin(h):
    v=[int(h[i:i+2],16)/255 for i in(1,3,5)];return [x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4 for x in v]+[1]
def mat(name,h,rough=.35,coat=0,sss=0):
    m=bpy.data.materials.new(name);b=m.node_tree.nodes['Principled BSDF'];b.inputs['Base Color'].default_value=lin(h);b.inputs['Roughness'].default_value=rough;b.inputs['Coat Weight'].default_value=coat;b.inputs['Coat Roughness'].default_value=.12
    if sss:b.inputs['Subsurface Weight'].default_value=sss;b.inputs['Subsurface Radius'].default_value=(.3,.2,.1);b.inputs['Subsurface Scale'].default_value=.15
    return m
IV=mat('ivory','#fffaee',.3,.3,.12);INK={k:mat(k,h,.55) for k,h in dict(red='#d01c2c',blue='#1450d8',yellow='#e58100',black='#161b27',joker='#8038dc',white='#fffaf0').items()}
RACK=mat('rack','#0f2f86',.38,.3)
FONT=bpy.data.fonts.load(font)
bpy.ops.mesh.primitive_cube_add(size=1);base=bpy.context.object;base.scale=(1,1.32,.3);bpy.ops.object.transform_apply(scale=True)
b=base.modifiers.new('b','BEVEL');b.width=.085;b.segments=7;b.limit_method='NONE';bpy.ops.object.modifier_apply(modifier='b')
# rounder outline seen from the front
bpy.ops.object.shade_smooth();base.data.materials.append(IV);MESH=base.data;bpy.data.objects.remove(base)
def poly(geom,z,m,parent,depth=.006):
    cu=bpy.data.curves.new('p','CURVE');cu.dimensions='2D';cu.fill_mode='BOTH';cu.extrude=depth
    for g in getattr(geom,'geoms',[geom]):
        for ring in [g.exterior,*g.interiors]:
            pts=list(ring.coords)[:-1];s=cu.splines.new('POLY');s.points.add(len(pts)-1);s.use_cyclic_u=True
            for q,(x,y) in zip(s.points,pts):q.co=(x,y,0,1)
    o=bpy.data.objects.new('p',cu);cu.materials.append(m);C.objects.link(o);o.parent=parent;o.location.z=z;return o
def star(kind='top'):
    p=[(50+(25 if i%2 else 38)*math.cos(-math.pi/2+i*math.pi/5),53+(25 if i%2 else 38)*math.sin(-math.pi/2+i*math.pi/5)) for i in range(10)]
    body=Polygon(p).buffer(7.5)
    f=unary_union([LineString([(29,44),(71,44)]).buffer(2.4),Polygon([(28,44),(47.500,44),(46.500,51),(42,55.500),(35,55.500),(30,51.500)]).buffer(1.6),Polygon([(72,44),(52.500,44),(53.500,51),(58,55.500),(65,55.500),(70,51.500)]).buffer(1.6),LineString([(41,68.500),(47,69.200),(53,67.800),(59,64)]).buffer(2.1)])
    k=.0104;T=lambda g:affinity.affine_transform(g,[k,0,0,-k,-50*k,52*k]);return T(body),T(f)
def tile(color,value,loc,rot=(0,0,0),scale=1):
    r=bpy.data.objects.new('tile',None);C.objects.link(r);r.location=loc;r.rotation_euler=Euler([math.radians(a) for a in rot]);r.scale=(scale,)*3
    o=bpy.data.objects.new('t',MESH);C.objects.link(o);o.parent=r
    if color=='joker':
        a,f=star();poly(a,.151,INK['joker'],r);poly(f,.158,INK['white'],r)
    else:
        t=bpy.data.curves.new('n','FONT');t.body=str(value);t.font=FONT;t.size=.92;t.align_x='CENTER';t.align_y='CENTER';t.extrude=.005;t.space_character=.93;t.materials.append(INK[color])
        q=bpy.data.objects.new('n',t);C.objects.link(q);q.parent=r;q.location=(-.01,-.0,.151)
    return r
def run(tiles,x,y,z=.15,rz=0,gap=1.03):
    for i,(c,v) in enumerate(tiles):
        a=math.radians(rz);tile(c,v,(x+i*gap*math.cos(a),y+i*gap*math.sin(a),z),(0,0,rz))
R=lambda c,a,b:[(c,v) for v in range(a,b+1)]
A=-14;ca,sa=math.cos(math.radians(A)),math.sin(math.radians(A));OX,OY=.2,2.9
def at(x,y,z):return (OX+x*ca-y*sa,OY+x*sa+y*ca,z)
def box(sx,sy,sz,p):
    bpy.ops.mesh.primitive_cube_add(size=1,location=at(*p));o=bpy.context.object;o.scale=(sx,sy,sz);bpy.ops.object.transform_apply(scale=True,location=False,rotation=False);b=o.modifiers.new('b','BEVEL');b.width=.1;b.segments=6;o.data.materials.append(RACK);bpy.ops.object.shade_smooth();o.rotation_euler.z=math.radians(A)
def rtile(c,v,x,y,z,tilt=70):
    r=tile(c,v,at(x,y,z));r.rotation_euler=(Euler((math.radians(tilt),0,0)).to_matrix().to_4x4()).to_euler();r.rotation_euler=(Euler((0,0,math.radians(A))).to_matrix()@Euler((math.radians(tilt),0,0)).to_matrix()).to_euler()
box(9.9,2.1,.34,(0,.2,.17));box(9.9,.95,.9,(0,.85,.45));box(9.9,.3,1.5,(0,1.45,.75))
back=[('red',2),('red',3),('red',4),('black',11),('blue',11),('yellow',11),('black',5),('black',6),('black',7)]
front=[('yellow',4),('yellow',5),('yellow',6),None,None,None,('red',13),('blue',13),('black',13)]
for i,t in enumerate(back):
    if t:rtile(*t,-4.25+i*1.06,.98,1.52)
for i,t in enumerate(front):
    if t:rtile(*t,-4.25+i*1.06,-.12,.98)
# a run on its way from the rack to the table
rz=8
run(R('blue',5,7),-4.3,-1.7,rz=rz)
movers=[tile('blue',v,(0,0,0)) for v in (8,9,10)]
run([('red',9),('yellow',9),('black',9)],-3.1,-3.45,rz=rz)
run(R('yellow',1,3),1.35,-3.3,rz=rz)
r=joker=tile('joker',0,(2.75,-1.0,1.08),(82,0,-12),1.6)
from mathutils import Quaternion
ZA=Euler((0,0,math.radians(A))).to_matrix()
for m in movers:m.rotation_mode='QUATERNION'
def smooth(t):return t*t*t*(t*(6*t-15)+10)
def pose(f):
    if f is None:  # the still: three tiles caught in the air
        for m,p,r in zip(movers,[(-1.12,-1.18,.62),(-.05,-.72,1.62),(.55,.35,2.75)],[(14,-12,rz+2),(30,-22,rz+9),(48,-20,rz-2)]):m.location=p;m.rotation_quaternion=Euler([math.radians(v) for v in r]).to_quaternion()
        return
    for i,m in enumerate(movers):
        t=min(1,max(0,(f-4-i*7)/25))
        p0=Vector(at(-4.25+(3+i)*1.06,-.12,.98));q0=(ZA@Euler((math.radians(70),0,0)).to_matrix()).to_quaternion()
        a=math.radians(rz);p1=Vector((-4.3+(3+i)*1.03*math.cos(a),-1.7+(3+i)*1.03*math.sin(a),.15));q1=Euler((0,0,a)).to_quaternion()
        u=smooth(t);p=p0.lerp(p1,u);p.z+=2.5*math.sin(math.pi*min(1,u**.85))*(1-.12*i)
        swing=math.sin(math.pi*u);m.location=p;m.rotation_quaternion=q0.slerp(q1,u)@Euler((math.radians(-14*swing),math.radians(-30*swing),math.radians(26*swing))).to_quaternion()
    t=min(1,max(0,(f-46)/12));h=math.sin(math.pi*t);joker.location=(2.75,-1.0,1.08+.42*h);joker.rotation_euler=(math.radians(82),math.radians(7*math.sin(2*math.pi*t)),math.radians(-12))
CAM=dict(loc=(-.6,-12.5,8.6),at=(-.05,.02,.72),lens=45.5)
# floor only catches shadows
bpy.ops.mesh.primitive_plane_add(size=80);fl=bpy.context.object;fl.is_shadow_catcher=True;fl.data.materials.append(mat('floor','#1f4ab3',.6))
def area(loc,size,energy,target=(0,0,0),color=(1,1,1)):
    l=bpy.data.lights.new('l','AREA');l.size=size;l.energy=energy;l.color=color;o=bpy.data.objects.new('l',l);C.objects.link(o);o.location=loc;o.rotation_euler=(Vector(target)-Vector(loc)).to_track_quat('-Z','Y').to_euler()
area((-6,3,9),4,620);area((7,-5,6),6,150,color=(.85,.92,1));area((0,9,4),5,200)
w=bpy.data.worlds.new('w');S.world=w;w.node_tree.nodes['Background'].inputs[0].default_value=(.75,.85,1,1);w.node_tree.nodes['Background'].inputs[1].default_value=.5
cam=bpy.data.cameras.new('c');cam.lens=CAM['lens'];co=bpy.data.objects.new('c',cam);C.objects.link(co);co.location=CAM['loc'];co.rotation_euler=(Vector(CAM['at'])-Vector(CAM['loc'])).to_track_quat('-Z','Y').to_euler();S.camera=co
if 'f' in CAM:cam.dof.use_dof=True;cam.dof.focus_distance=(Vector(CAM['focus'])-Vector(CAM['loc'])).length;cam.dof.aperture_fstop=CAM['f']
S.render.engine='CYCLES';S.cycles.use_denoising=True;S.cycles.max_bounces=6;S.render.film_transparent=True;S.view_settings.view_transform='Standard'
S.render.image_settings.file_format='PNG';S.render.image_settings.color_mode='RGBA';
S.render.use_persistent_data=True;S.cycles.seed=7
def shoot(name,frame,width,height,samples):
    pose(frame);S.render.resolution_x=width;S.render.resolution_y=height;S.render.filepath=out+'/'+name+'.png';bpy.ops.render.render(write_still=True)
shoot('still',None,1760,1320,24)
for f in range(61):shoot('a%03d'%f,f,1280,960,14)
