//! Scanline callbacks versus the frozen pre-scanline implementation.
//! Native output/performance evidence is separate from this host regression.
#[rustfmt::skip]
#[allow(dead_code)]
#[path = "../docs/evidence/v0.2.16-artwork-gather/host/profile/src/lib.rs"]
mod reference;
use reference::symbol_scene::gpu_profile::{Vertex as OldVertex, clipping::Primitive as Old};
use wanted_round::symbol_scene::gpu_profile::{Vertex, clipping::Primitive};
const INPUT: &[u8] = include_bytes!("fixtures/gpu_profile/cases.bin");
fn word(at: usize) -> u32 {
    u32::from_le_bytes(INPUT[at * 4..at * 4 + 4].try_into().unwrap())
}
#[test]
fn captured_single_rows_match_the_unmodified_full_primitive_callback_stream() {
    let (mut admitted, mut rejected, mut total) = (0, 0, 0);
    for case in 0..345 {
        let at = 4 + case * 128;
        let v: [Vertex; 6] = core::array::from_fn(|n| Vertex {
            clip: core::array::from_fn(|k| f32::from_bits(word(at + 92 + n * 4 + k))),
            uv: core::array::from_fn(|k| f32::from_bits(word(at + 116 + n * 2 + k))),
        });
        let sc = if word(at + 1) != 0 {
            [81, 111, 386, 386]
        } else {
            [0, 0, 466, 466]
        };
        for vertices in v.chunks_exact(3) {
            let v: [Vertex; 3] = vertices.try_into().unwrap();
            let old = Old::new(
                v.map(|v| OldVertex {
                    clip: v.clip,
                    uv: v.uv,
                }),
                [466, 466],
                sc,
            );
            let new = Primitive::new(v, [466, 466], sc);
            assert_eq!(
                format!("{:?}", old.as_ref().err()),
                format!("{:?}", new.as_ref().err())
            );
            let (Ok(old), Ok(new)) = (old, new) else {
                rejected += 1;
                continue;
            };
            admitted += 1;
            let mut expected = Vec::new();
            old.draw(|x, y, uv| {
                expected.push((x, y, uv.map(f32::to_bits)));
                Ok::<_, u8>(())
            })
            .unwrap();
            let mut cursor = 0;
            for y in 0..466 {
                new.draw_row(y, |x, py, uv| {
                    assert_eq!(
                        expected[cursor],
                        (x, py, uv.map(f32::to_bits)),
                        "case{case} at{cursor}"
                    );
                    cursor += 1;
                    Ok::<_, u8>(())
                })
                .unwrap();
            }
            assert_eq!(cursor, expected.len());
            total += cursor;
            assert_eq!(
                new.draw_row(466, |_, _, _| -> Result<(), u8> {
                    panic!("out-of-range callback")
                }),
                Ok(0)
            );
            assert_eq!(
                new.draw_row(usize::MAX, |_, _, _| -> Result<(), u8> {
                    panic!("overflow row callback")
                }),
                Ok(0)
            );
            if let Some(&(_, y, _)) = expected.get(17) {
                let row: Vec<_> = expected.iter().copied().filter(|p| p.1 == y).collect();
                for stop in [1, row.len()] {
                    let mut n = 0;
                    let result = new.draw_row(y, |x, py, uv| {
                        assert_eq!(row[n], (x, py, uv.map(f32::to_bits)));
                        n += 1;
                        if n == stop { Err(77) } else { Ok(()) }
                    });
                    assert_eq!(n, stop);
                    assert_eq!(format!("{result:?}"), "Err(Sink(77))");
                }
            }
        }
    }
    assert!(admitted > 500 && total > 1_000_000);
    println!("captured triangles admitted={admitted} rejected={rejected} callbacks={total}");
}

#[test]
fn perspective_rows_match_the_frozen_full_callback_stream() {
    let mut seed = 0x7b51a3c902dd401eu64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u32
    };
    let (mut admitted, mut rejected, mut callbacks, mut draw_errors) = (0, 0, 0, 0);
    for case in 0..2000 {
        let frame = [1 + next() as usize % 64, 1 + next() as usize % 64];
        let scissor = if case % 3 == 0 {
            [-4, -7, frame[0] as i32 + 5, frame[1] as i32 + 9]
        } else {
            [3, 2, frame[0] as i32 - 1, frame[1] as i32 - 1]
        };
        let v: [Vertex; 3] = core::array::from_fn(|_| {
            let w = (1 + next() % 32) as f32 / 8.;
            let clip = core::array::from_fn(|i| {
                if i == 3 {
                    w
                } else {
                    ((next() % 4097) as f32 - 2048.) / 1024. * w
                }
            });
            let uv = core::array::from_fn(|_| ((next() % 8193) as f32 - 4096.) / 256.);
            Vertex { clip, uv }
        });
        let reference = Old::new(
            v.map(|v| OldVertex {
                clip: v.clip,
                uv: v.uv,
            }),
            frame,
            scissor,
        );
        let candidate = Primitive::new(v, frame, scissor);
        assert_eq!(
            format!("{:?}", reference.as_ref().err()),
            format!("{:?}", candidate.as_ref().err())
        );
        let (Ok(reference), Ok(candidate)) = (reference, candidate) else {
            rejected += 1;
            continue;
        };
        admitted += 1;
        let mut expected = Vec::new();
        let result = reference.draw(|x, y, uv| {
            expected.push((x, y, uv.map(f32::to_bits)));
            Ok::<_, u8>(())
        });
        let reference_error = format!("{:?}", result.as_ref().err());
        let mut at = 0;
        let mut candidate_error = "None".to_owned();
        for row in 0..=frame[1] {
            let result = candidate.draw_row(row, |x, y, uv| {
                assert_eq!(
                    expected[at],
                    (x, y, uv.map(f32::to_bits)),
                    "case={case} callback={at}"
                );
                at += 1;
                Ok::<_, u8>(())
            });
            if result.is_err() {
                candidate_error = format!("{:?}", result.as_ref().err());
                draw_errors += 1;
                break;
            }
        }
        assert_eq!(candidate_error, reference_error, "case={case}");
        assert_eq!(at, expected.len());
        callbacks += at;
    }
    assert_eq!(admitted + rejected, 2000);
    assert!(admitted > 1000 && callbacks > 10000);
    println!(
        "generated perspective cases=2000 admitted={admitted} rejected={rejected} draw_errors={draw_errors} callbacks={callbacks}"
    );
}
