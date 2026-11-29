//! Regression against pre-row control flow with the measured unfused interpolation policy.
//! Native timing and pixel evidence remain separate from this host check.
#[path = "support/gpu_profile_unfused_reference/mod.rs"]
#[allow(dead_code)]
mod reference;
use wanted_round::symbol_scene::gpu_profile::{Triangle, Vertex};
const DATA: &[u8] = include_bytes!("fixtures/gpu_profile/cases.bin");
fn read_fcr() -> u32 {
    0
} // Host reference helper: no native FP-control claims.
fn word(at: usize) -> u32 {
    u32::from_le_bytes(DATA[at * 4..at * 4 + 4].try_into().unwrap())
}
fn pair(
    vertices: [Vertex; 3],
    extent: [usize; 2],
    scissor: [i32; 4],
) -> Option<(reference::Triangle, Triangle)> {
    let a = reference::Triangle::new(
        vertices.map(|v| reference::Vertex {
            clip: v.clip,
            uv: v.uv,
        }),
        extent,
        scissor,
    );
    let b = Triangle::new(vertices, extent, scissor);
    assert_eq!(
        format!("{:?}", a.as_ref().err()),
        format!("{:?}", b.as_ref().err())
    );
    match (a, b) {
        (Ok(a), Ok(b)) => Some((a, b)),
        _ => None,
    }
}
fn compare(a: &reference::Triangle, b: &Triangle, stop: Option<usize>) -> usize {
    let mut original = Vec::new();
    let first = a.draw(|x, y, uv| {
        original.push((x, y, uv.map(f32::to_bits)));
        if Some(original.len()) == stop {
            Err(37)
        } else {
            Ok(())
        }
    });
    let mut index = 0;
    let last = b.draw(|x, y, uv| {
        assert_eq!(
            original[index],
            (x, y, uv.map(f32::to_bits)),
            "fragment {index}"
        );
        index += 1;
        if Some(index) == stop { Err(37) } else { Ok(()) }
    });
    assert_eq!(index, original.len());
    assert_eq!(format!("{:?}", first), format!("{:?}", last));
    index
}
#[test]
fn every_admitted_captured_callback_and_sink_error_matches_frozen_profile() {
    let mut admitted = 0;
    let mut rejected = 0;
    let mut fragments = 0;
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
        let ts: Vec<_> = v
            .chunks_exact(3)
            .map(|t| pair(t.try_into().unwrap(), [466, 466], sc))
            .collect();
        if ts.iter().any(Option::is_none) {
            rejected += 1;
            continue;
        }
        admitted += 1;
        for (a, b) in ts.into_iter().flatten() {
            let n = compare(&a, &b, None);
            fragments += n;
            for stop in [1, 17, n / 2, n] {
                if stop > 0 {
                    compare(&a, &b, Some(stop));
                }
            }
        }
    }
    assert_eq!((admitted, rejected, fragments), (223, 122, 802757));
}
#[test]
fn maximum_extent_extreme_scissors_and_empty_spans_match() {
    let mut cases = 0;
    for points in [
        [[-1., -1.], [1., -1.], [-1., 1.]],
        [[-1., 1.], [1., -1.], [1., 1.]],
        [[1., 1.], [1., -1.], [-1., 1.]],
    ] {
        for sc in [
            [i32::MIN, i32::MIN, i32::MAX, i32::MAX],
            [0, 0, 1024, 1024],
            [1023, 0, 1024, 1024],
            [0, 1023, 1024, 1024],
            [100, 100, 100, 100],
            [1024, 1024, i32::MAX, i32::MAX],
        ] {
            let v = points.map(|p| Vertex {
                clip: [p[0], p[1], 0., 1.],
                uv: [p[0], p[1]],
            });
            let (a, b) = pair(v, [1024, 1024], sc).unwrap();
            compare(&a, &b, None);
            cases += 1;
        }
    }
    assert_eq!(cases, 18);
}
#[test]
fn replayable_geometry_and_extreme_uv_errors_match() {
    // Fixed stress fixture, unrelated to game randomness or probability weights.
    let mut seed = 0x13a54c7du32;
    let mut rand = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut admitted = 0;
    for i in 0..4000 {
        let extent = [1 + (rand() % 80) as usize, 1 + (rand() % 80) as usize];
        let sc = if i % 3 == 0 {
            [-5, -5, 100, 100]
        } else {
            let x = (rand() % 90) as i32;
            let y = (rand() % 90) as i32;
            [x, y, x + (rand() % 30) as i32, y + (rand() % 30) as i32]
        };
        let v = core::array::from_fn(|_| {
            let w = 0.01 + (rand() % 10000) as f32 / 100.;
            let x = (rand() % 20001) as f32 / 10000. - 1.;
            let y = (rand() % 20001) as f32 / 10000. - 1.;
            Vertex {
                clip: [x * w, y * w, 0., w],
                uv: [(rand() as i32) as f32 / 1e7, (rand() as i32) as f32 / 1e7],
            }
        });
        if let Some((a, b)) = pair(v, extent, sc) {
            compare(&a, &b, None);
            admitted += 1;
        }
    }
    assert_eq!(admitted, 3998);
    let mut extreme_cases = 0;
    for value in [0., -0., f32::MIN_POSITIVE, f32::MAX, 1e-30, -1e-30] {
        for w in [0.01, 1., 100., 1e20] {
            let v = [
                Vertex {
                    clip: [-w, -w, 0., w],
                    uv: [value, value],
                },
                Vertex {
                    clip: [w, -w, 0., w],
                    uv: [value, -value],
                },
                Vertex {
                    clip: [-w, w, 0., w],
                    uv: [-value, value],
                },
            ];
            if let Some((a, b)) = pair(v, [31, 29], [0, 0, 31, 29]) {
                compare(&a, &b, None);
                extreme_cases += 1;
            }
        }
    }
    assert_eq!(extreme_cases, 17);
}
