#[path = "../firmware/src/boot_identity.rs"]
mod boot_identity;
use boot_identity::{FRAME_BYTES, Facts, Input, ProbeError, Receiver, TIMEOUT_MS};
const FRAMES: &[u8] = include_bytes!("fixtures/boot_identity/frames.bin");
const NONCES: &[u8] = include_bytes!("fixtures/boot_identity/nonces.bin");

fn feed(rx: &mut Receiver, bytes: &[u8], start: u32) -> Vec<Input> {
    bytes
        .iter()
        .enumerate()
        .map(|(i, b)| rx.feed(*b, start.wrapping_add(i as u32)))
        .collect()
}
fn delivered(events: &[Input]) -> Vec<[u8; 16]> {
    events
        .iter()
        .filter_map(|x| match x {
            Input::Nonce(n) => Some(*n),
            _ => None,
        })
        .collect()
}
fn controls(events: &[Input]) -> Vec<u8> {
    events
        .iter()
        .filter_map(|x| match x {
            Input::Control(c) => Some(*c),
            _ => None,
        })
        .collect()
}

#[test]
fn thousand_independent_planner_frames_decode_exact_nonce_once() {
    assert_eq!(FRAME_BYTES, 192);
    let mut rx = Receiver::new();
    let events = feed(&mut rx, FRAMES, 0);
    assert!(controls(&events).is_empty());
    assert_eq!(delivered(&events).len(), 1000);
    for (actual, expected) in delivered(&events).iter().zip(NONCES.chunks_exact(16)) {
        assert_eq!(actual, expected);
    }
}

#[test]
fn every_truncated_prefix_is_inert_and_timeout_recovers() {
    let frame = &FRAMES[..FRAME_BYTES];
    for cut in 0..FRAME_BYTES {
        let mut rx = Receiver::new();
        let result = feed(&mut rx, &frame[..cut], 10);
        assert!(delivered(&result).is_empty());
        assert!(controls(&result).is_empty());
        rx.expire(10 + FRAME_BYTES as u32 + TIMEOUT_MS);
        assert_eq!(rx.feed(b's', 2000), Input::Control(b's'));
        assert_eq!(
            delivered(&feed(&mut rx, frame, 2001)),
            vec![<[u8; 16]>::try_from(&NONCES[..16]).unwrap()]
        );
    }
}

#[test]
fn every_single_bit_change_refuses_proof_and_never_forwards_control() {
    let frame = &FRAMES[..FRAME_BYTES];
    for at in 0..FRAME_BYTES {
        let mut damaged = frame.to_vec();
        damaged[at] ^= 1;
        let result = feed(&mut Receiver::new(), &damaged, 0);
        assert!(delivered(&result).is_empty(), "changed bit{at}");
        assert!(controls(&result).is_empty());
    }
}

#[test]
fn unknown_header_with_valid_crc_refuses_and_quarantines_printables() {
    for frame in include_bytes!("fixtures/boot_identity/bad-headers.bin").chunks_exact(FRAME_BYTES) {
        let mut rx = Receiver::new();
        assert!(delivered(&feed(&mut rx, frame, 0)).is_empty());
        assert!(controls(&feed(&mut rx, b"asbf0123456789", 300)).is_empty());
        rx.expire(2000);
        assert_eq!(rx.feed(b'l', 2001), Input::Control(b'l'));
    }
}

#[test]
fn nonbinary_corruption_cannot_escape_to_legacy_game_controls() {
    for at in 1..FRAME_BYTES {
        let mut damaged = FRAMES[..FRAME_BYTES].to_vec();
        damaged[at] = b'a';
        let mut rx = Receiver::new();
        let result = feed(&mut rx, &damaged, 0);
        assert!(delivered(&result).is_empty(), "changed byte{at}");
        assert!(controls(&result).is_empty());
        assert!(controls(&feed(&mut rx, b"sLhamv+-?", 300)).is_empty());
        rx.expire(2000);
        assert_eq!(rx.feed(b's', 2001), Input::Control(b's'));
    }
}

#[test]
fn wrapping_timeout_and_late_byte_without_expire_are_fail_closed() {
    let start = u32::MAX - 50;
    let mut rx = Receiver::new();
    assert_eq!(
        delivered(&feed(&mut rx, &FRAMES[..FRAME_BYTES], start)),
        vec![<[u8; 16]>::try_from(&NONCES[..16]).unwrap()]
    );
    assert_eq!(rx.feed(0, start), Input::Consumed);
    assert_eq!(
        rx.feed(b'a', start.wrapping_add(TIMEOUT_MS)),
        Input::Consumed
    );
    assert_eq!(
        rx.feed(b's', start.wrapping_add(TIMEOUT_MS + 1)),
        Input::Control(b's')
    );
}

#[test]
fn idle_binary_bytes_are_always_inert_and_other_controls_are_unchanged() {
    for value in 0..=255 {
        let result = Receiver::new().feed(value, 0);
        if value < 2 {
            assert_eq!(result, Input::Consumed);
        } else {
            assert_eq!(result, Input::Control(value));
        }
    }
    assert_eq!(std::mem::size_of::<Receiver>(), 32);
}

#[test]
fn record_has_actual_facts_and_exact_fresh_nonce_without_user_text_echo() {
    let facts = Facts {
        offset: Some(0x200000),
        subtype: Some(0x10),
        elf_sha256: Some([0x23; 32]),
        table_sha256: Some([0x45; 32]),
        xip_psram: Some(false),
        probe_error: None,
    };
    let cap = facts.capability().to_string();
    let proof = facts.proof(&[0xab; 16]).to_string();
    assert_eq!(
        cap,
        format!(
            "{{\"contract\":\"{}\",\"offset\":2097152,\"subtype\":16,\"elf_sha256\":\"{}\",\"table_sha256\":\"{}\",\"xip_psram\":false,\"probe_error\":null}}",
            boot_identity::CONTRACT,
            "23".repeat(32),
            "45".repeat(32)
        )
    );
    assert_eq!(
        proof,
        format!(
            "{},\"nonce\":\"{}\"}}",
            &cap[..cap.len() - 1],
            "ab".repeat(16)
        )
    );
    assert!(!cap.contains("\"nonce\":"));
    assert!(proof.len() < 400);
}

#[test]
fn failed_probe_is_explicit_and_cannot_look_like_an_active_proof() {
    for error in [
        ProbeError::Table,
        ProbeError::NoMappedApp,
        ProbeError::NonApp,
        ProbeError::EmptyElfHash,
    ] {
        let json = Facts::failed(error).proof(&[0; 16]).to_string();
        assert!(json.contains("\"offset\":null"));
        assert!(json.contains("\"elf_sha256\":null"));
        assert!(json.contains("\"table_sha256\":null"));
        assert!(json.contains("\"xip_psram\":null"));
        assert!(json.contains(&format!("\"probe_error\":{}", error as u8)));
    }
}

#[test]
fn mapped_elf_reader_observes_runtime_bytes_instead_of_initializer() {
    let mut descriptor = [0; 32];
    let pointer = descriptor.as_ptr();
    assert_eq!(unsafe { boot_identity::read_mapped_elf(pointer) }, [0; 32]);
    for (i, byte) in descriptor.iter_mut().enumerate() {
        *byte = i as u8 + 1;
    }
    assert_eq!(
        unsafe { boot_identity::read_mapped_elf(pointer) },
        descriptor
    );
}
