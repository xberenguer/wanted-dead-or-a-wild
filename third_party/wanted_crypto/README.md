# Private crypto primitives — development import

This minimal AES/CTR-DRBG source set comes from Mbed TLS 3.6.7 through the
pinned Phoenix source listed in `PROVENANCE.json`. Twenty-one upstream
C/header/license files were compared byte-for-byte with the official tag after
reversing the documented mechanical include/symbol changes. Local `config.h`
and `prefix.h` are separately hashed. The primitive logic is unchanged; the
private symbol namespace prevents collision with SDK crypto symbols.

The included upstream LICENSE offers Apache-2.0 or GPL-2.0-or-later. This
project uses the Apache-2.0 option for these files.

From the repository root, run:

```sh
python3 tools/check_rng_primitives.py --sanitize
# Optional repeat of the official-source comparison; requires network access:
python3 tools/check_rng_primitives.py --sanitize --upstream
```

The checker verifies the imported hashes and compiles the actual three upstream
C units plus Wanted's opaque bridge. It runs upstream AES/CTR-DRBG known-answer
tests and bridge seed/reseed/failure/wipe checks. Build files are temporary.
These are host checks, not a hardware entropy test or certification.

`crypto-outcomes` connects these primitives to the Rust action service; the
development firmware enables it explicitly. `rng-self-test` enables the upstream
known-answer functions for host service tests. The native adapter and fault UI
are connected in development source. Installed v0.2.9 remains unchanged; real
device validation is pending. See [the current RNG scope](../../docs/RANDOMNESS.md).
