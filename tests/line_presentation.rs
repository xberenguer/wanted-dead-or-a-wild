use wanted_round::{
    line_presentation::{Actor, Error, Event},
    win_presentation::LineVariant,
};
const VARIANTS: [LineVariant; 7] = {
    use LineVariant::*;
    [
        Normal,
        SuperTurbo,
        TurboResult,
        TurboTrain,
        NormalMultiplier,
        TurboMultiplier,
        ManualIdle,
    ]
};
fn drain(a: &mut Actor, events: &mut Vec<Event>) {
    while let Some(e) = a.next_event().unwrap() {
        events.push(e)
    }
}
#[test]
fn every_path_and_material_matches_the_existing_42_original_shader_traces() {
    let bytes = include_bytes!("fixtures/line_presentation/shader-source.bin");
    assert_eq!(&bytes[..8], b"WLNT\x01\0\0\0");
    let count = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    assert_eq!(count, 42);
    let mut at = 12;
    for case in 0..count {
        let variant = VARIANTS[bytes[at] as usize];
        let paths = bytes[at + 1] as usize;
        let end = bytes[at + 2] as usize;
        let steps = bytes[at + 3] as usize;
        at += 4;
        let mut rows = [[4u8; 5]; 15];
        rows[..paths].fill([0; 5]);
        let mut a = Actor::new(variant, 31, 5, rows).unwrap();
        assert_eq!(a.paths(), (1 << paths) - 1);
        let mut events = Vec::new();
        drain(&mut a, &mut events);
        for tick in 0..steps {
            let dt = f64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
            let flags = [bytes[at + 8] != 0, bytes[at + 9] != 0, bytes[at + 10] != 0];
            at += 12;
            if tick == end {
                a.request_end().unwrap();
                drain(&mut a, &mut events)
            }
            for path in 0..paths {
                for segment in 0..4 {
                    a.begin_material_update(path, segment, dt).unwrap();
                    drain(&mut a, &mut events)
                }
            }
            let s = a.state();
            assert_eq!(
                [s.shown, s.erasing, s.removed],
                flags,
                "case{case} tick{tick}"
            );
            for path in 0..paths {
                for segment in 0..4 {
                    let x = f64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
                    let y = f64::from_le_bytes(bytes[at + 8..at + 16].try_into().unwrap());
                    at += 16;
                    let pose = a.pose(path, segment).unwrap();
                    assert!(
                        (pose.progress - x).abs() < 1e-12,
                        "case{case} tick{tick} path{path} seg{segment}: {} != {x}",
                        pose.progress
                    );
                    assert_eq!(f64::from(pose.direction), y)
                }
            }
        }
        assert!(events.iter().filter(|e| **e == Event::Removed).count() <= 1);
    }
    assert_eq!(at, bytes.len());
}
#[test]
fn natural_gate_pauses_before_show_and_committed_shader_fields_then_resumes_same_nt_loop() {
    let mut rows = [[4; 5]; 15];
    rows[0] = [0; 5];
    let mut a = Actor::new(LineVariant::TurboMultiplier, 31, 5, rows).unwrap();
    let mut events = Vec::new();
    for segment in 0..3 {
        a.begin_material_update(0, segment, 0.).unwrap();
        drain(&mut a, &mut events)
    }
    assert!(events.is_empty());
    a.begin_material_update(0, 3, 0.).unwrap();
    assert_eq!(a.next_event().unwrap(), Some(Event::GateReady));
    assert!(!a.state().shown);
    assert_eq!(a.pose(0, 3).unwrap().progress, 0.);
    assert_eq!(a.tween_values(0, 3).unwrap()[0], 1.);
    a.request_end().unwrap();
    assert_eq!(a.next_event().unwrap(), None);
    assert!(a.state().shown && a.state().erasing);
    assert_eq!(a.pose(0, 3).unwrap().progress, 0.);
    assert_eq!(a.pose(0, 3).unwrap().direction, 1);
    assert_eq!(a.pose(0, 2).unwrap().progress, 1.);
}
#[test]
fn clear_is_detachment_not_an_invented_completion_and_input_guards_preserve_state() {
    let rows = [[0; 5]; 15];
    let mut a = Actor::new(LineVariant::Normal, 31, 5, rows).unwrap();
    let before = a.state();
    assert_eq!(a.begin_material_update(0, 4, 0.016), Err(Error::Material));
    assert_eq!(a.begin_material_update(15, 0, 0.016), Err(Error::Material));
    assert_eq!(a.begin_material_update(0, 0, f64::NAN), Err(Error::Delta));
    assert_eq!(a.state(), before);
    a.clear();
    assert!(!a.state().attached);
    assert!(!a.state().removed);
    assert_eq!(a.next_event().unwrap(), None);
    a.override_fired().unwrap();
    assert_eq!(a.next_event().unwrap(), Some(Event::GateReady));
    assert!(!a.state().removed);
    a.begin_material_update(0, 0, 0.016).unwrap();
    assert_eq!(a.begin_material_update(0, 1, 0.016), Err(Error::Updating));
    let mut events = Vec::new();
    drain(&mut a, &mut events);
    assert!(events.is_empty());
}

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn byte(&mut self) -> u8 {
        let b = self.0[0];
        self.0 = &self.0[1..];
        b
    }
    fn short(&mut self) -> u16 {
        u16::from_le_bytes([self.byte(), self.byte()])
    }
    fn float(&mut self) -> f64 {
        let b = core::array::from_fn(|_| self.byte());
        f64::from_le_bytes(b)
    }
    fn table(&mut self, count: usize) -> Vec<[f64; 4]> {
        let n = self.byte();
        let unique: Vec<[f64; 4]> = (0..n)
            .map(|_| core::array::from_fn(|_| self.float()))
            .collect();
        (0..count).map(|_| unique[self.byte() as usize]).collect()
    }
}
fn flags(a: &Actor) -> u8 {
    let s = a.state();
    u8::from(s.shown)
        | (u8::from(s.ending) << 1)
        | (u8::from(s.erasing) << 2)
        | (u8::from(s.gate_ready) << 3)
        | (u8::from(s.removed) << 4)
        | (u8::from(s.attached) << 5)
}
fn table_matches(a: &Actor, expected: &[[f64; 4]], scope: &str) {
    for (i, want) in expected.iter().enumerate() {
        let v = a.tween_values(i / 4, i % 4).unwrap();
        let p = a.pose(i / 4, i % 4).unwrap();
        for (actual, expected) in [v[0], v[1], p.progress, f64::from(p.direction)]
            .into_iter()
            .zip(want)
        {
            assert!(
                (actual - expected).abs() < 1e-12,
                "{scope} material{i}: {actual} != {expected}"
            )
        }
    }
}
#[test]
fn literal_original_registration_futures_material_updates_and_clear_match_every_frame_and_callback()
{
    compare_registration(
        include_bytes!("fixtures/line_presentation/registration-source.bin"),
        189,
    );
}
#[test]
fn repeated_ends_match_original_cancellation_callbacks_and_captured_material_updates() {
    compare_registration(
        include_bytes!("fixtures/line_presentation/repeat-source.bin"),
        252,
    );
}
fn compare_registration(bytes: &[u8], expected_cases: u16) {
    assert_eq!(&bytes[..8], b"WLINSC01");
    let mut r = Reader(&bytes[8..]);
    let cases = r.short();
    assert_eq!(cases, expected_cases);
    let mut total_frames = 0;
    let mut total_callbacks = 0;
    for case in 0..cases {
        let variant = VARIANTS[r.byte() as usize];
        let paths = r.byte() as usize;
        let policy = r.byte();
        let nd = r.byte();
        let count = r.short();
        let cadence: Vec<_> = (0..nd).map(|_| r.float()).collect();
        let mut rows = [[4; 5]; 15];
        rows[..paths].fill([0; 5]);
        let mut actor = Actor::new(variant, 31, 5, rows).unwrap();
        let mut repeated = false;
        for frame in 0..count {
            let timers = r.byte();
            let nu = r.byte();
            let ne = r.byte();
            let frame_flags = r.byte();
            let updates: Vec<_> = (0..nu).map(|_| r.byte()).collect();
            let events: Vec<_> = (0..ne)
                .map(|_| {
                    let kind = r.byte();
                    let location = r.byte();
                    let flags = r.byte();
                    let table = r.table(paths * 4);
                    (kind, location, flags, table)
                })
                .collect();
            let expected = r.table(paths * 4);
            let scope = format!("case{case} {variant:?} paths{paths} policy{policy} frame{frame}");
            let mut at = 0;
            let mut callback = |actor: &mut Actor, location: u8| {
                while let Some(event) = actor.next_event().unwrap() {
                    let e = events
                        .get(at)
                        .unwrap_or_else(|| panic!("unexpected {event:?} in {scope}"));
                    assert_eq!(
                        (u8::from(event == Event::Removed), location, flags(actor)),
                        (e.0, e.1, e.2),
                        "{scope} callback{at}"
                    );
                    table_matches(actor, &e.3, &scope);
                    if event == Event::GateReady && policy == 0 {
                        actor.request_end().unwrap()
                    }
                    at += 1;
                }
            };
            if frame == 2 && (policy == 1 || policy == 3) {
                actor.request_end().unwrap();
                callback(&mut actor, 255);
            }
            if frame == 2 && policy == 2 {
                actor.clear();
            }
            if policy == 3 && actor.state().erasing && !repeated && !actor.state().removed {
                repeated = true;
                actor.request_end().unwrap();
                callback(&mut actor, 255);
            }
            for _ in 0..timers {
                actor.override_fired().unwrap();
                callback(&mut actor, 255)
            }
            for index in updates {
                actor
                    .begin_material_update(
                        index as usize / 4,
                        index as usize % 4,
                        cadence[frame as usize % cadence.len()],
                    )
                    .unwrap();
                callback(&mut actor, index)
            }
            assert_eq!(at, events.len(), "{scope} missing callbacks");
            assert_eq!(flags(&actor), frame_flags, "{scope} flags");
            table_matches(&actor, &expected, &scope);
            total_frames += 1;
            total_callbacks += at;
        }
    }
    assert!(r.0.is_empty());
    println!(
        "literal registration: {cases} cases, {total_frames} frames, {total_callbacks} callbacks"
    );
}

#[test]
fn actual_line_actor_draws_match_all_140_independent_original_png_rasters_without_clock_changes() {
    use wanted_round::win_assets::{self as art, Player, RowCache, SliceReader};
    fn crc(pixels: &[u16]) -> u32 {
        let mut c = !0u32;
        for b in pixels.iter().flat_map(|v| v.to_le_bytes()) {
            c ^= u32::from(b);
            for _ in 0..8 {
                c = (c >> 1) ^ if c & 1 != 0 { 0xedb88320 } else { 0 }
            }
        }
        !c
    }
    let reference = include_bytes!("fixtures/winfx/line-render-crc.u32le");
    let mut at = 0;
    let mut player = Player::open(
        SliceReader(include_bytes!("../assets/winfx/winline.bin")),
        &mut [],
    )
    .unwrap();
    let mut compressed = vec![0; player.max_compressed];
    let mut rows_cache = vec![0; art::ROW_CACHE_BYTES];
    let mut cache = RowCache::new(&mut rows_cache).unwrap();
    let backgrounds: Vec<Vec<u16>> = (0..2)
        .map(|pattern| {
            (0..466 * 466)
                .map(|i| {
                    let x = (i % 466) as u32;
                    let y = (i / 466) as u32;
                    if pattern == 0 {
                        ((((x * 7 + y * 3) & 31) << 11)
                            | (((x * 5 + y * 11) & 63) << 5)
                            | ((x * 13 + y * 17) & 31)) as u16
                    } else {
                        (((x * 131 + y * 73 + 0x4e19) ^ ((x + y) * 917)) & 65535) as u16
                    }
                })
                .collect()
        })
        .collect();
    for dy in [0, 55, -55, 110, -110, 220, -220] {
        let first = if dy >= 0 { 0 } else { 4 };
        let second = (first as i32 + dy / 55) as u8;
        let mut rows = [[if first == 0 { 4 } else { 0 }; 5]; 15];
        rows[0] = [first, second, second, second, second];
        let mask = rows[0]
            .iter()
            .enumerate()
            .fold(0, |m, (c, &r)| m | 1 << (usize::from(r) * 5 + c));
        let p0 = [111., if dy >= 0 { 130. } else { 350. }];
        let p1 = [172., p0[1] + dy as f32];
        let quad = art::line_quad(p0, p1);
        for direction in [1, -1] {
            for step in 0..5 {
                let mut actor = Actor::new(LineVariant::Normal, mask, 5, rows).unwrap();
                assert_eq!(actor.paths(), 1);
                let mut events = Vec::new();
                if direction > 0 {
                    actor
                        .begin_material_update(0, 0, step as f64 * 0.025)
                        .unwrap();
                    drain(&mut actor, &mut events)
                } else {
                    for segment in 0..4 {
                        actor.begin_material_update(0, segment, 0.4).unwrap();
                        drain(&mut actor, &mut events)
                    }
                    actor.request_end().unwrap();
                    actor.begin_material_update(0, 0, 0.).unwrap();
                    drain(&mut actor, &mut events);
                    actor
                        .begin_material_update(0, 0, (4 - step) as f64 * 0.025)
                        .unwrap();
                    drain(&mut actor, &mut events);
                }
                let before = (actor.state(), actor.tween_values(0, 0), actor.pose(0, 0));
                for background in &backgrounds {
                    let mut pixels = background.clone();
                    actor
                        .draw_material(
                            0,
                            0,
                            quad,
                            &mut player,
                            &mut pixels,
                            466,
                            466,
                            art::GRID,
                            &mut compressed,
                            &mut cache,
                        )
                        .unwrap();
                    let expected = u32::from_le_bytes(reference[at..at + 4].try_into().unwrap());
                    assert_eq!(
                        crc(&pixels),
                        expected,
                        "dy{dy} direction{direction} progress{}",
                        step as f64 * 0.25
                    );
                    at += 4;
                    assert_eq!(
                        (actor.state(), actor.tween_values(0, 0), actor.pose(0, 0)),
                        before
                    );
                }
            }
        }
    }
    assert_eq!(at, reference.len());
}

// Source event tuples are captured before shader fields commit, including
// callbacks nested inside an end call and constructor-time empty joins.
type RecordedEvent = (u8, u8, u8, Vec<[f64; 4]>);
fn recorded_events(r: &mut Reader<'_>, len: u8, materials: usize) -> Vec<RecordedEvent> {
    (0..len)
        .map(|_| {
            let kind = r.byte();
            let location = r.byte();
            let flags = r.byte();
            let poses = r.table(materials);
            (kind, location, flags, poses)
        })
        .collect()
}
fn lifecycle_callback(
    a: &mut Actor,
    event: Event,
    location: u8,
    events: &[RecordedEvent],
    at: &mut usize,
    policy: u8,
    scope: &str,
) {
    let expected = events
        .get(*at)
        .unwrap_or_else(|| panic!("unexpected {event:?} {scope}"));
    assert_eq!(
        (u8::from(event == Event::Removed), location, flags(a)),
        (expected.0, expected.1, expected.2),
        "{scope} callback{}",
        *at
    );
    table_matches(a, &expected.3, scope);
    *at += 1;
    if event == Event::GateReady && policy == 0 {
        for _ in 0..8 {
            a.request_end().unwrap();
            while let Some(nested) = a.next_command_event().unwrap() {
                lifecycle_callback(a, nested, location, events, at, policy, scope);
            }
        }
    }
}
#[test]
fn multiple_ends_and_empty_native_summaries_match_original_constructor_and_callback_lifetimes() {
    let bytes = include_bytes!("fixtures/line_presentation/lifecycle-source.bin");
    assert_eq!(&bytes[..8], b"WLINLC01");
    let mut r = Reader(&bytes[8..]);
    let cases = r.short();
    assert_eq!(cases, 630);
    let mut frames = 0;
    let mut callbacks = 0;
    for case in 0..cases {
        let variant = VARIANTS[r.byte() as usize];
        let requested = r.byte() as usize;
        let count = r.byte();
        let paths = r.byte() as usize;
        let policy = r.byte();
        let nd = r.byte();
        let length = r.short();
        let cadence: Vec<_> = (0..nd).map(|_| r.float()).collect();
        let mut rows = [[4; 5]; 15];
        rows[..requested].fill([0; 5]);
        let mut a = Actor::new(variant, 31, count, rows).unwrap();
        assert_eq!(a.paths().count_ones() as usize, paths);
        let n = r.byte();
        let initial_flags = r.byte();
        let initial_events = recorded_events(&mut r, n, paths * 4);
        let initial = r.table(paths * 4);
        let mut at = 0;
        let scope = format!(
            "lifecycle case{case} {variant:?} count{count} requested{requested} policy{policy}"
        );
        while let Some(event) = a.next_event().unwrap() {
            lifecycle_callback(&mut a, event, 255, &initial_events, &mut at, policy, &scope);
        }
        assert_eq!(at, initial_events.len(), "{scope} initial callbacks");
        assert_eq!(flags(&a), initial_flags, "{scope} initial flags");
        table_matches(&a, &initial, &scope);
        callbacks += at;
        for frame in 0..length {
            let timers = r.byte();
            let nu = r.byte();
            let ne = r.byte();
            let want_flags = r.byte();
            let updates: Vec<_> = (0..nu).map(|_| r.byte()).collect();
            let events = recorded_events(&mut r, ne, paths * 4);
            let poses = r.table(paths * 4);
            let mut at = 0;
            let frame_scope = format!("{scope} frame{frame}");
            if (frame == 1 && policy == 1) || (frame == 0 && policy == 2) {
                for _ in 0..if policy == 1 { 3 } else { 8 } {
                    a.request_end().unwrap();
                    while let Some(event) = a.next_command_event().unwrap() {
                        lifecycle_callback(
                            &mut a,
                            event,
                            255,
                            &events,
                            &mut at,
                            policy,
                            &frame_scope,
                        );
                    }
                }
            }
            for _ in 0..timers {
                a.override_fired().unwrap();
                while let Some(event) = a.next_event().unwrap() {
                    lifecycle_callback(&mut a, event, 255, &events, &mut at, policy, &frame_scope);
                }
            }
            for index in updates {
                a.begin_material_update(
                    index as usize / 4,
                    index as usize % 4,
                    cadence[frame as usize % cadence.len()],
                )
                .unwrap();
                while let Some(event) = a.next_event().unwrap() {
                    lifecycle_callback(
                        &mut a,
                        event,
                        index,
                        &events,
                        &mut at,
                        policy,
                        &frame_scope,
                    );
                }
            }
            assert_eq!(at, events.len(), "{frame_scope} callbacks");
            assert_eq!(flags(&a), want_flags, "{frame_scope} flags");
            table_matches(&a, &poses, &frame_scope);
            frames += 1;
            callbacks += at;
        }
    }
    assert!(r.0.is_empty());
    println!("multi/empty lifecycle: {cases} cases, {frames} frames, {callbacks} callbacks");
}
#[test]
fn end_capacity_refuses_before_mutation_and_in_place_admission_has_no_extra_clock() {
    let mut arena = Box::<Actor>::new_uninit();
    let a = Actor::initialize(
        &mut arena,
        LineVariant::TurboMultiplier,
        31,
        5,
        [[0; 5]; 15],
    )
    .unwrap();
    for _ in 0..8 {
        a.request_end().unwrap();
        assert_eq!(a.next_command_event().unwrap(), None);
    }
    let before = (a.state(), a.tween_values(0, 0), a.pose(0, 0));
    assert_eq!(a.request_end(), Err(Error::Capacity));
    assert_eq!((a.state(), a.tween_values(0, 0), a.pose(0, 0)), before);
    let mut events = Vec::new();
    for path in 0..15 {
        for seg in 0..4 {
            a.begin_material_update(path, seg, 0.).unwrap();
            drain(a, &mut events);
        }
    }
    assert_eq!(events.iter().filter(|&&e| e == Event::Removed).count(), 1);
    assert!(a.state().removed);
    assert_eq!(a.next_command_event().unwrap(), None);
    assert_eq!(a.next_event().unwrap(), None);
}
