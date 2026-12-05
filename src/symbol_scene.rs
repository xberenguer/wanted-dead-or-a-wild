//! Owned tile-symbol scene state for retained SymbolAnimator operations.
//! Construction follows the captured Wanted constructors. GPU resources, full
//! world transforms, prototype cloning and Spine remain separate integrations.
use crate::{
    symbol_animation::{Bank, Element, Error, Name, Node, Scene, Symbol},
    symbol_catalog,
    tile_animation::{Material, Tile},
};
use core::mem::MaybeUninit;

pub const REFERENCE_SIZE: f64 = 512.;
const HOLDER_FLAGS: u32 = 32770;
const ELEMENT_FLAGS: u32 = 557058;
const MESH_FLAGS: u32 = 32771;
const STATIC_BASE: u32 = 0x1_0000;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Texture {
    Static(Name),
    Animation(symbol_catalog::Texture),
}
/// Explicit native keys for the21 original static atlas regions. These are not
/// original GPU object identities, and WILD_STICKY is not a static symbol name.
pub fn static_tile(name: Name) -> Option<Tile> {
    (name.0 < 21).then_some(Tile(STATIC_BASE + u32::from(name.0)))
}
pub fn texture(tile: Tile) -> Option<Texture> {
    if (STATIC_BASE..STATIC_BASE + 21).contains(&tile.0) {
        Some(Texture::Static(Name((tile.0 - STATIC_BASE) as u16)))
    } else {
        symbol_catalog::texture(tile).map(Texture::Animation)
    }
}
/// The shared Wanted initial pass: Alpha, Always, depth write and Back culling, no shadows,
/// layer0. Other pass actors must supply their own actual material ownership.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pass {
    pub layer: i32,
    pub alpha: bool,
    pub depth_always: bool,
    pub depth_write: bool,
    pub culling_back: bool,
    pub cast_shadows: bool,
    pub receive_shadows: bool,
}
pub const INITIAL_PASS: Pass = Pass {
    layer: 0,
    alpha: true,
    depth_always: true,
    depth_write: true,
    culling_back: true,
    cast_shadows: false,
    receive_shadows: false,
};
/// Two explicit native texture-property slots. Null dimensions have independent
/// presence bits, retaining all f64 payloads without a NaN sentinel or narrowing.
#[derive(Clone, Copy, Debug)]
pub struct Surface {
    tiles: [Option<Tile>; 2],
    widths: [f64; 2],
    heights: [f64; 2],
    present: u8,
    pub stencil: Option<u32>,
    color: [f64; 4],
}
impl Surface {
    /// Actual material Color uniform. It may exceed1 during original flashes;
    /// retain precision until the linked shader/color conversion executes.
    pub fn color(&self) -> [f64; 4] {
        self.color
    }
    pub fn set_color(&mut self, color: [f64; 4]) -> Result<(), Error> {
        if color.into_iter().any(|v| !v.is_finite()) {
            return Err(Error::Input);
        }
        self.color = color;
        Ok(())
    }

    pub fn new(tile: Option<Tile>, width: Option<f64>, height: Option<f64>) -> Self {
        let mut s = Self {
            tiles: [tile, None],
            widths: [0.; 2],
            heights: [0.; 2],
            present: 0,
            stencil: None,
            color: [1.; 4],
        };
        s.set_width(0, width);
        s.set_height(0, height);
        s
    }
}
impl Material for Surface {
    fn targets(&self) -> usize {
        2
    }
    fn diffuse(&self, t: u8) -> Option<Tile> {
        self.tiles.get(t as usize).copied().flatten()
    }
    fn width(&self, t: u8) -> Option<f64> {
        (t < 2 && self.present & (1 << t) != 0).then(|| self.widths[t as usize])
    }
    fn height(&self, t: u8) -> Option<f64> {
        (t < 2 && self.present & (4 << t) != 0).then(|| self.heights[t as usize])
    }
    fn set_diffuse(&mut self, t: u8, v: Option<Tile>) {
        if let Some(slot) = self.tiles.get_mut(t as usize) {
            *slot = v;
            if v.is_none() {
                self.present &= !((1 << t) | (4 << t));
            }
        }
    }
    fn set_width(&mut self, t: u8, v: Option<f64>) {
        if t < 2 {
            if let Some(v) = v {
                self.widths[t as usize] = v;
                self.present |= 1 << t;
            } else {
                self.present &= !(1 << t);
            }
        }
    }
    fn set_height(&mut self, t: u8, v: Option<f64>) {
        if t < 2 {
            if let Some(v) = v {
                self.heights[t as usize] = v;
                self.present |= 4 << t;
            } else {
                self.present &= !(4 << t);
            }
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Construction {
    pub node: Node,
    pub surface: Surface,
}
impl Construction {
    /// Actual fromTile dimensions, including fractional dimensions in the oracle.
    /// The element is not yet attached to its newly constructed holder.
    pub fn from_tile(tile: Option<Tile>, width: f64, height: f64) -> Self {
        Self {
            node: Node {
                position: [0.; 3],
                flags: ELEMENT_FLAGS,
                mesh_scale: [width / REFERENCE_SIZE, height / REFERENCE_SIZE],
                mesh_flags: MESH_FLAGS,
            },
            surface: Surface::new(tile, Some(width), Some(height)),
        }
    }
    pub fn original(name: Name) -> Option<Self> {
        Some(Self::from_tile(Some(static_tile(name)?), 350., 350.))
    }
}
#[derive(Clone, Copy)]
struct Item {
    id: Element,
    node: Node,
    surface: Surface,
    parent: Option<Symbol>,
    name: Option<Name>,
    next: u32,
}
#[derive(Clone, Copy)]
struct Holder {
    scale: [f64; 3],
    flags: u32,
    first: u32,
    last: u32,
}
/// Base slots correspond to actual pooled Symbol keys. Overlay slots have
/// generations, so released old element keys cannot resolve to replacement art.
/// Detached elements retain their material/animator state until explicitly
/// released after ALL external owners and callbacks stop referencing them.
pub struct Graph<const N: usize, const E: usize> {
    bases: [Option<Item>; N],
    overlays: [Option<Item>; E],
    holders: [Option<Holder>; N],
    generations: [u32; E],
}
impl<const N: usize, const E: usize> Graph<N, E> {
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        if N == 0 || N > u16::MAX as usize || E > u16::MAX as usize {
            return Err(Error::Capacity);
        }
        let p = storage.as_mut_ptr();
        // Caller-owned disjoint fields are initialized in place. No whole scene
        // temporary or per-frame allocation is introduced on the device stack.
        unsafe {
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).bases)
                    .cast::<Option<Item>>()
                    .add(i)
                    .write(None);
                core::ptr::addr_of_mut!((*p).holders)
                    .cast::<Option<Holder>>()
                    .add(i)
                    .write(None);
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
            Ok(&mut *p)
        }
    }
    fn index(s: Symbol) -> Result<usize, Error> {
        let i = s.0.checked_sub(1).ok_or(Error::Symbol)? as usize;
        if i < N { Ok(i) } else { Err(Error::Symbol) }
    }
    fn holder(&self, s: Symbol) -> Result<&Holder, Error> {
        self.holders[Self::index(s)?].as_ref().ok_or(Error::Scene)
    }
    fn holder_mut(&mut self, s: Symbol) -> Result<&mut Holder, Error> {
        self.holders[Self::index(s)?].as_mut().ok_or(Error::Scene)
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
    /// Bind an actual owner's initial material/element snapshot. `original`
    /// constructs the source prototype; cloning/reuse must supply their own
    /// source-backed snapshot rather than silently resetting a live object.
    /// A real holder with no TileElement (native blank symbol). No fake
    /// transparent sprite/material is created to supply a tween target.
    pub fn bind_empty(&mut self, s: Symbol) -> Result<(), Error> {
        let i = Self::index(s)?;
        if self.holders[i].is_some() {
            return Err(Error::State);
        }
        self.holders[i] = Some(Holder {
            scale: [1.; 3],
            flags: HOLDER_FLAGS,
            first: 0,
            last: 0,
        });
        Ok(())
    }
    pub fn bind(&mut self, s: Symbol, c: Construction) -> Result<Element, Error> {
        let i = Self::index(s)?;
        if self.holders[i].is_some() {
            return Err(Error::State);
        }
        let e = Element(i as u32 + 1);
        self.bases[i] = Some(Item {
            id: e,
            node: c.node,
            surface: c.surface,
            parent: None,
            name: None,
            next: 0,
        });
        self.holders[i] = Some(Holder {
            scale: [1.; 3],
            flags: HOLDER_FLAGS,
            first: 0,
            last: 0,
        });
        self.attach_at(s, e, 0)?;
        Ok(e)
    }
    pub fn holder_flags(&self, s: Symbol) -> Result<u32, Error> {
        Ok(self.holder(s)?.flags)
    }
    pub fn parent(&self, e: Element) -> Result<Option<Symbol>, Error> {
        Ok(self.item(e)?.parent)
    }
    pub fn surface(&self, e: Element) -> Result<&Surface, Error> {
        Ok(&self.item(e)?.surface)
    }
    pub fn set_live(&mut self, s: Symbol, live: bool) -> Result<(), Error> {
        let first = self.holder(s)?.first;
        if live {
            self.holder_mut(s)?.flags |= 32;
        } else {
            self.holder_mut(s)?.flags &= !32;
        }
        let mut at = first;
        while at != 0 {
            let v = self.item_mut(Element(at))?;
            Self::live(v, live);
            at = v.next;
        }
        Ok(())
    }
    fn live(v: &mut Item, on: bool) {
        if on {
            v.node.flags |= 32;
            v.node.mesh_flags |= 32;
        } else {
            v.node.flags &= !32;
            v.node.mesh_flags &= !32;
        }
    }
    fn dirty(v: &mut Item) {
        v.node.flags |= 1;
        if v.node.flags & 131072 != 0 {
            v.node.flags |= 262144;
        }
    }
    /// Original addChildAt clamps BEFORE removing an already parented child.
    /// Parent transitions preserve live children between live holders.
    pub fn attach_at(&mut self, s: Symbol, e: Element, index: i32) -> Result<(), Error> {
        let count = self.child_count(s);
        self.holder(s)?;
        self.item(e)?;
        let index = (index.max(0) as usize).min(count);
        let was_live = self.item(e)?.node.flags & 32 != 0;
        if self.item(e)?.parent.is_some() {
            self.item_mut(e)?.node.flags &= !32;
            self.detach(e)?;
            if was_live {
                self.item_mut(e)?.node.flags |= 32;
            } else {
                self.item_mut(e)?.node.flags &= !32;
            }
        }
        let holder_live = self.holder(s)?.flags & 32 != 0;
        if !holder_live && self.item(e)?.node.flags & 32 != 0 {
            Self::live(self.item_mut(e)?, false);
        }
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
            Self::dirty(v);
        }
        if previous == 0 {
            self.holder_mut(s)?.first = e.0;
        } else {
            self.item_mut(Element(previous))?.next = e.0;
        }
        if next == 0 {
            self.holder_mut(s)?.last = e.0;
        }
        if holder_live && self.item(e)?.node.flags & 32 == 0 {
            Self::live(self.item_mut(e)?, true);
        }
        Ok(())
    }
    pub fn append(&mut self, s: Symbol, e: Element) -> Result<(), Error> {
        let n = self.child_count(s);
        self.attach_at(s, e, n as i32)
    }
    /// Only call after every animator/actor/future owner has released the element.
    /// Supplied live roots are checked; external roots must not be omitted.
    pub fn release_detached(&mut self, e: Element, roots: &[Element]) -> Result<(), Error> {
        let item = self.item(e)?;
        if e.0 & 0x8000_0000 == 0 || item.parent.is_some() || roots.contains(&e) {
            return Err(Error::Referenced);
        }
        *self.slot_mut(e)? = None;
        Ok(())
    }
}
impl<const N: usize, const E: usize> Scene for Graph<N, E> {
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
        self.holder(s)?;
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
        let e = Element(0x8000_0000 | (generation << Self::overlay_bits()) | i as u32);
        let c = Construction::from_tile(tile, a.width, a.height);
        self.overlays[i] = Some(Item {
            id: e,
            node: c.node,
            surface: c.surface,
            parent: None,
            name: Some(n),
            next: 0,
        });
        self.generations[i] = generation;
        self.append(s, e)?;
        Ok(e)
    }
    fn node(&self, e: Element) -> Result<Node, Error> {
        Ok(self.item(e)?.node)
    }
    fn node_mut(&mut self, e: Element) -> Result<&mut Node, Error> {
        Ok(&mut self.item_mut(e)?.node)
    }
    fn material_mut(&mut self, e: Element) -> Result<&mut Surface, Error> {
        Ok(&mut self.item_mut(e)?.surface)
    }
    fn child_count(&self, s: Symbol) -> usize {
        let Ok(h) = self.holder(s) else { return 0 };
        let mut e = h.first;
        let mut n = 0;
        while e != 0 {
            let Ok(v) = self.item(Element(e)) else { break };
            n += 1;
            e = v.next;
        }
        n
    }
    fn child_at(&self, s: Symbol, index: usize) -> Option<Element> {
        let mut e = self.holder(s).ok()?.first;
        for _ in 0..index {
            if e == 0 {
                return None;
            }
            e = self.item(Element(e)).ok()?.next;
        }
        (e != 0).then_some(Element(e))
    }
    fn animation_child(&self, e: Element) -> bool {
        self.item(e).is_ok_and(|v| v.name.is_some())
    }
    fn detach(&mut self, e: Element) -> Result<(), Error> {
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
        if self.holder(parent)?.last == e.0 {
            self.holder_mut(parent)?.last = previous;
        }
        let v = self.item_mut(e)?;
        if v.node.flags & 32 != 0 {
            Self::live(v, false);
        }
        v.parent = None;
        v.next = 0;
        Self::dirty(v);
        Ok(())
    }
    fn stencil(&self, e: Element) -> Result<Option<u32>, Error> {
        Ok(self.item(e)?.surface.stencil)
    }
    fn set_stencil(&mut self, e: Element, s: Option<u32>) -> Result<(), Error> {
        self.item_mut(e)?.surface.stencil = s;
        Ok(())
    }
}

pub mod compact;
mod float_bits;

/// Read-only view used by draw samplers; reading cannot trigger copy-on-write.
pub trait ReadScene: Scene<Surface = Surface> {
    fn surface(&self, e: Element) -> Result<&Surface, Error>;
    fn holder_flags(&self, s: Symbol) -> Result<u32, Error>;
}
impl<const N: usize, const E: usize> ReadScene for Graph<N, E> {
    fn surface(&self, e: Element) -> Result<&Surface, Error> {
        Graph::surface(self, e)
    }
    fn holder_flags(&self, s: Symbol) -> Result<u32, Error> {
        Graph::holder_flags(self, s)
    }
}
pub mod sampler;

pub mod uv;

pub mod shader;

pub mod art;

pub mod paint;
pub mod raster;

/// Experimental captured software-GPU arithmetic; not live Game rendering.
pub mod gpu_profile;

pub mod targets;

pub mod animators;
