//! Source Symbol.presented membership and per-column presented-array lengths.
//! Singleton enums have canonical tags; parameterized SymbolPassed constructors
//! use their actual type-object identity, never just their numeric groupId.
use crate::symbol_animation::Symbol;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Symbol,
    Kind,
    Column,
    Capacity,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Type(u8);
impl Type {
    pub const SYMBOL_WIN: Self = Self(0);
    pub fn singleton(index: u8) -> Result<Self, Error> {
        if index < 11 {
            Ok(Self(index))
        } else {
            Err(Error::Kind)
        }
    }
}
/// T bounds type identities, including all 11 singleton constructors. The
/// caller owns passed-type identity keys; aliases reuse a key, distinct source
/// constructor objects must receive distinct keys even for equal groupId.
pub struct Marks<const O: usize, const T: usize = 32> {
    symbols: [u64; O],
    columns: [[u32; T]; 5],
    passed: [Option<u32>; T],
    types: usize,
}
impl<const O: usize, const T: usize> Marks<O, T> {
    pub fn initialize(s: &mut core::mem::MaybeUninit<Self>) -> Result<&mut Self, Error> {
        if !(11..=64).contains(&T) {
            return Err(Error::Capacity);
        }
        let p = s.as_mut_ptr();
        unsafe {
            for i in 0..O {
                core::ptr::addr_of_mut!((*p).symbols)
                    .cast::<u64>()
                    .add(i)
                    .write(0)
            }
            for i in 0..5 * T {
                core::ptr::addr_of_mut!((*p).columns)
                    .cast::<u32>()
                    .add(i)
                    .write(0)
            }
            for i in 0..T {
                core::ptr::addr_of_mut!((*p).passed)
                    .cast::<Option<u32>>()
                    .add(i)
                    .write(None)
            }
            core::ptr::addr_of_mut!((*p).types).write(11);
            Ok(&mut *p)
        }
    }
    pub fn passed(&mut self, identity: u32) -> Result<Type, Error> {
        if let Some(i) = self.passed[11..self.types]
            .iter()
            .position(|v| *v == Some(identity))
        {
            return Ok(Type((i + 11) as u8));
        }
        if self.types == T {
            return Err(Error::Capacity);
        }
        let i = self.types;
        self.types += 1;
        self.passed[i] = Some(identity);
        Ok(Type(i as u8))
    }
    fn index(&self, s: Symbol) -> Result<usize, Error> {
        let i = usize::from(s.0).checked_sub(1).ok_or(Error::Symbol)?;
        if i >= O { Err(Error::Symbol) } else { Ok(i) }
    }
    fn kind(&self, k: Type) -> Result<usize, Error> {
        if usize::from(k.0) < self.types {
            Ok(usize::from(k.0))
        } else {
            Err(Error::Kind)
        }
    }
    pub fn contains(&self, s: Symbol, kind: Type) -> Result<bool, Error> {
        let k = self.kind(kind)?;
        Ok(self.symbols[self.index(s)?] & (1 << k) != 0)
    }
    pub fn reset_symbol(&mut self, s: Symbol) -> Result<(), Error> {
        let i = self.index(s)?;
        self.symbols[i] = 0;
        Ok(())
    }
    pub fn push(&mut self, s: Symbol, column: u8, kind: Type) -> Result<(), Error> {
        let i = self.index(s)?;
        let k = self.kind(kind)?;
        if self.column_len(column)? == u32::MAX {
            return Err(Error::Capacity);
        }
        self.columns[column as usize][k] += 1;
        self.symbols[i] |= 1 << k;
        Ok(())
    }
    pub fn remove_column(&mut self, column: u8, kind: Type) -> Result<(), Error> {
        let k = self.kind(kind)?;
        let c = self.columns.get_mut(column as usize).ok_or(Error::Column)?;
        if c[k] > 0 {
            c[k] -= 1
        }
        Ok(())
    }
    pub fn column_len(&self, column: u8) -> Result<u32, Error> {
        let c = self.columns.get(column as usize).ok_or(Error::Column)?;
        Ok(c.iter().map(|&v| u64::from(v)).sum::<u64>() as u32)
    }
    pub fn busy_columns(&self) -> usize {
        self.columns
            .iter()
            .filter(|c| c.iter().any(|&n| n > 0))
            .count()
    }
}
