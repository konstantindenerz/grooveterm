# Writes grooveterm.blend, grooveterm.glb and grooveterm-drums.glb: blender -b --python export.py
import sys,os,shutil; H=os.path.dirname(os.path.abspath(__file__)); D=os.path.dirname(H); sys.path.insert(0,H)
import rig,stage,bpy
rig.clear(); R=rig.build(); stage.build(R); s=bpy.context.scene; stage.engine(s,64); stage.ui(R,D+'/panel.png'); stage.skin(R,'silver'); stage.place(R,'grey')
for k,v in stage.DEFAULT.items(): stage.turn(R,k,*v)
for l in R['under']: l.energy=30
for o in (R['plug'],*R['plug'].children,*R['pcb'].children): o.hide_render=True
c=stage.camera(s,'camera',(-7,-20,13),(0,-.3,-.8),50); s.camera=c
# saved in a folder without a user name first, because the file remembers where it was saved
R['img'].pack(); R['img'].filepath='//panel.png'; T='/tmp/grooveterm.blend'
bpy.ops.wm.save_as_mainfile(filepath=T,compress=True,relative_remap=False); shutil.move(T,D+'/grooveterm.blend')
# for the web: plain materials that glTF knows, the picture as base colour and as light
for m in bpy.data.materials:
    if m.name in('ui','cap','glass','led'):
        t=m.node_tree; b=next(n for n in t.nodes if n.type=='BSDF_PRINCIPLED'); tex=next(n for n in t.nodes if n.type=='TEX_IMAGE')
        for i in('Base Color','Emission Color','Emission Strength'):
            for l in list(b.inputs[i].links): t.links.remove(l)
        t.links.new(tex.outputs[0],b.inputs['Base Color']); t.links.new(tex.outputs[0],b.inputs['Emission Color']); b.inputs['Emission Strength'].default_value=1
    elif m.node_tree:
        b=next((n for n in m.node_tree.nodes if n.type=='BSDF_PRINCIPLED'),None)
        if b:
            for i in('Normal','Roughness'):
                for l in list(b.inputs[i].links): m.node_tree.links.remove(l)
            for l in list(b.inputs['Emission Strength'].links): m.node_tree.links.remove(l); b.inputs['Emission Strength'].default_value=.6
skip={R['plug'],R['pcb'],*R['plug'].children,*R['pcb'].children}
for k,o in R['keys'].items(): o.name='key_'+k
def sel(o,no):
    if o in skip or o in no or o.type=='LIGHT': return
    o.hide_render=False; o.select_set(True)
    for c in o.children: sel(c,no)
# one file for each machine in front
for deck,other,pic,out in(('b','d','panel','grooveterm'),('d','b','panel-drums','grooveterm-drums')):
    bpy.ops.object.select_all(action='DESELECT'); im=R['img']
    if im.packed_file: im.unpack(method='REMOVE')
    stage.ui(R,f'{D}/{pic}.png'); sel(R['root'],set(R['decks'][other]))
    bpy.ops.export_scene.gltf(filepath=f'{D}/{out}.glb',use_selection=True,export_apply=True,export_yup=True,export_image_format='AUTO')
print('EXPORTED')
