use wanted_round::symbol_scene::{raster::*, shader::Varyings};
#[derive(Debug, PartialEq, Eq)]
struct Bits {
    x: usize,
    y: usize,
    front: bool,
    two: bool,
    values: [u64; 10],
}
fn bits(f: Fragment) -> Bits {
    let v = f.varying;
    let mut values = [0; 10];
    for (i, v) in [f.depth, f.reciprocal_w]
        .into_iter()
        .chain(v.quad)
        .chain(v.calculated)
        .chain(v.domain)
        .chain(v.domain2.unwrap_or([0.; 2]))
        .enumerate()
    {
        values[i] = v.to_bits()
    }
    Bits {
        x: f.x,
        y: f.y,
        front: f.front,
        two: v.domain2.is_some(),
        values,
    }
}
fn vertex(p: [f64; 4], uv: [f64; 2], two: bool) -> Vertex {
    Vertex {
        clip: p,
        varying: Varyings {
            quad: uv,
            calculated: [uv[0] * 2. + 0.125, uv[1] * 0.5 - 0.25],
            domain: [uv[0] * 3. - 1., uv[1] * 0.75 + 0.5],
            domain2: two.then_some([uv[0] * 0.5 + 0.2, uv[1] * 1.5 - 0.3]),
        },
    }
}
fn state(extent: [usize; 2]) -> State {
    State {
        extent,
        scissor: Rect {
            left: 0,
            top: 0,
            right: extent[0] as i32,
            bottom: extent[1] as i32,
        },
        cull: Cull::None,
        edge: EdgeRule::TopLeft,
    }
}
fn collect(
    v: [Vertex; 3],
    s: State,
    spans: bool,
    stop: Option<usize>,
) -> (Result<Stats, DrawError<&'static str>>, Vec<Bits>) {
    let mut out = Vec::new();
    let mut sink = |f| {
        let fail = stop == Some(out.len());
        out.push(bits(f));
        if fail { Err("sink") } else { Ok(()) }
    };
    let result = if spans {
        triangle_spans(v, s, &mut sink)
    } else {
        triangle(v, s, &mut sink)
    };
    (result, out)
}
fn compare(v: [Vertex; 3], s: State, stop: Option<usize>) -> usize {
    let reference = collect(v, s, false, stop);
    let actual = collect(v, s, true, stop);
    assert_eq!(reference, actual);
    actual.1.len()
}
#[test]
fn spans_match_every_fragment_bit_in_rational_fixtures_and9000_seeded_perspective_cases() {
    let mut fragments = 0;
    for line in include_str!("fixtures/triangle_raster/cases.tsv").lines() {
        let n: Vec<f64> = line.split('\t').map(|s| s.parse().unwrap()).collect();
        let mut s = state([n[1] as usize, n[2] as usize]);
        s.cull = [Cull::None, Cull::Front, Cull::Back, Cull::Both][n[3] as usize];
        s.edge = if n[4] == 0. {
            EdgeRule::TopLeft
        } else {
            EdgeRule::BottomLeft
        };
        s.scissor = Rect {
            left: n[5] as i32,
            top: n[6] as i32,
            right: n[7] as i32,
            bottom: n[8] as i32,
        };
        let v = core::array::from_fn(|i| {
            let k = 9 + i * 6;
            vertex(n[k..k + 4].try_into().unwrap(), [n[k + 4], n[k + 5]], true)
        });
        fragments += compare(v, s, None);
    }
    let mut random = 0x175c_466_u64;
    let mut next = || {
        random = random
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (random >> 32) as u32
    };
    for i in 0..9000 {
        let mut s = state([8 + (next() % 57) as usize, 8 + (next() % 57) as usize]);
        s.cull = [Cull::None, Cull::Front, Cull::Back, Cull::Both][i % 4];
        s.edge = if i % 8 < 4 {
            EdgeRule::TopLeft
        } else {
            EdgeRule::BottomLeft
        };
        if i % 3 == 0 {
            s.scissor.left = -2;
            s.scissor.top = 2;
            s.scissor.right -= 1;
            s.scissor.bottom += 2;
        }
        let mut v = core::array::from_fn(|j| {
            let w = (1 + (next() % 16)) as f64 / 4. * if (i + j) % 17 == 0 { -1. } else { 1. };
            let p = core::array::from_fn(|axis| {
                if axis == 3 {
                    w
                } else {
                    let r = (next() % 4097) as f64 / 4096.;
                    if axis == 2 {
                        (r * 1.5 - 0.25) * w
                    } else {
                        (r * 3. - 1.5) * w
                    }
                }
            });
            let uv = [
                (next() % 4097) as f64 / 4096.,
                (next() % 4097) as f64 / 4096.,
            ];
            vertex(p, uv, i % 2 == 0)
        });
        if i % 61 == 0 {
            v[1] = v[0]
        };
        fragments += compare(v, s, None);
    }
    assert!(fragments > 100_000);
    eprintln!("exact span/reference fragments compared={fragments}");
}
#[test]
fn span_rows_preserve_shared_edge_ties_at_small_and_maximum_viewport_coordinates() {
    for extent in [[16, 16], [i32::MAX as usize, i32::MAX as usize]] {
        let side = if extent[0] == 16 { 16 } else { 64 };
        for edge in [EdgeRule::TopLeft, EdgeRule::BottomLeft] {
            for reverse in [false, true] {
                let mut s = state(extent);
                s.edge = edge;
                s.scissor.left = s.scissor.right - side;
                s.scissor.top = s.scissor.bottom - side;
                let quad = [
                    vertex([-1., -1., 0.5, 1.], [-0., 0.], true),
                    vertex([1., -1., 0.5, 1.], [1., 0.], true),
                    vertex([-1., 1., 0.5, 1.], [0., 1.], true),
                    vertex([1., 1., 0.5, 1.], [1., 1.], true),
                ];
                let mut seen = std::collections::BTreeSet::new();
                for indices in [[0, 1, 2], [2, 1, 3]] {
                    let mut v = indices.map(|i| quad[i]);
                    if reverse {
                        v.swap(1, 2)
                    };
                    compare(v, s, None);
                    for p in collect(v, s, true, None).1 {
                        assert!(seen.insert((p.x, p.y)), "shared edge shaded twice");
                    }
                }
                assert_eq!(seen.len(), side as usize * side as usize);
            }
        }
    }
}
#[test]
fn sink_order_and_invalid_geometry_remain_exact_without_silent_skips() {
    let v = [
        vertex([-1., -1., 0.5, 1.], [0., 0.], true),
        vertex([1., -1., 0.5, 1.], [1., 0.], true),
        vertex([-1., 1., 0.5, 1.], [0., 1.], true),
    ];
    let s = state([32, 32]);
    let count = compare(v, s, None);
    for stop in [0, 1, 3, count - 1, count] {
        compare(v, s, Some(stop));
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX] {
        let mut a = v;
        a[0].clip[0] = bad;
        compare(a, s, None);
    }
    let mut a = v;
    a[0].varying.domain2 = None;
    compare(a, s, None);
    let mut a = v;
    a[0].clip = [0.; 4];
    compare(a, s, None);
    let mut bad = s;
    bad.extent = [0, 32];
    compare(v, bad, None);
    let mut bad = s;
    bad.scissor.right = -1;
    compare(v, bad, None);
}
