#![no_std]
#[unsafe(no_mangle)]
pub fn wanted_composed_rgba8(destination:[u8;4],taps:[[u8;4];4],uv:[f32;2])->[u8;4]{
 let mut at=0;
 wanted_round::symbol_scene::gpu_profile::sampling::linear_over_rgba8(destination,[4,4],uv,|_,_|{let pixel=taps[at];at+=1;Ok::<_,()>(pixel)}).unwrap_or([0;4])
}
