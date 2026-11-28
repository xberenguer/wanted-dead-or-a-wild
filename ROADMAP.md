# Roadmap

The user authorized the exceptional first GitHub publication at **v0.2.5**, under the device-neutral repository `xberenguer/wanted-dead-or-a-wild`, private by default. Regular GitHub checkpoints follow at **v0.2.10, v0.2.20, v0.2.30 and every tenth patch thereafter**. [release/current.json](release/current.json) records the actual source, firmware, installation, checks and build state.

The next 25 versions below are the current work order, starting at v0.2.6. They are planned work, not completion claims. Source findings, dependencies and device results can split or move tasks between versions. **Performance work continues throughout**; the dedicated full-load optimization slot does not defer profiling or fixes. Development continues beyond v0.2.30 for as many substantive versions as the full-fidelity goal requires, without a fixed completion version or date. All evidenced screens and transitions remain in scope; unavailable server configuration stays explicit.

## Current checkpoint

The device runs **v0.2.9**, app SHA `a86c33172ffa8c239ca2a8cc49bb2327510e1884566ad881ccbaa155e871bf25`
(1,192,016 bytes) in existing OTA0, with full staged readback, two mapped boot
proofs and quiet1% fresh startup verified. Two actual paid-spin runs cover29
spins, including a natural VS duel and next paid spin without owner faults.
Both rolling captures preserve all942 checked green-title pixels.
See [device evidence](release/development-v0.2.9.json). The v0.2.8 recovery image
and its historical menu-focus evidence remain intact.

The published GitHub release remains **v0.2.5** until the scheduled v0.2.10
checkpoint. v0.2.9 connects retained VS holder lifetime and translated body/numeric
rendering to the native owner. The extended run averages35.56FPS for steady
partial transfers; its VS subset averages27.58FPS over126 intervals, below30FPS,
with77.649ms worst partial interval. Scene-entry/full transfers, optical/audio
acceptance and complete feature ownership remain open. [VS ownership](docs/VS_OWNERSHIP.md)

The corrected static Duel image is installed; its original four-second mascot loop, flicker/fades and complete entry choreography are unfinished. The genuine Train blue overlay still lacks its separate carriage/rails/fog/focus scene. Full ordinary wins, green paylines/countups, moving-object lifecycle/depth, other feature cinematics, lighting, audio synchronization and optical acceptance remain open. The historical corrected 25-glow Train sample averaged about **16.6 FPS**, below target. The final normal-mode instrumented Duel VS subset averaged about **28.23 FPS** over 254 intervals, with a 78.605 ms worst interval. The earlier 396abab sample (28.10 FPS over 380 intervals) remains historical; neither run measures heavy Train performance or establishes a minimum rate.

The measured [native math audit](docs/MATH_AUDIT.md) remains materially different from the original: Base 104.7073%, Train/Duel/Dead buys 14.3139%/56.5300%/202.0446%. Original weighted strips, probabilities and ordered server actions are unavailable. Visual/UI progress does not calibrate those probabilities.

## Next 25 updates

The entropy review identified another release requirement: adapt Phoenix's
qualified hardware entropy plus cryptographic action RNG to the Rust device
path, replacing outcome xorshift rather than merely reseeding it. Keep fixed
seeds confined to test/recording backends. The development firmware now connects
AES-256 CTR-DRBG, transactional action admission, source configuration readbacks
and the reviewed S3 reader interval. Native source/runtime qualification and
installation remain open; installed v0.2.9 is unchanged. [Audit](docs/RANDOMNESS.md)

Local progress: v0.2.6 preference work and v0.2.7 compaction are retained in the installed v0.2.8 runtime. v0.2.8 delivered visible menu focus and quiet startup; retained reel/VS ownership continues in v0.2.9. Original ordinary-win/countup wiring remains unfinished. Version allocations can move as evidence and hardware results require.

Original VS body, numeral motion and cue-routing scopes once allocated to v0.2.6–v0.2.8 were completed early in v0.2.4. That is historical work; these new slots cover remaining tasks rather than duplicate VS releases. Existing source proofs, installed assets and prototypes are starting points, not proof that a whole planned screen or transition is finished.

| Version | Planned work |
| --- | --- |
| v0.2.6 | Profile frame times and audit unnecessary gameplay/save writes under fresh-zero boot, preserving preference durability. |
| v0.2.7 | Improve memory/cache layout and asset loading within the measured device budget. |
| v0.2.8 | Delivered clearer menu/bonus-buy focus and1% quiet startup on the existing app slot. |
| v0.2.9 | Installed retained VS ownership and translated layers; actual natural VS→next paid spin passes. Full fast-stop motion/feature ownership and optical acceptance remain. |
| **v0.2.10** | **Connect source countups and original fonts; regular GitHub checkpoint.** |
| v0.2.11 | Implement the authentic original preloader and progress presentation. |
| v0.2.12 | Match the original startup splash/cards and quick continuation, retaining the requested device funding flow. |
| v0.2.13 | Animate the original Duel mascot; replace the current static-only presentation. |
| v0.2.14 | Complete Duel reveal, free-spin and result choreography with source audio timing. |
| v0.2.15 | Integrate persistent Train carriage/rails around the genuine blue feature scene. |
| v0.2.16 | Complete Train introduction and scene entry. |
| v0.2.17 | Complete Train gameplay/sticky presentation, exit and audio. |
| v0.2.18 | Implement the original Dead Man's Hand introduction. |
| v0.2.19 | Complete collection, respins, cards and counters presentation. |
| **v0.2.20** | **Complete Showdown transition/gameplay presentation; regular GitHub checkpoint.** |
| v0.2.21 | Complete feature totals/results and return-to-Base presentation while retaining continuous autoplay policy. |
| v0.2.22 | Implement original win tiers and their effects. |
| v0.2.23 | Complete music/SFX layers, ducking and timing; preserve quiet preferences and validate reference listening. |
| v0.2.24 | Match background lighting, anticipation and focus effects. |
| v0.2.25 | Improve menu/info/paytable/history presentation and round-device readability, with unavailable source details marked explicitly. |
| v0.2.26 | Extend the public-source math, payout and accounting audit. Never invent original probabilities or present a local retune as original math. |
| v0.2.27 | Run extended autoplay, control, fresh-reset and audio stress checks. |
| v0.2.28 | Optimize complete feature loads toward 30 FPS+ using device measurements; retain worst-interval and audio evidence. |
| v0.2.29 | Audit the full 54-surface inventory side by side against the reference, including transitions and remaining gaps. |
| **v0.2.30** | **Apply corrections and soak-test; publish the regular checkpoint with matching source, firmware, current gallery and recorded animation evidence.** |

## Every tenth-version GitHub checkpoint

Each regular checkpoint updates the matching source and release firmware, exact artifact hashes, validation record, changelog, guides and outstanding gaps. Refresh the facts, real device photos/captures and explanatory graphics so every demonstrated feature and its controls are explained. Include authentic recorded animation clips when available; static previews do not establish finished animation or timing.

Label original-reference material, host renders, native captures and forced diagnostic cases separately. A forced case can demonstrate rendering or controls without proving natural outcome frequency, ordinary gameplay performance or complete reference fidelity. Record whether a clip/capture comes from the released build, and keep older evidence historical. Use [RELEASE_PROCESS.md](RELEASE_PROCESS.md) for milestone evidence; the authoritative installed/release pointer remains [release/current.json](release/current.json).

## Completion rule

Change a task's status only when implemented behavior, relevant host checks, device observations and reference comparison are recorded. Preserve provenance and distinguish source proof, converted CPU pixels, SDK build/readback, physical display/audio and publication. Neither a GitHub checkpoint nor v0.2.30 completes the full-fidelity goal by itself.
