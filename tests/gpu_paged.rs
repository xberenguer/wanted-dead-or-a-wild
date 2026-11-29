use wanted_round::symbol_scene::gpu_profile::sampling::{
    self, SampleError,
    paged::{Error, Paged},
};

// A non-square source with partial final pages, permuted resident addresses,
// and an explicitly absent page. Source values depend on absolute coordinates.
const EXTENT: [usize; 2] = [35, 19];
fn source(x: usize, y: usize) -> [u8; 4] {
    [
        x as u8,
        y as u8,
        (x * 7 + y * 11) as u8,
        (x * 3 + y * 5) as u8,
    ]
}
fn fixture() -> Vec<u8> {
    let mut bytes = b"WTPAGE01".to_vec();
    for v in [35u32, 19, 16, 5] {
        bytes.extend(v.to_le_bytes());
    }
    let directory = [2u16, 65535, 0, 1, 3, 4];
    for i in directory {
        bytes.extend(i.to_le_bytes());
    }
    bytes.resize(36 + 5 * 1024, 0);
    for (i, page) in directory.into_iter().enumerate() {
        if page == 65535 {
            continue;
        }
        for y in 0..16 {
            for x in 0..16 {
                let at = 36 + usize::from(page) * 1024 + (y * 16 + x) * 4;
                bytes[at..at + 4].copy_from_slice(&source(i % 3 * 16 + x, i / 3 * 16 + y));
            }
        }
    }
    bytes
}

#[test]
fn exact_source_coordinates_survive_permuted_pages_and_partial_edges() {
    let bytes = fixture();
    let pages = Paged::new(&bytes).unwrap();
    assert_eq!(pages.extent(), EXTENT);
    for y in 0..EXTENT[1] {
        for x in 0..EXTENT[0] {
            assert_eq!(
                pages.fetch(x, y),
                if (16..32).contains(&x) && y < 16 {
                    Err(Error::Unresident)
                } else {
                    Ok(source(x, y))
                }
            );
        }
    }
    assert_eq!(pages.fetch(35, 0), Err(Error::Coordinates));
    assert_eq!(pages.fetch(0, 19), Err(Error::Coordinates));
    assert_eq!(pages.fetch(usize::MAX, usize::MAX), Err(Error::Coordinates));
}

#[test]
fn linear_filter_crosses_resident_pages_and_preserves_missing_source_errors() {
    let bytes = fixture();
    let pages = Paged::new(&bytes).unwrap();
    for p in [
        [0.0, 0.0],
        [1.0, 1.0],
        [16.0 / 35.0, 17.0 / 19.0],
        [32.0 / 35.0, 17.0 / 19.0],
        [3.0 / 35.0, 16.0 / 19.0],
    ] {
        let direct =
            sampling::linear_rgba8(EXTENT, p, |x, y| Ok::<_, Error>(source(x, y))).unwrap();
        let paged = sampling::linear_rgba8(pages.extent(), p, |x, y| pages.fetch(x, y)).unwrap();
        assert_eq!(direct.map(f32::to_bits), paged.map(f32::to_bits));
    }
    assert_eq!(
        sampling::linear_rgba8(pages.extent(), [16.0 / 35.0, 3.0 / 19.0], |x, y| pages
            .fetch(x, y)),
        Err(SampleError::Texel(Error::Unresident))
    );
}

#[test]
fn malformed_headers_lengths_and_any_bad_directory_entry_are_rejected() {
    let good = fixture();
    for n in 0..24 {
        assert!(matches!(Paged::new(&good[..n]), Err(Error::Header)));
    }
    let mut wrong = good.clone();
    wrong[0] ^= 1;
    assert!(matches!(Paged::new(&wrong), Err(Error::Header)));
    for (at, value) in [(8, 0u32), (12, 16385), (16, 8)] {
        let mut wrong = good.clone();
        wrong[at..at + 4].copy_from_slice(&value.to_le_bytes());
        assert!(matches!(Paged::new(&wrong), Err(Error::Extent)));
    }
    let mut wrong = good.clone();
    wrong[20..24].copy_from_slice(&65536u32.to_le_bytes());
    assert!(matches!(Paged::new(&wrong), Err(Error::PageIndex)));
    for n in [24, 35, good.len() - 1] {
        assert!(matches!(Paged::new(&good[..n]), Err(Error::Length)));
    }
    let mut wrong = good.clone();
    wrong.push(0);
    assert!(matches!(Paged::new(&wrong), Err(Error::Length)));
    let mut wrong = good.clone();
    wrong[34..36].copy_from_slice(&5u16.to_le_bytes());
    assert!(matches!(Paged::new(&wrong), Err(Error::PageIndex)));
}
