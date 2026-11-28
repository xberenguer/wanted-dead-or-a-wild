use wanted_round::presentation_grid::{Error, Timing};
#[test]
fn original_mask_relative_cell_delays_match_every_f64_bit() {
    let mut cases = 0;
    let mut total = 0;
    for line in include_str!("fixtures/presentation_grid/goldens.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let p: Vec<_> = line.split('\t').collect();
        let mask = p[0].parse().unwrap();
        let timing = Timing {
            base: p[1].parse().unwrap(),
            rows: p[2].parse().unwrap(),
            columns: p[3].parse().unwrap(),
            random: p[4].parse().unwrap(),
        };
        let mut draws = 0;
        let actual = timing
            .delays(mask, || {
                let v = [0., 0.75, 0.9999999999999999, 1. / 3.][draws % 4];
                draws += 1;
                v
            })
            .unwrap();
        let expected: Vec<_> = p[6]
            .split(',')
            .map(|s| {
                if s == "-" {
                    None
                } else {
                    Some(u64::from_str_radix(s, 16).unwrap())
                }
            })
            .collect();
        assert_eq!(
            actual.map(|v| v.map(f64::to_bits)).as_slice(),
            expected,
            "case {cases}"
        );
        assert_eq!(draws, p[5].parse::<usize>().unwrap());
        total += draws;
        cases += 1;
    }
    // Bind a real clock to source-derived sparse mask delays, rather than
    // assuming the physical fourth reel is the fourth occupied column.
    let clock = wanted_round::win_presentation::TileClock::regular_masked(
        6,
        24,
        (1 << 4) | (1 << 24),
        true,
    )
    .unwrap();
    assert_eq!(
        clock.snapshot().delay_remaining.to_bits(),
        0.05f64.to_bits()
    );
    let full = wanted_round::win_presentation::TileClock::regular(6, 4, true).unwrap();
    assert_eq!(full.snapshot().delay_remaining.to_bits(), 0.25f64.to_bits());
    assert_eq!(cases, 6546);
    assert_eq!(total, 48108);
}
#[test]
fn captured_animation_presets_include_the_first_occupied_column() {
    use wanted_round::renderer_admission::{Kind, Registration};
    let mut count = 0;
    for i in 0..147 {
        let r = Registration::from_index(i).unwrap();
        if matches!(r.spec().kind, Kind::Animation { .. }) {
            let t = Timing::registration(r).unwrap();
            let d = t.delays((1 << 1) | (1 << 4) | (1 << 21), || 0.37).unwrap();
            assert_eq!(d[1], Some(t.columns));
            assert_eq!(d[4], Some(t.columns * 2.));
            assert_eq!(d[21], Some(t.columns));
            count += 1;
        }
    }
    assert_eq!(count, 68);
    assert_eq!(
        Timing::registration(Registration::from_index(126).unwrap()).unwrap_err(),
        Error::Unsupported
    );
    let t = Timing {
        base: 0.,
        rows: 0.,
        columns: 0.05,
        random: 0.,
    };
    let mut calls = 0;
    assert_eq!(
        t.delays(1 << 25, || {
            calls += 1;
            0.
        })
        .unwrap_err(),
        Error::Mask
    );
    assert_eq!(calls, 0);
    assert_eq!(t.delays(1, || 1.).unwrap_err(), Error::Random);
    assert_eq!(
        Timing { rows: -1., ..t }.delays(1, || 0.).unwrap_err(),
        Error::Config
    );
}
