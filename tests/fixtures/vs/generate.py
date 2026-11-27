"""Capture compact independent source oracles; CI only consumes generated files.

Pass canonical frames-rle.json/bin, glyphs-rgb565a8-lz4.json/.expected,
and the independent native-Canvas numeric-goldens directory via CLI arguments.
This does not decode/call the production Rust players or read packed assets.
"""
from pathlib import Path
import argparse
import hashlib
import json
import struct
import subprocess
import zlib

parser = argparse.ArgumentParser()
parser.add_argument('--body', type=Path, required=True)
parser.add_argument('--glyphs', type=Path, required=True)
parser.add_argument('--numeric-goldens', type=Path, required=True)
args = parser.parse_args()
dest = Path(__file__).resolve().parent
body_meta = json.loads((args.body / 'frames-rle.json').read_text())
body = (args.body / 'frames-rle.bin').read_bytes()
glyph_meta = json.loads((args.glyphs / 'glyphs-rgb565a8-lz4.json').read_text())
glyph_data = (args.glyphs / 'glyphs-rgb565a8.expected').read_bytes()
assert len(body_meta['frames']) == 1300
assert len(body_meta['clips']) == 10
assert len(glyph_meta['glyphs']) == 26

crcs, lengths = [], []
overscan = None
for index, record in enumerate(body_meta['frames']):
    rle = body[record['offset']:record['offset'] + record['bytes']]
    crcs.append(zlib.crc32(rle))
    lengths.append(len(rle))
    if overscan is None:
        at = 0
        left = 159
        right = 0
        for y in range(275):
            x = 0
            while x < 159:
                op = rle[at]
                at += 1
                n = (op & 127) + 1
                if op < 128:
                    left = min(left, x)
                    right = max(right, x + n)
                    at += n
                x += n
        if left < 44 and right > 105:
            overscan = index
(dest / 'body-crc.u32le').write_bytes(struct.pack('<1300I', *crcs))
(dest / 'body-lengths.u16le').write_bytes(struct.pack('<1300H', *lengths))
timeline = [f['id'] for clip in body_meta['clips'] for f in clip['frames']]
assert len(timeline) == 1640
(dest / 'body-timeline.u16le').write_bytes(struct.pack('<1640H', *timeline))

probes = {}
for ci, clip in enumerate(body_meta['clips']):
    for si, sample in enumerate(clip['frames']):
        active = [a for a in sample['multiplier_anchors'] if a['color'][3] > 0]
        if active:
            last = active[-1]['slot']
            light = last.endswith('_5')
            probes.setdefault(light, (ci, si))
assert set(probes) == {False, True}

source = '// Generated independent source CRCs/probes; no production decoder used.\n'
source += 'pub const SOURCE_CLIPS: &[(&str,u8,bool)] = &[\n'
for clip in body_meta['clips']:
    source += f'({json.dumps(clip["name"])},{clip["source_row"]},{str(clip["name"].endswith("_top")).lower()}),\n'
source += '];\n'
source += f'pub const OVERSCAN_FRAME:u16={overscan};\n'
source += f'pub const PALETTE_CRC:u32=0x{zlib.crc32(body[64:576]):08x};\n'
source += 'pub const GLYPHS:&[(u16,bool,usize,u32,u8,u16)] = &[\n'
at = 0
for glyph in glyph_meta['glyphs']:
    n = glyph['decoded_bytes']
    crc = zlib.crc32(glyph_data[at:at+n])
    ci, si = probes[glyph['light']]
    source += f'({glyph["value"]},{str(glyph["light"]).lower()},{n},0x{crc:08x},{ci},{si}),\n'
    at += n
assert at == len(glyph_data)
source += '];\n'
(dest / 'source.rs').write_text(source)
subprocess.run(['rustfmt', '--edition', '2024', str(dest / 'source.rs')], check=True)

cases_meta = json.loads((args.numeric_goldens / 'cases.json').read_text())
cases = cases_meta['cases']
assert len(cases) == 80
binary = bytearray(b'VSNGOLD1' + struct.pack('<H', len(cases)))
def expanded(color):
    return ((color >> 11) * 255 // 31, ((color >> 5) & 63) * 255 // 63, (color & 31) * 255 // 31)
total_changed = 0
for case in cases:
    prefix = args.numeric_goldens / case['name']
    paths = [Path(str(prefix) + '-' + suffix + '.rgb565') for suffix in ['underlay', 'reference', 'all-normal', 'reverse-order']]
    raw = [p.read_bytes() for p in paths]
    underlay, reference, normal, reverse = [struct.unpack('<83875H', data) for data in raw]
    changed = [i for i in range(83875) if reference[i] != underlay[i]]
    total_changed += len(changed)
    runs = []
    for index in changed:
        if runs and index == runs[-1][0] + runs[-1][1]:
            runs[-1][1] += 1
        else:
            runs.append([index, 1])
    wrong_normal = wrong_reverse = mask = 0
    for i in range(83875):
        if reference[i] != underlay[i] or normal[i] != underlay[i] or reverse[i] != underlay[i]:
            mask += 1
            a, n, r = expanded(reference[i]), expanded(normal[i]), expanded(reverse[i])
            wrong_normal += sum(abs(a[k] - n[k]) for k in range(3))
            wrong_reverse += sum(abs(a[k] - r[k]) for k in range(3))
    binary.extend(struct.pack('<BBHHIIII', case['clip'], case['sample'], case['background'], len(runs), zlib.crc32(raw[0]), wrong_normal, wrong_reverse, mask))
    for start, n in runs:
        binary.extend(struct.pack('<IH', start, n))
        binary.extend(raw[1][start*2:(start+n)*2])
(dest / 'numeric-delta.bin').write_bytes(binary)
provenance = {
    'reference': 'Official Wanted client1.75.1 Spine assets, original runtime poses and original numeral texture conversions',
    'body_rle_sha256': hashlib.sha256(body).hexdigest(),
    'glyph_expected_sha256': hashlib.sha256(glyph_data).hexdigest(),
    'numeric_source': cases_meta['reference'],
    'numeric_limits': cases_meta['limits'],
    'counts': {'unique_body_blocks': 1300, 'timeline_samples': 1640, 'glyphs': 26, 'numeric_cases': 80, 'numeric_changed_pixels': total_changed},
    'fixture_sha256': {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in dest.iterdir() if p.suffix in ['.u32le','.u16le','.bin','.rs']},
    'portable_ci': 'Tests consume only checked-in fixtures and assets/vs packs. No work directory, Canvas package, Python, filesystem download or private unit test module is needed.'
}
(dest / 'provenance.json').write_text(json.dumps(provenance, indent=2) + '\n')
print(json.dumps({'body_blocks':len(crcs), 'glyphs':len(glyph_meta['glyphs']), 'probes':probes, 'numeric_cases':len(cases), 'numeric_fixture_bytes':len(binary), 'overscan_frame':overscan},indent=2))
