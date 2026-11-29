//! Explicit opt-in for the measured ESP32-S3 instruction. Other builds retain
//! libm. No application changes the floating-point control register here.

#[cfg(all(
    feature = "gpu-profile-s3-fma",
    target_arch = "xtensa",
    target_feature = "fp"
))]
#[inline(always)]
pub(super) fn multiply_add(a: f32, b: f32, mut c: f32) -> f32 {
    // The matching-device probe checked 10,020 finite edge/random triples and
    // all 12,420 captured original vertex words at FCR=0. See native evidence.
    // Registers are allocated by LLVM; inout (not lateout) preserves live inputs.
    unsafe {
        core::arch::asm!("madd.s {c}, {a}, {b}",
            c = inout(freg) c, a = in(freg) a, b = in(freg) b,
            options(nostack, nomem));
    }
    c
}

#[cfg(not(all(
    feature = "gpu-profile-s3-fma",
    target_arch = "xtensa",
    target_feature = "fp"
)))]
#[inline(always)]
pub(super) fn multiply_add(a: f32, b: f32, c: f32) -> f32 {
    libm::fmaf(a, b, c)
}

#[cfg(all(
    feature = "gpu-profile-s3-fma",
    target_arch = "xtensa",
    target_feature = "fp"
))]
pub(super) fn environment_ready() -> bool {
    let control: u32;
    unsafe {
        core::arch::asm!("rur.fcr {control}", control = out(reg) control,
            options(nostack, nomem));
    }
    // Admit only the measured control state. Callers must retain this state
    // across the draw; constructors reject a different environment explicitly.
    control == 0
}

#[cfg(not(all(
    feature = "gpu-profile-s3-fma",
    target_arch = "xtensa",
    target_feature = "fp"
)))]
pub(super) fn environment_ready() -> bool {
    true
}
