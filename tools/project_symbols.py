#!/usr/bin/env python3
"""Project official 350px atlas canvases using the client's actual reel units.

Pass the decoded official asset directory (animation-frames.json, frames/,
symbols.json/.rgba, static64.json). This conversion is offline: static sprites
stay 64px for the internal SRAM cache; win canvases retain surrounding effects.
"""
from pathlib import Path
import argparse
import hashlib
import json
import struct
import zlib
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SIDE = 96
LAYOUT = json.loads((ROOT / 'assets/round-layout.json').read_text())
PITCH = LAYOUT['cell_pitch']
STATIC_SIDE = LAYOUT['static_side']
SX = PITCH[0] / (512 * .55)
SY = PITCH[1] / (512 * .5)


def project(im):
    # Supersampling permits Lanczos reduction at exact fractional client units.
    scale = 4
    return im.transform(
        (SIDE * scale, SIDE * scale), Image.Transform.AFFINE,
        (1 / (SX * scale), 0, 175 - SIDE / (2 * SX),
         0, 1 / (SY * scale), 175 - SIDE / (2 * SY)),
        Image.Resampling.BICUBIC,
    ).resize((SIDE, SIDE), Image.Resampling.LANCZOS)


def rgb565(im):
    out = bytearray()
    for r, g, b, a in im.get_flattened_data():
        v = ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
        out.extend(struct.pack('<H', 0xf81f if a < 90 else (0xf01f if v == 0xf81f else v)))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('reference', type=Path)
    ap.add_argument('--additional-reference', type=Path,
                    help='Pinned wild/free-spin atlases required to retain the extended pack.')
    args = ap.parse_args()
    current = json.loads((ROOT / 'assets/symbol-projection.json').read_text())
    if current.get('additional_reference') and args.additional_reference is None:
        ap.error('The extended pack is present; pass --additional-reference before regenerating.')
    ref = args.reference
    constants = {
        'REEL_X': LAYOUT['grid_origin'][0], 'REEL_Y': LAYOUT['grid_origin'][1],
        'REEL_PITCH_X': PITCH[0], 'REEL_PITCH_Y': PITCH[1],
        'REEL_WIDTH': LAYOUT['grid_size'][0], 'REEL_HEIGHT': LAYOUT['grid_size'][1],
        'STATIC_DX': LAYOUT['static_origin_delta'][0], 'STATIC_DY': LAYOUT['static_origin_delta'][1],
        'WIN_DX': LAYOUT['win_origin_delta'][0], 'WIN_DY': LAYOUT['win_origin_delta'][1],
    }
    (ROOT / 'src/layout.rs').write_text('// Generated from assets/round-layout.json by tools/project_symbols.py.\n' +
        ''.join(f'pub const {name}: i32 = {value};\n' for name, value in constants.items()) +
        f'pub const SYMBOL_SIDE: usize = {STATIC_SIDE};\n')
    info = json.loads((ref / 'symbols.json').read_text())
    sheet = Image.frombytes('RGBA', (info['width'], info['height']), (ref / 'symbols.rgba').read_bytes())
    static = ROOT / 'assets/static-sprites'
    static.mkdir(exist_ok=True)
    for rec in json.loads((ref / 'static64.json').read_text())['symbols']:
        xy = lambda key: tuple(map(int, rec[key].split(',')))
        x, y = xy('xy'); w, h = xy('size'); ow, oh = xy('orig'); ox, oy = xy('offset')
        rotated = rec['rotate'] == 'true'
        patch = sheet.crop((x, y, x + (h if rotated else w), y + (w if rotated else h)))
        if rotated:
            patch = patch.transpose(Image.Transpose.ROTATE_90)
        im = Image.new('RGBA', (ow, oh)); im.alpha_composite(patch, (ox, oh - oy - h))
        project(im).crop((16, 16, 80, 80)).save(static / (rec['name'] + '.png'))

    blob = bytearray(b'WANTAN02' + bytes(56))
    clips = []; golden = []
    for rec in json.loads((ref / 'animation-frames.json').read_text()):
        name = rec['name']
        frames = [project(Image.open(ref / 'frames' / name / f'{i:03d}-original.png').convert('RGBA'))
                  for i in range(rec['frame_count'])]
        atlas = Image.new('RGB', (SIDE, SIDE * len(frames)))
        for i, im in enumerate(frames):
            rgb = im.convert('RGB')
            rgb.putdata([p[:3] if p[3] >= 90 else (0, 0, 0) for p in im.get_flattened_data()])
            atlas.paste(rgb, (0, i * SIDE))
        q = atlas.quantize(colors=255, method=Image.Quantize.MEDIANCUT)
        pal = q.getpalette(); palette = [0xf81f]
        for i in range(255):
            r, g, b = pal[i * 3:i * 3 + 3]
            v = ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
            palette.append(0xf01f if v == 0xf81f else v)
        paloff = len(blob); blob.extend(struct.pack('<256H', *palette))
        indices = q.tobytes(); timeline = []; seen = {}
        symbol = int(name[-1]) + (5 if name.startswith('high') else 0)
        for i, im in enumerate(frames):
            alpha = [p[3] >= 90 for p in im.get_flattened_data()]
            indexed = bytes(v + 1 if alpha[j] else 0 for j, v in enumerate(indices[i * SIDE * SIDE:(i + 1) * SIDE * SIDE]))
            raw = struct.pack('<' + 'H' * len(indexed), *(palette[v] for v in indexed))
            golden.append((symbol, i, zlib.crc32(raw)))
            key = hashlib.sha256(indexed).digest()
            if key in seen:
                timeline.append(dict(seen[key])); continue
            encoded = bytearray()
            for y in range(SIDE):
                row = indexed[y * SIDE:(y + 1) * SIDE]; x = 0
                while x < SIDE:
                    start = x; transparent = row[x] == 0
                    while x < SIDE and (row[x] == 0) == transparent and x - start < 128:
                        x += 1
                    encoded.append((0x80 if transparent else 0) | (x - start - 1))
                    if not transparent:
                        encoded.extend(row[start:x])
            entry = {'offset': len(blob), 'bytes': len(encoded)}
            blob.extend(encoded); seen[key] = entry; timeline.append(dict(entry))
        clips.append({'name': name, 'fps': 35, 'frame_count': len(frames), 'unique_frames': len(seen),
                      'palette_offset': paloff, 'frames': timeline})
    while len(blob) % 4:
        blob.append(0)
    struct.pack_into('<I', blob, 8, len(blob))
    (ROOT / 'assets/win-animations.bin').write_bytes(blob)
    source = ROOT / 'src/animation.rs'
    prefix = source.read_text().split('// Generated clip metadata:')[0]
    tail = '// Generated clip metadata: duplicate atlas images retain separate timeline entries.\n'
    for c in clips:
        tail += f"const {c['name'].upper()}: &[Frame] = &[\n"
        tail += ''.join(f"    Frame {{ offset: {f['offset']}, bytes: {f['bytes']} }},\n" for f in c['frames']) + '];\n'
    tail += 'const CLIPS: &[Clip] = &[\n'
    for name in [f'low_{i}' for i in range(1, 6)] + [f'high_{i}' for i in range(1, 6)]:
        c = next(c for c in clips if c['name'] == name)
        tail += f"    Clip {{ palette: {c['palette_offset']}, frames: {name.upper()} }},\n"
    source.write_text(prefix + tail + '];\n')
    (ROOT / 'tests/animation_golden.rs').write_text(
        '// Independent Python palette/RGB565 checksums, retaining all source timeline indices.\n'
        'pub const GOLDEN: &[(u8, usize, u32)] = &[\n' +
        ''.join(f'    ({s}, {i}, 0x{crc:08x}),\n' for s, i, crc in sorted(golden)) + '];\n')
    evidence = {
        'source': 'https://static-live.hacksawgaming.com/1067/1.75.1/main.js',
        'source_sha256': hashlib.sha256((ref / 'main.js').read_bytes()).hexdigest(),
        'reference_pixels_per_world_unit': 512, 'client_cell_world_units': [.55, .5],
        'round_cell_pitch': PITCH, 'source_pixel_projection': [SX, SY],
        'static_canvas': [STATIC_SIDE, STATIC_SIDE], 'win_canvas': [SIDE, SIDE], 'win_origin_delta': LAYOUT['win_origin_delta'],
        'grid_origin': LAYOUT['grid_origin'], 'grid_size': LAYOUT['grid_size'],
        'cabinet_center': LAYOUT['cabinet_center'], 'cabinet_source_pixel_projection': [PITCH[0] / 176, PITCH[1] / 160],
        'display_radius': 233,
        'adaptation': 'Largest integer cell pitches preserving the client aspect ratio within pixel rounding while fitting the complete original cabinet alpha outline inside the circle. Static and win effects use the same original 350px canvas projection, clipped at the grid boundary.',
        'timeline_frames': len(golden), 'fps': 35, 'animation_bytes': len(blob),
        'clips': clips,
    }
    (ROOT / 'assets/symbol-projection.json').write_text(json.dumps(evidence, indent=2) + '\n')
    if args.additional_reference is not None:
        import subprocess, sys
        subprocess.run([sys.executable, str(ROOT / 'tools/extend_symbol_pack.py'),
                        str(args.additional_reference.resolve()), '--write'], check=True)
    print(json.dumps({k: v for k, v in evidence.items() if k != 'clips'}, indent=2))


if __name__ == '__main__':
    main()
