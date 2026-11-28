//! Fallible outcome words supplied by the device's action RNG.
//! The replay implementation is deliberately noncryptographic and keeps the
//! existing deterministic fixtures/recordings reproducible. It is not the
//! secure device provider. Cosmetic randomness remains separate.
use core::convert::Infallible;

pub trait Words {
    type Error;
    /// Reject a previously latched source/service failure before mutation.
    fn check_ready(&self) -> Result<(), Self::Error> {
        Ok(())
    }
    /// Qualify/reseed an action that commits a financial change before its
    /// first outcome draw (a feature purchase). Replay requires no extra word.
    fn prepare(&mut self) -> Result<(), Self::Error> {
        self.check_ready()
    }
    fn next_word(&mut self) -> Result<u32, Self::Error>;
}
/// Unbiased integer scaling, consuming a fresh word on every rejection.
/// All game call sites supply nonzero bounds. No fallback word is invented
/// when the provider fails; its error reaches the enclosing transaction.
pub fn below<W: Words>(words: &mut W, bound: u32) -> Result<u32, W::Error> {
    assert!(bound != 0);
    let threshold = bound.wrapping_neg() % bound;
    loop {
        let word = words.next_word()?;
        if word >= threshold {
            return Ok(word % bound);
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Replay {
    state: u64,
}
impl Replay {
    pub fn new(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }
    pub fn state(&self) -> u64 {
        self.state
    }
}
impl Words for Replay {
    type Error = Infallible;
    fn next_word(&mut self) -> Result<u32, Infallible> {
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        Ok((self.state.wrapping_mul(2685821657736338717) >> 32) as u32)
    }
}
pub(crate) fn infallible<T>(value: Result<T, Infallible>) -> T {
    match value {
        Ok(v) => v,
        Err(e) => match e {},
    }
}
