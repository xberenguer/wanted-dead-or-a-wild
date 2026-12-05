//! Actual pooled native object -> All-target wrapper resources. No actor
//! eligibility, invented futures, Game mutation, renderer or independent clock.
use super::pool::{self, Completion, Pool, Ticket};
use crate::{
    reel_objects::{Handle, Retained},
    reel_producer::{self as producer, Boundary, Hooks},
    symbol_animation::{Error as SceneError, Symbol},
    symbol_catalog,
    symbol_scene::{Construction, compact::Graph},
    text_tween::{State, Tween},
};
use core::mem::MaybeUninit;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    State,
    Capacity,
    Scene(SceneError),
    Player(pool::Error),
    Model,
    Receiver,
}
impl From<SceneError> for Error {
    fn from(e: SceneError) -> Self {
        Self::Scene(e)
    }
}
impl From<pool::Error> for Error {
    fn from(e: pool::Error) -> Self {
        Self::Player(e)
    }
}
/// Update phases follow er.update: animator, All wrapper, Symbol wrapper and
/// attachments. These are external actors, never replaced with elapsed gates.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    Animator { object: Handle, dt: f64 },
    Completion(Completion),
    AfterAll { object: Handle, dt: f64 },
    Boundary(Boundary),
}
pub const UNIT_HOME: State = State {
    scale: [1.; 4],
    color: [1.; 4],
};
#[repr(C)]
pub struct Resources<
    const N: usize,
    const E: usize,
    const NS: usize,
    const MS: usize,
    const A: usize,
> {
    pub scene: Graph<N, E, NS, MS>,
    pub players: Pool<N, A>,
    kind: [Option<u8>; N],
    pub last_error: Option<Error>,
    pub updates: u64,
    pub eager_updates: u64,
}
impl<const N: usize, const E: usize, const NS: usize, const MS: usize, const A: usize>
    Resources<N, E, NS, MS, A>
{
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        let p = storage.as_mut_ptr();
        unsafe {
            Graph::initialize(
                &mut *core::ptr::addr_of_mut!((*p).scene)
                    .cast::<MaybeUninit<Graph<N, E, NS, MS>>>(),
            )?;
            Pool::initialize(
                &mut *core::ptr::addr_of_mut!((*p).players).cast::<MaybeUninit<Pool<N, A>>>(),
            )?;
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).kind)
                    .cast::<Option<u8>>()
                    .add(i)
                    .write(None)
            }
            core::ptr::addr_of_mut!((*p).last_error).write(None);
            core::ptr::addr_of_mut!((*p).updates).write(0);
            core::ptr::addr_of_mut!((*p).eager_updates).write(0);
            Ok(&mut *p)
        }
    }
    fn check(&self) -> Result<(), Error> {
        if self.last_error.is_some() {
            Err(Error::State)
        } else {
            Ok(())
        }
    }
    fn reject(&mut self, e: Error) -> Error {
        if self.last_error.is_none() {
            self.last_error = Some(e)
        }
        e
    }
    pub fn registered(&self, s: Symbol) -> bool {
        s.0.checked_sub(1)
            .and_then(|i| self.kind.get(i as usize))
            .is_some_and(Option::is_some)
    }
    pub fn registered_count(&self) -> usize {
        self.kind.iter().flatten().count()
    }
    fn construct(&mut self, s: Symbol, kind: u8) -> Result<(), Error> {
        self.check()?;
        let i = s.0.checked_sub(1).ok_or(Error::Input)? as usize;
        if i >= N {
            return Err(Error::Capacity);
        }
        if let Some(old) = self.kind[i] {
            return if old == kind {
                Ok(())
            } else {
                Err(Error::State)
            };
        }
        if kind == crate::game::BLANK {
            self.scene.bind_empty(s)?;
        } else {
            let c = Construction::original(symbol_catalog::native(kind).ok_or(Error::Input)?)
                .ok_or(Error::Input)?;
            self.scene.bind(s, c)?;
        }
        self.players.register(s, &mut self.scene)?;
        self.kind[i] = Some(kind);
        Ok(())
    }
    /// Mirror real preallocation BEFORE first producer seed/checkouts. The native
    /// identity's declared registration order is policy, not an original UID guess.
    pub fn preallocate(&mut self, m: &Retained<N, 17>) -> Result<(), Error> {
        self.check()?;
        if self.registered_count() != 0 || m.grid().cells().iter().any(Option::is_some) {
            return Err(Error::State);
        }
        for i in 0..m.identity().len() {
            let h = m.identity().allocated_at(i).ok_or(Error::Model)?;
            let kind = m.identity().kind(h).map_err(|_| Error::Model)?;
            self.construct(Symbol::pooled(h), kind)?;
            self.scene.set_live(Symbol::pooled(h), false)?;
        }
        Ok(())
    }
    pub fn mirror_parent(&mut self, h: Handle, m: &Retained<N, 17>) -> Result<(), Error> {
        let kind = m.identity().kind(h).map_err(|_| Error::Model)?;
        self.construct(Symbol::pooled(h), kind)?;
        let on = m.identity().parent_present(h).map_err(|_| Error::Model)?;
        let s = Symbol::pooled(h);
        if (self.scene.holder_flags(s)? & 32 != 0) != on {
            self.scene.set_live(s, on)?
        }
        Ok(())
    }
    fn drain<F>(&mut self, h: Handle, m: &mut Retained<N, 17>, emit: &mut F) -> Result<(), Error>
    where
        F: FnMut(&mut Self, &mut Retained<N, 17>, Event) -> Result<(), Error>,
    {
        while let Some(done) = self.players.next_completion(Symbol::pooled(h))? {
            emit(self, m, Event::Completion(done))?;
        }
        self.players.park(Symbol::pooled(h))?;
        Ok(())
    }
    /// Begin's eager update may resolve OLD property futures synchronously; deliver
    /// them before returning this actual ticket, allowing reentrant starts/resets.
    pub fn begin<F>(
        &mut self,
        h: Handle,
        recipe: &[Tween],
        m: &mut Retained<N, 17>,
        emit: &mut F,
    ) -> Result<Ticket, Error>
    where
        F: FnMut(&mut Self, &mut Retained<N, 17>, Event) -> Result<(), Error>,
    {
        self.check()?;
        let result = (|| {
            let ticket = self
                .players
                .begin_unarmed(Symbol::pooled(h), recipe, &mut self.scene)?;
            self.drain(h, m, emit)?;
            self.players.arm_begin(ticket)?;
            Ok(ticket)
        })();
        result.map_err(|e| self.reject(e))
    }
    fn update_one<F>(
        &mut self,
        h: Handle,
        dt: f64,
        m: &mut Retained<N, 17>,
        emit: &mut F,
    ) -> Result<(), Error>
    where
        F: FnMut(&mut Self, &mut Retained<N, 17>, Event) -> Result<(), Error>,
    {
        self.check()?;
        self.mirror_parent(h, m)?;
        emit(self, m, Event::Animator { object: h, dt })?;
        self.players
            .advance(Symbol::pooled(h), dt, &mut self.scene)?;
        self.drain(h, m, emit)?;
        emit(self, m, Event::AfterAll { object: h, dt })
    }
    /// Freeze source active-UID / visible / sticky order once before callbacks.
    /// The containing engine supplies dt exactly once; draws/observe never call it.
    pub fn update<F>(
        &mut self,
        m: &mut Retained<N, 17>,
        dt: f64,
        order: &mut [Handle; N],
        emit: &mut F,
    ) -> Result<(), Error>
    where
        F: FnMut(&mut Self, &mut Retained<N, 17>, Event) -> Result<(), Error>,
    {
        self.check()?;
        if !dt.is_finite() || dt < 0. {
            return Err(Error::Input);
        }
        let result = (|| {
            let seed = m.identity().first_handle().ok_or(Error::Model)?;
            let mut scratch = [seed; 60];
            let n = m
                .update_order(order, &mut scratch)
                .map_err(|_| Error::Model)?;
            for &h in &order[..n] {
                self.update_one(h, dt, m, emit)?;
                self.updates = self.updates.checked_add(1).ok_or(Error::Capacity)?;
            }
            Ok(())
        })();
        result.map_err(|e| self.reject(e))
    }
    pub fn boundary<F>(
        &mut self,
        e: Boundary,
        m: &mut Retained<N, 17>,
        emit: &mut F,
    ) -> Result<(), Error>
    where
        F: FnMut(&mut Self, &mut Retained<N, 17>, Event) -> Result<(), Error>,
    {
        self.check()?;
        let result = (|| {
            match e {
                Boundary::Created(h) => self.mirror_parent(h, m)?,
                Boundary::ResetCleared(h) => self.players.reset(Symbol::pooled(h), UNIT_HOME)?,
                Boundary::Eager(h) | Boundary::EndReelUpdate(h) => {
                    self.update_one(h, 0., m, emit)?;
                    self.eager_updates =
                        self.eager_updates.checked_add(1).ok_or(Error::Capacity)?;
                }
                _ => {}
            }
            emit(self, m, Event::Boundary(e))
        })();
        result.map_err(|e| self.reject(e))
    }
}
/// A receiver is mandatory: no raw completion is silently treated as finished.
pub struct Peer<'a, R, F> {
    pub resources: &'a mut R,
    pub emit: &'a mut F,
}
impl<const N: usize, const E: usize, const NS: usize, const MS: usize, const A: usize, F>
    Hooks<N, 17> for Peer<'_, Resources<N, E, NS, MS, A>, F>
where
    F: FnMut(&mut Resources<N, E, NS, MS, A>, &mut Retained<N, 17>, Event) -> Result<(), Error>,
{
    fn at(&mut self, e: Boundary, m: &mut Retained<N, 17>) -> Result<(), producer::Error> {
        self.resources
            .boundary(e, m, self.emit)
            .map_err(|_| producer::Error::Callback)
    }
    fn parent_written(
        &mut self,
        h: Handle,
        m: &mut Retained<N, 17>,
    ) -> Result<(), producer::Error> {
        let result = self.resources.mirror_parent(h, m);
        result.map_err(|e| {
            self.resources.reject(e);
            producer::Error::Callback
        })
    }
}
/// Normal firmware has no actor consumers connected yet. Unexpected completions
/// fail closed instead of manufacturing common-owner readiness or losing work.
pub fn no_actors<
    const N: usize,
    const E: usize,
    const NS: usize,
    const MS: usize,
    const A: usize,
>(
    _: &mut Resources<N, E, NS, MS, A>,
    _: &mut Retained<N, 17>,
    e: Event,
) -> Result<(), Error> {
    if matches!(e, Event::Completion(_)) {
        Err(Error::Receiver)
    } else {
        Ok(())
    }
}
