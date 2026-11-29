//! Private comparison: exact current profile, software FMA only.
#[inline(always)]
pub(super) fn multiply_add(a: f32, b: f32, c: f32) -> f32 {
    libm::fmaf(a, b, c)
}
pub(super) fn environment_ready() -> bool {
    super::super::read_fcr() == 0
}
