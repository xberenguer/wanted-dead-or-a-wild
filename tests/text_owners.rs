use wanted_round::{
    countup::Bounds,
    text_presentation::{
        Event, Input,
        owners::{Handle, OwnerEvent, Owners},
    },
    win_sequence::TextVariant,
};
fn input() -> Input {
    Input {
        amount: 2.,
        base_amount: None,
        multipliers: None,
    }
}
const VARIANTS: [TextVariant; 11] = {
    use TextVariant::*;
    [
        BaseManual,
        SuperLow,
        BaseAutoplayNormal,
        BaseAutoplayTurbo,
        TrainTurbo,
        TrainNormal,
        MultiplierNormal,
        MultiplierTurbo,
        IdleNormal,
        IdleTurbo,
        IdleSuper,
    ]
};
fn frame<const N: usize, const T: usize>(
    owners: &mut Owners<N, T>,
    dt: f64,
    events: &mut Vec<OwnerEvent>,
) {
    for variant in VARIANTS {
        owners.begin_registration_update(variant, dt).unwrap();
        while let Some(e) = owners.next_registration_event().unwrap() {
            if let OwnerEvent::Actor {
                handle,
                event: Event::GateReady,
            } = e
            {
                owners.end(handle).unwrap();
            }
            events.push(e);
        }
    }
    let mut after = 0;
    while let Some((handle, birth)) = owners.next_created_after(after) {
        after = birth;
        owners.begin_owner_update(handle, dt).unwrap();
        while let Some(e) = owners.next_owner_event().unwrap() {
            if let OwnerEvent::Actor { handle, event } = e {
                match event {
                    Event::Measure(_) => owners
                        .resolve_measurement(
                            handle,
                            Bounds {
                                amount_width: 0.14,
                                multiplier_width: 0.14,
                                signed_parent_scale_x: 1.,
                            },
                        )
                        .unwrap(),
                    Event::GateReady => owners.end(handle).unwrap(),
                    _ => {}
                }
            }
            events.push(e);
        }
    }
}
#[test]
fn duplicate_keys_end_old_owners_but_preserve_both_real_tails_and_delay_queues() {
    let mut arena = Box::<Owners<8, 16>>::new_uninit();
    let o = Owners::initialize(&mut arena).unwrap();
    let first = o.start(TextVariant::BaseManual, 7, input()).unwrap();
    let second = o.start(TextVariant::BaseManual, 7, input()).unwrap();
    assert_ne!(first, second);
    assert_eq!(o.lookup(TextVariant::BaseManual, 7), Some(second));
    assert!(o.snapshot(first).is_none());
    let mut events = Vec::new();
    let mut all = Vec::new();
    for _ in 0..100 {
        frame(o, 0.016, &mut events);
        all.append(&mut events);
    }
    let created: Vec<_> = all
        .iter()
        .filter_map(|e| {
            if let OwnerEvent::Created { handle, .. } = e {
                Some(*handle)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(created, vec![first, second]);
    for handle in [first, second] {
        assert!(all.contains(&OwnerEvent::Actor {
            handle,
            event: Event::Removed
        }));
    }
    assert!(!all.contains(&OwnerEvent::Actor {
        handle: first,
        event: Event::GateReady
    }));
    assert_eq!(o.occupied(), 0);
    assert!(o.usable());
}
#[test]
fn child_birth_order_follows_delay_callbacks_not_request_or_slot_order() {
    let mut arena = Box::<Owners<8, 16>>::new_uninit();
    let o = Owners::initialize(&mut arena).unwrap();
    let slow = o.start(TextVariant::TrainNormal, 1, input()).unwrap();
    let fast = o.start(TextVariant::BaseManual, 2, input()).unwrap();
    let mut events = Vec::new();
    frame(o, 0.04, &mut events);
    assert!(o.snapshot(slow).is_none());
    assert!(o.snapshot(fast).is_some());
    assert_eq!(o.next_created_after(0), Some((fast, 1)));
    frame(o, 0.04, &mut events);
    assert_eq!(o.next_created_after(1), Some((slow, 2)));
}
#[test]
fn old_native_handles_cannot_end_a_reused_text_slot_and_capacity_does_not_end_old_lookup() {
    let mut arena = Box::<Owners<1, 2>>::new_uninit();
    let o = Owners::initialize(&mut arena).unwrap();
    let old = o.start(TextVariant::BaseManual, 1, input()).unwrap();
    assert!(o.start(TextVariant::BaseManual, 1, input()).is_err());
    assert_eq!(o.lookup(TextVariant::BaseManual, 1), Some(old));
    let mut events = Vec::new();
    for _ in 0..100 {
        frame(o, 0.016, &mut events)
    }
    assert_eq!(o.occupied(), 0);
    let new = o.start(TextVariant::BaseManual, 2, input()).unwrap();
    assert_ne!(old, new);
    assert!(o.end(old).is_err());
    assert_eq!(o.lookup(TextVariant::BaseManual, 2), Some(new));
    assert!(o.usable());
}
#[test]
fn owner_update_does_not_allow_overlapping_registration_traversals() {
    let mut arena = Box::<Owners<8, 16>>::new_uninit();
    let o = Owners::initialize(&mut arena).unwrap();
    let h = o.start(TextVariant::BaseManual, 1, input()).unwrap();
    o.begin_registration_update(TextVariant::BaseManual, 0.016)
        .unwrap();
    assert!(
        o.begin_registration_update(TextVariant::SuperLow, 0.016)
            .is_err()
    );
    while o.next_registration_event().unwrap().is_some() {}
    o.begin_owner_update(h, 0.016).unwrap();
    assert!(
        o.begin_registration_update(TextVariant::SuperLow, 0.016)
            .is_err()
    );
    while let Some(e) = o.next_owner_event().unwrap() {
        if let OwnerEvent::Actor {
            handle,
            event: Event::Measure(_),
        } = e
        {
            o.resolve_measurement(
                handle,
                Bounds {
                    amount_width: 0.14,
                    multiplier_width: 0.14,
                    signed_parent_scale_x: 1.,
                },
            )
            .unwrap()
        }
    }
    assert!(o.usable());
}
const _: usize = core::mem::size_of::<Handle>();

#[test]
fn shared_registration_queues_match_original_live_array_callbacks_and_null_triggers() {
    let data = include_bytes!("fixtures/text_presentation/registration-source.bin");
    assert_eq!(&data[..8], b"WTRG\x01\0\0\0");
    let mut at = 9;
    for case in 0..data[8] {
        let count = usize::from(data[at]);
        let dn = usize::from(data[at + 1]);
        let frames = data[at + 2];
        at += 3;
        let mut arena = Box::<Owners<32, 64>>::new_uninit();
        let o = Owners::initialize(&mut arena).unwrap();
        let mut handles = Vec::new();
        for _ in 0..count {
            let variant = VARIANTS[usize::from(data[at])];
            let key = u64::from(data[at + 1]);
            at += 2;
            handles.push(o.start(variant, key, input()).unwrap());
        }
        let deltas = (0..dn)
            .map(|_| {
                let dt = f64::from_le_bytes(data[at..at + 8].try_into().unwrap());
                at += 8;
                dt
            })
            .collect::<Vec<_>>();
        for frame in 0..usize::from(frames) {
            let ne = usize::from(data[at]);
            let live = usize::from(data[at + 1]);
            at += 2;
            let expected = data[at..at + ne * 2]
                .chunks_exact(2)
                .map(|v| [v[0], v[1]])
                .collect::<Vec<_>>();
            at += ne * 2;
            let mut actual = Vec::new();
            for variant in VARIANTS {
                o.begin_registration_update(variant, deltas[frame % dn])
                    .unwrap();
                while let Some(e) = o.next_registration_event().unwrap() {
                    match e {
                        OwnerEvent::Created { handle, .. } => actual
                            .push([0, handles.iter().position(|h| *h == handle).unwrap() as u8]),
                        OwnerEvent::Actor {
                            handle,
                            event: Event::GateReady,
                        } => {
                            actual.push([
                                1,
                                handles.iter().position(|h| *h == handle).unwrap() as u8,
                            ]);
                            o.end(handle).unwrap();
                        }
                        _ => panic!(
                            "a gd registration update cannot traverse its child entity subtree"
                        ),
                    }
                }
            }
            assert_eq!(
                actual, expected,
                "case{case} frame{frame}: callback chronology"
            );
            assert_eq!(
                o.pending_timers(),
                live,
                "case{case} frame{frame}: scheduled source futures"
            );
        }
    }
    assert_eq!(at, data.len());
}

#[test]
fn in_place_initialization_keeps_surrounding_memory_and_mapped_end_targets() {
    use core::mem::MaybeUninit;
    #[repr(C)]
    struct Guard {
        before: [u8; 64],
        arena: MaybeUninit<Owners<32, 64>>,
        after: [u8; 64],
    }
    let mut storage = Box::<Guard>::new_uninit();
    let p = storage.as_mut_ptr();
    unsafe {
        core::ptr::addr_of_mut!((*p).before).write([0xa7; 64]);
        core::ptr::addr_of_mut!((*p).after).write([0x5c; 64]);
        let owners = Owners::initialize(&mut *core::ptr::addr_of_mut!((*p).arena)).unwrap();
        assert_eq!(owners.occupied(), 0);
        assert_eq!(owners.pending_timers(), 0);
        let first = owners.start(TextVariant::BaseManual, 7, input()).unwrap();
        let second = owners.start(TextVariant::BaseManual, 7, input()).unwrap();
        assert_ne!(first, second);
        assert_eq!(
            owners.end_key(TextVariant::BaseManual, 7).unwrap(),
            Some(second)
        );
        assert_eq!(owners.end_key(TextVariant::BaseManual, 7).unwrap(), None);
        assert_eq!(*core::ptr::addr_of!((*p).before), [0xa7; 64]);
        assert_eq!(*core::ptr::addr_of!((*p).after), [0x5c; 64]);
    }
}
