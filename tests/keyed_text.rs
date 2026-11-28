use wanted_round::{
    text_presentation::{
        Event, Input,
        fit::Bounds,
        keyed::KeyedLayer,
        layer::Layer,
        owners::OwnerEvent,
        resources::{Money, matrix::Affine},
    },
    win_key::Key,
    win_sequence::TextVariant,
};
const MONEY: Money<'static> = Money {
    decimal_digits: 2,
    decimal_separator: Some("."),
    thousand_separator: None,
};
const CAMERA: Bounds = Bounds {
    min: [-2., -2., -10.],
    max: [2., 2., 10.],
};
const INPUT: Input = Input {
    amount: 1.,
    base_amount: None,
    multipliers: None,
};
const VARIANT: TextVariant = TextVariant::BaseManual;
fn key(m: Option<&[u16]>) -> Key<192> {
    Key::native(Some(3), 31, 5, 100, m, None, Some(&[])).unwrap()
}

#[test]
fn same_key_replacement_keeps_leases_through_removed_callbacks_and_resource_teardown() {
    let mut a = Box::<KeyedLayer<4, 8, 4, 192>>::new_uninit();
    let layer = KeyedLayer::initialize(&mut a).unwrap();
    let key = key(None);
    let external = layer.lease_key(&key).unwrap();
    let id = external.id();
    let first = layer.start(VARIANT, &key, INPUT, [0.; 3]).unwrap();
    let second = layer.start(VARIANT, &key, INPUT, [0.; 3]).unwrap();
    assert_ne!(first, second);
    assert_eq!(layer.key_id(first), Some(id));
    assert_eq!(layer.key_id(second), Some(id));
    assert_eq!(layer.key_leases(id).unwrap(), 3);
    assert_eq!(layer.lookup(VARIANT, &key), Some(second));
    let mut removed = 0;
    let mut gate = 0;
    for _ in 0..240 {
        layer.begin_registration_update(VARIANT, 0.016).unwrap();
        while let Some(e) = layer
            .next_registration_event(Affine::IDENTITY, MONEY, |_| Some(CAMERA))
            .unwrap()
        {
            if let OwnerEvent::Actor {
                event: Event::GateReady,
                ..
            } = e
            {
                gate += 1;
                layer.end_key(VARIANT, &key).unwrap();
            }
        }
        let mut birth = 0;
        while let Some((h, b)) = layer.next_created_after(birth) {
            birth = b;
            layer.begin_owner_update(h, 0.016).unwrap();
            while let Some(e) = layer
                .next_owner_event(Affine::IDENTITY, MONEY, |_| Some(CAMERA))
                .unwrap()
            {
                if let OwnerEvent::Actor {
                    event: Event::GateReady,
                    ..
                } = e
                {
                    gate += 1;
                    layer.end_key(VARIANT, &key).unwrap();
                }
                if let OwnerEvent::Actor {
                    event: Event::Removed,
                    ..
                } = e
                {
                    removed += 1;
                    assert!(layer.view(h).is_some());
                    assert_eq!(layer.key_id(h), Some(id));
                    assert!(
                        layer.key_leases(id).unwrap() >= 2,
                        "text lease was released inside Removed callback"
                    );
                }
            }
        }
        if layer.occupied() == 0 {
            break;
        }
    }
    assert!(gate > 0);
    assert_eq!(removed, 2);
    assert_eq!(layer.occupied(), 0);
    assert_eq!(layer.key_count(), 1);
    assert_eq!(layer.key_leases(id).unwrap(), 1);
    layer.release_key(external).unwrap();
    assert_eq!(layer.key_count(), 0);
    let next = layer.start(VARIANT, &key, INPUT, [0.; 3]).unwrap();
    assert_ne!(layer.key_id(next), Some(id));
    assert!(layer.end(first).is_err());
    assert_eq!(layer.lookup(VARIANT, &key), Some(next));
}

#[test]
fn key_capacity_and_invalid_text_do_not_evict_or_end_live_instances() {
    let mut a = Box::<KeyedLayer<2, 4, 1, 192>>::new_uninit();
    let layer = KeyedLayer::initialize(&mut a).unwrap();
    let same = key(None);
    let other = key(Some(&[]));
    let first = layer.start(VARIANT, &same, INPUT, [0.; 3]).unwrap();
    let id = layer.key_id(first).unwrap();
    assert!(layer.start(VARIANT, &other, INPUT, [0.; 3]).is_err());
    assert_eq!(layer.lookup(VARIANT, &same), Some(first));
    assert_eq!(layer.key_leases(id).unwrap(), 1);
    assert!(
        layer
            .start(
                VARIANT,
                &same,
                Input {
                    amount: f64::NAN,
                    ..INPUT
                },
                [0.; 3]
            )
            .is_err()
    );
    assert_eq!(layer.lookup(VARIANT, &same), Some(first));
    assert_eq!(layer.key_leases(id).unwrap(), 1);
    assert!(layer.usable());
    let collision = key(Some(&[0]));
    assert_eq!(layer.end_key(VARIANT, &collision).unwrap(), Some(first));
    assert_eq!(layer.lookup(VARIANT, &same), None);
}

#[test]
fn keyed_resource_layer_retains_the_actual_existing_layer_event_order() {
    let mut a = Box::<KeyedLayer<2, 4, 2, 192>>::new_uninit();
    let keyed = KeyedLayer::initialize(&mut a).unwrap();
    let mut b = Box::<Layer<2, 4>>::new_uninit();
    let raw = Layer::initialize(&mut b).unwrap();
    let key = key(None);
    let h = keyed.start(VARIANT, &key, INPUT, [0.; 3]).unwrap();
    let id = keyed.key_id(h).unwrap();
    let r = raw.start(VARIANT, id.value(), INPUT, [0.; 3]).unwrap();
    assert_eq!(h, r);
    let mut gate = false;
    let mut removed = false;
    for _ in 0..240 {
        keyed.begin_registration_update(VARIANT, 0.016).unwrap();
        raw.begin_registration_update(VARIANT, 0.016).unwrap();
        loop {
            let a = keyed
                .next_registration_event(Affine::IDENTITY, MONEY, |_| Some(CAMERA))
                .unwrap();
            let b = raw
                .next_registration_event(Affine::IDENTITY, MONEY, |_| Some(CAMERA))
                .unwrap();
            assert_eq!(a, b);
            match a {
                Some(OwnerEvent::Actor {
                    event: Event::GateReady,
                    ..
                }) => {
                    gate = true;
                    keyed.end(h).unwrap();
                    raw.end(r).unwrap();
                }
                None => break,
                _ => {}
            }
        }
        if keyed.view(h).is_some() {
            keyed.begin_owner_update(h, 0.016).unwrap();
            raw.begin_owner_update(r, 0.016).unwrap();
            loop {
                let a = keyed
                    .next_owner_event(Affine::IDENTITY, MONEY, |_| Some(CAMERA))
                    .unwrap();
                let b = raw
                    .next_owner_event(Affine::IDENTITY, MONEY, |_| Some(CAMERA))
                    .unwrap();
                assert_eq!(a, b);
                match a {
                    Some(OwnerEvent::Actor {
                        event: Event::GateReady,
                        ..
                    }) => {
                        gate = true;
                        keyed.end(h).unwrap();
                        raw.end(r).unwrap();
                    }
                    Some(OwnerEvent::Actor {
                        event: Event::Removed,
                        ..
                    }) => removed = true,
                    None => break,
                    _ => {}
                }
            }
        }
        if removed {
            break;
        }
    }
    assert!(gate && removed);
    assert_eq!(keyed.key_count(), 0);
    assert_eq!(keyed.occupied(), 0);
}

#[test]
fn geometry_fault_cannot_turn_a_missing_key_into_a_completed_future() {
    let mut arena = Box::<KeyedLayer<2, 4, 4, 192>>::new_uninit();
    let layer = KeyedLayer::initialize(&mut arena).unwrap();
    let key = key(None);
    let missing = Key::native(Some(9), 31, 5, 200, None, None, None).unwrap();
    let h = layer.start(VARIANT, &key, INPUT, [0., 0., 0.2]).unwrap();
    let id = layer.key_id(h).unwrap();
    layer.begin_registration_update(VARIANT, 0.016).unwrap();
    while layer
        .next_registration_event(Affine::IDENTITY, MONEY, |_| None)
        .unwrap()
        .is_some()
    {}
    layer.begin_owner_update(h, 0.016).unwrap();
    assert!(
        layer
            .next_owner_event(Affine::trs([f64::NAN, 0., 0.], [1.; 3]), MONEY, |_| None)
            .is_err()
    );
    assert!(!layer.usable());
    assert!(layer.end_key(VARIANT, &missing).is_err());
    assert!(layer.end_key(VARIANT, &key).is_err());
    assert!(layer.start(VARIANT, &key, INPUT, [0.; 3]).is_err());
    assert_eq!(layer.key_count(), 1);
    assert_eq!(layer.key_leases(id).unwrap(), 1);
}
