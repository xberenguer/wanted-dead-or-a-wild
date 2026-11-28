#![no_std]
use core::mem::{MaybeUninit,size_of,align_of};
use wanted_round::{reel_vs::native::Award, text_presentation::{layer::Layer,resources::{Money,matrix::Affine}},win_run::Run,win_sequence::{Context,Mode,TextVariant}};
#[unsafe(no_mangle)]pub fn wanted_layer_bytes()->usize{size_of::<Layer<32,64>>()}
#[unsafe(no_mangle)]pub fn wanted_layer_alignment()->usize{align_of::<Layer<32,64>>()}
#[unsafe(no_mangle)]pub fn wanted_run_bytes()->usize{size_of::<Run>()}
#[unsafe(no_mangle)]pub fn wanted_award_bytes()->usize{size_of::<Award>()}
#[unsafe(no_mangle)]pub fn wanted_layer_initialize(p:&mut MaybeUninit<Layer<32,64>>)->bool{Layer::initialize(p).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_layer_registration(l:&mut Layer<32,64>,dt:f64)->bool{
 if l.begin_registration_update(TextVariant::BaseManual,dt).is_err(){return false}
 l.next_registration_event(Affine::IDENTITY,Money{decimal_digits:2,decimal_separator:Some("."),thousand_separator:None},|_|None).is_ok()
}
#[unsafe(no_mangle)]pub fn wanted_run_admit(a:&Award)->bool{Run::ordinary(77,*a,Context{mode:Mode::Base,turbo:false,super_turbo:false,any_win_multipliers:false}).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_run_next(r:&mut Run)->bool{r.next_step().is_ok()}
