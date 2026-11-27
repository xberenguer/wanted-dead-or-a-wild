//! Authentic 35 FPS symbol win sequences, reconstructed from the reference
//! atlas with its trim offsets. Every original timeline index is retained.
//! Palette/RLE encoding reduces flash space; playback runs once and holds its
//! final frame. Decode uses bounded SRAM scratch, then copies opaque spans to
//! the logical framebuffer without per-pixel PSRAM read/modify/write traffic.
pub const SIDE: usize = 96;
const CANVAS: usize = 466;
const TRANSPARENT: u16 = 0xf81f;
static DATA: &[u8] = include_bytes!("../assets/win-animations.bin");
#[derive(Clone, Copy)]
struct Frame {
    offset: usize,
    bytes: usize,
}
struct Clip {
    palette: usize,
    frames: &'static [Frame],
}
fn clip(symbol: u8) -> Option<&'static Clip> {
    if !(1..=10).contains(&symbol) {
        return None;
    }
    Some(&CLIPS[symbol as usize - 1])
}
/// Original timeline index at this elapsed time, clamped after playback ends.
/// 1..=5 are the low symbols; 6..=10 are high_1..=high_5.
pub fn frame_index(symbol: u8, elapsed_ms: u32) -> Option<usize> {
    let clip = clip(symbol)?;
    Some(((elapsed_ms as u64 * 35 / 1000) as usize).min(clip.frames.len() - 1))
}
pub fn frame_count(symbol: u8) -> Option<usize> {
    Some(clip(symbol)?.frames.len())
}
/// Decode one explicit timeline index into a 96×96 RGB565 SRAM tile. Pixels
/// with value 0xf81f are transparent. Invalid symbols/indices/payloads return
/// false, without ever indexing beyond the packed frame or palette.
pub fn decode_frame(symbol: u8, index: usize, pixels: &mut [u16; SIDE * SIDE]) -> bool {
    let Some(clip) = clip(symbol) else {
        return false;
    };
    let Some(frame) = clip.frames.get(index) else {
        return false;
    };
    let Some(palette_bytes) = DATA.get(clip.palette..clip.palette + 512) else {
        return false;
    };
    let Some(encoded) = DATA.get(frame.offset..frame.offset + frame.bytes) else {
        return false;
    };
    let mut palette = [0u16; 256];
    for (color, bytes) in palette.iter_mut().zip(palette_bytes.chunks_exact(2)) {
        *color = u16::from_le_bytes([bytes[0], bytes[1]]);
    }
    let mut cursor = 0;
    for row in pixels.chunks_exact_mut(SIDE) {
        let mut x = 0;
        while x < SIDE {
            let Some(&control) = encoded.get(cursor) else {
                return false;
            };
            cursor += 1;
            let run = (control as usize & 127) + 1;
            if run > SIDE - x {
                return false;
            }
            if control & 128 != 0 {
                row[x..x + run].fill(TRANSPARENT);
            } else {
                let Some(indices) = encoded.get(cursor..cursor + run) else {
                    return false;
                };
                for (pixel, &index) in row[x..x + run].iter_mut().zip(indices) {
                    *pixel = palette[index as usize];
                }
                cursor += run;
            }
            x += run;
        }
    }
    cursor == encoded.len()
}
/// Draw a genuine win animation at the original 35 FPS once, then hold its
/// final frame. Transparent pixels preserve the existing canvas. The image
/// is clipped to all four framebuffer edges, including negative coordinates.
/// Returns false only for an unsupported symbol or invalid embedded payload.
pub fn draw_frame(
    pixels: &mut [u16; CANVAS * CANVAS],
    symbol: u8,
    x: i32,
    y: i32,
    elapsed_ms: u32,
) -> bool {
    draw_frame_clipped(
        pixels,
        symbol,
        x,
        y,
        elapsed_ms,
        (0, 0, CANVAS as i32, CANVAS as i32),
    )
}
/// The full source canvas can cross cell edges, while the reel stencil clips
/// it to the grid. Scissoring prevents win effects from overwriting the HUD.
pub fn draw_frame_clipped(
    pixels: &mut [u16; CANVAS * CANVAS],
    symbol: u8,
    x: i32,
    y: i32,
    elapsed_ms: u32,
    scissor: (i32, i32, i32, i32),
) -> bool {
    let Some(index) = frame_index(symbol, elapsed_ms) else {
        return false;
    };
    draw_index_clipped(pixels, symbol, index, x, y, scissor)
}
/// Paint the explicit frame chosen by the source accumulator. This does not
/// advance, clamp, loop or restart an animation when a framebuffer is drawn.
pub fn draw_index_clipped(
    pixels: &mut [u16; CANVAS * CANVAS],
    symbol: u8,
    index: usize,
    x: i32,
    y: i32,
    scissor: (i32, i32, i32, i32),
) -> bool {
    if frame_count(symbol).is_none_or(|count| index >= count) {
        return false;
    }
    let (cx, cy, cw, ch) = scissor;
    let left = (x as i64).max(cx as i64).clamp(0, CANVAS as i64) as usize;
    let top = (y as i64).max(cy as i64).clamp(0, CANVAS as i64) as usize;
    let right = (x as i64 + SIDE as i64)
        .min(cx as i64 + cw as i64)
        .clamp(0, CANVAS as i64) as usize;
    let bottom = (y as i64 + SIDE as i64)
        .min(cy as i64 + ch as i64)
        .clamp(0, CANVAS as i64) as usize;
    if right <= left || bottom <= top {
        return true;
    }
    let mut tile = [TRANSPARENT; SIDE * SIDE];
    if !decode_frame(symbol, index, &mut tile) {
        return false;
    }
    let source_x = (left as i64 - x as i64) as usize;
    let source_y = (top as i64 - y as i64) as usize;
    for dy in 0..bottom - top {
        let source = &tile
            [(source_y + dy) * SIDE + source_x..(source_y + dy) * SIDE + source_x + right - left];
        let dest = &mut pixels[(top + dy) * CANVAS + left..(top + dy) * CANVAS + right];
        let mut at = 0;
        while at < source.len() {
            while at < source.len() && source[at] == TRANSPARENT {
                at += 1;
            }
            let start = at;
            while at < source.len() && source[at] != TRANSPARENT {
                at += 1;
            }
            if start < at {
                dest[start..at].copy_from_slice(&source[start..at]);
            }
        }
    }
    true
}

// Generated clip metadata: duplicate atlas images retain separate timeline entries.
const HIGH_1: &[Frame] = &[
    Frame {
        offset: 576,
        bytes: 2537,
    },
    Frame {
        offset: 576,
        bytes: 2537,
    },
    Frame {
        offset: 576,
        bytes: 2537,
    },
    Frame {
        offset: 576,
        bytes: 2537,
    },
    Frame {
        offset: 576,
        bytes: 2537,
    },
    Frame {
        offset: 3113,
        bytes: 2537,
    },
    Frame {
        offset: 5650,
        bytes: 2575,
    },
    Frame {
        offset: 8225,
        bytes: 2604,
    },
    Frame {
        offset: 10829,
        bytes: 2683,
    },
    Frame {
        offset: 13512,
        bytes: 2797,
    },
    Frame {
        offset: 16309,
        bytes: 2692,
    },
    Frame {
        offset: 19001,
        bytes: 2620,
    },
    Frame {
        offset: 21621,
        bytes: 2606,
    },
    Frame {
        offset: 24227,
        bytes: 2727,
    },
    Frame {
        offset: 26954,
        bytes: 2889,
    },
    Frame {
        offset: 29843,
        bytes: 2977,
    },
    Frame {
        offset: 32820,
        bytes: 2910,
    },
    Frame {
        offset: 35730,
        bytes: 2729,
    },
    Frame {
        offset: 38459,
        bytes: 2544,
    },
    Frame {
        offset: 41003,
        bytes: 2478,
    },
    Frame {
        offset: 43481,
        bytes: 2575,
    },
    Frame {
        offset: 46056,
        bytes: 2719,
    },
    Frame {
        offset: 48775,
        bytes: 2785,
    },
    Frame {
        offset: 51560,
        bytes: 2774,
    },
    Frame {
        offset: 54334,
        bytes: 2759,
    },
    Frame {
        offset: 57093,
        bytes: 2727,
    },
    Frame {
        offset: 59820,
        bytes: 2689,
    },
    Frame {
        offset: 62509,
        bytes: 2668,
    },
    Frame {
        offset: 65177,
        bytes: 2660,
    },
    Frame {
        offset: 67837,
        bytes: 2632,
    },
    Frame {
        offset: 70469,
        bytes: 2631,
    },
    Frame {
        offset: 73100,
        bytes: 2617,
    },
    Frame {
        offset: 75717,
        bytes: 2606,
    },
    Frame {
        offset: 78323,
        bytes: 2595,
    },
    Frame {
        offset: 80918,
        bytes: 2571,
    },
    Frame {
        offset: 83489,
        bytes: 2569,
    },
    Frame {
        offset: 86058,
        bytes: 2565,
    },
    Frame {
        offset: 88623,
        bytes: 2536,
    },
    Frame {
        offset: 91159,
        bytes: 2536,
    },
    Frame {
        offset: 93695,
        bytes: 2537,
    },
    Frame {
        offset: 93695,
        bytes: 2537,
    },
];
const HIGH_2: &[Frame] = &[
    Frame {
        offset: 96744,
        bytes: 2553,
    },
    Frame {
        offset: 96744,
        bytes: 2553,
    },
    Frame {
        offset: 96744,
        bytes: 2553,
    },
    Frame {
        offset: 96744,
        bytes: 2553,
    },
    Frame {
        offset: 96744,
        bytes: 2553,
    },
    Frame {
        offset: 99297,
        bytes: 2553,
    },
    Frame {
        offset: 101850,
        bytes: 2572,
    },
    Frame {
        offset: 104422,
        bytes: 2630,
    },
    Frame {
        offset: 107052,
        bytes: 2722,
    },
    Frame {
        offset: 109774,
        bytes: 2822,
    },
    Frame {
        offset: 112596,
        bytes: 2809,
    },
    Frame {
        offset: 115405,
        bytes: 2781,
    },
    Frame {
        offset: 118186,
        bytes: 2889,
    },
    Frame {
        offset: 121075,
        bytes: 3080,
    },
    Frame {
        offset: 124155,
        bytes: 3261,
    },
    Frame {
        offset: 127416,
        bytes: 3331,
    },
    Frame {
        offset: 130747,
        bytes: 3229,
    },
    Frame {
        offset: 133976,
        bytes: 3012,
    },
    Frame {
        offset: 136988,
        bytes: 2759,
    },
    Frame {
        offset: 139747,
        bytes: 2618,
    },
    Frame {
        offset: 142365,
        bytes: 2635,
    },
    Frame {
        offset: 145000,
        bytes: 2746,
    },
    Frame {
        offset: 147746,
        bytes: 2809,
    },
    Frame {
        offset: 150555,
        bytes: 2800,
    },
    Frame {
        offset: 153355,
        bytes: 2789,
    },
    Frame {
        offset: 156144,
        bytes: 2745,
    },
    Frame {
        offset: 158889,
        bytes: 2706,
    },
    Frame {
        offset: 161595,
        bytes: 2683,
    },
    Frame {
        offset: 164278,
        bytes: 2662,
    },
    Frame {
        offset: 166940,
        bytes: 2634,
    },
    Frame {
        offset: 169574,
        bytes: 2629,
    },
    Frame {
        offset: 172203,
        bytes: 2598,
    },
    Frame {
        offset: 174801,
        bytes: 2595,
    },
    Frame {
        offset: 177396,
        bytes: 2589,
    },
    Frame {
        offset: 179985,
        bytes: 2567,
    },
    Frame {
        offset: 182552,
        bytes: 2559,
    },
    Frame {
        offset: 185111,
        bytes: 2558,
    },
    Frame {
        offset: 187669,
        bytes: 2558,
    },
    Frame {
        offset: 190227,
        bytes: 2553,
    },
    Frame {
        offset: 192780,
        bytes: 2554,
    },
    Frame {
        offset: 192780,
        bytes: 2554,
    },
];
const HIGH_3: &[Frame] = &[
    Frame {
        offset: 195846,
        bytes: 2555,
    },
    Frame {
        offset: 195846,
        bytes: 2555,
    },
    Frame {
        offset: 195846,
        bytes: 2555,
    },
    Frame {
        offset: 195846,
        bytes: 2555,
    },
    Frame {
        offset: 195846,
        bytes: 2555,
    },
    Frame {
        offset: 198401,
        bytes: 2555,
    },
    Frame {
        offset: 200956,
        bytes: 2610,
    },
    Frame {
        offset: 203566,
        bytes: 2650,
    },
    Frame {
        offset: 206216,
        bytes: 2725,
    },
    Frame {
        offset: 208941,
        bytes: 2810,
    },
    Frame {
        offset: 211751,
        bytes: 2793,
    },
    Frame {
        offset: 214544,
        bytes: 2865,
    },
    Frame {
        offset: 217409,
        bytes: 3010,
    },
    Frame {
        offset: 220419,
        bytes: 3223,
    },
    Frame {
        offset: 223642,
        bytes: 3383,
    },
    Frame {
        offset: 227025,
        bytes: 3432,
    },
    Frame {
        offset: 230457,
        bytes: 3312,
    },
    Frame {
        offset: 233769,
        bytes: 3085,
    },
    Frame {
        offset: 236854,
        bytes: 2819,
    },
    Frame {
        offset: 239673,
        bytes: 2664,
    },
    Frame {
        offset: 242337,
        bytes: 2654,
    },
    Frame {
        offset: 244991,
        bytes: 2758,
    },
    Frame {
        offset: 247749,
        bytes: 2829,
    },
    Frame {
        offset: 250578,
        bytes: 2816,
    },
    Frame {
        offset: 253394,
        bytes: 2791,
    },
    Frame {
        offset: 256185,
        bytes: 2754,
    },
    Frame {
        offset: 258939,
        bytes: 2730,
    },
    Frame {
        offset: 261669,
        bytes: 2691,
    },
    Frame {
        offset: 264360,
        bytes: 2676,
    },
    Frame {
        offset: 267036,
        bytes: 2666,
    },
    Frame {
        offset: 269702,
        bytes: 2648,
    },
    Frame {
        offset: 272350,
        bytes: 2638,
    },
    Frame {
        offset: 274988,
        bytes: 2638,
    },
    Frame {
        offset: 277626,
        bytes: 2629,
    },
    Frame {
        offset: 280255,
        bytes: 2602,
    },
    Frame {
        offset: 282857,
        bytes: 2592,
    },
    Frame {
        offset: 285449,
        bytes: 2568,
    },
    Frame {
        offset: 288017,
        bytes: 2555,
    },
    Frame {
        offset: 290572,
        bytes: 2554,
    },
    Frame {
        offset: 293126,
        bytes: 2555,
    },
    Frame {
        offset: 293126,
        bytes: 2555,
    },
];
const HIGH_4: &[Frame] = &[
    Frame {
        offset: 296193,
        bytes: 2568,
    },
    Frame {
        offset: 296193,
        bytes: 2568,
    },
    Frame {
        offset: 296193,
        bytes: 2568,
    },
    Frame {
        offset: 296193,
        bytes: 2568,
    },
    Frame {
        offset: 296193,
        bytes: 2568,
    },
    Frame {
        offset: 298761,
        bytes: 2569,
    },
    Frame {
        offset: 301330,
        bytes: 2625,
    },
    Frame {
        offset: 303955,
        bytes: 2670,
    },
    Frame {
        offset: 306625,
        bytes: 2751,
    },
    Frame {
        offset: 309376,
        bytes: 2877,
    },
    Frame {
        offset: 312253,
        bytes: 2847,
    },
    Frame {
        offset: 315100,
        bytes: 2850,
    },
    Frame {
        offset: 317950,
        bytes: 2882,
    },
    Frame {
        offset: 320832,
        bytes: 2975,
    },
    Frame {
        offset: 323807,
        bytes: 3086,
    },
    Frame {
        offset: 326893,
        bytes: 3092,
    },
    Frame {
        offset: 329985,
        bytes: 2965,
    },
    Frame {
        offset: 332950,
        bytes: 2780,
    },
    Frame {
        offset: 335730,
        bytes: 2624,
    },
    Frame {
        offset: 338354,
        bytes: 2553,
    },
    Frame {
        offset: 340907,
        bytes: 2644,
    },
    Frame {
        offset: 343551,
        bytes: 2782,
    },
    Frame {
        offset: 346333,
        bytes: 2848,
    },
    Frame {
        offset: 349181,
        bytes: 2844,
    },
    Frame {
        offset: 352025,
        bytes: 2827,
    },
    Frame {
        offset: 354852,
        bytes: 2778,
    },
    Frame {
        offset: 357630,
        bytes: 2756,
    },
    Frame {
        offset: 360386,
        bytes: 2726,
    },
    Frame {
        offset: 363112,
        bytes: 2706,
    },
    Frame {
        offset: 365818,
        bytes: 2685,
    },
    Frame {
        offset: 368503,
        bytes: 2666,
    },
    Frame {
        offset: 371169,
        bytes: 2658,
    },
    Frame {
        offset: 373827,
        bytes: 2656,
    },
    Frame {
        offset: 376483,
        bytes: 2645,
    },
    Frame {
        offset: 379128,
        bytes: 2623,
    },
    Frame {
        offset: 381751,
        bytes: 2604,
    },
    Frame {
        offset: 384355,
        bytes: 2574,
    },
    Frame {
        offset: 386929,
        bytes: 2569,
    },
    Frame {
        offset: 389498,
        bytes: 2569,
    },
    Frame {
        offset: 392067,
        bytes: 2568,
    },
    Frame {
        offset: 392067,
        bytes: 2568,
    },
];
const HIGH_5: &[Frame] = &[
    Frame {
        offset: 395147,
        bytes: 2512,
    },
    Frame {
        offset: 395147,
        bytes: 2512,
    },
    Frame {
        offset: 395147,
        bytes: 2512,
    },
    Frame {
        offset: 395147,
        bytes: 2512,
    },
    Frame {
        offset: 395147,
        bytes: 2512,
    },
    Frame {
        offset: 397659,
        bytes: 2512,
    },
    Frame {
        offset: 400171,
        bytes: 2566,
    },
    Frame {
        offset: 402737,
        bytes: 2614,
    },
    Frame {
        offset: 405351,
        bytes: 2690,
    },
    Frame {
        offset: 408041,
        bytes: 2771,
    },
    Frame {
        offset: 410812,
        bytes: 2711,
    },
    Frame {
        offset: 413523,
        bytes: 2602,
    },
    Frame {
        offset: 416125,
        bytes: 2544,
    },
    Frame {
        offset: 418669,
        bytes: 2501,
    },
    Frame {
        offset: 421170,
        bytes: 2476,
    },
    Frame {
        offset: 423646,
        bytes: 2427,
    },
    Frame {
        offset: 426073,
        bytes: 2346,
    },
    Frame {
        offset: 428419,
        bytes: 2258,
    },
    Frame {
        offset: 430677,
        bytes: 2285,
    },
    Frame {
        offset: 432962,
        bytes: 2381,
    },
    Frame {
        offset: 435343,
        bytes: 2531,
    },
    Frame {
        offset: 437874,
        bytes: 2657,
    },
    Frame {
        offset: 440531,
        bytes: 2698,
    },
    Frame {
        offset: 443229,
        bytes: 2674,
    },
    Frame {
        offset: 445903,
        bytes: 2654,
    },
    Frame {
        offset: 448557,
        bytes: 2616,
    },
    Frame {
        offset: 451173,
        bytes: 2595,
    },
    Frame {
        offset: 453768,
        bytes: 2595,
    },
    Frame {
        offset: 456363,
        bytes: 2592,
    },
    Frame {
        offset: 458955,
        bytes: 2571,
    },
    Frame {
        offset: 461526,
        bytes: 2554,
    },
    Frame {
        offset: 464080,
        bytes: 2549,
    },
    Frame {
        offset: 466629,
        bytes: 2512,
    },
    Frame {
        offset: 469141,
        bytes: 2512,
    },
    Frame {
        offset: 469141,
        bytes: 2512,
    },
    Frame {
        offset: 469141,
        bytes: 2512,
    },
    Frame {
        offset: 469141,
        bytes: 2512,
    },
    Frame {
        offset: 469141,
        bytes: 2512,
    },
    Frame {
        offset: 469141,
        bytes: 2512,
    },
    Frame {
        offset: 469141,
        bytes: 2512,
    },
    Frame {
        offset: 469141,
        bytes: 2512,
    },
];
const LOW_1: &[Frame] = &[
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 473701,
        bytes: 1544,
    },
    Frame {
        offset: 475245,
        bytes: 1575,
    },
    Frame {
        offset: 476820,
        bytes: 1638,
    },
    Frame {
        offset: 478458,
        bytes: 1763,
    },
    Frame {
        offset: 480221,
        bytes: 1914,
    },
    Frame {
        offset: 482135,
        bytes: 2082,
    },
    Frame {
        offset: 484217,
        bytes: 2253,
    },
    Frame {
        offset: 486470,
        bytes: 2408,
    },
    Frame {
        offset: 488878,
        bytes: 2475,
    },
    Frame {
        offset: 491353,
        bytes: 2462,
    },
    Frame {
        offset: 493815,
        bytes: 2385,
    },
    Frame {
        offset: 496200,
        bytes: 2264,
    },
    Frame {
        offset: 498464,
        bytes: 2134,
    },
    Frame {
        offset: 500598,
        bytes: 1997,
    },
    Frame {
        offset: 502595,
        bytes: 1866,
    },
    Frame {
        offset: 504461,
        bytes: 1734,
    },
    Frame {
        offset: 506195,
        bytes: 1642,
    },
    Frame {
        offset: 507837,
        bytes: 1580,
    },
    Frame {
        offset: 509417,
        bytes: 1543,
    },
    Frame {
        offset: 510960,
        bytes: 1537,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
    Frame {
        offset: 472165,
        bytes: 1536,
    },
];
const LOW_2: &[Frame] = &[
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 514544,
        bytes: 1545,
    },
    Frame {
        offset: 516089,
        bytes: 1574,
    },
    Frame {
        offset: 517663,
        bytes: 1639,
    },
    Frame {
        offset: 519302,
        bytes: 1762,
    },
    Frame {
        offset: 521064,
        bytes: 1911,
    },
    Frame {
        offset: 522975,
        bytes: 2081,
    },
    Frame {
        offset: 525056,
        bytes: 2255,
    },
    Frame {
        offset: 527311,
        bytes: 2408,
    },
    Frame {
        offset: 529719,
        bytes: 2474,
    },
    Frame {
        offset: 532193,
        bytes: 2462,
    },
    Frame {
        offset: 534655,
        bytes: 2385,
    },
    Frame {
        offset: 537040,
        bytes: 2267,
    },
    Frame {
        offset: 539307,
        bytes: 2134,
    },
    Frame {
        offset: 541441,
        bytes: 1998,
    },
    Frame {
        offset: 543439,
        bytes: 1866,
    },
    Frame {
        offset: 545305,
        bytes: 1734,
    },
    Frame {
        offset: 547039,
        bytes: 1640,
    },
    Frame {
        offset: 548679,
        bytes: 1581,
    },
    Frame {
        offset: 550260,
        bytes: 1543,
    },
    Frame {
        offset: 551803,
        bytes: 1537,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
    Frame {
        offset: 513009,
        bytes: 1535,
    },
];
const LOW_3: &[Frame] = &[
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 555389,
        bytes: 1544,
    },
    Frame {
        offset: 556933,
        bytes: 1575,
    },
    Frame {
        offset: 558508,
        bytes: 1639,
    },
    Frame {
        offset: 560147,
        bytes: 1763,
    },
    Frame {
        offset: 561910,
        bytes: 1913,
    },
    Frame {
        offset: 563823,
        bytes: 2081,
    },
    Frame {
        offset: 565904,
        bytes: 2255,
    },
    Frame {
        offset: 568159,
        bytes: 2407,
    },
    Frame {
        offset: 570566,
        bytes: 2475,
    },
    Frame {
        offset: 573041,
        bytes: 2462,
    },
    Frame {
        offset: 575503,
        bytes: 2385,
    },
    Frame {
        offset: 577888,
        bytes: 2262,
    },
    Frame {
        offset: 580150,
        bytes: 2133,
    },
    Frame {
        offset: 582283,
        bytes: 1997,
    },
    Frame {
        offset: 584280,
        bytes: 1867,
    },
    Frame {
        offset: 586147,
        bytes: 1734,
    },
    Frame {
        offset: 587881,
        bytes: 1640,
    },
    Frame {
        offset: 589521,
        bytes: 1581,
    },
    Frame {
        offset: 591102,
        bytes: 1542,
    },
    Frame {
        offset: 592644,
        bytes: 1536,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
    Frame {
        offset: 553852,
        bytes: 1537,
    },
];
const LOW_4: &[Frame] = &[
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 596229,
        bytes: 1544,
    },
    Frame {
        offset: 597773,
        bytes: 1575,
    },
    Frame {
        offset: 599348,
        bytes: 1639,
    },
    Frame {
        offset: 600987,
        bytes: 1763,
    },
    Frame {
        offset: 602750,
        bytes: 1912,
    },
    Frame {
        offset: 604662,
        bytes: 2082,
    },
    Frame {
        offset: 606744,
        bytes: 2254,
    },
    Frame {
        offset: 608998,
        bytes: 2407,
    },
    Frame {
        offset: 611405,
        bytes: 2475,
    },
    Frame {
        offset: 613880,
        bytes: 2462,
    },
    Frame {
        offset: 616342,
        bytes: 2385,
    },
    Frame {
        offset: 618727,
        bytes: 2265,
    },
    Frame {
        offset: 620992,
        bytes: 2134,
    },
    Frame {
        offset: 623126,
        bytes: 1997,
    },
    Frame {
        offset: 625123,
        bytes: 1866,
    },
    Frame {
        offset: 626989,
        bytes: 1732,
    },
    Frame {
        offset: 628721,
        bytes: 1641,
    },
    Frame {
        offset: 630362,
        bytes: 1582,
    },
    Frame {
        offset: 631944,
        bytes: 1543,
    },
    Frame {
        offset: 633487,
        bytes: 1536,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
    Frame {
        offset: 594692,
        bytes: 1537,
    },
];
const LOW_5: &[Frame] = &[
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 637070,
        bytes: 1545,
    },
    Frame {
        offset: 638615,
        bytes: 1575,
    },
    Frame {
        offset: 640190,
        bytes: 1638,
    },
    Frame {
        offset: 641828,
        bytes: 1763,
    },
    Frame {
        offset: 643591,
        bytes: 1913,
    },
    Frame {
        offset: 645504,
        bytes: 2080,
    },
    Frame {
        offset: 647584,
        bytes: 2254,
    },
    Frame {
        offset: 649838,
        bytes: 2407,
    },
    Frame {
        offset: 652245,
        bytes: 2474,
    },
    Frame {
        offset: 654719,
        bytes: 2462,
    },
    Frame {
        offset: 657181,
        bytes: 2385,
    },
    Frame {
        offset: 659566,
        bytes: 2265,
    },
    Frame {
        offset: 661831,
        bytes: 2134,
    },
    Frame {
        offset: 663965,
        bytes: 1997,
    },
    Frame {
        offset: 665962,
        bytes: 1867,
    },
    Frame {
        offset: 667829,
        bytes: 1733,
    },
    Frame {
        offset: 669562,
        bytes: 1640,
    },
    Frame {
        offset: 671202,
        bytes: 1581,
    },
    Frame {
        offset: 672783,
        bytes: 1543,
    },
    Frame {
        offset: 674326,
        bytes: 1536,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
    Frame {
        offset: 635535,
        bytes: 1535,
    },
];
const CLIPS: &[Clip] = &[
    Clip {
        palette: 471653,
        frames: LOW_1,
    },
    Clip {
        palette: 512497,
        frames: LOW_2,
    },
    Clip {
        palette: 553340,
        frames: LOW_3,
    },
    Clip {
        palette: 594180,
        frames: LOW_4,
    },
    Clip {
        palette: 635023,
        frames: LOW_5,
    },
    Clip {
        palette: 64,
        frames: HIGH_1,
    },
    Clip {
        palette: 96232,
        frames: HIGH_2,
    },
    Clip {
        palette: 195334,
        frames: HIGH_3,
    },
    Clip {
        palette: 295681,
        frames: HIGH_4,
    },
    Clip {
        palette: 394635,
        frames: HIGH_5,
    },
];
