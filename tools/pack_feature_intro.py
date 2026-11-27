#!/usr/bin/env python3
"""Pack the frozen independent source-art565 plate; compare unless --write."""
from pathlib import Path
import argparse
import hashlib
import json
import struct
import zlib
import lz4.block

base = Path(__file__).resolve().parents[1] / 'assets/feature-intro'
raw = (base / 'duel-golden.rgb565').read_bytes()
assert len(raw) == 466 * 466 * 2
assert hashlib.sha256(raw).hexdigest() == 'c59141c5d0b8b283f64bc4e5caad0507e927b07729feebd5752e417db83133be'
result = bytearray(1008)
result[:8] = b'WFSPL001'
struct.pack_into('<IHHHBBII', result, 8, 0, 466, 466, 59, 2, 8, 1008, zlib.crc32(raw))
for block in range(59):
    source = raw[block * 8 * 932:(block + 1) * 8 * 932]
    packed = lz4.block.compress(source, mode='high_compression', compression=12, store_size=False)
    struct.pack_into('<IIHBBI', result, 64 + block * 16,
                     len(result), len(packed), len(source), len(source) // 932, 0, zlib.crc32(source))
    result.extend(packed)
struct.pack_into('<I', result, 8, len(result))
struct.pack_into('<I', result, 28, zlib.crc32(result[64:]))
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--write', action='store_true')
args = parser.parse_args()
for name, data in [('duel.bin', result), ('header.bin', result[:64])]:
    path = base / name
    if args.write:
        path.write_bytes(data)
    else:
        assert path.read_bytes() == data, 'Changed frozen plate pack: ' + str(path)
print(json.dumps({'bytes': len(result), 'compare_only': not args.write,
                  'sha256': hashlib.sha256(result).hexdigest()}))
