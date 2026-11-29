# Randomness and reproducible recordings

## Current installed v0.2.18

Normal device v0.2.18 uses the Mbed TLS AES-256 CTR-DRBG outcome service, not
the deterministic host recording seed. The offline SAR ADC noise source is kept
active and its configuration checked around rate-limited captures. The service
collects 48 hardware bytes initially and requests fresh 48-byte captures before
outcome-producing actions or a feature-purchase debit. Bounded draws use
rejection sampling. Source/generator faults stop outcome actions atomically;
there is no timer, fixed-seed or replay fallback.

Current source fingerprints for the crypto bridge, imported primitive, HAL and
entropy/controller code match the retained installed-image receipt. Its latest
fresh native boot passed primitive self-tests with no RNG fault and diagnostics
disabled. [Current build fingerprints](../release/wanted-waveshare-v0.2.18.build.json) ·
[Current native attempt, incomplete](evidence/v0.2.18-menu-results/interrupted-native-attempt/checks.json) ·
[Historical source/entropy audit](evidence/v0.2.14-rtp-entropy-status/checks.json).

This follows the active-noise-source/DRBG design described by
[Espressif](https://docs.espressif.com/projects/esp-idf/en/stable/esp32s3/api-reference/system/random.html)
and [Mbed TLS prediction resistance](https://mbed-tls.readthedocs.io/en/latest/kb/how-to/add-a-random-generator/).
A capture of 48 bytes is not an independently measured 384-bit entropy claim.
Physical min-entropy, comprehensive source health qualification and independent
gaming certification remain unproved. Known-answer tests verify the primitive,
not the randomness of the analog source. Stronger randomness also does not
recover the original outcome probabilities.

The currently installed payout model retains the v0.2.12 rebalance:
[115-million-paid-round results](MATH_BALANCE.md), estimated 96.30–97.27% by policy.
The following older sections retain the implementation and acceptance history.

The README GIFs are deterministic host recordings. Their documented seed
`0x20261127`, public input sequence and frame timing allow the same recording
to be reproduced. The seed was chosen to demonstrate features; these clips are
not statistical samples of typical play. `animations.json` records capture,
encoding and provenance facts. The recorder README explains how to regenerate
them. Neither file configures the physical device's seed.

## Historical v0.2.9 implementation

The earlier v0.2.9 code read two words from `esp_hal::rng::Rng` at boot and
combines them into a 64-bit seed. `Game::random` subsequently uses xorshift64*
with rejection sampling. Cosmetic winner-side choices have a separate state.

Rejection sampling removes modulo scaling bias; xorshift64* is not a
cryptographic generator. There is no per-action entropy refresh. That historical
application did not explicitly acquire `TrngSource`/SAR ADC entropy or enable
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
collects 48 hardware bytes and seeds Mbed TLS AES-256 CTR-DRBG. Prediction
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

The installed QA2 upgrade and its bounded native evidence are described below. Stronger randomness would not recover the original weighted outcome
model or repair payout probabilities. The [historical audit](MATH_AUDIT.md) measured the earlier unbalanced weights; [development v0.2.12 balance results](MATH_BALANCE.md) describe the separately rebalanced local model.

## Development action boundary

The new `outcome_random::Words` interface supplies fallible raw words to every
outcome decision. `Game` exposes injected-word startup, spin, activate and tick
methods. `App` exposes fresh startup, physical large-button and tick methods
using the same provider. Rejection sampling propagates failures without a
fallback value. The public injected operations commit a draft only after all
draws succeed; provider consumption is never rewound. The provider's readiness
guard also rejects a latched failure before a bonus purchase can commit.

The deterministic APIs remain explicit replay paths, preserving existing
fixtures and recordings. Historical v0.2.9 called them. Installed QA2 injects the cryptographic service described below.

At the earlier action-boundary checkpoint, the full host suite passed 458 tests
across 70 executables. A subsequent focused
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

The import is connected to Rust and the development device build. Import/host
checks do not establish hardware entropy quality or native execution behavior.
The historical v0.2.9 implementation above is retained as prior evidence.

## Connected development service

`crypto_outcomes::Service` uses the actual private Mbed TLS AES-256 CTR-DRBG,
not crypto-seeded xorshift. Its separately borrowed, aligned context and entropy
slot stay stationary while the service handle moves. C assertions bind the
context size/alignment, AES-256 key size, 48-byte entropy setting and request
limit. The build includes the C sources, configuration, bridge and build script
in artifact fingerprints.

Initial seeding uses 48 entropy bytes, public Wanted-specific personalization
and no separate nonce; 48 bytes meet the primitive's 1.5-times-256-bit seeding
requirement. Prediction resistance requests 48 fresh bytes before each action
that draws outcomes. A feature confirmation explicitly prepares/reseeds before
its debit even though the purchase itself draws no symbol. Ordinary no-draw
ticks and navigation do not reseed. Each action has at most 1,024 bytes / 256
words. Consumed bytes are wiped; unused bytes are discarded and wiped on drop.
Exhaustion, callback/source faults or reentry latch failure with no refill,
fixed seed, timing seed or replay fallback. Context/reservoir storage is wiped
on faults/drop; retained entropy comparison bytes are wiped on faults/slot drop.
An obvious repeated-word/block fuse is not a physical entropy assessment.

The device-facing controller uses injected App/Game APIs for startup, physical
and USB input, autoplay, purchases and timed outcome changes. Failed actions
preserve financial/game state, stop autoplay and show an RNG error. The initial
failure UI starts unfunded without generating substitute symbols. Volume,
mute/display settings, rules and history remain accessible through a guarded
no-outcome UI path. Forced USB outcome/load cases require the explicit
`diagnostics` firmware feature; they are absent from the default device build.
That feature also enables USB `F` to arm a one-way simulated source failure for
native fault-path QA. It does not alter entropy hardware or export entropy;
reset clears it. This diagnostic is not physical entropy-quality evidence.

### S3 platform review

The native source holds both ADC tokens exclusively and keeps the offline SAR
source alive, with the TRNG reader dropped before its source. No RF/ADC consumer
may be added without reviewing this ownership. Configuration is read back before
and after each capture. The pinned HAL differed from Espressif's S3 reference:
it used timer target 3 rather than 70, different analog-source bits, and metadata
with only 16 APB cycles between RNG words. The S3 patch now uses timer target 70,
the reference analog selection, released SAR reset, cleared forced start, and
the S3-specific 1,778-cycle reader minimum. A 100µs startup settling delay precedes
initial capture. [Platform review](../firmware/hal-patch/WANTED_RNG_REVIEW.md)

These are vendor-reference configuration/ownership checks, not independent
physical min-entropy measurement, native acceptance or certification. Native
boot/source checks have now passed on QA2 as described below; broader frame/audio
timing and physical entropy assessment remain open. The earlier compiler-only
candidate retained its old manifest version; the installed QA2 is separately
versioned and is not the final v0.2.10 release.

At service checkpoint `57af1d9`, the host suite passed **476 tests across 70 executables**
(plus an empty doc-test run), with no failures or ignored tests. Seventeen service/controller
tests include upstream primitive known-answer tests, 100 completed synthetic
crypto-backed rounds across all four modes, fault atomicity, reseeding,
bounded-buffer exhaustion, zeroization, moved handles and accessible quiet
settings. The existing 12 word-boundary tests also pass. The retained pre-change
400-round replay trace still matches all 31,787,919 bytes. The C bridge and
primitive checks pass with address/undefined-behavior sanitizers; 12 artifact
boundary tests pass. The default native image links and converts successfully;
the explicit diagnostic feature typechecks. Native execution was pending at that
checkpoint; the later native checks below supply bounded execution evidence.
[Exact checks, source binding and candidate hashes](evidence/v0.2.10-crypto-service/checks.json)

## Historical QA2 native checks

The earlier OTA0 QA image was **0.2.10-qa.2**, SHA256
`7f99ded2617323b0113957fbe7301561ccb6aec6477b5a4cb680b20dc22de1de`.
The full staged envelope matches byte-for-byte; two fresh reset proofs identify
its actual mapped slot/ELF. Complete protected spans match calibrated native
MD5 against prior raw/SHA256-verified backups; this is not a fresh whole-flash
SHA256 read. Selector, assets and host journal were not programmed.

Actual target AES/CTR-DRBG known-answer tests pass in429,399/429,400µs across
two recorded QA boots. Boot seeding plus initial symbols consume two entropy
captures; the real paid spin increases that to three. UI digit changes and
Insert do not consume outcome entropy. No source-configuration or generator
fault is reported in ordinary play. The retained SAR source/readback/rate path
is the actual compiled implementation; these checks are not an independent
physical min-entropy measurement.

An explicitly labelled USB diagnostic then simulates source unavailability.
The next paid-spin attempt preserves credits, mode, phase, remaining count and
win value. The controller stops play and keeps volume accessible;1%→0%→1%
works during the fault. Reset clears the diagnostic request, reseeds normally
and starts at zero credits with healthy RNG and retained quiet preferences.
No entropy bytes, keys or generator state are exported. The app's diagnostic
feature is disabled in the later normal build described below.
[Native source/fault/credit checks](evidence/v0.2.10-credit-direct/native-checks.json)

The complete QA2 source suite passes477 tests across70 executables, with no
failed/ignored tests. The first-press change updates the public funding sequences
to five increments for$5,000; existing financial test baselines remain unchanged.
[Historical v0.2.10 host checks](evidence/v0.2.10-credit-direct/host-checks.json)

## Historical normal v0.2.10 acceptance

At that checkpoint the normal image was1,220,016 bytes, SHA256
`f3279996e21a3e4ce8970b0ea80168a9cc82272685d385f8901e3e070527877d`.
It enables the primitive self-test by default and disables forced-outcome/fault
diagnostics. Full app-envelope readback and two fresh mapped boot proofs pass.
The later native check confirms target known-answer preflight, actual paid-spin
use of the cryptographic service, and ignored diagnostic commands without game
or entropy-counter changes. The complete source suite passes478 host tests
across70 executables. Physical entropy qualification, certification and original
probability-model parity remain unproven. The simulated failure evidence above
belongs to QA2, where the diagnostic was deliberately enabled.
[Historical v0.2.10 source/build/native record](../release/development-v0.2.10.json)
