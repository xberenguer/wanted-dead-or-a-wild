//! Host model of the documented CO5300 RAMWR + repeated RAMWRC pointer.
#[path = "../firmware/src/pack_strip.rs"]
mod pack_strip;
use pack_strip::{PIXELS, W};
fn strip_heights(width: usize, height: usize, capacity: usize) -> Vec<usize> {
    let rows = capacity / (width * 2);
    (0..height)
        .step_by(rows)
        .map(|at| rows.min(height - at))
        .collect()
}
#[test]
fn continuous_gram_matches_reference_full_reels_and_caps_both_orientations() {
    let fb: Vec<u16> = (0..PIXELS).map(|i| (i as u16).wrapping_mul(709)).collect();
    let fb: &[u16; PIXELS] = fb.as_slice().try_into().unwrap();
    for capacity in [4096, 8192] {
        for flipped in [false, true] {
            for (x, y, w, h) in [
                (0, 0, 466, 466),
                (88, 80, 275, 305),
                (0, 132, 55, 202),
                (396, 92, 48, 282),
                (3, 5, 17, 29),
                (465, 465, 1, 1),
            ] {
                let mut gram = vec![0xabcd; PIXELS];
                let mut cursor = 0usize;
                let mut ny = y;
                for rows in strip_heights(w, h, capacity) {
                    let mut bytes = [0; 8192];
                    let n = pack_strip::pack_strip(fb, x, ny, w, rows, flipped, &mut bytes);
                    for p in bytes[..n].chunks_exact(2) {
                        let nx = x + cursor % w;
                        let dy = y + cursor / w;
                        assert!(dy < y + h);
                        gram[dy * W + nx] = u16::from_be_bytes([p[0], p[1]]);
                        cursor += 1;
                    }
                    ny += rows;
                }
                assert_eq!(cursor, w * h);
                for ny in 0..W {
                    for nx in 0..W {
                        let expected = if nx >= x && nx < x + w && ny >= y && ny < y + h {
                            fb[if flipped {
                                nx * W + W - 1 - ny
                            } else {
                                (W - 1 - nx) * W + ny
                            }]
                        } else {
                            0xabcd
                        };
                        assert_eq!(gram[ny * W + nx], expected);
                    }
                }
            }
        }
    }
}
#[test]
fn strip_counts_and_last_rows_match_actual_rectangles() {
    let full = strip_heights(466, 466, 8192);
    assert_eq!(full.len(), 59);
    assert_eq!(*full.last().unwrap(), 2);
    let reels = strip_heights(275, 305, 8192);
    assert_eq!(reels.len(), 22);
    assert_eq!(*reels.last().unwrap(), 11);
    assert_eq!(full.iter().sum::<usize>(), 466);
    assert_eq!(reels.iter().sum::<usize>(), 305);
    let full = strip_heights(466, 466, 4096);
    assert_eq!(full.len(), 117);
    assert_eq!(*full.last().unwrap(), 2);
    let reels = strip_heights(275, 305, 4096);
    assert_eq!(reels.len(), 44);
    assert_eq!(*reels.last().unwrap(), 4);
}

#[test]
fn ping_pong_reuse_restores_capacity_across_short_strips_and_rectangle_changes() {
    struct Buffer {
        data: Vec<u8>,
        length: usize,
        busy: bool,
    }
    impl Buffer {
        // Deliberately stricter than the current HAL's full-capacity CPU view:
        // any missing capacity reset would fail when the next strip grows.
        fn writable(&mut self) -> &mut [u8] {
            assert!(!self.busy);
            &mut self.data[..self.length]
        }
    }
    let fb: Vec<u16> = (0..PIXELS).map(|i| (i as u16).wrapping_mul(193)).collect();
    let fb: &[u16; PIXELS] = fb.as_slice().try_into().unwrap();
    let mut buffers: [Buffer; 2] = core::array::from_fn(|_| Buffer {
        data: vec![0; 4096],
        length: 4096,
        busy: false,
    });
    let mut initial = 0;
    let mut growth = 0;
    let mut overlap = 0;
    for (x, y, w, h) in [
        (0, 0, 466, 466),
        (465, 465, 1, 1),
        (88, 80, 275, 305),
        (396, 92, 48, 282),
        (0, 0, 466, 466),
    ] {
        let mut inflight: Option<(usize, usize)> = None;
        let mut ny = y;
        let mut stream = Vec::new();
        for rows in strip_heights(w, h, 4096) {
            let index = inflight.map_or(initial, |(active, _)| 1 - active);
            assert!(!buffers[index].busy);
            let needed = w * rows * 2;
            growth += usize::from(needed > buffers[index].length);
            if let Some((active, _)) = inflight {
                assert!(buffers[active].busy);
                overlap += 1;
            }
            buffers[index].length = 4096;
            let n = pack_strip::pack_strip(fb, x, ny, w, rows, false, buffers[index].writable());
            buffers[index].length = n;
            if let Some((finished, n)) = inflight.take() {
                stream.extend_from_slice(&buffers[finished].data[..n]);
                buffers[finished].busy = false;
            }
            buffers[index].busy = true;
            inflight = Some((index, n));
            ny += rows;
        }
        let (last, n) = inflight.take().unwrap();
        stream.extend_from_slice(&buffers[last].data[..n]);
        buffers[last].busy = false;
        initial = last;
        assert_eq!(stream.len(), w * h * 2);
        for (i, p) in stream.chunks_exact(2).enumerate() {
            let nx = x + i % w;
            let ny = y + i / w;
            assert_eq!(u16::from_be_bytes([p[0], p[1]]), fb[(W - 1 - nx) * W + ny]);
        }
        assert!(buffers.iter().all(|b| !b.busy));
    }
    assert!(
        growth >= 3,
        "test must exercise a reused short buffer growing again"
    );
    assert!(
        overlap > 100,
        "next packing must occur while the other buffer is busy"
    );
}
