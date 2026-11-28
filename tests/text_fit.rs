use wanted_round::text_presentation::fit::{self, Bounds, Error, Transform, WorldToLocal};
fn double(data: &[u8], at: &mut usize) -> f64 {
    let n = f64::from_le_bytes(data[*at..*at + 8].try_into().unwrap());
    *at += 8;
    n
}
fn bounds(data: &[u8], at: &mut usize) -> Option<Bounds> {
    let present = data[*at] != 0;
    *at += 1;
    present.then(|| Bounds {
        min: core::array::from_fn(|_| double(data, at)),
        max: core::array::from_fn(|_| double(data, at)),
    })
}
#[test]
fn literal_original_fitting_matches_972_boxes_and_parent_transforms() {
    let data = include_bytes!("fixtures/text_presentation/fit-source.bin");
    assert_eq!(&data[..8], b"WTFIT\x01\0\0");
    let count = u32::from_le_bytes(data[8..12].try_into().unwrap());
    assert_eq!(count, 972);
    let mut at = 12;
    for case in 0..count {
        let allowed = bounds(data, &mut at);
        let content = bounds(data, &mut at).unwrap();
        let added = bounds(data, &mut at);
        let parent = WorldToLocal {
            rows: core::array::from_fn(|_| core::array::from_fn(|_| double(data, &mut at))),
        };
        let present = data[at] != 0;
        at += 1;
        let expected = present.then(|| Transform {
            scale: double(data, &mut at),
            x: double(data, &mut at),
            y: double(data, &mut at),
        });
        let actual = fit::fit(allowed, content, added, parent).unwrap();
        match (actual, expected) {
            (None, None) => {}
            (Some(a), Some(b)) => {
                for (v, w) in [(a.scale, b.scale), (a.x, b.x), (a.y, b.y)] {
                    assert!((v - w).abs() < 1e-12, "case{case}: {a:?} != {b:?}");
                }
            }
            _ => panic!("case{case}: {actual:?} != {expected:?}"),
        }
    }
    assert_eq!(at, data.len());
}
#[test]
fn invalid_geometry_is_rejected_without_fabricating_a_fit() {
    let good = Bounds {
        min: [-1., -1., 0.],
        max: [1., 1., 0.],
    };
    for bad in [
        Bounds {
            min: [f64::NAN, 0., 0.],
            max: [1., 1., 0.],
        },
        Bounds {
            min: [2., -1., 0.],
            max: [1., 1., 0.],
        },
    ] {
        assert_eq!(
            fit::fit(Some(good), bad, None, WorldToLocal::IDENTITY),
            Err(Error::Bounds)
        );
    }
    let mut bad = WorldToLocal::IDENTITY;
    bad.rows[0][0] = f64::INFINITY;
    assert_eq!(fit::fit(Some(good), good, None, bad), Err(Error::Transform));
}

#[test]
fn contained_zero_scale_font_bounds_preserve_the_source_reset_transform() {
    let allowed = Bounds {
        min: [-1., -1., -1.],
        max: [1., 1., 1.],
    };
    for max in [[0., 0., 0.], [0., 1., 0.]] {
        assert_eq!(
            fit::fit(
                Some(allowed),
                Bounds {
                    min: [0., 0., 0.],
                    max
                },
                None,
                WorldToLocal::IDENTITY
            ),
            Ok(None)
        );
    }
}
