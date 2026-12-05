//! Core0-only retained backing owner; full feature/actor lifecycles remain separate.
//! Native registration/hash/outcome inputs are explicit local policy.
use core::mem::MaybeUninit;
use wanted_round::{
    app::App,
    asset_view::RenderAssets,
    reel_objects::{Handle, Provenance, Registration, Retained, depth},
    reel_vs::{Error, native::Session, render_bridge},
    render::ReelEffects,
    symbol_animation::{Event as AnimationEvent, Symbol},
    symbol_scene::{
        animators::Animators,
        targets::retained::{Error as TargetError, Event as TargetEvent, Peer, Resources},
    },
};
pub const OBJECTS: usize = 768;
pub type Targets = Resources<OBJECTS, 128, 128, 256, 32>;
pub type Named = Animators<OBJECTS, 128, 256, 24, 8, 256>;
/// SHA256 of assets/native-reel-policy.json; a declared native policy, not original metadata.
pub const POLICY_SHA256: [u8; 32] = [
    0xc8, 0x34, 0x77, 0xb4, 0x65, 0x72, 0x05, 0x45, 0xa9, 0xa9, 0xae, 0xa1, 0xba, 0xf4, 0xaa, 0x3f,
    0xf2, 0x6b, 0x4a, 0x73, 0x2c, 0x6c, 0x6f, 0xf3, 0x89, 0x0c, 0x7e, 0x49, 0x81, 0x58, 0x32, 0x85,
];
pub const ALIGNMENT: usize = core::mem::align_of::<Arena>();
pub const MEMORY_BYTES: usize = core::mem::size_of::<Arena>();
#[repr(C)]
pub struct Arena {
    model: MaybeUninit<Retained<OBJECTS, 17>>,
    targets: MaybeUninit<Targets>,
    named: MaybeUninit<Named>,
    draws: [MaybeUninit<depth::Draw>; 35],
    scope: [MaybeUninit<Handle>; OBJECTS],
}
pub struct Owner<'a> {
    model: &'a mut Retained<OBJECTS, 17>,
    targets: &'a mut Targets,
    named: &'a mut Named,
    last_update: u32,
    draws: &'a mut [depth::Draw; 35],
    scope: &'a mut [Handle; OBJECTS],
    session: Session<OBJECTS, 16>,
    traversal: u64,
    pub faults: u32,
    pub last_error: Option<Error>,
}
impl<'a> Owner<'a> {
    /// Arena must be a new exclusive, suitably aligned PSRAM allocation. No whole
    /// arena-sized struct temporary is constructed on the firmware stack.
    #[cold]
    #[inline(never)]
    pub fn initialize(
        storage: &'a mut MaybeUninit<Arena>,
        app: &App,
        now: u32,
        registrations: &[Registration],
        provenance: Provenance,
    ) -> Result<Self, Error> {
        let p = storage.as_mut_ptr();
        // Every typed region is disjoint. Only fully initialized fields are exposed;
        // the outer Arena itself is never assumed_init or read as an aggregate.
        let (model, targets, named, draws, scope) = unsafe {
            let model = Retained::initialize(
                &mut *core::ptr::addr_of_mut!((*p).model),
                registrations,
                provenance,
            )
            .map_err(|_| Error::Model)?;
            let targets = Targets::initialize(&mut *core::ptr::addr_of_mut!((*p).targets))
                .map_err(|_| Error::Model)?;
            targets.preallocate(model).map_err(|_| Error::Model)?;
            let named = Named::initialize(&mut *core::ptr::addr_of_mut!((*p).named))
                .map_err(|_| Error::Model)?;
            for i in 0..model.identity().len() {
                named
                    .register(Symbol::pooled(
                        model.identity().allocated_at(i).ok_or(Error::Model)?,
                    ))
                    .map_err(|_| Error::Model)?;
            }
            let seed = model.identity().first_handle().ok_or(Error::Input)?;
            let d = core::ptr::addr_of_mut!((*p).draws).cast::<MaybeUninit<depth::Draw>>();
            for i in 0..35 {
                (*d.add(i)).write(depth::Draw::scratch(seed));
            }
            let h = core::ptr::addr_of_mut!((*p).scope).cast::<MaybeUninit<Handle>>();
            for i in 0..OBJECTS {
                (*h.add(i)).write(seed);
            }
            (
                model,
                targets,
                named,
                &mut *d.cast::<[depth::Draw; 35]>(),
                &mut *h.cast::<[Handle; OBJECTS]>(),
            )
        };
        let session = Session::seed_with_hooks(
            model,
            &app.game,
            now,
            &mut Peer {
                resources: targets,
                emit: &mut |t: &mut Targets, m: &mut Retained<OBJECTS, 17>, e: TargetEvent| {
                    target_event(named, t, m, e)
                },
            },
        )?;
        Ok(Self {
            model,
            targets,
            named,
            last_update: now,
            draws,
            scope,
            session,
            traversal: 0,
            faults: 0,
            last_error: None,
        })
    }
    pub fn usable(&self) -> bool {
        self.session.usable() && self.targets.last_error.is_none()
    }
    fn reject(&mut self, error: Error) {
        if self.session.usable() {
            self.session.invalidate();
            self.faults = self.faults.saturating_add(1);
            self.last_error = Some(error)
        } else if self.last_error.is_none() {
            self.faults = self.faults.saturating_add(1);
            self.last_error = Some(error)
        }
    }
    /// Call after EACH actual App mutation, including every physical input and
    /// App.tick; observe is admission-only and cannot advance deferred clocks.
    pub fn observe(&mut self, app: &App) {
        if self.usable() {
            if let Err(e) = self.session.observe_with_hooks(
                self.model,
                &app.game,
                &mut Peer {
                    resources: self.targets,
                    emit: &mut |t: &mut Targets, m: &mut Retained<OBJECTS, 17>, e: TargetEvent| {
                        target_event(self.named, t, m, e)
                    },
                },
            ) {
                self.reject(e)
            }
        }
    }
    /// Once per actual native >=25ms engine traversal, not each draw/USB action.
    pub fn update(&mut self, app: &App, now: u32) {
        if !self.usable() {
            return;
        }
        let Some(next) = self.traversal.checked_add(1) else {
            self.reject(Error::State);
            return;
        };
        self.traversal = next;
        if let Err(e) = self.session.update_with_hooks(
            self.model,
            &app.game,
            now,
            next,
            &mut Peer {
                resources: self.targets,
                emit: &mut |t: &mut Targets, m: &mut Retained<OBJECTS, 17>, e: TargetEvent| {
                    target_event(self.named, t, m, e)
                },
            },
        ) {
            self.reject(e);
            return;
        }
        let dt = now.wrapping_sub(self.last_update) as f64 / 1000.;
        self.last_update = now;
        if self
            .targets
            .update(
                self.model,
                dt,
                self.scope,
                &mut |t: &mut Targets, m: &mut Retained<OBJECTS, 17>, e: TargetEvent| {
                    target_event(self.named, t, m, e)
                },
            )
            .is_err()
        {
            self.reject(Error::Producer)
        }
    }
    /// Read-only actual native resource state; inspecting/drawing never ticks it.
    pub fn targets(&self) -> &Targets {
        self.targets
    }
    /// Forced QA/direct model writes have no valid event history. Never infer
    /// their identity by grid matching, or silently reseed/cancel old callbacks.
    pub fn invalidate(&mut self) {
        self.reject(Error::Unsupported)
    }
    /// Backing and body read the same immutable session between traversals.
    pub fn bodies<'s>(
        &'s self,
        game: &'s wanted_round::game::Game,
    ) -> render_bridge::Bodies<'s, OBJECTS, 16> {
        render_bridge::Bodies {
            session: &self.session,
            model: self.model,
            game,
        }
    }
    /// Legacy coverage masks are anchored. A retained VS may move or detach;
    /// redraw its complete underlay until placement-aware coverage is available.
    pub fn retained_vs(&self, game: &wanted_round::game::Game) -> bool {
        self.session.draw_coherent(game)
            && (self.session.sequences().0.count != 0
                || self.session.sequences().1.sequence.count != 0)
    }
    pub fn sequences<'s>(
        &'s self,
        game: &'s wanted_round::game::Game,
    ) -> (
        &'s wanted_round::duel::Sequence,
        &'s wanted_round::duel::Fade,
    ) {
        if self.session.draw_coherent(game) {
            self.session.sequences()
        } else {
            (&game.duels, &game.outgoing_duels)
        }
    }
    pub fn frame<'s, D: RenderAssets + Copy>(
        &'s mut self,
        data: D,
        sprites: Option<&'s [u8]>,
        inner: &'s mut dyn ReelEffects,
    ) -> render_bridge::Frame<'s, D, OBJECTS, 16> {
        render_bridge::Frame {
            session: &self.session,
            model: self.model,
            data,
            sprites,
            inner,
            camera: camera(),
            parent: parent(),
            draws: self.draws,
            scope: self.scope,
        }
    }
}
// Literal cached Wanted camera/pass fixture; does not claim complete GPU policy.
fn camera() -> depth::Camera {
    depth::Camera {
        numerator: [
            -1.010101010100505e-6,
            0.,
            -1.010101010100505,
            9.09090909090404,
        ],
        denominator: [-9.999999999995e-7, 0., -0.9999999999995, 9.999999999995],
        reverse_depth: false,
    }
}
fn parent() -> depth::Parent {
    depth::Parent {
        x_axis: [1., 0., 0.],
        y_axis: [0., 1., 0.],
        z_axis: [0., 0., 1.],
        translation: [0.01, -0.07, 0.],
    }
}

// Actual native er.update order: named animator first, then All wrapper in
// Resources. Parent/phase consumers for observed futures remain to be bound.
fn target_event(
    named: &mut Named,
    t: &mut Targets,
    _m: &mut Retained<OBJECTS, 17>,
    event: TargetEvent,
) -> Result<(), TargetError> {
    let (s, operation) = match event {
        TargetEvent::Animator { object, dt } => (Symbol::pooled(object), Some(dt)),
        TargetEvent::Boundary(wanted_round::reel_producer::Boundary::AnimatorCancel(object)) => {
            (Symbol::pooled(object), None)
        }
        TargetEvent::Boundary(wanted_round::reel_producer::Boundary::Created(object)) => {
            named
                .ensure_registered(Symbol::pooled(object))
                .map_err(TargetError::Scene)?;
            return Ok(());
        }
        TargetEvent::Completion(_) => return Err(TargetError::Receiver),
        _ => return Ok(()),
    };
    named.ensure_registered(s).map_err(TargetError::Scene)?;
    // Empty SymbolAnimator.update has no queue, mapped entry, future or write.
    // Do not rebuild descriptor windows for this proven no-op native case.
    if operation.is_some() && !named.has_work(s).map_err(TargetError::Scene)? {
        return Ok(());
    }
    let scope = if let Some(dt) = operation {
        named.begin_update(s, dt)
    } else {
        named.begin_cancel(s)
    }
    .map_err(TargetError::Scene)?;
    while let Some(AnimationEvent::Complete(_)) = named
        .next_event(scope, &mut t.scene)
        .map_err(TargetError::Scene)?
    {
        return Err(TargetError::Receiver);
    }
    named.release_releasable().map_err(TargetError::Scene)?;
    Ok(())
}
