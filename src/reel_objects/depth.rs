pub use super::identity::Handle;

pub const MIN_DEPTH_PRECISION: f64 = 15259021896696422e-21;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Identity,
    AlreadyCreated,
    Cell,
    Input,
    Capacity,
    Projection,
    Sequence,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub width: u8,
    pub height: u8,
    pub column: u8,
    pub row: u8,
}
impl Cell {
    fn valid(self) -> bool {
        self.width > 0 && self.height > 0 && self.column < self.width && self.row < self.height
    }
    pub fn wanted_z(self, symbol_z: f64) -> Result<f64, Error> {
        if !self.valid() {
            return Err(Error::Cell);
        }
        if !symbol_z.is_finite() {
            return Err(Error::Input);
        }
        Ok(f64::from(
            u16::from(self.width) * u16::from(self.height)
                - 1
                - (u16::from(self.row) * u16::from(self.width) + u16::from(self.column)),
        ) * MIN_DEPTH_PRECISION
            + symbol_z)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
    StartBeforeMargins,
    Start,
    Spin,
    Stopping,
    Bounce,
    BounceComplete,
    EndAtStop,
    EndReel,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub resting_z: f64,
    pub visible: bool,
    pub attached: bool,
    pub layer: i32,
    pub cell: Option<Cell>,
    pub emission: u64,
}
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// Actual caller-supplied object identity/initial fields. No ID is allocated.
    Create {
        object: Handle,
        x: f64,
        y: f64,
        z: f64,
        resting_z: f64,
        visible: bool,
        layer: i32,
    },
    Attach {
        object: Handle,
    },
    Detach {
        object: Handle,
    },
    Position {
        object: Handle,
        x: f64,
        y: f64,
    },
    Visibility {
        object: Handle,
        visible: bool,
    },
    /// rr.reset's initial setPosition(0,0,0). Resting remains unchanged until
    /// the later explicit assignment, so intervening source callbacks can run.
    ResetPose {
        object: Handle,
    },
    ResetResting {
        object: Handle,
    },
    /// Deque membership changed; this never invents a Z normalization.
    Reindex {
        object: Handle,
        cell: Cell,
    },
    Movement {
        object: Handle,
        operation: Movement,
        cell: Cell,
        x: f64,
        y: f64,
        visible: bool,
        symbol_z: f64,
    },
    /// Apply at the literal sortGrid Z/rest write, after its eager callbacks.
    GridSortWrite {
        object: Handle,
        cell: Cell,
        offset: f64,
        symbol_z: f64,
    },
    /// Explicit source stop-sort marker. It writes no depth; actual reparent
    /// chronology is supplied through Detach/Attach around the eager update.
    SortReel {
        object: Handle,
    },
    /// Source activation's Z write after optional reparent/eager callbacks.
    BringFrontWrite {
        object: Handle,
        offset: f64,
    },
    /// Other exact source callback write; no reference activity is inferred.
    ZWrite {
        object: Handle,
        z: f64,
    },
    /// Literal caller-observed restingZ setter, independently of pose writes.
    RestingWrite {
        object: Handle,
        z: f64,
    },
}
/// Source camera view-projection coefficients used by the alpha depth sorter.
/// The caller supplies its actual matrix; no FOV/viewport is fabricated here.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub numerator: [f64; 4],
    pub denominator: [f64; 4],
    pub reverse_depth: bool,
}
impl Camera {
    pub fn depth(self, p: [f64; 3]) -> Result<f64, Error> {
        if self
            .numerator
            .into_iter()
            .chain(self.denominator)
            .chain(p)
            .any(|x| !x.is_finite())
        {
            return Err(Error::Input);
        }
        let r = p[0] * self.numerator[0]
            + p[1] * self.numerator[1]
            + p[2] * self.numerator[2]
            + self.numerator[3];
        let l = p[0] * self.denominator[0]
            + p[1] * self.denominator[1]
            + p[2] * self.denominator[2]
            + self.denominator[3];
        let d = if l > 0. { r / l } else { -r / l };
        if d.is_finite() {
            Ok(d)
        } else {
            Err(Error::Projection)
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Parent {
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
    pub z_axis: [f64; 3],
    pub translation: [f64; 3],
}
impl Parent {
    pub const IDENTITY: Self = Self {
        x_axis: [1., 0., 0.],
        y_axis: [0., 1., 0.],
        z_axis: [0., 0., 1.],
        translation: [0.; 3],
    };
    fn world(self, s: State) -> Result<[f64; 3], Error> {
        if self
            .x_axis
            .into_iter()
            .chain(self.y_axis)
            .chain(self.z_axis)
            .chain(self.translation)
            .any(|x| !x.is_finite())
        {
            return Err(Error::Input);
        }
        Ok(core::array::from_fn(|i| {
            s.x * self.x_axis[i] + s.y * self.y_axis[i] + s.z * self.z_axis[i] + self.translation[i]
        }))
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Draw {
    pub object: Handle,
    pub layer: i32,
    pub world: [f64; 3],
    pub depth: f64,
    pub emission: u64,
}
impl Draw {
    pub const fn scratch(object: Handle) -> Self {
        Self {
            object,
            layer: 0,
            world: [0.; 3],
            depth: 0.,
            emission: 0,
        }
    }
}

/// Bounded one-scene/original-tile ledger. It owns no strip contents, physics,
/// pools, animation futures, pixels or clocks. All identities/events are inputs.
pub struct Ledger<const N: usize> {
    objects: [Option<State>; N],
    emission: u64,
}
impl<const N: usize> Default for Ledger<N> {
    fn default() -> Self {
        Self::new()
    }
}
impl<const N: usize> Ledger<N> {
    pub const fn new() -> Self {
        Self {
            objects: [None; N],
            emission: 0,
        }
    }
    pub const fn arena_layout() -> core::alloc::Layout {
        core::alloc::Layout::new::<Self>()
    }
    pub fn initialize(storage: &mut core::mem::MaybeUninit<Self>) -> &mut Self {
        let p = storage.as_mut_ptr();
        unsafe {
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).objects)
                    .cast::<Option<State>>()
                    .add(i)
                    .write(None)
            }
            core::ptr::addr_of_mut!((*p).emission).write(0);
            &mut *p
        }
    }
    fn index(h: Handle) -> usize {
        usize::from(h.key()) - 1
    }
    pub fn state(&self, h: Handle) -> Result<State, Error> {
        self.objects
            .get(Self::index(h))
            .copied()
            .flatten()
            .ok_or(Error::Identity)
    }
    fn state_mut(&mut self, h: Handle) -> Result<&mut State, Error> {
        self.objects
            .get_mut(Self::index(h))
            .and_then(Option::as_mut)
            .ok_or(Error::Identity)
    }
    pub fn apply(&mut self, e: Event) -> Result<(), Error> {
        match e {
            Event::Create {
                object,
                x,
                y,
                z,
                resting_z,
                visible,
                layer,
            } => {
                if [x, y, z, resting_z].iter().any(|v| !v.is_finite()) {
                    return Err(Error::Input);
                }
                let s = self
                    .objects
                    .get_mut(Self::index(object))
                    .ok_or(Error::Capacity)?;
                if s.is_some() {
                    return Err(Error::AlreadyCreated);
                }
                *s = Some(State {
                    x,
                    y,
                    z,
                    resting_z,
                    visible,
                    attached: false,
                    layer,
                    cell: None,
                    emission: 0,
                });
            }
            Event::Attach { object } => {
                self.state(object)?;
                self.emission = self.emission.checked_add(1).ok_or(Error::Sequence)?;
                let n = self.emission;
                let s = self.state_mut(object)?;
                s.attached = true;
                s.emission = n;
            }
            Event::Detach { object } => self.state_mut(object)?.attached = false,
            Event::Position { object, x, y } => {
                if !x.is_finite() || !y.is_finite() {
                    return Err(Error::Input);
                }
                let s = self.state_mut(object)?;
                s.x = x;
                s.y = y;
            }
            Event::Visibility { object, visible } => self.state_mut(object)?.visible = visible,
            Event::ResetPose { object } => {
                let s = self.state_mut(object)?;
                s.x = 0.;
                s.y = 0.;
                s.z = 0.;
            }
            Event::ResetResting { object } => self.state_mut(object)?.resting_z = 0.,
            Event::Reindex { object, cell } => {
                if !cell.valid() {
                    return Err(Error::Cell);
                }
                self.state_mut(object)?.cell = Some(cell);
            }
            Event::Movement {
                object,
                operation: _,
                cell,
                x,
                y,
                visible,
                symbol_z,
            } => {
                if !x.is_finite() || !y.is_finite() {
                    return Err(Error::Input);
                }
                let z = cell.wanted_z(symbol_z)?;
                let s = self.state_mut(object)?;
                s.x = x;
                s.y = y;
                s.z = z;
                s.visible = visible;
                s.cell = Some(cell);
            }
            Event::GridSortWrite {
                object,
                cell,
                offset,
                symbol_z,
            } => {
                if !offset.is_finite() {
                    return Err(Error::Input);
                }
                let z = cell.wanted_z(symbol_z)? + offset;
                if !z.is_finite() {
                    return Err(Error::Input);
                }
                let s = self.state_mut(object)?;
                s.z = z;
                s.resting_z = z;
                s.cell = Some(cell);
            }
            Event::SortReel { object } => {
                self.state(object)?;
            }
            Event::BringFrontWrite { object, offset } => {
                if !offset.is_finite() {
                    return Err(Error::Input);
                }
                let z = self.state(object)?.resting_z + offset;
                if !z.is_finite() {
                    return Err(Error::Input);
                }
                self.state_mut(object)?.z = z;
            }
            Event::RestingWrite { object, z } => {
                if !z.is_finite() {
                    return Err(Error::Input);
                }
                self.state_mut(object)?.resting_z = z;
            }
            Event::ZWrite { object, z } => {
                if !z.is_finite() {
                    return Err(Error::Input);
                }
                self.state_mut(object)?.z = z;
            }
        }
        Ok(())
    }
    /// Attached/visible objects only, one scene and one original alpha pass.
    /// Exact ties use reverse emission (source pass-list prepend + stable sort).
    pub fn draw_order(
        &self,
        camera: Camera,
        parent: Parent,
        handles: &[Handle],
        out: &mut [Draw],
    ) -> Result<usize, Error> {
        let mut len = 0;
        for &h in handles {
            let s = self.state(h)?;
            if !s.attached || !s.visible {
                continue;
            }
            if out[..len].iter().any(|d| d.object == h) {
                return Err(Error::Input);
            }
            if len == out.len() {
                return Err(Error::Capacity);
            }
            let world = parent.world(s)?;
            let d = Draw {
                object: h,
                layer: s.layer,
                world,
                depth: camera.depth(world)?,
                emission: s.emission,
            };
            let mut at = len;
            while at > 0 && before(d, out[at - 1], camera.reverse_depth) {
                out[at] = out[at - 1];
                at -= 1;
            }
            out[at] = d;
            len += 1;
        }
        Ok(len)
    }
}
fn before(a: Draw, b: Draw, reverse: bool) -> bool {
    if a.layer != b.layer {
        return a.layer < b.layer;
    }
    if a.depth != b.depth {
        return if reverse {
            a.depth < b.depth
        } else {
            a.depth > b.depth
        };
    }
    a.emission > b.emission
}
