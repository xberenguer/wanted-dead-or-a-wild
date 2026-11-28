"""Pack independently executed original glyph states, never Rust output."""
from pathlib import Path
import json,struct,sys
root=Path(sys.argv[1]).resolve()
here=Path(__file__).resolve().parent
for forbidden in [here.parents[1],here.parents[2]/'assets']:
    assert not root.is_relative_to(forbidden.resolve()),'fixture/asset exports forbidden'

dest=root/'number-source.bin'
assert not dest.exists() and not dest.is_symlink()
files=sorted(root.glob('engine-trace-v*-*.json'))
assert len(files)==42
data=bytearray(b'NGLY\x01\0\0\0')+struct.pack('<H',len(files))
total=0
for file in files:
    case=json.loads(file.read_text())
    offset=case['creationFrame']-1
    assert offset%len(case['deltas'])==0
    frames=[e for e in case['trace'] if e['event']=='frame-end' and e['frame']>offset]
    data+=struct.pack('<BBBH',case['variant'],case['hasMultipliers'],len(case['deltas']),len(frames))
    data+=struct.pack('<'+'d'*len(case['deltas']),*case['deltas'])
    for frame in frames:
        for glyph in frame['numberGlyphs']:
            if glyph is None: data+=b'\0';continue
            text=glyph['text'].encode('ascii');assert 0<len(text)<=64
            data+=bytes([len(text)])+text
            data+=struct.pack('<5d',*(glyph[k]for k in ['lastWidth','left','right','height','width']))
    total+=len(frames)
dest.write_bytes(data)
print('Original NumberElement/TileCharacters:',len(files),'cases,',total,'frames,',len(data),'bytes')
dest=root/'number-order-source.bin'
assert not dest.exists() and not dest.is_symlink()
data=bytearray(b'WNO1')+struct.pack('<H',len(files))
count=0
for file in files:
    case=json.loads(file.read_text());offset=case['creationFrame']-1
    events=[]
    for e in case['trace']:
        if e['event']=='number.set_value' and e['name']in ['amount','multiplier']:
            events.append((e['frame']-offset,0 if e['name']=='amount'else 1,e['value']))
        elif e['event']in ['show','mult-start','mult-apply','mult-remove','mult-result']:
            events.append((e['frame']-offset,2+['show','mult-start','mult-apply','mult-remove','mult-result'].index(e['event']),e['value']['value']))
    data+=struct.pack('<BBBH',case['variant'],case['hasMultipliers'],len(case['deltas']),len(events))
    data+=struct.pack('<'+'d'*len(case['deltas']),*case['deltas'])
    for e in events:data+=struct.pack('<HBd',*e)
    count+=len(events)
dest.write_bytes(data)
print('Original number/publication order:',count,'callbacks,',len(data),'bytes')
