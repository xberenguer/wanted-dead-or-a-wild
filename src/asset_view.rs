//! Distinct full-file and compact-resident routes. A compact bank is never
//! represented as an old full-file byte slice. No method advances a model clock.
use crate::{
    asset_bank::{BASE_AUDIO, BackgroundMode, ResidentBank, SourceOffset, extra_audio},
    audio::{ExtraClips, Mixer},
    background::BackgroundProvider,
    game::Mode,
    render::PIXELS,
};
use core::cell::Cell;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Range,
    BackgroundMode,
    BackgroundDraw,
    BuyArt,
    IntroArt,
}
pub struct Status(Cell<Option<Error>>);
impl Default for Status {
    fn default() -> Self {
        Self::new()
    }
}
impl Status {
    pub const fn new() -> Self {
        Self(Cell::new(None))
    }
    pub fn begin_frame(&self) {
        self.0.set(None)
    }
    pub fn error(&self) -> Option<Error> {
        self.0.get()
    }
    pub fn good(&self) -> bool {
        self.error().is_none()
    }
    fn fail(&self, error: Error) {
        if self.0.get().is_none() {
            self.0.set(Some(error));
        }
    }
}
/// Legacy byte-slice Canvas users retain the exact whole-file UI/fallback
/// behavior. Canvas copies the small immutable view locally, so glyph loops can
/// draw into the disjoint framebuffer without extending an owner borrow.
pub trait RenderAssets {
    fn range(&self, source_offset: usize, bytes: usize) -> Option<&[u8]>;
    fn background(&self, _id: usize) -> Option<&dyn BackgroundProvider> {
        None
    }
    fn background_error(&self) {}
    fn duel_intro(&self, pixels: &mut [u16; PIXELS], poll: &mut dyn FnMut()) -> bool;
    fn buy_icon(
        &self,
        pixels: &mut [u16; PIXELS],
        mode: Mode,
        x: i32,
        y: i32,
        poll: &mut dyn FnMut(),
    ) -> bool;
}
pub fn mode_background(mode: Mode) -> BackgroundMode {
    match mode {
        Mode::Base => BackgroundMode::Base,
        Mode::Train => BackgroundMode::Train,
        Mode::Duel => BackgroundMode::Duel,
        _ => BackgroundMode::Dead,
    }
}
/// Matches actual Canvas::draw_with_effects requests, including the explicit
/// Base background of custom Startup/Credits opened while a bonus is retained.
pub fn scene_background(app: &crate::app::App) -> BackgroundMode {
    if matches!(
        app.screen,
        crate::app::Screen::Startup | crate::app::Screen::Credits
    ) {
        BackgroundMode::Base
    } else {
        mode_background(app.game.mode)
    }
}
#[derive(Clone, Copy)]
pub struct BuyAssets<'a> {
    data: &'a [u8],
}
#[derive(Clone, Copy)]
pub struct IntroAssets<'a> {
    data: &'a [u8],
}
impl<'a> BuyAssets<'a> {
    pub fn validate(data: &'a [u8], poll: &mut dyn FnMut()) -> Result<Self, Error> {
        if data.get(..80) != Some(crate::feature_art::EXPECTED_HEADER.as_slice())
            || crate::feature_art::Pack::open_with_poll(data, poll).is_err()
        {
            return Err(Error::BuyArt);
        }
        Ok(Self { data })
    }
}
impl<'a> IntroAssets<'a> {
    pub fn validate(data: &'a [u8], poll: &mut dyn FnMut()) -> Result<Self, Error> {
        if data.get(..64) != Some(crate::feature_intro::EXPECTED_HEADER.as_slice())
            || crate::feature_intro::Pack::open_with_poll(data, poll).is_err()
        {
            return Err(Error::IntroArt);
        }
        Ok(Self { data })
    }
}
impl<'a, T: AsRef<[u8]> + ?Sized> RenderAssets for &'a T {
    fn range(&self, offset: usize, bytes: usize) -> Option<&[u8]> {
        (*self).as_ref().get(offset..offset.checked_add(bytes)?)
    }
    fn duel_intro(&self, pixels: &mut [u16; PIXELS], poll: &mut dyn FnMut()) -> bool {
        crate::feature_intro::draw_duel_plate(pixels, (*self).as_ref(), poll)
    }
    fn buy_icon(
        &self,
        pixels: &mut [u16; PIXELS],
        mode: Mode,
        x: i32,
        y: i32,
        poll: &mut dyn FnMut(),
    ) -> bool {
        crate::feature_art::draw_buy_icon_with_assets_and_poll(
            pixels,
            (*self).as_ref(),
            mode,
            x,
            y,
            poll,
        )
    }
}
/// All slices are independently immutable. Status is caller-owned and reset at
/// frame start; never submit a compact frame after a checked route fails.
#[derive(Clone, Copy)]
pub struct CompactAssets<'a> {
    bank: ResidentBank<'a>,
    background: &'a dyn BackgroundProvider,
    buy: BuyAssets<'a>,
    intro: IntroAssets<'a>,
    status: &'a Status,
}
impl<'a> CompactAssets<'a> {
    pub fn new(
        bank: ResidentBank<'a>,
        background: &'a dyn BackgroundProvider,
        buy: BuyAssets<'a>,
        intro: IntroAssets<'a>,
        status: &'a Status,
    ) -> Self {
        Self {
            bank,
            background,
            buy,
            intro,
            status,
        }
    }
    pub fn bank(self) -> ResidentBank<'a> {
        self.bank
    }
}
impl<'a> RenderAssets for CompactAssets<'a> {
    fn range(&self, offset: usize, bytes: usize) -> Option<&[u8]> {
        match self.bank.bytes(SourceOffset(offset), bytes) {
            Ok(b) => Some(b),
            Err(_) => {
                self.status.fail(Error::Range);
                None
            }
        }
    }
    fn background(&self, id: usize) -> Option<&dyn BackgroundProvider> {
        if id >= 4 {
            return None;
        }
        if self.background.mode().index() != id {
            self.status.fail(Error::BackgroundMode);
            None
        } else {
            Some(self.background)
        }
    }
    fn background_error(&self) {
        self.status.fail(Error::BackgroundDraw)
    }
    fn duel_intro(&self, pixels: &mut [u16; PIXELS], poll: &mut dyn FnMut()) -> bool {
        let bytes = self.intro.data;
        let result = if bytes.get(..64) == Some(crate::feature_intro::EXPECTED_HEADER.as_slice()) {
            crate::feature_intro::Pack::open_with_poll(bytes, &mut *poll)
                .and_then(|p| p.draw_with_poll(pixels, &mut *poll))
                .is_ok()
        } else {
            false
        };
        if !result {
            self.status.fail(Error::IntroArt)
        }
        result
    }
    fn buy_icon(
        &self,
        pixels: &mut [u16; PIXELS],
        mode: Mode,
        x: i32,
        y: i32,
        poll: &mut dyn FnMut(),
    ) -> bool {
        let index = match mode {
            Mode::Train => 0,
            Mode::Duel => 1,
            Mode::Collect => 2,
            _ => return false,
        };
        let bytes = self.buy.data;
        let result = if bytes.get(..80) == Some(crate::feature_art::EXPECTED_HEADER.as_slice()) {
            crate::feature_art::Pack::open_with_poll(bytes, &mut *poll)
                .and_then(|p| p.draw_with_poll(index, pixels, x, y, &mut *poll))
                .is_ok()
        } else {
            false
        };
        if !result {
            self.status.fail(Error::BuyArt)
        }
        result
    }
}
/// Speaker can retain this compact-base-only immutable borrow forever. The
/// descriptor table is static; no self-referential owned Mixer table is needed.
#[derive(Clone, Copy)]
pub struct AudioAssets<'a> {
    pub data: &'a [u8],
    pub descriptors: &'a [(usize, usize)],
    pub extras: ExtraClips,
}
#[derive(Clone, Copy)]
pub struct AudioSettings {
    pub volume: u8,
    pub sound: bool,
    pub music: bool,
}
impl<'a> AudioAssets<'a> {
    pub fn full(data: &'a [u8], extras: ExtraClips) -> Self {
        Self {
            data,
            descriptors: crate::assets::AUDIO,
            extras,
        }
    }
    pub fn compact(
        bank: ResidentBank<'a>,
        extras: ExtraClips,
    ) -> Result<Self, crate::asset_bank::FormatError> {
        Ok(Self {
            data: bank.audio_data(),
            descriptors: &BASE_AUDIO,
            extras: extra_audio(extras)?,
        })
    }
    pub fn mixer(self) -> Mixer<'a> {
        let mut m = Mixer::new(self.data, self.descriptors);
        m.set_extras(self.extras);
        m
    }
    pub fn configured_mixer(self, settings: AudioSettings) -> Mixer<'a> {
        let mut mixer = self.mixer();
        mixer.volume = settings.volume;
        mixer.sound = settings.sound;
        mixer.music_on = settings.music;
        mixer
    }
}
