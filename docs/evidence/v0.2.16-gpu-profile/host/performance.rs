use wanted_round::symbol_scene::{
    gpu_profile::{Program, Triangle, Vertex},
    raster,
    shader::Varyings,
};
const DATA: &[u8] = include_bytes!("../../../../tests/fixtures/gpu_profile/cases.bin");
fn word(at: usize) -> u32 {
    u32::from_le_bytes(DATA[at * 4..at * 4 + 4].try_into().unwrap())
}
struct Case {
    p: Program,
    v: [Vertex; 6],
    scissor: [i32; 4],
}
fn cases() -> Vec<Case> {
    (0..25)
        .map(|c| {
            let at = 4 + c * 128;
            Case {
                p: Program::from_uploads(
                    core::array::from_fn(|i| f32::from_bits(word(at + 4 + i))),
                    core::array::from_fn(|i| f32::from_bits(word(at + 24 + i))),
                    core::array::from_fn(|i| f32::from_bits(word(at + 56 + i))),
                )
                .unwrap(),
                v: core::array::from_fn(|i| Vertex {
                    clip: core::array::from_fn(|k| f32::from_bits(word(at + 92 + i * 4 + k))),
                    uv: core::array::from_fn(|k| f32::from_bits(word(at + 116 + i * 2 + k))),
                }),
                scissor: if word(at + 1) != 0 {
                    [81, 111, 386, 386]
                } else {
                    [0, 0, 466, 466]
                },
            }
        })
        .collect()
}
fn pixel(out: &mut [u8], p: &Program, x: usize, y: usize, uv: [f32; 2]) {
    if let Some(uv) = p.texture_uv(uv).unwrap() {
        let [ax, ay] = uv.map(|v| (v * 2048.).floor().clamp(0., 2047.) as u16);
        let at = (y * 466 + x) * 4;
        out[at..at + 4].copy_from_slice(&[
            ax as u8,
            ay as u8,
            (((ax >> 8) << 4) | (ay >> 8)) as u8,
            255,
        ]);
    }
}
fn draw(fast: bool, cases: &[Case], pixels: &mut [u8]) {
    pixels.fill(0);
    for c in cases {
        for tri in c.v.chunks_exact(3) {
            if fast {
                let t = Triangle::new(tri.try_into().unwrap(), [466, 466], c.scissor).unwrap();
                t.draw(|x, y, uv| {
                    pixel(pixels, &c.p, x, y, uv);
                    Ok::<_, ()>(())
                })
                .unwrap();
            } else {
                let verts = core::array::from_fn(|i| {
                    let v = tri[i];
                    raster::Vertex {
                        clip: [
                            f64::from(v.clip[0]),
                            f64::from(v.clip[1]),
                            (f64::from(v.clip[2]) + f64::from(v.clip[3])) * 0.5,
                            f64::from(v.clip[3]),
                        ],
                        varying: Varyings {
                            quad: [0.; 2],
                            calculated: [0.; 2],
                            domain: v.uv.map(f64::from),
                            domain2: None,
                        },
                    }
                });
                raster::triangle_spans(
                    verts,
                    raster::State {
                        extent: [466, 466],
                        scissor: raster::Rect {
                            left: c.scissor[0],
                            top: c.scissor[1],
                            right: c.scissor[2],
                            bottom: c.scissor[3],
                        },
                        cull: raster::Cull::None,
                        edge: raster::EdgeRule::TopLeft,
                    },
                    |f| {
                        pixel(pixels, &c.p, f.x, f.y, f.varying.domain.map(|v| v as f32));
                        Ok::<_, ()>(())
                    },
                )
                .unwrap();
            }
        }
    }
    core::hint::black_box(pixels);
}
fn main() {
    let cases = cases();
    let mut pixels = vec![0u8; 466 * 466 * 4];
    let expected = include_bytes!("../../../../tests/fixtures/gpu_profile/paid.rgba");
    draw(true, &cases, &mut pixels);
    assert_eq!(pixels.as_slice(), expected);
    draw(false, &cases, &mut pixels);
    let diff = pixels
        .chunks_exact(4)
        .zip(expected.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    println!(
        "scope=Host CPU raster/address-only comparison, same uploaded vertices and Float32 fragment UV program, synthetic NEAREST atlas; no artwork filtering, pass tests, Game updates, audio, panel or native FPS. F64 raster output differs from the measured GPU profile; not equivalence optimization."
    );
    println!("reference_f64_different_pixels={diff}");
    let count = 20;
    for fast in [false, true, true, false] {
        let t = std::time::Instant::now();
        for _ in 0..count {
            draw(fast, &cases, &mut pixels);
        }
        let elapsed = t.elapsed().as_nanos();
        println!(
            "fast={fast} samples={count} total_ns={elapsed} mean_ns={}",
            elapsed / count
        );
    }
}
