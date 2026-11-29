//! Private full-size source tile-pass diagnostic. Synthetic encoded atlas only.
//! No Game clock, outcome, panel submission or artwork filtering is owned here.
#[allow(dead_code)]
mod rows;
#[allow(dead_code)]
mod reference;
pub const PIXELS: usize = 466 * 466;
const DATA: &[u8] = include_bytes!("cases.bin");
const EXPECTED: &[u8; PIXELS * 4] = include_bytes!("golden.rgba");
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
pub fn read_fcr() -> u32 {
    #[cfg(target_arch = "xtensa")]
    {
        let r;
        unsafe {
            core::arch::asm!("rur.fcr {r}",r=out(reg)r,options(nostack,nomem));
        }
        r
    }
    #[cfg(not(target_arch = "xtensa"))]
    {
        0
    }
}
pub fn read_fsr() -> u32 {
    #[cfg(target_arch = "xtensa")]
    {
        let r;
        unsafe {
            core::arch::asm!("rur.fsr {r}",r=out(reg)r,options(nostack,nomem));
        }
        r
    }
    #[cfg(not(target_arch = "xtensa"))]
    {
        0
    }
}
pub fn restore_fsr(value: u32) {
    #[cfg(target_arch = "xtensa")]
    unsafe {
        core::arch::asm!("wur.fsr {r}","rsync",r=in(reg)value,options(nostack,nomem));
    }
    #[cfg(not(target_arch = "xtensa"))]
    let _ = value;
}
#[derive(Default, Debug)]
pub struct Counts {
    pub fragments: u32,
    pub triangles: u32,
    pub shaded: u32,
    pub polls: u32,
    pub reciprocal_hits: u32,
    pub reciprocal_divides: u32,
}
#[derive(Default, Debug)]
pub struct Report {
    pub elapsed_us: u64,
    pub fragments: u32,
    pub triangles: u32,
    pub shaded: u32,
    pub polls: u32,
    pub reciprocal_hits: u32,
    pub reciprocal_divides: u32,
    pub compared: u32,
    pub mismatches: u32,
    pub coverage_mismatches: u32,
    pub max_texel_delta: u32,
    pub nonzero: u32,
    pub checksum: u32,
    pub errors: u32,
}
macro_rules! scene {
    ($module:ident,$method:ident,$unpack:ident,$frame:ident,$poll:ident) => {{
        use $module::{Program, Triangle, Vertex};
        let mut count = Counts::default();
        for chunk in $frame.chunks_mut(2048) {
            chunk.fill(0);
            $poll();
            count.polls += 1;
        }
        for c in 0..25 {
            let at = 4 + c * 128;
            let g = core::array::from_fn(|i| f32::from_bits(word(at + 4 + i)));
            let v = core::array::from_fn(|i| f32::from_bits(word(at + 24 + i)));
            let f = core::array::from_fn(|i| f32::from_bits(word(at + 56 + i)));
            let program = Program::from_uploads(g, v, f).map_err(|_| ())?;
            if program.pixel_color() != [1.; 4] || word(at + 2) != 2048 || word(at + 3) != 2048 {
                return Err(());
            }
            let mut vertices = [Vertex {
                clip: [0.; 4],
                uv: [0.; 2],
            }; 6];
            for n in 0..6 {
                let i = INDEX[n];
                vertices[n] = program.vertex(POINTS[i], UV[i]).map_err(|_| ())?;
            }
            let scissor = if word(at + 1) != 0 {
                [81, 111, 386, 386]
            } else {
                [0, 0, 466, 466]
            };
            for tri in vertices.chunks_exact(3) {
                let triangle =
                    Triangle::new(tri.try_into().unwrap(), [466, 466], scissor).map_err(|_| ())?;
                count.triangles += 1;
                let mut callbacks = 0u32;
                let (rendered, hits, divides) = $unpack(
                    triangle
                        .$method(|x, y, domain| {
                            callbacks += 1;
                            if let Some(uv) = program.texture_uv(domain).map_err(|_| ())? {
                                let [ax, ay] =
                                    uv.map(|v| libm::floorf(v * 2048.).clamp(0., 2047.) as u32);
                                $frame[y * 466 + x] = (ax & 255)
                                    | ((ay & 255) << 8)
                                    | ((((ax >> 8) << 4) | (ay >> 8)) << 16)
                                    | 0xff000000;
                                count.shaded += 1;
                            }
                            if (count.fragments + callbacks) % 256 == 0 {
                                $poll();
                                count.polls += 1;
                            }
                            Ok::<_, ()>(())
                        })
                        .map_err(|_| ())?,
                );
                count.reciprocal_hits += hits as u32;
                count.reciprocal_divides += divides as u32;
                if rendered != callbacks as usize {
                    return Err(());
                }
                count.fragments += rendered as u32;
            }
            $poll();
            count.polls += 1;
        }
        Ok(count)
    }};
}
fn reference_stats(v: (usize,usize,usize)) -> (usize,usize,usize) { v }
fn row_stats(v: rows::RowWork) -> (usize,usize,usize) { (v.fragments,v.reciprocal_reuses,v.reciprocal_divides) }
fn draw<const CACHED: bool>(
    frame: &mut [u32; PIXELS],
    mut poll: impl FnMut(),
) -> Result<Counts, ()> {
    assert_eq!(&DATA[..8], b"WTGPUP01");
    assert_eq!((word(2), word(3)), (345, 128));
    if CACHED {
        scene!(rows, draw_rows, row_stats, frame, poll)
    } else {
        scene!(reference, draw_cached, reference_stats, frame, poll)
    }
}
pub fn measure<const CACHED: bool>(
    frame: &mut [u32; PIXELS],
    mut clock: impl FnMut() -> u64,
    mut poll: impl FnMut(),
) -> Report {
    poll();
    let start = clock();
    let drawn = draw::<CACHED>(frame, &mut poll);
    let elapsed = clock().saturating_sub(start);
    let mut r = match drawn {
        Ok(c) => Report {
            elapsed_us: elapsed,
            fragments: c.fragments,
            triangles: c.triangles,
            shaded: c.shaded,
            polls: c.polls,
            reciprocal_hits: c.reciprocal_hits,
            reciprocal_divides: c.reciprocal_divides,
            ..Report::default()
        },
        Err(()) => Report {
            elapsed_us: elapsed,
            errors: 1,
            ..Report::default()
        },
    };
    // Every final RGBA pixel is compared with the original linked shader's actual
    // GPU readback OUTSIDE timing. This includes untouched transparent regions.
    r.checksum = 2166136261;
    for (block, chunk) in frame.chunks(1024).enumerate() {
        for (i, &actual) in chunk.iter().enumerate() {
            let at = (block * 1024 + i) * 4;
            let expected = u32::from_le_bytes(EXPECTED[at..at + 4].try_into().unwrap());
            r.compared += 1;
            r.nonzero += u32::from(actual >> 24 != 0);
            r.checksum = r.checksum.wrapping_mul(16777619) ^ actual;
            if actual != expected {
                r.mismatches += 1;
                r.coverage_mismatches += u32::from((actual >> 24 != 0) != (expected >> 24 != 0));
                if actual >> 24 != 0 && expected >> 24 != 0 {
                    let decode = |p: u32| {
                        [
                            p & 255 | ((p >> 20) & 15) << 8,
                            (p >> 8) & 255 | ((p >> 16) & 15) << 8,
                        ]
                    };
                    let a = decode(actual);
                    let b = decode(expected);
                    r.max_texel_delta = r
                        .max_texel_delta
                        .max(a[0].abs_diff(b[0]))
                        .max(a[1].abs_diff(b[1]));
                }
            }
        }
        poll();
    }
    r
}
