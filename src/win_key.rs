//! Literal original rl.id spelling and leased native lookup identities.
//! Keys compare their full source strings, including intentional collisions.
//! IDs are local handles, never server IDs, Haxe material UIDs or round counters.
use core::{fmt, mem::MaybeUninit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Capacity,
    Input,
    Stale,
}

/// String-valued source fields retain their spelling (including leading zeroes).
/// Position components are already JS-string-coerced lexemes; no unverified
/// float-to-JS-string approximation is performed here. Integer arrays cover
/// the native multiplier/payline domain; null and [] remain distinct inputs.
pub struct Fields<'a> {
    pub symbol: Option<&'a str>,
    pub mask: &'a str,
    pub count: &'a str,
    pub position: Option<[&'a str; 2]>,
    pub amount: &'a str,
    pub multipliers: Option<&'a [u16]>,
    pub payline_ids: Option<&'a [u16]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key<const B: usize> {
    bytes: [u8; B],
    len: usize,
}
impl<const B: usize> Key<B> {
    fn empty() -> Self {
        Self {
            bytes: [0; B],
            len: 0,
        }
    }
    fn append(&mut self, value: &str) -> Result<(), Error> {
        let end = self.len.checked_add(value.len()).ok_or(Error::Capacity)?;
        if end > B {
            return Err(Error::Capacity);
        }
        self.bytes[self.len..end].copy_from_slice(value.as_bytes());
        self.len = end;
        Ok(())
    }
    fn arrays(&mut self, multipliers: Option<&[u16]>, ids: Option<&[u16]>) -> Result<(), Error> {
        match multipliers {
            None => self.append("0")?,
            Some(values) => {
                for (i, value) in values.iter().rev().enumerate() {
                    if i != 0 {
                        self.append("_")?;
                    }
                    self.number(*value)?;
                }
            }
        }
        if let Some(ids) = ids.filter(|ids| !ids.is_empty()) {
            // Literal reduce prepends IDs without separators, then retains
            // its seed underscore. [1,23] and [31,2] intentionally collide.
            for id in ids.iter().rev() {
                self.number(*id)?;
            }
            self.append("_")?;
        }
        Ok(())
    }
    fn number(&mut self, value: impl fmt::Display) -> Result<(), Error> {
        use fmt::Write;
        write!(self, "{value}").map_err(|_| Error::Capacity)
    }
    pub fn encode(fields: Fields<'_>) -> Result<Self, Error> {
        let mut out = Self::empty();
        out.append(fields.symbol.unwrap_or("null"))?;
        for field in [fields.mask, fields.count] {
            out.append("_")?;
            out.append(field)?;
        }
        out.append("_")?;
        match fields.position {
            None => out.append("null")?,
            Some([x, y]) => {
                out.append(x)?;
                out.append("_")?;
                out.append(y)?;
            }
        }
        out.append("_")?;
        out.append(fields.amount)?;
        out.append("_")?;
        out.arrays(fields.multipliers, fields.payline_ids)?;
        Ok(out)
    }
    /// Explicit native event policy: row-major 25-bit mask, canonical decimal
    /// symbol/count/cents, caller-supplied source pos/payline metadata. Drawing
    /// position is not substituted for the event's pos field. Base amount and
    /// win factor do not participate in the original key.
    pub fn native(
        symbol: Option<u8>,
        mask: u32,
        count: u8,
        cents: u64,
        multipliers: Option<&[u16]>,
        position: Option<[&str; 2]>,
        ids: Option<&[u16]>,
    ) -> Result<Self, Error> {
        if mask & !((1 << 25) - 1) != 0 {
            return Err(Error::Input);
        }
        let mut out = Self::empty();
        match symbol {
            Some(s) => out.number(s)?,
            None => out.append("null")?,
        }
        out.append("_")?;
        for bit in 0..25 {
            out.append(if mask & (1 << bit) != 0 { "1" } else { "0" })?;
        }
        out.append("_")?;
        out.number(count)?;
        out.append("_")?;
        match position {
            None => out.append("null")?,
            Some([x, y]) => {
                out.append(x)?;
                out.append("_")?;
                out.append(y)?;
            }
        }
        out.append("_")?;
        out.number(cents)?;
        out.append("_")?;
        out.arrays(multipliers, ids)?;
        Ok(out)
    }
    pub fn as_str(&self) -> &str {
        // Only complete UTF-8 strings and formatted decimal integers are appended.
        core::str::from_utf8(&self.bytes[..self.len]).expect("key UTF-8 invariant")
    }
}
impl<const B: usize> fmt::Write for Key<B> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.append(s).map_err(|_| fmt::Error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Id(u64);
impl Id {
    pub fn value(self) -> u64 {
        self.0
    }
}
struct Entry<const B: usize> {
    key: Key<B>,
    id: Id,
    leases: u32,
}

/// One renderer-owned table, shared by registrations. Every live presentation,
/// captured material/timer and callback lease must retain its key until its
/// actual lifetime ends. Equal source strings share an ID; freed IDs are never
/// reused. Capacity failure does not evict a tail or end another presentation.
pub struct Keys<const N: usize, const B: usize> {
    entries: [Option<Entry<B>>; N],
    next: u64,
}
impl<const N: usize, const B: usize> Keys<N, B> {
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        if N == 0 || B == 0 {
            return Err(Error::Input);
        }
        let p = storage.as_mut_ptr();
        unsafe {
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).entries)
                    .cast::<Option<Entry<B>>>()
                    .add(i)
                    .write(None);
            }
            core::ptr::addr_of_mut!((*p).next).write(1);
            Ok(&mut *p)
        }
    }
    pub fn occupied(&self) -> usize {
        self.entries.iter().flatten().count()
    }
    pub fn lookup(&self, key: &Key<B>) -> Option<Id> {
        self.entries
            .iter()
            .flatten()
            .find(|e| e.key == *key)
            .map(|e| e.id)
    }
    pub fn key(&self, id: Id) -> Result<&Key<B>, Error> {
        self.entries
            .iter()
            .flatten()
            .find(|e| e.id == id)
            .map(|e| &e.key)
            .ok_or(Error::Stale)
    }
    pub fn leases(&self, id: Id) -> Result<u32, Error> {
        self.entries
            .iter()
            .flatten()
            .find(|e| e.id == id)
            .map(|e| e.leases)
            .ok_or(Error::Stale)
    }
    pub fn retain(&mut self, id: Id) -> Result<(), Error> {
        let e = self
            .entries
            .iter_mut()
            .flatten()
            .find(|e| e.id == id)
            .ok_or(Error::Stale)?;
        e.leases = e.leases.checked_add(1).ok_or(Error::Capacity)?;
        Ok(())
    }
    pub fn intern(&mut self, key: &Key<B>) -> Result<Id, Error> {
        if let Some(id) = self.lookup(key) {
            self.retain(id)?;
            return Ok(id);
        }
        let next = self.next.checked_add(1).ok_or(Error::Capacity)?;
        let slot = self
            .entries
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Capacity)?;
        let id = Id(self.next);
        self.entries[slot] = Some(Entry {
            key: *key,
            id,
            leases: 1,
        });
        self.next = next;
        Ok(id)
    }
    pub fn release(&mut self, id: Id) -> Result<(), Error> {
        let slot = self
            .entries
            .iter()
            .position(|e| e.as_ref().is_some_and(|e| e.id == id))
            .ok_or(Error::Stale)?;
        let e = self.entries[slot].as_mut().ok_or(Error::Stale)?;
        if e.leases == 1 {
            self.entries[slot] = None;
        } else {
            e.leases -= 1;
        }
        Ok(())
    }
}
