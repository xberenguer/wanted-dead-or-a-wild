//! Bounded source Component.after queue. Caller-resumable callbacks preserve
//! original live-array index semantics, including remove/skip and append.
const BANKS: usize = 11;
const NONE: u16 = u16::MAX;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Delta,
    Delay,
    Bank,
    Capacity,
}
#[derive(Clone, Copy, Debug)]
struct Node {
    seconds: f64,
    tag: u32,
    next: u16,
    live: bool,
}
impl Node {
    const EMPTY: Self = Self {
        seconds: 0.,
        tag: 0,
        next: NONE,
        live: false,
    };
}
#[derive(Clone, Copy, Debug)]
pub struct Cursor {
    bank: u8,
    delta: f64,
    index: usize,
    finished: bool,
}
impl Cursor {
    pub fn new(bank: u8, delta: f64) -> Result<Self, Error> {
        if bank as usize >= BANKS {
            return Err(Error::Bank);
        }
        if !delta.is_finite() || delta < 0. {
            return Err(Error::Delta);
        }
        Ok(Self {
            bank,
            delta,
            index: 0,
            finished: false,
        })
    }
}
#[derive(Clone, Debug)]
pub struct TimerPool<const N: usize> {
    nodes: [Node; N],
    head: [u16; BANKS],
    tail: [u16; BANKS],
    live: usize,
}
impl<const N: usize> Default for TimerPool<N> {
    fn default() -> Self {
        Self::new()
    }
}
impl<const N: usize> TimerPool<N> {
    pub const fn new() -> Self {
        Self {
            nodes: [Node::EMPTY; N],
            head: [NONE; BANKS],
            tail: [NONE; BANKS],
            live: 0,
        }
    }
    /// Initializes caller-owned uninitialized storage without constructing a
    /// full timer arena on the firmware task stack.
    pub fn initialize(storage: &mut core::mem::MaybeUninit<Self>) -> &mut Self {
        let out = storage.as_mut_ptr();
        unsafe {
            for i in 0..N {
                core::ptr::addr_of_mut!((*out).nodes)
                    .cast::<Node>()
                    .add(i)
                    .write(Node::EMPTY);
            }
            for i in 0..BANKS {
                core::ptr::addr_of_mut!((*out).head)
                    .cast::<u16>()
                    .add(i)
                    .write(NONE);
                core::ptr::addr_of_mut!((*out).tail)
                    .cast::<u16>()
                    .add(i)
                    .write(NONE);
            }
            core::ptr::addr_of_mut!((*out).live).write(0);
            &mut *out
        }
    }
    pub fn live(&self) -> usize {
        self.live
    }
    pub fn schedule(&mut self, bank: u8, seconds: f64, tag: u32) -> Result<(), Error> {
        if bank as usize >= BANKS {
            return Err(Error::Bank);
        }
        if !seconds.is_finite() || seconds < 0. {
            return Err(Error::Delay);
        }
        if N > u16::MAX as usize {
            return Err(Error::Capacity);
        }
        let id = self
            .nodes
            .iter()
            .position(|n| !n.live)
            .ok_or(Error::Capacity)? as u16;
        self.nodes[id as usize] = Node {
            seconds,
            tag,
            next: NONE,
            live: true,
        };
        let b = bank as usize;
        let last = self.tail[b];
        if last == NONE {
            self.head[b] = id
        } else {
            self.nodes[last as usize].next = id
        }
        self.tail[b] = id;
        self.live += 1;
        Ok(())
    }
    /// Deliver callback BEFORE calling next_expired again. New callbacks may
    /// schedule more timers in this same bank. Cursor.index already incremented
    /// before removal, so the shifted item (even a freshly appended item) is
    /// skipped exactly as the literal source while loop. None ends this bank's
    /// current Component.update; do not restart a cursor in the same update.
    pub fn next_expired(&mut self, c: &mut Cursor) -> Option<u32> {
        if c.finished {
            return None;
        }
        let b = c.bank as usize;
        loop {
            let mut prior = NONE;
            let mut id = self.head[b];
            for _ in 0..c.index {
                if id == NONE {
                    break;
                }
                prior = id;
                id = self.nodes[id as usize].next;
            }
            if id == NONE {
                c.finished = true;
                return None;
            }
            c.index += 1;
            let node = &mut self.nodes[id as usize];
            node.seconds -= c.delta;
            if node.seconds <= 0. {
                let next = node.next;
                let tag = node.tag;
                node.live = false;
                if prior == NONE {
                    self.head[b] = next
                } else {
                    self.nodes[prior as usize].next = next
                }
                if self.tail[b] == id {
                    self.tail[b] = prior
                }
                self.live -= 1;
                return Some(tag);
            }
        }
    }
}
