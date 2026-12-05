use std::{hint::black_box,time::Instant};
const N:usize=466*466;
fn buf()->Box<[u16;N]>{let mut p:Box<[u16;N]>=vec![0;N].into_boxed_slice().try_into().unwrap();for(i,p)in p.iter_mut().enumerate(){*p=(i as u32).wrapping_mul(3515245).wrapping_add(12345)as u16}p}
fn main(){
 let data=include_bytes!("../../../outputs/wanted-round/assets/wanted-assets.bin");
 let mut a=current::app::App::new(17);a.game.mode=current::game::Mode::Duel;a.game.phase=current::game::Phase::Summary;a.game.round_win=132300;
 let mut b=prior::app::App::new(17);b.game.mode=prior::game::Mode::Duel;b.game.phase=prior::game::Phase::Summary;b.game.round_win=132300;
 let(mut actual,mut expected)=(buf(),buf());
 // Exact frozen-production whole-frame comparison before any timing claim.
 for kind in 0..4{for age in [0,1,25,125,249,250,251,499,500,501,750,2250]{
  match kind{0=>{a.result_transition=current::feature_result::Transition::Idle;b.result_transition=prior::feature_result::Transition::Idle},1=>{a.result_transition=current::feature_result::Transition::Exiting{since:0};b.result_transition=prior::feature_result::Transition::Exiting{since:0}},_=>{a.result_transition=current::feature_result::Transition::Restoring{since:0};b.result_transition=prior::feature_result::Transition::Restoring{since:0}}}
  if kind>=2{a.game.mode=current::game::Mode::Base;b.game.mode=prior::game::Mode::Base;a.game.phase=current::game::Phase::Ready;b.game.phase=prior::game::Phase::Ready;}else{a.game.mode=current::game::Mode::Duel;b.game.mode=prior::game::Mode::Duel;a.game.phase=current::game::Phase::Summary;b.game.phase=prior::game::Phase::Summary;}
  current::render::Canvas{pixels:&mut actual,data,sprites:None}.draw(&a,age);prior::render::Canvas{pixels:&mut expected,data,sprites:None}.draw(&b,age);assert_eq!(actual,expected,"frozen kind{kind} age{age}");
 }}
 println!("frozen_whole_frames_matched=48");
 for stage in 0..5{
  a.game.mode=current::game::Mode::Duel;b.game.mode=prior::game::Mode::Duel;a.game.phase=current::game::Phase::Summary;b.game.phase=prior::game::Phase::Summary;
  a.result_transition=current::feature_result::Transition::Exiting{since:0};b.result_transition=prior::feature_result::Transition::Exiting{since:0};
  if stage==3{a.result_transition=current::feature_result::Transition::Idle;b.result_transition=prior::feature_result::Transition::Idle;}
  if stage==4{a.game.mode=current::game::Mode::Base;b.game.mode=prior::game::Mode::Base;a.game.phase=current::game::Phase::Ready;b.game.phase=prior::game::Phase::Ready;a.result_transition=current::feature_result::Transition::Restoring{since:0};b.result_transition=prior::feature_result::Transition::Restoring{since:0};}
  let ages:[u32;8]=if stage==3{[1,25,50,75,100,125,200,249]}else{[1,75,125,200,250,333,400,499]};let n=if stage>=2{32}else{160};let mut times=[0u128;2];let template=buf();let mut batches:[Vec<u128>;2]=[vec![],vec![]];
  // Alternate order across batches; fixed clocks, unchanged source artwork.
  for batch in 0..8{for idx in 0..2{let which=(batch+idx)%2;let mut sample=0u128;for i in 0..n{if stage==0{if which==0{actual.copy_from_slice(&template[..])}else{expected.copy_from_slice(&template[..])}}let start=Instant::now();let age=black_box(ages[(i+batch)%8]);if which==0{
    let mut c=current::render::Canvas{pixels: black_box(&mut actual),data,sprites:None};if stage==0{c.finish_scene_transition(black_box(&a),age,||{})}else if stage==1{c.draw_feature_result_update(black_box(&a),age+250,current::feature_result::Update::Numbers,||{})}else{c.draw(black_box(&a),age)}
   }else{let mut c=prior::render::Canvas{pixels:black_box(&mut expected),data,sprites:None};if stage==0{c.finish_scene_transition(black_box(&b),age,||{})}else if stage==1{c.draw_feature_result_update(black_box(&b),age+250,prior::feature_result::Update::Numbers,||{})}else{c.draw(black_box(&b),age)}}black_box(actual[100000]);black_box(expected[100000]);sample+=start.elapsed().as_nanos();}times[which]+=sample;batches[which].push(sample);}}
  println!("stage={stage} current_ns={} prior_ns={} iterations={} ratio={:.4}",times[0],times[1],8*n,times[0]as f64/times[1]as f64);println!("batches stage{stage} current={:?} prior={:?}",batches[0],batches[1]);
 }
}
