//! The ordinary ProgressShader's actual two Nt axes and live-array queues.
//! Cancellation resolves a tween before its replacement is appended. A prepare
//! cursor keeps the original cancellation snapshot across caller callbacks.
pub(super) const END_CAP: usize = 8;
const CAP: usize = 1 + 2 * END_CAP;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Reveal,
    Direction,
    Erase,
}
impl Kind {
    fn axis(self) -> u8 {
        if self == Self::Direction { 2 } else { 1 }
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Node {
    pub id: u32,
    pub delay: f64,
    pub time: f64,
    pub kind: Kind,
    pub group: u8,
    axes: u8,
}
impl Node {
    const EMPTY: Self = Self {
        id: 0,
        delay: 0.,
        time: 0.,
        kind: Kind::Reveal,
        group: 0,
        axes: 0,
    };
}
#[derive(Clone, Copy, Debug)]
struct Queue {
    ids: [u32; CAP],
    len: u8,
}
impl Queue {
    const EMPTY: Self = Self {
        ids: [0; CAP],
        len: 0,
    };
    fn at(&self, index: usize) -> Option<u32> {
        (index < usize::from(self.len)).then(|| self.ids[index])
    }
    fn push(&mut self, id: u32) -> Result<(), ()> {
        let n = usize::from(self.len);
        if n == CAP {
            return Err(());
        }
        self.ids[n] = id;
        self.len += 1;
        Ok(())
    }
    fn remove(&mut self, id: u32) {
        let n = usize::from(self.len);
        if let Some(at) = self.ids[..n].iter().position(|&v| v == id) {
            self.ids.copy_within(at + 1..n, at);
            self.len -= 1;
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Prepare {
    id: u32,
    cancel: [u32; CAP],
    len: u8,
    at: u8,
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Shader {
    pub value: [f64; 2],
    pub committed: [f64; 2],
    nodes: [Node; CAP],
    pending: Queue,
    active: Queue,
}
impl Shader {
    pub const EMPTY: Self = Self {
        value: [0., 1.],
        committed: [0., 1.],
        nodes: [Node::EMPTY; CAP],
        pending: Queue::EMPTY,
        active: Queue::EMPTY,
    };
    fn index(&self, id: u32) -> Result<usize, ()> {
        self.nodes
            .iter()
            .position(|n| n.id == id && id != 0)
            .ok_or(())
    }
    pub fn pending_at(&self, index: usize) -> Option<u32> {
        self.pending.at(index)
    }
    pub fn active_at(&self, index: usize) -> Option<u32> {
        self.active.at(index)
    }
    pub fn add(&mut self, id: u32, kind: Kind, group: u8, delay: f64) -> Result<(), ()> {
        if id == 0 || self.nodes.iter().any(|n| n.id == id) {
            return Err(());
        }
        let slot = self.nodes.iter().position(|n| n.id == 0).ok_or(())?;
        self.nodes[slot] = Node {
            id,
            kind,
            group,
            delay,
            time: 0.,
            axes: kind.axis(),
        };
        Ok(())
    }
    pub fn schedule(&mut self, id: u32) -> Result<(), ()> {
        self.pending.push(id)
    }
    pub fn decrement_delay(&mut self, id: u32, dt: f64) -> Result<bool, ()> {
        let n = &mut self.nodes[self.index(id)?];
        n.delay -= dt;
        if n.delay <= 0. {
            n.delay = 0.;
            self.pending.remove(id);
            Ok(true)
        } else {
            Ok(false)
        }
    }
    pub fn prepare(&mut self, id: u32) -> Result<Prepare, ()> {
        let axes = self.nodes[self.index(id)?].axes;
        let mut out = Prepare {
            id,
            cancel: [0; CAP],
            len: 0,
            at: 0,
        };
        // The original first collects ALL now-empty active tweens, before
        // invoking any signals. Its second loop uses that captured list.
        for index in 0..usize::from(self.active.len) {
            let old = self.active.ids[index];
            let slot = self.index(old)?;
            self.nodes[slot].axes &= !axes;
            if self.nodes[slot].axes == 0 {
                out.cancel[usize::from(out.len)] = old;
                out.len += 1;
            }
        }
        Ok(out)
    }
    /// Nt.tween's own future handler removes the old tween before the caller's
    /// joins run. A reentrant prepare may already have removed a captured ID.
    /// Stable, never-reused IDs prevent a newly allocated node being removed.
    pub fn next_cancel(&mut self, p: &mut Prepare) -> Option<Node> {
        while p.at < p.len {
            let id = p.cancel[usize::from(p.at)];
            p.at += 1;
            if let Ok(slot) = self.index(id) {
                let node = self.nodes[slot];
                self.active.remove(id);
                self.nodes[slot] = Node::EMPTY;
                return Some(node);
            }
        }
        None
    }
    pub fn finish_prepare(&mut self, p: Prepare) -> Result<(), ()> {
        let slot = self.index(p.id)?;
        self.nodes[slot].time = 0.;
        self.active.push(p.id)
    }
    pub fn step(&mut self, id: u32, dt: f64, reveal: f64, erase: f64) -> Result<Option<Node>, ()> {
        let slot = self.index(id)?;
        let n = &mut self.nodes[slot];
        n.time += dt;
        let duration = match n.kind {
            Kind::Reveal => reveal,
            Kind::Erase => erase,
            Kind::Direction => 0.,
        };
        let t = if duration <= 0. {
            1.
        } else {
            (n.time / duration).clamp(0., 1.)
        };
        if n.axes & 1 != 0 {
            self.value[0] = if n.kind == Kind::Reveal {
                0. * (1. - t) + 1. * t
            } else {
                1. * (1. - t) + 0. * t
            };
        }
        if n.axes & 2 != 0 {
            self.value[1] = -1.;
        }
        if t >= 1. {
            let node = *n;
            self.active.remove(id);
            self.nodes[slot] = Node::EMPTY;
            Ok(Some(node))
        } else {
            Ok(None)
        }
    }
}
