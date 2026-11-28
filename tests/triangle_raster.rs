use std::collections::{BTreeMap, BTreeSet};
use wanted_round::symbol_scene::{raster::*, shader::Varyings};
fn varying(uv: [f64; 2], two: bool) -> Varyings {
    Varyings {
        quad: uv,
        calculated: [uv[0] * 2. + 0.125, uv[1] * 0.5 - 0.25],
        domain: [uv[0] * 3. - 1., uv[1] * 0.75 + 0.5],
        domain2: two.then_some([uv[0] * 0.5 + 0.2, uv[1] * 1.5 - 0.3]),
    }
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-10 * (1. + b.abs()), "{a:.17} != {b:.17}")
}
fn state(n: usize) -> State {
    State {
        extent: [n, n],
        scissor: Rect {
            left: 0,
            top: 0,
            right: n as i32,
            bottom: n as i32,
        },
        cull: Cull::None,
        edge: EdgeRule::TopLeft,
    }
}
fn vertex(x: f64, y: f64, z: f64, w: f64, uv: [f64; 2]) -> Vertex {
    Vertex {
        clip: [x, y, z, w],
        varying: varying(uv, true),
    }
}
#[test]
fn original_driver_culling_and_disabled_always_depth_states_are_explicit() {
    for line in include_str!("fixtures/triangle_raster/driver.tsv").lines() {
        let v: Vec<u32> = line.split('\t').map(|v| v.parse().unwrap()).collect();
        let ctx = Context {
            target_present: v[0] != 0,
            right_handed: v[1] != 0,
        };
        let face = [Face::None, Face::Back, Face::Front, Face::Both][v[2] as usize];
        let cull = ctx.cull(face);
        assert_eq!(
            match cull {
                Cull::None => 0,
                Cull::Front => 1028,
                Cull::Back => 1029,
                Cull::Both => 1032,
            },
            v[5]
        );
        assert_eq!(v[6] != 0, v[3] != 0);
        assert_eq!(v[8] != 0, v[3] != 0 && v[4] != 0);
    }
    assert_eq!(
        Context {
            right_handed: true,
            target_present: false
        }
        .cull(Face::Back),
        Cull::Back
    );
}
#[test]
fn rational_reference_covers_clipping_culling_perspective_and_screen_linear_depth() {
    let mut reference: BTreeMap<(usize, usize), Vec<f64>> = BTreeMap::new();
    for l in include_str!("fixtures/triangle_raster/fragments.tsv").lines() {
        let v: Vec<f64> = l.split('\t').map(|v| v.parse().unwrap()).collect();
        reference.insert((v[0] as usize, v[1] as usize), v[2..].to_vec());
    }
    let ties: BTreeSet<(usize, usize)> = include_str!("fixtures/triangle_raster/ties.tsv")
        .lines()
        .map(|l| {
            let v: Vec<usize> = l.split('\t').map(|v| v.parse().unwrap()).collect();
            (v[0], v[1])
        })
        .collect();
    let mut checked = 0;
    for l in include_str!("fixtures/triangle_raster/cases.tsv").lines() {
        let v: Vec<f64> = l.split('\t').map(|v| v.parse().unwrap()).collect();
        assert_eq!(v.len(), 27);
        let id = v[0] as usize;
        let extent = [v[1] as usize, v[2] as usize];
        let s = State {
            extent,
            cull: [Cull::None, Cull::Front, Cull::Back, Cull::Both][v[3] as usize],
            edge: if v[4] == 0. {
                EdgeRule::TopLeft
            } else {
                EdgeRule::BottomLeft
            },
            scissor: Rect {
                left: v[5] as i32,
                top: v[6] as i32,
                right: v[7] as i32,
                bottom: v[8] as i32,
            },
        };
        let vertices = core::array::from_fn(|i| {
            let a = 9 + i * 6;
            vertex(v[a], v[a + 1], v[a + 2], v[a + 3], [v[a + 4], v[a + 5]])
        });
        let mut actual = BTreeMap::new();
        triangle(vertices, s, |f| {
            let key = f.y * extent[0] + f.x;
            assert!(
                actual.insert(key, f).is_none(),
                "double shade case{id} pixel{key}"
            );
            Ok::<_, ()>(())
        })
        .unwrap();
        for p in 0..extent[0] * extent[1] {
            if ties.contains(&(id, p)) {
                continue;
            }
            match (reference.get(&(id, p)), actual.get(&p)) {
                (None, None) => {}
                (Some(e), Some(f)) => {
                    assert_eq!(f.front, e[0] != 0.);
                    close(f.depth, e[1]);
                    close(f.reciprocal_w, e[2]);
                    for (a, b) in f.varying.quad.into_iter().zip(&e[3..5]) {
                        close(a, *b)
                    }
                    let expected = varying([e[3], e[4]], true);
                    for (a, b) in f
                        .varying
                        .calculated
                        .into_iter()
                        .chain(f.varying.domain)
                        .chain(f.varying.domain2.unwrap())
                        .zip(
                            expected
                                .calculated
                                .into_iter()
                                .chain(expected.domain)
                                .chain(expected.domain2.unwrap()),
                        )
                    {
                        close(a, b)
                    }
                    checked += 1;
                }
                _ => panic!(
                    "coverage case{id} pixel{p}: expected{} actual{}",
                    reference.contains_key(&(id, p)),
                    actual.contains_key(&p)
                ),
            }
        }
    }
    assert!(checked > 100);
}
#[test]
fn adjacent_quad_triangles_and_clipped_fans_shade_shared_centers_once() {
    for rule in [EdgeRule::TopLeft, EdgeRule::BottomLeft] {
        for reverse in [false, true] {
            let mut s = state(16);
            s.edge = rule;
            let quad = [
                vertex(-1., -1., 0.5, 1., [0., 1.]),
                vertex(1., -1., 0.5, 1., [1., 1.]),
                vertex(-1., 1., 0.5, 1., [0., 0.]),
                vertex(1., 1., 0.5, 1., [1., 0.]),
            ];
            let mut counts = [0u8; 256];
            for mut ids in [[0, 1, 2], [2, 1, 3]] {
                if reverse {
                    ids.swap(1, 2)
                }
                triangle(ids.map(|i| quad[i]), s, |f| {
                    counts[f.y * 16 + f.x] += 1;
                    close(f.varying.quad[0], (f.x as f64 + 0.5) / 16.);
                    close(f.varying.quad[1], (f.y as f64 + 0.5) / 16.);
                    Ok::<_, ()>(())
                })
                .unwrap();
            }
            assert!(counts.into_iter().all(|c| c == 1));
        }
    }
}
#[test]
fn perspective_attributes_differ_from_affine_but_depth_does_not_get_divided_twice() {
    let v = [
        vertex(-1., -1., 0.2, 1., [0., 0.]),
        vertex(2., -2., 1.6, 2., [1., 0.]),
        vertex(-4., 4., 2.4, 4., [0., 1.]),
    ];
    let mut found = false;
    triangle(v, state(8), |f| {
        if f.x == 1 && f.y == 5 {
            found = true;
            let b = [0.5, 0.1875, 0.3125];
            let q = [b[0], b[1] / 2., b[2] / 4.];
            let sum = q.iter().sum::<f64>();
            close(f.varying.quad[0], q[1] / sum);
            close(f.varying.quad[1], q[2] / sum);
            close(f.depth, b[0] * 0.2 + b[1] * 0.8 + b[2] * 0.6);
        }
        Ok::<_, ()>(())
    })
    .unwrap();
    assert!(found);
}
#[test]
fn scissor_zero_area_input_errors_and_sink_failures_are_not_silent_draws() {
    let v = [
        vertex(-1., -1., 0.5, 1., [0., 0.]),
        vertex(1., -1., 0.5, 1., [1., 0.]),
        vertex(-1., 1., 0.5, 1., [0., 1.]),
    ];
    let mut s = state(8);
    s.scissor = Rect {
        left: 2,
        top: 2,
        right: 5,
        bottom: 6,
    };
    triangle(v, s, |f| {
        assert!((2..5).contains(&f.x) && (2..6).contains(&f.y));
        Ok::<_, ()>(())
    })
    .unwrap();
    let mut calls = 0;
    assert_eq!(
        triangle(v, s, |_| {
            calls += 1;
            Err::<(), _>("sink")
        }),
        Err(DrawError::Sink("sink"))
    );
    assert_eq!(calls, 1);
    let stats = triangle([v[0]; 3], s, |_| Err::<(), ()>(())).unwrap();
    assert_eq!(stats.fragments, 0);
    let mut bad = v;
    bad[0].clip[0] = f64::NAN;
    assert!(matches!(
        triangle(bad, s, |_| Ok::<_, ()>(())),
        Err(DrawError::Geometry(Error::Input))
    ));
    let mut bad = v;
    bad[0].varying.domain2 = None;
    assert!(matches!(
        triangle(bad, s, |_| Ok::<_, ()>(())),
        Err(DrawError::Geometry(Error::Varyings))
    ));
    s.extent = [0, 8];
    assert!(matches!(
        triangle(v, s, |_| Ok::<_, ()>(())),
        Err(DrawError::Geometry(Error::Input))
    ));
}
#[test]
fn opaque_rgb565_store_is_exact_and_native_alpha_blend_preserves_zero_alpha() {
    for color in 0..=65535u16 {
        let mut pixel = [0];
        let mut t = Rgb565::new(&mut pixel, [1, 1]).unwrap();
        t.blend(
            0,
            0,
            [
                f64::from(color >> 11) / 31.,
                f64::from((color >> 5) & 63) / 63.,
                f64::from(color & 31) / 31.,
                1.,
            ],
        )
        .unwrap();
        assert_eq!(pixel[0], color);
    }
    let mut pixels = [0x4e19];
    let old = pixels[0];
    let mut t = Rgb565::new(&mut pixels, [1, 1]).unwrap();
    t.blend(0, 0, [1., 0., 0., 0.]).unwrap();
    drop(t);
    assert_eq!(pixels[0], old);
    let mut t = Rgb565::new(&mut pixels, [1, 1]).unwrap();
    assert_eq!(t.blend(0, 0, [f64::NAN; 4]), Err(Error::Input));
    assert_eq!(t.blend(1, 0, [1.; 4]), Err(Error::Input));
}
#[path = "support/raster_frame.rs"]
mod frame_fixture;
#[test]
fn genuine_paid_snapshot_draws_real_scene_art_to_rgb565_without_double_updates() {
    let c = frame_fixture::capture();
    assert_eq!(c.packet_count, 25);
    assert!(c.fragments > 50000);
    let nonblack = c.pixels.iter().filter(|&&v| v != 0).count();
    assert!(nonblack > 100000);
    assert_eq!(c.app.screen, wanted_round::app::Screen::Game);
    assert_eq!(c.app.game.phase, wanted_round::game::Phase::Award);
}

#[test]
fn a_vertex_behind_the_camera_is_clipped_before_perspective_division() {
    let v = [
        vertex(-0.5, -0.5, 0.5, 1., [0., 0.]),
        vertex(0.5, -0.5, 0.5, 1., [1., 0.]),
        vertex(0., 0.5, -1., -0.5, [0.5, 1.]),
    ];
    let mut n = 0;
    triangle(v, state(16), |f| {
        n += 1;
        assert!(f.depth >= -1e-12 && f.depth <= 1. + 1e-12);
        assert!(f.reciprocal_w > 0.);
        assert!(f.varying.quad.into_iter().all(f64::is_finite));
        Ok::<_, ()>(())
    })
    .unwrap();
    assert!(n > 0);
}

#[test]
fn packed_blend_matches_normalized_reference_for_every_channel_pair_and_alpha() {
    use wanted_round::symbol_scene::art::Packed;
    let mut checked = 0usize;
    for (shift, max) in [(11, 31u16), (5, 63), (0, 31)] {
        for src in 0..=max {
            for dst in 0..=max {
                for alpha in 0..=255u8 {
                    let sample = Packed {
                        rgb565: src << shift,
                        alpha,
                    };
                    let mut normalized = [dst << shift];
                    let mut packed = normalized;
                    Rgb565::new(&mut normalized, [1, 1])
                        .unwrap()
                        .blend(0, 0, sample.rgba())
                        .unwrap();
                    Rgb565::new(&mut packed, [1, 1])
                        .unwrap()
                        .blend_packed(0, 0, sample)
                        .unwrap();
                    assert_eq!(
                        packed, normalized,
                        "shift={shift} src={src} dst={dst} alpha={alpha}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 1_572_864);
    let mut pixels = [0x13a5];
    assert_eq!(
        Rgb565::new(&mut pixels, [1, 1])
            .unwrap()
            .blend_packed(1, 0, Packed::TRANSPARENT),
        Err(Error::Input)
    );
    assert_eq!(pixels, [0x13a5]);
}
