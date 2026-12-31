# A poster instead of a film: the machine in the dark, once as a picture and once as a mask, so the name can stand behind it.
#   STILL=<look> blender -b --python film.py -- track 0 1 1 <percent of 4K> <samples> <folder> <frame>
#   node still.mjs <look> puts light and words on it
import bpy,math
from mathutils import Vector
import rig,stage
LOOKS={ # camera: distance, angle, height; what it looks at; lens
 'poster':dict(cam=(39,-23,21),at=(0,.6,1.0),lens=62,skin='silver'),
 'evil':dict(cam=(39,-23,21),at=(0,.6,1.0),lens=62,skin='modded')}   # with the film dark, for its cover
def shoot(s,R,look,fn,spp,pct):
    L=LOOKS[look]; s.render.resolution_x,s.render.resolution_y=3840,2160; s.render.resolution_percentage=pct; s.cycles.samples=spp; s.cycles.adaptive_threshold=.01; s.render.use_motion_blur=False
    stage.skin(R,L['skin'])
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

# The loop for the README: a terminal, the program in it, the machine for a moment, and back to the prompt
#   node perf.mjs loop; node still.mjs prompt
#   LOOP=1 blender -b --python film.py -- loop 0 215 1 <percent of 1600x900> <samples> <folder> [frame,frame,...]
#   node still.mjs loop <folder>, scale to 1280x720, then img2webp -loop 0 -kmin 3 -kmax 5 -lossy -q 76 -m 4 -d 50 f*.png -o grooveterm-loop.webp
#   20 frames per second, 6 bars. With fewer whole pictures (-kmax) the dark areas get blocky
RATE,N=20,215
ease=lambda u:(lambda v:v*v*v*(v*(6*v-15)+10))(max(0,min(1,u)))
RUN,QUIT=.96,5.66                                            # the program starts and ends
near=lambda b:1-ease((b-.88)/.5)+ease((b-QUIT+.02)/.34)      # close to the prompt
depth=lambda b:ease((b-2.92)/.62)-ease((b-4.95)/.6)          # 1 is the machine, 0 is flat
def grown(b): # knobs and keys: up with a little overshoot, down before the camera is above them
    if b>4.6: return max(.015,1-ease((b-4.92)/.42))
    t=(b-3.04)*1.8; return .015 if t<=0 else max(.015,1-math.exp(-9*t)*math.cos(13*t)*max(0,1-t/1.2))
def typed(b): return max(0,min(10,int((b-.24)/.05))) if b<QUIT else 0
def cursor(b): return 1 if .2<b<.86 else int(b*4+.5)%2==0
BAR_H=.44
def window(R):
    """The window of a terminal around the panel"""
    import bmesh
    alpha=[]
    def flat(name,color):
        m,t,b=rig.mat(name); b.inputs['Base Color'].default_value=(0,0,0,1); b.inputs['Specular IOR Level'].default_value=0; b.inputs['Roughness'].default_value=1; b.inputs['Emission Color'].default_value=(*rig.rgb(color),1); b.inputs['Emission Strength'].default_value=1; alpha.append(b.inputs['Alpha']); return m
    bar,edge,grey=flat('w-bar','#34353a'),flat('w-edge','#4a4b51'),flat('w-text','#b4b5b8'); out=[]
    def poly(pts,m,z):
        bm=bmesh.new(); bm.faces.new([bm.verts.new((x,y,0)) for x,y in pts]); o=rig.obj('window',bm,[m],R['root'],False); o.location.z=z; out.append(o)
    w,h=rig.W/2+.05,rig.H/2+.05; t=h+BAR_H; r=.16
    def outline(e): # round at the top, as wide as e more
        q=[(-w-e,-h-e),(w+e,-h-e)]
        for cx,a0 in((w-r,0),(-w+r,90)): q+=[(cx+(r+e)*math.cos(math.radians(a0+a)),t-r+(r+e)*math.sin(math.radians(a0+a))) for a in range(0,91,10)]
        return q
    # a ring for the edge, so the panel stays free
    a,b=outline(.022),outline(0)
    for i in range(len(a)): j=(i+1)%len(a); poly([a[i],a[j],b[j],b[i]],edge,.036)
    top=[p for p in b if p[1]>h]; poly([(-w,h),(w,h),*top],bar,.034)
    for k,c in enumerate(('#e0443e','#dea123','#1aab29')):
        cx=-w+.26+.24*k; poly([(cx+.072*math.cos(i*math.pi/16),h+BAR_H/2+.072*math.sin(i*math.pi/16)) for i in range(32)],flat('w-dot%d'%k,c),.038)
    c=bpy.data.curves.new('w-title','FONT'); c.body='zsh \u2014 136\u00d734'; c.font=bpy.data.fonts.load(rig.WEB+'/fonts/JetBrainsMono-Bold.woff'); c.size=.2; c.align_x='CENTER'; c.align_y='CENTER'; c.materials.append(grey)
    o=bpy.data.objects.new('w-title',c); bpy.context.scene.collection.objects.link(o); o.parent=R['root']; o.location=(0,h+BAR_H/2,.038); out.append(o)
    return out,alpha
def loop(s,R,D,env,state,frames,fn,spp,pct):
    from mathutils import Matrix
    s.render.resolution_x,s.render.resolution_y=1600,900; s.render.resolution_percentage=pct; s.render.image_settings.file_format='PNG'
    win,alpha=window(R); rx=math.degrees(R['root'].rotation_euler.x); tilt=Matrix.Rotation(R['root'].rotation_euler.x,4,'X'); fps,bar,t0=D['fps'],D['bar'],D['start']
    far=26.6; wide=far*36/60; tall=wide*9/16; zoom=2.7
    whole=Vector((0,rig.H/2+BAR_H+.32-tall/2,0)); close=Vector((-rig.W/2-.35+wide/zoom/2,rig.H/2+BAR_H+.35-tall/zoom/2,0))
    c=bpy.data.cameras.new('loop'); o=bpy.data.objects.new('loop',c); s.collection.objects.link(o); c.dof.use_dof=True; c.clip_end=5000; s.camera=o
    for i in range(-1,N+2):
        b=i/RATE/bar; b=b%6; w=depth(b); n=near(b); z=zoom**n
        mid=tilt@whole.lerp(close,(1-1/z)/(1-1/zoom)); az,el,d,lens=w*(-24+3*(b-3.5)),(90-rx)*(1-w)+w*21,far/z*(1-w)+39*w,60+2*w; a,e=math.radians(az),math.radians(el)
        at=mid.lerp(Vector((0,.6,1.0)),w); p=at+Vector((math.sin(a)*math.cos(e),-math.cos(a)*math.cos(e),math.sin(e)))*d
        stage.aim(o,p,at); c.lens=lens; c.dof.aperture_fstop=1.6-.7*w; c.dof.focus_distance=(p-mid.lerp(Vector((-1.5,-1.0,0)),w)).length
        for k in('location','rotation_quaternion'): o.keyframe_insert(k,frame=i)
        c.keyframe_insert('lens',frame=i); c.dof.keyframe_insert('focus_distance',frame=i)
    floor=[q for q in s.objects if q.type=='MESH' and any(m and m.name.startswith('floor') for m in q.data.materials)]; bounces=s.cycles.max_bounces
    for i in frames:
        b=i/RATE/bar; w=depth(b); g=grown(b); on=RUN<=b<QUIT; f=max(0,round((t0+(b-1)*bar)*fps)); lit=ease(w*1.15)
        s.frame_set(i); state(f,b=9.5,ends=False); stage.skin(R,'silver')
        stage.ui(R,f'{rig.WORK}/cap/loop/{f:04d}.png' if on else f'{rig.WORK}/cap/loop/prompt-{typed(b)}-{int(cursor(b))}.png')
        for q in R['decks'][R['deck']]:
            m=q.name
            if m.startswith(('knob','key','slot')):
                for x in(q,*q.children_recursive): x.hide_render=g<.02
            if m.startswith('knob'): q.scale.z=g
            elif m.startswith('key'): q.location.z-=.144*(1-min(1.15,g))
            elif m.startswith(('leds','dleds','grid')): q.scale.z=g; q.hide_render=g<.05
        R['ptr'].default_value=.6*min(1,g); av=1-ease(w*2.6)
        for x in win: x.hide_render=av<.01
        for x in alpha: x.default_value=av
        R['floor'].inputs['Base Color'].default_value=(*rig.rgb('#0b0b0d'),1); R['world'].inputs[0].default_value=(*rig.rgb('#0a0a0d'),1); R['world'].inputs[1].default_value=.25*lit
        for k,v in dict(top=520,key=420,front=170,rim=170,sun=0).items(): R['lights'][k].data.energy=v*lit
        e=env[f]; R['tub'].default_value=(1.3+.9*e)*lit; R['lamp'].default_value=14*lit
        for l in R['under']: l.energy=(55+65*e)*lit
        for ad,la,bo in R['glow']: ad.inputs[1].default_value=1-.38*lit; la.inputs[1].default_value=bo*(1+.15*lit)
        for x in floor: x.hide_render=False
        s.render.film_transparent=False; s.render.image_settings.color_mode='RGB'; s.cycles.samples=spp; s.cycles.max_bounces=bounces; s.cycles.seed=7; s.render.use_motion_blur=True; s.render.motion_blur_shutter=.5
        s.render.filepath=f'{fn}/{i:03d}.png'; bpy.ops.render.render(write_still=True)
        if w<=0: continue   # no words behind the flat window
        for x in floor: x.hide_render=True
        s.render.film_transparent=True; s.render.image_settings.color_mode='RGBA'; s.cycles.samples=16; s.cycles.max_bounces=0
        s.render.filepath=f'{fn}/{i:03d}-mask.png'; bpy.ops.render.render(write_still=True)
