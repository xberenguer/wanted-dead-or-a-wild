# v0.2.17 checkpoint evidence

Normal firmware is 1,912,432 bytes, SHA256 `3acaab7c6521ef63967810d2be123cebd4e238863ead8918af404459d8870db0`. The [build receipt](../../../release/wanted-waveshare-v0.2.17.build.json) fingerprints the production source and assets; [current.json](../../../release/current.json) identifies the matching source revision. Forced diagnostics are disabled; the primitive self-test remains enabled.

[Install](install.json) records complete programmed-envelope readback, twelve protected spans before/after, zero selector/asset writes and two fresh mapped-app/ELF nonce proofs. Protected-region checks use calibrated native MD5 against retained SHA256-verified snapshots, not a fresh whole-chip SHA256.

[680 host tests/119 executables](host-checks.json), [40 standalone module tests](standalone-checks.json), [compare-only original fixtures, crypto sanitizers and unchanged math admission](source-checks.json) pass. The WIN-only regression used stale pre-v16 bounds and was corrected to the current field; production behavior was unchanged. Existing dead-code warnings remain. All current executables and the exact normal binary/ELF were privately archived before cache cleanup.

[Native UI checks](native-checks.json) exercise original overview, zero-credit reels, separate four-digit editor, first increment, single insertion, Menu corner version, large-up/small-down volume, all three buy-card selections and infinite-auto icons in Base and Duel. The complete overview and both 672-pixel icon regions match the unchanged host references. Final UI reboot is zero-credit Game with 10% sound on/music off. Raw frames and CRC/SHA-verified native serial logs are retained here; [PNG provenance](../../media/manifest.json) identifies exact bit-replication conversion.

[Full native bonus continuation](bonus-checks.json) uses genuine public UI purchases, fresh cryptographic outcomes and infinite autoplay through Train, Duel and Dead/Showdown into the next paid Base spin. Temporary quiet QA uses 1% and restores the original 10% before fresh-zero reels handoff. Its cadence statistics cover only partial same-mode transfers; they are not optical, minimum or sustained 30 FPS measurements.

Four fresh [host GIFs](../../media/animations.json) show 73 seconds of continuous deterministic gameplay. They use the actual engine/native adapters at a 30 FPS source clock with documented funding and debits, 352×352 downscaling and a 255-color palette. They are silent, do not measure physical FPS and do not establish original odds.

Original-source GPU/scene APIs remain outside live Game. Complete scene ownership, moving animation fidelity, remaining cinematics/scenery/audio, other texture formats and sustained 30 FPS remain unfinished. [Resume handoff](../../HANDOFF.md).
