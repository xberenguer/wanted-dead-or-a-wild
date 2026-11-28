use wanted_round::{symbol_animation::Name, symbol_catalog as c, tile_animation::Tile};
#[test]
fn literal_original_named_catalog_fields_aliases_and_native_texture_routes_match() {
    let mut storage = Box::<c::Catalog>::new_uninit();
    let catalog = c::Catalog::initialize(&mut storage);
    let b = catalog.bank();
    let mut count = 0;
    for line in include_str!("fixtures/symbol_catalog/fields.tsv").lines() {
        let v = line.split('\t').collect::<Vec<_>>();
        let i = v[0].parse::<usize>().unwrap();
        let binding = b.bindings[i];
        let d = b.definitions[binding.definition];
        let a = b.clips[d.clip];
        let s = b.styles[d.clip];
        let number = |i: usize| v[i].parse::<f64>().unwrap();
        let flag = |i: usize| v[i] == "1";
        assert_eq!(binding.name, Name(i as u16));
        assert_eq!(c::label(binding.name), Some(v[1]));
        assert_eq!(c::label(d.name), Some(v[2]));
        assert_eq!(c::atlas(a.frames[0].unwrap()).unwrap().0, v[3]);
        assert_eq!(a.frames.len(), number(4) as usize);
        assert_eq!(
            (a.width, a.height, a.fps),
            (number(5), number(6), number(7))
        );
        assert_eq!(a.looping, flag(8));
        assert_eq!(a.start, number(9) as i32);
        assert_eq!(v[10], "-");
        assert!(a.end.is_none());
        assert_eq!(v[11], "-");
        assert!(a.reset.is_none());
        assert_eq!(a.target, number(12) as u8);
        assert_eq!(s.overlay, flag(13));
        assert_eq!(s.scale, number(14));
        assert_eq!(s.replace, flag(15));
        assert_eq!(s.remain_after_replace, flag(16));
        assert_eq!(s.keep_overlay_visible, flag(17));
        assert_eq!(s.reset_scale, flag(18));
        assert!(s.offset.is_none());
        assert!(d.tile.is_none());
        assert!(binding.symbol.is_none());
        for (frame, tile) in a.frames.iter().enumerate() {
            let tile = tile.unwrap();
            assert_eq!(c::atlas(tile), Some((v[3], frame as u16)));
            match c::texture(tile).unwrap() {
                c::Texture::Regular { symbol, index } => {
                    assert_eq!(
                        wanted_round::animation::frame_count(symbol),
                        Some(a.frames.len())
                    );
                    assert_eq!(usize::from(index), frame)
                }
                c::Texture::Sticky { index } => {
                    assert_eq!(a.frames.len(), 25);
                    assert_eq!(usize::from(index), frame)
                }
            }
        }
        assert_eq!(c::resolve(v[1]), Some(c::Resolved::Tile(binding.name)));
        count += 1;
    }
    assert_eq!(count, 22);
    assert_eq!(b.clips[0].frames, b.clips[15].frames);
    for i in [11, 16, 17, 18, 19, 20] {
        assert_eq!(b.clips[1].frames, b.clips[i].frames)
    }
    assert!(!b.styles[0].overlay);
    assert!(b.styles[11].overlay);
    assert_eq!(b.styles[11].scale, 0.);
    assert_eq!(b.clips[21].fps, 30.);
    assert!(b.clips[21].looping);
    b.clips[0].fps = 70.;
    assert_eq!(b.clips[15].fps, 35.);
    for i in 0..16 {
        assert_eq!(c::native(i), Some(Name(u16::from(i))))
    }
    assert_eq!(c::native(16), None);
    assert_eq!(c::resolve("BLANK"), None);
    assert_eq!(c::resolve("wild_sticky"), None);
    assert_eq!(c::texture(Tile(0)), None);
    assert_eq!(c::texture(Tile(u32::MAX)), None);
    for i in 0..10 {
        let name = c::spine_name(i).unwrap();
        assert_eq!(c::resolve(name), Some(c::Resolved::Spine(i)))
    }
    assert_eq!(c::spine_name(10), None);
}
