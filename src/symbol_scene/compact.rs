//! Value sharing with copy-on-write; Element/material identities remain stable.
//! Pool sizes are explicit resources. No state or detached element is evicted.
use super::{Construction, HOLDER_FLAGS, Surface};
use crate::{
    symbol_animation::{Bank, Element, Error, Name, Node, Scene, Symbol},
    tile_animation::Tile,
};
use core::mem::MaybeUninit;
trait Value: Copy {
    fn same(&self, other: &Self) -> bool;
}
impl Value for Node {
    fn same(&self, b: &Self) -> bool {
        self.flags == b.flags
            && self.mesh_flags == b.mesh_flags
            && self
                .position
                .iter()
                .zip(b.position)
                .all(|(a, b)| a.to_bits() == b.to_bits())
            && self
                .mesh_scale
                .iter()
                .zip(b.mesh_scale)
                .all(|(a, b)| a.to_bits() == b.to_bits())
    }
}
impl Value for Surface {
    fn same(&self, b: &Self) -> bool {
        self.color
            .iter()
            .zip(b.color)
            .all(|(a, b)| a.to_bits() == b.to_bits())
            && self.tiles == b.tiles
            && self.present == b.present
            && self.stencil == b.stencil
            && self
                .widths
                .iter()
                .zip(b.widths)
                .all(|(a, b)| a.to_bits() == b.to_bits())
            && self
                .heights
                .iter()
                .zip(b.heights)
                .all(|(a, b)| a.to_bits() == b.to_bits())
    }
}
struct Pool<T: Value, const K: usize> {
    values: [MaybeUninit<T>; K],
    refs: [u16; K],
    high: usize,
}
impl<T: Value, const K: usize> Pool<T, K> {
    fn initialize(storage: &mut MaybeUninit<Self>) -> &mut Self {
        let p = storage.as_mut_ptr();
        // Every MaybeUninit cell is valid without initializing its T. A nonzero
        // reference count is written only after the corresponding T has been stored.
        unsafe {
            for i in 0..K {
                core::ptr::addr_of_mut!((*p).values)
                    .cast::<MaybeUninit<T>>()
                    .add(i)
                    .write(MaybeUninit::uninit());
                core::ptr::addr_of_mut!((*p).refs)
                    .cast::<u16>()
                    .add(i)
                    .write(0);
            }
            core::ptr::addr_of_mut!((*p).high).write(0);
            &mut *p
        }
    }
    fn get(&self, id: u16) -> Result<&T, Error> {
        if self.refs.get(id as usize).copied().unwrap_or(0) == 0 {
            return Err(Error::State);
        }
        Ok(unsafe { self.values[id as usize].assume_init_ref() })
    }
    fn unique_mut(&mut self, id: u16) -> Result<&mut T, Error> {
        if self.refs.get(id as usize) != Some(&1) {
            return Err(Error::State);
        }
        Ok(unsafe { self.values[id as usize].assume_init_mut() })
    }
    fn retain(&mut self, id: u16) -> Result<(), Error> {
        let r = self.refs.get_mut(id as usize).ok_or(Error::State)?;
        if *r == 0 {
            return Err(Error::State);
        }
        *r = r.checked_add(1).ok_or(Error::Counter)?;
        Ok(())
    }
    fn release(&mut self, id: u16) -> Result<(), Error> {
        let r = self.refs.get_mut(id as usize).ok_or(Error::State)?;
        *r = r.checked_sub(1).ok_or(Error::State)?;
        Ok(())
    }
    fn live(&self) -> usize {
        self.refs.iter().filter(|&&r| r != 0).count()
    }
    fn fresh(&mut self, value: T) -> Result<u16, Error> {
        let i = self
            .refs
            .iter()
            .position(|&r| r == 0)
            .ok_or(Error::Capacity)?;
        self.values[i].write(value);
        self.refs[i] = 1;
        self.high = self.high.max(self.live());
        Ok(i as u16)
    }
    fn intern(&mut self, value: T) -> Result<u16, Error> {
        for i in 0..K {
            if self.refs[i] != 0 && self.get(i as u16)?.same(&value) {
                self.retain(i as u16)?;
                return Ok(i as u16);
            }
        }
        self.fresh(value)
    }
    fn unique(&mut self, id: u16) -> Result<u16, Error> {
        let value = *self.get(id)?;
        if self.refs[id as usize] == 1 {
            return Ok(id);
        }
        let new = self.fresh(value)?;
        self.release(id)?;
        Ok(new)
    }
    fn earlier(&self, id: u16) -> Result<Option<u16>, Error> {
        let value = self.get(id)?;
        for i in 0..id as usize {
            if self.refs[i] != 0 && self.get(i as u16)?.same(value) {
                return Ok(Some(i as u16));
            }
        }
        Ok(None)
    }
}
#[derive(Clone, Copy)]
struct Item {
    id: Element,
    node: u16,
    surface: u16,
    parent: Option<Symbol>,
    name: Option<Name>,
    next: u32,
}
#[derive(Clone, Copy)]
struct Holder {
    scale: [f64; 3],
    flags: u32,
    first: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Usage {
    pub nodes: usize,
    pub surfaces: usize,
    pub node_high: usize,
    pub surface_high: usize,
    pub merges: u64,
}
/// Values may share storage; source-visible identities never do. A mutable
/// borrow first gets exclusive value storage. Compacting changes only private
/// value handles and is legal only while the graph is exclusively borrowed.
pub struct Graph<const N: usize, const E: usize, const NS: usize, const MS: usize> {
    bases: [Option<Item>; N],
    overlays: [Option<Item>; E],
    holders: [Holder; N],
    generations: [u32; E],
    nodes: Pool<Node, NS>,
    surfaces: Pool<Surface, MS>,
    merges: u64,
}
impl<const N: usize, const E: usize, const NS: usize, const MS: usize> Graph<N, E, NS, MS> {
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        if N == 0
            || N.checked_add(E).is_none_or(|n| n > u16::MAX as usize)
            || NS == 0
            || MS == 0
            || NS > u16::MAX as usize
            || MS > u16::MAX as usize
        {
            return Err(Error::Capacity);
        }
        let p = storage.as_mut_ptr();
        unsafe {
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).bases)
                    .cast::<Option<Item>>()
                    .add(i)
                    .write(None);
                core::ptr::addr_of_mut!((*p).holders)
                    .cast::<Holder>()
                    .add(i)
                    .write(Holder {
                        scale: [1.; 3],
                        flags: 0,
                        first: 0,
                    });
            }
            for i in 0..E {
                core::ptr::addr_of_mut!((*p).overlays)
                    .cast::<Option<Item>>()
                    .add(i)
                    .write(None);
                core::ptr::addr_of_mut!((*p).generations)
                    .cast::<u32>()
                    .add(i)
                    .write(0);
            }
            Pool::initialize(
                &mut *core::ptr::addr_of_mut!((*p).nodes).cast::<MaybeUninit<Pool<Node, NS>>>(),
            );
            Pool::initialize(
                &mut *core::ptr::addr_of_mut!((*p).surfaces)
                    .cast::<MaybeUninit<Pool<Surface, MS>>>(),
            );
            core::ptr::addr_of_mut!((*p).merges).write(0);
            Ok(&mut *p)
        }
    }
    fn index(s: Symbol) -> Result<usize, Error> {
        let i = s.0.checked_sub(1).ok_or(Error::Symbol)? as usize;
        if i < N { Ok(i) } else { Err(Error::Symbol) }
    }
    fn holder(&self, s: Symbol) -> Result<&Holder, Error> {
        let h = &self.holders[Self::index(s)?];
        if h.flags == 0 {
            Err(Error::Scene)
        } else {
            Ok(h)
        }
    }
    fn holder_mut(&mut self, s: Symbol) -> Result<&mut Holder, Error> {
        let h = &mut self.holders[Self::index(s)?];
        if h.flags == 0 {
            Err(Error::Scene)
        } else {
            Ok(h)
        }
    }
    const fn overlay_bits() -> u32 {
        if E <= 1 {
            0
        } else {
            usize::BITS - (E - 1).leading_zeros()
        }
    }
    const fn overlay_mask() -> u32 {
        (1u32 << Self::overlay_bits()) - 1
    }
    fn slot(&self, e: Element) -> Result<&Option<Item>, Error> {
        if e.0 & 0x8000_0000 == 0 {
            self.bases
                .get(e.0.checked_sub(1).ok_or(Error::Scene)? as usize)
                .ok_or(Error::Scene)
        } else {
            self.overlays
                .get((e.0 & Self::overlay_mask()) as usize)
                .ok_or(Error::Scene)
        }
    }
    fn slot_mut(&mut self, e: Element) -> Result<&mut Option<Item>, Error> {
        if e.0 & 0x8000_0000 == 0 {
            self.bases
                .get_mut(e.0.checked_sub(1).ok_or(Error::Scene)? as usize)
                .ok_or(Error::Scene)
        } else {
            self.overlays
                .get_mut((e.0 & Self::overlay_mask()) as usize)
                .ok_or(Error::Scene)
        }
    }
    fn item(&self, e: Element) -> Result<&Item, Error> {
        self.slot(e)?
            .as_ref()
            .filter(|v| v.id == e)
            .ok_or(Error::Scene)
    }
    fn item_mut(&mut self, e: Element) -> Result<&mut Item, Error> {
        self.slot_mut(e)?
            .as_mut()
            .filter(|v| v.id == e)
            .ok_or(Error::Scene)
    }
    fn fold_nodes(&mut self) -> Result<(), Error> {
        for i in 0..N {
            if let Some(v) = self.bases[i] {
                if let Some(to) = self.nodes.earlier(v.node)? {
                    self.nodes.retain(to)?;
                    self.nodes.release(v.node)?;
                    self.bases[i].as_mut().unwrap().node = to;
                    self.merges = self.merges.saturating_add(1);
                }
            }
        }
        for i in 0..E {
            if let Some(v) = self.overlays[i] {
                if let Some(to) = self.nodes.earlier(v.node)? {
                    self.nodes.retain(to)?;
                    self.nodes.release(v.node)?;
                    self.overlays[i].as_mut().unwrap().node = to;
                    self.merges = self.merges.saturating_add(1);
                }
            }
        }
        Ok(())
    }
    fn fold_surfaces(&mut self) -> Result<(), Error> {
        for i in 0..N {
            if let Some(v) = self.bases[i] {
                if let Some(to) = self.surfaces.earlier(v.surface)? {
                    self.surfaces.retain(to)?;
                    self.surfaces.release(v.surface)?;
                    self.bases[i].as_mut().unwrap().surface = to;
                    self.merges = self.merges.saturating_add(1);
                }
            }
        }
        for i in 0..E {
            if let Some(v) = self.overlays[i] {
                if let Some(to) = self.surfaces.earlier(v.surface)? {
                    self.surfaces.retain(to)?;
                    self.surfaces.release(v.surface)?;
                    self.overlays[i].as_mut().unwrap().surface = to;
                    self.merges = self.merges.saturating_add(1);
                }
            }
        }
        Ok(())
    }
    /// Detached entries participate too; no live or orphan owner is discarded.
    pub fn compact(&mut self) -> Result<(), Error> {
        self.fold_nodes()?;
        self.fold_surfaces()
    }
    pub fn usage(&self) -> Usage {
        Usage {
            nodes: self.nodes.live(),
            surfaces: self.surfaces.live(),
            node_high: self.nodes.high,
            surface_high: self.surfaces.high,
            merges: self.merges,
        }
    }
    /// Read-only ownership audit for capacity/lifetime tests and diagnostics.
    /// Traversal is bounded even if a private-link invariant has been broken.
    pub fn audit(&self) -> Result<(), Error> {
        for id in 0..NS {
            let count = self
                .bases
                .iter()
                .chain(self.overlays.iter())
                .flatten()
                .filter(|v| v.node as usize == id)
                .count();
            if count != self.nodes.refs[id] as usize {
                return Err(Error::State);
            }
        }
        for id in 0..MS {
            let count = self
                .bases
                .iter()
                .chain(self.overlays.iter())
                .flatten()
                .filter(|v| v.surface as usize == id)
                .count();
            if count != self.surfaces.refs[id] as usize {
                return Err(Error::State);
            }
        }
        for (i, h) in self.holders.iter().enumerate() {
            if h.flags == 0 {
                if h.first != 0 || self.bases[i].is_some() {
                    return Err(Error::State);
                }
                continue;
            }
            // Explicitly constructed empty holders (e.g. native blanks) have
            // no base. Their child links and any real overlays still audit.
            let mut at = h.first;
            let mut count = 0;
            while at != 0 {
                count += 1;
                if count > N + E {
                    return Err(Error::State);
                }
                let v = self.item(Element(at))?;
                if v.parent != Some(Symbol(i as u16 + 1)) {
                    return Err(Error::State);
                }
                at = v.next;
            }
        }
        for v in self.bases.iter().chain(self.overlays.iter()).flatten() {
            self.item(v.id)?;
            self.nodes.get(v.node)?;
            self.surfaces.get(v.surface)?;
            if let Some(s) = v.parent {
                let mut at = self.holder(s)?.first;
                let mut count = 0;
                while at != 0 && at != v.id.0 {
                    count += 1;
                    if count > N + E {
                        return Err(Error::State);
                    }
                    at = self.item(Element(at))?.next;
                }
                if at != v.id.0 {
                    return Err(Error::State);
                }
            }
        }
        Ok(())
    }
    fn intern_node(&mut self, n: Node) -> Result<u16, Error> {
        match self.nodes.intern(n) {
            Err(Error::Capacity) => {
                self.fold_nodes()?;
                self.nodes.intern(n)
            }
            r => r,
        }
    }
    fn intern_surface(&mut self, s: Surface) -> Result<u16, Error> {
        match self.surfaces.intern(s) {
            Err(Error::Capacity) => {
                self.fold_surfaces()?;
                self.surfaces.intern(s)
            }
            r => r,
        }
    }
    fn own_node(&mut self, e: Element) -> Result<u16, Error> {
        let old = self.item(e)?.node;
        let id = match self.nodes.unique(old) {
            Err(Error::Capacity) => {
                self.fold_nodes()?;
                self.nodes.unique(self.item(e)?.node)?
            }
            r => r?,
        };
        self.item_mut(e)?.node = id;
        Ok(id)
    }
    fn own_surface(&mut self, e: Element) -> Result<u16, Error> {
        let old = self.item(e)?.surface;
        let id = match self.surfaces.unique(old) {
            Err(Error::Capacity) => {
                self.fold_surfaces()?;
                self.surfaces.unique(self.item(e)?.surface)?
            }
            r => r?,
        };
        self.item_mut(e)?.surface = id;
        Ok(id)
    }
    fn live(n: &mut Node, on: bool) {
        if on {
            n.flags |= 32;
            n.mesh_flags |= 32;
        } else {
            n.flags &= !32;
            n.mesh_flags &= !32;
        }
    }
    fn dirty(n: &mut Node) {
        n.flags |= 1;
        if n.flags & 131072 != 0 {
            n.flags |= 262144;
        }
    }
    /// A real holder with no TileElement (native blank symbol). No fake
    /// transparent sprite/material is created to supply a tween target.
    pub fn bind_empty(&mut self, s: Symbol) -> Result<(), Error> {
        let i = Self::index(s)?;
        if self.holders[i].flags != 0 {
            return Err(Error::State);
        }
        self.holders[i] = Holder {
            scale: [1.; 3],
            flags: HOLDER_FLAGS,
            first: 0,
        };
        Ok(())
    }
    pub fn bind(&mut self, s: Symbol, c: Construction) -> Result<Element, Error> {
        let i = Self::index(s)?;
        if self.holders[i].flags != 0 {
            return Err(Error::State);
        }
        let mut node = c.node;
        if node.flags & 32 != 0 {
            Self::live(&mut node, false);
        }
        Self::dirty(&mut node);
        let n = self.intern_node(node)?;
        let m = match self.intern_surface(c.surface) {
            Ok(m) => m,
            Err(error) => {
                self.nodes.release(n)?;
                return Err(error);
            }
        };
        let id = Element(i as u32 + 1);
        self.bases[i] = Some(Item {
            id,
            node: n,
            surface: m,
            parent: Some(s),
            name: None,
            next: 0,
        });
        self.holders[i] = Holder {
            scale: [1.; 3],
            flags: HOLDER_FLAGS,
            first: id.0,
        };
        Ok(id)
    }
    pub fn holder_flags(&self, s: Symbol) -> Result<u32, Error> {
        Ok(self.holder(s)?.flags)
    }
    pub fn parent(&self, e: Element) -> Result<Option<Symbol>, Error> {
        Ok(self.item(e)?.parent)
    }
    pub fn surface(&self, e: Element) -> Result<&Surface, Error> {
        self.surfaces.get(self.item(e)?.surface)
    }
    pub fn set_live(&mut self, s: Symbol, live: bool) -> Result<(), Error> {
        let first = self.holder(s)?.first;
        let mut bases = [u16::MAX; N];
        let mut overlays = [u16::MAX; E];
        // Desired live states are uniform in both live bits. A changed old
        // state therefore cannot be a desired state retained by another child.
        // Reserve shared replacements; private old slots can change in place.
        // Neither values nor parent flags change until ALL reservations succeed.
        for attempt in 0..2 {
            let mut at = first;
            let mut failure = None;
            while at != 0 {
                let v = *self.item(Element(at))?;
                let old = *self.nodes.get(v.node)?;
                let mut desired = old;
                Self::live(&mut desired, live);
                if !old.same(&desired) {
                    let plan = if self.nodes.refs[v.node as usize] == 1 {
                        Ok(v.node)
                    } else {
                        self.nodes.intern(desired)
                    };
                    match plan {
                        Ok(id) => {
                            if v.id.0 & 0x8000_0000 == 0 {
                                bases[v.id.0 as usize - 1] = id;
                            } else {
                                overlays[(v.id.0 & Self::overlay_mask()) as usize] = id;
                            }
                        }
                        Err(error) => {
                            failure = Some(error);
                            break;
                        }
                    }
                }
                at = v.next;
            }
            if let Some(error) = failure {
                for i in 0..N {
                    if let Some(v) = self.bases[i] {
                        let id = bases[i];
                        if id != u16::MAX && id != v.node {
                            self.nodes.release(id)?;
                        }
                    }
                    bases[i] = u16::MAX;
                }
                for i in 0..E {
                    if let Some(v) = self.overlays[i] {
                        let id = overlays[i];
                        if id != u16::MAX && id != v.node {
                            self.nodes.release(id)?;
                        }
                    }
                    overlays[i] = u16::MAX;
                }
                if error == Error::Capacity && attempt == 0 {
                    self.fold_nodes()?;
                    continue;
                }
                return Err(error);
            }
            if live {
                self.holder_mut(s)?.flags |= 32;
            } else {
                self.holder_mut(s)?.flags &= !32;
            }
            at = first;
            while at != 0 {
                let v = *self.item(Element(at))?;
                let id = if v.id.0 & 0x8000_0000 == 0 {
                    bases[v.id.0 as usize - 1]
                } else {
                    overlays[(v.id.0 & Self::overlay_mask()) as usize]
                };
                if id != u16::MAX {
                    if id == v.node {
                        Self::live(self.nodes.unique_mut(id)?, live);
                    } else {
                        self.nodes.release(v.node)?;
                        self.item_mut(v.id)?.node = id;
                    }
                }
                at = v.next;
            }
            return Ok(());
        }
        Err(Error::State)
    }
    fn unlink(&mut self, e: Element) -> Result<(), Error> {
        let Some(parent) = self.item(e)?.parent else {
            return Ok(());
        };
        let mut previous = 0;
        let mut at = self.holder(parent)?.first;
        while at != e.0 {
            if at == 0 {
                return Err(Error::Scene);
            }
            previous = at;
            at = self.item(Element(at))?.next;
        }
        let next = self.item(e)?.next;
        if previous == 0 {
            self.holder_mut(parent)?.first = next;
        } else {
            self.item_mut(Element(previous))?.next = next;
        }
        let v = self.item_mut(e)?;
        v.parent = None;
        v.next = 0;
        Ok(())
    }
    pub fn attach_at(&mut self, s: Symbol, e: Element, index: i32) -> Result<(), Error> {
        let count = self.child_count(s);
        self.holder(s)?;
        let original = *self.item(e)?;
        let index = (index.max(0) as usize).min(count);
        let node = self.own_node(e)?;
        let mut value = *self.nodes.get(node)?;
        let was_live = value.flags & 32 != 0;
        if original.parent.is_some() {
            value.flags &= !32;
            Self::dirty(&mut value);
            if was_live {
                value.flags |= 32;
            }
        }
        let live = self.holder(s)?.flags & 32 != 0;
        if !live && value.flags & 32 != 0 {
            Self::live(&mut value, false)
        }
        Self::dirty(&mut value);
        if live && value.flags & 32 == 0 {
            Self::live(&mut value, true)
        }
        self.unlink(e)?;
        let mut previous = 0;
        let mut next = self.holder(s)?.first;
        for _ in 0..index {
            if next == 0 {
                break;
            }
            previous = next;
            next = self.item(Element(next))?.next;
        }
        {
            let v = self.item_mut(e)?;
            v.parent = Some(s);
            v.next = next;
        }
        if previous == 0 {
            self.holder_mut(s)?.first = e.0;
        } else {
            self.item_mut(Element(previous))?.next = e.0;
        }
        *self.nodes.unique_mut(node)? = value;
        Ok(())
    }
    pub fn append(&mut self, s: Symbol, e: Element) -> Result<(), Error> {
        let n = self.child_count(s);
        self.attach_at(s, e, n as i32)
    }
    /// All actor/animator/callback owners must have released this detached element;
    /// every remaining external root must be present in `roots`.
    pub fn release_detached(&mut self, e: Element, roots: &[Element]) -> Result<(), Error> {
        let v = *self.item(e)?;
        if e.0 & 0x8000_0000 == 0 || v.parent.is_some() || roots.contains(&e) {
            return Err(Error::Referenced);
        }
        self.nodes.release(v.node)?;
        self.surfaces.release(v.surface)?;
        *self.slot_mut(e)? = None;
        Ok(())
    }
}
impl<const N: usize, const E: usize, const NS: usize, const MS: usize> Scene
    for Graph<N, E, NS, MS>
{
    type Surface = Surface;
    fn base(&self, s: Symbol) -> Result<Element, Error> {
        let e = self.holder(s)?.first;
        if e == 0 {
            Err(Error::Scene)
        } else {
            Ok(Element(e))
        }
    }
    fn overlay(&self, s: Symbol, n: Name) -> Option<Element> {
        let mut e = self.holder(s).ok()?.first;
        while e != 0 {
            let v = self.item(Element(e)).ok()?;
            if v.name == Some(n) {
                return Some(v.id);
            }
            e = v.next;
        }
        None
    }
    fn create_overlay(
        &mut self,
        s: Symbol,
        n: Name,
        tile: Option<Tile>,
        clip: usize,
        bank: &Bank<'_, '_>,
    ) -> Result<Element, Error> {
        let live = self.holder(s)?.flags & 32 != 0;
        let a = bank.clips.get(clip).ok_or(Error::Input)?;
        let i = self
            .overlays
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Capacity)?;
        let generation = self.generations[i].checked_add(1).ok_or(Error::Counter)?;
        if generation > (0x7fff_ffff >> Self::overlay_bits()) {
            return Err(Error::Counter);
        }
        let c = Construction::from_tile(tile, a.width, a.height);
        let mut value = c.node;
        Self::dirty(&mut value);
        if live {
            Self::live(&mut value, true)
        }
        let node = self.intern_node(value)?;
        let surface = match self.intern_surface(c.surface) {
            Ok(m) => m,
            Err(error) => {
                self.nodes.release(node)?;
                return Err(error);
            }
        };
        let id = Element(0x8000_0000 | (generation << Self::overlay_bits()) | i as u32);
        let count = self.child_count(s);
        let previous = if count == 0 {
            None
        } else {
            self.child_at(s, count - 1)
        };
        self.overlays[i] = Some(Item {
            id,
            node,
            surface,
            parent: Some(s),
            name: Some(n),
            next: 0,
        });
        self.generations[i] = generation;
        if let Some(p) = previous {
            self.item_mut(p)?.next = id.0;
        } else {
            self.holder_mut(s)?.first = id.0;
        }
        Ok(id)
    }
    fn node(&self, e: Element) -> Result<Node, Error> {
        Ok(*self.nodes.get(self.item(e)?.node)?)
    }
    fn node_mut(&mut self, e: Element) -> Result<&mut Node, Error> {
        let id = self.own_node(e)?;
        self.nodes.unique_mut(id)
    }
    fn material_mut(&mut self, e: Element) -> Result<&mut Surface, Error> {
        let id = self.own_surface(e)?;
        self.surfaces.unique_mut(id)
    }
    fn child_count(&self, s: Symbol) -> usize {
        let Ok(h) = self.holder(s) else { return 0 };
        let mut at = h.first;
        let mut n = 0;
        while at != 0 {
            let Ok(v) = self.item(Element(at)) else { break };
            n += 1;
            at = v.next;
        }
        n
    }
    fn child_at(&self, s: Symbol, index: usize) -> Option<Element> {
        let mut at = self.holder(s).ok()?.first;
        for _ in 0..index {
            if at == 0 {
                return None;
            }
            at = self.item(Element(at)).ok()?.next;
        }
        (at != 0).then_some(Element(at))
    }
    fn animation_child(&self, e: Element) -> bool {
        self.item(e).is_ok_and(|v| v.name.is_some())
    }
    fn detach(&mut self, e: Element) -> Result<(), Error> {
        if self.item(e)?.parent.is_none() {
            return Ok(());
        }
        let id = self.own_node(e)?;
        self.unlink(e)?;
        let value = self.nodes.unique_mut(id)?;
        if value.flags & 32 != 0 {
            Self::live(value, false)
        }
        Self::dirty(value);
        Ok(())
    }
    fn stencil(&self, e: Element) -> Result<Option<u32>, Error> {
        Ok(self.surface(e)?.stencil)
    }
    fn set_stencil(&mut self, e: Element, stencil: Option<u32>) -> Result<(), Error> {
        if self.surface(e)?.stencil != stencil {
            self.material_mut(e)?.stencil = stencil;
        }
        Ok(())
    }
}

impl<const N: usize, const E: usize, const NS: usize, const MS: usize> super::ReadScene
    for Graph<N, E, NS, MS>
{
    fn surface(&self, e: Element) -> Result<&Surface, Error> {
        Graph::surface(self, e)
    }
    fn holder_flags(&self, s: Symbol) -> Result<u32, Error> {
        Graph::holder_flags(self, s)
    }
}

impl<const N: usize, const E: usize, const NS: usize, const MS: usize> super::targets::Scene
    for Graph<N, E, NS, MS>
{
    fn scale(&self, s: Symbol) -> Result<[f64; 3], Error> {
        Ok(self.holder(s)?.scale)
    }
    fn set_scale(&mut self, s: Symbol, v: [f64; 3]) -> Result<(), Error> {
        super::targets::valid(v)?;
        let h = self.holder_mut(s)?;
        super::targets::update(&mut h.scale, &mut h.flags, v);
        Ok(())
    }
}
