//! Local balanced simulator model, calibrated against complete paid rounds.
//! These are NOT recovered Hacksaw probabilities or certified original maths.
//! All values are chances per 10,000 independent outcome draws. Changing any
//! parameter requires a fresh all-policy audit, including natural features.

pub const TRAIN_WILD: u32 = 602;
pub const DUEL_VS: u32 = 281;
pub const COLLECT_WILD: u32 = 122;
pub const COLLECT_MULT: u32 = 90;
pub const BASE_VS: u32 = 28;
pub const SCATTER_EACH: u32 = 75;

const _: () = {
    assert!(TRAIN_WILD < 10_000);
    assert!(COLLECT_WILD + COLLECT_MULT < 10_000);
    assert!(DUEL_VS < 9_970);
    assert!(BASE_VS + 3 * SCATTER_EACH < 9_970);
    assert!(SCATTER_EACH > 0);
};
