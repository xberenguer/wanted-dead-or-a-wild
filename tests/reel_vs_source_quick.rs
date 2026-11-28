use wanted_round::reel_vs::quick_stop::*;
struct R {
    b: &'static [u8],
    p: usize,
}
impl R {
    fn u8(&mut self) -> u8 {
        let v = self.b[self.p];
        self.p += 1;
        v
    }
    fn u16(&mut self) -> u16 {
        let v = u16::from_le_bytes(self.b[self.p..self.p + 2].try_into().unwrap());
        self.p += 2;
        v
    }
    fn f(&mut self) -> f64 {
        let v = f64::from_le_bytes(self.b[self.p..self.p + 8].try_into().unwrap());
        self.p += 8;
        v
    }
    fn text(&mut self) -> String {
        let n = self.u16() as usize;
        let s = std::str::from_utf8(&self.b[self.p..self.p + n])
            .unwrap()
            .to_owned();
        self.p += n;
        s
    }
}
struct Events {
    v: Vec<Event>,
    speed: [f64; 5],
    slow: [Option<f64>; 5],
}
impl Sink for Events {
    fn event(&mut self, e: Event) {
        if let Event::ResetSpeed(c) = e {
            self.speed[c as usize] = 1.;
            self.slow[c as usize] = None;
        }
        self.v.push(e)
    }
}
#[test]
fn twelve_literal_quick_stop_methods_and_forty_nine_future_snapshots() {
    let mut r = R {
        b: include_bytes!("fixtures/reel-vs/quick-stop-trace.bin"),
        p: 8,
    };
    assert_eq!(&r.b[..8], b"QSTOP01\0");
    assert_eq!(r.u8(), 12);
    let mut total = 0;
    for _ in 0..12 {
        let name = r.text();
        let mut p = Protocol::new();
        p.begin().unwrap();
        let mut f = Vec::new();
        let mut events = Events {
            v: Vec::new(),
            speed: [0.25; 5],
            slow: [Some(0.7); 5],
        };
        let steps = r.u8();
        total += steps;
        for _ in 0..steps {
            match r.u8() {
                0 => p.request(r.u8() != 0, &mut events).unwrap(),
                1 => {
                    let col = r.u8();
                    let delay = r.f();
                    let attn = r.f();
                    f.push(p.stop_reel(col, delay, attn, &mut events).unwrap());
                }
                2 => p.start_complete(),
                3 => p.update(r.f(), &mut events).unwrap(),
                4 => {
                    let id = r.u8();
                    let value = r.u8() != 0;
                    p.attention_complete(f[id as usize - 1], value, &mut events)
                        .unwrap();
                }
                _ => panic!(),
            }
            assert_eq!(p.quick_stop, r.u8() != 0, "{name}quick");
            assert_eq!(p.reveal_starting, r.u8() != 0, "{name}starting");
            assert_eq!(f.len(), r.u8() as usize);
            for id in &f {
                let result = p.result(*id).unwrap();
                let s = r.u8();
                assert_eq!(
                    result,
                    match s {
                        0 => None,
                        1 => Some(false),
                        2 => Some(true),
                        _ => panic!(),
                    },
                    "{name}future"
                );
            }
            let count = r.u8();
            assert_eq!(count as usize, p.pending_actions(), "{name}scheduled");
            for _ in 0..count {
                let col = r.u8() as usize;
                let expected = r.f();
                assert_eq!(
                    p.delayed_remaining(col).unwrap().to_bits(),
                    expected.to_bits(),
                    "{name}delay"
                );
            }
            let n = r.u16();
            assert_eq!(events.v.len(), n as usize, "{name}events");
            for e in &events.v {
                match (e, r.u8()) {
                    (Event::ResetSpeed(c), 0) => assert_eq!(*c, r.u8()),
                    (
                        Event::Attention {
                            column,
                            future,
                            duration,
                            with_event_grid,
                        },
                        1,
                    ) => {
                        assert_eq!(*column, r.u8());
                        assert_eq!(future.key(), r.u8() as u32);
                        assert_eq!(duration.to_bits(), r.f().to_bits());
                        assert_eq!(*with_event_grid, r.u8() != 0)
                    }
                    (Event::Resolved { future, value }, 2) => {
                        assert_eq!(future.key(), r.u8() as u32);
                        assert_eq!(*value, r.u8() != 0)
                    }
                    _ => panic!("{name}event"),
                }
            }
            for c in 0..5 {
                assert_eq!(r.f(), 0.25 + c as f64, "{name}position doesnot teleport");
                assert_eq!(r.f(), 0.125, "{name}velocity unchanged");
                assert_eq!(r.f(), events.speed[c]);
                let slow = if r.u8() != 0 { Some(r.f()) } else { None };
                assert_eq!(slow, events.slow[c]);
                assert_eq!(r.u8(), 2, "{name}phase unchanged");
            }
        }
    }
    assert_eq!(total, 49);
    assert_eq!(r.p, r.b.len());
}
