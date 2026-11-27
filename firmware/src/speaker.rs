//! Continuous DMA playback for the allocation-free reference-event mixer.
use esp_hal::{
    Blocking,
    dma::DmaTxStreamBuf,
    dma_tx_stream_buffer,
    i2s::master::{I2sTx, I2sTxDmaTransfer},
};
use wanted_round::{
    audio::{ExtraClips, Mixer},
    game::{Cue, Mode, Phase},
};
pub struct Speaker {
    transfer: Option<I2sTxDmaTransfer<'static, Blocking, DmaTxStreamBuf>>,
    mixer: Mixer<'static>,
    pub volume: u8,
    pub sound: bool,
    pub music_on: bool,
    pub underruns: u32,
    pub samples: u64,
}
impl Speaker {
    pub fn new(tx: I2sTx<'static, Blocking>, data: &'static [u8]) -> Self {
        Self::with_assets(
            tx,
            wanted_round::asset_view::AudioAssets::full(data, ExtraClips::NONE),
            wanted_round::asset_view::AudioSettings {
                volume: 10,
                sound: true,
                music: true,
            },
        )
    }
    pub fn with_assets(
        tx: I2sTx<'static, Blocking>,
        assets: wanted_round::asset_view::AudioAssets<'static>,
        settings: wanted_round::asset_view::AudioSettings,
    ) -> Self {
        let mut b = dma_tx_stream_buffer!(16384, 1024);
        while b.push_with(|s| {
            s.fill(0);
            s.len()
        }) > 0
        {}
        let transfer = tx.write(b).unwrap_or_else(|_| panic!("audio DMA"));
        Self {
            transfer: Some(transfer),
            mixer: assets.configured_mixer(settings),
            volume: settings.volume,
            sound: settings.sound,
            music_on: settings.music,
            underruns: 0,
            samples: 0,
        }
    }
    pub fn set_extra_clips(&mut self, clips: ExtraClips) {
        self.mixer.set_extras(clips);
    }
    pub fn mode(&mut self, mode: Mode) {
        self.mixer.mode(mode);
    }
    pub fn phase(&mut self, phase: Phase) {
        self.mixer.phase(phase);
    }
    pub fn cue(&mut self, cue: Cue) {
        self.mixer.cue(cue);
    }
    pub fn pump(&mut self) {
        if self.transfer.as_ref().unwrap().is_done() {
            self.underruns += 1;
            let (tx, b) = self.transfer.take().unwrap().stop();
            let (d, b) = b.split();
            let mut b = DmaTxStreamBuf::new(d, b).unwrap();
            b.push_with(|s| {
                s.fill(0);
                s.len()
            });
            self.transfer = Some(tx.write(b).unwrap_or_else(|_| panic!("audio restart")));
        }
        self.mixer.volume = self.volume;
        self.mixer.sound = self.sound;
        self.mixer.music_on = self.music_on;
        for _ in 0..16 {
            let n = self.transfer.as_mut().unwrap().push_with(|out| {
                let len = out.len() / 4 * 4;
                for frame in out[..len].chunks_exact_mut(4) {
                    let b = self.mixer.next_sample().to_le_bytes();
                    frame.copy_from_slice(&[b[0], b[1], b[0], b[1]]);
                }
                len
            });
            if n == 0 {
                break;
            }
        }
        self.samples = self.mixer.samples;
    }
}
