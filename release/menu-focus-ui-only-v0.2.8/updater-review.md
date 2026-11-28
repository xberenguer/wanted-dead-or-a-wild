# App-only updater final review

PASS within read-only scope; no remaining source blocker found. Final freeze is `c7112ff40c08ff575c604b24032204c11b380788fa22264c3e910f35d92e15ed`. All three frozen files match, the18-file migration guard remains unchanged, and all477 adopted production source fingerprints match the exact cap1 build receipt. Candidate72c2f5da… is1,111,040bytes and fits the old slot.

The updater writes only the full0xef0000/0x110000 envelope. It backs up complete old bytes, merges the new candidate with the retained unused tail, and durably records the immutable transaction before programming. The bounded writer verifies MAC/security, creates a stub on the same locked descriptor, switches to921600baud, hashes the entire actual current envelope, then performs one compressed fixed-range write with that existing stub. No journal, selector, partition, eFuse or arbitrary-address write route exists.

Forward acceptance requires full merged-envelope readback, protected table/selector/header comparisons and unchanged security. The review's one acceptance gap was fixed: after rollback, all protected bytes and security are now rechecked before restored_previous is set. Restore-side protected/security fault cases exercise that condition. Close and final-result persistence failure clear installed; native_ready_verified remains false until separate nativeQA.

The journal is backed up and sampled after installation, but never host-written or restored. The legitimate new native startup may append quiet preferences. The owner reports five essential injected cases and default dry-run passing; the reviewer read these cases without rerunning them. No serial, device, build, tests or production changes were performed by the reviewer.

no_reset is a command policy, not proof of uninterrupted halt across USB sessions. Rollback deliberately requests no native boot; physical oldv7 halt still requires root observation. No actual installation, full32MiB payload comparison, native startup, FPS, audio or optical acceptance is claimed here. Detailed hashes/scope are in `REPORT.json`.
