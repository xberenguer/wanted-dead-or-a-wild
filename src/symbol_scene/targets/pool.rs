//! Persistent per-wrapper caches with a bounded shared active-player arena.
//! Inactive wrappers retain exact values without a full 3472-byte Object each.
use super::{Binding, Scene};
use crate::{
    symbol_animation::{Error as SceneError, Symbol},
    text_tween::{self as tt, Object, State, Tween},
};
use core::mem::MaybeUninit;
const NONE: u16 = u16::MAX;
#[derive(Clone, Copy)]
struct Cache {
    state: State,
    player: u16,
    faulted: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket {
    pub symbol: Symbol,
    pub epoch: u32,
    pub group: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Completion {
    pub ticket: Ticket,
    pub success: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Capacity,
    Duplicate,
    State,
    Referenced,
    Sequence,
    Tween(tt::Error),
    Scene(SceneError),
}
impl From<SceneError> for Error {
    fn from(e: SceneError) -> Self {
        Self::Scene(e)
    }
}
impl From<tt::BoundError<SceneError>> for Error {
    fn from(e: tt::BoundError<SceneError>) -> Self {
        match e {
            tt::BoundError::Tween(e) => Self::Tween(e),
            tt::BoundError::Target(e) => Self::Scene(e),
        }
    }
}
/// O is the real native Symbol key namespace; A bounds simultaneously live
/// player epochs. Pool capacity errors never evict another target or its work.
pub struct Pool<const O: usize, const A: usize> {
    caches: [Option<Cache>; O],
    epochs: [u32; O],
    owners: [Option<Symbol>; A],
    players: [MaybeUninit<Object>; A],
}
impl<const O: usize, const A: usize> Pool<O, A> {
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        if O == 0 || O > u16::MAX as usize || A == 0 || A >= u16::MAX as usize {
            return Err(Error::Capacity);
        }
        let p = storage.as_mut_ptr();
        unsafe {
            for i in 0..O {
                core::ptr::addr_of_mut!((*p).caches)
                    .cast::<Option<Cache>>()
                    .add(i)
                    .write(None);
                core::ptr::addr_of_mut!((*p).epochs)
                    .cast::<u32>()
                    .add(i)
                    .write(0)
            }
            for i in 0..A {
                core::ptr::addr_of_mut!((*p).owners)
                    .cast::<Option<Symbol>>()
                    .add(i)
                    .write(None);
                core::ptr::addr_of_mut!((*p).players)
                    .cast::<MaybeUninit<Object>>()
                    .add(i)
                    .write(MaybeUninit::uninit())
            }
            Ok(&mut *p)
        }
    }
    fn index(s: Symbol) -> Result<usize, Error> {
        let i = s.0.checked_sub(1).ok_or(Error::Input)? as usize;
        if i >= O { Err(Error::Input) } else { Ok(i) }
    }
    fn cached(&self, s: Symbol) -> Result<(usize, Cache), Error> {
        let i = Self::index(s)?;
        let c = self.caches[i].ok_or(Error::State)?;
        if c.faulted {
            return Err(Error::State);
        }
        Ok((i, c))
    }
    fn player(&mut self, s: Symbol) -> Result<&mut Object, Error> {
        let (_, c) = self.cached(s)?;
        let i = c.player as usize;
        if self.owners.get(i) != Some(&Some(s)) {
            return Err(Error::State);
        }
        Ok(unsafe { self.players[i].assume_init_mut() })
    }
    /// Call at actual wrapper construction/z.init(null), not lazily at its
    /// first tween: source inactive updates can change caches in between.
    pub fn register(&mut self, s: Symbol, scene: &mut impl Scene) -> Result<(), Error> {
        let i = Self::index(s)?;
        if self.caches[i].is_some() {
            return Err(Error::Duplicate);
        }
        let scale = scene.scale(s)?;
        self.caches[i] = Some(Cache {
            state: State {
                scale: [scale[0], scale[1], scale[2], 1.],
                color: [1.; 4],
            },
            player: NONE,
            faulted: false,
        });
        Ok(())
    }
    pub fn state(&mut self, s: Symbol) -> Result<State, Error> {
        let (_, c) = self.cached(s)?;
        if c.player == NONE {
            Ok(c.state)
        } else {
            Ok(self.player(s)?.state())
        }
    }
    fn allocate(&mut self, s: Symbol) -> Result<(), Error> {
        let (i, c) = self.cached(s)?;
        if c.player != NONE {
            return Ok(());
        }
        let slot = self
            .owners
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Capacity)?;
        let next = self.epochs[i].checked_add(1).ok_or(Error::Sequence)?;
        let object = Object::with_state(c.state).map_err(Error::Tween)?;
        self.players[slot].write(object);
        self.owners[slot] = Some(s);
        self.epochs[i] = next;
        self.caches[i].as_mut().unwrap().player = slot as u16;
        Ok(())
    }
    pub fn begin(
        &mut self,
        s: Symbol,
        recipe: &[Tween],
        scene: &mut impl Scene,
    ) -> Result<Ticket, Error> {
        let t = self.begin_unarmed(s, recipe, scene)?;
        self.arm_begin(t)?;
        Ok(t)
    }
    pub fn begin_unarmed(
        &mut self,
        s: Symbol,
        recipe: &[Tween],
        scene: &mut impl Scene,
    ) -> Result<Ticket, Error> {
        self.allocate(s)?;
        let i = Self::index(s)?;
        match self
            .player(s)?
            .begin_unarmed_bound(recipe, &mut Binding { scene, symbol: s })
        {
            Ok(group) => Ok(Ticket {
                symbol: s,
                epoch: self.epochs[i],
                group,
            }),
            Err(tt::BoundError::Tween(e)) => Err(Error::Tween(e)),
            Err(tt::BoundError::Target(e)) => {
                self.caches[i].as_mut().unwrap().faulted = true;
                Err(Error::Scene(e))
            }
        }
    }
    pub fn arm_begin(&mut self, t: Ticket) -> Result<(), Error> {
        if !self.same_epoch(t) {
            return Err(Error::State);
        }
        self.player(t.symbol)?
            .arm_begin(t.group)
            .map_err(Error::Tween)
    }
    /// Once at the caller's actual source-object traversal boundary, including
    /// idle channels. Drawing/state lookup never updates a wrapper or a scene.
    pub fn advance(&mut self, s: Symbol, dt: f64, scene: &mut impl Scene) -> Result<(), Error> {
        if !dt.is_finite() || dt < 0. {
            return Err(Error::Input);
        }
        let (i, c) = self.cached(s)?;
        if c.player != NONE {
            if let Err(e) = self
                .player(s)?
                .advance_bound(dt, &mut Binding { scene, symbol: s })
            {
                if matches!(e, tt::BoundError::Target(_)) {
                    self.caches[i].as_mut().unwrap().faulted = true
                }
                return Err(e.into());
            }
        } else {
            use tt::Target;
            let mut target = Binding { scene, symbol: s };
            let state = &mut self.caches[i].as_mut().unwrap().state;
            if let Err(e) = target
                .scale(&mut state.scale, false)
                .and_then(|_| target.color(&mut state.color, false))
            {
                self.caches[i].as_mut().unwrap().faulted = true;
                return Err(Error::Scene(e));
            }
        }
        Ok(())
    }
    pub fn cancel(&mut self, s: Symbol, finish: bool) -> Result<(), Error> {
        let (_, c) = self.cached(s)?;
        if c.player != NONE {
            self.player(s)?.cancel(finish).map_err(Error::Tween)?;
        }
        Ok(())
    }
    pub fn reset(&mut self, s: Symbol, home: State) -> Result<(), Error> {
        Object::with_state(home).map_err(Error::Tween)?;
        let (i, c) = self.cached(s)?;
        if c.player == NONE {
            self.caches[i].as_mut().unwrap().state = home;
        } else {
            self.player(s)?.reset(home).map_err(Error::Tween)?;
        }
        Ok(())
    }
    pub fn next_completion(&mut self, s: Symbol) -> Result<Option<Completion>, Error> {
        let (i, c) = self.cached(s)?;
        if c.player == NONE {
            return Ok(None);
        }
        let epoch = self.epochs[i];
        Ok(self.player(s)?.next_completion().map(|d| Completion {
            ticket: Ticket {
                symbol: s,
                epoch,
                group: d.group,
            },
            success: d.success,
        }))
    }
    /// Park only after the caller has processed every returned completion and
    /// mirrored its raw future readiness. Cached vectors survive unchanged.
    /// Epoch changes on reuse, so old tickets cannot identify a new player.
    pub fn park(&mut self, s: Symbol) -> Result<bool, Error> {
        let (i, c) = self.cached(s)?;
        if c.player == NONE {
            return Ok(true);
        }
        let o = self.player(s)?;
        if o.active() || o.has_pending_completions() {
            return Ok(false);
        }
        let state = o.state();
        unsafe { self.players[c.player as usize].assume_init_drop() };
        self.owners[c.player as usize] = None;
        self.caches[i] = Some(Cache {
            state,
            player: NONE,
            faulted: false,
        });
        Ok(true)
    }
    pub fn same_epoch(&self, t: Ticket) -> bool {
        self.cached(t.symbol)
            .is_ok_and(|(i, c)| c.player != NONE && self.epochs[i] == t.epoch)
    }
    pub fn unregister(&mut self, s: Symbol) -> Result<(), Error> {
        let (i, c) = self.cached(s)?;
        if c.player != NONE {
            return Err(Error::Referenced);
        }
        self.caches[i] = None;
        Ok(())
    }
    pub fn active_players(&self) -> usize {
        self.owners.iter().flatten().count()
    }
}
