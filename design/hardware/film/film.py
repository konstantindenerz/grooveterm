# One film, frame by frame: camera, light and what moves. Usually started by run.sh or preview.sh
# blender -b --python film.py -- <film> <from> <to> <step> <percent> <samples> <outdir> [mod n]
import sys,os,json,math,time; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import bpy,rig,stage,numpy as np
from mathutils import Vector,Matrix,noise
HERE=os.path.dirname(os.path.abspath(__file__))
a=sys.argv[sys.argv.index('--')+1:]; NAME=a[0]; F0,F1,STEP,PCT,SPP=map(int,a[1:6]); OUT=a[6]; frames=list(range(F0,F1,STEP))
if len(a)>7: frames=[int(x) for x in a[7].split(',')]
D=json.load(open(f'{rig.WORK}/cap/{NAME}.json')); FPS=D['fps']; BAR=D['bar']; T0=D['start']
rig.clear(); R=rig.build(); stage.build(R); s=bpy.context.scene; stage.engine(s,SPP); s.render.resolution_percentage=PCT
s.render.use_motion_blur=True; s.render.motion_blur_shutter=.45; s.render.fps=FPS
tilt=Matrix.Rotation(R['root'].rotation_euler.x,4,'X')
P=lambda c,r,z=0:tilt@Vector((rig.X(c),rig.Y(r),z))
V=lambda x,y,z:Vector((x,y,z))
N=lambda d:tilt@Vector((0,0,d))   # straight above the panel
ease=lambda u:u*u*(3-2*u)
clamp=lambda v,l=0,h=1:max(l,min(h,v))
# ---- sound: level of the low end, for the light in the tub
pcm=np.fromfile(f'{rig.WORK}/cap/{NAME}.f32',dtype=np.float32); n=48000//FPS
f=np.fft.rfft(pcm); fr=np.fft.rfftfreq(len(pcm),1/48000); f[fr>110]=0; low=np.abs(np.fft.irfft(f,len(pcm)))
low=np.array([low[i*n:(i+1)*n+400].max() if low[i*n:(i+1)*n].size else 0 for i in range(D['frames'])]); cut=int((T0+8*BAR)*FPS) if NAME=='dark' else 0   # the bass alone is measured for itself, or the kick makes it look weak
for q in(slice(0,cut),slice(cut,None)):
    if low[q].size: low[q]/=np.percentile(low[q],97)+1e-9
env=[];e=0
for v in low: e=max(min(1,float(v)),e*.80); env.append(e)

class Shot:
    # keys: (pos, target, lens, fstop, focus or None); the path is spread evenly over the shot
    def __init__(s,b0,b1,keys,curve='soft',hand=.010,**kw): s.b0,s.b1,s.keys,s.curve,s.hand,s.kw=b0,b1,keys,curve,hand,kw
    def at(s,b):
        u=(b-s.b0)/(s.b1-s.b0); k=s.keys
        if s.curve=='soft': u=.5*u+.5*ease(clamp(u)) if 0<=u<=1 else u
        elif s.curve=='ease': u=ease(clamp(u))
        elif s.curve=='out': u=1-(1-clamp(u))**3
        x=u*(len(k)-1); i=int(clamp(math.floor(x),0,len(k)-2)); w=x-i
        q=[]
        for j in range(5):
            p1,p2=k[i][j],k[i+1][j]
            if p1 is None: q.append(None); continue
            p0=k[i-1][j] if i>0 else p1+(p1-p2); p3=k[i+2][j] if i+2<len(k) else p2+(p2-p1)
            q.append(.5*((2*p1)+(p2-p0)*w+(2*p0-5*p1+4*p2-p3)*w*w+(3*p1-p0-3*p2+p3)*w**3))
        return q
L=lambda pos,tgt,lens=85,fstop=4,focus=None:(pos,tgt,lens,fstop,focus if focus is not None else tgt)
def sweepcam(c,r,dist,az,el,z=0):
    # position around a point of the panel: azimuth 0 is the player, 90 the right side
    t=P(c,r,z); A,E=math.radians(az),math.radians(el)
    return t+V(math.sin(A)*math.cos(E),-math.cos(A)*math.cos(E),math.sin(E))*dist
def arc(c,r,z,lens,fstop,*k): return [L(sweepcam(c,r,d,az,el,z),P(c,r,z),lens,fstop) for d,az,el in k]
C=V(0,-.15,-.55)
def orb(lens,fstop,*k,t=C,focus=None):
    o=[]
    for d,az,el in k:
        A,E=math.radians(az),math.radians(el); p=t+V(math.sin(A)*math.cos(E),-math.cos(A)*math.cos(E),math.sin(E))*d
        o.append(L(p,t,lens,fstop,focus or p+(t-p)*(1-2.6/d)))
    return o
top=lambda d:L(P(68,17)+N(d)+V(0,-.001,0),P(68,17),60,16)
whip=lambda i,n,u:(-95*(max(0,.13-u)/.13)**2.2 if i>0 else 0)+(95*(max(0,u-.87)/.13)**2.2 if i<n else 0)
row=lambda r,c0,c1,d,az,el,lens,fs,z=0,az1=None:[L(sweepcam(c0,r,d,az,el),P(c0+3,r,z),lens,fs),L(sweepcam(c1,r,d,az if az1 is None else az1,el),P(c1+3,r,z),lens,fs)]
# the flat end: straight from above, then the panel moves to the lower third
end=lambda up:L(P(68,17)+N(26.4)+tilt@V(0,up,0),P(68,17)+tilt@V(0,up,0),60,16)
if NAME=='track':
    END=26
    SHOTS=[
     Shot(-1.7,1,[top(26.4),top(26.0)],'soft',0),
     Shot(1,2,[top(26.0),*orb(60,8,(25,-8,64),(24,-22,46),t=V(0,-.1,-.45))],'ease',0),
     Shot(2,3,arc(45,20.6,.1,85,2.6,(7.4,-40,24),(6.6,-24,30))),
     Shot(3,4,arc(15,4.3,.3,85,2.4,(5.6,-34,30),(4.9,-14,36))),
     Shot(4,5,arc(106,4.3,.3,85,2.4,(5.4,34,28),(4.8,16,38))),
     Shot(5,6,row(28.4,12,98,4.8,-20,42,75,4),'lin'),
     Shot(6,7,arc(38,29.6,0,75,4,(6.0,16,46),(5.3,4,52))),
     Shot(7,8,orb(60,8,(26,-24,38),(24,-14,42),(22.5,-6,46),t=V(.6,-.2,-.4))),
     Shot(8,9,row(18.4,44,118,5.0,-32,26,80,2.8,.1,-22),'lin'),
     Shot(9,10,arc(70,28.4,0,85,3,(7.6,-34,28),(6.8,-20,34))),
     Shot(10,11,arc(82,22,0,70,5,(12.4,24,50),(11.2,10,56))),
     Shot(11,12,orb(60,6,(25,30,22),(23.6,18,27),t=V(.3,-.3,-.5))),
     Shot(12,13,arc(119,12.6,0,85,2.8,(4.6,-30,40),(4.2,-12,46))),
     Shot(13,14,arc(14.5,4.3,.3,100,2.2,(6.0,-52,14),(5.0,-30,24))),
     Shot(14,15,orb(60,7,(24,-32,25),(26,-18,29)),'out'),
     Shot(15,16,arc(45,11.3,0,85,2.4,(5.6,30,26),(5.0,10,34))),
     Shot(16,17,arc(27,30.6,0,80,4,(6.2,-24,40),(5.4,-8,48))),
     *[Shot(q,q+1,orb(62,9,*[(30-.8*u,-20+14*i+12*u+whip(i,3,u),33+2*u) for u in[k/40 for k in range(41)]],t=V(0,1.5,-.55)),'lin',0) for i,q in enumerate((17,18,19))],
     Shot(20,21,orb(62,9,*[(29-.8*u,10-10*u+whip(1,1,u),36+10*u) for u in[k/40 for k in range(41)]],t=V(0,0,-.55)),'lin',0),
     Shot(21,23,orb(58,8,(42,-40,14),(40,-24,17),(38.5,-8,20),t=V(-2.3,0,2.15))),
     Shot(23,24,[*orb(60,8,(27,-8,40),(26.6,-3,62),t=V(0,-.1,-.4)),end(0)],'ease',0),
     Shot(24,27,[end(0),end(0)],'lin',0)]
else:
    END=14
    SHOTS=[
     Shot(-2,1,orb(85,2.6,(9.6,-44,7),(8.6,-32,9),t=V(-5.2,-3.9,-1.25),focus=V(-6.1,-4.2,-1.35))),
     Shot(1,2,row(26.5,12,98,4.0,-30,24,85,3.2),'lin'),
     Shot(2,3,arc(14.5,4.2,.3,100,2.0,(5.4,-46,15),(5.0,-26,22))),
     Shot(3,4,arc(45,11.4,0,100,2.2,(5.6,50,16),(5.2,28,22))),
     Shot(4,5,arc(124,15,0,85,2.2,(4.9,56,20),(4.6,34,27))),
     Shot(5,6,row(20.8,24,58,4.6,-46,20,85,2.6,.1),'lin'),
     Shot(6,7,arc(59,3.4,0,85,3,(5.4,-16,64),(4.4,6,72))),
     Shot(7,8,orb(60,8,(24,0,16),(16,0,22),t=V(0,.2,-.5)),'lin'),
     Shot(8,8.5,orb(60,7,(24.5,-32,27),(26,-26,29),t=V(.4,-.2,-.5)),'out'),
     Shot(8.5,9,row(18.4,46,84,4.8,-34,22,80,2.6,.1),'lin'),
     Shot(9,9.5,arc(72,27.6,0,85,2.8,(7.4,34,24),(7.0,24,28)),'lin'),
     Shot(9.5,10,orb(60,7,(25,26,40),(26,20,38),t=V(.3,-.2,-.5)),'out'),
     Shot(10,10.5,arc(14.5,4.2,.3,85,2.4,(4.8,24,26),(4.6,14,28)),'lin'),
     Shot(10.5,11,orb(85,2.8,(9.2,36,8),(8.8,42,9),t=V(5.3,-3.9,-1.2),focus=V(6.1,-4.2,-1.3)),'lin'),
     Shot(11,11.75,orb(60,8,(18,0,30),(25,0,40),t=V(0,0,-.4)),'out'),
     Shot(11.75,12,[*orb(60,8,(26,0,62),t=V(0,-.1,-.4)),end(0)],'ease',0),
     Shot(12,15,[end(0),end(0)],'lin',0)]
# the last move of both: the panel slides down
FLAT=END-2
for i,sh in enumerate(SHOTS):
    c=bpy.data.cameras.new('s%d'%i); o=bpy.data.objects.new('s%d'%i,c); s.collection.objects.link(o); sh.cam=o; c.dof.use_dof=True; c.clip_end=5000; o.rotation_mode='QUATERNION'; prev=None
    fa,fb=int((T0+sh.b0*BAR)*FPS)-2,int((T0+sh.b1*BAR)*FPS)+3
    for fr_ in range(fa,fb):
        b=(fr_/FPS-T0)/BAR; p,t,lens,fs,fo=sh.at(b); up=tilt@V(0,4.75*ease(clamp((b-FLAT-.1)/.45)) if b>=FLAT else 0,0); p,t,fo=p+up,t+up,fo+up; q=fr_/FPS*.55+i*7.3; dist=(t-p).length
        j=Vector((noise.noise((q,0,0)),noise.noise((0,q,5)),noise.noise((3,0,q))))*sh.hand*dist
        p=p+j; t=t+Vector((j.z,j.x,j.y))*.5
        stage.aim(o,p,t)
        if sh.keys[0][3]==16 and sh.keys[1][3]==16: # straight from above: up is away from the player
            o.rotation_quaternion=Matrix.Rotation(R['root'].rotation_euler.x,3,'X').to_quaternion()
        elif sh.keys[0][3]==16 or sh.keys[-1][3]==16:
            w=clamp((b-sh.b0)/(sh.b1-sh.b0)/.45) if sh.keys[0][3]==16 else clamp((sh.b1-b)/(sh.b1-sh.b0)/.45); qq=Matrix.Rotation(R['root'].rotation_euler.x,3,'X').to_quaternion(); o.rotation_quaternion=qq.slerp(o.rotation_quaternion,ease(w)) if w<1 else o.rotation_quaternion
        if prev and prev.dot(o.rotation_quaternion)<0: o.rotation_quaternion.negate()
        prev=o.rotation_quaternion.copy()
        c.lens=lens; c.dof.focus_distance=(fo-p).length; c.dof.aperture_fstop=fs*.1
        o.keyframe_insert('location',frame=fr_); o.keyframe_insert('rotation_quaternion',frame=fr_); c.keyframe_insert('lens',frame=fr_); c.dof.keyframe_insert('focus_distance',frame=fr_); c.dof.keyframe_insert('aperture_fstop',frame=fr_)
KN={0:('tune',-50,50),1:('cutoff',),2:('reso',),3:('envelope',),4:('decay',),5:('accent',),6:('soft_attack',),7:('normal_decay',),8:('accent_decay',),9:('tracking',),10:('drive',),11:('slide',),12:('filter_fm',),17:('tempo',40,240),18:('shuffle',0,60),21:('volume',),
    30:('drum_accent',),32:('snare',),33:('toms',),34:('cymbal_clap',),35:('hi_hat',),36:('bd_tune',),37:('bd_decay',),38:('snappy',),39:('tom_tune',),40:('hat_decay',),41:('tempo',40,240),42:('shuffle',0,60),43:('dist_drive',),44:('dist_tone',),45:('dist_level',),46:('drum_volume',)}
stage.turn(R,31,91)
LED={**{'n%d'%k:(20+7*i,20) for i,k in enumerate([0,2,4,5,7,9,11,12])},**{'b%d'%k:(c,17) for k,c in((1,24),(3,31),(6,45),(8,52),(10,59))},'down':(78,19),'up':(83,19),'acc':(89,19),'slide':(94,19)}
lit=lambda f,xy:any(l[0]==xy[0] and l[1]==xy[1] and (l[2]>>16)>200 for l in D['states'][f]['leds'])
def PART(n):
    if n.startswith('knob'): return 6.9
    if n.startswith('key'): return 5.7
    if n.startswith(('leds','dleds','grid','glass')): return 5.1
    if n.startswith(('plate','gap','slot')): return 4.5
    if n.startswith(('the tub','lamp','foot','under','pcb','plug')): return None
    return 0
def pop(b,at): # rises with a little overshoot
    t=(b-at)*BAR
    return .015 if t<=0 else max(.015,1-math.exp(-13*t)*math.cos(19*t))
# which machine is in front, and since when
FRONT=['d' if x['state']['machine']=='Drums' else 'b' for x in D['states']]; SINCE=[]; q=-9
for i,k in enumerate(FRONT):
    if i and k!=FRONT[i-1]: q=(i/FPS-T0)/BAR
    SINCE.append(q)
# a key of the drums goes down when it is typed: the frames where the picture of a step key changes come from the keys
import re,subprocess
HITS=json.loads(subprocess.run(['node','--input-type=module','-e',f"import {{FILMS}} from '{HERE}/perf.mjs';let c=0,on=false,o=[];const e=FILMS['{NAME}'].events.map((x,i)=>[...x,i]).sort((a,b)=>a[0]-b[0]||a[2]-b[2]);for(const[t,k]of e){{if(k=='0')on=!on;else if(on&&k=='Right')c=(c+1)%16;else if(on&&k=='Left')c=(c+15)%16;else if(on&&k=='Enter')o.push([t,c]);else if(on&&k=='e')o.push([t,-1])}};console.log(JSON.stringify(o));process.exit()"],capture_output=True,text=True,cwd=rig.WORK,env={**os.environ,'WORK':rig.WORK}).stdout.strip() or '[]')
def mix(a,b,w): return tuple(x+(y-x)*w for x,y in zip(a,b))
def light(setA,setB,w,dim=1):
    A,B=stage.SETS[setA],stage.SETS[setB]
    R['floor'].inputs['Base Color'].default_value=(*mix(rig.rgb(A[0]),rig.rgb(B[0]),w),1); R['world'].inputs[0].default_value=(*mix(rig.rgb(A[1]),rig.rgb(B[1]),w),1); R['world'].inputs[1].default_value=(A[2]+(B[2]-A[2])*w)*dim
    for k,x,y in zip(('top','key','front','rim','sun'),A[3:],B[3:]): R['lights'][k].data.energy=(x+(y-x)*w)*dim
def state(fr_,b=None,ends=True):
    b=(fr_/FPS-T0)/BAR if b is None else b; st=D['states'][fr_]['state']; e=env[fr_]; deck=FRONT[fr_]
    if R['deck']!=deck: rig.front(R,deck)
    for cid,(k,*lh) in KN.items(): stage.turn(R,cid,float(st[k]),*(lh or (0,99)))
    down={}
    for k,xy in LED.items(): down[k]=max([0]+[1-g*.3 for g in range(4) if fr_-g>=0 and lit(fr_-g,xy)])
    for i in range(16): down['p%d'%i]=max([0]+[1-clamp((b-t)*BAR-.09,0,.08)/.08 for t,c in HITS if 0<=(b-t)*BAR<.17 and c in(i,-1)])
    down['run']=1 if 0<=b*BAR<.14 or 0<=(b-END)*BAR<.14 else 0
    glow,tub,under=.55,.9+.9*e,26+40*e
    # out of the picture, and back into it at the end
    sink=1-ease(clamp((b-(FLAT-1 if NAME=='track' else FLAT-.6))/(.8 if NAME=='track' else .5)))
    first=NAME=='track' and SINCE[fr_]<0
    def out(kind,x):
        if not ends: return 1
        if SINCE[fr_]<0: g=pop(b,1+.25*kind) if first else 1
        else: g=pop(b,SINCE[fr_]+.05+.10*(x+7)/14+.03*kind)
        return max(.015,g*sink)
    for o in R['decks'][deck]:
        n=o.name; x=o.location.x; gone=out(0 if n.startswith('knob') and o.location.y>1.8 else 1 if n.startswith('knob') else 2,x)<.02
        if n.startswith(('knob','key','slot')): # in the flat picture nothing of them is left
            for q in(o,*o.children_recursive): q.hide_render=gone
        if n.startswith('knob'): o.scale.z=out(0 if o.location.y>1.8 else 1,x)
        elif n.startswith('key'): q=out(2,x); o.location.z=.006-.144*(1-min(1.15,q))-.075*down.get(n[4:].split('.')[0],0)*(q>.5)
        elif n.startswith(('leds','dleds','grid')): q=out(3,0); o.scale.z=q; o.hide_render=q<.05
    if NAME=='track':
        skin='silver'
        if b<1: light('off','off',0); glow=1.0; tub=under=0
        elif b<2.4: w=ease(clamp((b-1)/1.0)); light('off','grey',w); glow=1-.62*w; tub*=clamp((b-1.5)*4); under*=clamp((b-1.5)*4)
        elif b<12 or 14<=b<17 or 20<=b<23: light('grey','grey',0); glow=.38
        elif b<14: w=clamp((b-12)/.5); light('grey','dark',w); glow=.38+.1*w; under*=1.2
        elif b<18: light('yellow','yellow',0); skin='yellow'; glow=.10
        elif b<19: light('violet','violet',0); skin='c64'; glow=.10
        elif b<20: light('black','black',0); skin='modded'; glow=.55
        else: w=ease(clamp((b-23)/.85)); light('grey','off',w); glow=.38+.62*w; tub*=1-w; under*=1-w
        if 14<=b<15: tub+=.8*math.exp(-3*(b*4%1)); under+=60*math.exp(-3*(b*4%1))
        for k,o in R['words'].items(): o.hide_render=not(17<=b<20 and k==skin)
        fl={'yellow':'#d79c00','c64':'#7468c0','modded':'#303238'}.get(skin,'#888888')
        R['wordmat'].inputs['Base Color'].default_value=(*rig.rgb(fl),1)
        # apart on one, together again on the last beat
        x=0
        if 21<=b<23:
            x=1-math.exp(-7*(b-21)*BAR)*math.cos(6*(b-21)*BAR) if b<22.7 else 1-ease(clamp((b-22.7)/.24))**2
            x+=.03*math.sin((b-21)*4) if b<22.7 else 0
        for o,z in R['parts']:
            n=o.name; f=PART(n)
            if f is None: continue
            o.location.z=(o.location.z if n.startswith('key') and o in R['decks'][deck] else z)+f*x
        R['pcb'].location.z=-.75+2.6*x
        for o in R['pcb'].children: o.hide_render=not 21<=b<23
    else:
        skin='modded'; dim=1
        flick=lambda t:0 if t<0 else (1 if t>.35 else (1 if int(t*24)%3 else .15))
        if b<1: dim=.0; on=flick((b+.75)*BAR); tub=on*(.75+.8*e); under=on*(16+30*e); glow=.35*clamp((b+.1)*8)
        elif b<4: dim=.35; glow=.5
        elif b<7: dim=.55; glow=.5
        elif b<8: w=(b-7); dim=.5*(1-clamp(w/.7)); tub=(1.0+.8*e)*(1-clamp((w-.55)/.2)); under=30*(1-clamp((w-.55)/.2)); glow=.5*(1-.75*clamp((w-.5)/.25))
        else:
            hit=math.exp(-9*(b*4%1)*BAR/4); w=ease(clamp((b-11.4)/.6)); tub=(1.0+2.0*hit)*(1-w); under=(30+110*hit)*(1-w); dim=(.75+.5*hit)*(1-w); glow=.62+.38*w
        light('black','black',0,dim)
    stage.skin(R,skin); R['ptr'].default_value=.6*sink
    R['tub'].default_value=1.25*tub; R['lamp'].default_value=9*clamp(tub,0,1.6)
    for l in R['under']: l.energy=under
    for (ad,la,bo) in R['glow']: ad.inputs[1].default_value=glow; la.inputs[1].default_value=bo*(clamp(glow/.5) if NAME=='dark' and 7<=b<8 else 1)
for o in (R['plug'],*R['plug'].children,*R['pcb'].children): o.hide_render=True
os.makedirs(OUT,exist_ok=True); s.render.image_settings.file_format='PNG' if PCT==100 else 'JPEG'; ext='png' if PCT==100 else 'jpg'
from bpy_extras.object_utils import world_to_camera_view as wcv
def dead(fn,cam,b):
    # share of the LED domes in view that came out as pure black. None: nothing to judge
    if NAME=='track' and (b<2.2 or 21<=b): return None
    if NAME!='track' and (b<1 or 7.2<b<8.2 or b>11.3): return None
    im=bpy.data.images.load(fn); w,h=im.size; px=np.empty(w*h*im.channels,np.float32); im.pixels.foreach_get(px); ch=im.channels; bpy.data.images.remove(im); px=px.reshape(h,w,ch)
    M=R['root'].matrix_world; v=[]
    for c,r in R['sites'][R['deck']]:
        q=wcv(s,cam,M@Vector((rig.X(c+.5),rig.Y(r+.5),.032)))
        if .02<q.x<.98 and .02<q.y<.98 and q.z>0: v.append(px[int(q.y*h),int(q.x*w),:3].max())
    return None if len(v)<4 else float(np.mean(np.array(v)<1.5/255))
if os.environ.get('STILL'):
    import still; state(frames[0]); stage.ui(R,f'{rig.WORK}/cap/{NAME}/{frames[0]:04d}.png'); still.shoot(s,R,os.environ['STILL'],f"{OUT}/{os.environ['STILL']}",SPP,PCT)
    os._exit(0)
if os.environ.get('LOOP'):
    import still; still.loop(s,R,D,env,state,frames,OUT,SPP,PCT); os._exit(0)
if os.environ.get('ANCHOR'):
    # where the layers of the exploded view are in the picture, for the labels: left edge of panel, board and case
    o={}
    for fr_ in range(int((T0+21*BAR)*FPS),int((T0+23*BAR)*FPS)+1):
        s.frame_set(fr_); state(fr_); cam=next(x.cam for x in SHOTS if x.b0-1e-6<=(fr_/FPS-T0)/BAR<x.b1-1e-6 or x is SHOTS[-1]); bpy.context.view_layer.update(); M=R['root'].matrix_world
        zp=next(q.location.z for q in R['root'].children if q.name=='plate'); zb=R['pcb'].location.z
        o[fr_]=[[round(v,4) for v in(lambda q:(q.x,1-q.y))(wcv(s,cam,M@Vector((-rig.W/2+.1,-1.2,z))))] for z in(zp,zb,-.5)]
    json.dump(o,open(f'{rig.WORK}/cap/{NAME}-anchor.json','w')); os._exit(0)
if os.environ.get('CHECK'):
    bad=[]
    for fr_ in frames:
        fn=f'{OUT}/{fr_:04d}.png'
        if not os.path.exists(fn): continue
        b=(fr_/FPS-T0)/BAR; s.frame_set(fr_); rig.front(R,FRONT[fr_]); cam=next((x.cam for x in SHOTS if x.b0-1e-6<=b<x.b1-1e-6),SHOTS[-1].cam); d=dead(fn,cam,b)
        if d is not None and d>.4: bad.append(fr_)
    print('BAD',len(bad),bad,flush=True); json.dump(bad,open(f'{rig.WORK}/bad-{NAME}.json','w')); os._exit(0)
t0=time.time(); k=0
for fr_ in frames:
    fn=f'{OUT}/{fr_:04d}.{ext}'
    if os.path.exists(fn) and PCT==100: continue
    if len(a)<=7 and k>=80: break
    b=(fr_/FPS-T0)/BAR
    s.frame_set(fr_); state(fr_); stage.ui(R,f'{rig.WORK}/cap/{NAME}/{fr_:04d}.png')
    t1=time.time(); s.camera=next((x.cam for x in SHOTS if x.b0-1e-6<=b<x.b1-1e-6),SHOTS[-1].cam)
    s.render.motion_blur_shutter=.18 if (NAME=='track' and (5<=b<6 or 8<=b<9)) or (NAME!='track' and (1<=b<2 or 5<=b<6 or 8.5<=b<9)) else .45
    s.cycles.seed=fr_; s.render.filepath=fn; bpy.ops.render.render(write_still=True); k+=1; t2=time.time(); d=dead(fn,s.camera,b) if PCT==100 else None
    if d is not None and d>.4: os.remove(fn); print('DARK LEDS',fr_,round(d,2),flush=True); os._exit(3)
    PCT<100 or k>3 or print('FRAME prep',round(t1-t0,2),'render',round(t2-t1,2))
print('DONE',k,'frames',round((time.time()-t0)/max(1,k),2),'s each')
