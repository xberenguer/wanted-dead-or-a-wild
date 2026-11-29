# v0.2.17 — development checkpoint

Offline Rust play-money port for the Waveshare ESP32-S3-Touch-AMOLED-1.75C. User-requested checkpoint before a development pause; full fidelity remains unfinished.

- Original loading artwork during real asset copy and original three-card overview; one tap to zero-credit reels, separate four-leading-zero credit entry.
- Readable money fields, original autoplay/stop icon beside WIN, corner Menu version and clearer buy-card focus.
- Large-up/small-down volume:1% steps through 10%, then 10%; 10% factory default with saved mute/levels retained.
- All three feature buys and infinite autoplay through intros, free spins, Showdown/results and next paid Base spin. Original additional symbol assets and source component work included.
- Main README consolidates current controls, features, RTP and gaps; 13 fresh native framebuffer captures and four fresh silent host GIFs (73seconds), with hashes/actions/timings retained.
- Original-source renderer APIs and scoped correctness/performance research are included as source work **outside live Game**. No new gameplay-FPS claim.

## Validation

680 Rust tests across 119 executables,40 standalone firmware tests and 27 source/crypto/math/tool steps pass. Existing dead-code warnings remain. Complete programmed-envelope readback, 12 protected spans before/after and two fresh mapped-app/ELF nonce proofs pass; zero selector/asset writes. Native public-button checks cover startup, credits, Menu, volume directions, cards and autoplay icon parity. All three real simulated purchases finish into paid Base play with infinite auto retained, zero reported reel-owner faults and no audio underruns. Final device:Game, zero credits, auto off, 10%, sound on/music off.

The unchanged local model’s 115-million-transaction host audit estimates 97.2698% Base, 96.3030% Train, 96.6962% Duel and 96.7241% Dead returns. These are local estimates, not original server odds, on-device long-run measurements or certification.

## Installation and limits

`wanted-waveshare-v0.2.17.bin` is 1,912,432 bytes, SHA256 `3acaab7c6521ef63967810d2be123cebd4e238863ead8918af404459d8870db0`. Normal features:default primitive self-test on, forced diagnostics off. Production source `44e33a923c807c9db5f929f2231293c443917958`; exact compiler inputs in the build receipt. Later media/publication commits are separately recorded.

App-only for the existing prepared 32 MB layout, enlarged OTA0 at `0x200000` and asset banks listed in current.json. **Not a clean-device installer**; does not fit the old OTA1 slot. Do not erase the whole chip. Generic local wanted-waveshare.bin is historical recovery.

Full source-timed Game/scene integration, complete win/bonus/scenery/audio presentation, remaining texture/UV cases, sustained30 FPS and optical/physical acceptance remain open. See the main README and docs/HANDOFF.md. Resume publication cadence at 0.2.20 and every tenth patch unless separately requested.
