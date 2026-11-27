//! GPIO-independent timing for the two physical grey buttons.
//!
//! `down[0]` is the large/left button; `down[1]` is the small/right button.
//! A hold is sent once while down, and consumes the release tap. A raw chord
//! consumes both presses until both buttons have been released and debounced.
//! The existing reset gesture remains strictly more than two seconds together,
//! followed by releasing either button.

pub const DEBOUNCE_MS: u32 = 24;
pub const HOLD_MS: u32 = 700;
pub const RESET_MS: u32 = 2_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    LeftTap,
    LeftHold,
    RightTap,
    RightHold,
    Reset,
}

pub struct Buttons {
    stable: [bool; 2],
    raw: [bool; 2],
    changed: [u32; 2],
    pressed: [u32; 2],
    sent: [bool; 2],
    both_at: Option<u32>,
    chord_consumed: bool,
}

impl Buttons {
    pub const fn new() -> Self {
        Self {
            stable: [false; 2],
            raw: [false; 2],
            changed: [0; 2],
            pressed: [0; 2],
            sent: [false; 2],
            both_at: None,
            chord_consumed: false,
        }
    }

    /// Sample normalized physical levels using the existing wrapping-ms clock.
    ///
    /// Events retain the firmware's left-before-right order. A reset is the
    /// sole event in that update; the caller should perform the hardware reset.
    pub fn update(&mut self, down: [bool; 2], now: u32) -> [Option<Event>; 2] {
        let mut events = [None; 2];
        if down == [true; 2] {
            if self.both_at.is_none() {
                self.both_at = Some(now);
            }
            self.chord_consumed = true;
            self.sent = [true; 2];
        } else if let Some(at) = self.both_at.take() {
            if now.wrapping_sub(at) > RESET_MS {
                events[0] = Some(Event::Reset);
                return events;
            }
        }

        for i in 0..2 {
            if down[i] != self.raw[i] {
                self.raw[i] = down[i];
                self.changed[i] = now;
            }
            if now.wrapping_sub(self.changed[i]) >= DEBOUNCE_MS && self.raw[i] != self.stable[i] {
                self.stable[i] = self.raw[i];
                if self.stable[i] {
                    self.pressed[i] = now;
                    // A newly debounced button must not rearm inside a chord.
                    self.sent[i] = self.chord_consumed;
                } else if !self.sent[i] && !self.chord_consumed {
                    events[i] = Some(if i == 0 {
                        Event::LeftTap
                    } else {
                        Event::RightTap
                    });
                }
            }
            if !self.chord_consumed
                && self.stable[i]
                && !self.sent[i]
                && now.wrapping_sub(self.pressed[i]) >= HOLD_MS
            {
                events[i] = Some(if i == 0 {
                    Event::LeftHold
                } else {
                    Event::RightHold
                });
                self.sent[i] = true;
            }
        }

        // Include the raw release debounce: a very short chord can end before
        // either button was stably down, so stable==up alone is insufficient.
        if self.chord_consumed
            && down == [false; 2]
            && self.stable == [false; 2]
            && self
                .changed
                .iter()
                .all(|&at| now.wrapping_sub(at) >= DEBOUNCE_MS)
        {
            self.chord_consumed = false;
        }
        events
    }
}

impl Default for Buttons {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: [Option<Event>; 2] = [None, None];

    fn only(event: Event) -> [Option<Event>; 2] {
        match event {
            Event::RightTap | Event::RightHold => [None, Some(event)],
            _ => [Some(event), None],
        }
    }

    #[test]
    fn tap_waits_for_both_debounce_edges_and_fires_once() {
        for i in 0..2 {
            let mut buttons = Buttons::new();
            let mut down = [false; 2];
            down[i] = true;
            assert_eq!(buttons.update(down, 0), NONE);
            assert_eq!(buttons.update(down, 23), NONE);
            assert_eq!(buttons.update(down, 24), NONE);
            assert_eq!(buttons.update([false; 2], 100), NONE);
            assert_eq!(buttons.update([false; 2], 123), NONE);
            let event = if i == 0 {
                Event::LeftTap
            } else {
                Event::RightTap
            };
            assert_eq!(buttons.update([false; 2], 124), only(event));
            assert_eq!(buttons.update([false; 2], 900), NONE);
        }
    }

    #[test]
    fn short_bounces_do_not_become_a_tap() {
        let mut buttons = Buttons::new();
        assert_eq!(buttons.update([true, false], 0), NONE);
        assert_eq!(buttons.update([false; 2], 10), NONE);
        assert_eq!(buttons.update([true, false], 20), NONE);
        assert_eq!(buttons.update([false; 2], 30), NONE);
        assert_eq!(buttons.update([false; 2], 60), NONE);
    }

    #[test]
    fn hold_fires_at_700ms_once_and_suppresses_release_tap() {
        for i in 0..2 {
            let mut buttons = Buttons::new();
            let mut down = [false; 2];
            down[i] = true;
            assert_eq!(buttons.update(down, 0), NONE);
            assert_eq!(buttons.update(down, 24), NONE);
            assert_eq!(buttons.update(down, 723), NONE);
            let event = if i == 0 {
                Event::LeftHold
            } else {
                Event::RightHold
            };
            assert_eq!(buttons.update(down, 724), only(event));
            assert_eq!(buttons.update(down, 2_000), NONE);
            assert_eq!(buttons.update([false; 2], 2_001), NONE);
            assert_eq!(buttons.update([false; 2], 2_025), NONE);
        }
    }

    #[test]
    fn hold_during_release_debounce_retains_previous_firmware_timing() {
        let mut buttons = Buttons::new();
        buttons.update([true, false], 0);
        buttons.update([true, false], 24);
        assert_eq!(buttons.update([false; 2], 701), NONE);
        assert_eq!(buttons.update([false; 2], 724), only(Event::LeftHold));
        assert_eq!(buttons.update([false; 2], 725), NONE);
    }

    #[test]
    fn short_chord_consumes_both_taps_and_rearms_after_release() {
        let mut buttons = Buttons::new();
        assert_eq!(buttons.update([true; 2], 0), NONE);
        assert_eq!(buttons.update([true; 2], 24), NONE);
        assert_eq!(buttons.update([false; 2], 100), NONE);
        assert_eq!(buttons.update([false; 2], 124), NONE);
        assert_eq!(buttons.update([false, true], 200), NONE);
        assert_eq!(buttons.update([false, true], 224), NONE);
        assert_eq!(buttons.update([false; 2], 300), NONE);
        assert_eq!(buttons.update([false; 2], 324), only(Event::RightTap));
    }

    #[test]
    fn long_chord_suppresses_holds_until_both_buttons_are_up() {
        for remaining in [[true, false], [false, true]] {
            let mut buttons = Buttons::new();
            assert_eq!(buttons.update([true; 2], 0), NONE);
            assert_eq!(buttons.update([true; 2], 24), NONE);
            assert_eq!(buttons.update([true; 2], 1_000), NONE);
            assert_eq!(buttons.update(remaining, 1_001), NONE);
            assert_eq!(buttons.update(remaining, 1_025), NONE);
            assert_eq!(buttons.update(remaining, 4_000), NONE);
            assert_eq!(buttons.update([false; 2], 4_001), NONE);
            assert_eq!(buttons.update([false; 2], 4_025), NONE);
            assert_eq!(buttons.update([true, false], 5_000), NONE);
            assert_eq!(buttons.update([true, false], 5_024), NONE);
            assert_eq!(buttons.update([true, false], 5_724), only(Event::LeftHold));
        }
    }

    #[test]
    fn chord_latch_survives_repressing_one_button() {
        let mut buttons = Buttons::new();
        for (now, down) in [
            (0, [true; 2]),
            (24, [true; 2]),
            (800, [false, true]),
            (824, [false, true]),
            (900, [true; 2]),
            (924, [true; 2]),
            (1_000, [true, false]),
            (1_024, [true, false]),
            (1_800, [false; 2]),
            (1_824, [false; 2]),
        ] {
            assert_eq!(buttons.update(down, now), NONE);
        }
    }

    #[test]
    fn raw_chord_shorter_than_debounce_still_consumes_release_bounces() {
        let mut buttons = Buttons::new();
        for (now, down) in [
            (0, [true; 2]),
            (5, [false; 2]),
            (10, [true, false]),
            (34, [true, false]),
            (40, [false; 2]),
            (64, [false; 2]),
        ] {
            assert_eq!(buttons.update(down, now), NONE);
        }
        assert_eq!(buttons.update([true, false], 100), NONE);
        assert_eq!(buttons.update([true, false], 124), NONE);
        assert_eq!(buttons.update([false; 2], 200), NONE);
        assert_eq!(buttons.update([false; 2], 224), only(Event::LeftTap));
    }

    #[test]
    fn joining_a_pending_single_press_consumes_both_buttons() {
        let mut buttons = Buttons::new();
        for (now, down) in [
            (0, [true, false]),
            (24, [true, false]),
            (100, [true; 2]),
            (110, [false, true]),
            (124, [false, true]),
            (134, [false, true]),
            (1_000, [false, true]),
            (1_100, [false; 2]),
            (1_124, [false; 2]),
        ] {
            assert_eq!(buttons.update(down, now), NONE);
        }
    }

    #[test]
    fn exactly_two_seconds_does_not_reset() {
        let mut buttons = Buttons::new();
        assert_eq!(buttons.update([true; 2], 0), NONE);
        assert_eq!(buttons.update([true; 2], 24), NONE);
        assert_eq!(buttons.update([true; 2], 2_000), NONE);
        assert_eq!(buttons.update([false, true], 2_000), NONE);
        assert_eq!(buttons.update([false; 2], 2_024), NONE);
        assert_eq!(buttons.update([false; 2], 2_048), NONE);
    }

    #[test]
    fn more_than_two_seconds_resets_only_when_either_button_releases() {
        for released in [[true, false], [false, true], [false; 2]] {
            let mut buttons = Buttons::new();
            assert_eq!(buttons.update([true; 2], 0), NONE);
            assert_eq!(buttons.update([true; 2], 24), NONE);
            assert_eq!(buttons.update([true; 2], 3_000), NONE);
            assert_eq!(buttons.update(released, 3_001), only(Event::Reset));
            assert_eq!(buttons.update(released, 3_002), NONE);
        }
    }

    #[test]
    fn hold_and_reset_timers_work_across_clock_wrap() {
        let start = u32::MAX - 100;
        let mut buttons = Buttons::new();
        buttons.update([false, true], start);
        buttons.update([false, true], start.wrapping_add(24));
        assert_eq!(
            buttons.update([false, true], start.wrapping_add(724)),
            only(Event::RightHold)
        );
        let mut buttons = Buttons::new();
        buttons.update([true; 2], start);
        buttons.update([true; 2], start.wrapping_add(24));
        assert_eq!(
            buttons.update([false; 2], start.wrapping_add(2_001)),
            only(Event::Reset)
        );
    }
}
