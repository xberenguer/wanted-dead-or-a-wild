//! Retained1x1 object/pool/depth/view reducer. Callers supply actual
//! lifecycle/movement callbacks, registration order and filler choices. No RNG,
//! physics, pixels, timers, payment, sourceUID guessing or per-frame IDs.
pub mod depth;
pub mod identity;
pub use identity::Handle;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Capacity,
    Input,
    Identity,
    Depth,
    Grid,
    Incomplete,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provenance {
    NativePolicy { sha256: [u8; 32] },
    SuppliedReference { sha256: [u8; 32] },
}
#[derive(Clone, Copy, Debug)]
pub struct Registration {
    pub kind: u8,
    pub preallocate: u8,
}
#[derive(Clone, Copy, Debug)]
pub struct Fresh {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub resting_z: f64,
    pub visible: bool,
    pub layer: i32,
    pub flags: u32,
    pub stenciled: Option<bool>,
}
#[derive(Clone, Copy, Debug)]
struct Meta {
    flags: u32,
    stenciled: Option<bool>,
}
#[derive(Clone, Copy, Debug)]
pub struct ObjectState {
    pub object: Handle,
    pub kind: u8,
    pub uid_rank: Option<u32>,
    pub references: Option<i32>,
    pub in_pool: bool,
    pub pose: depth::State,
    pub flags: u32,
    pub stenciled: Option<bool>,
}
/// Owned immutable membership from an admitted Award, separate from its money,
/// run token and later mutable rolling view. Handles still identify the actual
/// pooled objects; this does not turn an old callback into a new generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bindings {
    pub cells: [Option<Handle>; 25],
}
impl Bindings {
    pub fn at(&self, row: usize, col: usize) -> Option<Handle> {
        if row < 5 && col < 5 {
            self.cells[row * 5 + col]
        } else {
            None
        }
    }
}
/// Literal source grid row order, including transient6 rows during prepend+
/// append. Membership/reindex does not normalize pose/restingZ or detach assets.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    height: u8,
    cells: [Option<Handle>; 35],
}
impl Grid {
    pub const fn empty() -> Self {
        Self {
            height: 5,
            cells: [None; 35],
        }
    }
    pub fn height(&self) -> u8 {
        self.height
    }
    pub fn cells(&self) -> &[Option<Handle>] {
        &self.cells[..usize::from(self.height) * 5]
    }
    pub fn at(&self, column: usize, row: usize) -> Option<Handle> {
        if column < 5 && row < self.height as usize {
            self.cells[row * 5 + column]
        } else {
            None
        }
    }
    pub fn center(&self) -> Bindings {
        let first = (usize::from(self.height) - 5) / 2;
        Bindings {
            cells: core::array::from_fn(|i| self.cells[first * 5 + i]),
        }
    }
}
pub struct Retained<const N: usize, const K: usize> {
    identity: identity::Identity<N, K>,
    depths: depth::Ledger<N>,
    known: [Option<Handle>; N],
    meta: [Option<Meta>; N],
    grid: Grid,
    settled: Bindings,
    sticky: Bindings,
    provenance: Provenance,
}
impl<const N: usize, const K: usize> Retained<N, K> {
    pub fn initialize<'a>(
        storage: &'a mut core::mem::MaybeUninit<Self>,
        regs: &[Registration],
        provenance: Provenance,
    ) -> Result<&'a mut Self, Error> {
        if regs.is_empty() || regs.len() > K {
            return Err(Error::Capacity);
        }
        let mut total = 0usize;
        for (i, r) in regs.iter().enumerate() {
            if regs[..i].iter().any(|v| v.kind == r.kind) {
                return Err(Error::Input);
            }
            total = total
                .checked_add(usize::from(r.preallocate))
                .ok_or(Error::Capacity)?;
        }
        if total > N {
            return Err(Error::Capacity);
        }
        let p = storage.as_mut_ptr();
        // Exclusive caller-owned MaybeUninit, each field initialized exactly
        // once before producing &mutSelf; no whole-arena stack temporary.
        unsafe {
            identity::Identity::initialize(
                &mut *core::ptr::addr_of_mut!((*p).identity)
                    .cast::<core::mem::MaybeUninit<identity::Identity<N, K>>>(),
            );
            depth::Ledger::initialize(
                &mut *core::ptr::addr_of_mut!((*p).depths)
                    .cast::<core::mem::MaybeUninit<depth::Ledger<N>>>(),
            );
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).known)
                    .cast::<Option<Handle>>()
                    .add(i)
                    .write(None);
                core::ptr::addr_of_mut!((*p).meta)
                    .cast::<Option<Meta>>()
                    .add(i)
                    .write(None);
            }
            core::ptr::addr_of_mut!((*p).grid).write(Grid::empty());
            core::ptr::addr_of_mut!((*p).settled).write(Bindings { cells: [None; 25] });
            core::ptr::addr_of_mut!((*p).sticky).write(Bindings { cells: [None; 25] });
            core::ptr::addr_of_mut!((*p).provenance).write(provenance);
            let result = &mut *p;
            for r in regs {
                result
                    .identity
                    .preallocate(r.kind, usize::from(r.preallocate))
                    .map_err(|_| Error::Identity)?;
            }
            Ok(result)
        }
    }
    fn index(h: Handle) -> usize {
        usize::from(h.key() - 1)
    }
    pub fn provenance(&self) -> Provenance {
        self.provenance
    }
    pub fn grid(&self) -> &Grid {
        &self.grid
    }
    pub fn identity(&self) -> &identity::Identity<N, K> {
        &self.identity
    }
    /// Resolve a previously exported native object key for an actor callback;
    /// never retarget that callback through the current grid/cell instead.
    pub fn object(&self, key: u16) -> Option<Handle> {
        key.checked_sub(1)
            .and_then(|i| self.known.get(usize::from(i)))
            .copied()
            .flatten()
    }
    pub fn freeze_visible(&self) -> Bindings {
        self.grid.center()
    }
    pub fn settled(&self) -> Bindings {
        self.settled
    }
    pub fn sticky(&self) -> Bindings {
        self.sticky
    }
    pub fn checkout(&mut self, kind: u8, fresh: Fresh) -> Result<Handle, Error> {
        if [fresh.x, fresh.y, fresh.z, fresh.resting_z]
            .iter()
            .any(|v| !v.is_finite())
        {
            return Err(Error::Input);
        }
        let h = self.identity.checkout(kind).map_err(|_| Error::Identity)?;
        let i = Self::index(h);
        if self.known.get(i).ok_or(Error::Capacity)?.is_none() {
            self.depths
                .apply(depth::Event::Create {
                    object: h,
                    x: fresh.x,
                    y: fresh.y,
                    z: fresh.z,
                    resting_z: fresh.resting_z,
                    visible: fresh.visible,
                    layer: fresh.layer,
                })
                .map_err(|_| Error::Depth)?;
            self.known[i] = Some(h);
            self.meta[i] = Some(Meta {
                flags: fresh.flags,
                stenciled: fresh.stenciled,
            });
        }
        Ok(h)
    }
    /// Actual holder parent writes, including temporary detach for eager
    /// callback work. A detach alone MUST NOT release an object to its pool.
    pub fn parent_write(&mut self, h: Handle, present: bool) -> Result<(), Error> {
        self.state(h)?;
        self.identity
            .parent_write(h, present)
            .map_err(|_| Error::Identity)?;
        self.depths
            .apply(if present {
                depth::Event::Attach { object: h }
            } else {
                depth::Event::Detach { object: h }
            })
            .map_err(|_| Error::Depth)
    }
    pub fn begin_remove(&mut self, h: Handle) -> Result<(), Error> {
        self.identity
            .remove_symbol_begin(h)
            .map_err(|_| Error::Identity)
    }
    /// At the source pool-put boundary AFTER real reset/cancel callbacks, not
    /// at a cell replacement request. Depth detachment is a later parent_write.
    pub fn finish_remove(&mut self, h: Handle) -> Result<bool, Error> {
        self.identity
            .remove_asset_finish(h)
            .map_err(|_| Error::Identity)
    }
    pub fn activate_after_front_work(&mut self, h: Handle) -> Result<u32, Error> {
        self.identity
            .activate_after_front_work(h)
            .map_err(|_| Error::Identity)
    }
    /// Z restoration is supplied separately in its literal earlier position.
    /// Old callbacks act on this sameHandle after reuse; no generation filter.
    pub fn deactivate(&mut self, h: Handle) -> Result<(), Error> {
        self.identity.deactivate(h).map_err(|_| Error::Identity)
    }
    pub fn depth_event(&mut self, event: depth::Event) -> Result<(), Error> {
        if matches!(
            event,
            depth::Event::Create { .. } | depth::Event::Attach { .. } | depth::Event::Detach { .. }
        ) {
            return Err(Error::Input);
        }
        self.depths.apply(event).map_err(|_| Error::Depth)
    }
    pub fn flags(&mut self, h: Handle, flags: u32) -> Result<(), Error> {
        self.meta
            .get_mut(Self::index(h))
            .and_then(Option::as_mut)
            .ok_or(Error::Input)?
            .flags = flags;
        Ok(())
    }
    pub fn stencil(&mut self, h: Handle, value: bool) -> Result<(), Error> {
        self.meta
            .get_mut(Self::index(h))
            .and_then(Option::as_mut)
            .ok_or(Error::Input)?
            .stenciled = Some(value);
        Ok(())
    }
    fn validate_members(&self, cells: &[Option<Handle>]) -> Result<(), Error> {
        for (i, h) in cells.iter().enumerate() {
            if let Some(h) = h {
                self.state(*h)?;
                if cells[..i].contains(&Some(*h)) {
                    return Err(Error::Input);
                }
            }
        }
        Ok(())
    }
    fn reindex(&mut self) -> Result<(), Error> {
        for (i, h) in self.grid.cells().iter().enumerate() {
            if let Some(h) = h {
                self.depths
                    .apply(depth::Event::Reindex {
                        object: *h,
                        cell: depth::Cell {
                            width: 5,
                            height: self.grid.height,
                            column: (i % 5) as u8,
                            row: (i / 5) as u8,
                        },
                    })
                    .map_err(|_| Error::Depth)?;
            }
        }
        Ok(())
    }
    pub fn replace_grid(&mut self, height: u8, cells: &[Option<Handle>]) -> Result<(), Error> {
        if !(5..=7).contains(&height) || cells.len() != usize::from(height) * 5 {
            return Err(Error::Grid);
        }
        self.validate_members(cells)?;
        self.grid.cells = [None; 35];
        self.grid.cells[..cells.len()].copy_from_slice(cells);
        self.grid.height = height;
        self.reindex()
    }
    pub fn prepend(&mut self, row: [Option<Handle>; 5]) -> Result<(), Error> {
        if self.grid.height >= 7 {
            return Err(Error::Grid);
        }
        let n = self.grid.cells().len();
        let mut cells = self.grid.cells;
        cells.copy_within(0..n, 5);
        cells[..5].copy_from_slice(&row);
        self.replace_grid(self.grid.height + 1, &cells[..n + 5])
    }
    pub fn append(&mut self, row: [Option<Handle>; 5]) -> Result<(), Error> {
        if self.grid.height >= 7 {
            return Err(Error::Grid);
        }
        let n = self.grid.cells().len();
        let mut cells = self.grid.cells;
        cells[n..n + 5].copy_from_slice(&row);
        self.replace_grid(self.grid.height + 1, &cells[..n + 5])
    }
    pub fn set_column(&mut self, column: usize, values: &[Option<Handle>]) -> Result<(), Error> {
        if column >= 5 || values.len() != usize::from(self.grid.height) {
            return Err(Error::Grid);
        }
        let mut cells = self.grid.cells;
        for (row, h) in values.iter().enumerate() {
            cells[row * 5 + column] = *h;
        }
        self.replace_grid(self.grid.height, &cells[..values.len() * 5])
    }
    pub fn set_cell(
        &mut self,
        column: usize,
        row: usize,
        value: Option<Handle>,
    ) -> Result<(), Error> {
        if column >= 5 || row >= usize::from(self.grid.height) {
            return Err(Error::Grid);
        }
        let mut cells = self.grid.cells;
        cells[row * 5 + column] = value;
        self.replace_grid(
            self.grid.height,
            &cells[..usize::from(self.grid.height) * 5],
        )
    }
    /// Source center-resize changes membership only; caller must emit actual
    /// removed-margin resets/pool returns and later sortGrid writes separately.
    pub fn center_to_five(&mut self) -> Result<(), Error> {
        let b = self.grid.center();
        self.replace_grid(5, &b.cells)
    }
    pub fn bind_settled(&mut self, bindings: Bindings) -> Result<(), Error> {
        self.validate_members(&bindings.cells)?;
        self.settled = bindings;
        Ok(())
    }
    pub fn bind_sticky(&mut self, bindings: Bindings) -> Result<(), Error> {
        self.validate_members(&bindings.cells)?;
        self.sticky = bindings;
        Ok(())
    }
    pub fn state(&self, h: Handle) -> Result<ObjectState, Error> {
        let m = self
            .meta
            .get(Self::index(h))
            .and_then(|m| *m)
            .ok_or(Error::Input)?;
        Ok(ObjectState {
            object: h,
            kind: self.identity.kind(h).map_err(|_| Error::Identity)?,
            uid_rank: self.identity.rank(h).map_err(|_| Error::Identity)?,
            references: self.identity.references(h).map_err(|_| Error::Identity)?,
            in_pool: self.identity.in_pool(h).map_err(|_| Error::Identity)?,
            pose: self.depths.state(h).map_err(|_| Error::Depth)?,
            flags: m.flags,
            stenciled: m.stenciled,
        })
    }
    pub fn update_order(
        &self,
        out: &mut [Handle],
        scratch: &mut [Handle; 60],
    ) -> Result<usize, Error> {
        let mut n = 0;
        for h in self.grid.cells().iter().flatten() {
            scratch[n] = *h;
            n += 1;
        }
        let split = n;
        for h in self.sticky.cells.iter().flatten() {
            scratch[n] = *h;
            n += 1;
        }
        self.identity
            .update_order(&scratch[..split], &scratch[split..n], out)
            .map_err(|_| Error::Capacity)
    }
    /// Audited single-scene1x1 holder pass only. Real camera/parent supplied;
    /// separate child/Spine/material passes are outside this model.
    pub fn draw_order(
        &self,
        camera: depth::Camera,
        parent: depth::Parent,
        out: &mut [depth::Draw],
        scope: &mut [Handle],
    ) -> Result<usize, Error> {
        let mut n = 0;
        for h in self.known.iter().flatten() {
            if n == scope.len() {
                return Err(Error::Capacity);
            }
            scope[n] = *h;
            n += 1;
        }
        self.depths
            .draw_order(camera, parent, &scope[..n], out)
            .map_err(|_| Error::Depth)
    }
}
