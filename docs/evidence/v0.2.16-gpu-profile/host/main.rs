use wanted_round::symbol_scene::gpu_profile as fast;
const DATA: &[u8] = include_bytes!("../../../../tests/fixtures/gpu_profile/cases.bin");
fn word(at: usize) -> u32 {
    u32::from_le_bytes(DATA[at * 4..at * 4 + 4].try_into().unwrap())
}
fn main() {
    let root = std::path::PathBuf::from(
        std::env::args_os()
            .nth(1)
            .expect("output directory argument"),
    );
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    assert!(
        !std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .canonicalize()
            .unwrap()
            .starts_with(&root),
        "output must not contain the evidence/source directory"
    );
    let count = word(2) as usize;
    let mut accepted = 0;
    let mut rejected = 0;
    for c in 0..count {
        let at = 4 + c * 128;
        let fp: [f32; 36] = core::array::from_fn(|i| f32::from_bits(word(at + 56 + i)));
        let program = fast::Program::from_uploads(
            core::array::from_fn(|i| f32::from_bits(word(at + 4 + i))),
            core::array::from_fn(|i| f32::from_bits(word(at + 24 + i))),
            fp,
        )
        .unwrap();
        let v: [fast::Vertex; 6] = core::array::from_fn(|i| fast::Vertex {
            clip: core::array::from_fn(|k| f32::from_bits(word(at + 92 + i * 4 + k))),
            uv: core::array::from_fn(|k| f32::from_bits(word(at + 116 + i * 2 + k))),
        });
        let scissor = if word(at + 1) != 0 {
            [81, 111, 386, 386]
        } else {
            [0, 0, 466, 466]
        };
        let triangles = [
            fast::Triangle::new(v[..3].try_into().unwrap(), [466, 466], scissor),
            fast::Triangle::new(v[3..].try_into().unwrap(), [466, 466], scissor),
        ];
        if triangles.iter().any(Result::is_err) {
            println!("rejected {c}");
            rejected += 1;
            continue;
        }
        let mut pixels = vec![0u8; 466 * 466 * 4];
        let mut fragments = 0;
        for t in triangles.into_iter().flatten() {
            t.draw(|x, y, p| {
                fragments += 1;
                if let Some(uv) = program.texture_uv(p).unwrap() {
                    let ax = (uv[0] * word(at + 2) as f32)
                        .floor()
                        .clamp(0., word(at + 2) as f32 - 1.) as u16;
                    let ay = (uv[1] * word(at + 3) as f32)
                        .floor()
                        .clamp(0., word(at + 3) as f32 - 1.) as u16;
                    let at = (y * 466 + x) * 4;
                    pixels[at..at + 4].copy_from_slice(&[
                        ax as u8,
                        ay as u8,
                        (((ax >> 8) << 4) | (ay >> 8)) as u8,
                        255,
                    ]);
                }
                Ok::<_, ()>(())
            })
            .unwrap();
        }
        let path = root.join(format!("case{c}.rgba"));
        assert!(!path.is_symlink());
        std::fs::write(path, &pixels).unwrap();
        println!("accepted {c} fragments={fragments}");
        accepted += 1;
    }
    println!("accepted={accepted} rejected={rejected}");
}
