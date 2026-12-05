use wanted_round::{
    renderer_admission::Registration,
    symbol_animation::{Name, Scene as _, Symbol},
    symbol_scene::{
        self as ss,
        targets::{
            Binding, Scene,
            pool::{Pool, Ticket},
        },
    },
    symbol_tween as st,
    text_tween::{self as tt, Object, State},
};
const IDS: [u8; 10] = [4, 5, 6, 119, 120, 121, 122, 123, 124, 125];
const HOME: State = State {
    scale: [0.8, 1.2, 1., 1.],
    color: [1.; 4],
};
struct Reader {
    at: usize,
    b: &'static [u8],
}
impl Reader {
    fn byte(&mut self) -> u8 {
        let n = self.b[self.at];
        self.at += 1;
        n
    }
    fn word(&mut self) -> u16 {
        u16::from_le_bytes([self.byte(), self.byte()])
    }
    fn double(&mut self) -> f64 {
        let at = self.at;
        self.at += 8;
        f64::from_le_bytes(self.b[at..self.at].try_into().unwrap())
    }
    fn state(&mut self) -> [f64; 15] {
        core::array::from_fn(|_| self.double())
    }
}
#[derive(Clone, Copy)]
enum Token {
    Direct(u32),
    Shared(Ticket),
}
enum Player {
    Direct(Object),
    Shared(Box<Pool<1, 1>>),
}
impl Player {
    fn state(&mut self) -> State {
        match self {
            Self::Direct(o) => o.state(),
            Self::Shared(p) => p.state(Symbol(1)).unwrap(),
        }
    }
    fn begin(&mut self, batch: &[tt::Tween], s: &mut ss::Graph<1, 0>) -> Token {
        match self {
            Self::Direct(o) => Token::Direct(
                o.begin_unarmed_bound(
                    batch,
                    &mut Binding {
                        scene: s,
                        symbol: Symbol(1),
                    },
                )
                .unwrap(),
            ),
            Self::Shared(p) => Token::Shared(p.begin_unarmed(Symbol(1), batch, s).unwrap()),
        }
    }
    fn arm(&mut self, t: Token) {
        match (self, t) {
            (Self::Direct(o), Token::Direct(id)) => o.arm_begin(id).unwrap(),
            (Self::Shared(p), Token::Shared(t)) => p.arm_begin(t).unwrap(),
            _ => panic!(),
        }
    }
    fn next(&mut self) -> Option<(Token, bool)> {
        match self {
            Self::Direct(o) => o
                .next_completion()
                .map(|d| (Token::Direct(d.group), d.success)),
            Self::Shared(p) => p
                .next_completion(Symbol(1))
                .unwrap()
                .map(|d| (Token::Shared(d.ticket), d.success)),
        }
    }
    fn advance(&mut self, dt: f64, s: &mut ss::Graph<1, 0>) {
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
            Self::Shared(p) => p.advance(Symbol(1), dt, s).unwrap(),
        }
    }
    fn cancel(&mut self, finish: bool) {
        match self {
            Self::Direct(o) => o.cancel(finish).unwrap(),
            Self::Shared(p) => p.cancel(Symbol(1), finish).unwrap(),
        }
    }
    fn reset(&mut self) {
        match self {
            Self::Direct(o) => o.reset(HOME).unwrap(),
            Self::Shared(p) => p.reset(Symbol(1), HOME).unwrap(),
        }
    }
    fn park(&mut self) {
        if let Self::Shared(p) = self {
            p.park(Symbol(1)).unwrap();
        }
    }
}
struct Event {
    tag: u8,
    id: u8,
    success: bool,
    state: [f64; 15],
}
struct Driver {
    scene: Box<ss::Graph<1, 0>>,
    player: Player,
    tickets: Vec<Token>,
    events: Vec<Event>,
    inside: bool,
    reenter: bool,
}
impl Driver {
    fn snapshot(&mut self) -> [f64; 15] {
        let st = self.player.state();
        let sc = self.scene.scale(Symbol(1)).unwrap();
        let c = self
            .scene
            .surface(wanted_round::symbol_animation::Element(1))
            .unwrap()
            .color();
        let mut out = [0.; 15];
        out[..4].copy_from_slice(&st.scale);
        out[4..8].copy_from_slice(&st.color);
        out[8..11].copy_from_slice(&sc);
        out[11..].copy_from_slice(&c);
        out
    }
    fn mark(&mut self, tag: u8, id: u8, success: bool) {
        let state = self.snapshot();
        self.events.push(Event {
            tag,
            id,
            success,
            state,
        })
    }
    fn drain(&mut self) {
        while let Some((t, success)) = self.player.next() {
            let id = self
                .tickets
                .iter()
                .position(|old| match (old, t) {
                    (Token::Direct(a), Token::Direct(b)) => *a == b,
                    (Token::Shared(a), Token::Shared(b)) => *a == b,
                    _ => false,
                })
                .unwrap() as u8
                + 1;
            self.mark(1, id, success);
            if self.reenter && id == 1 && self.inside {
                self.mark(4, 0, false);
                self.advance(0.);
                self.mark(5, 0, false)
            }
        }
        self.player.park();
    }
    fn begin(&mut self, batch: &[tt::Tween]) {
        let id = self.tickets.len() as u8 + 1;
        let ticket = self.player.begin(batch, &mut self.scene);
        self.tickets.push(ticket);
        self.drain();
        self.player.arm(ticket);
        self.mark(2, id, false);
    }
    fn advance(&mut self, dt: f64) {
        self.player.advance(dt, &mut self.scene);
        self.drain()
    }
}
fn close(got: [f64; 15], want: [f64; 15], label: &str) {
    for (a, b) in got.into_iter().zip(want) {
        assert!((a - b).abs() < 1e-12, "{label}: {a} != {b}")
    }
}
fn replay(shared: bool) {
    let b = include_bytes!("fixtures/target_lifecycle/traces.bin");
    assert_eq!(&b[..8], b"ZLIF\x01\0\0\0");
    let mut r = Reader { at: 8, b };
    assert_eq!(r.byte(), 120);
    let mut total = 0;
    for case in 0..120 {
        let index = r.byte() as usize;
        let scenario = r.byte();
        let n = r.byte();
        let dt: Vec<_> = (0..n).map(|_| r.double()).collect();
        let delay = r.double();
        assert_eq!(r.word(), 181);
        let mut sm = Box::<ss::Graph<1, 0>>::new_uninit();
        let scene = ss::Graph::initialize(&mut sm).unwrap();
        let e = scene
            .bind(Symbol(1), ss::Construction::original(Name(0)).unwrap())
            .unwrap();
        scene.set_scale(Symbol(1), [0.8, 1.2, 1.]).unwrap();
        scene
            .material_mut(e)
            .unwrap()
            .set_color([0.2, 0.5, 0.7, 0.9])
            .unwrap();
        let player = if shared {
            let mut pm = Box::<Pool<1, 1>>::new_uninit();
            let p = Pool::initialize(&mut pm).unwrap();
            p.register(Symbol(1), scene).unwrap();
            Player::Shared(unsafe { pm.assume_init() })
        } else {
            Player::Direct(
                Binding {
                    scene,
                    symbol: Symbol(1),
                }
                .initialize()
                .unwrap(),
            )
        };
        let mut d = Driver {
            scene: unsafe { sm.assume_init() },
            player,
            tickets: vec![],
            events: vec![],
            inside: false,
            reenter: scenario == 3,
        };
        let recipe = st::registration(Registration::from_index(IDS[index]).unwrap()).unwrap();
        let batch = st::calculate(Some(recipe.start), delay).unwrap();
        d.begin(batch.as_slice());
        for frame in 0..181 {
            if frame == 3 {
                if scenario == 2 {
                    d.player.reset()
                } else {
                    d.player.cancel(scenario == 1)
                }
                d.mark(3, 0, false)
            }
            if frame == 4 && scenario == 3 {
                d.inside = true;
                d.begin(
                    st::registration(Registration::from_index(121).unwrap())
                        .unwrap()
                        .start,
                );
                d.inside = false
            }
            if frame > 0 && frame != 3 && !(frame == 4 && scenario == 3) {
                d.advance(dt[(frame - 1) % dt.len()])
            }
            let label = format!("case{case} frame{frame}");
            close(d.snapshot(), r.state(), &label);
            let count = r.byte() as usize;
            assert_eq!(d.events.len(), count, "{label}");
            for e in d.events.drain(..) {
                assert_eq!(
                    (e.tag, e.id, e.success),
                    (r.byte(), r.byte(), r.byte() != 0),
                    "{label}"
                );
                close(e.state, r.state(), &label);
                total += 1;
            }
        }
    }
    assert_eq!(total, 468);
    assert_eq!(r.at, b.len());
}
#[test]
fn object_cancel_reset_finish_and_reentrant_eager_completion_match_original() {
    replay(false)
}
#[test]
fn pooled_cancel_reset_finish_and_reentrant_eager_completion_match_original() {
    replay(true)
}
