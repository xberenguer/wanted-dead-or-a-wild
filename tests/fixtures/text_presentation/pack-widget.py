from pathlib import Path
import json, struct, sys
root = Path(sys.argv[1]).resolve(); assert not (root / 'widget-source-traces.bin').exists()
files = sorted(root.glob('engine-trace-v*-*.json'))
data = bytearray(b'WWID\x01\0\0\0') + struct.pack('<H', len(files))
total = 0
for file in files:
    case = json.loads(file.read_text())
    offset=next(e['frame'] for e in case['trace'] if e['event']=='show')-1
    assert offset % len(case['deltas']) == 0, 'cadence offset requires an explicit source fixture format change'
    frames = [event for event in case['trace'] if event['event'] == 'frame-end' and event['frame']>offset]
    events = [event for event in case['trace'] if event['event'] in ['show', 'mult-start', 'mult-apply', 'mult-remove', 'mult-result']]
    data += struct.pack('<BBBBH', case['variant'], case['hasMultipliers'], len(case['deltas']), 0, len(frames))
    data += struct.pack('<' + 'd' * len(case['deltas']), *case['deltas'])
    data += struct.pack('<H', len(events))
    for event in events:
        kinds = {'show': 0, 'mult-start': 1, 'mult-apply': 2, 'mult-remove': 3, 'mult-result': 4}
        value = event['value']
        data += struct.pack('<HBbddd', event['frame']-offset, kinds[event['event']], value.get('index', -1), value.get('duration', 0), value.get('value', 0), float(value.get('multiplier', value.get('multiplied', False))))
    for event in frames:
        amount = event.get('amountPose') or {}
        multiplier = event.get('multiplierPose') or {}
        data += bytes([bool(event['amountDrawn']), bool(event['amountVisible']), bool(multiplier.get('visible', False)), bool(event['removed'])])
        values = [event.get('amount') or 0, event.get('multiplier') or 0, amount.get('x', 0), multiplier.get('x', 0), amount.get('scale', 1), multiplier.get('scale', 1), event['container'], event['outerScale'], *event['rgba']]
        data += struct.pack('<12d', *values)
    total += len(frames)
(root / 'widget-source-traces.bin').write_bytes(data)
print('Widget goldens:', len(files), 'cases,', total, 'frames,', len(data), 'bytes')
