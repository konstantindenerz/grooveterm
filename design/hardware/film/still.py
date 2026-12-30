# A poster instead of a film: the machine in the dark, once as a picture and once as a mask, so the name can stand behind it.
#   STILL=<look> blender -b --python film.py -- track 0 1 1 <percent of 4K> <samples> <folder> <frame>
#   node still.mjs <look> puts light and words on it
import bpy,math
from mathutils import Vector
import rig,stage
LOOKS={ # camera: distance, angle, height; what it looks at; lens
 'poster':dict(cam=(39,-23,21),at=(0,.6,1.0),lens=62)}
def shoot(s,R,look,fn,spp,pct):
    L=LOOKS[look]; s.render.resolution_x,s.render.resolution_y=3840,2160; s.render.resolution_percentage=pct; s.cycles.samples=spp; s.cycles.adaptive_threshold=.01; s.render.use_motion_blur=False
    stage.skin(R,'silver')
    R['floor'].inputs['Base Color'].default_value=(*rig.rgb('#0b0b0d'),1); R['world'].inputs[0].default_value=(*rig.rgb('#0a0a0d'),1); R['world'].inputs[1].default_value=.25
    for k,v in dict(top=520,key=420,front=170,rim=170,sun=0).items(): R['lights'][k].data.energy=v
    R['tub'].default_value=1.9; R['lamp'].default_value=14
    for l in R['under']: l.energy=95
    for ad,la,bo in R['glow']: ad.inputs[1].default_value=.62; la.inputs[1].default_value=bo*1.15
    d,az,el=L['cam']; a,e=math.radians(az),math.radians(el); at=Vector(L['at']); p=at+Vector((math.sin(a)*math.cos(e),-math.cos(a)*math.cos(e),math.sin(e)))*d
    s.camera=stage.camera(s,'still',p,at,L['lens'],Vector((-1.5,-1.0,0)),9)
    s.render.image_settings.file_format='PNG'; s.render.filepath=fn+'.png'; bpy.ops.render.render(write_still=True)
    # the mask: no floor, no background
    for o in s.objects:
        if o.type=='MESH' and any(m and m.name.startswith('floor') for m in o.data.materials): o.hide_render=True
    s.render.film_transparent=True; s.render.image_settings.color_mode='RGBA'; s.cycles.samples=32; s.cycles.max_bounces=0; s.render.filepath=fn+'-mask.png'; bpy.ops.render.render(write_still=True)
