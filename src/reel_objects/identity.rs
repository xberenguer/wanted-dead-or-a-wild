//! Bounded native identity/pool/activity ledger for audited 1x1 assets.
//! Playback, geometry, source registration ordering and virtual reels belong
//! to the caller. See docs/REEL_LIFECYCLE.md for ownership and supported inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Capacity,
    Kind,
    Handle,
    State,
    Counter,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle(u16);
impl Handle {
    pub const fn key(self) -> u16 {
        self.0 + 1
    }
}
#[derive(Clone, Copy, Debug)]
struct Asset {
    kind: u8,
    rank: Option<u32>,
    references: Option<i32>,
    attached: bool,
    in_pool: bool,
    next: Option<Handle>,
}
#[derive(Clone, Copy, Debug)]
struct Pool {
    kind: u8,
    head: Option<Handle>,
    size: usize,
}
/// A Handle identifies the original pooled object, not a cell or checkout.
/// The relative UID rank is assigned only on its first audited activation.
pub struct Identity<const N: usize, const K: usize> {
    assets: [Option<Asset>; N],
    ranked: [Option<Handle>; N],
    pools: [Option<Pool>; K],
    len: usize,
    next_rank: u32,
}
impl<const N: usize, const K: usize> Default for Identity<N, K> {
    fn default() -> Self {
        Self::new()
    }
}
impl<const N: usize, const K: usize> Identity<N, K> {
    pub const fn new() -> Self {
        Self {
            assets: [None; N],
            ranked: [None; N],
            pools: [None; K],
            len: 0,
            next_rank: 0,
        }
    }
    /// Initialize caller-owned aligned storage without a full arena temporary.
    pub fn initialize(storage: &mut core::mem::MaybeUninit<Self>) -> &mut Self {
        let p = storage.as_mut_ptr();
        unsafe {
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).assets)
                    .cast::<Option<Asset>>()
                    .add(i)
                    .write(None);
                core::ptr::addr_of_mut!((*p).ranked)
                    .cast::<Option<Handle>>()
                    .add(i)
                    .write(None);
            }
            for i in 0..K {
                core::ptr::addr_of_mut!((*p).pools)
                    .cast::<Option<Pool>>()
                    .add(i)
                    .write(None);
            }
            core::ptr::addr_of_mut!((*p).len).write(0);
            core::ptr::addr_of_mut!((*p).next_rank).write(0);
            &mut *p
        }
    }
    fn asset(&self, h: Handle) -> Result<&Asset, Error> {
        self.assets
            .get(h.0 as usize)
            .and_then(Option::as_ref)
            .ok_or(Error::Handle)
    }
    fn asset_mut(&mut self, h: Handle) -> Result<&mut Asset, Error> {
        self.assets
            .get_mut(h.0 as usize)
            .and_then(Option::as_mut)
            .ok_or(Error::Handle)
    }
    fn pool(&self, kind: u8) -> Result<usize, Error> {
        self.pools
            .iter()
            .position(|p| p.is_some_and(|p| p.kind == kind))
            .ok_or(Error::Kind)
    }
    fn create(&mut self, kind: u8) -> Result<Handle, Error> {
        if self.len == N || self.len >= u16::MAX as usize {
            return Err(Error::Capacity);
        }
        let h = Handle(self.len as u16);
        self.len += 1;
        self.assets[h.0 as usize] = Some(Asset {
            kind,
            rank: None,
            references: None,
            attached: false,
            in_pool: false,
            next: None,
        });
        Ok(h)
    }
    /// Source model init calls this in metadata registration order, once per
    /// kind, with initialWidth preallocation. No asset UID is assigned here.
    pub fn preallocate(&mut self, kind: u8, width: usize) -> Result<(), Error> {
        if self.pool(kind).is_ok() {
            return Err(Error::State);
        }
        let p = self
            .pools
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Capacity)?;
        if width > N - self.len {
            return Err(Error::Capacity);
        }
        self.pools[p] = Some(Pool {
            kind,
            head: None,
            size: 0,
        });
        for _ in 0..width {
            let h = self.create(kind)?;
            self.put(h)?;
        }
        Ok(())
    }
    fn put(&mut self, h: Handle) -> Result<(), Error> {
        let a = *self.asset(h)?;
        if a.in_pool || a.attached {
            return Err(Error::State);
        }
        let p = self.pool(a.kind)?;
        let mut pool = self.pools[p].unwrap();
        let a = self.asset_mut(h)?;
        a.next = pool.head;
        a.in_pool = true;
        pool.head = Some(h);
        pool.size += 1;
        self.pools[p] = Some(pool);
        Ok(())
    }
    /// Literal pool get: pop the last returned/preallocated object, otherwise
    /// clone a new object. Existing ranks and all caller playback state survive.
    pub fn checkout(&mut self, kind: u8) -> Result<Handle, Error> {
        let p = self.pool(kind)?;
        let mut pool = self.pools[p].unwrap();
        if let Some(h) = pool.head {
            let a = self.asset_mut(h)?;
            pool.head = a.next;
            pool.size -= 1;
            a.next = None;
            a.in_pool = false;
            self.pools[p] = Some(pool);
            Ok(h)
        } else {
            self.create(kind)
        }
    }
    /// After source addAsset has installed its state and attached the holder.
    pub fn attached(&mut self, h: Handle) -> Result<(), Error> {
        let a = self.asset_mut(h)?;
        if a.in_pool || a.attached {
            return Err(Error::State);
        }
        a.attached = true;
        Ok(())
    }
    /// Actual source holder parent presence, including temporary reparenting.
    /// This is NOT pool return. Eager callbacks can remove a parentless object;
    /// source removeAsset then resets it but must not put it into the pool.
    pub fn parent_write(&mut self, h: Handle, present: bool) -> Result<(), Error> {
        self.asset_mut(h)?.attached = present;
        Ok(())
    }
    pub fn in_pool(&self, h: Handle) -> Result<bool, Error> {
        Ok(self.asset(h)?.in_pool)
    }
    pub fn parent_present(&self, h: Handle) -> Result<bool, Error> {
        Ok(self.asset(h)?.attached)
    }
    /// Source removeSymbol removes map membership BEFORE rr.reset callbacks.
    /// Do not clear rank, the delayed animation queue, or other source futures.
    pub fn remove_symbol_begin(&mut self, h: Handle) -> Result<(), Error> {
        self.asset_mut(h)?.references = None;
        Ok(())
    }
    /// Call AFTER the real rr/er/animator reset work. Renderer removeAsset puts
    /// and detaches only if the holder still has a parent; a second removal
    /// still performs reset externally but never double-puts the object.
    pub fn remove_asset_finish(&mut self, h: Handle) -> Result<bool, Error> {
        if !self.asset(h)?.attached {
            return Ok(false);
        }
        self.asset_mut(h)?.attached = false;
        self.put(h)?;
        Ok(true)
    }
    /// Call only AFTER optional source bringToFront reparent/z.update(0)/Z work
    /// and all synchronous callbacks from that eager update have completed.
    /// This is one reference per selected source presentation, not per channel.
    pub fn activate_after_front_work(&mut self, h: Handle) -> Result<u32, Error> {
        let old = *self.asset(h)?;
        if old.in_pool {
            return Err(Error::State);
        }
        let count = old
            .references
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(Error::Counter)?;
        let rank = if let Some(rank) = old.rank {
            rank
        } else {
            let rank = self.next_rank;
            self.next_rank = self.next_rank.checked_add(1).ok_or(Error::Counter)?;
            *self.ranked.get_mut(rank as usize).ok_or(Error::Capacity)? = Some(h);
            rank
        };
        let a = self.asset_mut(h)?;
        a.rank = Some(rank);
        a.references = Some(count);
        Ok(rank)
    }
    /// Call after the source future resolves and optional resting-Z write.
    /// A removed map entry makes this a no-op, as in the literal source.
    pub fn deactivate(&mut self, h: Handle) -> Result<(), Error> {
        let a = self.asset_mut(h)?;
        if let Some(n) = a.references {
            let n = n.checked_sub(1).ok_or(Error::Counter)?;
            a.references = if n == 0 { None } else { Some(n) }
        }
        Ok(())
    }
    pub fn kind(&self, h: Handle) -> Result<u8, Error> {
        Ok(self.asset(h)?.kind)
    }
    pub fn rank(&self, h: Handle) -> Result<Option<u32>, Error> {
        Ok(self.asset(h)?.rank)
    }
    pub fn references(&self, h: Handle) -> Result<Option<i32>, Error> {
        Ok(self.asset(h)?.references)
    }
    pub fn active_count(&self) -> usize {
        self.assets
            .iter()
            .flatten()
            .filter(|a| a.references.is_some())
            .count()
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    /// Pool listing uses actual bottom-to-top order, for original JSON goldens.
    pub fn pool_stack(&self, kind: u8, out: &mut [Handle]) -> Result<usize, Error> {
        let p = self.pools[self.pool(kind)?].unwrap();
        if out.len() < p.size {
            return Err(Error::Capacity);
        }
        let mut h = p.head;
        let mut at = p.size;
        while let Some(x) = h {
            at -= 1;
            out[at] = x;
            h = self.asset(x)?.next;
        }
        Ok(p.size)
    }
    /// Freeze before any asset updates. Active objects are in persistent UID
    /// rank order; remaining visible then sticky objects retain grid order and
    /// are deduplicated by object identity. This is UPDATE order, not GPU draw.
    pub fn update_order(
        &self,
        visible: &[Handle],
        sticky: &[Handle],
        out: &mut [Handle],
    ) -> Result<usize, Error> {
        let mut len = 0;
        for &h in self.ranked[..self.next_rank as usize].iter().flatten() {
            if self.asset(h)?.references.is_some() {
                if len == out.len() {
                    return Err(Error::Capacity);
                }
                out[len] = h;
                len += 1;
            }
        }
        for &h in visible.iter().chain(sticky) {
            self.asset(h)?;
            if !out[..len].contains(&h) {
                if len == out.len() {
                    return Err(Error::Capacity);
                }
                out[len] = h;
                len += 1;
            }
        }
        Ok(len)
    }
    /// A valid handle used only to initialize caller scratch arrays.
    /// Construction-order key, including preallocated pooled objects. This
    /// neither assigns an activation UID rank nor checks an object out.
    pub fn allocated_at(&self, index: usize) -> Option<Handle> {
        if index < self.len {
            Some(Handle(index as u16))
        } else {
            None
        }
    }
    pub fn first_handle(&self) -> Option<Handle> {
        if self.len > 0 { Some(Handle(0)) } else { None }
    }
}
