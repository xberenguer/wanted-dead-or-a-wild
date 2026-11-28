use wanted_round::presentation_timers::{Cursor, TimerPool};
fn schedule(p: &mut TimerPool<512, 147>, bank: u8, seconds: f64, tag: u32) {
    p.schedule(bank, seconds, tag).unwrap()
}
fn update(p: &mut TimerPool<512, 147>, bank: u8, delta: f64, trace: &mut Vec<String>) {
    let mut cursor = Cursor::<147>::new(bank, delta).unwrap();
    while let Some(tag) = p.next_expired(&mut cursor) {
        trace.push(format!("event|{bank}|{tag}|{}", p.live()));
        if tag == 13 {
            update(p, bank, 0.005, trace);
            schedule(p, bank, 0., 10013)
        } else if tag < 10000 && tag % 13 == 0 {
            schedule(p, bank, 0., tag + 10000);
            schedule(p, ((bank as u16 + 1) % 147) as u8, 0., tag + 20000)
        }
    }
}
#[test]
fn callbacks_precede_removal_across_147_banks_and_nested_same_bank_updates() {
    let input = include_str!("fixtures/presentation_timers/goldens.txt");
    let expected: Vec<_> = input.lines().filter(|l| !l.starts_with('#')).collect();
    let mut p = TimerPool::<512, 147>::new();
    let mut actual = Vec::new();
    let mut operations = 0;
    for line in &expected {
        if line.starts_with("event|") {
            continue;
        }
        let command = line.split('|').next().unwrap();
        let f: Vec<_> = command.split(',').collect();
        let bank = f[1].parse().unwrap();
        if f[0] == "s" {
            schedule(&mut p, bank, f[2].parse().unwrap(), f[3].parse().unwrap())
        } else {
            update(&mut p, bank, f[2].parse().unwrap(), &mut actual)
        }
        actual.push(format!("{command}|{}", p.live()));
        operations += 1;
    }
    assert_eq!(actual.len(), expected.len());
    for (i, (a, b)) in actual.iter().zip(&expected).enumerate() {
        assert_eq!(a, b, "source row {i}")
    }
    assert_eq!(operations, 12379);
    assert_eq!(actual.len() - operations, 709);
}
