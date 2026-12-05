use wanted_round::{
    animation_presentation::Duration,
    animation_starts::StartBody,
    cell_presentation as cp,
    renderer_admission::{Kind, Registration},
    symbol_catalog,
};
#[test]
fn every_captured_animation_registration_uses_actual_requested_name_duration_and_owner_policy() {
    let data = include_str!("fixtures/symbol_registrations/registrations.json");
    let mut rows = 0;
    // Avoid a new JSON dependency for the fixed compare-only source schema.
    for row in data.split("{\n      ").skip(1) {
        let value = |key: &str| {
            let tail = row.split_once(&format!("\"{key}\": ")).unwrap().1;
            tail.split([',', '\n'])
                .next()
                .unwrap()
                .trim()
                .trim_matches('"')
        };
        let id = value("id").parse::<u8>().unwrap();
        let r = Registration::from_index(id).unwrap();
        let c = cp::animation_config(r).unwrap();
        assert!(matches!(r.spec().kind, Kind::Animation { .. }));
        let name = value("name");
        if name == "BLANK" {
            assert_eq!(c.name, cp::MISSING_BLANK);
            assert_eq!(symbol_catalog::resolve(name), None);
        } else {
            assert_eq!(symbol_catalog::label(c.name), Some(name));
        }
        assert_eq!(c.bring_to_front, value("front") == "true");
        assert_eq!(
            c.duration,
            if value("duration") == "undefined" {
                Duration::Undefined
            } else {
                Duration::Seconds(value("duration").parse().unwrap())
            }
        );
        assert_eq!(r.duration().unwrap(), c.duration);
        assert!(!cp::instance_config(r).unwrap().has_end_duration);
        rows += 1;
    }
    assert_eq!(rows, 68);
    for id in 0..147 {
        let r = Registration::from_index(id).unwrap();
        if !matches!(r.spec().kind, Kind::Animation { .. }) {
            assert!(cp::animation_config(r).is_err())
        }
    }
}
