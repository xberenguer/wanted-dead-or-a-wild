# v0.2.12 balanced mathematics and device checks

The normal v0.2.12 app was flashed to the identity-matched Waveshare OTA0 at
0x200000. The 1,245,184-byte programming envelope passed full byte readback,
protected flash digests stayed unchanged, and two distinct fresh mapped-ELF
nonce proofs passed. No partition selector, asset bank or host save-journal
writes were used. [Installation summary](install.json).

- **529 Rust tests / 82 executables**: [summary](host-checks.json), [raw log](host-tests.log).
- **40 fresh standalone firmware-helper tests**: [results](standalone-checks.json).
- **10 independent Python balance-admission tests**: [log](balance-gate-tests.log).
- **115 million complete paid transactions**: [balance report](../../MATH_BALANCE.md), [audit progress log](final-audit.log), [independent exact Train expectation](train-exact.json).
- Original build warnings remain; SDK compilation was successful, not warning-free: [build log](firmware-build.log).
- Three genuine native purchases, exact debits, fresh entropy, healthy retained reel ownership and infinite autoplay through Train, Duel, Collect/Showdown into the next paid Base spin passed. [Native checks](native-checks.json), [serial log](serial.log).

Native QA temporarily used 1% with sound on/music off, then restored 10% and
the original sound/music preferences. Final verified state is fresh-zero
Startup with autoplay off. Panel timing is partial-transfer evidence, not
optical output or a frame-rate minimum. It does not measure long-run device RTP.

The exact host executable archive and audit binary are retained privately:
[host manifest](host-executables.json), [audit binary manifest](math-audit-binary.json).
Inactive Cargo caches and superseded host-only archives were cleaned after
verification; current v0.2.12 and rollback v0.2.11 firmware/ELF pairs remain.
[Host cleanup](host-cache-cleanup.json), [firmware cleanup](firmware-cache-cleanup.json),
[superseded archive cleanup](superseded-archive-cleanup.json).

The latest published firmware is still v0.2.10; the requested README-only
consolidation was published separately. The next scheduled firmware checkpoint
is v0.2.20. Original probability tables and full presentation parity remain
unverified.
