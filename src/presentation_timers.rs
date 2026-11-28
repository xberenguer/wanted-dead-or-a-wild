//! Bounded source Component.after queue. Caller-resumable callbacks preserve
//! original live-array index semantics, including remove/skip and append.
const DEFAULT_BANKS: usize = 11;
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
    generation: u32,
    fired: bool,
    next: u16,
    live: bool,
}
impl Node {
    const EMPTY: Self = Self {
        seconds: 0.,
        tag: 0,
        generation: 0,
        fired: false,
        next: NONE,
        live: false,
    };
}
#[derive(Clone, Copy, Debug)]
pub struct Cursor<const BANKS: usize = DEFAULT_BANKS> {
    bank: u8,
    delta: f64,
    index: usize,
    finished: bool,
    pending: Option<(u16, u32)>,
}
impl<const BANKS: usize> Cursor<BANKS> {
    pub fn new(bank: u8, delta: f64) -> Result<Self, Error> {
        if BANKS == 0 || BANKS > 256 || bank as usize >= BANKS {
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
            pending: None,
        })
    }
}
#[derive(Clone, Debug)]
pub struct TimerPool<const N: usize, const BANKS: usize = DEFAULT_BANKS> {
    nodes: [Node; N],
    head: [u16; BANKS],
    tail: [u16; BANKS],
    live: usize,
}
impl<const N: usize, const BANKS: usize> Default for TimerPool<N, BANKS> {
    fn default() -> Self {
        Self::new()
    }
}
impl<const N: usize, const BANKS: usize> TimerPool<N, BANKS> {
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
    /// Source scheduled-array length, including an expired callback currently
    /// suspended before its post-callback removal.
    pub fn live_bank(&self, bank: u8) -> Result<usize, Error> {
        if BANKS == 0 || BANKS > 256 || bank as usize >= BANKS {
            return Err(Error::Bank);
        }
        let mut count = 0;
        let mut id = self.head[bank as usize];
        while id != NONE {
            count += 1;
            id = self.nodes[id as usize].next
        }
        Ok(count)
    }
    pub fn schedule(&mut self, bank: u8, seconds: f64, tag: u32) -> Result<(), Error> {
        if BANKS == 0 || BANKS > 256 || bank as usize >= BANKS {
            return Err(Error::Bank);
        }
        if !seconds.is_finite() || seconds < 0. {
            return Err(Error::Delay);
        }
        self.schedule_source(bank, seconds, tag)
    }
    /// Literal Component.after input. NaN/infinite timers remain scheduled;
    /// negative timers expire on the next update, as in the original client.
    /// Prefer schedule for callers whose input domain must be validated.
    pub fn schedule_source(&mut self, bank: u8, seconds: f64, tag: u32) -> Result<(), Error> {
        if BANKS == 0 || BANKS > 256 || bank as usize >= BANKS {
            return Err(Error::Bank);
        }
        if N > u16::MAX as usize {
            return Err(Error::Capacity);
        }
        let id = self
            .nodes
            .iter()
            .position(|n| !n.live)
            .ok_or(Error::Capacity)? as u16;
        let generation = self.nodes[id as usize]
            .generation
            .checked_add(1)
            .ok_or(Error::Capacity)?;
        self.nodes[id as usize] = Node {
            seconds,
            tag,
            generation,
            fired: false,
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
    fn remove(&mut self, bank: usize, id: u16, generation: u32) {
        if !self.nodes[id as usize].live || self.nodes[id as usize].generation != generation {
            return;
        }
        let mut prior = NONE;
        let mut current = self.head[bank];
        while current != NONE && current != id {
            prior = current;
            current = self.nodes[current as usize].next
        }
        if current == NONE {
            return;
        }
        let next = self.nodes[id as usize].next;
        if prior == NONE {
            self.head[bank] = next
        } else {
            self.nodes[prior as usize].next = next
        }
        if self.tail[bank] == id {
            self.tail[bank] = prior
        }
        self.nodes[id as usize].live = false;
        self.live -= 1;
    }
    /// Callback runs while the timer is still in its source array. The next
    /// call resumes its post-callback removal, by object identity. A nested
    /// cursor may already have removed it and reused its slot; generations
    /// prevent deleting that replacement. Fired promises are one-shot.
    /// Drain each cursor fully, including after its last callback.
    pub fn next_expired(&mut self, c: &mut Cursor<BANKS>) -> Option<u32> {
        if c.finished {
            return None;
        }
        let bank = c.bank as usize;
        if let Some((id, generation)) = c.pending.take() {
            self.remove(bank, id, generation)
        }
        loop {
            let mut id = self.head[bank];
            for _ in 0..c.index {
                if id == NONE {
                    break;
                }
                id = self.nodes[id as usize].next
            }
            if id == NONE {
                c.finished = true;
                return None;
            }
            c.index += 1;
            let node = &mut self.nodes[id as usize];
            node.seconds -= c.delta;
            if node.seconds <= 0. {
                let generation = node.generation;
                let tag = node.tag;
                if node.fired {
                    self.remove(bank, id, generation)
                } else {
                    node.fired = true;
                    c.pending = Some((id, generation));
                    return Some(tag);
                }
            }
        }
    }
}
