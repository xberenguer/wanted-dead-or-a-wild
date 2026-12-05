use wanted_round::{
    renderer_admission::Registration,
    symbol_animation::{Element, Name, Symbol},
    symbol_scene::{
        self as ss, Construction,
        targets::{Binding, Scene},
    },
    symbol_tween as st,
    text_tween::{Completion, Object, State},
};
const IDS: [u8; 10] = [4, 5, 6, 119, 120, 121, 122, 123, 124, 125];
#[derive(Clone, Debug)]
struct Snapshot {
    cache: State,
    scale: [f64; 3],
    flags: u32,
    materials: [[f64; 4]; 3],
    mask: u8,
}
fn snapshot<S: Scene>(s: &S, cache: State, e: [Element; 3]) -> Snapshot {
    Snapshot {
        cache,
        scale: s.scale(Symbol(1)).unwrap(),
        flags: s.holder_flags(Symbol(1)).unwrap(),
        materials: e.map(|e| s.surface(e).unwrap().color()),
        mask: (0..s.child_count(Symbol(1))).fold(0, |m, i| {
            m | (1
                << e.iter()
                    .position(|&e| Some(e) == s.child_at(Symbol(1), i))
                    .unwrap())
        }),
    }
}
fn close(a: &Snapshot, b: &Snapshot, label: &str) {
    for (g, w) in a
        .cache
        .scale
        .into_iter()
        .chain(a.cache.color)
        .chain(a.scale)
        .chain(a.materials.into_iter().flatten())
        .zip(
            b.cache
                .scale
                .into_iter()
                .chain(b.cache.color)
                .chain(b.scale)
                .chain(b.materials.into_iter().flatten()),
        )
    {
        assert!((g - w).abs() < 1e-12, "{label}: {g} != {w}")
    }
    assert_eq!((a.flags, a.mask), (b.flags, b.mask), "{label}");
}
struct Reader {
    at: usize,
    b: &'static [u8],
}
impl Reader {
    fn byte(&mut self) -> u8 {
        let v = self.b[self.at];
        self.at += 1;
        v
    }
    fn word(&mut self) -> u16 {
        u16::from_le_bytes([self.byte(), self.byte()])
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(core::array::from_fn(|_| self.byte()))
    }
    fn f64(&mut self) -> f64 {
        let p = self.at;
        self.at += 8;
        f64::from_le_bytes(self.b[p..self.at].try_into().unwrap())
    }
    fn snapshot(&mut self) -> Snapshot {
        Snapshot {
            cache: State {
                scale: core::array::from_fn(|_| self.f64()),
                color: core::array::from_fn(|_| self.f64()),
            },
            scale: core::array::from_fn(|_| self.f64()),
            flags: self.u32(),
            materials: core::array::from_fn(|_| core::array::from_fn(|_| self.f64())),
            mask: self.byte(),
        }
    }
}
use ss::targets::pool::{Pool, Ticket};
enum Player {
    Direct(Object),
    Shared {
        pool: Box<Pool<3, 1>>,
        tickets: Vec<Ticket>,
    },
}
impl Player {
    fn new(s: &mut impl Scene, shared: bool) -> Self {
        if shared {
            let mut memory = Box::<Pool<3, 1>>::new_uninit();
            let p = Pool::initialize(&mut memory).unwrap();
            p.register(Symbol(1), s).unwrap();
            Self::Shared {
                pool: unsafe { memory.assume_init() },
                tickets: vec![],
            }
        } else {
            Self::Direct(
                Binding {
                    scene: s,
                    symbol: Symbol(1),
                }
                .initialize()
                .unwrap(),
            )
        }
    }
    fn state(&mut self) -> State {
        match self {
            Self::Direct(o) => o.state(),
            Self::Shared { pool, .. } => pool.state(Symbol(1)).unwrap(),
        }
    }
    fn begin(&mut self, batch: &[wanted_round::text_tween::Tween], s: &mut impl Scene) -> u32 {
        match self {
            Self::Direct(o) => o
                .begin_bound(
                    batch,
                    &mut Binding {
                        scene: s,
                        symbol: Symbol(1),
                    },
                )
                .unwrap(),
            Self::Shared { pool, tickets } => {
                tickets.push(pool.begin(Symbol(1), batch, s).unwrap());
                tickets.len() as u32
            }
        }
    }
    fn advance(&mut self, dt: f64, s: &mut impl Scene) {
        match self {
            Self::Direct(o) => o
                .advance_bound(
                    dt,
                    &mut Binding {
                        scene: s,
                        symbol: Symbol(1),
                    },
                )
                .unwrap(),
            Self::Shared { pool, .. } => pool.advance(Symbol(1), dt, s).unwrap(),
        }
    }
    fn next(&mut self) -> Option<Completion> {
        match self {
            Self::Direct(o) => o.next_completion(),
            Self::Shared { pool, tickets } => {
                pool.next_completion(Symbol(1))
                    .unwrap()
                    .map(|d| Completion {
                        group: tickets.iter().position(|&t| t == d.ticket).unwrap() as u32 + 1,
                        success: d.success,
                    })
            }
        }
    }
    fn park(&mut self) {
        if let Self::Shared { pool, .. } = self {
            pool.park(Symbol(1)).unwrap();
        }
    }
    fn assert_idle(&mut self) {
        match self {
            Self::Direct(o) => assert!(!o.active()),
            Self::Shared { pool, .. } => {
                assert!(pool.park(Symbol(1)).unwrap());
                assert_eq!(pool.active_players(), 0)
            }
        }
    }
}
fn collect(s: &impl Scene, o: &mut Player, e: [Element; 3], out: &mut Vec<(Completion, Snapshot)>) {
    while let Some(done) = o.next() {
        out.push((done, snapshot(s, o.state(), e)))
    }
    o.park()
}
fn run<S: TestScene>(
    s: &mut S,
    e: [Element; 3],
    r: &mut Reader,
    index: usize,
    scenario: u8,
    dt: &[f64],
    delay: f64,
    shared: bool,
) -> usize {
    s.set_scale(Symbol(1), [0.8, 1.2, 1.]).unwrap();
    for (i, c) in [
        [0.2, 0.5, 0.7, 0.9],
        [1.4, 0.8, 0.3, 0.2],
        [0.4, 0.9, 0.2, 0.7],
    ]
    .into_iter()
    .enumerate()
    {
        s.material_mut(e[i]).unwrap().set_color(c).unwrap()
    }
    let mut object = Player::new(s, shared);
    if scenario == 1 {
        object.advance(0., s)
    }
    if scenario == 2 {
        s.set_scale(Symbol(1), [1.4, 0.6, 1.1]).unwrap();
        s.material_mut(e[0])
            .unwrap()
            .set_color([0.7, 0.3, 0.2, 0.4])
            .unwrap()
    }
    let batch = st::calculate(
        Some(
            st::registration(Registration::from_index(IDS[index]).unwrap())
                .unwrap()
                .start,
        ),
        delay,
    )
    .unwrap();
    assert_eq!(object.begin(batch.as_slice(), s), 1);
    let mut events = vec![];
    let mut observed = 0;
    collect(s, &mut object, e, &mut events);
    for frame in 0..181 {
        if scenario == 3 {
            match frame {
                3 => s.append(Symbol(1), e[2]).unwrap(),
                5 => {
                    s.set_scale(Symbol(1), [0.65, 1.5, 0.9]).unwrap();
                    s.material_mut(e[0])
                        .unwrap()
                        .set_color([0.1, 0.2, 0.3, 0.4])
                        .unwrap()
                }
                7 => s.detach(e[0]).unwrap(),
                8 => {
                    let recipe = st::registration(Registration::from_index(123).unwrap()).unwrap();
                    assert_eq!(object.begin(recipe.start, s), 2);
                    collect(s, &mut object, e, &mut events)
                }
                9 => {
                    for e in e {
                        s.detach(e).unwrap()
                    }
                }
                12 => {
                    s.append(Symbol(1), e[0]).unwrap();
                    s.append(Symbol(1), e[2]).unwrap()
                }
                70 => {
                    s.material_mut(e[0])
                        .unwrap()
                        .set_color([0.6, 0.7, 0.8, 0.9])
                        .unwrap();
                    s.material_mut(e[2])
                        .unwrap()
                        .set_color([0.2, 0.3, 0.4, 0.3])
                        .unwrap()
                }
                _ => {}
            }
        }
        if frame > 0 {
            object.advance(dt[(frame - 1) % dt.len()], s);
            collect(s, &mut object, e, &mut events)
        }
        let label = format!("recipe{index} scenario{scenario} frame{frame}");
        close(&snapshot(s, object.state(), e), &r.snapshot(), &label);
        let count = r.byte() as usize;
        assert_eq!(events.len(), count, "{label} events");
        for (got, state) in events.drain(..) {
            let expected = Completion {
                group: r.byte() as u32,
                success: r.byte() != 0,
            };
            assert_eq!(got, expected, "{label}");
            close(&state, &r.snapshot(), &format!("{label} callback"));
            observed += 1
        }
    }
    object.assert_idle();
    observed
}
// Both graph backends must expose actual append/detach operations to the test.
trait TestScene: Scene {
    fn append(
        &mut self,
        s: Symbol,
        e: Element,
    ) -> Result<(), wanted_round::symbol_animation::Error>;
}
impl<const N: usize, const E: usize> TestScene for ss::Graph<N, E> {
    fn append(
        &mut self,
        s: Symbol,
        e: Element,
    ) -> Result<(), wanted_round::symbol_animation::Error> {
        self.append(s, e)
    }
}
impl<const N: usize, const E: usize, const NS: usize, const MS: usize> TestScene
    for ss::compact::Graph<N, E, NS, MS>
{
    fn append(
        &mut self,
        s: Symbol,
        e: Element,
    ) -> Result<(), wanted_round::symbol_animation::Error> {
        self.append(s, e)
    }
}
fn replay(compact: bool, shared: bool) {
    let b = include_bytes!("fixtures/target_binding/traces.bin");
    assert_eq!(&b[..8], b"ZBND\x01\0\0\0");
    let mut r = Reader { at: 8, b };
    assert_eq!(r.byte(), 120);
    let mut total = 0;
    for _ in 0..120 {
        let index = r.byte() as usize;
        let scenario = r.byte();
        let n = r.byte();
        let dt: Vec<_> = (0..n).map(|_| r.f64()).collect();
        let delay = r.f64();
        assert_eq!(r.word(), 181);
        if compact {
            let mut memory = Box::<ss::compact::Graph<3, 0, 8, 8>>::new_uninit();
            let s = ss::compact::Graph::initialize(&mut memory).unwrap();
            let e = core::array::from_fn(|i| {
                s.bind(
                    Symbol(i as u16 + 1),
                    Construction::original(Name(0)).unwrap(),
                )
                .unwrap()
            });
            s.append(Symbol(1), e[1]).unwrap();
            total += run(s, e, &mut r, index, scenario, &dt, delay, shared);
            s.audit().unwrap()
        } else {
            let mut memory = Box::<ss::Graph<3, 0>>::new_uninit();
            let s = ss::Graph::initialize(&mut memory).unwrap();
            let e = core::array::from_fn(|i| {
                s.bind(
                    Symbol(i as u16 + 1),
                    Construction::original(Name(0)).unwrap(),
                )
                .unwrap()
            });
            s.append(Symbol(1), e[1]).unwrap();
            total += run(s, e, &mut r, index, scenario, &dt, delay, shared)
        }
    }
    assert_eq!(total, 150);
    assert_eq!(r.at, b.len());
}
#[test]
fn dense_scene_binding_matches_original_transform_materials_and_callbacks() {
    replay(false, false)
}
#[test]
fn compact_scene_binding_matches_original_transform_materials_and_callbacks() {
    replay(true, false)
}

#[test]
fn pooled_dense_binding_matches_original_including_idle_and_reuse() {
    replay(false, true)
}
#[test]
fn pooled_compact_binding_matches_original_including_idle_and_reuse() {
    replay(true, true)
}
