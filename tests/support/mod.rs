#![allow(dead_code)]
use std::sync::OnceLock;
use wanted_round::{
    asset_bank::*, asset_view::*, background::Original565, body_player::SliceReader,
};
pub const BASE: &[u8] = include_bytes!("../../assets/wanted-assets.bin");
pub const BUY: &[u8] = include_bytes!("../../assets/feature-buy/art.bin");
pub const INTRO: &[u8] = include_bytes!("../../assets/feature-intro/duel.bin");
static BANK: OnceLock<ResidentBank<'static>> = OnceLock::new();
static BGS: OnceLock<[Original565<'static>; 4]> = OnceLock::new();
static BUY_VIEW: OnceLock<BuyAssets<'static>> = OnceLock::new();
static INTRO_VIEW: OnceLock<IntroAssets<'static>> = OnceLock::new();
pub fn bank() -> ResidentBank<'static> {
    *BANK.get_or_init(|| {
        // HOST TEST FIXTURE ONLY: one immutable bank/4BG arena lifetime across
        // parallel tests. This is not the one-active-background device budget.
        let arena = Box::leak(vec![0; LOAD_BYTES].into_boxed_slice());
        ResidentBank::load(&mut SliceReader(BASE), arena, &mut [0; 4096], || {}).unwrap()
    })
}
pub fn background(mode: BackgroundMode) -> &'static Original565<'static> {
    &BGS.get_or_init(|| {
        core::array::from_fn(|id| {
            let data = Box::leak(vec![0; 466 * 466 * 2].into_boxed_slice());
            Original565::load(
                &mut SliceReader(BASE),
                BackgroundMode::from_index(id).unwrap(),
                data,
                &mut [0; 4096],
                || {},
            )
            .unwrap()
        })
    })[mode.index()]
}
pub fn compact(mode: BackgroundMode, status: &Status) -> CompactAssets<'_> {
    CompactAssets::new(
        bank(),
        background(mode),
        *BUY_VIEW.get_or_init(|| BuyAssets::validate(BUY, &mut || {}).unwrap()),
        *INTRO_VIEW.get_or_init(|| IntroAssets::validate(INTRO, &mut || {}).unwrap()),
        status,
    )
}
pub fn resident() -> Vec<u8> {
    let mut b = BASE.to_vec();
    b.extend(BUY);
    b.extend(INTRO);
    b
}
pub fn frame() -> Box<[u16; 466 * 466]> {
    vec![0x55aa; 466 * 466]
        .into_boxed_slice()
        .try_into()
        .unwrap()
}
pub fn crc(pixels: &[u16]) -> u32 {
    let mut c = !0u32;
    for p in pixels {
        for b in p.to_le_bytes() {
            c ^= u32::from(b);
            for _ in 0..8 {
                c = (c >> 1) ^ (0u32.wrapping_sub(c & 1) & 0xedb88320);
            }
        }
    }
    !c
}
