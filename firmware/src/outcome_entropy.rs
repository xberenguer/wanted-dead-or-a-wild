//! Offline Waveshare S3 entropy adapter. ADC1 and ADC2 remain exclusively owned
//! for the application's lifetime; no RF/ADC consumer may be added without a
//! new peripheral/configuration review. Never use raw Rng as a fallback.
use esp_hal::{
    peripherals::{ADC1, ADC2, RNG},
    rng::{Trng, TrngSource},
};
use wanted_round::crypto_outcomes::{ENTROPY_BYTES, Entropy, EntropyError};

#[cfg(feature = "diagnostics")]
static DIAGNOSTIC_FAILURE: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);
/// One-way simulated source failure for explicit native QA builds. No hardware
/// register is altered, no entropy is exported, and reset clears the request.
#[cfg(feature = "diagnostics")]
pub fn request_diagnostic_failure() {
    DIAGNOSTIC_FAILURE.store(true, core::sync::atomic::Ordering::Relaxed);
}

/// Startup errors flow into the controller's unfunded fault UI, never a raw
/// RNG/timer/replay substitute. This wrapper also retains the source lease.
pub struct Source<'d>(Result<NativeEntropy<'d>, EntropyError>);
impl<'d> Source<'d> {
    pub fn new(rng: RNG<'d>, adc1: ADC1<'d>, adc2: ADC2<'d>) -> Self {
        Self(NativeEntropy::new(rng, adc1, adc2))
    }
}
impl Entropy for Source<'_> {
    fn fill(&mut self, output: &mut [u8; ENTROPY_BYTES]) -> Result<(), EntropyError> {
        #[cfg(feature = "diagnostics")]
        if DIAGNOSTIC_FAILURE.load(core::sync::atomic::Ordering::Relaxed) {
            return Err(EntropyError::Unavailable);
        }
        match &mut self.0 {
            Ok(source) => source.fill(output),
            Err(error) => Err(*error),
        }
    }
}

pub struct NativeEntropy<'d> {
    // Field drop order matters: drop the reader BEFORE disabling its source.
    rng: Trng,
    source: TrngSource<'d>,
    _adc2: ADC2<'d>,
}

impl<'d> NativeEntropy<'d> {
    pub fn new(rng: RNG<'d>, adc1: ADC1<'d>, adc2: ADC2<'d>) -> Result<Self, EntropyError> {
        let source = TrngSource::new(rng, adc1);
        let rng = Trng::try_new().map_err(|_| EntropyError::Unavailable)?;
        if !source.is_source_configured() {
            return Err(EntropyError::SourceConfiguration);
        }
        // Allow the newly enabled source to feed the pool before initial seed
        // collection. Per-word rate limiting remains active for every capture.
        esp_hal::delay::Delay::new().delay_micros(100);
        Ok(Self {
            rng,
            source,
            _adc2: adc2,
        })
    }
}

impl Entropy for NativeEntropy<'_> {
    fn fill(&mut self, output: &mut [u8; ENTROPY_BYTES]) -> Result<(), EntropyError> {
        if !self.source.is_source_configured() {
            return Err(EntropyError::SourceConfiguration);
        }
        // HAL's rate-limited reader owns its last-read counter under the HAL
        // mutex; it waits the target's APB-cycle minimum between 32-bit reads.
        self.rng.read(output);
        if !self.source.is_source_configured() {
            return Err(EntropyError::SourceConfiguration);
        }
        Ok(())
    }
}
