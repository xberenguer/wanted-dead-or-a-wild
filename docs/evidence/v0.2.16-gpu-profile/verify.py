#!/usr/bin/env python3
"""Compare all exported pixels against captured original linked-shader output.

The known one-texel discrepancy remains a failed fidelity gate. The regression
check characterizes that discrepancy; it does not declare GPU identity.
"""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import tarfile

ROOT = Path(__file__).resolve().parent


def verify(frames):
    before = json.loads((ROOT / 'controlled-before.json').read_text())
    second = json.loads((ROOT / 'controlled-webgl2.json').read_text())
    originals = {c['index']: c for c in before['cases']}
    assert [(c['index'], c['gpu_sha256']) for c in before['cases']] == [
        (c['index'], c['gpu_sha256']) for c in second['cases']]
    assert before['subpixel_bits'] == second['subpixel_bits'] == 4
    expected_files = {f'case{i}.rgba' for i in originals}
    assert {p.name for p in frames.glob('case*.rgba')} == expected_files
    rows = []
    with tarfile.open(ROOT / 'controlled-oracle.tar.gz', 'r|gz') as archive:
        for member in archive:
            assert member.isfile() and member.name in expected_files
            index = int(member.name[4:-5])
            expected_files.remove(member.name)
            gpu = archive.extractfile(member).read()
            assert hashlib.sha256(gpu).hexdigest() == originals[index]['gpu_sha256']
            path = frames / member.name
            assert path.resolve().is_relative_to(frames.resolve())
            cpu = path.read_bytes()
            assert len(cpu) == len(gpu) == 466 * 466 * 4
            differences = []
            coverage = 0
            max_delta = 0
            for at in range(0, len(cpu), 4):
                a, b = cpu[at:at+4], gpu[at:at+4]
                if a == b:
                    continue
                differences.append(at//4)
                coverage += (a[3] != 0) != (b[3] != 0)
                if a[3] and b[3]:
                    ax, ay = a[0]+((a[2]>>4)<<8), a[1]+((a[2]&15)<<8)
                    bx, by = b[0]+((b[2]>>4)<<8), b[1]+((b[2]&15)<<8)
                    max_delta = max(max_delta, abs(ax-bx), abs(ay-by))
            rows.append(dict(index=index, differing_pixels=len(differences),
                coverage_differences=coverage, max_texel_delta=max_delta,
                mismatch_coordinates=[[i%466, i//466] for i in differences[:8]],
                cpu_sha256=hashlib.sha256(cpu).hexdigest(),
                gpu_sha256=hashlib.sha256(gpu).hexdigest()))
    assert not expected_files
    different = [r for r in rows if r['differing_pixels']]
    total = sum(r['differing_pixels'] for r in rows)
    coverage = sum(r['coverage_differences'] for r in rows)
    characterized = (len(rows) == 223 and len(before['excluded']) == 122
        and len(different) == 1 and different[0]['index'] == 202
        and different[0]['differing_pixels'] == different[0]['max_texel_delta'] == 1
        and different[0]['mismatch_coordinates'] == [[290, 292]] and coverage == 0)
    return dict(comparison_completed=True, regression_characterization_passed=characterized,
        fidelity_gate_passed=total == 0 and coverage == 0,
        scope='Captured software-ANGLE profile, fully visible triangles, synthetic nearest address atlas; not original artwork, all clipping, other GPUs or native FPS',
        compared_frames=len(rows), compared_pixels=len(rows)*466*466,
        excluded_clipping_cases=before['excluded'], total_differing_pixels=total,
        total_coverage_differences=coverage, cases=rows)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--frames', required=True, type=Path)
    ap.add_argument('--out', required=True, type=Path)
    args = ap.parse_args()
    result = verify(args.frames.resolve(strict=True))
    args.out.write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps({k:v for k,v in result.items() if k not in ['cases','excluded_clipping_cases']}))
    if not result['regression_characterization_passed']:
        raise SystemExit('Changed GPU comparison; inspect new differences')


if __name__ == '__main__':
    main()
