//! Retained tile-only SymbolAnimator ownership. Native object and scene element
//! keys are supplied by their real owners; no per-cell identities are allocated.
use crate::tile_animation::{self as tile, Animation, Future, Material};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Symbol(pub u16);
impl Symbol {
    pub fn pooled(handle: crate::reel_objects::Handle) -> Self {
        Self(handle.key())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Name(pub u16);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Element(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle(u32);
impl Handle {
    pub const EMPTY: Self = Self(0);
    pub fn key(self) -> u32 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope(u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Complete(u32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Symbol,
    Capacity,
    State,
    Scene,
    Scope,
    Counter,
    Referenced,
    Tile(tile::Error),
}
impl From<tile::Error> for Error {
    fn from(e: tile::Error) -> Self {
        Self::Tile(e)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Definition {
    pub name: Name,
    pub tile: Option<tile::Tile>,
    pub clip: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Binding {
    pub symbol: Option<Symbol>,
    pub name: Name,
    pub definition: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub overlay: bool,
    pub scale: f64,
    pub offset: Option<[f64; 3]>,
    pub replace: bool,
    pub remain_after_replace: bool,
    pub keep_overlay_visible: bool,
    pub reset_scale: bool,
}
/// Descriptor, definition and material stores must remain the same logical
/// stores across calls. Bindings explicitly encode shared/per-symbol catalogs.
pub struct Bank<'a, 'b> {
    pub bindings: &'a [Binding],
    pub definitions: &'a mut [Definition],
    pub clips: &'a mut [Animation<'b>],
    pub styles: &'a [Style],
}
impl Bank<'_, '_> {
    /// SymbolAnimation reads the requested catalog name after playAnimation;
    /// an animator override changes playback/duration but not this loop flag.
    pub fn requested_loop(&self, symbol: Symbol, name: Name) -> Result<bool, Error> {
        let Some(binding) = self
            .bindings
            .iter()
            .find(|b| b.name == name && b.symbol.is_none_or(|s| s == symbol))
        else {
            return Ok(false);
        };
        let definition = self
            .definitions
            .get(binding.definition)
            .ok_or(Error::Input)?;
        Ok(self.clips.get(definition.clip).ok_or(Error::Input)?.looping)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub position: [f64; 3],
    pub flags: u32,
    pub mesh_scale: [f64; 2],
    pub mesh_flags: u32,
}
impl Node {
    fn visible(&mut self, on: bool) {
        if on {
            self.flags |= 2
        } else {
            self.flags &= !2
        }
    }
    fn offset(&mut self, p: [f64; 3]) {
        for (i, &v) in p.iter().enumerate() {
            if self.position[i] != v {
                self.flags |= 1;
                if self.flags & 131072 != 0 {
                    self.flags |= 262144
                }
            }
            self.position[i] = v
        }
    }
    fn scale(&mut self, p: [f64; 2]) {
        for (i, &v) in p.iter().enumerate() {
            if self.mesh_scale[i] != v {
                self.mesh_flags |= 1;
                if self.mesh_flags & 131072 != 0 {
                    self.mesh_flags |= 262144
                }
            }
            self.mesh_scale[i] = v
        }
    }
}
/// Scene allocation, actual child order, materials and stencil identities stay
/// with the real scene owner. Detached elements can outlive their parent link.
pub trait Scene {
    type Surface: Material;
    fn base(&self, symbol: Symbol) -> Result<Element, Error>;
    fn overlay(&self, symbol: Symbol, name: Name) -> Option<Element>;
    fn create_overlay(
        &mut self,
        symbol: Symbol,
        name: Name,
        tile: Option<tile::Tile>,
        clip: usize,
        bank: &Bank<'_, '_>,
    ) -> Result<Element, Error>;
    fn node(&self, e: Element) -> Result<Node, Error>;
    fn node_mut(&mut self, e: Element) -> Result<&mut Node, Error>;
    fn material_mut(&mut self, e: Element) -> Result<&mut Self::Surface, Error>;
    fn child_count(&self, symbol: Symbol) -> usize;
    fn child_at(&self, symbol: Symbol, index: usize) -> Option<Element>;
    fn animation_child(&self, e: Element) -> bool;
    fn detach(&mut self, e: Element) -> Result<(), Error>;
    fn stencil(&self, e: Element) -> Result<Option<u32>, Error>;
    fn set_stencil(&mut self, e: Element, stencil: Option<u32>) -> Result<(), Error>;
}
#[derive(Clone, Copy, Debug)]
pub struct Queue {
    pub definition: usize,
    pub delay: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct State {
    pub duration: Option<f64>,
    pub override_name: Option<Name>,
    pub queue: Option<Queue>,
}
#[derive(Clone, Copy)]
struct Done {
    symbol: Symbol,
    name: Name,
    future: Future,
    resolved: bool,
}
#[derive(Clone, Copy)]
struct Play {
    id: u32,
    name: Name,
    clip: usize,
    base: Element,
    restore: Option<[f64; 2]>,
    future: Future,
}
struct Entry<const T: usize> {
    handle: Handle,
    symbol: Symbol,
    name: Name,
    creation_clip: usize,
    element: Element,
    mapped: bool,
    animator: tile::Animator<T>,
    play: Option<Play>,
}
#[derive(Clone, Copy)]
enum Op {
    Play {
        name: Name,
        delay: f64,
        future: Future,
    },
    Update(f64),
    Stop,
    Cancel,
    Wrapper {
        entry: Handle,
        play: Play,
    },
}
#[derive(Clone, Copy)]
struct Call<const E: usize> {
    scope: Scope,
    root: bool,
    symbol: Symbol,
    op: Op,
    stage: u8,
    ids: [Handle; E],
    len: usize,
    at: usize,
    core: Option<(Handle, tile::Scope)>,
    children: usize,
}
/// One shared scene arena avoids a full animator/map/callback stack per pooled
/// symbol. Object metadata survives cancel; released entries never complete an
/// overwritten future. Capacities are explicit local resource limits.
pub struct Symbols<
    const O: usize,
    const E: usize,
    const D: usize,
    const C: usize,
    const T: usize = 8,
> {
    owners: [Option<State>; O],
    entries: [Option<Entry<T>>; E],
    done: [Option<Done>; D],
    calls: [Option<Call<E>>; C],
    len: usize,
    next_scope: u32,
    next_entry: u32,
    next_play: u32,
}
impl<const O: usize, const E: usize, const D: usize, const C: usize, const T: usize>
    Symbols<O, E, D, C, T>
{
    pub fn initialize(storage: &mut core::mem::MaybeUninit<Self>) -> Result<&mut Self, Error> {
        if O == 0 || E == 0 || C < 2 || T == 0 {
            return Err(Error::Capacity);
        }
        let p = storage.as_mut_ptr();
        unsafe {
            for i in 0..O {
                core::ptr::addr_of_mut!((*p).owners)
                    .cast::<Option<State>>()
                    .add(i)
                    .write(None)
            }
            for i in 0..E {
                core::ptr::addr_of_mut!((*p).entries)
                    .cast::<Option<Entry<T>>>()
                    .add(i)
                    .write(None)
            }
            for i in 0..D {
                core::ptr::addr_of_mut!((*p).done)
                    .cast::<Option<Done>>()
                    .add(i)
                    .write(None)
            }
            for i in 0..C {
                core::ptr::addr_of_mut!((*p).calls)
                    .cast::<Option<Call<E>>>()
                    .add(i)
                    .write(None)
            }
            core::ptr::addr_of_mut!((*p).len).write(0);
            core::ptr::addr_of_mut!((*p).next_scope).write(1);
            core::ptr::addr_of_mut!((*p).next_entry).write(1);
            core::ptr::addr_of_mut!((*p).next_play).write(1);
            Ok(&mut *p)
        }
    }
    fn owner_index(&self, s: Symbol) -> Result<usize, Error> {
        let i = usize::from(s.0.checked_sub(1).ok_or(Error::Symbol)?);
        if i >= O {
            return Err(Error::Symbol);
        }
        Ok(i)
    }
    pub fn register(&mut self, s: Symbol) -> Result<(), Error> {
        let i = self.owner_index(s)?;
        if self.owners[i].is_some() {
            return Err(Error::State);
        }
        self.owners[i] = Some(State {
            duration: None,
            override_name: None,
            queue: None,
        });
        Ok(())
    }
    pub fn state(&self, s: Symbol) -> Result<State, Error> {
        self.owners[self.owner_index(s)?].ok_or(Error::Symbol)
    }
    pub fn set_override(&mut self, s: Symbol, name: Option<Name>) -> Result<(), Error> {
        let i = self.owner_index(s)?;
        self.owners[i].as_mut().ok_or(Error::Symbol)?.override_name = name;
        Ok(())
    }
    fn entry(&self, h: Handle) -> Result<usize, Error> {
        self.entries
            .iter()
            .position(|e| e.as_ref().is_some_and(|e| e.handle == h))
            .ok_or(Error::State)
    }
    fn lookup(&self, s: Symbol, n: Name) -> Option<Handle> {
        self.entries
            .iter()
            .filter_map(Option::as_ref)
            .find(|e| e.mapped && e.symbol == s && e.name == n)
            .map(|e| e.handle)
    }
    fn mapped(&self, s: Symbol) -> ([Handle; E], usize) {
        let mut ids = [Handle(0); E];
        let mut len = 0;
        for e in self
            .entries
            .iter()
            .filter_map(Option::as_ref)
            .filter(|e| e.mapped && e.symbol == s)
        {
            ids[len] = e.handle;
            len += 1
        }
        ids[..len].sort_unstable_by_key(|h| h.0);
        (ids, len)
    }
    fn reserve(&self) -> Result<(), Error> {
        if self.len == C {
            return Err(Error::Capacity);
        }
        if self.next_scope == u32::MAX {
            return Err(Error::Counter);
        }
        Ok(())
    }
    fn push(&mut self, s: Symbol, op: Op) -> Result<Scope, Error> {
        self.state(s)?;
        self.reserve()?;
        let scope = Scope(self.next_scope);
        self.next_scope += 1;
        self.calls[self.len] = Some(Call {
            scope,
            root: true,
            symbol: s,
            op,
            stage: 0,
            ids: [Handle(0); E],
            len: 0,
            at: 0,
            core: None,
            children: 0,
        });
        self.len += 1;
        Ok(scope)
    }
    pub fn begin_play(
        &mut self,
        s: Symbol,
        n: Name,
        delay: f64,
        future: Future,
    ) -> Result<Scope, Error> {
        if !delay.is_finite() {
            return Err(Error::Input);
        }
        self.push(
            s,
            Op::Play {
                name: n,
                delay,
                future,
            },
        )
    }
    pub fn begin_update(&mut self, s: Symbol, dt: f64) -> Result<Scope, Error> {
        if !dt.is_finite() || dt < 0. {
            return Err(Error::Input);
        }
        self.push(s, Op::Update(dt))
    }
    pub fn begin_stop(&mut self, s: Symbol) -> Result<Scope, Error> {
        self.push(s, Op::Stop)
    }
    pub fn begin_cancel(&mut self, s: Symbol) -> Result<Scope, Error> {
        self.push(s, Op::Cancel)
    }
    pub fn current_call(&self) -> Option<Scope> {
        self.len
            .checked_sub(1)
            .and_then(|i| self.calls[i].map(|c| c.scope))
    }
    /// The live call's actual owner, including a resumed outer call after
    /// cross-object reentry. Catalog selection must follow this owner.
    pub fn scope_symbol(&self, s: Scope) -> Result<Symbol, Error> {
        if self.current_call() != Some(s) {
            return Err(Error::Scope);
        }
        Ok(self.calls[self.len - 1].as_ref().unwrap().symbol)
    }
    fn put_done(&mut self, s: Symbol, n: Name, f: Future) -> Result<(), Error> {
        let i = self
            .done
            .iter()
            .position(|d| d.is_some_and(|d| d.symbol == s && d.name == n))
            .or_else(|| self.done.iter().position(Option::is_none))
            .ok_or(Error::Capacity)?;
        self.done[i] = Some(Done {
            symbol: s,
            name: n,
            future: f,
            resolved: false,
        });
        Ok(())
    }
    fn delete_done(&mut self, s: Symbol, n: Option<Name>) {
        for d in &mut self.done {
            if d.is_some_and(|d| d.symbol == s && n.is_none_or(|n| d.name == n)) {
                *d = None
            }
        }
    }
    fn clip<'b>(bank: &Bank<'_, 'b>, i: usize) -> Result<(Animation<'b>, Style), Error> {
        let a = *bank.clips.get(i).ok_or(Error::Input)?;
        let style = *bank.styles.get(i).ok_or(Error::Input)?;
        if a.frames.is_empty() || a.frames.len() > i32::MAX as usize {
            return Err(Error::Input);
        }
        let end = a
            .end
            .unwrap_or(a.frames.len() as i32 - 1)
            .min(a.frames.len() as i32 - 1);
        if !style.scale.is_finite()
            || style
                .offset
                .is_some_and(|p| p.iter().any(|v| !v.is_finite()))
            || !a.frames.iter().any(Option::is_some)
            || !a.fps.is_finite()
            || a.fps <= 0.
            || a.start.max(0) > end
            || [a.width, a.height]
                .iter()
                .any(|v| !v.is_finite() || *v < 0.)
            || [a.width * style.scale, a.height * style.scale]
                .iter()
                .any(|v| !v.is_finite() || *v < i32::MIN as f64 || *v > i32::MAX as f64)
        {
            return Err(Error::Input);
        }
        Ok((a, style))
    }
    fn play_tile(
        &mut self,
        s: Symbol,
        definition: usize,
        future: Future,
        bank: &mut Bank<'_, '_>,
        scene: &mut impl Scene,
    ) -> Result<(), Error> {
        let def = *bank.definitions.get(definition).ok_or(Error::Input)?;
        let (a, style) = Self::clip(bank, def.clip)?;
        if self.next_play == u32::MAX {
            return Err(Error::Counter);
        }
        let base = scene.base(s)?;
        let existing = self.lookup(s, def.name);
        let mut restore = None;
        let i = if let Some(handle) = existing {
            let i = self.entry(handle)?;
            if style.replace {
                scene.node_mut(base)?.visible(false)
            }
            let element = self.entries[i].as_ref().unwrap().element;
            scene.node_mut(element)?.visible(true);
            if style.overlay {
                scene
                    .node_mut(element)?
                    .offset(style.offset.unwrap_or([0., 0., 0.01]))
            }
            i
        } else {
            let i = self
                .entries
                .iter()
                .position(Option::is_none)
                .ok_or(Error::Capacity)?;
            if self.next_entry == u32::MAX {
                return Err(Error::Counter);
            }
            let element = if style.overlay {
                let e = match scene.overlay(s, def.name) {
                    Some(e) => e,
                    None => scene.create_overlay(s, def.name, def.tile, def.clip, bank)?,
                };
                if style.replace {
                    scene.node_mut(base)?.visible(false)
                }
                scene.node_mut(e)?.visible(true);
                scene
                    .node_mut(e)?
                    .offset(style.offset.unwrap_or([0., 0., 0.01]));
                e
            } else {
                restore = Some(scene.node(base)?.mesh_scale);
                base
            };
            if style.reset_scale || style.overlay {
                let size = [
                    ((a.width * style.scale) as i32) as f64 / 512.,
                    ((a.height * style.scale) as i32) as f64 / 512.,
                ];
                scene.node_mut(element)?.scale(size)
            }
            let animator = tile::Animator::new(scene.material_mut(element)?)?;
            let handle = Handle(self.next_entry);
            self.next_entry += 1;
            self.entries[i] = Some(Entry {
                handle,
                symbol: s,
                name: def.name,
                creation_clip: def.clip,
                element,
                mapped: true,
                animator,
                play: None,
            });
            i
        };
        let e = self.entries[i].as_mut().unwrap();
        let id = self.next_play;
        self.next_play += 1;
        e.play = Some(Play {
            id,
            name: def.name,
            clip: def.clip,
            base,
            restore,
            future,
        });
        e.animator.play(
            bank.clips,
            def.clip,
            None,
            None,
            None,
            Future::Observed(id),
            scene.material_mut(e.element)?,
        )?;
        Ok(())
    }
    fn core_next(
        &mut self,
        at: usize,
        bank: &mut Bank<'_, '_>,
        scene: &mut impl Scene,
    ) -> Result<bool, Error> {
        let call = self.calls[at].unwrap();
        let Some((h, scope)) = call.core else {
            return Ok(false);
        };
        self.reserve()?;
        let i = self.entry(h)?;
        let e = self.entries[i].as_mut().unwrap();
        let event = e
            .animator
            .next_event(scope, bank.clips, scene.material_mut(e.element)?)?;
        if let Some(tile::Event::Complete(id)) = event {
            let p = e.play.filter(|p| p.id == id).ok_or(Error::State)?;
            let c = Call {
                scope: call.scope,
                root: false,
                symbol: e.symbol,
                op: Op::Wrapper { entry: h, play: p },
                stage: 0,
                ids: [Handle(0); E],
                len: 0,
                at: 0,
                core: None,
                children: 0,
            };
            self.calls[self.len] = Some(c);
            self.len += 1;
            Ok(true)
        } else {
            self.calls[at].as_mut().unwrap().core = None;
            Ok(false)
        }
    }
    /// Resume a complete source operation. Nested calls share this arena; drain a
    /// child scope before continuing its parent. Only public future completions
    /// are yielded; internal material/overlay work has already run at that point.
    pub fn next_event(
        &mut self,
        scope: Scope,
        bank: &mut Bank<'_, '_>,
        scene: &mut impl Scene,
    ) -> Result<Option<Event>, Error> {
        if self.current_call() != Some(scope) {
            return Err(Error::Scope);
        }
        loop {
            let at = self.len - 1;
            let mut c = self.calls[at].unwrap();
            let oi = self.owner_index(c.symbol)?;
            if c.core.is_some() {
                if self.core_next(at, bank, scene)? {
                    continue;
                }
                c = self.calls[at].unwrap();
            }
            let mut finished = false;
            match c.op {
                Op::Play {
                    name,
                    delay,
                    future,
                } => {
                    if c.stage == 0 {
                        let effective = self.owners[oi].unwrap().override_name.unwrap_or(name);
                        let binding = bank
                            .bindings
                            .iter()
                            .find(|b| b.name == effective && b.symbol.is_none_or(|s| s == c.symbol))
                            .copied();
                        self.owners[oi].as_mut().unwrap().queue = None;
                        c.stage = 1;
                        self.calls[at] = Some(c);
                        if let Some(b) = binding {
                            let def = bank
                                .definitions
                                .get(b.definition)
                                .copied()
                                .ok_or(Error::Input)?;
                            let (a, _) = Self::clip(bank, def.clip)?;
                            self.owners[oi].as_mut().unwrap().duration =
                                Some(a.frames.len() as f64 / a.fps);
                            let def = &mut bank.definitions[b.definition];
                            def.tile = a.frames[0];
                            def.name = effective;
                            if delay > 0. {
                                self.put_done(c.symbol, effective, future)?;
                                self.owners[oi].as_mut().unwrap().queue = Some(Queue {
                                    definition: b.definition,
                                    delay,
                                })
                            } else {
                                self.play_tile(c.symbol, b.definition, future, bank, scene)?
                            }
                        } else if let Future::Observed(tag) = future {
                            return Ok(Some(Event::Complete(tag)));
                        }
                    } else {
                        finished = true
                    }
                }
                Op::Wrapper { entry: _, play: p } => match c.stage {
                    0 => {
                        let h = self.lookup(c.symbol, p.name).ok_or(Error::State)?;
                        let element = self.entries[self.entry(h)?].as_ref().unwrap().element;
                        let looping = bank.clips.get(p.clip).ok_or(Error::Input)?.looping;
                        let style = *bank.styles.get(p.clip).ok_or(Error::Input)?;
                        if style.overlay && !looping {
                            scene
                                .node_mut(p.base)?
                                .visible(style.remain_after_replace || !style.replace)
                        }
                        if style.overlay {
                            scene.node_mut(element)?.visible(style.keep_overlay_visible)
                        } else if let Some(scale) = p.restore {
                            scene.node_mut(element)?.scale(scale)
                        }
                        c.stage = 1;
                        self.calls[at] = Some(c);
                    }
                    1 => {
                        c.stage = 2;
                        self.calls[at] = Some(c);
                        if let Some(d) = self
                            .done
                            .iter_mut()
                            .flatten()
                            .find(|d| d.symbol == c.symbol && d.name == p.name && !d.resolved)
                        {
                            d.resolved = true;
                            if let Future::Observed(tag) = d.future {
                                return Ok(Some(Event::Complete(tag)));
                            }
                        }
                    }
                    2 => {
                        self.delete_done(c.symbol, Some(p.name));
                        c.stage = 3;
                        self.calls[at] = Some(c);
                        if let Future::Observed(tag) = p.future {
                            return Ok(Some(Event::Complete(tag)));
                        }
                    }
                    _ => finished = true,
                },
                Op::Update(_) | Op::Stop | Op::Cancel => {
                    if c.stage == 0 {
                        if let Op::Update(dt) = c.op {
                            if let Some(mut q) = self.owners[oi].unwrap().queue {
                                q.delay -= dt;
                                if q.delay <= 0. {
                                    self.play_tile(
                                        c.symbol,
                                        q.definition,
                                        Future::Silent,
                                        bank,
                                        scene,
                                    )?;
                                    self.owners[oi].as_mut().unwrap().queue = None
                                } else {
                                    self.owners[oi].as_mut().unwrap().queue = Some(q)
                                }
                            }
                        }
                        let (ids, len) = self.mapped(c.symbol);
                        c.ids = ids;
                        c.len = len;
                        c.stage = 1;
                        self.calls[at] = Some(c);
                    } else if c.stage == 1 {
                        if c.at < c.len {
                            self.reserve()?;
                            let h = c.ids[c.at];
                            c.at += 1;
                            let i = self.entry(h)?;
                            let e = self.entries[i].as_mut().unwrap();
                            let result = match c.op {
                                Op::Update(dt) => e.animator.begin_update(
                                    dt,
                                    bank.clips,
                                    scene.material_mut(e.element)?,
                                )?,
                                Op::Cancel => Some(
                                    e.animator
                                        .begin_cancel(bank.clips, scene.material_mut(e.element)?)?,
                                ),
                                Op::Stop => e.animator.stop(
                                    bank.clips,
                                    tile::Stop::Default,
                                    None,
                                    Future::Silent,
                                )?,
                                _ => unreachable!(),
                            };
                            c.core = result.map(|scope| (h, scope));
                            self.calls[at] = Some(c);
                        } else {
                            c.stage = 2;
                            c.children = scene.child_count(c.symbol);
                            c.at = 0;
                            self.calls[at] = Some(c)
                        }
                    } else if c.stage == 2 {
                        if matches!(c.op, Op::Cancel) {
                            if c.at < c.children {
                                let e = scene.child_at(c.symbol, c.at);
                                c.at += 1;
                                self.calls[at] = Some(c);
                                if let Some(e) = e {
                                    if scene.animation_child(e) {
                                        scene.detach(e)?
                                    }
                                }
                            } else {
                                for e in self.entries.iter_mut().flatten() {
                                    if e.symbol == c.symbol && e.mapped {
                                        e.mapped = false
                                    }
                                }
                                self.delete_done(c.symbol, None);
                                finished = true
                            }
                        } else {
                            if matches!(c.op, Op::Stop) {
                                self.delete_done(c.symbol, None)
                            }
                            finished = true
                        }
                    }
                }
            }
            if finished {
                self.calls[at] = None;
                self.len -= 1;
                if c.root {
                    return Ok(None);
                }
            }
        }
    }
    pub fn set_speed(&mut self, s: Symbol, fps: f64, bank: &mut Bank<'_, '_>) -> Result<(), Error> {
        self.state(s)?;
        if !fps.is_finite() || fps <= 0. {
            return Err(Error::Input);
        }
        let (ids, len) = self.mapped(s);
        for h in &ids[..len] {
            let e = self.entries[self.entry(*h)?].as_ref().unwrap();
            bank.clips.get_mut(e.creation_clip).ok_or(Error::Input)?.fps = fps
        }
        Ok(())
    }
    pub fn stencil_animations(
        &self,
        s: Symbol,
        enabled: bool,
        scene: &mut impl Scene,
    ) -> Result<(), Error> {
        self.state(s)?;
        let stencil = if enabled {
            scene.stencil(scene.base(s)?)?
        } else {
            None
        };
        let (ids, len) = self.mapped(s);
        for h in &ids[..len] {
            let e = self.entries[self.entry(*h)?].as_ref().unwrap();
            scene.set_stencil(e.element, stencil)?
        }
        Ok(())
    }
    pub fn mapped_handles(&self, s: Symbol, out: &mut [Handle]) -> Result<usize, Error> {
        self.state(s)?;
        let (ids, len) = self.mapped(s);
        if out.len() < len {
            return Err(Error::Capacity);
        }
        out[..len].copy_from_slice(&ids[..len]);
        Ok(len)
    }
    pub fn done_state(&self, s: Symbol, n: Name) -> Option<(Future, bool)> {
        self.done
            .iter()
            .flatten()
            .find(|d| d.symbol == s && d.name == n)
            .map(|d| (d.future, d.resolved))
    }
    pub fn element(&self, h: Handle) -> Result<Element, Error> {
        Ok(self.entries[self.entry(h)?].as_ref().unwrap().element)
    }
    pub fn name(&self, h: Handle) -> Result<Name, Error> {
        Ok(self.entries[self.entry(h)?].as_ref().unwrap().name)
    }
    pub fn creation_clip(&self, h: Handle) -> Result<usize, Error> {
        Ok(self.entries[self.entry(h)?].as_ref().unwrap().creation_clip)
    }
    pub fn play_future(&self, h: Handle) -> Result<Option<Future>, Error> {
        Ok(self.entries[self.entry(h)?]
            .as_ref()
            .unwrap()
            .play
            .map(|p| p.future))
    }
    pub fn tile_snapshot(&self, h: Handle) -> Result<tile::Snapshot, Error> {
        Ok(self.entries[self.entry(h)?]
            .as_ref()
            .unwrap()
            .animator
            .snapshot())
    }
    pub fn next_releasable(&self) -> Option<Handle> {
        self.entries
            .iter()
            .flatten()
            .find(|e| !e.mapped && !self.referenced(e.handle))
            .map(|e| e.handle)
    }
    fn referenced(&self, h: Handle) -> bool {
        self.calls[..self.len].iter().flatten().any(|c| {
            c.ids[..c.len].contains(&h)
                || c.core.is_some_and(|(e, _)| e == h)
                || matches!(c.op,Op::Wrapper{entry,..}if entry==h)
        })
    }
    pub fn release(&mut self, h: Handle) -> Result<Element, Error> {
        let i = self.entry(h)?;
        let e = self.entries[i].as_ref().unwrap();
        if e.mapped || self.referenced(h) {
            return Err(Error::Referenced);
        }
        let element = e.element;
        self.entries[i] = None;
        Ok(element)
    }
}
