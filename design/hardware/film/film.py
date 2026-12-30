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
low=np.array([low[i*n:(i+1)*n+400].max() if low[i*n:(i+1)*n].size else 0 for i in range(D['frames'])]); low/=np.percentile(low,97)+1e-9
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
if NAME=='studio':
    SHOTS=[
     Shot(-1.7,1,[top(26.4),top(26.0)],'soft',0),
     Shot(1,4,[top(26.0),*orb(60,8,(25,-6,66),(24.5,-20,44),(25.5,-31,31),t=V(0,-.1,-.45))],'ease',.0),
     Shot(4,6,arc(15,4.3,.3,85,2.4,(5.6,-34,30),(4.9,-14,36))),
     Shot(6,8,arc(18.5,4.9,.25,85,3.2,(6.6,20,58),(6.0,-6,52))),
     Shot(8,9,arc(124,14.5,0,75,3,(5.6,46,30),(5.2,30,36))),
     Shot(9,10,arc(120,12.9,0,85,2.8,(3.9,-30,40),(4.0,-14,44))),
     Shot(10,11,[L(sweepcam(12,27.4,4.8,-22,42),P(15,27.4),75,4),L(sweepcam(98,27.4,4.8,-14,42),P(101,27.4),75,4)],'lin'),
     Shot(11,12,arc(19,28.6,0,75,3.5,(5.4,18,44),(4.7,4,48))),
     Shot(12,13,arc(82,12.2,0,85,2.8,(4.6,-22,42),(4.3,-8,46))),
     Shot(13,14,arc(51,11.6,0,85,2.4,(5.6,28,26),(5.3,12,33))),
     Shot(14,16,[L(V(9.5,17,4.2),V(.4,3.8,-.7),62,4,V(1,4,-.7)),L(V(3.4,14.6,2.6),V(-2.0,3.9,-.7),66,3.2,V(-2.6,4.2,-.75))]),
     *[Shot(b,b+1,orb(62,9,*[(30-.8*u,-20+14*i+12*u+(-95*(max(0,.13-u)/.13)**2.2 if i>0 else 0)+(95*(max(0,u-.87)/.13)**2.2 if i<3 else 0),33+2*u) for u in[k/40 for k in range(41)]],t=V(0,1.5,-.55)),'lin',0) for i,b in enumerate((16,17,18))],
     Shot(19,20,orb(62,9,*[(30-.8*u,8-10*u-95*(max(0,.13-u)/.13)**2.2,38+34*u) for u in[k/40 for k in range(41)]],t=V(0,.35,-.55)),'lin',0),
     Shot(20,22,orb(58,8,(40,-46,13),(38.5,-26,16),(37,-6,18),t=V(0,0,2.15))),
     Shot(22,23,orb(75,4,(14.5,-54,14),(13.4,-36,17),t=V(-2.6,-2.0,-.6),focus=V(-3.8,-3.2,-.5))),
     Shot(23,27,orb(62,7,(24,26,26),(27,13,24),(28.5,8,23),t=V(0,-.1,1.35)),'out')]
else:
    SHOTS=[
     Shot(-1,1,orb(85,2.6,(9.5,-44,7),(8.6,-34,9),t=V(-5.2,-3.9,-1.25),focus=V(-6.1,-4.2,-1.35))),
     Shot(1,2,[L(sweepcam(10,26.4,4.0,-34,24),P(14,26.6),85,3.2),L(sweepcam(98,26.4,4.0,-26,24),P(102,26.6),85,3.2)],'lin'),
     Shot(2,3,arc(14,4.2,.3,100,2.0,(5.4,-46,15),(5.0,-26,22))),
     Shot(3,4,arc(51,11.6,0,100,2.0,(5.6,50,14),(5.2,30,20))),
     Shot(4,5,arc(124,15,0,85,2.2,(4.7,58,17),(4.4,38,24))),
     Shot(5,6,[L(sweepcam(22,20.8,4.4,-50,17),P(27,20.8,.1),85,2.4),L(sweepcam(56,20.8,4.4,-42,20),P(60,20.8,.1),85,2.4)],'lin'),
     Shot(6,7,arc(61,3.6,0,85,3,(5.4,-16,64),(4.4,6,72))),
     Shot(7,8,orb(60,8,(24,0,16),(16,0,22),t=V(0,.2,-.5)),'lin'),
     Shot(8,8.5,orb(60,7,(24,-34,25),(26,-29,26)),'out'),
     Shot(8.5,9,orb(85,2.8,(9.2,36,8),(8.8,42,9),t=V(5.3,-3.9,-1.2),focus=V(6.1,-4.2,-1.3)),'lin'),
     Shot(9,9.5,arc(14,4.2,.3,85,2.4,(4.8,24,26),(4.6,14,28)),'lin'),
     Shot(9.5,10,orb(60,8,(25,24,44),(26.5,19,42)),'out'),
     Shot(10,10.5,[L(sweepcam(10,26.4,4.4,24,28),P(12,26.6),85,3.2),L(sweepcam(52,26.4,4.4,20,28),P(54,26.6),85,3.2)],'lin'),
     Shot(10.5,10.75,arc(61,3.6,0,85,3,(3.9,0,70),(3.7,0,72)),'lin'),
     Shot(10.75,11,arc(124,15,0,85,2.6,(4.4,-30,34),(4.3,-26,36)),'lin'),
     Shot(11,14.2,orb(60,8,(17,0,30),(24.5,0,25),(26.5,0,24),t=V(0,0,.5)),'out')]
for i,sh in enumerate(SHOTS):
    c=bpy.data.cameras.new('s%d'%i); o=bpy.data.objects.new('s%d'%i,c); s.collection.objects.link(o); sh.cam=o; c.dof.use_dof=True; c.clip_end=5000; o.rotation_mode='QUATERNION'; prev=None
    fa,fb=int((T0+sh.b0*BAR)*FPS)-2,int((T0+sh.b1*BAR)*FPS)+3
    for fr_ in range(fa,fb):
        b=(fr_/FPS-T0)/BAR; p,t,lens,fs,fo=sh.at(b); q=fr_/FPS*.55+i*7.3; dist=(t-p).length
        j=Vector((noise.noise((q,0,0)),noise.noise((0,q,5)),noise.noise((3,0,q))))*sh.hand*dist
        p=p+j; t=t+Vector((j.z,j.x,j.y))*.5
        stage.aim(o,p,t)
        if sh.keys[0][3]==16 and sh.keys[1][3]==16: # straight from above: up is away from the player
            o.rotation_quaternion=Matrix.Rotation(R['root'].rotation_euler.x,3,'X').to_quaternion()
        elif i==1 and NAME=='studio':
            w=clamp((b-1)/.35); qq=Matrix.Rotation(R['root'].rotation_euler.x,3,'X').to_quaternion(); o.rotation_quaternion=qq.slerp(o.rotation_quaternion,ease(w)) if w<1 else o.rotation_quaternion
        if prev and prev.dot(o.rotation_quaternion)<0: o.rotation_quaternion.negate()
        prev=o.rotation_quaternion.copy()
        c.lens=lens; c.dof.focus_distance=(fo-p).length; c.dof.aperture_fstop=fs*.1
        o.keyframe_insert('location',frame=fr_); o.keyframe_insert('rotation_quaternion',frame=fr_); c.keyframe_insert('lens',frame=fr_); c.dof.keyframe_insert('focus_distance',frame=fr_); c.dof.keyframe_insert('aperture_fstop',frame=fr_)
KN={0:('tune',-50,50),1:('cutoff',),2:('reso',),3:('envelope',),4:('decay',),5:('accent',),6:('soft_attack',),7:('normal_decay',),8:('accent_decay',),9:('tracking',),10:('drive',),11:('slide',),12:('filter_fm',),17:('tempo',40,240),18:('shuffle',0,60),21:('volume',)}
LED={**{'n%d'%k:(20+7*i,20) for i,k in enumerate([0,2,4,5,7,9,11,12])},**{'b%d'%k:(c,17) for k,c in((1,24),(3,31),(6,45),(8,52),(10,59))},'down':(78,19),'up':(83,19),'acc':(89,19),'slide':(94,19)}
lit=lambda f,xy:any(l[0]==xy[0] and l[1]==xy[1] and (l[2]>>16)>200 for l in D['states'][f]['leds'])
def PART(n):
    if n.startswith('knob'): return 6.9
    if n.startswith('key'): return 5.7
    if n.startswith(('leds','grid','glass')): return 5.1
    if n.startswith(('plate','gap','slot')): return 4.5
    if n.startswith(('the tub','lamp','foot','under','pcb','plug')): return None
    return 0
def pop(b,at): # rises with a little overshoot
    t=(b-at)*BAR
    return .015 if t<=0 else max(.015,1-math.exp(-13*t)*math.cos(19*t))
def mix(a,b,w): return tuple(x+(y-x)*w for x,y in zip(a,b))
def light(setA,setB,w,dim=1):
    A,B=stage.SETS[setA],stage.SETS[setB]
    R['floor'].inputs['Base Color'].default_value=(*mix(rig.rgb(A[0]),rig.rgb(B[0]),w),1); R['world'].inputs[0].default_value=(*mix(rig.rgb(A[1]),rig.rgb(B[1]),w),1); R['world'].inputs[1].default_value=(A[2]+(B[2]-A[2])*w)*dim
    for k,x,y in zip(('top','key','front','rim','sun'),A[3:],B[3:]): R['lights'][k].data.energy=(x+(y-x)*w)*dim
def state(fr_):
    b=(fr_/FPS-T0)/BAR; st=D['states'][fr_]['state']; e=env[fr_]
    for cid,(k,*lh) in KN.items(): stage.turn(R,cid,float(st[k]),*(lh or (0,99)))
    for k,xy in LED.items():
        d=0
        for back in range(4):
            if fr_-back>=0 and lit(fr_-back,xy): d=max(d,1-back*.3)
        R['keys'][k].location.z=.006-.075*d
    R['keys']['run'].location.z=.006-.08*(1 if 0<=b*BAR<.14 or 0<=(b-D_END)*BAR<.14 else 0)
    glow,tub,under,rise=.55,.9+.9*e,26+40*e,1
    if NAME=='studio':
        skin='silver'
        if b<1: light('off','off',0); glow=1.0; tub=under=0
        elif b<2.4: w=ease(clamp((b-1)/1.2)); light('off','grey',w); glow=1-.62*w; tub*=clamp((b-1.75)*8); under*=clamp((b-1.75)*8)
        elif 20<=b<22: light('grey','grey',0); glow=.38
        elif b<16 or 19<=b<24: light('grey','grey',0); glow=.38
        elif b<17: light('yellow','yellow',0); skin='yellow'; glow=.10
        elif b<18: light('violet','violet',0); skin='c64'; glow=.10
        elif b<19: light('black','black',0); skin='modded'; glow=.55
        else: w=clamp((b-24)*7); light('grey','off',w); light('grey','dark',w,1-.72*w); glow=.38*(1-w)+.22*w; R['ptr'].default_value=.6-.45*w; tub=.9*(1-w)+.8; under=30
        if 19<=b<19.75: glow=.12
        if b>=20: glow=max(glow,.38)
        if 14<=b<16: under*=.8
        g=lambda i:pop(b,1+.25*i)
        for cid,(o,_) in R['knobs'].items(): o.scale.z=g(0 if cid<11 else 1)
        for k,o in R['keys'].items():
            q=g(2)
            if q<.999 or b<2: o.scale.z=1; o.location.z=.006-.144*(1-q)
        for k in('leds','grid'): R[k].scale.z=g(3)
        stage.skin(R,skin)
        # the plug goes in on the beat
        t=(b-14.75)*BAR; R['plug'].location.y=R['by']+(0 if t>=.1 else 2.6*(1-ease(clamp((t+.55)/.65))**2)); 
        for o in (R['plug'],*R['plug'].children): o.hide_render=not 14<=b<16
        for k,o in R['words'].items(): o.hide_render=not(16<=b<19 and k=={'c64':'c64'}.get(skin,skin))
        fl={'yellow':'#d79c00','c64':'#7468c0','modded':'#303238'}.get(skin,'#888888')
        R['wordmat'].inputs['Base Color'].default_value=(*rig.rgb(fl),1)
        # apart on one, together again on the last beat
        x=0
        if 20<=b<22:
            x=1-math.exp(-7*(b-20)*BAR)*math.cos(6*(b-20)*BAR) if b<21.7 else 1-ease(clamp((b-21.7)/.24))**2
            x+=.03*math.sin((b-20)*4) if b<21.7 else 0
        for o,z in R['parts']:
            n=o.name; f=PART(n); 
            if f is None: continue
            base=o.location.z if n.startswith('key') else z
            o.location.z=base+f*x if n.startswith('key') else z+f*x
        R['pcb'].location.z=-.75+2.6*x
    else:
        stage.skin(R,'modded'); dim=1
        flick=lambda t:0 if t<0 else (1 if t>.35 else (1 if int(t*24)%3 else .15))
        if b<1: dim=.0; on=flick((b+.62)*BAR); tub=on*(.75+.8*e); under=on*(16+30*e); glow=.35*clamp((b+.1)*8)
        elif b<4: dim=.35; glow=.5
        elif b<7: dim=.55; glow=.5
        elif b<8: w=(b-7); dim=.5*(1-clamp(w/.7)); tub=(1.0+.8*e)*(1-clamp((w-.55)/.2)); under=30*(1-clamp((w-.55)/.2)); glow=.5*(1-.75*clamp((w-.5)/.25))
        elif b<12:
            ph=(b*4)%1; hit=math.exp(-4.5*ph*BAR/4*2); tub=1.0+2.0*hit; under=30+110*hit; dim=.75+.5*hit; glow=.62
        else: w=clamp((b-12)*BAR/.5); dim=.75*(1-w); tub=1.4*(1-clamp((b-12.05)*BAR/1.1)); under=60*(1-clamp((b-12.05)*BAR/1.1)); R['ptr'].default_value=.6*(1-clamp((b-12.1)*BAR/.9)); glow=.6*(1-clamp((b-12.1)*BAR/.9))
        light('black','black',0,dim)
    R['tub'].default_value=1.25*tub; R['lamp'].default_value=9*clamp(tub,0,1.6)
    for l in R['under']: l.energy=under
    for (ad,la,bo) in R['glow']: ad.inputs[1].default_value=glow; la.inputs[1].default_value=bo*(1 if NAME=='studio' or b<7 or b>=8 else clamp(glow/.5)) if b<12 or NAME=='studio' else bo*clamp(glow/.6)
if NAME!='studio':
    for o in (R['plug'],*R['plug'].children,*R['pcb'].children): o.hide_render=True
D_END=24 if NAME=='studio' else 12
os.makedirs(OUT,exist_ok=True); s.render.image_settings.file_format='PNG' if PCT==100 else 'JPEG'; ext='png' if PCT==100 else 'jpg'
from bpy_extras.object_utils import world_to_camera_view as wcv
SITES=[(95,14)]+[(x,17) for x in(24,31,45,52,59,76,84,91)]+[(20+7*i,20) for i in range(8)]+[(x,26) for x in(11,17,23,29,36,42,48,54,61,67,73,79,86,92,98,104)]+[(118+i,r) for i in range(0,16,2) for r in range(11,20,2)]
def dead(fn,cam,b):
    # share of the LED domes in view that came out as pure black. None: nothing to judge
    if NAME=='studio' and (b<2.2 or 20<=b<22.2 or b>=24): return None
    if NAME!='studio' and (b<1 or 7.2<b<8 or b>12): return None
    im=bpy.data.images.load(fn); w,h=im.size; px=np.empty(w*h*im.channels,np.float32); im.pixels.foreach_get(px); ch=im.channels; bpy.data.images.remove(im); px=px.reshape(h,w,ch)
    M=R['root'].matrix_world; v=[]
    for c,r in SITES:
        q=wcv(s,cam,M@Vector((rig.X(c+.5),rig.Y(r+.5),.02 if c>=118 else .032)))
        if .02<q.x<.98 and .02<q.y<.98 and q.z>0: v.append(px[int(q.y*h),int(q.x*w),:3].max())
    return None if len(v)<4 else float(np.mean(np.array(v)<1.5/255))
if os.environ.get('CHECK'):
    bad=[]
    for fr_ in frames:
        fn=f'{OUT}/{fr_:04d}.png'
        if not os.path.exists(fn): continue
        b=(fr_/FPS-T0)/BAR; s.frame_set(fr_); cam=next((x.cam for x in SHOTS if x.b0-1e-6<=b<x.b1-1e-6),SHOTS[-1].cam); d=dead(fn,cam,b)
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
    s.render.motion_blur_shutter=.18 if (NAME=='studio' and 10<=b<11) or (NAME!='studio' and (1<=b<2 or 10<=b<10.5)) else .45
    s.cycles.seed=fr_; s.render.filepath=fn; bpy.ops.render.render(write_still=True); k+=1; t2=time.time(); d=dead(fn,s.camera,b) if PCT==100 else None
    if d is not None and d>.4: os.remove(fn); print('DARK LEDS',fr_,round(d,2),flush=True); os._exit(3)
    PCT<100 or k>3 or print('FRAME prep',round(t1-t0,2),'render',round(t2-t1,2))
print('DONE',k,'frames',round((time.time()-t0)/max(1,k),2),'s each')
