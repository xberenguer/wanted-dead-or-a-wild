use wanted_round::{
    assets,
    render::{PIXELS, W},
};
const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");
fn frame(value: u16) -> Box<[u16; PIXELS]> {
    vec![value; PIXELS].into_boxed_slice().try_into().unwrap()
}
fn backing(data: &[u8], aligned: bool) -> (Vec<u8>, usize) {
    let mut storage = vec![0; data.len() + 2];
    let at = (storage.as_ptr() as usize & 1) ^ usize::from(!aligned);
    storage[at..at + data.len()].copy_from_slice(data);
    assert_eq!((storage[at..].as_ptr() as usize & 1) == 0, aligned);
    (storage, at)
}
// Forward source-pixel reference, independent of the destination-span fast path.
fn reference(
    dst: &mut [u16; PIXELS],
    id: usize,
    data: &[u8],
    cache: Option<&[u8]>,
    x: i32,
    y: i32,
    w: usize,
    h: usize,
    clip: (i32, i32, i32, i32),
) {
    let im = assets::IMAGES[id];
    assert_eq!((w, h), (im.w, im.h));
    let begin = im.offset;
    let end = begin + im.w * im.h * 2;
    let bytes = if let Some(cache) = cache.filter(|_| (5..=21).contains(&id)) {
        &cache[begin - assets::IMAGES[5].offset..end - assets::IMAGES[5].offset]
    } else {
        &data[begin..end]
    };
    for sy in 0..im.h {
        for sx in 0..im.w {
            let px = x + sx as i32;
            let py = y + sy as i32;
            if px < 0
                || py < 0
                || px >= W as i32
                || py >= W as i32
                || px < clip.0
                || py < clip.1
                || px >= clip.0 + clip.2
                || py >= clip.1 + clip.3
            {
                continue;
            }
            let at = (sy * im.w + sx) * 2;
            let color = u16::from_le_bytes([bytes[at], bytes[at + 1]]);
            if color != 0xf81f {
                dst[py as usize * W + px as usize] = color;
            }
        }
    }
}
fn compare(
    id: usize,
    data: &[u8],
    sprites: Option<&[u8]>,
    x: i32,
    y: i32,
    w: usize,
    h: usize,
    clip: (i32, i32, i32, i32),
) {
    let mut before = frame(0x7bef);
    let mut after = frame(0x7bef);
    reference(&mut before, id, data, sprites, x, y, w, h, clip);
    wanted_round::render::Canvas {
        pixels: &mut after,
        data,
        sprites,
    }
    .image_clipped(id, x, y, w, h, clip.0, clip.1, clip.2, clip.3);
    assert_eq!(before, after, "id{id} pos{x},{y} size{w},{h} clip{clip:?}");
}

#[test]
fn all_17_native_sprites_both_backings_cache_and_clipping_are_identical() {
    let base = assets::IMAGES[5].offset;
    let cache = &DATA[base..base + 17 * 64 * 64 * 2];
    let positions = [
        (-65, -65),
        (-31, -11),
        (0, 0),
        (79, 102),
        (80, 103),
        (353, 352),
        (405, 430),
        (465, 465),
        (466, 466),
        (-64, 10),
        (20, -64),
        (80, 378),
    ];
    let clips = [
        (0, 0, 466, 466),
        (80, 103, 305, 275),
        (110, 123, 20, 29),
        (450, 430, 16, 36),
    ];
    for aligned in [true, false] {
        let (bytes, start) = backing(DATA, aligned);
        let data = &bytes[start..start + DATA.len()];
        let (cached, start) = backing(cache, aligned);
        let cached = &cached[start..start + cache.len()];
        for sprites in [None, Some(cached)] {
            for id in 5..=21 {
                let im = assets::IMAGES[id];
                assert_eq!((im.w, im.h), (64, 64));
                for (x, y) in positions {
                    for clip in clips {
                        compare(id, data, sprites, x, y, 64, 64, clip);
                    }
                }
            }
        }
    }
}

#[test]
fn every_rgb565_value_preserves_key_and_color_on_aligned_and_odd_sources() {
    let base = assets::IMAGES[5].offset;
    for aligned in [true, false] {
        let (mut cached, start) = backing(&DATA[base..base + 17 * 64 * 64 * 2], aligned);
        for id in 5..=21 {
            for block in 0..16 {
                let cache = &mut cached[start..start + 17 * 64 * 64 * 2];
                let offset = (id - 5) * 4096 * 2;
                for i in 0..4096 {
                    cache[offset + i * 2..offset + i * 2 + 2]
                        .copy_from_slice(&((block * 4096 + i) as u16).to_le_bytes());
                }
                let mut actual = frame(0x37ae);
                wanted_round::render::Canvas {
                    pixels: &mut actual,
                    data: DATA,
                    sprites: Some(cache),
                }
                .image_clipped(id, 11, 17, 64, 64, 0, 0, W as i32, W as i32);
                for i in 0..4096 {
                    let c = (block * 4096 + i) as u16;
                    assert_eq!(
                        actual[(17 + i / 64) * W + 11 + i % 64],
                        if c == 0xf81f { 0x37ae } else { c }
                    );
                }
            }
        }
    }
}
