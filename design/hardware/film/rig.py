# Hardware model of the panel. 1 unit = 10 columns. Panel plane is z=0, x right, y away from the player.
import bpy, bmesh, math, json, os
from mathutils import Vector, Matrix
HERE=os.path.dirname(os.path.abspath(__file__))
REPO=os.path.abspath(HERE+'/../../..'); WEB=REPO+'/crates/web/page'
WORK=os.environ.get('WORK') or REPO+'/target/film'
COLS,ROWS=136,34
RH=.62/3.0  # height of a row
X=lambda c:(c-COLS/2)*.1
Y=lambda r:(ROWS/2-r)*RH
W,H=COLS*.1,ROWS*RH
S=bpy.context.scene

def clear():
    bpy.ops.wm.read_factory_settings(use_empty=True)

def mat(name):
    m=bpy.data.materials.new(name); m.use_nodes=True
    return m,m.node_tree,m.node_tree.nodes['Principled BSDF']

def obj(name,bm,mats,parent,smooth=True):
    me=bpy.data.meshes.new(name); bm.to_mesh(me); bm.free()
    for m in mats: me.materials.append(m)
    o=bpy.data.objects.new(name,me); bpy.context.scene.collection.objects.link(o); o.parent=parent
    if smooth:
        for p in me.polygons: p.use_smooth=True
    return o

def planar_uv(o,off=(0,0)):
    me=o.data; uv=me.uv_layers.new(name='ui')
    for l in me.loops:
        v=me.vertices[l.vertex_index].co
        uv.data[l.index].uv=((v.x+off[0]+W/2)/W,(v.y+off[1]+H/2)/H)

def build(font_dir=WEB+'/fonts'):
    s=bpy.context.scene; R={}
    root=bpy.data.objects.new('root',None); s.collection.objects.link(root); R['root']=root
    # ---- materials
    img=bpy.data.images.new('ui',4080,2108); R['img']=img
    def ui_mat(name,rough,coat,boost):
        m,t,b=mat(name); n,l=t.nodes,t.links
        tex=n.new('ShaderNodeTexImage'); tex.image=img; tex.interpolation='Cubic'; tex.extension='EXTEND'
        uv=n.new('ShaderNodeUVMap'); uv.uv_map='ui'; l.new(uv.outputs[0],tex.inputs[0])
        dk=n.new('ShaderNodeMix'); dk.data_type='RGBA'; dk.inputs['B'].default_value=(.35,.004,.006,1); l.new(tex.outputs[0],dk.inputs['A']); l.new(dk.outputs['Result'],b.inputs['Base Color'])
        sep=n.new('ShaderNodeSeparateColor'); l.new(tex.outputs[0],sep.inputs[0])
        # how much a pixel is a lamp: red minus green, only for bright ones
        sub=n.new('ShaderNodeMath'); sub.operation='SUBTRACT'; l.new(sep.outputs[0],sub.inputs[0]); l.new(sep.outputs[1],sub.inputs[1])
        rng=n.new('ShaderNodeMapRange'); rng.inputs[1].default_value=.45; rng.inputs[2].default_value=.85; l.new(sub.outputs[0],rng.inputs[0])
        l.new(rng.outputs[0],dk.inputs['Factor']); lamp=n.new('ShaderNodeMath'); lamp.operation='MULTIPLY'; lamp.inputs[1].default_value=boost; l.new(rng.outputs[0],lamp.inputs[0])
        add=n.new('ShaderNodeMath'); add.operation='ADD'; add.inputs[1].default_value=.5; add.name='glow'; l.new(lamp.outputs[0],add.inputs[0])
        deep=n.new('ShaderNodeMix'); deep.data_type='RGBA'; deep.inputs['B'].default_value=(1,.014,.02,1); l.new(rng.outputs[0],deep.inputs['Factor']); l.new(tex.outputs[0],deep.inputs['A']); R.setdefault('deep',[]).append(deep)
        l.new(deep.outputs['Result'],b.inputs['Emission Color']); l.new(add.outputs[0],b.inputs['Emission Strength'])
        b.inputs['Roughness'].default_value=rough; b.inputs['Coat Weight'].default_value=coat; b.inputs['Coat Roughness'].default_value=.12
        b.inputs['Specular IOR Level'].default_value=.22
        R.setdefault('glow',[]).append((add,lamp,boost))
        return m
    M_ui=ui_mat('ui',.42,0,.75); M_cap=ui_mat('cap',.55,0,.75); M_glass=ui_mat('glass',.3,.3,.75); M_led=ui_mat('led',.12,.8,5)
    def plastic(name,color,rough,grain=.06,scale=260):
        m,t,b=mat(name); n,l=t.nodes,t.links
        b.inputs['Base Color'].default_value=(*color,1); b.inputs['Roughness'].default_value=rough
        co=n.new('ShaderNodeTexCoord'); no=n.new('ShaderNodeTexNoise'); no.inputs['Scale'].default_value=scale; no.inputs['Detail'].default_value=3
        bu=n.new('ShaderNodeBump'); bu.inputs['Strength'].default_value=grain; bu.inputs['Distance'].default_value=.01
        l.new(co.outputs['Object'],no.inputs['Vector']); l.new(no.outputs[0],bu.inputs['Height']); l.new(bu.outputs[0],b.inputs['Normal'])
        # wear: roughness changes over large patches
        n2=n.new('ShaderNodeTexNoise'); n2.inputs['Scale'].default_value=1.3; n2.inputs['Detail'].default_value=6
        mr=n.new('ShaderNodeMapRange'); mr.inputs[3].default_value=rough-.07; mr.inputs[4].default_value=rough+.09
        l.new(co.outputs['Object'],n2.inputs['Vector']); l.new(n2.outputs[0],mr.inputs[0]); l.new(mr.outputs[0],b.inputs['Roughness'])
        return m,b
    M_shell,R['shell']=plastic('shell',(.55,.55,.53),.38,.10)
    R['shell'].inputs['Metallic'].default_value=.55
    M_knob,R['knob']=plastic('knob',(.018,.018,.02),.42,.05,120)
    M_rub,_=plastic('rubber',(.012,.012,.012),.75)
    M_ptr,t,b=mat('pointer'); b.inputs['Base Color'].default_value=(.7,.01,.02,1); b.inputs['Emission Color'].default_value=(1,.02,.03,1); b.inputs['Emission Strength'].default_value=.6; R['ptr']=b.inputs['Emission Strength']
    M_steel,t,b=mat('steel'); b.inputs['Base Color'].default_value=(.6,.6,.62,1); b.inputs['Metallic'].default_value=1; b.inputs['Roughness'].default_value=.22
    M_hole,t,b=mat('hole'); b.inputs['Base Color'].default_value=(.003,.003,.003,1); b.inputs['Roughness'].default_value=.6
    M_print,t,b=mat('print'); b.inputs['Base Color'].default_value=(.02,.02,.022,1); b.inputs['Roughness'].default_value=.6; R['print']=b
    M_emb,R['emboss']=plastic('emboss',(.5,.5,.48),.3); R['emboss'].inputs['Metallic'].default_value=.55

    # ---- shell: a profile pulled along x
    mx=W/2+.34; yb=H/2+.36; yf=-H/2-.2; lipy=yf-.62
    def body(name,prof,mx,m,corner,edge):
        bm=bmesh.new()
        a=[bm.verts.new((-mx,y,z)) for y,z in prof]; c=[bm.verts.new((mx,y,z)) for y,z in prof]; n=len(prof)
        bm.faces.new(a); bm.faces.new(c[::-1])
        for i in range(n): bm.faces.new((a[i],c[i],c[(i+1)%n],a[(i+1)%n])[::-1])
        bmesh.ops.recalc_face_normals(bm,faces=bm.faces)
        ys=[p[0] for p in prof]
        up=[e for e in bm.edges if abs(e.verts[0].co.x-e.verts[1].co.x)<1e-6 and abs(e.verts[0].co.z-e.verts[1].co.z)>.2
            and (min(v.co.y for v in e.verts)>max(ys)-.12 or max(v.co.y for v in e.verts)<min(ys)+.12)]
        bmesh.ops.bevel(bm,geom=up,offset=corner,segments=8,profile=.5,affect='EDGES')
        o=obj(name,bm,[m],root)
        be=o.modifiers.new('b','BEVEL'); be.width=edge; be.segments=5; be.limit_method='ANGLE'; be.angle_limit=math.radians(24); be.harden_normals=False
        o.modifiers.new('w','WEIGHTED_NORMAL').keep_sharp=True
        return o
    # The machine leans: thin in front, thick at the back
    zf,zb=-.98,-1.55
    body('shell',[(yb,0),(yf,0),(lipy,-.34),(lipy-.03,zf),(yb+.03,zb)],mx,M_shell,.3,.075).name='the shell'
    # ---- tub: clear red plastic, lit by pairs of LEDs in the corners
    m,t,b=mat('tub'); n,l=t.nodes,t.links
    b.inputs['Base Color'].default_value=(.32,.004,.008,1); b.inputs['Roughness'].default_value=.22; b.inputs['Transmission Weight'].default_value=.35; b.inputs['Coat Weight'].default_value=.6
    b.inputs['Coat Roughness'].default_value=.08
    geo=n.new('ShaderNodeTexCoord'); prev=None
    tx,tf,tk=mx-.05,lipy+.04,yb-.03
    lamps=[(sx*(tx-.75),tf,-1) for sx in(-1,1)]+[(sx*tx,tf+.75,-1) for sx in(-1,1)]+[(sx*tx,tk-.8,-1.6) for sx in(-1,1)]+[(sx*(tx-.8),tk,-1.6) for sx in(-1,1)]
    for (x,y,z) in lamps:
        zz=-1.22 if y<0 else -1.8
        d=n.new('ShaderNodeVectorMath'); d.operation='DISTANCE'; d.inputs[1].default_value=(x,y,zz); l.new(geo.outputs['Object'],d.inputs[0])
        e=n.new('ShaderNodeMath'); e.operation='POWER'; e.inputs[0].default_value=.30; l.new(d.outputs['Value'],e.inputs[1])
        if prev:
            a=n.new('ShaderNodeMath'); a.operation='ADD'; l.new(prev,a.inputs[0]); l.new(e.outputs[0],a.inputs[1]); prev=a.outputs[0]
        else: prev=e.outputs[0]
    wv=n.new('ShaderNodeTexWave'); wv.inputs['Scale'].default_value=2.2; wv.bands_direction='X'; l.new(geo.outputs['Object'],wv.inputs[0])
    bu=n.new('ShaderNodeBump'); bu.inputs['Strength'].default_value=.12; l.new(wv.outputs[0],bu.inputs['Height']); l.new(bu.outputs[0],b.inputs['Normal'])
    mr=n.new('ShaderNodeMapRange'); mr.inputs[3].default_value=.7; mr.inputs[4].default_value=1.1; l.new(wv.outputs[0],mr.inputs[0])
    m1=n.new('ShaderNodeMath'); m1.operation='MULTIPLY'; l.new(prev,m1.inputs[0]); l.new(mr.outputs[0],m1.inputs[1])
    m2=n.new('ShaderNodeMath'); m2.operation='MULTIPLY'; m2.inputs[1].default_value=1.5; l.new(m1.outputs[0],m2.inputs[0]); R['tub']=m2.inputs[1]
    b.inputs['Emission Color'].default_value=(1,.012,.02,1); l.new(m2.outputs[0],b.inputs['Emission Strength'])
    R['tubmat']=b
    body('tub',[(tk,zb+.1),(tf,zf+.1),(tf+.03,zf-.46),(tk-.03,zb-.52)],tx,m,.28,.06).name='the tub'
    # LED pairs
    m,t,b=mat('lamp'); b.inputs['Base Color'].default_value=(1,.05,.05,1); b.inputs['Emission Color'].default_value=(1,.06,.05,1); b.inputs['Emission Strength'].default_value=12; R['lamp']=b.inputs['Emission Strength']; R['lampcol']=b
    for (x,y,z) in lamps:
        zz=-1.2 if y<0 else -1.8
        side=abs(abs(x)-tx)<1e-6
        for k in(-1,1):
            bm=bmesh.new(); bmesh.ops.create_cube(bm,size=1)
            sc=(.012,.10,.075) if side else (.10,.012,.075)
            bmesh.ops.scale(bm,vec=sc,verts=bm.verts)
            o=obj('lamp',bm,[m],root,False); o.location=(x,y+k*.085,zz) if side else (x+k*.085,y,zz)
            be=o.modifiers.new('b','BEVEL'); be.width=.005; be.segments=2
    # light below the tub, for the table
    for i,(x,y) in enumerate([(-tx*.86,tf-.05),(tx*.86,tf-.05),(-tx*.86,tk),(tx*.86,tk)]):
        li=bpy.data.lights.new('under','POINT'); li.color=(1,.02,.03); li.shadow_soft_size=.25; li.energy=30
        o=bpy.data.objects.new('under',li); s.collection.objects.link(o); o.parent=root; o.location=(x*1.04,y+(-.35 if y<0 else .35),-1.35 if y<0 else -1.95); R.setdefault('under',[]).append(li)
    # feet
    for x in(-5.8,5.8):
        for y,z in((-3.4,zf-.5),(3.2,zb-.5)):
            bm=bmesh.new(); bmesh.ops.create_cone(bm,cap_ends=True,segments=32,radius1=.3,radius2=.33,depth=.16); o=obj('foot',bm,[M_rub],root); o.location=(x,y,z-.06)

    # ---- the plate with the picture
    bm=bmesh.new(); bmesh.ops.create_grid(bm,x_segments=1,y_segments=1,size=.5); bmesh.ops.scale(bm,vec=(W,H,1),verts=bm.verts)
    o=obj('plate',bm,[M_ui],root,False); planar_uv(o); o.location.z=.006
    # frame around it
    bm=bmesh.new(); bmesh.ops.create_grid(bm,x_segments=1,y_segments=1,size=.5); bmesh.ops.scale(bm,vec=(W+.1,H+.1,1),verts=bm.verts)
    o=obj('gap',bm,[M_hole],root,False); o.location.z=.003
    def glass(c0,r0,c1,r1,z=.022,m=M_glass):
        bm=bmesh.new(); vs=[bm.verts.new((X(c),Y(r),0)) for c,r in((c0,r1),(c1,r1),(c1,r0),(c0,r0))]; f=bm.faces.new(vs)
        r=bmesh.ops.extrude_face_region(bm,geom=[f]); bmesh.ops.translate(bm,vec=(0,0,z),verts=[v for v in r['geom'] if isinstance(v,bmesh.types.BMVert)])
        bmesh.ops.recalc_face_normals(bm,faces=bm.faces)
        o=obj('glass',bm,[m],root,False); planar_uv(o); o.location.z=.004
        be=o.modifiers.new('b','BEVEL'); be.width=.012; be.segments=3; return o
    glass(0,32,136,34)
    # Two sets of knobs, keys and lamps: b with Bass 3 in front, d with Drum 6. Only one is out at a time
    R['decks']={'b':[],'d':[]}; R['deck']='b'
    R['decks']['b'].append(glass(37,9,53,13)); R['decks']['d'].append(glass(61,9,80,13))

    # ---- knobs
    knobs=[('b',i,c,4.45,.262) for i,c in((0,5),(1,14),(2,23),(3,32),(4,41),(5,50),(6,71),(7,80),(8,89),(9,98),(10,107))]
    knobs+=[('b',17,19.5,11.45,.335),('b',18,31,11.45,.335),('b',11,59,11.45,.335),('b',12,83,11.45,.27),('b',21,93,11.45,.345)]
    knobs+=[('d',i,c,4.45,.262) for i,c in((30,29),(31,38),(32,47),(33,56),(34,65),(35,74),(36,95),(37,104),(38,113),(39,122),(40,131))]
    knobs+=[('d',41,43.5,11.45,.335),('d',42,55,11.45,.335),('d',43,98,11.45,.27),('d',44,107,11.45,.27),('d',45,116,11.45,.27),('d',46,128,11.45,.345)]
    R['knobs']={}
    for (deck,cid,c,r,rad) in knobs:
        h=.36 if rad<.3 else .42
        e=bpy.data.objects.new('knob%d'%cid,None); s.collection.objects.link(e); e.parent=root; e.location=(X(c),Y(r),.006)
        prof=[(rad*1.13,0),(rad*1.13,.05),(rad*1.09,.075),(rad*1.0,.085),(rad*.965,h-.035),(rad*.95,h-.014),(rad*.925,h-.003),(rad*.9,h)]
        bm=bmesh.new(); N=168; rings=[]
        for j,(rr,z) in enumerate(prof):
            ring=[]
            for i in range(N):
                a=2*math.pi*i/N; q=rr
                if 3<=j<=5: q=rr*(1-.045*max(0,math.cos(a*28))**.6 if math.cos(a*28)>0 else 1)
                ring.append(bm.verts.new((q*math.cos(a),q*math.sin(a),z)))
            rings.append(ring)
        for j in range(len(rings)-1):
            for i in range(N): bm.faces.new((rings[j][i],rings[j][(i+1)%N],rings[j+1][(i+1)%N],rings[j+1][i]))
        o=obj('body',bm,[M_knob],e)
        bm=bmesh.new(); cv=[bm.verts.new((rad*.9*math.cos(2*math.pi*i/96),rad*.9*math.sin(2*math.pi*i/96),h)) for i in range(96)]; bm.faces.new(cv)
        d=obj('top',bm,[M_cap],e,False); planar_uv(d,(X(c),Y(r)))
        bm=bmesh.new(); bmesh.ops.create_cube(bm,size=1); bmesh.ops.scale(bm,vec=(.034,.03,h-.09),verts=bm.verts); bmesh.ops.translate(bm,vec=(0,rad*.985,h/2+.036),verts=bm.verts)
        p=obj('ptr',bm,[M_ptr],o,False)
        R['knobs'][cid]=(e,o); R['decks'][deck].append(e)

    # ---- keys: name, columns and rows
    keys=[('b','run',3,18,14,22.05)]
    keys+=[('b','n%d'%n,19.0+7*i,21,22.05+7*i,23.02) for i,n in enumerate([0,2,4,5,7,9,11,12])]
    keys+=[('b','b%d'%n,c,18,c+3.05,20.02) for n,c in((1,23),(3,30),(6,44),(8,51),(10,58))]
    keys+=[('b','down',77,20,80.05,22.02),('b','up',82,20,85.05,22.02),('b','acc',88,20,91.05,22.02),('b','slide',93,20,96.05,22.02),('b','back',101,17,108.05,19),('b','next',101,20,108.05,25)]
    keys+=[('d','drun',26,18,37,21.02)]+[('d','p%d'%i,40+6*i,17,44.05+6*i+(i==15),20.0) for i in range(16)]
    R['keys']={}
    for (deck,name,c0,r0,c1,r1) in keys:
        g=.02; w,hh=(c1-c0)*.1+g*2,(r1-r0)*RH+g*2; cx,cy=(X(c0)+X(c1))/2,(Y(r0)+Y(r1))/2
        bm=bmesh.new(); bmesh.ops.create_cube(bm,size=1); bmesh.ops.scale(bm,vec=(w,hh,.2),verts=bm.verts); bmesh.ops.translate(bm,vec=(0,0,.05),verts=bm.verts)
        up=[e for e in bm.edges if abs(e.verts[0].co.z-e.verts[1].co.z)>.1]; bmesh.ops.bevel(bm,geom=up,offset=.045,segments=4,profile=.5,affect='EDGES')
        top=[e for e in bm.edges if all(v.co.z>.14 for v in e.verts) and len([f for f in e.link_faces if f.normal.z>.9])==1]
        bmesh.ops.bevel(bm,geom=top,offset=.022,segments=4,profile=.5,affect='EDGES')
        bm.normal_update()
        for f in bm.faces: f.material_index=0 if f.normal.z>.55 else 1
        o=obj('key_'+name,bm,[M_cap,M_knob],root); planar_uv(o,(cx,cy)); o.location=(cx,cy,.006)
        for p in o.data.polygons: p.use_smooth=len(p.vertices)<=4 and p.area<.02
        R['keys'][name]=o
        # the slot the key sits in
        bm=bmesh.new(); bmesh.ops.create_grid(bm,x_segments=1,y_segments=1,size=.5); bmesh.ops.scale(bm,vec=(w+.035,hh+.035,1),verts=bm.verts)
        q=obj('slot',bm,[M_hole],root,False); q.location=(cx,cy,.0085); R['decks'][deck]+=[o,q]

    # ---- LED domes, all of them look at the picture below
    sites=[(107,11),(12,17)]+[(x,17) for x in(24,31,45,52,59,76,84,91)]+[(x,19) for x in(78,83,89,94)]+[(20+7*i,20) for i in range(8)]+[(x,26) for x in(12,17,23,29,36,42,48,54,61,67,73,79,86,92,98,104)]
    grid=[(118+i,r) for i in range(16) for r in range(11,20)]
    dsites=[(35,17)]+[(40+6*i,16) for i in range(16)]+[(37,r) for r in range(22,31)]
    R['sites']={'b':sites,'d':dsites}
    def domes(name,sites,rad,h,off=.028):
        bm=bmesh.new(); uvs=[]
        for (c,r) in sites:
            x,y=X(c+.5),Y(r+.5); prev=None; Ns=20
            u=((x+off+W/2)/W,(y+H/2)/H)
            for j in range(6):
                a=j/5*math.pi/2; rr=rad*math.cos(a); z=h*math.sin(a)
                ring=[bm.verts.new((x+rr*math.cos(2*math.pi*i/Ns),y+rr*math.sin(2*math.pi*i/Ns),z)) for i in range(Ns)] if j<5 else [bm.verts.new((x,y,h))]
                if prev:
                    for i in range(Ns):
                        q=(prev[i],prev[(i+1)%Ns])+((ring[(i+1)%Ns],ring[i]) if len(ring)>1 else (ring[0],))
                        bm.faces.new(q)
                prev=ring
            uvs+=[u]*(Ns*5)
        o=obj(name,bm,[M_led],root); uv=o.data.uv_layers.new(name='ui')
        for p in o.data.polygons:
            for li in p.loop_indices: uv.data[li].uv=uvs[p.index]
        o.location.z=.006; return o
    R['leds']=domes('leds',sites,.056,.05); R['grid']=domes('grid',grid,.05,.032,.031); R['dleds']=domes('leds',dsites,.056,.05)
    # the beat: a bar of light for every step of every voice
    bm=bmesh.new(); uvs=[]
    for i in range(16):
        for r in range(22,31):
            x,y=X(41.55+6*i+(.5 if i==15 else 0)),Y(r+.5); u=((X(41.25+6*i)+W/2)/W,(Y(r+.375)+H/2)/H); prev=None; Ns=28; hw,rr0=.15,.052
            for j in range(6):
                t=j/5*math.pi/2; rr=rr0*math.cos(t); z=.045*math.sin(t); ring=[]
                for k in range(Ns):
                    q=2*math.pi*k/Ns; ring.append(bm.verts.new((x+(hw if math.cos(q)>0 else -hw)+max(rr,.0008)*math.cos(q),y+max(rr,.0008)*math.sin(q),z)))
                if prev:
                    for k in range(Ns): bm.faces.new((prev[k],prev[(k+1)%Ns],ring[(k+1)%Ns],ring[k])); uvs.append(u)
                prev=ring
            bm.faces.new(prev); uvs.append(u)
    o=obj('grid',bm,[M_led],root); uv=o.data.uv_layers.new(name='ui'); o.location.z=.006
    for p in o.data.polygons:
        for li in p.loop_indices: uv.data[li].uv=uvs[p.index]
    R['dgrid']=o; R['decks']['b']+=[R['leds'],R['grid']]; R['decks']['d']+=[R['dleds'],o]

    # ---- screws in the corners of the shell would crowd the panel: two on each side cheek instead
    font=bpy.data.fonts.load(font_dir+'/JetBrainsMono-Bold.woff')
    def text(body,size,loc,rot,m,depth=.004,align='CENTER',spacing=1):
        cu=bpy.data.curves.new('t','FONT'); cu.body=body; cu.font=font; cu.size=size; cu.extrude=depth; cu.align_x=align; cu.align_y='CENTER'; cu.space_character=spacing
        if depth>.01: cu.bevel_depth=.004; cu.bevel_resolution=2
        cu.materials.append(m); o=bpy.data.objects.new('t',cu); s.collection.objects.link(o); o.parent=root; o.location=loc; o.rotation_euler=rot; return o
    la=math.atan2(.34,yf-lipy)  # slope of the lip
    text('grooveterm',.40,(0,(yf+lipy)/2+.015,-.175),(la,0,0),M_print,.022,spacing=1.35)
    # ---- back: sockets
    R['back']=[]
    by=yb+.022
    rb=(math.pi/2,0,math.pi)
    def cyl(r,d,loc,m,seg=48,r2=None):
        bm=bmesh.new(); bmesh.ops.create_cone(bm,cap_ends=True,segments=seg,radius1=r,radius2=r2 or r,depth=d); o=obj('c',bm,[m],root); o.location=loc; o.rotation_euler=(math.pi/2,0,0)
        be=o.modifiers.new('b','BEVEL'); be.width=.012; be.segments=3; be.limit_method='ANGLE'
        for p in o.data.polygons: p.use_smooth=len(p.vertices)<=4
        o.modifiers.new('w','WEIGHTED_NORMAL'); return o
    for i,(x,lab) in enumerate([(-2.6,'MIDI OUT'),(-3.8,'MIDI IN')]):
        cyl(.40,.06,(x,by+.015,-.86),M_steel); cyl(.345,.075,(x,by+.015,-.86),M_hole)
        for k in range(5):
            a=math.radians(180+45*k); cyl(.032,.05,(x+.2*math.cos(a),by+.045,-.86+.2*math.sin(a)),M_steel,16)
        text(lab,.15,(x,by+.012,-.33),rb,M_print)
    cyl(.24,.1,(-5.0,by+.03,-.86),M_steel,6); cyl(.17,.14,(-5.0,by+.03,-.86),M_steel); cyl(.12,.15,(-5.0,by+.03,-.86),M_hole); text('OUTPUT',.15,(-5.0,by+.012,-.33),rb,M_print)
    text('grooveterm',.62,(2.9,by+.012,-.72),rb,M_print,spacing=1.02)
    R['by']=by
    # ---- a MIDI plug with its cable, seen when it goes in
    plug=bpy.data.objects.new('plug',None); s.collection.objects.link(plug); plug.parent=root; plug.location=(-2.6,by,-.86); R['plug']=plug
    def part(r,d,y,m,seg=48,r2=None):
        o=cyl(r,d,(0,y,0),m,seg,r2); o.parent=plug; return o
    part(.33,.34,.19,M_steel); part(.385,.75,.70,M_knob); part(.39,.05,.42,M_rub); part(.30,.4,1.22,M_rub,48,.17)
    for k in range(6): part(.392,.03,.62+.075*k,M_rub)
    cu=bpy.data.curves.new('cable','CURVE'); cu.dimensions='3D'; cu.bevel_depth=.10; cu.bevel_resolution=6; sp=cu.splines.new('BEZIER'); pts=[(0,1.2,0),(.5,3.4,-.72),(4.5,5.6,-.95),(11,5.0,-1.0),(26,9,-1.2)]
    sp.bezier_points.add(len(pts)-1)
    for bp,pt in zip(sp.bezier_points,pts): bp.co=pt; bp.handle_left_type=bp.handle_right_type='AUTO'
    sp.bezier_points[0].handle_right_type='FREE'; sp.bezier_points[0].handle_right=(0,2.3,0)
    cu.materials.append(M_rub); o=bpy.data.objects.new('cable',cu); s.collection.objects.link(o); o.parent=plug
    # ---- the board inside, seen when the machine comes apart
    pcb=bpy.data.objects.new('pcb',None); s.collection.objects.link(pcb); pcb.parent=root; R['pcb']=pcb; pcb.location=(0,0,-.75)
    M_pcb,_=plastic('pcb',(.006,.035,.028),.3,.02); M_gold,t,b=mat('gold'); b.inputs['Base Color'].default_value=(.8,.5,.16,1); b.inputs['Metallic'].default_value=1; b.inputs['Roughness'].default_value=.25
    M_chip,_=plastic('chip',(.012,.012,.013),.5,.05); M_sil,t,b=mat('silk'); b.inputs['Base Color'].default_value=(.75,.75,.72,1)
    def slab(w,d,h,x,y,z,m,bev=.02):
        bm=bmesh.new(); bmesh.ops.create_cube(bm,size=1); bmesh.ops.scale(bm,vec=(w,d,h),verts=bm.verts); o=obj('slab',bm,[m],pcb,False); o.location=(x,y,z)
        if bev: be=o.modifiers.new('b','BEVEL'); be.width=bev; be.segments=2
        return o
    slab(W-.3,H-.3,.07,0,0,0,M_pcb,.015)
    import random; rnd=random.Random(3)
    def chip(w,d,x,y,label,pins):
        slab(w,d,.16,x,y,.14,M_chip)
        for i in range(pins):
            px=x-w/2+w*(i+.5)/pins
            for sy in(-1,1): slab(w/pins*.45,.16,.03,px,y+sy*(d/2+.05),.07,M_steel,0)
        o=text(label,min(.42,w/len(label)*1.35),(x,y,.223),(0,0,0),M_sil,.001); o.parent=pcb
    chip(3.2,1.5,-3.3,.9,'BASS 3',18); chip(3.2,1.5,3.2,.9,'DRUM 6',18); chip(1.7,.9,0,-1.6,'WASM',9); chip(1.4,.8,-4.9,-1.7,'WAV',8); chip(2.0,.9,4.0,-1.7,'RUST',10)
    trace=bmesh.new()
    def tr(x0,y0,x1,y1,w=.022):
        d=Vector((x1-x0,y1-y0,0)); nn=Vector((-d.y,d.x,0)).normalized()*w/2
        trace.faces.new([trace.verts.new(v) for v in(Vector((x0,y0,.037))-nn,Vector((x1,y1,.037))-nn,Vector((x1,y1,.037))+nn,Vector((x0,y0,.037))+nn)])
    for i in range(14):
        o_=i*.075; tr(-1.6,.45+o_,-.55+o_*.0,.45+o_); tr(-.55,.45+o_,.35,.45+o_); tr(.35,.45+o_,1.5,.45+o_)
        tr(-.5+o_,-1.05,-.5+o_,.2-o_*.3); tr(-3.9+o_*1.2,.05,-3.9+o_*1.2,-1.2+o_*.4); tr(-3.9+o_*1.2,-1.2+o_*.4,-4.3+o_*.3,-1.25+o_*.2); tr(3+o_*1.3,.05,3+o_*1.3,-1.18)
    obj('trace',trace,[M_gold],pcb,False)
    for i in range(70):
        x,y=rnd.uniform(-6.3,6.3),rnd.choice([rnd.uniform(-3.1,-2.4),rnd.uniform(1.95,3.1),rnd.uniform(-.75,-.35)])
        slab(.16,.085,.06,x,y,.06,rnd.choice([M_chip,M_steel,M_gold]),0)
    for i in range(7):
        x=-5.6+i*1.87; bm=bmesh.new(); bmesh.ops.create_cone(bm,cap_ends=True,segments=40,radius1=.16,radius2=.16,depth=.36); o=obj('cap',bm,[M_steel],pcb,False); o.location=(x,2.55,.2); be=o.modifiers.new('b','BEVEL'); be.width=.03; be.segments=3; be.limit_method='ANGLE'
    # words on the floor behind the machine
    R['words']={}
    mw,t,b=mat('word'); b.inputs['Roughness'].default_value=.6; R['wordmat']=b
    for w_ in('yellow','c64','modded','silver'):
        o=text(w_,8.6 if len(w_)<4 else 6.4,(0,0,0),(0,0,0),mw,.002,spacing=.92); o.parent=None; o.location=(0,9.2,-1.995); o.hide_render=True; R['words'][w_]=o
    R['parts']=[(o,o.location.z) for o in root.children]
    root.rotation_euler=(math.radians(4.0),0,0)
    front(R,'b'); return R

def front(R,deck):
    # which machine is out
    R['deck']=deck
    for k,l in R['decks'].items():
        for o in l:
            for q in(o,*o.children_recursive): q.hide_render=k!=deck

def rgb(h):
    h=h.lstrip('#'); f=lambda v:(v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4)
    return tuple(f(int(h[i:i+2],16)/255) for i in(0,2,4))
