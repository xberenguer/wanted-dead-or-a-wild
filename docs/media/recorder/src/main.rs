//! Same-core host recording. Only real App button events / Game.buy modify play.
//! Standard output is RGB24; all diagnostics use stderr. No device is accessed.
extern crate self as esp_println;
extern crate self as esp_storage;
use std::{env, fs, io::{BufWriter,Write}, path::PathBuf};
use wanted_round::{app::{App,Screen}, game::{Mode,Phase}, render::PIXELS};
#[macro_export] macro_rules! println {($($arg:tt)*)=>{std::eprintln!($($arg)*);};}
mod native_fx;
pub use native_fx::{FlashStorage,FlashStorageError};
#[allow(dead_code,unused_imports)]#[path="../../../../firmware/src/vs_assets.rs"]mod vs_assets;
#[allow(dead_code)]#[path="../../../../firmware/src/win_assets.rs"]mod win_assets;
#[allow(dead_code)]#[path="../../../../firmware/src/reel_effects.rs"]mod reel_effects;
const FPS:u64=30;
fn crc32(pixels:&[u16])->u32{let mut c=u32::MAX;for p in pixels{for b in p.to_le_bytes(){c^=u32::from(b);for _ in 0..8{c=(c>>1)^if c&1!=0{0xedb88320}else{0};}}}!c}
fn arg(args:&[String],key:&str,default:&str)->String{args.windows(2).find(|x|x[0]==key).map(|x|x[1].clone()).unwrap_or_else(||default.into())}
fn number(s:&str)->u64{if let Some(h)=s.strip_prefix("0x"){u64::from_str_radix(h,16).unwrap()}else{s.parse().unwrap()}}
fn main(){
 let args:Vec<_>=env::args().collect();let native_reference=arg(&args,"--native-reference","");assert!(native_reference.len()==64&&native_reference.bytes().all(|c|c.is_ascii_hexdigit()));let scenario=arg(&args,"--scenario","normal");assert!(["normal","duel","train","dead"].contains(&scenario.as_str()));let seed=number(&arg(&args,"--seed","0x20261127"));let start=number(&arg(&args,"--start-frame","72"));let frames=number(&arg(&args,"--frames","360"));assert!(frames>0);let simulate_frames=number(&arg(&args,"--simulate-frames",&(start+frames).to_string())).max(start+frames);let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().unwrap();let trace=PathBuf::from(arg(&args,"--trace","trace.ndjson"));if let Some(p)=trace.parent(){fs::create_dir_all(p).unwrap()}let mut trace=BufWriter::new(fs::File::create(trace).unwrap());
 let mut data=fs::read(root.join("assets/wanted-assets.bin")).unwrap();assert_eq!(data.len(),wanted_round::assets::ASSET_BYTES);data.extend(fs::read(root.join("assets/feature-buy/art.bin")).unwrap());data.extend(fs::read(root.join("assets/feature-intro/duel.bin")).unwrap());assert_eq!(data.len(),wanted_round::feature_intro::RESIDENT_OFFSET+wanted_round::feature_intro::PACK_BYTES);
 let flash=FlashStorage::load(&root.join("assets"),true).unwrap();let mut vs_arena=native_fx::Arena::new(vs_assets::MEMORY_BYTES);let mut vs=vs_assets::open(&flash,vs_arena.data()).unwrap();let mut fx_arena=native_fx::Arena::new(win_assets::MEMORY_BYTES);let mut fx=win_assets::try_open(&flash,fx_arena.data()).unwrap();let mut pixels:Box<[u16;PIXELS]>=vec![0;PIXELS].into_boxed_slice().try_into().unwrap();let mut rgb=vec![0;PIXELS*3];let stdout=std::io::stdout();let mut out=BufWriter::with_capacity(PIXELS*3,stdout.lock());
 let mut app=App::fresh_boot(seed,None);assert_eq!(app.game.credits,0);assert_eq!(app.screen,Screen::Splash);let mut last_now=0;let mut written=0;let mut seen_feature=false;let mut feature_complete=false;
 writeln!(trace,"{{\"type\":\"header\",\"scenario\":\"{}\",\"seed\":{},\"fps\":30,\"capture_start_frame\":{},\"input_frames\":{},\"simulate_frames\":{},\"boot\":\"App::fresh_boot(seed,None)\",\"native_build_sha256\":\"{}\",\"audio\":\"silent output; Game cues drained and logged, no audio mixer\"}}",scenario,seed,start,frames,simulate_frames,native_reference).unwrap();
 for i in 0..simulate_frames{
  let now=(i*1000/FPS)as u32;let mut action=None;let before=app.game.credits;
  if i==0{app.large_button(false,now);assert_eq!(app.screen,Screen::Game);assert_eq!(app.game.credits,0);action=Some("SplashContinueToZeroCreditReels");}
  if i==1{app.large_button(false,now);assert_eq!(app.screen,Screen::Credits);assert_eq!(app.credit_editor.amount_minor(),0);action=Some("OpenFourDigitCredits");}
  if i==2{app.large_button(false,now);assert_eq!(app.credit_editor.amount_minor(),100000);assert_eq!(app.game.credits,0);action=Some("CreditDigitPlusOne");}
  if [5,10,15,20].contains(&i){app.large_button(false,now);action=Some("CreditDigitPlusOne");}
  if [30,35,40,45,50,55].contains(&i){app.small_button(false,now);action=Some("CreditFocusNext");}
  if i==60{app.large_button(false,now);assert_eq!(app.game.credits,500000);assert_eq!(app.game.spins,0);assert_eq!(app.screen,Screen::Game);action=Some("CreditInsert5000");}
  if i==75{assert_eq!(app.game.mode,Mode::Base);assert_eq!(app.game.phase,Phase::Ready);if scenario=="normal"{app.large_button(true,now);action=Some("PhysicalHoldStartInfinite");}else{let mode=match scenario.as_str(){"duel"=>Mode::Duel,"train"=>Mode::Train,"dead"=>Mode::Collect,_=>unreachable!()};let cost=app.game.bet()as u64*mode.price()as u64;assert!(app.game.buy(mode,now));assert_eq!(before-app.game.credits,cost);action=Some("GameBuyAtDisplayedStake");}}
  if i==84&&scenario!="normal"{app.large_button(true,now);action=Some("PhysicalHoldStartInfinite");}
  if let Some(a)=action{writeln!(trace,"{{\"type\":\"action\",\"frame\":{},\"now_ms\":{},\"action\":\"{}\",\"credits_before\":{},\"credits_after_action\":{},\"stake_minor\":{},\"mode\":\"{:?}\"}}",i,now,a,before,app.game.credits,app.game.bet(),app.game.mode).unwrap();}
  app.tick(now);if now.wrapping_sub(last_now)>=25{app.advance_effects(f64::from(now.wrapping_sub(last_now))/1000.).unwrap();last_now=now;}
  let mut cues=Vec::new();while let Some(cue)=app.game.take_cue(){cues.push(format!("\"{cue:?}\""));}assert_eq!(app.game.cue_overflows,0);
  if app.game.mode!=Mode::Base{seen_feature=true}if seen_feature&&app.game.mode==Mode::Base{feature_complete=true}
  let captured=i>=start&&i<start+frames;let mut crc=0;
  if i<start+frames{native_fx::draw_with_sticky(&mut fx,&app,now,&data,&mut pixels,&mut||{});if wanted_round::feature_result::preparing(&app,now){assert!(vs.draw_result_fade(&app.game,now,&mut pixels,wanted_round::feature_result::reel_alpha(now.wrapping_sub(app.game.since)),||0));}else if app.screen==Screen::Game&&app.game.phase!=Phase::Summary{assert!(vs.draw(&app.game,now,&mut pixels));}assert_eq!(vs.errors,0);wanted_round::render::Canvas{pixels:&mut pixels,data:data.as_slice(),sprites:None}.finish_scene_transition(&app,now,||{});}if captured{crc=crc32(pixels.as_slice());for(p,o)in pixels.iter().zip(rgb.chunks_exact_mut(3)){let r=(p>>11)&31;let g=(p>>5)&63;let b=p&31;o.copy_from_slice(&[((r<<3)|(r>>2))as u8,((g<<2)|(g>>4))as u8,((b<<3)|(b>>2))as u8]);}out.write_all(&rgb).unwrap();written+=1;}
  writeln!(trace,"{{\"type\":\"frame\",\"frame\":{},\"now_ms\":{},\"captured\":{},\"rgb565_crc32\":\"{:08x}\",\"screen\":\"{:?}\",\"mode\":\"{:?}\",\"phase\":\"{:?}\",\"phase_since_ms\":{},\"credits_minor\":{},\"stake_minor\":{},\"spins\":{},\"remaining\":{},\"last_win_minor\":{},\"round_win_minor\":{},\"bonus_win_minor\":{},\"sticky_mask\":{},\"auto\":{},\"turbo\":{},\"rng\":{},\"visual_rng\":{},\"grid\":{:?},\"multipliers\":{:?},\"opponents\":{:?},\"duel_count\":{},\"duel_completed\":{},\"duel_progress_us\":{},\"cue_overflows\":{},\"cues\":[{}]}}",i,now,captured,crc,app.screen,app.game.mode,app.game.phase,app.game.since,app.game.credits,app.game.bet(),app.game.spins,app.game.remaining,app.game.last_win,app.game.round_win,app.game.bonus_win,app.game.sticky,app.auto,app.game.turbo,app.game.rng,app.game.visual_rng,app.game.grid,app.game.mults,app.game.opponents,app.game.duels.count,app.game.duels.completed,app.game.duels.progress_at(now),app.game.cue_overflows,cues.join(",")).unwrap();
 }
 assert_eq!(written,frames);out.flush().unwrap();writeln!(trace,"{{\"type\":\"complete\",\"input_frames\":{},\"source_duration_ms\":{},\"seen_feature\":{},\"feature_returned_to_base\":{},\"vs_errors\":{},\"cue_overflows\":{},\"credits_minor\":{},\"spins\":{}}}",written,frames*1000/FPS,seen_feature,feature_complete,vs.errors,app.game.cue_overflows,app.game.credits,app.game.spins).unwrap();trace.flush().unwrap();std::eprintln!("recorded {scenario}: {written}frames at30FPS; nativeVS errors{}",vs.errors);
}
