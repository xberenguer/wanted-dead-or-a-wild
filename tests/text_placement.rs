use wanted_round::{
    text_presentation::placement::{Error, from_mask},
    win_sequence::TextVariant,
};
const VARIANTS: [TextVariant; 11] = [
    TextVariant::BaseManual,
    TextVariant::SuperLow,
    TextVariant::BaseAutoplayNormal,
    TextVariant::BaseAutoplayTurbo,
    TextVariant::TrainTurbo,
    TextVariant::TrainNormal,
    TextVariant::MultiplierNormal,
    TextVariant::MultiplierTurbo,
    TextVariant::IdleNormal,
    TextVariant::IdleTurbo,
    TextVariant::IdleSuper,
];
#[test]
fn original_gd_resource_positions_match_all_registered_offsets_and_sparse_masks() {
    let b = include_bytes!("fixtures/text_placement/placement-source.bin");
    assert_eq!(&b[..4], b"WPLC");
    let count = u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
    let mut at = 8;
    for case in 0..count {
        let variant = VARIANTS[b[at] as usize];
        at += 1;
        let mask = u32::from_le_bytes(b[at..at + 4].try_into().unwrap());
        at += 4;
        let cell = core::array::from_fn(|_| {
            let x = f64::from_le_bytes(b[at..at + 8].try_into().unwrap());
            at += 8;
            x
        });
        let area: [u8; 4] = b[at..at + 4].try_into().unwrap();
        at += 4;
        let expected: [f64; 3] = core::array::from_fn(|_| {
            let x = f64::from_le_bytes(b[at..at + 8].try_into().unwrap());
            at += 8;
            x
        });
        let p = from_mask(mask, cell, variant.binding().offset).unwrap();
        assert_eq!(p.area, area);
        for (a, b) in p.position.into_iter().zip(expected) {
            assert!((a - b).abs() < 1e-12, "case{case} {variant:?}: {a} != {b}")
        }
    }
    assert_eq!(at, b.len());
    assert_eq!(count, 5280);
}
#[test]
fn empty_masks_and_invalid_geometry_never_create_a_guessed_anchor() {
    for mask in [0, 1 << 25, u32::MAX] {
        assert_eq!(
            from_mask(mask, [0.55, 0.5], [0., 0., 0.1]),
            Err(Error::Mask)
        )
    }
    for cell in [
        [0., 0.5],
        [-1., 0.5],
        [f64::NAN, 0.5],
        [0.55, f64::INFINITY],
    ] {
        assert_eq!(from_mask(1, cell, [0., 0., 0.1]), Err(Error::Geometry));
    }
    assert_eq!(
        from_mask(1, [0.55, 0.5], [0., f64::NAN, 0.1]),
        Err(Error::Geometry)
    );
}
