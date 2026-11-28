#!/usr/bin/env python3
"""Verify the private crypto import and run its actual upstream known-answer tests.

Host primitive checks only: this does not test hardware entropy or the game path.
Build products live in a temporary directory and are removed on completion.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import urllib.request


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream", action="store_true", help="also compare with official tag bytes over HTTPS")
    parser.add_argument("--sanitize", action="store_true", help="enable address/undefined-behavior sanitizers")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    imported = root / "third_party/wanted_crypto"
    provenance = json.loads((imported / "PROVENANCE.json").read_text())
    verification = provenance["upstream_verification"]
    assert verification["passed"] is True
    expected = set(provenance["files"]) | {"PROVENANCE.json", "README.md"}
    actual = {str(p.relative_to(imported)) for p in imported.rglob("*") if p.is_file()}
    assert actual == expected, (actual - expected, expected - actual)
    upstream_checked = 0
    for relative, hashes in provenance["files"].items():
        data = (imported / relative).read_bytes()
        assert hashlib.sha256(data).hexdigest() == hashes["wanted_sha256"], relative
        if args.upstream and relative in verification["files"]:
            record = verification["files"][relative]
            assert record["url"].startswith("https://raw.githubusercontent.com/Mbed-TLS/mbedtls/mbedtls-3.6.7/")
            with urllib.request.urlopen(record["url"], timeout=30) as response:
                upstream = response.read()
            assert hashlib.sha256(upstream).hexdigest() == record["upstream_sha256"], relative
            normalized = data.replace(b"wanted_crypto/", b"").replace(b"wanted_rng_", b"")
            if normalized.startswith(b'#include "prefix.h"\n'):
                normalized = normalized[len(b'#include "prefix.h"\n'):]
            assert normalized == upstream, relative
            upstream_checked += 1
    with tempfile.TemporaryDirectory(prefix="wanted-rng-primitives-") as temporary:
        scratch = Path(temporary)
        probe = scratch / "probe.c"
        binary = scratch / "probe"
        probe.write_text('''#include "wanted_crypto/prefix.h"
#include "wanted_crypto/mbedtls/aes.h"
#include "wanted_crypto/mbedtls/ctr_drbg.h"
int main(void) {
    if (mbedtls_aes_self_test(0) != 0) return 1;
    if (mbedtls_ctr_drbg_self_test(0) != 0) return 2;
    return 0;
}
''')
        command = [os.environ.get("CC", "cc"), "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror",
                   "-DWANTED_RNG_SELF_TEST", "-I" + str(root / "third_party"), "-I" + str(imported)]
        if args.sanitize:
            command += ["-fsanitize=address,undefined", "-fno-omit-frame-pointer"]
        command += [str(probe)] + [str(imported / "library" / name) for name in ("aes.c", "ctr_drbg.c", "platform_util.c")]
        command += ["-o", str(binary)]
        subprocess.run(command, check=True)
        subprocess.run([str(binary)], check=True)
    print(json.dumps({"local_import_hashes": len(provenance["files"]), "upstream_comparisons_this_run": upstream_checked,
                      "aes_known_answer_test": "passed", "ctr_drbg_known_answer_test": "passed",
                      "sanitizers_enabled": args.sanitize, "hardware_entropy_tested": False,
                      "firmware_integrated": False}, indent=2))


if __name__ == "__main__":
    main()
