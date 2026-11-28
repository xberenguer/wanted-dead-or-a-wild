use objects::{Fresh, Provenance, Registration, depth};
use wanted_round::reel_vs::*;
struct R {
    b: &'static [u8],
    p: usize,
}
impl R {
    fn u8(&mut self) -> u8 {
        let x = self.b[self.p];
        self.p += 1;
        x
    }
    fn u16(&mut self) -> u16 {
        let x = u16::from_le_bytes(self.b[self.p..self.p + 2].try_into().unwrap());
        self.p += 2;
        x
    }
    fn i(&mut self) -> i32 {
        let x = i32::from_le_bytes(self.b[self.p..self.p + 4].try_into().unwrap());
        self.p += 4;
        x
    }
    fn f(&mut self) -> f64 {
        let x = f64::from_le_bytes(self.b[self.p..self.p + 8].try_into().unwrap());
        self.p += 8;
        x
    }
    fn text(&mut self) -> String {
        let n = self.u16() as usize;
        let x = std::str::from_utf8(&self.b[self.p..self.p + n])
            .unwrap()
            .to_owned();
        self.p += n;
        x
    }
}
fn near(a: f64, b: f64, n: &str) {
    assert!((a - b).abs() < 1e-12, "{n}: {a} vs {b}")
}
fn check(
    r: &mut R,
    m: &Retained<256, 17>,
    v: &Vs<256, 16>,
    elements: &[ElementId],
    tweens: &[Tween],
) {
    let name = r.text();
    assert_eq!(m.grid().height(), r.u8(), "{name}");
    for h in m.grid().cells() {
        assert_eq!(h.unwrap().key(), r.u16(), "{name}grid")
    }
    for _ in 0..r.u16() {
        let key = r.u16();
        let s = m.state(m.object(key).unwrap()).unwrap();
        assert_eq!(s.kind, r.u8(), "{name}kind");
        let rank = r.i();
        let refs = r.i();
        assert_eq!(
            s.uid_rank.map(|r| r as i32).unwrap_or(-1),
            rank,
            "{name}rank"
        );
        assert_eq!(s.references.unwrap_or(-1), refs, "{name}refs");
        assert_eq!(s.pose.attached, r.u8() != 0, "{name}parent");
        near(s.pose.x, r.f(), &name);
        near(s.pose.y, r.f(), &name);
        assert_eq!(s.pose.z.to_bits(), r.f().to_bits(), "{name}z");
        assert_eq!(
            v.override_duel(s.object).unwrap(),
            r.u8() != 0,
            "{name}override{key}"
        );
    }
    let n = r.u8();
    assert_eq!(n as usize, elements.len());
    for i in 0..n as usize {
        let id = r.u16();
        assert_eq!(elements[i].key(), id as u32);
        let owner = r.u16();
        let attached = r.u8() != 0;
        let disposed = r.u8() != 0;
        let complete = r.u8() != 0;
        let member = r.u8() != 0;
        let dx = r.f();
        let dy = r.f();
        let rate = r.u16();
        match v.pose(m, elements[i]) {
            Ok(p) => {
                assert_eq!(p.owner.key(), owner, "{name}owner");
                assert_eq!(p.attached, attached, "{name}child{owner}");
                assert_eq!(p.disposed, disposed, "{name}dispose");
                assert_eq!(p.complete, complete, "{name}completion");
                assert_eq!(
                    v.animator_member(elements[i]).unwrap(),
                    member,
                    "{name}activeMap"
                );
                near(p.delta_x, dx, &name);
                near(p.delta_y, dy, &name);
                assert_eq!(p.rate, rate, "{name}rate")
            }
            Err(Error::Missing) => assert!(
                disposed && !member && complete,
                "{name} only fully closed detached elements may be collected"
            ),
            x => panic!("{name} {x:?}"),
        }
    }
    assert_eq!(v.tracked_count(), r.u8() as usize, "{name}tracked");
    assert_eq!(tweens.len(), r.u8() as usize, "{name}tweens");
    for t in tweens {
        assert_eq!(t.element.key(), r.u16() as u32);
        near(t.from_alpha as f64, r.f(), &name);
        near(t.to_alpha as f64, r.f(), &name);
        assert_eq!(
            t.duration.to_bits(),
            r.f().to_bits(),
            "{name}authoredDuration"
        );
        assert_eq!(t.linear, r.u8() != 0)
    }
}
fn trigger(
    m: &mut Retained<256, 17>,
    p: &Producer,
    v: &mut Vs<256, 16>,
    row: u8,
    column: u8,
    bottom_wins: bool,
) -> Triggered {
    let plan = v
        .prepare(
            m,
            Action {
                row,
                column,
                bottom_wins,
                winner: 50,
                loser: 2,
            },
            11,
        )
        .unwrap();
    p.activate(m, Vs::<256, 16>::owner(plan), true, &mut NoHooks)
        .unwrap();
    v.played(m, plan, 1).unwrap()
}
fn grid() -> [[u8; 5]; 5] {
    let mut g = core::array::from_fn(|r| core::array::from_fn(|c| 1 + ((r * 5 + c) % 10) as u8));
    g[1][2] = 11;
    g[3][4] = 11;
    g
}
#[test]
fn seventeen_literal_trigger_reset_child_group_and_current_view_callback_snapshots() {
    let mut r = R {
        b: include_bytes!("fixtures/reel-vs/vs-trace.bin"),
        p: 8,
    };
    assert_eq!(&r.b[..8], b"VSLIFE01");
    assert_eq!(r.u8(), 2);
    for scenario in 0..2 {
        let _name = r.text();
        let n = r.u8();
        let mut arena = Box::<Retained<256, 17>>::new_uninit();
        let regs = core::array::from_fn::<_, 17, _>(|kind| Registration {
            kind: kind as u8,
            preallocate: 5,
        });
        let m = Retained::initialize(
            &mut arena,
            &regs,
            Provenance::NativePolicy { sha256: [1; 32] },
        )
        .unwrap();
        let mut p = Producer::new(producer::Config::wanted_backings()).unwrap();
        p.seed(m, grid(), &mut NoHooks).unwrap();
        let mut v = Vs::<256, 16>::new();
        v.begin_result(1).unwrap();
        let mut elements = Vec::new();
        let mut tweens = Vec::new();
        if scenario == 0 {
            assert_eq!(n, 12);
            check(&mut r, m, &v, &elements, &tweens);
            let a = trigger(m, &p, &mut v, 1, 2, false);
            elements.push(a.element);
            check(&mut r, m, &v, &elements, &tweens);
            v.completed(m, a.play).unwrap();
            check(&mut r, m, &v, &elements, &tweens);
            let b = trigger(m, &p, &mut v, 3, 4, true);
            elements.push(b.element);
            check(&mut r, m, &v, &elements, &tweens);
            v.set_rate(b.element, 500).unwrap();
            check(&mut r, m, &v, &elements, &tweens);
            v.completed(m, b.play).unwrap();
            check(&mut r, m, &v, &elements, &tweens);
            let mut requests = [None; 5];
            v.cleanup(false, &mut requests).unwrap();
            tweens.extend(requests.into_iter().flatten());
            check(&mut r, m, &v, &elements, &tweens);
            let s = m.state(a.owner).unwrap();
            m.depth_event(depth::Event::Position {
                object: a.owner,
                x: s.pose.x,
                y: s.pose.y - 0.2,
            })
            .unwrap();
            check(&mut r, m, &v, &elements, &tweens);
            {
                let mut h = ResetHooks {
                    state: &mut v,
                    peer: &mut NoHooks,
                };
                p.remove_symbol(m, a.owner, &mut h).unwrap();
            }
            check(&mut r, m, &v, &elements, &tweens);
            assert!(!v.tween_completed(a.element).unwrap());
            check(&mut r, m, &v, &elements, &tweens);
            assert!(v.tween_completed(b.element).unwrap());
            check(&mut r, m, &v, &elements, &tweens);
            {
                let mut h = ResetHooks {
                    state: &mut v,
                    peer: &mut NoHooks,
                };
                p.remove_symbol(m, b.owner, &mut h).unwrap();
            }
            check(&mut r, m, &v, &elements, &tweens);
        } else {
            assert_eq!(n, 5);
            let a = trigger(m, &p, &mut v, 1, 2, false);
            elements.push(a.element);
            check(&mut r, m, &v, &elements, &tweens);
            let old = m.freeze_visible();
            for top in [true, false] {
                let mut row = [None; 5];
                for c in 0..5 {
                    let base = m
                        .state(old.at(if top { 0 } else { 4 }, c).unwrap())
                        .unwrap();
                    let h = m
                        .checkout(
                            1,
                            Fresh {
                                x: 0.,
                                y: 0.,
                                z: 0.,
                                resting_z: 0.,
                                visible: true,
                                flags: 0,
                                stenciled: Some(false),
                                layer: 0,
                            },
                        )
                        .unwrap();
                    m.parent_write(h, true).unwrap();
                    m.depth_event(depth::Event::Position {
                        object: h,
                        x: base.pose.x,
                        y: base.pose.y + if top { 0.5 } else { -0.5 },
                    })
                    .unwrap();
                    m.depth_event(depth::Event::Visibility {
                        object: h,
                        visible: false,
                    })
                    .unwrap();
                    m.stencil(h, true).unwrap();
                    row[c] = Some(h);
                }
                if top {
                    m.prepend(row).unwrap()
                } else {
                    m.append(row).unwrap()
                }
            }
            check(&mut r, m, &v, &elements, &tweens);
            v.completed(m, a.play).unwrap();
            check(&mut r, m, &v, &elements, &tweens);
            let mut requests = [None; 5];
            v.cleanup(true, &mut requests).unwrap();
            tweens.extend(requests.into_iter().flatten());
            check(&mut r, m, &v, &elements, &tweens);
            v.tween_completed(a.element).unwrap();
            check(&mut r, m, &v, &elements, &tweens);
        }
    }
    assert_eq!(r.p, r.b.len());
}
