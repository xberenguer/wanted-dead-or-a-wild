# Host preview harness

The archived private harness is copied with only repository-relative dependency/asset paths rebased to this location. It uses the current Rust engine, not an independent original-game renderer. Run from the repository root with a stopped, disposable Cargo target directory:

```sh
CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/tmp/wanted-preview cargo +stable run --locked --release --manifest-path docs/evidence/v0.2.18-menu-results/host-preview-source/Cargo.toml -- /tmp/wanted-preview-frames
```

The seed is0x20261127, stake$2, starting simulated balance$5,000, with real feature-purchase debits. This uses App::new, not the device fresh-zero entry workflow. The trace records actual generated spin counts and settled returns. The separate --reference MODE TOTAL_MINOR SPIN_COUNT OUTPUT.rgb565 option supplies observed native display values to the same renderer; it does not establish original GPU parity.
