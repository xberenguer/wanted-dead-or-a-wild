//! Material storage policies for the SAME line-player state machine.
//! Shared slots are retained through callbacks, removal tails, snapshots and
//! timers, and returned only by the containing owner's explicit release.
use super::{MATERIALS, Shader};
use core::{
    mem::MaybeUninit,
    ops::{Index, IndexMut},
};
const EMPTY: u16 = u16::MAX;
mod private {
    pub trait Sealed {}
}
#[doc(hidden)]
pub trait Storage: private::Sealed {
    const CAPACITY: usize;
    fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, ()>
    where
        Self: Sized;
    fn reserve(&mut self, owner: usize, paths: u16) -> Result<[u16; MATERIALS], ()>;
    fn release(&mut self, ids: &[u16; MATERIALS]);
    fn get(&self, id: u16) -> &Shader;
    fn get_mut(&mut self, id: u16) -> &mut Shader;
}
/// Compatibility storage: every actor owns all60 possible shader slots.
pub struct Dense<const N: usize> {
    values: [[Shader; MATERIALS]; N],
}
impl<const N: usize> private::Sealed for Dense<N> {}
impl<const N: usize> Storage for Dense<N> {
    const CAPACITY: usize = N * MATERIALS;
    fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, ()> {
        if N == 0 || Self::CAPACITY >= EMPTY as usize {
            return Err(());
        }
        let p = storage.as_mut_ptr();
        unsafe {
            for i in 0..Self::CAPACITY {
                core::ptr::addr_of_mut!((*p).values)
                    .cast::<Shader>()
                    .add(i)
                    .write(Shader::EMPTY)
            }
            Ok(&mut *p)
        }
    }
    fn reserve(&mut self, owner: usize, paths: u16) -> Result<[u16; MATERIALS], ()> {
        if owner >= N || paths & 0x8000 != 0 {
            return Err(());
        }
        let mut ids = [EMPTY; MATERIALS];
        for (m, id) in ids.iter_mut().enumerate() {
            if paths & (1 << (m / 4)) != 0 {
                *id = (owner * MATERIALS + m) as u16;
                self.values[owner][m] = Shader::EMPTY;
            }
        }
        Ok(ids)
    }
    fn release(&mut self, _ids: &[u16; MATERIALS]) {}
    fn get(&self, id: u16) -> &Shader {
        &self.values[id as usize / MATERIALS][id as usize % MATERIALS]
    }
    fn get_mut(&mut self, id: u16) -> &mut Shader {
        &mut self.values[id as usize / MATERIALS][id as usize % MATERIALS]
    }
}
/// Bounded shared storage. No eviction or timer/actor truncation on exhaustion.
pub struct Shared<const M: usize> {
    values: [Option<Shader>; M],
}
impl<const M: usize> private::Sealed for Shared<M> {}
impl<const M: usize> Storage for Shared<M> {
    const CAPACITY: usize = M;
    fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, ()> {
        if M == 0 || M >= EMPTY as usize {
            return Err(());
        }
        let p = storage.as_mut_ptr();
        unsafe {
            for i in 0..M {
                core::ptr::addr_of_mut!((*p).values)
                    .cast::<Option<Shader>>()
                    .add(i)
                    .write(None)
            }
            Ok(&mut *p)
        }
    }
    fn reserve(&mut self, _owner: usize, paths: u16) -> Result<[u16; MATERIALS], ()> {
        if paths & 0x8000 != 0 {
            return Err(());
        }
        let needed = paths.count_ones() as usize * 4;
        if self.values.iter().filter(|x| x.is_none()).count() < needed {
            return Err(());
        }
        let mut ids = [EMPTY; MATERIALS];
        let mut cursor = 0;
        for (m, id) in ids.iter_mut().enumerate() {
            if paths & (1 << (m / 4)) != 0 {
                while self.values[cursor].is_some() {
                    cursor += 1
                }
                *id = cursor as u16;
                self.values[cursor] = Some(Shader::EMPTY);
                cursor += 1;
            }
        }
        Ok(ids)
    }
    fn release(&mut self, ids: &[u16; MATERIALS]) {
        for &id in ids {
            if id != EMPTY {
                assert!(self.values[id as usize].take().is_some());
            }
        }
    }
    fn get(&self, id: u16) -> &Shader {
        self.values[id as usize]
            .as_ref()
            .expect("live line material")
    }
    fn get_mut(&mut self, id: u16) -> &mut Shader {
        self.values[id as usize]
            .as_mut()
            .expect("live line material")
    }
}
#[doc(hidden)]
pub struct ReadMap<'a, P> {
    pub(super) pool: &'a P,
    pub(super) ids: &'a [u16; MATERIALS],
}
impl<P: Storage> Index<usize> for ReadMap<'_, P> {
    type Output = Shader;
    fn index(&self, i: usize) -> &Shader {
        self.pool.get(self.ids[i])
    }
}
pub(super) struct WriteMap<'a, P> {
    pub pool: &'a mut P,
    pub ids: &'a [u16; MATERIALS],
}
impl<P: Storage> Index<usize> for WriteMap<'_, P> {
    type Output = Shader;
    fn index(&self, i: usize) -> &Shader {
        self.pool.get(self.ids[i])
    }
}
impl<P: Storage> IndexMut<usize> for WriteMap<'_, P> {
    fn index_mut(&mut self, i: usize) -> &mut Shader {
        self.pool.get_mut(self.ids[i])
    }
}
