#![no_std]
use core::mem::{size_of,MaybeUninit};
use wanted_round::{win_key::Key,text_presentation::{keyed::KeyedLayer,Input,resources::{matrix::Affine,Money}},win_sequence::TextVariant,win_run::Win};
type Layer=KeyedLayer<32,64,64,192>;
#[unsafe(no_mangle)]pub fn wanted_keyed_layer_bytes()->usize{size_of::<Layer>()}
#[unsafe(no_mangle)]pub fn wanted_keyed_layer_init(storage:&mut MaybeUninit<Layer>)->bool{Layer::initialize(storage).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_native_win_key(win:&Win)->bool{win.presentation_key::<192>(None,Some(&[])).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_keyed_layer_start(layer:&mut Layer,key:&Key<192>,input:Input)->bool{layer.start(TextVariant::BaseManual,key,input,[0.;3]).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_keyed_layer_next(layer:&mut Layer)->bool{layer.next_owner_event(Affine::IDENTITY,Money{decimal_digits:2,decimal_separator:Some("."),thousand_separator:None},Some).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_keyed_layer_end(layer:&mut Layer,key:&Key<192>)->bool{layer.end_key(TextVariant::BaseManual,key).is_ok()}
