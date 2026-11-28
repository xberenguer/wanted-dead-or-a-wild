//! Controlled host geometry timings. No original-game footage or device FPS.
use std::{hint::black_box, time::Instant};
use wanted_round::symbol_scene::{raster, shader::Varyings};
fn draw<const SPANS: bool, const FULL: bool>(
    width: usize,
    height: usize,
    iterations: usize,
) -> u64 {
    let corners = [[-1., -1.], [1., -1.], [-1., 1.], [1., 1.]];
    let weights = [1., 1.0625, 0.96875, 1.03125];
    let vertices = core::array::from_fn::<_, 4, _>(|i| {
        let [x, y] = corners[i];
        let uv = [(x + 1.) * 0.5, (1. - y) * 0.5];
        raster::Vertex {
            clip: [
                x * width as f64 / 96.,
                y * height as f64 / 96.,
                weights[i] * 0.5,
                weights[i],
            ],
            varying: Varyings {
                quad: uv,
                calculated: [uv[0] * 2., uv[1] * 0.5],
                domain: uv,
                domain2: None,
            },
        }
    });
    let state = raster::State {
        extent: [96, 96],
        scissor: raster::Rect {
            left: 0,
            top: 0,
            right: 96,
            bottom: 96,
        },
        cull: raster::Cull::None,
        edge: raster::EdgeRule::TopLeft,
    };
    let mut sum = 0_u64;
    for _ in 0..iterations {
        for indices in [[0, 1, 2], [2, 1, 3]] {
            let v = black_box(indices.map(|i| vertices[i]));
            let mut sink = |f: raster::Fragment| {
                let mut value = f.varying.domain[0].to_bits()
                    ^ f.varying.domain[1].to_bits().rotate_left(17)
                    ^ (f.x as u64)
                    ^ ((f.y as u64) << 32);
                if FULL {
                    value ^= u64::from(f.front) << 13;
                    value ^= u64::from(f.varying.domain2.is_some()) << 27;
                    for v in [f.depth, f.reciprocal_w]
                        .into_iter()
                        .chain(f.varying.quad)
                        .chain(f.varying.calculated)
                        .chain(f.varying.domain2.into_iter().flatten())
                    {
                        value = value.rotate_left(9) ^ v.to_bits()
                    }
                }
                sum = black_box(sum.wrapping_mul(1099511628211) ^ value);
                Ok::<_, ()>(())
            };
            if SPANS {
                raster::triangle_spans(v, state, &mut sink)
            } else {
                raster::triangle(v, state, &mut sink)
            }
            .unwrap();
        }
    }
    sum
}
fn compare<const FULL: bool>(name: &str, width: usize, height: usize, iterations: usize) {
    assert_eq!(
        draw::<false, FULL>(width, height, 2),
        draw::<true, FULL>(width, height, 2)
    );
    let mut a = Vec::new();
    let mut b = Vec::new();
    let mut checksum = None;
    for round in 0..7 {
        for spans in if round % 2 == 0 {
            [false, true]
        } else {
            [true, false]
        } {
            let start = Instant::now();
            let value = if spans {
                draw::<true, FULL>(width, height, iterations)
            } else {
                draw::<false, FULL>(width, height, iterations)
            };
            let ns = start.elapsed().as_nanos();
            if spans {
                b.push(ns)
            } else {
                a.push(ns)
            };
            if let Some(expected) = checksum {
                assert_eq!(expected, value)
            } else {
                checksum = Some(value)
            }
        }
    }
    a.sort_unstable();
    b.sort_unstable();
    println!(
        "{{\"scope\":\"Host synthetic projective-quad geometry; not shader/image cost, original GPU or native FPS\",\"case\":\"{name}\",\"all_fields\":{FULL},\"iterations\":{iterations},\"reference_median_ns\":{},\"spans_median_ns\":{},\"spans_over_reference\":{:.6},\"checksum_match\":true}}",
        a[3],
        b[3],
        b[3] as f64 / a[3] as f64
    );
}
fn main() {
    let n = std::env::args()
        .nth(1)
        .map(|v| v.parse().unwrap())
        .unwrap_or(200);
    for (name, w, h) in [("small4", 4, 4), ("thin3x76", 3, 76), ("tile76", 76, 76)] {
        compare::<false>(name, w, h, n);
        compare::<true>(name, w, h, n);
    }
}
