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

The checker verifies the imported hashes and compiles the actual three C units
with upstream AES and CTR-DRBG known-answer tests. Build files are temporary.
These are host primitive checks, not a hardware entropy test or certification.
The import is not linked into the game or installed firmware yet. The Rust
service, Waveshare entropy adapter, fault handling and native validation remain
integration work. See [the current RNG scope](../../docs/RANDOMNESS.md).
