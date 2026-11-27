# Read-only boot identity wire fixtures

These are diagnostic USB protocol vectors, not game data or native captures.
The independent Python encoder and zlib CRC32 produced1,000 192-byte binary
requests and their16-byte nonces, plus invalid-header requests with valid CRCs.
`fixtures.json` pins those binary files.

`tests/boot_identity.rs` exercises the actual native receiver/formatter/volatile
byte reader on the host. It covers complete/truncated/corrupted requests,
legacy-control quarantine, time wrapping and exact error/nonce output. These
checks do not prove physical boot mapping, loader behavior or audio latency.
No fixture regeneration is needed for the portable test run.
