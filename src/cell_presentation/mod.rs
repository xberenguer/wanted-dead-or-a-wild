//! Both original per-cell body families share one typed Kc.start controller.
//! No fake animation names are assigned to tweens and no effect clock is added.
use crate::{
    animation_presentation as a,
    presentation_instances::Win,
    renderer_admission::{Kind, Registration},
    symbol_animation::{Name, Symbol},
    tween_presentation as t,
};
use core::mem::MaybeUninit;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Animation(a::Cell),
    Tween(t::Cell),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Animation(a::Scope),
    Tween(t::Scope),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callback {
    Animation(a::Callback),
    Tween(t::Cell),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Animation(a::Error),
    Tween(t::Error),
}
impl From<a::Error> for Error {
    fn from(e: a::Error) -> Self {
        Self::Animation(e)
    }
}
impl From<t::Error> for Error {
    fn from(e: t::Error) -> Self {
        Self::Tween(e)
    }
}
/// Native BLANK is not in the original named animation catalog. This opaque
/// missing request must take the actual missing-animation path, never a card.
pub const MISSING_BLANK: Name = Name(u16::MAX);
pub fn animation_config(r: Registration) -> Result<a::Config, Error> {
    let Kind::Animation { symbol, profile } = r.spec().kind else {
        return Err(Error::Input);
    };
    if symbol >= 17 || profile > 3 {
        return Err(Error::Input);
    }
    Ok(a::Config {
        duration: if profile == 3 {
            a::Duration::Seconds(0.8)
        } else {
            a::Duration::Undefined
        },
        name: if symbol == 16 {
            MISSING_BLANK
        } else {
            Name(symbol.into())
        },
        bring_to_front: true,
    })
}
pub fn instance_config(r: Registration) -> Result<crate::presentation_instances::Config, Error> {
    let duration = if matches!(r.spec().kind, Kind::Animation { .. }) {
        animation_config(r)?.duration
    } else {
        match crate::symbol_tween::registration(r)
            .map_err(|_| Error::Input)?
            .duration
        {
            crate::symbol_tween::Duration::Undefined => a::Duration::Undefined,
            crate::symbol_tween::Duration::Null => a::Duration::Null,
            crate::symbol_tween::Duration::Seconds(v) => a::Duration::Seconds(v),
        }
    };
    Ok(crate::presentation_instances::Config {
        duration: match duration {
            a::Duration::Seconds(v) => Some(v),
            _ => None,
        },
        has_end_duration: !matches!(r.spec().kind, Kind::Animation { .. }),
        indefinite: false,
    })
}
#[derive(Clone, Copy, Debug)]
pub enum Event {
    Activate {
        cell: Cell,
        symbol: Symbol,
        front: bool,
    },
    Deactivate {
        cell: Cell,
        symbol: Symbol,
        front: bool,
    },
    Play {
        cell: Cell,
        symbol: Symbol,
        name: Name,
        delay: f64,
    },
    ResolveTarget {
        cell: Cell,
        symbol: Symbol,
        target: u8,
    },
    Tween {
        cell: Cell,
        target: t::Target,
        batch: crate::symbol_tween::Batch,
    },
    Subscribe(Cell),
    Schedule {
        callback: Callback,
        reg: u8,
        seconds: f64,
    },
    Publish {
        cell: Cell,
        win: Win,
        position: u8,
    },
    Returned {
        cell: Cell,
        ready: bool,
    },
    Complete(Cell),
}
pub struct Bodies<const A: usize, const T: usize, const C: usize> {
    pub animations: a::Presentations<A, C>,
    pub tweens: t::Presentations<T, C>,
}
impl<const A: usize, const T: usize, const C: usize> Bodies<A, T, C> {
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        let p = storage.as_mut_ptr();
        unsafe {
            a::Presentations::initialize(
                &mut *core::ptr::addr_of_mut!((*p).animations)
                    .cast::<MaybeUninit<a::Presentations<A, C>>>(),
            )?;
            t::Presentations::initialize(
                &mut *core::ptr::addr_of_mut!((*p).tweens)
                    .cast::<MaybeUninit<t::Presentations<T, C>>>(),
            )?;
            Ok(&mut *p)
        }
    }
    pub fn begin_present(
        &mut self,
        o: &mut impl a::InstanceStore,
        h: crate::presentation_instances::Handle,
        r: Registration,
        w: Win,
        s: Symbol,
        p: u8,
        d: f64,
        publish: bool,
    ) -> Result<(Cell, Scope), Error> {
        if matches!(r.spec().kind, Kind::Animation { .. }) {
            let (c, f) =
                self.animations
                    .begin_present(o, h, s, p, d, animation_config(r)?, publish)?;
            Ok((Cell::Animation(c), Scope::Animation(f)))
        } else {
            let (c, f) = self.tweens.begin_present(o, h, r, w, s, p, d, publish)?;
            Ok((Cell::Tween(c), Scope::Tween(f)))
        }
    }
    pub fn begin_observe(&mut self, c: Cell) -> Result<Scope, Error> {
        Ok(match c {
            Cell::Animation(c) => Scope::Animation(self.animations.begin_observe(c)?),
            Cell::Tween(c) => Scope::Tween(self.tweens.begin_observe(c)?),
        })
    }
    pub fn begin_timer(&mut self, c: Callback) -> Result<Option<Scope>, Error> {
        Ok(match c {
            Callback::Animation(c) => self.animations.begin_timer(c)?.map(Scope::Animation),
            Callback::Tween(c) => self.tweens.begin_timer(c)?.map(Scope::Tween),
        })
    }
    pub fn begin_tween_done(&mut self, c: Cell) -> Result<Option<Scope>, Error> {
        let Cell::Tween(c) = c else {
            return Err(Error::Input);
        };
        Ok(self.tweens.begin_tween_done(c)?.map(Scope::Tween))
    }
    pub fn begin_animation_done(&mut self, c: Cell) -> Result<Option<Scope>, Error> {
        let Cell::Animation(c) = c else {
            return Err(Error::Input);
        };
        Ok(self.animations.begin_symbol_done(c)?.map(Scope::Animation))
    }
    pub fn target_result(&mut self, c: Cell, target: Option<t::Target>) -> Result<(), Error> {
        let Cell::Tween(c) = c else {
            return Err(Error::Input);
        };
        Ok(self.tweens.target_result(c, target)?)
    }
    pub fn play_return(&mut self, c: Cell, p: t::Playback) -> Result<(), Error> {
        let Cell::Tween(c) = c else {
            return Err(Error::Input);
        };
        Ok(self.tweens.play_return(c, p)?)
    }
    pub fn animation_result(
        &mut self,
        s: Scope,
        d: Option<f64>,
        looping: bool,
    ) -> Result<(), Error> {
        let Scope::Animation(s) = s else {
            return Err(Error::Input);
        };
        Ok(self.animations.play_result(s, d, looping)?)
    }
    pub fn release(&mut self, c: Cell, o: &mut impl a::InstanceStore) -> Result<(), Error> {
        match c {
            Cell::Animation(c) => self.animations.release(c)?,
            Cell::Tween(c) => self.tweens.release(c, o)?,
        }
        Ok(())
    }
    pub fn next_event(
        &mut self,
        s: Scope,
        o: &mut impl a::InstanceStore,
    ) -> Result<Option<Event>, Error> {
        Ok(match s {
            Scope::Animation(s) => self.animations.next_event(s, o)?.map(|e| match e {
                a::Event::Activate {
                    cell,
                    symbol,
                    front,
                } => Event::Activate {
                    cell: Cell::Animation(cell),
                    symbol,
                    front,
                },
                a::Event::Deactivate {
                    cell,
                    symbol,
                    front,
                } => Event::Deactivate {
                    cell: Cell::Animation(cell),
                    symbol,
                    front,
                },
                a::Event::Play {
                    cell,
                    symbol,
                    name,
                    delay,
                } => Event::Play {
                    cell: Cell::Animation(cell),
                    symbol,
                    name,
                    delay,
                },
                a::Event::Schedule {
                    callback,
                    reg,
                    seconds,
                } => Event::Schedule {
                    callback: Callback::Animation(callback),
                    reg,
                    seconds,
                },
                a::Event::Publish {
                    cell,
                    win,
                    position,
                } => Event::Publish {
                    cell: Cell::Animation(cell),
                    win,
                    position,
                },
                a::Event::Returned(c) => Event::Returned {
                    cell: Cell::Animation(c),
                    ready: self.animations.view(c).unwrap().resolved,
                },
                a::Event::Complete(c) => Event::Complete(Cell::Animation(c)),
            }),
            Scope::Tween(s) => self.tweens.next_event(s, o)?.map(|e| match e {
                t::Event::Activate {
                    cell,
                    symbol,
                    front,
                } => Event::Activate {
                    cell: Cell::Tween(cell),
                    symbol,
                    front,
                },
                t::Event::Deactivate {
                    cell,
                    symbol,
                    front,
                } => Event::Deactivate {
                    cell: Cell::Tween(cell),
                    symbol,
                    front,
                },
                t::Event::ResolveTarget {
                    cell,
                    symbol,
                    target,
                } => Event::ResolveTarget {
                    cell: Cell::Tween(cell),
                    symbol,
                    target,
                },
                t::Event::Tween {
                    cell,
                    target,
                    batch,
                } => Event::Tween {
                    cell: Cell::Tween(cell),
                    target,
                    batch,
                },
                t::Event::Subscribe(c) => Event::Subscribe(Cell::Tween(c)),
                t::Event::Schedule {
                    cell,
                    registration,
                    seconds,
                } => Event::Schedule {
                    callback: Callback::Tween(cell),
                    reg: registration,
                    seconds,
                },
                t::Event::Publish {
                    cell,
                    win,
                    position,
                } => Event::Publish {
                    cell: Cell::Tween(cell),
                    win,
                    position,
                },
                t::Event::Returned { cell, ready } => Event::Returned {
                    cell: Cell::Tween(cell),
                    ready,
                },
                t::Event::Complete(c) => Event::Complete(Cell::Tween(c)),
            }),
        })
    }
}
