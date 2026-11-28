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


def require(condition, message):
    if not condition:
        raise ValueError(message)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream", action="store_true", help="also compare with official tag bytes over HTTPS")
    parser.add_argument("--sanitize", action="store_true", help="enable address/undefined-behavior sanitizers")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    imported = root / "third_party/wanted_crypto"
    provenance = json.loads((imported / "PROVENANCE.json").read_text())
    verification = provenance["upstream_verification"]
    require(verification["passed"] is True, "upstream verification record is not passed")
    expected = set(provenance["files"]) | {"PROVENANCE.json", "README.md"}
    actual = {str(p.relative_to(imported)) for p in imported.rglob("*") if p.is_file()}
    require(actual == expected, f"import inventory differs: extra={actual - expected}, missing={expected - actual}")
    upstream_checked = 0
    for relative, hashes in provenance["files"].items():
        data = (imported / relative).read_bytes()
        require(hashlib.sha256(data).hexdigest() == hashes["wanted_sha256"], f"local import hash differs: {relative}")
        if args.upstream and relative in verification["files"]:
            record = verification["files"][relative]
            require(record["url"].startswith("https://raw.githubusercontent.com/Mbed-TLS/mbedtls/mbedtls-3.6.7/"), "unexpected upstream URL")
            with urllib.request.urlopen(record["url"], timeout=30) as response:
                upstream = response.read()
            require(hashlib.sha256(upstream).hexdigest() == record["upstream_sha256"], f"upstream hash differs: {relative}")
            normalized = data.replace(b"wanted_crypto/", b"").replace(b"wanted_rng_", b"")
            if normalized.startswith(b'#include "prefix.h"\n'):
                normalized = normalized[len(b'#include "prefix.h"\n'):]
            require(normalized == upstream, f"normalized import differs from upstream: {relative}")
            upstream_checked += 1
    with tempfile.TemporaryDirectory(prefix="wanted-rng-primitives-") as temporary:
        scratch = Path(temporary)
        probe = scratch / "probe.c"
        binary = scratch / "probe"
        probe.write_text('''#include "wanted_crypto/prefix.h"
#include "wanted_crypto/mbedtls/aes.h"
#include "wanted_crypto/mbedtls/ctr_drbg.h"
#include <stdint.h>
#include <stddef.h>
#include <string.h>
uint32_t wanted_rng_bridge_abi(void);
size_t wanted_rng_bridge_context_size(void);
void wanted_rng_bridge_init(void *);
int wanted_rng_bridge_seed(void *, int (*)(void *, unsigned char *, size_t), void *);
int wanted_rng_bridge_generate(void *, unsigned char *);
void wanted_rng_bridge_free(void *);
void wanted_rng_bridge_wipe(void *, size_t);
struct source { unsigned calls; };
static int entropy(void *opaque, unsigned char *output, size_t len) {
    struct source *source = opaque;
    if (len != 48) return -1;
    source->calls++;
    if (source->calls == 4) return -1;
    for (size_t i = 0; i < len; i++) output[i] = (unsigned char)(i + source->calls);
    return 0;
}
int main(void) {
    if (mbedtls_aes_self_test(0) != 0) return 1;
    if (mbedtls_ctr_drbg_self_test(0) != 0) return 2;
    _Alignas(16) unsigned char context[1024];
    unsigned char output[1024];
    struct source source = {0};
    if (wanted_rng_bridge_abi() != 1 || wanted_rng_bridge_context_size() > sizeof(context)) return 3;
    wanted_rng_bridge_init(context);
    if (wanted_rng_bridge_seed(context, entropy, &source) != 0 || source.calls != 1) return 4;
    if (wanted_rng_bridge_generate(context, output) != 0 || source.calls != 2) return 5;
    if (wanted_rng_bridge_generate(context, output) != 0 || source.calls != 3) return 6;
    if (wanted_rng_bridge_generate(context, output) == 0 || source.calls != 4) return 7;
    wanted_rng_bridge_free(context);
    wanted_rng_bridge_wipe(context, sizeof(context));
    wanted_rng_bridge_wipe(output, sizeof(output));
    for (size_t i = 0; i < sizeof(context); i++) if (context[i] != 0 || output[i] != 0) return 8;
    return 0;
}
''')
        command = [os.environ.get("CC", "cc"), "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror",
                   "-DWANTED_RNG_SELF_TEST", "-Dprintf=wanted_rng_selftest_printf", "-I" + str(root / "third_party"), "-I" + str(imported)]
        if args.sanitize:
            command += ["-fsanitize=address,undefined", "-fno-omit-frame-pointer"]
        command += [str(probe)] + [str(imported / "library" / name) for name in ("aes.c", "ctr_drbg.c", "platform_util.c")]
        command += [str(root / "native/crypto_bridge.c")]
        command += ["-o", str(binary)]
        subprocess.run(command, check=True)
        subprocess.run([str(binary)], check=True)
    print(json.dumps({"local_import_hashes": len(provenance["files"]), "upstream_comparisons_this_run": upstream_checked,
                      "aes_known_answer_test": "passed", "ctr_drbg_known_answer_test": "passed",
                      "opaque_bridge_seed_reseed_failure_and_wipe": "passed",
                      "sanitizers_enabled": args.sanitize, "hardware_entropy_tested": False,
                      "native_execution_tested": False}, indent=2))


if __name__ == "__main__":
    main()
