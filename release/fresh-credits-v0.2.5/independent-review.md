# Read-only fresh-zero/credits review

**No blocking correctness finding within the audited scope.** No production edits, hardware use or duplicate Cargo run were made. The parent/panel agent owns implementation tests and device validation; this review does not add a device/performance claim. Source hashes and independent bounds are frozen in `proof.json`.

Reviewed `src/app.rs`, `credits.rs`, the credit/startup block of `render.rs`, save interactions, physical-button dispatch and native render gating.

- `App::fresh_boot` starts a new unfunded Base/Ready game and Startup screen. It copies settings only; previous credits, history, pending/active bonus, sticky state and active autoplay do not survive. Saved1% volume remains1%; the parent-owned native path retains its boot quiet cap.
- `open_credits` admits only settled Base/Ready with no pending feature/remaining spins and stops autoplay. It resets a transient editor and remembers the cancel destination.
- Insert admission uses checked addition and the external-funding limit before one balance mutation. A failed admission leaves the editor open without a partial addition. The screen-dispatch match consumes the insertion event; returning to Game cannot also call spin. The existing physical release state machine emits one tap/hold, and tests cover that dispatch chain.
- The editor's amount/focus are private and remain bounded. Nine decimal digits cannot overflowu32; its formatted amount fits16bytes. Maximum editable amount `$9,999,999.99` advances206px with the32px display conversion, inside the306px card. Maximum externally funded balance `$10,000,000,000,000.00` advances174px at the16px balance face. Independent amount-word group bounds give maximum110characters in the128byte buffer.
- All credit drawing uses bounded framebuffer rectangles; a final round mask clears outside-glass pixels. The longest amount/focus stays within its card. Rendering introduces no heap allocation; text scratch buffers are bounded. Actual target stack high-water is not measured here.
- Native render selection full-renders Startup/Credits. VS composition is gated to `Screen::Game`, preventing a retained completed-duel overlay from being painted over the credit page. FramePool/raw-buffer ownership is unchanged by the credit screen.
- Draft/screen are not persisted. The requested fresh-zero boot policy supersedes historical credit-resume behavior; ignoring a saved gameplay balance is intentional.

## Funding-cap provenance

The1e15minor-unit value is explicitly the reused Phoenix **external play-money funding** cap, not Wanted server/RTP/payout mathematics. Verified pinned source: [phoenix_engine.h at6de826e,line78](https://github.com/xberenguer/phoenix-link-confucius-say/blob/6de826e4421e2371b6180d7154537bad46bef0fe/firmware/src/phoenix_engine.h#L78), with `addCredits` checks at676–680. Earned awards are not clamped by the new helper; it bounds additions only.

The existing genuine preloader prototype remains pending and separate. This local voucher/startup card is the user-authorized offline funding adaptation, not a claim that a casino payment form has been copied.
