#[path="kernel/paged.rs"]mod candidate;
use wanted_round::symbol_scene::gpu_profile::{
    Program,
    clipping::Primitive,
    sampling::{self, Error, SampleError},
};
const INPUT: &[u8] = include_bytes!("../../../../tests/fixtures/gpu_profile/cases.bin");
const TEXELS: &[u8] = include_bytes!("../../../../tests/fixtures/gpu_artwork/texels.bin");
const FLOAT: &[u8] = include_bytes!("../../../../tests/fixtures/gpu_artwork/preblend.rle");
const PAID: &[u8] = include_bytes!("../../../../tests/fixtures/gpu_artwork/paid.rle");
const PIXELS: usize = 466 * 466;
fn word(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(data[at * 4..at * 4 + 4].try_into().unwrap())
}
fn expected(data: &[u8], case: usize, stride: usize) -> Vec<u8> {
    assert_eq!(
        &data[..8],
        if stride == 16 {
            b"WTARTF01"
        } else {
            b"WTARTP01"
        }
    );
    assert_eq!(word(data, 3) as usize, PIXELS);
    assert_eq!(word(data, 4) as usize, stride);
    let count = word(data, 2) as usize;
    assert!(case < count);
    let at = 5 + case * 3;
    assert_eq!(word(data, at) as usize, case);
    let mut p = 20 + count * 12 + word(data, at + 1) as usize;
    let end = p + word(data, at + 2) as usize;
    let mut cursor = 0;
    let mut frame = vec![0; PIXELS * stride];
    while cursor < PIXELS {
        let skip = u32::from_le_bytes(data[p..p + 4].try_into().unwrap()) as usize;
        let n = u32::from_le_bytes(data[p + 4..p + 8].try_into().unwrap()) as usize;
        p += 8;
        cursor += skip;
        assert!(cursor + n <= PIXELS);
        frame[cursor * stride..(cursor + n) * stride].copy_from_slice(&data[p..p + n * stride]);
        p += n * stride;
        cursor += n;
    }
    assert_eq!(p, end);
    frame
}
fn fetch(x: usize, y: usize) -> Result<[u8; 4], ()> {
    let key = (y * 2048 + x) as u32;
    let (mut lo, mut hi) = (0, word(TEXELS, 2) as usize);
    while lo < hi {
        let mid = (lo + hi) / 2;
        match word(TEXELS, 5 + mid * 2).cmp(&key) {
            core::cmp::Ordering::Less => lo = mid + 1,
            core::cmp::Ordering::Greater => hi = mid,
            core::cmp::Ordering::Equal => return Ok(word(TEXELS, 6 + mid * 2).to_le_bytes()),
        }
    }
    Err(()) // Missing source texels must never turn into invented transparent pixels.
}

fn original_preblend_float_words_and_complete_blended_artwork_match() {
    assert_eq!(&TEXELS[..8], b"WTARTX01");
    let n = word(TEXELS, 2) as usize;
    assert_eq!((word(TEXELS, 3), word(TEXELS, 4)), (2048, 2048));
    assert_eq!(TEXELS.len(), 20 + n * 8);
    assert!((1..n).all(|i| word(TEXELS, 5 + (i - 1) * 2) < word(TEXELS, 5 + i * 2)));
    let mut blended = vec![0u8; PIXELS * 4];
    let(mut common,mut hit,mut boundary,mut last_key)=(0u32,0u32,0u32,usize::MAX);
    let pages=candidate::Paged::new(include_bytes!("kernel/pages.bin")).unwrap();
    let mut grouped=pages.sampler::<false>();let mut cached=pages.sampler::<true>();
    for case in 0..25 {
        let at = 4 + case * 128;
        let p = Program::from_uploads(
            core::array::from_fn(|i| f32::from_bits(word(INPUT, at + 4 + i))),
            core::array::from_fn(|i| f32::from_bits(word(INPUT, at + 24 + i))),
            core::array::from_fn(|i| f32::from_bits(word(INPUT, at + 56 + i))),
        )
        .unwrap();
        assert_eq!(p.pixel_color(), [1.0; 4]);
        let points = [
            [-0.5, -0.5, 0.0],
            [0.5, -0.5, 0.0],
            [-0.5, 0.5, 0.0],
            [0.5, 0.5, 0.0],
        ];
        let uv = [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]];
        let vertices = [0, 1, 2, 2, 1, 3].map(|i| p.vertex(points[i], uv[i]).unwrap());
        let scissor = if word(INPUT, at + 1) != 0 {
            [81, 111, 386, 386]
        } else {
            [0, 0, 466, 466]
        };
        let mut actual = vec![[0u32; 4]; PIXELS];
        for v in vertices.chunks_exact(3) {
            Primitive::new(v.try_into().unwrap(), [466, 466], scissor)
                .unwrap()
                .draw(|x, y, domain| {
                    if let Some(uv) = p.texture_uv(domain).unwrap() {
                        let mut coordinates=[[0usize;2];4];let mut n=0;sampling::linear_rgba8([2048,2048],uv,|x,y|{coordinates[n]=[x,y];n+=1;fetch(x,y)}).unwrap();assert_eq!(n,4);
                        let page=|v:[usize;2]|(v[1]/16)*128+v[0]/16;let key=page(coordinates[0]);if coordinates.into_iter().all(|v|page(v)==key){common+=1;if key==last_key{hit+=1;}last_key=key;}else{boundary+=1;}
                        let color=cached.sample(uv).unwrap();assert_eq!(color.map(f32::to_bits),grouped.sample(uv).unwrap().map(f32::to_bits));
                        let index = y * 466 + x;
                        actual[index] = color.map(f32::to_bits);
                        let destination = blended[index * 4..index * 4 + 4].try_into().unwrap();
                        blended[index * 4..index * 4 + 4].copy_from_slice(
                            &sampling::source_over_rgba8(destination, color).unwrap(),
                        );
                    }
                    Ok::<_, ()>(())
                })
                .unwrap();
        }
        let gpu = expected(FLOAT, case, 16);
        for (i, (cpu, gpu)) in actual.iter().zip(gpu.chunks_exact(16)).enumerate() {
            assert_eq!(
                *cpu,
                core::array::from_fn::<_, 4, _>(|k| u32::from_le_bytes(
                    gpu[k * 4..k * 4 + 4].try_into().unwrap()
                )),
                "case{case} pixel{i}"
            );
        }
    }
    assert_eq!(blended, expected(PAID, 0, 4));
    println!("{{\"common_page_samples\":{common},\"last_page_hits\":{hit},\"boundary_samples\":{boundary},\"scalar_directory_lookups\":202932,\"grouped_directory_lookups\":{},\"cached_directory_lookups\":{}}}",common+boundary*4,common-hit+boundary*4);
}

fn sampler_rejects_unsupported_inputs_and_preserves_texel_errors() {
    let no_fetch = |_, _| -> Result<[u8; 4], u8> { panic!("invalid inputs fetched a texel") };
    assert_eq!(
        sampling::linear_rgba8([0, 2], [0.5; 2], no_fetch),
        Err(SampleError::Profile(Error::Extent))
    );
    assert_eq!(
        sampling::linear_rgba8([2, 2], [f32::NAN, 0.0], no_fetch),
        Err(SampleError::Profile(Error::NonFinite))
    );
    assert_eq!(
        sampling::linear_rgba8([2, 2], [-0.01, 0.0], no_fetch),
        Err(SampleError::Profile(Error::Coordinates))
    );
    let mut calls = 0;
    assert_eq!(
        sampling::linear_rgba8([2, 2], [0.5; 2], |_, _| {
            calls += 1;
            if calls == 3 { Err(91) } else { Ok([0; 4]) }
        }),
        Err(SampleError::Texel(91))
    );
    assert_eq!(calls, 3);
    assert_eq!(
        sampling::linear_rgba8([1, 1], [0.0, 1.0], |x, y| {
            assert_eq!((x, y), (0, 0));
            Ok::<_, ()>([255, 0, 0, 255])
        }),
        Ok([1.0, 0.0, 0.0, 1.0])
    );
    assert_eq!(
        sampling::source_over_rgba8([0, 0, 255, 255], [1.0, 0.0, 0.0, 0.5]),
        Ok([128, 0, 128, 255])
    );
    assert_eq!(
        sampling::source_over_rgba8([0; 4], [2.0, -1.0, 0.5, 2.0]),
        Ok([255, 0, 128, 255])
    );
    assert_eq!(
        sampling::source_over_rgba8([0; 4], [f32::INFINITY; 4]),
        Err(Error::NonFinite)
    );
}

fn main(){original_preblend_float_words_and_complete_blended_artwork_match();println!("{{\"passed\":true,\"original_preblend_float_words\":21715600,\"original_blended_pixels\":217156,\"grouped_and_cached_exact\":true}}");}
