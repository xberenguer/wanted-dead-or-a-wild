//! Bounded outcome actions backed by the private Mbed TLS AES-256 CTR-DRBG.
//!
//! The entropy adapter must qualify its physical source before returning bytes.
//! Host test entropy is explicitly synthetic; this service cannot establish a
//! hardware min-entropy claim. Never serialize its state or use Replay as a
//! fallback. Native callers must use the transactional Game/App word APIs.
use core::{ffi::c_void, marker::PhantomData, ptr::NonNull};

use crate::outcome_random::Words;
pub mod controller;

pub const ENTROPY_BYTES: usize = 48;
pub const ACTION_BYTES: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntropyError {
    Unavailable,
    SourceConfiguration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Source(EntropyError),
    RepeatedEntropy,
    CallbackContract,
    Reentered,
    Exhausted,
    CounterExhausted,
    Crypto(i32),
    Abi,
}

/// Fill exactly 48 freshly qualified entropy bytes or fail. Implementations
/// must not panic (this callback crosses a C ABI) or silently substitute bytes.
pub trait Entropy {
    fn fill(&mut self, output: &mut [u8; ENTROPY_BYTES]) -> Result<(), EntropyError>;
}

type EntropyCallback = unsafe extern "C" fn(*mut c_void, *mut u8, usize) -> i32;
unsafe extern "C" {
    fn wanted_rng_bridge_abi() -> u32;
    fn wanted_rng_bridge_context_size() -> usize;
    fn wanted_rng_bridge_init(storage: *mut c_void);
    fn wanted_rng_bridge_seed(
        storage: *mut c_void,
        entropy: EntropyCallback,
        source: *mut c_void,
    ) -> i32;
    fn wanted_rng_bridge_generate(storage: *mut c_void, output: *mut u8) -> i32;
    fn wanted_rng_bridge_free(storage: *mut c_void);
    fn wanted_rng_bridge_wipe(storage: *mut c_void, size: usize);
    #[cfg(feature = "rng-self-test")]
    fn wanted_rng_bridge_self_test() -> i32;
}

fn wipe(bytes: &mut [u8]) {
    // The upstream zeroization function uses volatile writes/compiler barriers.
    unsafe { wanted_rng_bridge_wipe(bytes.as_mut_ptr().cast(), bytes.len()) }
}

/// Opaque, aligned C context. Borrowed separately from the movable service so
/// Mbed TLS never retains a pointer into a Rust value that can subsequently move.
#[repr(C, align(16))]
pub struct ContextStorage {
    bytes: [u8; 1024],
}
impl ContextStorage {
    pub const fn new() -> Self {
        Self { bytes: [0; 1024] }
    }
}
impl Default for ContextStorage {
    fn default() -> Self {
        Self::new()
    }
}
impl Drop for ContextStorage {
    fn drop(&mut self) {
        wipe(&mut self.bytes);
    }
}

/// Stable callback owner. Neither the source nor any captured entropy is
/// exposed while a service borrows this slot. A latched source fault survives
/// dropping/recreating a service with the same slot.
pub struct EntropySlot<E: Entropy> {
    source: E,
    fault: Option<Fault>,
    in_callback: bool,
    captures: u64,
    previous: [u8; ENTROPY_BYTES],
    has_previous: bool,
}
impl<E: Entropy> EntropySlot<E> {
    pub const fn new(source: E) -> Self {
        Self {
            source,
            fault: None,
            in_callback: false,
            captures: 0,
            previous: [0; ENTROPY_BYTES],
            has_previous: false,
        }
    }
}
impl<E: Entropy> Drop for EntropySlot<E> {
    fn drop(&mut self) {
        wipe(&mut self.previous);
    }
}

unsafe extern "C" fn capture<E: Entropy>(owner: *mut c_void, output: *mut u8, len: usize) -> i32 {
    if owner.is_null() {
        return -1;
    }
    // Safety: seed stores the stable, exclusively borrowed EntropySlot pointer.
    // The source and context outlive all C calls and the service's destructor.
    let slot = unsafe { &mut *owner.cast::<EntropySlot<E>>() };
    if output.is_null() || len != ENTROPY_BYTES {
        slot.fault.get_or_insert(Fault::CallbackContract);
        return -1;
    }
    // C's seed scratch can be uninitialized. Initialize before constructing a
    // Rust reference: a safe Entropy implementation is permitted to read it.
    unsafe { core::ptr::write_bytes(output, 0, ENTROPY_BYTES) };
    let bytes = unsafe { &mut *output.cast::<[u8; ENTROPY_BYTES]>() };
    if slot.fault.is_some() || slot.in_callback {
        slot.fault.get_or_insert(Fault::Reentered);
        wipe(bytes);
        return -1;
    }
    let Some(captures) = slot.captures.checked_add(1) else {
        slot.fault = Some(Fault::CounterExhausted);
        return -1;
    };
    slot.in_callback = true;
    let result = slot.source.fill(bytes);
    slot.in_callback = false;
    if let Err(error) = result {
        slot.fault = Some(Fault::Source(error));
    } else if bytes.chunks_exact(4).all(|word| word == &bytes[..4])
        || (slot.has_previous && *bytes == slot.previous)
    {
        // Obvious stuck/replayed-block fuse, NOT physical entropy qualification.
        slot.fault = Some(Fault::RepeatedEntropy);
    }
    if slot.fault.is_some() {
        wipe(bytes);
        wipe(&mut slot.previous);
        slot.has_previous = false;
        return -1;
    }
    slot.previous.copy_from_slice(bytes);
    slot.has_previous = true;
    slot.captures = captures;
    0
}

/// Owns a cryptographic stream and a bounded, non-reusable action reservoir.
/// Exclusive lifetime borrows keep the external C context and callback owner
/// stationary. Raw pointers avoid retagging a cached C pointer via a new Rust
/// mutable reference; no Send/Sync implementation is provided.
pub struct Service<'a, E: Entropy> {
    context: NonNull<ContextStorage>,
    entropy: NonNull<EntropySlot<E>>,
    reservoir: [u8; ACTION_BYTES],
    cursor: usize,
    generated: bool,
    action_open: bool,
    live: bool,
    fault: Option<Fault>,
    _owners: PhantomData<&'a mut (ContextStorage, EntropySlot<E>)>,
}

impl<'a, E: Entropy> Service<'a, E> {
    pub fn new(
        context: &'a mut ContextStorage,
        entropy: &'a mut EntropySlot<E>,
    ) -> Result<Self, Fault> {
        let mut this = Self {
            context: NonNull::from(context),
            entropy: NonNull::from(entropy),
            reservoir: [0; ACTION_BYTES],
            cursor: 0,
            generated: false,
            action_open: false,
            live: false,
            fault: None,
            _owners: PhantomData,
        };
        if let Some(error) = this.source_fault() {
            return Err(this.fail(error));
        }
        unsafe {
            if wanted_rng_bridge_abi() != 1 || wanted_rng_bridge_context_size() > 1024 {
                return Err(this.fail(Fault::Abi));
            }
            wanted_rng_bridge_init(this.context.as_ptr().cast());
        }
        this.live = true;
        let result = unsafe {
            wanted_rng_bridge_seed(
                this.context.as_ptr().cast(),
                capture::<E>,
                this.entropy.as_ptr().cast(),
            )
        };
        if result != 0 {
            let error = this.source_fault().unwrap_or(Fault::Crypto(result));
            return Err(this.fail(error));
        }
        Ok(this)
    }

    fn source_fault(&self) -> Option<Fault> {
        unsafe { self.entropy.as_ref().fault }
    }

    pub fn health(&self) -> Result<(), Fault> {
        match self.fault.or_else(|| self.source_fault()) {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    /// Successful 48-byte source captures, including initial seeding. Contains
    /// no seed, entropy bytes, key or internal generator state.
    pub fn entropy_captures(&self) -> u64 {
        unsafe { self.entropy.as_ref().captures }
    }

    pub fn begin_action(&mut self) -> Result<Action<'_, 'a, E>, Fault> {
        self.health()?;
        if self.action_open {
            return Err(self.fail(Fault::Reentered));
        }
        self.cursor = 0;
        self.generated = false;
        self.action_open = true;
        Ok(Action { service: self })
    }

    fn fail(&mut self, error: Fault) -> Fault {
        let fault = *self.fault.get_or_insert(error);
        unsafe { wipe(&mut self.entropy.as_mut().previous) };
        self.clear();
        fault
    }

    fn clear(&mut self) {
        wipe(&mut self.reservoir);
        if self.live {
            unsafe { wanted_rng_bridge_free(self.context.as_ptr().cast()) };
            self.live = false;
        }
        // Wipe the entire opaque allocation, including alignment padding.
        unsafe { wanted_rng_bridge_wipe(self.context.as_ptr().cast(), 1024) };
    }
}

impl<E: Entropy> Drop for Service<'_, E> {
    fn drop(&mut self) {
        self.clear();
    }
}

pub struct Action<'s, 'a, E: Entropy> {
    service: &'s mut Service<'a, E>,
}

impl<E: Entropy> Words for Action<'_, '_, E> {
    type Error = Fault;
    fn check_ready(&self) -> Result<(), Fault> {
        self.service.health()
    }

    fn prepare(&mut self) -> Result<(), Fault> {
        let service = &mut *self.service;
        service.health()?;
        if !service.generated {
            // PR_ON requests a fresh 48-byte entropy capture for this action.
            // No-draw ticks/navigation never generate a reservoir or reseed.
            let result = unsafe {
                wanted_rng_bridge_generate(
                    service.context.as_ptr().cast(),
                    service.reservoir.as_mut_ptr(),
                )
            };
            if result != 0 {
                let error = service.source_fault().unwrap_or(Fault::Crypto(result));
                return Err(service.fail(error));
            }
            service.generated = true;
        }
        Ok(())
    }

    fn next_word(&mut self) -> Result<u32, Fault> {
        self.prepare()?;
        let service = &mut *self.service;
        if service.cursor == ACTION_BYTES {
            return Err(service.fail(Fault::Exhausted));
        }
        let offset = service.cursor;
        let value = u32::from_le_bytes(service.reservoir[offset..offset + 4].try_into().unwrap());
        wipe(&mut service.reservoir[offset..offset + 4]);
        service.cursor += 4;
        Ok(value)
    }
}

impl<E: Entropy> Drop for Action<'_, '_, E> {
    fn drop(&mut self) {
        wipe(&mut self.service.reservoir);
        self.service.cursor = 0;
        self.service.generated = false;
        self.service.action_open = false;
    }
}

#[cfg(feature = "rng-self-test")]
pub fn primitive_self_test() -> Result<(), Fault> {
    match unsafe { wanted_rng_bridge_self_test() } {
        0 => Ok(()),
        error => Err(Fault::Crypto(error)),
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::{
        app::{App, Screen},
        game::{Game, Mode, Phase},
    };

    // Deliberately synthetic entropy for deterministic host tests ONLY.
    #[derive(Default)]
    struct Source {
        calls: u64,
        fail_at: Option<u64>,
        stuck_at: Option<u64>,
        repeat_at: Option<u64>,
    }
    impl Entropy for Source {
        fn fill(&mut self, output: &mut [u8; 48]) -> Result<(), EntropyError> {
            self.calls += 1;
            if self.fail_at == Some(self.calls) {
                output.fill(0xa5); // Failed partial writes must be wiped.
                return Err(EntropyError::Unavailable);
            }
            if self.stuck_at == Some(self.calls) {
                output.fill(0x33);
            } else {
                let call = self.calls - u64::from(self.repeat_at == Some(self.calls));
                for (i, byte) in output.iter_mut().enumerate() {
                    *byte = (i as u8)
                        .wrapping_add((call as u8).wrapping_mul(37))
                        .rotate_left((i % 3) as u32);
                }
            }
            Ok(())
        }
    }

    #[cfg(feature = "rng-self-test")]
    #[test]
    fn actual_upstream_known_answer_tests_through_the_rust_abi() {
        assert_eq!(primitive_self_test(), Ok(()));
        assert!(
            unsafe { wanted_rng_bridge_context_size() } <= core::mem::size_of::<ContextStorage>()
        );
        assert_eq!(core::mem::align_of::<ContextStorage>(), 16);
    }

    #[test]
    fn each_drawing_action_reseeds_and_no_draw_actions_do_not() {
        let mut context = ContextStorage::new();
        let mut slot = EntropySlot::new(Source::default());
        let mut service = Service::new(&mut context, &mut slot).unwrap();
        assert_eq!(service.entropy_captures(), 1);
        for _ in 0..100 {
            drop(service.begin_action().unwrap());
        }
        assert_eq!(service.entropy_captures(), 1);
        for count in 2..12 {
            let mut action = service.begin_action().unwrap();
            action.check_ready().unwrap();
            for _ in 0..256 {
                action.next_word().unwrap();
            }
            drop(action);
            assert_eq!(service.entropy_captures(), count);
            assert!(service.reservoir.iter().all(|&v| v == 0));
        }
        drop(service);
        assert!(context.bytes.iter().all(|&v| v == 0));
        assert_eq!(slot.source.calls, 11);
    }

    #[test]
    fn consumed_and_unused_reservoir_bytes_are_wiped_and_never_reused() {
        let mut context = ContextStorage::new();
        let mut slot = EntropySlot::new(Source::default());
        let mut service = Service::new(&mut context, &mut slot).unwrap();
        let mut first = service.begin_action().unwrap();
        first.next_word().unwrap();
        assert!(first.service.reservoir[..4].iter().all(|&v| v == 0));
        let discarded = u32::from_le_bytes(first.service.reservoir[4..8].try_into().unwrap());
        drop(first);
        assert!(service.reservoir.iter().all(|&v| v == 0));
        let value = service.begin_action().unwrap().next_word().unwrap();
        // A fixed synthetic-input regression case, not an output quality test.
        assert_ne!(value, discarded);
        assert_eq!(service.entropy_captures(), 3);
    }

    #[test]
    fn movable_handle_keeps_borrowed_callback_and_context_addresses_stable() {
        let mut context = ContextStorage::new();
        let mut slot = EntropySlot::new(Source::default());
        let service = Service::new(&mut context, &mut slot).unwrap();
        let mut handles = std::vec::Vec::new();
        handles.push(service);
        let mut service = std::hint::black_box(handles.pop().unwrap());
        for _ in 0..20 {
            service.begin_action().unwrap().next_word().unwrap();
        }
        assert_eq!(service.entropy_captures(), 21);
    }

    #[test]
    fn seed_source_failure_wipes_context_and_cannot_be_silently_reinitialized() {
        let mut context = ContextStorage::new();
        let mut slot = EntropySlot::new(Source {
            fail_at: Some(1),
            ..Source::default()
        });
        assert_eq!(
            Service::new(&mut context, &mut slot).err(),
            Some(Fault::Source(EntropyError::Unavailable))
        );
        assert!(context.bytes.iter().all(|&v| v == 0));
        assert_eq!(slot.source.calls, 1);
        assert_eq!(
            Service::new(&mut context, &mut slot).err(),
            Some(Fault::Source(EntropyError::Unavailable))
        );
        assert_eq!(slot.source.calls, 1);
    }

    #[test]
    fn reseed_failure_latches_and_wipes_partial_output_context_and_entropy_history() {
        let mut context = ContextStorage::new();
        let mut slot = EntropySlot::new(Source {
            fail_at: Some(2),
            ..Source::default()
        });
        let mut service = Service::new(&mut context, &mut slot).unwrap();
        let error = Fault::Source(EntropyError::Unavailable);
        let mut action = service.begin_action().unwrap();
        assert_eq!(action.next_word(), Err(error));
        assert_eq!(action.next_word(), Err(error));
        assert!(action.service.reservoir.iter().all(|&v| v == 0));
        drop(action);
        assert_eq!(service.begin_action().err(), Some(error));
        drop(service);
        assert!(context.bytes.iter().all(|&v| v == 0));
        assert!(slot.previous.iter().all(|&v| v == 0));
        assert_eq!(slot.source.calls, 2);
    }

    #[test]
    fn stuck_and_consecutive_replayed_blocks_fail_closed() {
        for source in [
            Source {
                stuck_at: Some(1),
                ..Source::default()
            },
            Source {
                stuck_at: Some(2),
                ..Source::default()
            },
            Source {
                repeat_at: Some(2),
                ..Source::default()
            },
        ] {
            let mut context = ContextStorage::new();
            let mut slot = EntropySlot::new(source);
            match Service::new(&mut context, &mut slot) {
                Err(error) => assert_eq!(error, Fault::RepeatedEntropy),
                Ok(mut service) => assert_eq!(
                    service.begin_action().unwrap().next_word(),
                    Err(Fault::RepeatedEntropy)
                ),
            }
            assert!(context.bytes.iter().all(|&v| v == 0));
        }
    }

    #[test]
    fn reservoir_exhaustion_is_permanent_instead_of_refilling_the_same_action() {
        let mut context = ContextStorage::new();
        let mut slot = EntropySlot::new(Source::default());
        let mut service = Service::new(&mut context, &mut slot).unwrap();
        let mut action = service.begin_action().unwrap();
        for _ in 0..256 {
            action.next_word().unwrap();
        }
        assert_eq!(action.next_word(), Err(Fault::Exhausted));
        assert_eq!(action.check_ready(), Err(Fault::Exhausted));
        drop(action);
        assert_eq!(service.entropy_captures(), 2);
        assert_eq!(service.begin_action().err(), Some(Fault::Exhausted));
        drop(service);
        assert!(context.bytes.iter().all(|&v| v == 0));
        assert!(slot.previous.iter().all(|&v| v == 0));
    }

    #[test]
    fn a_forgotten_action_latches_reentry_on_the_next_attempt() {
        let mut context = ContextStorage::new();
        let mut slot = EntropySlot::new(Source::default());
        let mut service = Service::new(&mut context, &mut slot).unwrap();
        let mut action = service.begin_action().unwrap();
        action.next_word().unwrap();
        core::mem::forget(action);
        assert_eq!(service.begin_action().err(), Some(Fault::Reentered));
        assert!(service.reservoir.iter().all(|&v| v == 0));
        assert_eq!(service.begin_action().err(), Some(Fault::Reentered));
    }

    #[test]
    fn callback_contract_and_capture_counter_refuse_bad_requests() {
        let mut slot = EntropySlot::new(Source::default());
        let mut output = [0x55; 48];
        let owner = (&mut slot as *mut EntropySlot<Source>).cast();
        assert_eq!(
            unsafe { capture::<Source>(owner, output.as_mut_ptr(), 47) },
            -1
        );
        assert_eq!(slot.fault, Some(Fault::CallbackContract));
        assert_eq!(output, [0x55; 48]);
        assert_eq!(slot.source.calls, 0);
        let mut slot = EntropySlot::new(Source::default());
        slot.captures = u64::MAX;
        let owner = (&mut slot as *mut EntropySlot<Source>).cast();
        assert_eq!(
            unsafe { capture::<Source>(owner, output.as_mut_ptr(), 48) },
            -1
        );
        assert_eq!(slot.fault, Some(Fault::CounterExhausted));
        assert_eq!(slot.source.calls, 0);
        assert_eq!(output, [0; 48]);
    }

    #[test]
    fn actual_service_failure_keeps_the_entire_wager_and_autoplay_transaction() {
        for autoplay in [false, true] {
            let mut context = ContextStorage::new();
            let mut slot = EntropySlot::new(Source {
                fail_at: Some(3),
                ..Source::default()
            });
            let mut service = Service::new(&mut context, &mut slot).unwrap();
            let mut app = App::new_with_words(99, &mut service.begin_action().unwrap()).unwrap();
            app.start_autoplay(if autoplay { 7 } else { u16::MAX });
            let before = std::format!("{app:?}");
            let mut words = service.begin_action().unwrap();
            let result = if autoplay {
                app.tick_with_words(150, &mut words).map(|_| ())
            } else {
                app.large_button_with_words(false, 150, &mut words)
            };
            assert_eq!(result, Err(Fault::Source(EntropyError::Unavailable)));
            assert_eq!(std::format!("{app:?}"), before);
            app.screen = Screen::Confirm;
            app.confirm = Mode::Train;
            app.buy_armed = true;
            let before = std::format!("{app:?}");
            assert_eq!(
                app.large_button_with_words(false, 200, &mut words),
                Err(Fault::Source(EntropyError::Unavailable))
            );
            assert_eq!(std::format!("{app:?}"), before);
        }
    }

    #[test]
    fn all_modes_complete_using_the_actual_crypto_service_without_replay_draws() {
        for mode in [Mode::Base, Mode::Train, Mode::Duel, Mode::Collect] {
            let mut context = ContextStorage::new();
            let mut slot = EntropySlot::new(Source::default());
            let mut service = Service::new(&mut context, &mut slot).unwrap();
            let mut game =
                Game::new_with_words(0x777, &mut service.begin_action().unwrap()).unwrap();
            game.credits = 1_000_000_000;
            let replay_state = game.rng;
            let mut now = 100;
            for _ in 0..25 {
                if mode == Mode::Base {
                    assert!(
                        game.spin_with_words(now, &mut service.begin_action().unwrap())
                            .unwrap()
                    );
                } else {
                    assert!(
                        game.buy_with_words(mode, now, &mut service.begin_action().unwrap())
                            .unwrap()
                    );
                }
                for _ in 0..10_000 {
                    now += 500;
                    if game.mode == Mode::Base && game.phase == Phase::Ready {
                        break;
                    }
                    game.activate_with_words(now, &mut service.begin_action().unwrap())
                        .unwrap();
                    game.tick_with_words(now, &mut service.begin_action().unwrap())
                        .unwrap();
                }
                assert_eq!(game.mode, Mode::Base);
                assert_eq!(game.phase, Phase::Ready);
                assert_eq!(
                    game.rng, replay_state,
                    "device outcome path consumed legacy replay RNG"
                );
            }
            assert!(service.entropy_captures() > 25);
            assert_eq!(service.health(), Ok(()));
        }
    }
}
