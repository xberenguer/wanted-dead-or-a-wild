# Integrated v0.2.6 persistence review

No blockers found in the actual local production diff. Reviewed src/preferences.rs, firmware Store/main, module export and17 portable tests on development/v0.2.6. No production files were edited, and no Cargo/SDK/hardware check was duplicated. Root owns build/test/device evidence.

The gate is initialized immediately after the existing boot volume cap and before button/USB input, using the validated saved App as its acknowledged baseline. Fresh-zero gameplay and quiet preferences remain the unchanged App policy. Main admits work on dirty OR retry_due, so an idle menu can retry. It snapshots latest desired preferences and retains uncertainty after a failed I/O, even when the user reverts.

Production Store is byte-identical to the independently reviewed uncertainty-aware work candidate. Its raw-equality no-op is disabled after failure; only a successful real write clears uncertainty. The original slot scan, sequence,512-byte codec,1024-byte program, CRCs, erase addresses and rotation remain unchanged. Store::new still fully validates legacy records; no unchecked preference salvage path is introduced.

Only a separate canonical zero-game App reaches Store.update; the live App is unchanged. Panel jobs still drain before flash writes, with audio pumps around the same synchronous operation and the same exclusive RefCell flash borrow. There is no bank/header/table/partition change. The old live-game serialization gate is entirely removed. USB C now describes acknowledged preferences and pending retry rather than an obsolete visual checkpoint.

All17 production persistence tests import the real production Store, with no private work fixture dependency. They retain the important failure-prefix/revert, per-setting, old/current-stake, fresh-zero/no-auto, quiet/high boot, gameplay/no-write and journal-rotation cases. The legacy codec and App source hashes still match v0.2.5. git diff --check passes. Prior work-prototype test passes are not presented as a new production test/SDK/native result.

See integrated-v026.json for exact reviewed source hashes and contracts. No installed v0.2.6, physical FPS or native fault-injection claim is made.
