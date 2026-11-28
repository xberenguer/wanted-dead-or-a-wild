# Randomness and reproducible recordings

The README GIFs are deterministic host recordings. Their documented seed
`0x20261127`, public input sequence and frame timing allow the same recording
to be reproduced. The seed was chosen to demonstrate features; these clips are
not statistical samples of typical play. `animations.json` records capture,
encoding and provenance facts. The recorder README explains how to regenerate
them. Neither file configures the physical device's seed.

## Current Wanted device implementation

The installed v0.2.9 code reads two words from `esp_hal::rng::Rng` at boot and
combines them into a 64-bit seed. `Game::random` subsequently uses xorshift64*
with rejection sampling. Cosmetic winner-side choices have a separate state.

Rejection sampling removes modulo scaling bias; xorshift64* is not a
cryptographic generator. There is no per-action entropy refresh. The current
application does not explicitly acquire `TrngSource`/SAR ADC entropy or enable
RF. Calling the raw hardware RNG API alone does not establish qualified fresh
entropy: Espressif guarantees true randomness only with an appropriate primary
noise source active. [Espressif ESP32-S3 RNG documentation](https://docs.espressif.com/projects/esp-idf/en/stable/esp32s3/api-reference/system/random.html)

This implementation does not meet the cryptographic outcome-RNG benchmark
described in GLI-19 v4.0 section5.3, and no compliance/certification is claimed.
UKGC RTS7 additionally addresses unpredictability, independence, seeding,
unbiased scaling and correct probability mapping. Passing statistical tests or
using hardware in the seed path alone does not establish those properties.
[GLI-19 v4.0](https://gaminglabs.com/wp-content/uploads/2026/11/GLI-19-v4.0-Standards-for-Interactive-Gaming-Systems.pdf#page=38) ·
[UKGC RTS7](https://www.gamblingcommission.gov.uk/standards/remote-gambling-and-software-technical-standards/rts-7-generation-of-random-outcomes)

## Phoenix design to adapt

The inspected Phoenix source explicitly leases the offline SAR noise source,
collects48 hardware bytes and seeds Mbed TLS AES-256 CTR-DRBG. Prediction
resistance requests fresh entropy before each game action. Its bounded action
buffer discards unused bytes afterward; faults stop outcome generation rather
than falling back to timing or a fixed seed. Its obvious stuck-output check is
not an independent physical entropy qualification or certification.
[Phoenix RNG service](https://github.com/xberenguer/phoenix-link-confucius-say/blob/a4e292ebdd77d064c923f6e79b6464757316852e/firmware/src/phoenix_random.cpp)

That architecture is a better starting point for Wanted. The Stick's IDF4.4.7
register/driver lease cannot be copied directly into Wanted's Rust HAL. The
Waveshare port needs reviewed peripheral ownership, entropy collection and
failure handling for its actual configuration.

Every outcome draw must use the cryptographic service. Feeding one more seed
into the existing xorshift stream would leave that stream noncryptographic.
Keep unbiased bounded draws, separate cosmetic randomness, and deterministic
test/recording backends. Acquire enough randomness before committing a wager or
free-spin transition, so a source failure cannot leave a partially selected or
charged outcome. Test the primitive, reseeding and failure boundaries, then
validate the real device and its audio/frame timing.

This is an integration requirement, not an implemented upgrade. v0.2.9 remains
installed. Stronger randomness would not recover the original weighted outcome
model or repair the provisional RTP differences in [the math audit](MATH_AUDIT.md).

## Development action boundary

The new `outcome_random::Words` interface supplies fallible raw words to every
outcome decision. `Game` exposes injected-word startup, spin, activate and tick
methods. `App` exposes fresh startup, physical large-button and tick methods
using the same provider. Rejection sampling propagates failures without a
fallback value. The public injected operations commit a draft only after all
draws succeed; provider consumption is never rewound. The provider's readiness
guard also rejects a latched failure before a bonus purchase can commit.

The deterministic APIs remain explicit replay paths, preserving existing
fixtures and recordings. They are still called by the current firmware; the
new interface alone does not generate cryptographic randomness.

The full host suite passes 458 tests across 70 executables. A subsequent focused
suite passes 12 current tests, covering failure at every consumed-word boundary
in paid/free spins, Showdown, VS and collection multiplier selection; complete
App rollback; startup; rejection scaling; bonus confirmation; and 200 completed
rounds comparing injected replay with the deterministic API. Forced fault grids
are diagnostic cases, not generated outcome evidence.

Separately, 400 complete paid transactions across Base and all three purchases
match an independently retained pre-refactor compiled library byte-for-byte in
31,787,919 bytes of financial, grid, RNG, duel, history and cue traces. The updated
library typechecks for Xtensa. This is neither a new firmware flash nor physical
entropy/DRBG qualification. [Checks](evidence/v0.2.10-outcome-rng/checks.json)

## Verified primitive import

The development branch now includes the minimal Mbed TLS 3.6.7 AES/CTR-DRBG
source set used by the pinned Phoenix project. Twenty-one imported upstream
C/header/license files match the official release tag byte-for-byte after
reversing the documented mechanical private-namespace/include changes. The
local configuration and prefix header have separate recorded hashes.
[Import provenance](../third_party/wanted_crypto/PROVENANCE.json)

The actual three C translation units pass upstream AES and CTR-DRBG
known-answer tests with address and undefined-behavior sanitizers enabled on
the host. `python3 tools/check_rng_primitives.py --sanitize` repeats the local
hash/primitive checks; add `--upstream` to repeat the HTTPS source comparison.
The checker uses temporary build products and does not change firmware.

This import is not yet connected to Rust or the device build. It establishes
primitive provenance and host test behavior, not hardware entropy quality,
native ABI behavior or outcome-service integration. The installed v0.2.9
implementation described above remains unchanged.
