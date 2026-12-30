# Render settings, light, floor and colours of the cases
import bpy,math,os
from mathutils import Vector
import rig
def engine(s,samples=48,w=1920,h=1080):
    s.render.engine='CYCLES'; p=bpy.context.preferences.addons['cycles'].preferences; p.compute_device_type='METAL'; p.get_devices()
    for d in p.devices: d.use=d.type=='METAL'
    s.cycles.device='GPU'; s.cycles.samples=samples; s.cycles.use_adaptive_sampling=True; s.cycles.adaptive_threshold=.03
    s.cycles.use_denoising=True; s.cycles.denoiser='OPENIMAGEDENOISE'; s.cycles.denoising_use_gpu=True
    s.cycles.max_bounces=6; s.cycles.diffuse_bounces=2; s.cycles.glossy_bounces=3; s.cycles.transmission_bounces=4; s.cycles.caustics_reflective=False; s.cycles.caustics_refractive=False
    s.cycles.sample_clamp_indirect=3; s.render.use_persistent_data=True
    s.render.resolution_x=w; s.render.resolution_y=h; s.view_settings.view_transform='Standard'; s.view_settings.look='None'
    s.render.image_settings.quality=95
def area(s,name,loc,target,size,energy,color=(1,1,1)):
    l=bpy.data.lights.new(name,'AREA'); l.shape='RECTANGLE'; l.size,l.size_y=size; l.energy=energy; l.color=color
    o=bpy.data.objects.new(name,l); s.collection.objects.link(o); o.location=loc; o.rotation_euler=(Vector(target)-Vector(loc)).to_track_quat('-Z','Y').to_euler(); return o
def build(R):
    s=bpy.context.scene
    w=bpy.data.worlds.new('w'); s.world=w; w.use_nodes=True; R['world']=w.node_tree.nodes['Background']; R['world'].inputs[0].default_value=(.02,.021,.024,1); R['world'].inputs[1].default_value=1
    bpy.ops.mesh.primitive_plane_add(size=4000,location=(0,0,-2.0)); f=bpy.context.object
    m,t,b=rig.mat('floor'); n,l=t.nodes,t.links; b.inputs['Base Color'].default_value=(.028,.028,.03,1)
    co=n.new('ShaderNodeTexCoord'); no=n.new('ShaderNodeTexNoise'); no.inputs['Scale'].default_value=.6; no.inputs['Detail'].default_value=9
    mr=n.new('ShaderNodeMapRange'); mr.inputs[3].default_value=.22; mr.inputs[4].default_value=.5; l.new(co.outputs['Object'],no.inputs[0]); l.new(no.outputs[0],mr.inputs[0]); l.new(mr.outputs[0],b.inputs['Roughness'])
    f.data.materials.append(m); R['floor']=b
    L=R['lights']={}
    L['top']=area(s,'top',(1.5,5.5,9),(0,0,0),(13,2.6),900,(1,.97,.93))
    L['key']=area(s,'key',(-11,-5,7),(0,0,0),(3,6),420,(.86,.92,1))
    L['front']=area(s,'front',(3,-13,5),(0,-3,-.5),(9,3),260,(1,.98,.95))
    L['sun']=area(s,'sun',(-9,7,11),(0,0,0),(.9,.9),0,(1,.96,.9))
    L['rim']=area(s,'rim',(12,7,3.2),(0,1,0),(1.2,7),420,(1,.9,.8))
SKINS={ # shell, metal, print, emboss, emission of the panel, knob
 'silver':('#c9cac6',.6,'#17181a','#b4b5b1',.55,'#1b1b1d'),
 'yellow':('#efbe1c',.0,'#1c1709','#d9a514',.55,'#1b1b1d'),
 'c64':('#7468c0',.0,'#130c3a','#6458b4',.55,'#1b1b1d'),
 'modded':('#1b1c1e',.0,'#6f8ba7','#17181a',.6,'#1b1b1d')}
def skin(R,name):
    sh,me,pr,em,gl,kn=SKINS[name]
    R['shell'].inputs['Base Color'].default_value=(*rig.rgb(sh),1); R['shell'].inputs['Metallic'].default_value=me
    R['emboss'].inputs['Base Color'].default_value=(*rig.rgb(em),1); R['emboss'].inputs['Metallic'].default_value=me
    R['print'].inputs['Base Color'].default_value=(*rig.rgb(pr),1); R['knob'].inputs['Base Color'].default_value=(*rig.rgb(kn),1)
    for a,_,_ in R['glow']: a.inputs[1].default_value=gl
def ui(R,path):
    R['img'].source='FILE'; R['img'].filepath=path; R['img'].reload()
def camera(s,name,p,t,f,focus=None,fstop=4):
    c=bpy.data.cameras.new(name); o=bpy.data.objects.new(name,c); s.collection.objects.link(o); aim(o,p,t); c.lens=f; c.dof.use_dof=True; c.dof.aperture_fstop=fstop*.1; c.dof.focus_distance=(Vector(focus or t)-Vector(p)).length; c.clip_end=5000; return o
def aim(o,p,t,roll=0):
    o.location=p; q=(Vector(t)-Vector(p)).to_track_quat('-Z','Y'); o.rotation_mode='QUATERNION'
    from mathutils import Quaternion
    o.rotation_quaternion=q@Quaternion((0,0,1),roll)

SETS={ # floor, world colour, world strength, lights top key front rim sun, floor roughness
 'dark':('#1c1c1f','#15161a',.35,700,260,160,420,0),
 'off':('#0a0a0b','#050506',0,0,0,0,0,0),
 'grey':('#b9b8b3','#b9b8b3',.42,620,330,230,160,1900),
 'red':('#b3121f','#b3121f',.45,620,330,230,160,1900),
 'yellow':('#f0b90c','#f0b90c',.45,620,330,230,160,1900),
 'violet':('#8b80d8','#8b80d8',.45,620,330,230,160,1900),
 'black':('#08080a','#08080a',.2,160,40,24,260,0)}
def place(R,name):
    fl,wc,ws,*e=SETS[name]
    R['floor'].inputs['Base Color'].default_value=(*rig.rgb(fl),1); R['world'].inputs[0].default_value=(*rig.rgb(wc),1); R['world'].inputs[1].default_value=ws
    for k,v in zip(('top','key','front','rim','sun'),e): R['lights'][k].data.energy=v
import math
def turn(R,cid,v,lo=0,hi=99):
    R['knobs'][cid][1].rotation_euler.z=math.radians(135-270*(v-lo)/(hi-lo))
DEFAULT={0:(0,-50,50),1:(42,),2:(96,),3:(80,),4:(78,),5:(80,),6:(8,),7:(58,),8:(48,),9:(15,),10:(50,),11:(10,),12:(0,),17:(128,40,240),18:(12,0,60),21:(70,),
 30:(60,),31:(80,),32:(68,),33:(70,),34:(58,),35:(60,),36:(38,),37:(14,),38:(55,),39:(45,),40:(38,),41:(128,40,240),42:(12,0,60),43:(45,),44:(60,),45:(60,),46:(72,)}
