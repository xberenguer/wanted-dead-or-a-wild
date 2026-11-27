//! Host checks of the actual production ownership protocol, not a copied model.
use super::*;
use std::{
    sync::{Mutex, MutexGuard, mpsc},
    thread,
    time::Duration,
};
static TEST_LOCK: Mutex<()> = Mutex::new(());
pub(super) fn new_pool() -> (MutexGuard<'static, ()>, FramePool) {
    let lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    assert!(!SNAPSHOT_HELD.load(Ordering::Acquire));
    for slot in &SLOTS {
        assert_eq!(slot.state.load(Ordering::Acquire), FREE);
        slot.valid_frame.store(false, Ordering::Relaxed);
    }
    INITIALIZED.store(false, Ordering::Relaxed);
    let a: Box<[u16; PIXELS]> = vec![0; PIXELS].into_boxed_slice().try_into().unwrap();
    let b: Box<[u16; PIXELS]> = vec![0; PIXELS].into_boxed_slice().try_into().unwrap();
    // Arrays intentionally live forever, matching the production adoption contract.
    let pool = unsafe { FramePool::new(Box::into_raw(a), Box::into_raw(b)) };
    (lock, pool)
}
fn marker(sequence: u16, index: usize) -> u16 {
    sequence
        .wrapping_mul(47)
        .wrapping_add((index as u16).wrapping_mul(29))
}
fn fill(frame: &mut DrawFrame<'_>, sequence: u16) {
    for (i, p) in frame.pixels().iter_mut().enumerate() {
        *p = marker(sequence, i)
    }
}
fn check(pixels: &[u16; PIXELS], sequence: u16) {
    for (i, &p) in pixels.iter().enumerate() {
        assert_eq!(p, marker(sequence, i), "sequence{sequence} pixel{i}")
    }
}
#[test]
fn guards_are_single_producer_not_send_or_sync() {
    trait AmbiguousSend<A> {
        fn check() {}
    }
    struct ImplementsSend;
    impl<T: ?Sized> AmbiguousSend<()> for T {}
    impl<T: ?Sized + Send> AmbiguousSend<ImplementsSend> for T {}
    let _ = <FramePool as AmbiguousSend<_>>::check;
    let _ = <SnapshotGuard as AmbiguousSend<_>>::check;
    trait AmbiguousSync<A> {
        fn check() {}
    }
    struct ImplementsSync;
    impl<T: ?Sized> AmbiguousSync<()> for T {}
    impl<T: ?Sized + Sync> AmbiguousSync<ImplementsSync> for T {}
    let _ = <FramePool as AmbiguousSync<_>>::check;
    let _ = <SnapshotGuard as AmbiguousSync<_>>::check;
}
#[test]
fn ready_reading_free_and_worker_guard_drop_orders_preserve_ownership() {
    let (_lock, mut pool) = new_pool();
    assert!(pool.snapshot().is_none());
    let mut a = pool.acquire().unwrap();
    fill(&mut a, 1);
    let ai = a.index();
    a.submit(Update::Full, 2);
    let pin = pool.snapshot().unwrap();
    assert_eq!(pin.index(), ai);
    assert_eq!(pin.sequence(), 1);
    check(pin.pixels(), 1);
    assert!(pool.snapshot().is_none());
    assert!(!pool.idle());
    let mut b = pool.acquire().unwrap();
    assert_ne!(b.index(), ai);
    fill(&mut b, 2);
    b.submit(Update::Reels, 2);
    let read = take_job().unwrap();
    assert_eq!(read.slot, ai);
    assert_eq!(read.job.brightness, 2);
    assert!(matches!(read.job.update, Update::Full));
    check(read.pixels(), 1);
    assert!(pool.acquire().is_none());
    drop(pin);
    assert!(pool.acquire().is_none());
    drop(read);
    let a = pool.acquire().unwrap();
    assert_eq!(a.index(), ai);
    drop(a);
    let read = take_job().unwrap();
    assert_eq!(read.pixels()[0], marker(2, 0));
    // Pin an already READING canvas; worker finishes first, then snapshot releases.
    let pin = pool.snapshot().unwrap();
    assert_eq!(pin.index(), read.slot);
    drop(read);
    check(pin.pixels(), 2);
    assert!(pool.idle());
    pool.wait_idle(|| panic!("held snapshot must not block flash drain"));
    drop(pin);
    // Pin a completed FREE canvas; a dropped unfinished draw of that same slot
    // invalidates it, so a future capture cannot expose partial rendering.
    let pin = pool.snapshot().unwrap();
    check(pin.pixels(), 2);
    drop(pin);
    let first = pool.acquire().unwrap();
    drop(first);
    let mut next = pool.acquire().unwrap();
    let invalid = next.index();
    next.pixels()[17] = 0xbeef;
    drop(next);
    if Some(invalid) != pool.last_frame {
        let expected = pool.last_frame;
        let mut next = pool.acquire().unwrap();
        assert_eq!(Some(next.index()), expected);
        next.pixels()[17] = 0xbeef;
        drop(next);
    }
    assert!(pool.snapshot().is_none());
    assert!(!SNAPSHOT_HELD.load(Ordering::Acquire));
    assert!(pool.idle());
}
struct Stop<'a>(&'a AtomicBool);
impl Drop for Stop<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release)
    }
}
#[test]
fn held_full_snapshot_survives_512_concurrent_other_buffer_frames() {
    let (_lock, mut pool) = new_pool();
    let mut first = pool.acquire().unwrap();
    fill(&mut first, 7);
    first.submit(Update::Full, 2);
    let pin = pool.snapshot().unwrap();
    let pinned = pin.index();
    // Worker may drain the pinned READY job while USB already reads its pixels.
    let done = AtomicBool::new(false);
    let (tx, rx) = mpsc::channel();
    thread::scope(|s| {
        let _stop = Stop(&done);
        s.spawn(|| {
            while !done.load(Ordering::Acquire) {
                if let Some(read) = take_job() {
                    let seq = read.job.sequence;
                    let data = read.pixels();
                    if seq == 1 {
                        check(data, 7)
                    } else {
                        check(data, seq as u16 + 6)
                    }
                    drop(read);
                    tx.send(seq).unwrap();
                } else {
                    thread::yield_now();
                }
            }
        });
        assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), 1);
        assert!(pool.idle());
        pool.wait_idle(|| panic!("snapshot is worker-idle"));
        for seq in 2..=513u32 {
            let mut draw = pool.acquire().unwrap();
            assert_ne!(draw.index(), pinned);
            fill(&mut draw, seq as u16 + 6);
            check(pin.pixels(), 7);
            draw.submit(Update::ReelsVs, 2);
            check(pin.pixels(), 7);
            assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), seq);
            check(pin.pixels(), 7);
        }
        done.store(true, Ordering::Release);
    });
    check(pin.pixels(), 7);
    assert!(pool.idle());
    let pinned_address = pin.pixels().as_ptr() as usize;
    drop(pin);
    // Release makes the formerly pinned allocation writable again, without copy.
    let mut found = false;
    for _ in 0..2 {
        let mut draw = pool.acquire().unwrap();
        if draw.pixels().as_ptr() as usize == pinned_address {
            found = true;
            draw.pixels()[0] = 0x1234;
        }
        drop(draw);
    }
    assert!(found);
    assert!(pool.idle());
}
#[test]
fn snapshot_cas_races_worker_completion_1024_times_without_losing_pin() {
    let (_lock, mut pool) = new_pool();
    let (ready_tx, ready_rx) = mpsc::channel();
    let (go_tx, go_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    thread::scope(|s| {
        s.spawn(move || {
            for seq in 1..=1024u32 {
                let deadline = std::time::Instant::now() + Duration::from_secs(3);
                let read = loop {
                    if let Some(r) = take_job() {
                        break r;
                    }
                    assert!(
                        std::time::Instant::now() < deadline,
                        "queued worker timeout"
                    );
                    thread::yield_now();
                };
                assert_eq!(read.job.sequence, seq);
                assert_eq!(read.pixels()[0], seq as u16);
                ready_tx.send(seq).unwrap();
                assert_eq!(go_rx.recv_timeout(Duration::from_secs(3)).unwrap(), seq);
                if seq % 3 == 0 {
                    thread::yield_now();
                }
                drop(read);
                done_tx.send(seq).unwrap();
            }
        });
        for seq in 1..=1024u32 {
            let mut draw = pool.acquire().unwrap();
            draw.pixels()[0] = seq as u16;
            draw.pixels()[PIXELS - 1] = !(seq as u16);
            draw.submit(Update::Reels, 2);
            assert_eq!(ready_rx.recv_timeout(Duration::from_secs(3)).unwrap(), seq);
            go_tx.send(seq).unwrap();
            if seq % 2 == 0 {
                thread::yield_now();
            }
            let pin = pool.snapshot().unwrap();
            assert_eq!(pin.sequence(), seq);
            assert_eq!(pin.pixels()[0], seq as u16);
            assert_eq!(done_rx.recv_timeout(Duration::from_secs(3)).unwrap(), seq);
            assert_eq!(pin.pixels()[PIXELS - 1], !(seq as u16));
            assert_eq!(
                SLOTS[pin.index()].state.load(Ordering::Acquire),
                PINNED | FREE
            );
            assert!(pool.idle());
            drop(pin);
            assert_eq!(
                SLOTS[pool.last_frame.unwrap()]
                    .state
                    .load(Ordering::Acquire),
                FREE
            );
        }
    });
    assert!(pool.idle());
}
#[test]
fn source_crc_matches_independent_bitwise_all_values_while_other_slot_mutates() {
    let mut known = !0u32;
    for b in b"123456789" {
        known = crc32_byte(known, *b);
    }
    assert_eq!(!known, 0xcbf4_3926);
    let (_lock, mut pool) = new_pool();
    let mut first = pool.acquire().unwrap();
    for (i, p) in first.pixels().iter_mut().enumerate() {
        *p = (i as u16).wrapping_mul(709);
    }
    first.submit(Update::Full, 2);
    let pin = pool.snapshot().unwrap();
    let pinned = pin.index();
    // Independent bit-at-a-time oracle visits every value at least three times.
    let mut expected = !0u32;
    for &word in pin.pixels() {
        for b in word.to_le_bytes() {
            expected ^= u32::from(b);
            for _ in 0..8 {
                expected = (expected >> 1) ^ if expected & 1 != 0 { 0xedb8_8320 } else { 0 };
            }
        }
    }
    expected = !expected;
    let done = AtomicBool::new(false);
    let mut polls = 0;
    let mut submitted = 0u32;
    let result = thread::scope(|s| {
        let _stop = Stop(&done);
        s.spawn(|| {
            loop {
                if let Some(read) = take_job() {
                    if read.job.sequence != 1 {
                        let marker = 0x9000u16.wrapping_add((read.job.sequence - 2) as u16);
                        assert_eq!(read.pixels()[0], marker);
                        assert_eq!(read.pixels()[PIXELS - 1], !marker);
                    }
                    drop(read);
                } else if done.load(Ordering::Acquire) {
                    break;
                } else {
                    thread::yield_now();
                }
            }
        });
        let result = pin.crc32_le(|| {
            polls += 1;
            if let Some(mut frame) = pool.acquire() {
                assert_ne!(frame.index(), pinned);
                let marker = 0x9000u16.wrapping_add(submitted as u16);
                frame.pixels()[0] = marker;
                frame.pixels()[PIXELS - 1] = !marker;
                frame.submit(Update::Reels, 2);
                submitted += 1;
            }
            thread::yield_now();
        });
        done.store(true, Ordering::Release);
        result
    });
    assert_eq!(result, expected);
    assert_eq!(polls, PIXELS.div_ceil(256));
    assert!(submitted > 0);
    assert!(pool.idle());
    drop(pin);
}
