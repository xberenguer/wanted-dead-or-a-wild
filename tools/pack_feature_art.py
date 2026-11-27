#!/usr/bin/env python3
"""Reproduce authentic bonus-buy art; compare only unless --write is explicit."""
from pathlib import Path
import argparse, hashlib, json, struct, zlib
import lz4.block
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'assets/feature-buy'
spec = json.loads((BASE / 'sources.json').read_text())
chunks, entries, goldens = [], [], []
offset = 32 + 3 * 16
for source in spec['images']:
    path = BASE / source['source_file']
    assert hashlib.sha256(path.read_bytes()).hexdigest() == source['sha256']
    original = Image.open(path).convert('RGBA')
    height = spec['runtime_height']
    width = round(original.width * height / original.height)
    image = original.resize((width, height), Image.Resampling.LANCZOS)
    pixels = list(image.get_flattened_data())
    body = bytearray()
    rows = []
    golden = bytearray()
    for y in range(height):
        row_start = len(body)
        row = pixels[y * width:(y + 1) * width]
        spans, x = [], 0
        while x < width:
            if row[x][3] == 0:
                x += 1
                continue
            begin = x
            while x < width and row[x][3] != 0:
                x += 1
            spans.append((begin, x))
        body.extend(struct.pack('<H', len(spans)))
        for begin, end in spans:
            body.extend(struct.pack('<HH', begin, end - begin))
            colors = [(r >> 3) << 11 | (g >> 2) << 5 | b >> 3 for r, g, b, a in row[begin:end]]
            body.extend(bytes(c & 255 for c in colors))
            body.extend(bytes(c >> 8 for c in colors))
            body.extend(bytes(p[3] for p in row[begin:end]))
        rows.append(bytes(body[row_start:]))
        # Independent scalar PNG reference after the declared565+A8 conversion.
        # White destination is exact565 white, including transparent pixels.
        for r, g, b, a in row:
            rgb = [(r >> 3) * 255 // 31, (g >> 2) * 255 // 63, (b >> 3) * 255 // 31]
            result = [round((c * a + 255 * (255 - a)) / 255) for c in rgb]
            golden.extend(struct.pack('<H', (result[0] >> 3) << 11 | (result[1] >> 2) << 5 | result[2] >> 3))
    encoded = bytearray()
    for start in range(0, height, 8):
        group = rows[start:start + 8]
        raw = b''.join(group)
        assert 0 < len(raw) <= 8192
        packed = lz4.block.compress(raw, mode='high_compression', compression=12, store_size=False)
        encoded.extend(struct.pack('<HHII', len(group), len(raw), len(packed), zlib.crc32(raw)))
        encoded.extend(packed)
    entries.append(struct.pack('<HHIII', width, height, offset, len(encoded), zlib.crc32(encoded)))
    chunks.append(encoded)
    goldens.append((BASE / (source['mode'] + '-white.rgb565'), bytes(golden)))
    offset += len(encoded)
tail = b''.join(entries + chunks)
header = bytearray(32)
header[:8] = b'WFBUY003'
struct.pack_into('<III', header, 8, 3, 32 + len(tail), zlib.crc32(tail))
pack = bytes(header) + tail
outputs = [(BASE / 'art.bin', pack), (BASE / 'header.bin', pack[:80])] + goldens
write = argparse.ArgumentParser()
write.add_argument('--write', action='store_true')
args = write.parse_args()
for path, data in outputs:
    if args.write:
        path.write_bytes(data)
    else:
        assert path.read_bytes() == data, 'Changed frozen feature art: ' + str(path)
print(json.dumps({'images': 3, 'bytes': 32 + len(tail), 'compare_only': not args.write,
                  'sha256': hashlib.sha256(outputs[0][1]).hexdigest()}))
