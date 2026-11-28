from pathlib import Path
import json,struct,sys
sys.dont_write_bytecode=True
from exports import export_path
root=export_path(sys.argv[1],fresh=False);here=Path(__file__).resolve().parent
dest=root/'resource-source.bin';assert not dest.exists()and not dest.is_symlink()
files=sorted(root.glob('*/engine-trace-v*-*.json'));assert len(files)==126
data=bytearray(b'WRSC\x01\0\0\0')+struct.pack('<H',len(files));total=0
def number(n):data.extend(struct.pack('<d',n))
def box(b):
    data.append(b is not None)
    if b:
        for k in ['xMin','yMin','zMin','xMax','yMax','zMax']:number(b[k])
for file in files:
    j=json.loads(file.read_text());offset=j['creationFrame']-1;assert offset%len(j['deltas'])==0
    frames=[e for e in j['trace']if e['event']=='frame-end'and e['frame']>offset]
    data.extend(struct.pack('<BBBBH',j['variant'],j['hasMultipliers'],j['environment'],len(j['deltas']),len(frames)))
    for n in [*j['deltas'],*j['model']['p'],*j['model']['s'],*j['model']['bounds']]:number(n)
    for f in frames:
        r=f['resources'];data.extend(bytes([bool(f['removed']),bool(f['amountVisible']),bool((f.get('multiplierPose')or{}).get('visible'))]))
        for n in r['fit']:number(n)
        box(None if f['removed']else r['bounds']);box(r['measured'])
        for k in ['amountGlyph','multiplierGlyph']:
            text=(r[k]or{}).get('text','').encode('ascii');data.append(len(text));data.extend(text)
        for i,k in enumerate(['amountWorld','multiplierWorld']):
            box(None if f['removed']else r[k]);t=r['numberTransforms'][i];data.append(t is not None and not f['removed'])
            if t and not f['removed']:
                for n in [*t['p'],*t['s']]:number(n)
        for n in [f.get('amount')or 0,f.get('multiplier')or 0,f['outerScale'],*f['rgba']]:number(n)
    total+=len(frames)
dest.write_bytes(data)
print('Actual font/hierarchy/fitting source:',len(files),'cases,',total,'frames,',len(data),'bytes')
