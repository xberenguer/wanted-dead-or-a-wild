//! Private cached comparison; same native instruction as the core opt-in path.
#[cfg(target_arch = "xtensa")]
#[inline(always)]
pub(super) fn multiply_add(a: f32, b: f32, mut c: f32) -> f32 {
    unsafe {
        core::arch::asm!("madd.s {c}, {a}, {b}",c=inout(freg)c,a=in(freg)a,b=in(freg)b,options(nostack,nomem));
    }
    c
}
#[cfg(not(target_arch = "xtensa"))]
#[inline(always)]
pub(super) fn multiply_add(a: f32, b: f32, c: f32) -> f32 {
    libm::fmaf(a, b, c)
}
pub(super) fn environment_ready() -> bool {
    super::super::read_fcr() == 0
}
