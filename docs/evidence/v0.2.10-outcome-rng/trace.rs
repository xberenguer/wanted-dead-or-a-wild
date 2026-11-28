use wanted_round::{game::{Game,Mode,Phase}};
fn main(){
 for mode in [Mode::Base,Mode::Train,Mode::Duel,Mode::Collect]{
  let mut game=Game::new(0x76230019);game.credits=1_000_000_000;let mut now=0u32;let mut operations=0;
  while !(game.history_at==100&&game.mode==Mode::Base&&game.phase==Phase::Ready){
   now=now.checked_add(100_000).unwrap();operations+=1;assert!(operations<40_000);
   let changed=match game.phase{Phase::Intro|Phase::Summary=>game.activate(now),Phase::Ready if game.mode==Mode::Base=>{if mode==Mode::Base{assert!(game.spin(now));}else{assert!(game.buy(mode,now));}true},_=>game.tick(now)};
   println!("case={mode:?} op={operations} now={now} changed={changed} phase={:?} mode={:?} pending={:?} rng={} visual_rng={} credits={} stake={} last={} round={} bonus={} remaining={} collected={} multiplier={} stopped={} since={} spins={} history_at={} max={} turbo={} spin_turbo={} shot={} overflow={}",game.phase,game.mode,game.pending,game.rng,game.visual_rng,game.credits,game.bet(),game.last_win,game.round_win,game.bonus_win,game.remaining,game.collected,game.multiplier,game.stopped,game.since,game.spins,game.history_at,game.max_win,game.turbo,game.spin_turbo,game.duel_shot,game.cue_overflows);
   println!("grid={:?} previous={:?} sticky={} mults={:?} opponents={:?} vs={}",game.grid,game.previous_grid,game.sticky,game.mults,game.opponents,game.vs_reels);
   println!("result={:?} history={:?} duels={:?} outgoing={:?}",game.result,game.history,game.duels,game.outgoing_duels);
   let mut cues=vec![];while let Some(cue)=game.take_cue(){cues.push(cue);}println!("cues={cues:?}");assert_eq!(game.cue_overflows,0);
  }
  println!("complete={mode:?} rounds={} operations={operations}",game.history_at);
 }
}
