use wanted_round::symbol_scene::gpu_profile::{DrawError, Error, Program, Triangle, Vertex};
const DATA: &[u8] = include_bytes!("fixtures/gpu_profile/cases.bin");
const EXPECTED: &[u8] = include_bytes!("fixtures/gpu_profile/paid.rgba");
const POINTS: [[f32; 3]; 4] = [
    [-0.5, -0.5, 0.],
    [0.5, -0.5, 0.],
    [-0.5, 0.5, 0.],
    [0.5, 0.5, 0.],
];
const UV: [[f32; 2]; 4] = [[0., 1.], [1., 1.], [0., 0.], [1., 0.]];
const INDEX: [usize; 6] = [0, 1, 2, 2, 1, 3];
fn word(at: usize) -> u32 {
    u32::from_le_bytes(DATA[at * 4..at * 4 + 4].try_into().unwrap())
}
fn uploads(c: usize) -> ([f32; 20], [f32; 32], [f32; 36]) {
    let at = 4 + c * 128;
    (
        core::array::from_fn(|i| f32::from_bits(word(at + 4 + i))),
        core::array::from_fn(|i| f32::from_bits(word(at + 24 + i))),
        core::array::from_fn(|i| f32::from_bits(word(at + 56 + i))),
    )
}
fn program(c: usize) -> Program {
    let (g, v, f) = uploads(c);
    Program::from_uploads(g, v, f).unwrap()
}
fn vertices(c: usize) -> [Vertex; 6] {
    let p = program(c);
    core::array::from_fn(|n| p.vertex(POINTS[INDEX[n]], UV[INDEX[n]]).unwrap())
}
#[test]
fn actual_original_transform_feedback_matches_all_12420_words() {
    assert_eq!(&DATA[..8], b"WTGPUP01");
    assert_eq!((word(2), word(3)), (345, 128));
    assert_eq!(DATA.len(), 16 + 345 * 128 * 4);
    for c in 0..345 {
        let at = 4 + c * 128;
        for (n, v) in vertices(c).iter().enumerate() {
            for k in 0..4 {
                assert_eq!(
                    v.clip[k].to_bits(),
                    word(at + 92 + n * 4 + k),
                    "case{c} vertex{n} clip{k}"
                );
            }
            for k in 0..2 {
                assert_eq!(
                    v.uv[k].to_bits(),
                    word(at + 116 + n * 2 + k),
                    "case{c} vertex{n} domain{k}"
                );
            }
        }
    }
}
#[test]
fn complete_paid_encoded_atlas_frame_matches_actual_original_linked_shader() {
    let mut pixels = vec![0u8; 466 * 466 * 4];
    let mut fragments = 0;
    for c in 0..25 {
        let at = 4 + c * 128;
        let p = program(c);
        let vs = vertices(c);
        let scissor = if word(at + 1) != 0 {
            [81, 111, 386, 386]
        } else {
            [0, 0, 466, 466]
        };
        for tri in vs.chunks_exact(3) {
            let t = Triangle::new(tri.try_into().unwrap(), [466, 466], scissor).unwrap();
            fragments += t
                .draw(|x, y, uv| {
                    if let Some(uv) = p.texture_uv(uv).unwrap() {
                        let ax = (uv[0] * word(at + 2) as f32)
                            .floor()
                            .clamp(0., word(at + 2) as f32 - 1.)
                            as u16;
                        let ay = (uv[1] * word(at + 3) as f32)
                            .floor()
                            .clamp(0., word(at + 3) as f32 - 1.)
                            as u16;
                        let at = (y * 466 + x) * 4;
                        pixels[at..at + 4].copy_from_slice(&[
                            ax as u8,
                            ay as u8,
                            (((ax >> 8) << 4) | (ay >> 8)) as u8,
                            255,
                        ]);
                    }
                    Ok::<_, ()>(())
                })
                .unwrap();
        }
    }
    assert_eq!(fragments, 138140);
    assert_eq!(pixels.len(), EXPECTED.len());
    let differences = pixels
        .chunks_exact(4)
        .zip(EXPECTED.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(differences, 0, "whole encoded-atlas frame");
    assert_eq!(pixels.chunks_exact(4).filter(|p| p[3] != 0).count(), 50733);
}
fn quad() -> [Vertex; 4] {
    core::array::from_fn(|i| Vertex {
        clip: [
            if i & 1 == 0 { -1. } else { 1. },
            if i & 2 == 0 { 1. } else { -1. },
            0.,
            1.,
        ],
        uv: [(i & 1) as f32, (i >> 1) as f32],
    })
}
#[test]
fn two_triangles_share_edges_once_for_both_windings_and_non_square_extent() {
    for size in [[19, 7], [1, 1], [1024, 1], [1024, 1024]] {
        for reversed in [false, true] {
            let v = quad();
            let mut hits = vec![0u8; size[0] * size[1]];
            for mut ids in [[0, 1, 2], [2, 1, 3]] {
                if reversed {
                    ids.swap(1, 2);
                }
                let t = Triangle::new(
                    ids.map(|i| v[i]),
                    size,
                    [0, 0, size[0] as i32, size[1] as i32],
                )
                .unwrap();
                t.draw(|x, y, uv| {
                    assert!(uv.into_iter().all(|v| (0.0..=1.).contains(&v)));
                    hits[y * size[0] + x] += 1;
                    Ok::<_, ()>(())
                })
                .unwrap();
            }
            assert!(hits.iter().all(|v| *v == 1));
        }
    }
}
#[test]
fn rejected_inputs_are_distinct_and_extreme_scissors_are_clamped_safely() {
    let v = quad();
    let tri = [v[0], v[1], v[2]];
    assert!(matches!(
        Triangle::new(tri, [1025, 20], [0, 0, 20, 20]),
        Err(Error::Extent)
    ));
    assert!(matches!(
        Triangle::new(tri, [0, 20], [0, 0, 20, 20]),
        Err(Error::Extent)
    ));
    assert!(matches!(
        Triangle::new(tri, [20, 20], [5, 0, 4, 1]),
        Err(Error::Scissor)
    ));
    let mut bad = tri;
    bad[0].clip[0] = f32::NAN;
    assert!(matches!(
        Triangle::new(bad, [20, 20], [0, 0, 20, 20]),
        Err(Error::NonFinite)
    ));
    let mut clipped = tri;
    clipped[0].clip[0] = -1.1;
    assert!(matches!(
        Triangle::new(clipped, [20, 20], [0, 0, 20, 20]),
        Err(Error::Clipped)
    ));
    assert!(matches!(
        Triangle::new([v[0]; 3], [20, 20], [0, 0, 20, 20]),
        Err(Error::Degenerate)
    ));
    let mut tiny = tri;
    for p in &mut tiny {
        p.clip = p.clip.map(|v| v * 1e-40);
    }
    assert!(matches!(
        Triangle::new(tiny, [20, 20], [0, 0, 20, 20]),
        Err(Error::NonFinite)
    ));
    for scissor in [
        [i32::MAX, 0, i32::MAX, 20],
        [i32::MIN, i32::MIN, -1, -1],
        [0, 5, 20, 5],
    ] {
        let t = Triangle::new(tri, [20, 20], scissor).unwrap();
        assert_eq!(
            t.draw(|_, _, _| panic!("empty scissor"))
                .unwrap_or_else(|_: DrawError<()>| panic!("unexpected error")),
            0
        );
    }
    let t = Triangle::new(tri, [20, 20], [i32::MIN, i32::MIN, i32::MAX, i32::MAX]).unwrap();
    assert_eq!(t.draw(|_, _, _| Err::<(), _>(27)), Err(DrawError::Sink(27)));
}
#[test]
fn unsupported_rotation_and_invalid_repeat_are_not_silently_approximated() {
    let (g, mut v, mut f) = uploads(0);
    v[19] = 0.2;
    assert!(matches!(
        Program::from_uploads(g, v, f),
        Err(Error::Rotation)
    ));
    v[19] = 0.;
    f[20] = 1.;
    f[21] = 0.;
    assert!(matches!(
        Program::from_uploads(g, v, f),
        Err(Error::Intervals)
    ));
    f[21] = 1.;
    f[34] = f[32] - 1.;
    assert!(matches!(
        Program::from_uploads(g, v, f),
        Err(Error::Intervals)
    ));
    let mut g = g;
    g[0] = f32::INFINITY;
    assert!(matches!(
        Program::from_uploads(g, v, f),
        Err(Error::NonFinite)
    ));
    let p = program(0);
    assert_eq!(p.texture_uv([f32::NAN, 0.]), Err(Error::NonFinite));
    assert_eq!(
        p.vertex([f32::INFINITY, 0., 0.], [0., 0.]).unwrap_err(),
        Error::NonFinite
    );
}
#[test]
fn bounds_are_inclusive_and_the_source_clamp_is_retained() {
    let (g, v, mut f) = uploads(0);
    f[20] = 0.;
    f[24] = 0.;
    f[25] = 0.;
    f[28] = 0.1;
    f[29] = 0.2;
    f[30] = 0.9;
    f[31] = 0.8;
    f[32] = 0.3;
    f[33] = 0.4;
    f[34] = 0.7;
    f[35] = 0.6;
    let p = Program::from_uploads(g, v, f).unwrap();
    assert_eq!(p.texture_uv([0.1, 0.2]).unwrap(), Some([0.3, 0.4]));
    assert_eq!(p.texture_uv([0.9, 0.8]).unwrap(), Some([0.7, 0.6]));
    assert_eq!(p.texture_uv([0.099, 0.2]).unwrap(), None);
    assert_eq!(p.texture_uv([0.9, 0.801]).unwrap(), None);
}
