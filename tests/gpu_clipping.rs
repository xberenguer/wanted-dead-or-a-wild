use wanted_round::symbol_scene::gpu_profile::{
    DrawError, Error, Program, Vertex, clipping::Primitive,
};
const INPUT: &[u8] = include_bytes!("fixtures/gpu_profile/cases.bin");
const CONTROL: &[u8] = include_bytes!("fixtures/gpu_clipping/controls.bin");
const GPU: &[u8] = include_bytes!("fixtures/gpu_clipping/original.rle");
const PIXELS: usize = 466 * 466;
fn word(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(data[at * 4..at * 4 + 4].try_into().unwrap())
}
fn expected(c: usize) -> Vec<u8> {
    assert_eq!(&GPU[..8], b"WTCLIP01");
    assert_eq!((word(GPU, 2), word(GPU, 3)), (359, 217156));
    let at = 4 + c * 3;
    assert_eq!(word(GPU, at) as usize, c);
    let start = 16 + 359 * 12 + word(GPU, at + 1) as usize;
    let end = start + word(GPU, at + 2) as usize;
    let mut p = start;
    let mut cursor = 0;
    let mut frame = vec![0; PIXELS * 4];
    while cursor < PIXELS {
        let skipped = u32::from_le_bytes(GPU[p..p + 4].try_into().unwrap()) as usize;
        let n = u32::from_le_bytes(GPU[p + 4..p + 8].try_into().unwrap()) as usize;
        p += 8;
        cursor += skipped;
        assert!(cursor + n <= PIXELS);
        frame[cursor * 4..(cursor + n) * 4].copy_from_slice(&GPU[p..p + n * 4]);
        p += n * 4;
        cursor += n;
    }
    assert_eq!(p, end);
    frame
}
fn render(p: &Program, v: [Vertex; 6], scissor: [i32; 4], atlas: [u32; 2]) -> Vec<u8> {
    let mut frame = vec![0u8; PIXELS * 4];
    for v in v.chunks_exact(3) {
        let t = Primitive::new(v.try_into().unwrap(), [466, 466], scissor).unwrap();
        t.draw(|x, y, uv| {
            if let Some(uv) = p.texture_uv(uv).unwrap() {
                let [a, b] = core::array::from_fn::<_, 2, _>(|i| {
                    (uv[i] * atlas[i] as f32)
                        .floor()
                        .clamp(0., atlas[i] as f32 - 1.) as u16
                });
                let at = (y * 466 + x) * 4;
                frame[at..at + 4].copy_from_slice(&[
                    a as u8,
                    b as u8,
                    (((a >> 8) << 4) | (b >> 8)) as u8,
                    255,
                ]);
            }
            Ok::<_, ()>(())
        })
        .unwrap();
    }
    frame
}
#[test]
fn every_captured_case_renders_with_zero_coverage_errors_and_three_declared_texel_differences() {
    let mut mismatches = Vec::new();
    let mut coverage = 0;
    for c in 0..345 {
        let at = 4 + c * 128;
        let p = Program::from_uploads(
            core::array::from_fn(|i| f32::from_bits(word(INPUT, at + 4 + i))),
            core::array::from_fn(|i| f32::from_bits(word(INPUT, at + 24 + i))),
            core::array::from_fn(|i| f32::from_bits(word(INPUT, at + 56 + i))),
        )
        .unwrap();
        let v: [Vertex; 6] = core::array::from_fn(|i| Vertex {
            clip: core::array::from_fn(|k| f32::from_bits(word(INPUT, at + 92 + i * 4 + k))),
            uv: core::array::from_fn(|k| f32::from_bits(word(INPUT, at + 116 + i * 2 + k))),
        });
        let sc = if word(INPUT, at + 1) != 0 {
            [81, 111, 386, 386]
        } else {
            [0, 0, 466, 466]
        };
        let frame = render(&p, v, sc, [word(INPUT, at + 2), word(INPUT, at + 3)]);
        let gpu = expected(c);
        for (i, (a, b)) in frame.chunks_exact(4).zip(gpu.chunks_exact(4)).enumerate() {
            coverage += usize::from((a[3] != 0) != (b[3] != 0));
            if a != b {
                mismatches.push((c, i % 466, i / 466, a.to_vec(), b.to_vec()));
            }
        }
    }
    assert_eq!(coverage, 0);
    // Characterize the open precision gate explicitly; do not call this pixel parity.
    assert_eq!(
        mismatches,
        vec![
            (
                186,
                432,
                157,
                vec![70, 102, 48, 255],
                vec![71, 102, 48, 255]
            ),
            (
                202,
                290,
                292,
                vec![197, 84, 64, 255],
                vec![198, 84, 64, 255]
            ),
            (
                210,
                325,
                368,
                vec![134, 71, 113, 255],
                vec![135, 71, 113, 255]
            )
        ]
    );
}
#[test]
fn controlled_six_plane_crossings_and_boundaries_match_every_original_shader_pixel() {
    assert_eq!(&CONTROL[..8], b"WTCC0001");
    assert_eq!(word(CONTROL, 2), 14);
    let points = [
        [-0.5, -0.5, 0.],
        [0.5, -0.5, 0.],
        [-0.5, 0.5, 0.],
        [0.5, 0.5, 0.],
    ];
    let uv = [[0., 1.], [1., 1.], [0., 0.], [1., 0.]];
    for c in 0..14 {
        let at = 3 + c * 88;
        let p = Program::from_uploads(
            core::array::from_fn(|i| f32::from_bits(word(CONTROL, at + i))),
            core::array::from_fn(|i| f32::from_bits(word(CONTROL, at + 20 + i))),
            core::array::from_fn(|i| f32::from_bits(word(CONTROL, at + 52 + i))),
        )
        .unwrap();
        let v = [0, 1, 2, 2, 1, 3].map(|i| p.vertex(points[i], uv[i]).unwrap());
        assert_eq!(
            render(&p, v, [0, 0, 466, 466], [2048, 2048]),
            expected(345 + c),
            "control {c}"
        );
    }
}
#[test]
fn unsupported_eye_crossings_invalid_bounds_and_sink_failures_remain_explicit() {
    let v = [
        Vertex {
            clip: [-2., -0.5, 0., 1.],
            uv: [0., 0.],
        },
        Vertex {
            clip: [0.5, -0.5, 0., 1.],
            uv: [1., 0.],
        },
        Vertex {
            clip: [0.5, 0.5, 0., 1.],
            uv: [1., 1.],
        },
    ];
    assert!(matches!(
        Primitive::new(v, [0, 466], [0, 0, 466, 466]),
        Err(Error::Extent)
    ));
    assert!(matches!(
        Primitive::new(v, [466, 466], [1, 0, 0, 1]),
        Err(Error::Scissor)
    ));
    let mut bad = v;
    bad[0].clip[3] = 0.;
    assert!(matches!(
        Primitive::new(bad, [466, 466], [0, 0, 466, 466]),
        Err(Error::Clipped)
    ));
    bad = v;
    bad[1].uv[0] = f32::NAN;
    assert!(matches!(
        Primitive::new(bad, [466, 466], [0, 0, 466, 466]),
        Err(Error::NonFinite)
    ));
    let t = Primitive::new(v, [466, 466], [0, 0, 466, 466]).unwrap();
    let mut count = 0;
    assert_eq!(
        t.draw(|_, _, _| {
            count += 1;
            if count == 17 { Err(91) } else { Ok(()) }
        }),
        Err(DrawError::Sink(91))
    );
    assert_eq!(count, 17);
    let empty = Primitive::new(v, [466, 466], [i32::MAX, i32::MAX, i32::MAX, i32::MAX]).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.draw(|_, _, _| Err::<(), _>(1)), Ok(0));
}

#[test]
fn maximum_viewport_and_scissor_keep_every_covered_pixel_once_for_both_windings() {
    let v = [
        Vertex {
            clip: [-3., -1., 0., 1.],
            uv: [0., 0.],
        },
        Vertex {
            clip: [3., -1., 0., 1.],
            uv: [1., 0.],
        },
        Vertex {
            clip: [0., 5., 0., 1.],
            uv: [0.5, 1.],
        },
    ];
    for vertices in [v, [v[0], v[2], v[1]]] {
        for scissor in [[0, 0, 1024, 1024], [13, 27, 1001, 1008]] {
            let t = Primitive::new(vertices, [1024, 1024], scissor).unwrap();
            let mut seen = vec![false; 1024 * 1024];
            let count = t
                .draw(|x, y, uv| {
                    assert!(x >= scissor[0] as usize && x < scissor[2] as usize);
                    assert!(y >= scissor[1] as usize && y < scissor[3] as usize);
                    assert!(uv.into_iter().all(f32::is_finite));
                    assert!(!seen[y * 1024 + x]);
                    seen[y * 1024 + x] = true;
                    Ok::<_, ()>(())
                })
                .unwrap();
            assert_eq!(
                count,
                ((scissor[2] - scissor[0]) * (scissor[3] - scissor[1])) as usize
            );
        }
    }
}
