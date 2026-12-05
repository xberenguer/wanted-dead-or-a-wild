//! Original named tile definitions bound to the native projected frame pack.
//! Server IDs/flags are not inferred. Actual static materials and drawing-scene
//! element identities stay with their owners; Spine is explicitly separate.
use crate::{
    symbol_animation::{Bank, Binding, Definition, Name, Style},
    tile_animation::{Animation, Tile},
};
mod generated;
pub mod instances;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolved {
    Tile(Name),
    Spine(u8),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Texture {
    Regular { symbol: u8, index: u16 },
    Sticky { index: u16 },
}
pub fn resolve(name: &str) -> Option<Resolved> {
    if let Some(i) = generated::BINDINGS
        .iter()
        .position(|b| label(b.name) == Some(name))
    {
        return Some(Resolved::Tile(Name(i as u16)));
    }
    generated::SPINES
        .iter()
        .position(|&s| s == name)
        .map(|i| Resolved::Spine(i as u8))
}
pub fn label(name: Name) -> Option<&'static str> {
    generated::LABELS.get(name.0 as usize).copied()
}
pub fn native(symbol: u8) -> Option<Name> {
    if symbol < 16 {
        Some(Name(u16::from(symbol)))
    } else {
        None
    }
}
pub fn spine_name(index: u8) -> Option<&'static str> {
    generated::SPINES.get(index as usize).copied()
}
pub fn texture(tile: Tile) -> Option<Texture> {
    for &(_, base, count, symbol) in generated::RANGES {
        if tile.0 >= base && tile.0 < base + u32::from(count) {
            let index = (tile.0 - base) as u16;
            return Some(match symbol {
                Some(symbol) => Texture::Regular { symbol, index },
                None => Texture::Sticky { index },
            });
        }
    }
    None
}
pub fn atlas(tile: Tile) -> Option<(&'static str, u16)> {
    for &(name, base, count, _) in generated::RANGES {
        if tile.0 >= base && tile.0 < base + u32::from(count) {
            return Some((name, (tile.0 - base) as u16));
        }
    }
    None
}
/// Per-catalog descriptor objects remain mutable and distinct; aliases share
/// only the actual atlas frame sequence, as in getAnimations.
pub struct Catalog {
    definitions: [Definition; 22],
    clips: [Animation<'static>; 22],
}
impl Catalog {
    pub fn initialize(storage: &mut core::mem::MaybeUninit<Self>) -> &mut Self {
        let p = storage.as_mut_ptr();
        unsafe {
            for i in 0..22 {
                core::ptr::addr_of_mut!((*p).definitions)
                    .cast::<Definition>()
                    .add(i)
                    .write(generated::DEFINITIONS[i]);
                core::ptr::addr_of_mut!((*p).clips)
                    .cast::<Animation<'static>>()
                    .add(i)
                    .write(generated::CLIPS[i]);
            }
            &mut *p
        }
    }
    /// Restore the immutable captured prototype without a whole-catalog stack
    /// temporary. Per-object changes are retained by instances::Catalogs.
    pub fn reset(&mut self) {
        for i in 0..22 {
            self.definitions[i] = generated::DEFINITIONS[i];
            self.clips[i] = generated::CLIPS[i];
        }
    }
    pub fn bank(&mut self) -> Bank<'_, 'static> {
        Bank {
            bindings: &generated::BINDINGS,
            definitions: &mut self.definitions,
            clips: &mut self.clips,
            styles: &generated::STYLES,
        }
    }
}
