#![no_std]
#[allow(dead_code)]
#[path="../../../../src/symbol_scene/float_bits.rs"]
mod actual;
#[unsafe(no_mangle)]pub fn wanted_up(value:f64)->f64{actual::up(value)}
#[unsafe(no_mangle)]pub fn wanted_inside(value:f64,inclusive:bool)->bool{actual::inside(value,inclusive)}
#[unsafe(no_mangle)]pub fn wanted_absmax(a:f64,b:f64)->f64{actual::abs_max(a,b)}
#[unsafe(no_mangle)]pub fn wanted_minmax4(v:[f64;4])->[f64;2]{actual::minmax4(v)}
