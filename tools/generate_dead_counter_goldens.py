"""Independent source-art oracle. Does not read/call Rust renderer or glyph tables."""
from pathlib import Path
from PIL import Image
import hashlib
import json
import struct

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / 'assets/dead-counter'
DEST = ROOT / 'tests/fixtures/dead-counters'
DEST.mkdir(parents=True, exist_ok=True)
projection = json.loads((SOURCE / 'projection.json').read_text())
glyph_meta = json.loads((SOURCE / 'glyphs.json').read_text())
layout = json.loads((ROOT / 'assets/round-layout.json').read_text())
assert projection['canonical_layout'] == layout
manifest = json.loads((ROOT / 'assets/manifest.json').read_text())
background = next(image for image in manifest['images'] if image[0] == 'bg_dead')
blob = (ROOT / 'assets/wanted-assets.bin').read_bytes()
_, offset, width, height = background
assert (width, height) == (466, 466)
native = blob[offset:offset + width * height * 2]
base = list(struct.unpack('<' + 'H' * width * height, native))
# Include the complete source counter panels and central logo, wider than the
# implementation's dirty rectangle. Transparent margins remain real wood.
rect = (80, 50, 320, 53)
sx = layout['cell_pitch'][0] / (512 * .55) * .7
sy = layout['cell_pitch'][1] / (512 * .5) * .7
glyphs = {}
source_hashes = {}
for glyph in glyph_meta['glyphs']:
    path = SOURCE / glyph['canvas_png']
    source_hashes[path.name] = hashlib.sha256(path.read_bytes()).hexdigest()
    image = Image.open(path).convert('RGBA')
    assert image.size == (66, 118)
    glyphs[glyph['char']] = image.resize((round(66 * sx), round(118 * sy)), Image.Resampling.LANCZOS)
labels = []
for label in projection['labels']:
    name = 'wilds-label.png' if label['text'] == 'WILDS' else 'multiplier-label.png'
    path = SOURCE / name
    source_hashes[name] = hashlib.sha256(path.read_bytes()).hexdigest()
    image = Image.open(path).convert('RGBA')
    assert list(image.size) == label['runtime_size']
    labels.append((image, label['runtime_top_left']))

def paint(pixels, image, left, top):
    for y in range(image.height):
        for x in range(image.width):
            r, g, b, a = image.getpixel((x, y))
            if a < 90:
                continue
            color = ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
            if color == 0xf81f:
                color = 0xf01f  # Same reserved-key collision adaptation as assets.
            pixels[(top + y) * width + left + x] = color

def number(pixels, value, center):
    images = [glyphs[char] for char in value]
    total = sum(image.width for image in images)
    x = round(center[0]) - total // 2
    for image in images:
        paint(pixels, image, x, round(center[1]) - image.height // 2)
        x += image.width

records = []
for wilds, multiplier in [(0, 1), (7, 21), (25, 65535)]:
    output = base.copy()
    for image, (x, y) in labels:
        paint(output, image, x, y)
    number(output, str(wilds), projection['values']['wilds_center_pixels'])
    number(output, str(multiplier) + 'x', projection['values']['multiplier_center_pixels'])
    x, y, w, h = rect
    crop = [pixel for yy in range(y, y + h) for pixel in output[yy * width + x:yy * width + x + w]]
    data = struct.pack('<' + 'H' * len(crop), *crop)
    name = f'wilds-{wilds}-multiplier-{multiplier}.rgb565'
    (DEST / name).write_bytes(data)
    records.append({'wilds': wilds, 'multiplier': multiplier, 'file': name,
                    'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest()})

(DEST / 'provenance.json').write_text(json.dumps({
    'generator': 'tools/generate_dead_counter_goldens.py',
    'reference': glyph_meta['reference'], 'official_paths': glyph_meta['official_paths'],
    'source_main_sha256': projection['reference_main_sha256'],
    'source_png_sha256': source_hashes,
    'projection_sha256': hashlib.sha256((SOURCE / 'projection.json').read_bytes()).hexdigest(),
    'background_rgb565_sha256': hashlib.sha256(native).hexdigest(),
    'fixture_rect': rect, 'byte_order': 'RGB565 little endian',
    'method': 'Source66x118 restored PNGs independently Lanczos-projected using canonical world scale. Original projected label PNGs. Source centers rounded to integer device pixels; complete native background retained under alpha. No Rust rendering or packed counter images/tables used.',
    'fixtures': records
}, indent=2) + '\n')
print(f'Generated {len(records)} independent counter goldens in {DEST}')
