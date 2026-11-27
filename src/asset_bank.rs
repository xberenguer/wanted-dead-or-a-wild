//! Physical WANTED01 offsets are kept separate from resident suffix offsets.
//! The compact view deliberately does not implement AsRef<[u8]> or ReadAt:
//! its copied source header still describes the UNCHANGED physical file.
use crate::body_player::ReadAt;
use crate::{
    assets,
    audio::{Clip, ExtraClips},
};
pub const FILE_BYTES: usize = 5_350_420;
pub const PREFIX_BYTES: usize = 64;
pub const SUFFIX_SOURCE: usize = 1_737_312;
pub const REMOVED_BYTES: usize = SUFFIX_SOURCE - PREFIX_BYTES;
pub const LOAD_BYTES: usize = FILE_BYTES - REMOVED_BYTES;
pub const SOURCE_CRC32: u32 = 3_136_983_151;
pub const STAGING_BYTES: usize = 4096;
pub const BASE_AUDIO_COUNT: usize = 18;
/// Static-lifetime descriptor storage for firmware's Mixer<'static>. The
/// descriptor order is compiled from the unchanged source table, not sorted.
pub const BASE_AUDIO: [(usize, usize); BASE_AUDIO_COUNT] = {
    assert!(assets::AUDIO.len() == BASE_AUDIO_COUNT);
    let mut out = [(0, 0); BASE_AUDIO_COUNT];
    let mut i = 0;
    while i < BASE_AUDIO_COUNT {
        let (at, n) = assets::AUDIO[i];
        assert!(at >= SUFFIX_SOURCE && at + n <= FILE_BYTES);
        out[i] = (at - REMOVED_BYTES, n);
        i += 1;
    }
    out
};
pub const SOURCE_HEADER: [u8; 64] = {
    let mut b = [0; 64];
    let magic = *b"WANTED01";
    let mut i = 0;
    while i < 8 {
        b[i] = magic[i];
        i += 1;
    }
    let n = (FILE_BYTES as u32).to_le_bytes();
    b[8] = n[0];
    b[9] = n[1];
    b[10] = n[2];
    b[11] = n[3];
    b
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceOffset(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResidentOffset(usize);
impl ResidentOffset {
    pub fn get(self) -> usize {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatError {
    FileLength,
    Arena,
    Staging,
    Header,
    Integrity,
    Bounds,
    RemovedBackground,
    Image,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    Read(E),
    Format(FormatError),
}
impl<E> From<FormatError> for Error<E> {
    fn from(v: FormatError) -> Self {
        Self::Format(v)
    }
}
pub fn translate(source: SourceOffset, bytes: usize) -> Result<ResidentOffset, FormatError> {
    let end = source.0.checked_add(bytes).ok_or(FormatError::Bounds)?;
    if source.0 < SUFFIX_SOURCE {
        return Err(FormatError::RemovedBackground);
    }
    if end > FILE_BYTES {
        return Err(FormatError::Bounds);
    }
    Ok(ResidentOffset(source.0 - REMOVED_BYTES))
}
#[inline(never)]
pub(crate) fn crc_update(mut crc: u32, bytes: &[u8]) -> u32 {
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0u32.wrapping_sub(crc & 1) & 0xedb88320);
        }
    }
    crc
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackgroundMode {
    Base,
    Train,
    Duel,
    Dead,
}
impl BackgroundMode {
    pub fn index(self) -> usize {
        match self {
            Self::Base => 0,
            Self::Train => 1,
            Self::Duel => 2,
            Self::Dead => 3,
        }
    }
    pub fn from_index(id: usize) -> Option<Self> {
        [Self::Base, Self::Train, Self::Duel, Self::Dead]
            .get(id)
            .copied()
    }
}
pub struct Image<'a> {
    pub pixels: &'a [u8],
    pub width: usize,
    pub height: usize,
}
pub enum ImageSource<'a> {
    Background(BackgroundMode),
    Resident(Image<'a>),
}
#[derive(Clone, Copy)]
pub struct ResidentBank<'a> {
    data: &'a [u8],
}
impl<'a> ResidentBank<'a> {
    /// One read-only pass validates ALL original bytes while copying only
    /// the64-byte prefix and retained suffix. `poll` runs after read/copy/CRC,
    /// outside ReadAt's hardware cache guard. Errors publish no ResidentBank.
    pub fn load<R: ReadAt>(
        reader: &mut R,
        arena: &'a mut [u8],
        staging: &mut [u8],
        mut poll: impl FnMut(),
    ) -> Result<Self, Error<R::Error>> {
        if reader.len() as usize != FILE_BYTES {
            return Err(FormatError::FileLength.into());
        }
        if arena.len() < LOAD_BYTES {
            return Err(FormatError::Arena.into());
        }
        if staging.is_empty() || staging.len() > STAGING_BYTES {
            return Err(FormatError::Staging.into());
        }
        let mut at = 0;
        let mut running = !0;
        let dst = &mut arena[..LOAD_BYTES];
        while at < FILE_BYTES {
            let n = staging.len().min(FILE_BYTES - at);
            reader
                .read_exact_at(at as u32, &mut staging[..n])
                .map_err(Error::Read)?;
            running = crc_update(running, &staging[..n]);
            let header_end = (at + n).min(PREFIX_BYTES);
            if at < header_end {
                dst[at..header_end].copy_from_slice(&staging[..header_end - at]);
            }
            let start = at.max(SUFFIX_SOURCE);
            if start < at + n {
                dst[start - REMOVED_BYTES..at + n - REMOVED_BYTES]
                    .copy_from_slice(&staging[start - at..n]);
            }
            at += n;
            poll();
        }
        if dst[..PREFIX_BYTES] != SOURCE_HEADER {
            return Err(FormatError::Header.into());
        }
        if !running != SOURCE_CRC32 {
            return Err(FormatError::Integrity.into());
        }
        Ok(Self { data: dst })
    }
    pub fn bytes(&self, at: SourceOffset, len: usize) -> Result<&'a [u8], FormatError> {
        let p = translate(at, len)?.get();
        self.data.get(p..p + len).ok_or(FormatError::Bounds)
    }
    pub fn image(&self, id: usize) -> Result<ImageSource<'a>, FormatError> {
        if let Some(mode) = BackgroundMode::from_index(id) {
            return Ok(ImageSource::Background(mode));
        }
        let image = assets::IMAGES.get(id).ok_or(FormatError::Image)?;
        let len = image
            .w
            .checked_mul(image.h)
            .and_then(|n| n.checked_mul(2))
            .ok_or(FormatError::Bounds)?;
        Ok(ImageSource::Resident(Image {
            pixels: self.bytes(SourceOffset(image.offset), len)?,
            width: image.w,
            height: image.h,
        }))
    }
    /// Only pass this immutable slice to Mixer WITH translated descriptors.
    /// It is not an on-disk WANTED01 file and must not reach the old Canvas.
    pub fn audio_data(&self) -> &'a [u8] {
        self.data
    }
    pub fn base_audio(&self) -> Result<[(usize, usize); BASE_AUDIO_COUNT], FormatError> {
        if assets::AUDIO.len() != BASE_AUDIO_COUNT {
            return Err(FormatError::Bounds);
        }
        let mut out = [(0, 0); BASE_AUDIO_COUNT];
        for (dst, &(offset, len)) in out.iter_mut().zip(assets::AUDIO) {
            *dst = (translate(SourceOffset(offset), len)?.get(), len);
        }
        Ok(out)
    }
}
fn clip(c: Option<Clip>) -> Result<Option<Clip>, FormatError> {
    c.map(|c| {
        Ok(Clip {
            offset: translate(SourceOffset(c.offset), c.samples)?.get(),
            samples: c.samples,
        })
    })
    .transpose()
}
pub fn extra_audio(c: ExtraClips) -> Result<ExtraClips, FormatError> {
    Ok(ExtraClips {
        rumble: clip(c.rumble)?,
        train_intro: clip(c.train_intro)?,
        fs_dialog: clip(c.fs_dialog)?,
        duel_flute: clip(c.duel_flute)?,
        revolver_shot_2: clip(c.revolver_shot_2)?,
        revolver_shot_3: clip(c.revolver_shot_3)?,
        duel_skull: clip(c.duel_skull)?,
        sticky_wild: clip(c.sticky_wild)?,
        multiply: clip(c.multiply)?,
        counter_update: clip(c.counter_update)?,
        reload: clip(c.reload)?,
        win_end_bet_over: clip(c.win_end_bet_over)?,
        win_end_high: clip(c.win_end_high)?,
        fs_dead_landed: clip(c.fs_dead_landed)?,
        fs_duel_landed: clip(c.fs_duel_landed)?,
        fs_train_landed: clip(c.fs_train_landed)?,
        multiplier_cannon: clip(c.multiplier_cannon)?,
        wild_cannon: clip(c.wild_cannon)?,
        bullet: clip(c.bullet)?,
        tier_change_2: clip(c.tier_change_2)?,
    })
}
