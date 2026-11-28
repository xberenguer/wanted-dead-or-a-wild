#!/usr/bin/env python3
"""Inspect USED literal references in emitted Xtensa region-path assembly.

The owning pixel body may be emitted in the probe because it is an inline Rust
function. Inspect that body, not just its small exported forwarding wrapper.
This checks code generation, not linked stack peak, running hardware or FPS.
"""
import argparse
import ast
import hashlib
import json
import re
import struct
from pathlib import Path


def read_functions(path):
    source = path.read_text()
    literals = dict(re.findall(r"\.literal\s+(\.LCPI\w+),\s*([^\n]+)", source))
    functions = {}
    for match in re.finditer(r"^([A-Za-z_][^\s:]*):", source, re.M):
        tail = source[match.end():]
        end = tail.find(".Lfunc_end")
        if end < 0:
            continue
        body = tail[:end]
        entry = re.search(r"\bentry\s+a1,\s*(\d+)", body)
        if not entry:
            continue
        used = sorted({literals[key] for key in re.findall(
            r"\bl32r\s+a\d+,\s*(\.LCPI\w+)", body) if key in literals})
        functions[match.group(1)] = {
            "entry_bytes": int(entry.group(1)),
            "literal_refs": used,
            "direct_calls": sorted(set(re.findall(r"\bcall\d+\s+([^\s]+)", body))),
            "floating_opcodes": re.findall(
                r"\b(?:add|sub|mul|div|madd|msub|float|ufloat|trunc|utrunc|round|floor|ceil)\.s\b", body),
        }
    return source, functions


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("probe", type=Path)
    parser.add_argument("library", type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    source, probe = read_functions(args.probe)
    _, library = read_functions(args.library)
    functions = {**library, **probe}
    pixel_name, pixel = next((k, v) for k, v in functions.items() if "4Plan6sample" in k)
    # A numeric/.Lanon literal is data. Any other callee must be understood;
    # bounds-check panic is the only allowed function reference in this body.
    unresolved = [v for v in pixel["literal_refs"] if
                  (v.startswith("__") or v.startswith("_R")) and "panic_bounds_check" not in v]
    assert not unresolved, unresolved
    assert not pixel["direct_calls"], pixel["direct_calls"]
    assert not pixel["floating_opcodes"], pixel["floating_opcodes"]
    sizes = re.search(r"WANTED_REGION_SIZES:\s*\.asciz\s+(\"[^\n]+\")", source)
    raw = ast.literal_eval(sizes.group(1)).encode("latin1") + b"\0"
    report = {
        "scope": "Xtensa code generation only; no device timing or complete stack-peak claim",
        "assembly_sha256": {path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                            for path in (args.probe, args.library)},
        "pixel_integer_only": True,
        "pixel_symbol": pixel_name,
        "pixel_body": pixel,
        "wrapper": probe["wanted_regions"],
        "target_sizes_bytes": dict(zip(("Prepared", "Plan", "Image", "RegionStats"),
                                       struct.unpack("<4I", raw))),
    }
    args.output.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"pixel_integer_only": True,
                      "wrapper_entry_bytes": report["wrapper"]["entry_bytes"],
                      "pixel_entry_bytes": pixel["entry_bytes"],
                      "target_sizes_bytes": report["target_sizes_bytes"]}, indent=2))


if __name__ == "__main__":
    main()
