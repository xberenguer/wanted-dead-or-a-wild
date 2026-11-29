//! Private deterministic arithmetic fixture; no gameplay RNG/state/clock ownership.
#[allow(dead_code)]
mod profile;
const DATA: &[u8] = include_bytes!("cases.bin");
pub const OUTPUT_WORDS: usize = 345 * 6 * 6;
#[cfg(target_arch = "xtensa")]
#[inline(always)]
fn hardware_fma(a: f32, b: f32, mut c: f32) -> f32 {
    unsafe {
        core::arch::asm!("madd.s {c}, {a}, {b}",c=inout(freg)c,a=in(freg)a,b=in(freg)b,options(nostack,nomem));
    }
    c
}
#[cfg(not(target_arch = "xtensa"))]
fn hardware_fma(a: f32, b: f32, c: f32) -> f32 {
    libm::fmaf(a, b, c)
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
#[derive(Default, Clone, Copy, Debug)]
pub struct Mismatch {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub hardware: u32,
    pub reference: u32,
}
#[derive(Default, Debug)]
pub struct Direct {
    pub tested: u32,
    pub mismatches: u32,
    pub distinguisher_hw: u32,
    pub distinguisher_soft: u32,
    pub first: [Mismatch; 8],
}
// Finite input triples: cancellation, signed zeros, subnormals, overflow,
// intermediate-overflow cancellation and exact halfway rounding boundaries.
const EDGES: [[u32; 3]; 20] = [
    [0x3f800001, 0x3f7ffffe, 0xbf800000],
    [0x00000001, 0x3f800000, 0],
    [0x00800000, 0x3f000000, 0],
    [0x00000001, 0x3f000000, 0],
    [0x00000001, 0x3fc00000, 0],
    [0x7f7fffff, 0x40000000, 0xff7fffff],
    [0xff7fffff, 0x40000000, 0x7f7fffff],
    [0x80000000, 0, 0x80000000],
    [0, 0xbf800000, 0],
    [0x80000000, 0xbf800000, 0x80000000],
    [0x33800000, 0x3f800000, 0x3f800000],
    [0x33800000, 0x3f800000, 0x3f800001],
    [0x00800000, 0x3f000000, 0x00000001],
    [0x80800000, 0x3f000000, 0x80000001],
    [0x00800001, 0x3f800000, 0x80800000],
    [0x80800001, 0x3f800000, 0x00800000],
    [0x7f7fffff, 0x7f7fffff, 0xff7fffff],
    [0x3f7ffffe, 0x3f800001, 0xbf800000],
    [0x00000001, 0x7f7fffff, 0xbf800000],
    [0x80000001, 0x7f7fffff, 0x3f800000],
];
fn finite_word(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    let mut w = *state;
    if w & 0x7f800000 == 0x7f800000 {
        w ^= 0x00800000;
    }
    w
}
pub fn direct(mut poll: impl FnMut()) -> Direct {
    let mut r = Direct::default();
    let mut seed = 0x46504d41u32;
    for i in 0..10020 {
        let [a, b, c] = if i < 20 {
            EDGES[i]
        } else {
            [
                finite_word(&mut seed),
                finite_word(&mut seed),
                finite_word(&mut seed),
            ]
        };
        let x = hardware_fma(f32::from_bits(a), f32::from_bits(b), f32::from_bits(c)).to_bits();
        let y = libm::fmaf(f32::from_bits(a), f32::from_bits(b), f32::from_bits(c)).to_bits();
        if i == 0 {
            r.distinguisher_hw = x;
            r.distinguisher_soft = y;
        }
        if x != y {
            if (r.mismatches as usize) < r.first.len() {
                r.first[r.mismatches as usize] = Mismatch {
                    a,
                    b,
                    c,
                    hardware: x,
                    reference: y,
                };
            }
            r.mismatches += 1;
        }
        r.tested += 1;
        if i % 128 == 0 {
            poll();
        }
    }
    r
}
fn word(at: usize) -> u32 {
    u32::from_le_bytes(DATA[at * 4..at * 4 + 4].try_into().unwrap())
}
#[derive(Default, Debug)]
pub struct Report {
    pub elapsed_us: u64,
    pub words: u32,
    pub errors: u32,
    pub mismatches: u32,
    pub checksum: u32,
}
const POINTS: [[f32; 3]; 4] = [
    [-0.5, -0.5, 0.],
    [0.5, -0.5, 0.],
    [-0.5, 0.5, 0.],
    [0.5, 0.5, 0.],
];
const UV: [[f32; 2]; 4] = [[0., 1.], [1., 1.], [0., 0.], [1., 0.]];
const INDEX: [usize; 6] = [0, 1, 2, 2, 1, 3];
pub fn measure<const HARDWARE: bool>(
    output: &mut [u32; OUTPUT_WORDS],
    mut clock: impl FnMut() -> u64,
    mut poll: impl FnMut(),
) -> Report {
    assert_eq!(&DATA[..8], b"WTGPUP01");
    assert_eq!((word(2), word(3)), (345, 128));
    let mut r = Report::default();
    output.fill(0);
    poll();
    let start = clock();
    for c in 0..345 {
        let at = 4 + c * 128;
        let g: [f32; 20] = core::array::from_fn(|i| f32::from_bits(word(at + 4 + i)));
        let v: [f32; 32] = core::array::from_fn(|i| f32::from_bits(word(at + 24 + i)));
        let f: [f32; 36] = core::array::from_fn(|i| f32::from_bits(word(at + 56 + i)));
        let soft = if HARDWARE {
            None
        } else {
            wanted_round::symbol_scene::gpu_profile::Program::from_uploads(g, v, f).ok()
        };
        let hardware = if HARDWARE {
            profile::Program::from_uploads(g, v, f).ok()
        } else {
            None
        };
        for n in 0..6 {
            let i = INDEX[n];
            let result = if HARDWARE {
                hardware.as_ref().ok_or(()).and_then(|p| {
                    p.vertex(POINTS[i], UV[i])
                        .map(|v| (v.clip, v.uv))
                        .map_err(|_| ())
                })
            } else {
                soft.as_ref().ok_or(()).and_then(|p| {
                    p.vertex(POINTS[i], UV[i])
                        .map(|v| (v.clip, v.uv))
                        .map_err(|_| ())
                })
            };
            match result {
                Ok((clip, uv)) => {
                    let pos = c * 36 + n * 6;
                    for k in 0..4 {
                        output[pos + k] = clip[k].to_bits();
                    }
                    for k in 0..2 {
                        output[pos + 4 + k] = uv[k].to_bits();
                    }
                    r.words += 6;
                }
                Err(()) => r.errors += 1,
            }
        }
        poll();
    }
    r.elapsed_us = clock().saturating_sub(start);
    // Actual captured original vertex-output comparison is OUTSIDE timing.
    r.checksum = 2166136261;
    for c in 0..345 {
        let at = 4 + c * 128;
        for n in 0..6 {
            let pos = c * 36 + n * 6;
            for k in 0..6 {
                let expected = if k < 4 {
                    word(at + 92 + n * 4 + k)
                } else {
                    word(at + 116 + n * 2 + k - 4)
                };
                let actual = output[pos + k];
                r.mismatches += u32::from(actual != expected);
                r.checksum = r.checksum.wrapping_mul(16777619) ^ actual;
            }
        }
        poll();
    }
    r
}
