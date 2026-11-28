//! setGrid(currentGrid) ownership contract independently observed in
//! fixtures/feature_reelset/probe.cjs, not a new registry seeded from a result.
use retained::{Provenance, Registration, Retained};
use wanted_round::reel_producer::*;
fn regs() -> [Registration; 17] {
    core::array::from_fn(|i| Registration {
        kind: i as u8,
        preallocate: 5,
    })
}
fn grid() -> Grid {
    core::array::from_fn(|r| core::array::from_fn(|c| 1 + ((r * 5 + c) % 3) as u8))
}
#[derive(Default)]
struct RebindLog {
    eager: Vec<retained::Handle>,
    blur: Vec<retained::Handle>,
}
impl<const N: usize, const K: usize> Hooks<N, K> for RebindLog {
    fn at(&mut self, e: Boundary, m: &mut Retained<N, K>) -> Result<(), Error> {
        match e {
            Boundary::Eager(h) => {
                assert!(!m.state(h)?.pose.attached);
                assert!(self.blur.is_empty());
                self.eager.push(h);
            }
            Boundary::ResetBlur(h) => {
                assert_eq!(self.eager.len(), 25);
                assert!(m.state(h)?.pose.attached);
                self.blur.push(h);
            }
            _ => panic!(
                "source same-grid rebind cannot allocate, cancel or reset an animator: {e:?}"
            ),
        }
        Ok(())
    }
}
#[test]
fn source_same_grid_rebind_preserves_holders_active_references_uids_and_stencil() {
    let mut storage = Box::<Retained<256, 17>>::new_uninit();
    let m = Retained::initialize(
        &mut storage,
        &regs(),
        Provenance::NativePolicy { sha256: [8; 32] },
    )
    .unwrap();
    let mut p = Producer::new(Config::wanted_backings()).unwrap();
    p.seed(m, grid(), &mut NoHooks).unwrap();
    let bindings = m.freeze_visible();
    for i in [23, 0, 12] {
        p.activate(m, bindings.cells[i].unwrap(), false, &mut NoHooks)
            .unwrap();
    }
    let before = bindings.cells.map(|h| m.state(h.unwrap()).unwrap());
    let active = m.identity().active_count();
    let mut log = RebindLog::default();
    for _ in 0..2 {
        log.eager.clear();
        log.blur.clear();
        p.rebind_current(m, grid(), &mut log).unwrap();
        assert_eq!(m.freeze_visible(), bindings);
        let expected: Vec<_> = bindings.cells.into_iter().flatten().collect();
        assert_eq!(log.eager, expected, "source sort visits row-major holders");
        assert_eq!(
            log.blur, expected,
            "blur reset follows positioning of all holders"
        );
        for (i, old) in before.iter().enumerate() {
            let new = m.state(bindings.cells[i].unwrap()).unwrap();
            assert_eq!(new.object, old.object);
            assert_eq!(new.kind, old.kind);
            assert_eq!(new.uid_rank, old.uid_rank);
            assert_eq!(new.references, old.references);
            assert_eq!(new.in_pool, old.in_pool);
            assert_eq!(new.flags, old.flags);
            assert_eq!(new.stenciled, old.stenciled);
            assert!(new.pose.attached);
            assert!(new.pose.visible);
            assert_eq!(new.pose.x, old.pose.x);
            assert_eq!(new.pose.y, old.pose.y);
        }
        assert_eq!(m.identity().active_count(), active);
        assert_eq!(
            p.completed_token(),
            None,
            "scene event cannot fabricate a completed spin"
        );
    }
}
#[test]
fn mismatch_refuses_before_mutation_and_callback_failure_latches() {
    for mismatch in [true, false] {
        let mut storage = Box::<Retained<256, 17>>::new_uninit();
        let m = Retained::initialize(
            &mut storage,
            &regs(),
            Provenance::NativePolicy { sha256: [8; 32] },
        )
        .unwrap();
        let mut p = Producer::new(Config::wanted_backings()).unwrap();
        p.seed(m, grid(), &mut NoHooks).unwrap();
        let before = m.freeze_visible();
        let mut changed = grid();
        if mismatch {
            changed[4][4] = 16;
        }
        struct Failure {
            calls: usize,
            fail: bool,
        }
        impl<const N: usize, const K: usize> Hooks<N, K> for Failure {
            fn at(&mut self, e: Boundary, _: &mut Retained<N, K>) -> Result<(), Error> {
                self.calls += 1;
                if self.fail && self.calls == 28 {
                    assert!(matches!(e, Boundary::ResetBlur(_)));
                    return Err(Error::Callback);
                }
                Ok(())
            }
        }
        let mut hooks = Failure {
            calls: 0,
            fail: !mismatch,
        };
        assert_eq!(
            p.rebind_current(m, changed, &mut hooks),
            Err(if mismatch {
                Error::FinalMismatch
            } else {
                Error::Callback
            })
        );
        assert!(p.faulted());
        assert_eq!(m.freeze_visible(), before);
        if mismatch {
            assert_eq!(hooks.calls, 0);
        }
        assert_eq!(p.rebind_current(m, grid(), &mut NoHooks), Err(Error::State));
    }
}
