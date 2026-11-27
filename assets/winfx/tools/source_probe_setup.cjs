// Executes small, literal original client functions against controlled spy APIs.
// No game/browser rendering is claimed by this probe.
const fs=require('fs'),vm=require('vm'),assert=require('assert'),crypto=require('crypto');
const path=require('path'),ROOT=__dirname;
const evidence=JSON.parse(fs.readFileSync(path.join(ROOT,'presentation-source-evidence.json'),'utf8'));
const E=Object.fromEntries(evidence.evidence.map(e=>[e.id,e]));
function vec(x,y,z,w){Object.assign(this,{x,y,z,w});}
const sandbox={Math,be:vec,ve:{fromBacking:x=>x},Jl:{None:'None'},eo:{Always:'Always'},xl:{Alpha:'Alpha'}};
vm.createContext(sandbox);
function literal(id){const s=E[id].source;return s.startsWith('function')?s:s.slice(s.indexOf(':')+1);}
function fn(id){return vm.runInContext('('+literal(id)+')',sandbox);}
for(const [name,id] of [['cc','tile_target_animation_ctor'],['pd','symbol_animation_config_ctor'],['L_','winline_config_ctor'],['ye','vector_tween_ctor']])sandbox[name]=fn(id);
function future(){const f={callbacks:[],resolved:false,handle(cb){if(this.resolved)cb(this.value);else this.callbacks.push(cb);return this;},eager(){return this;},resolve(value){if(this.resolved)return;this.resolved=true;this.value=value;for(const cb of this.callbacks)cb(value);}};return f;}
sandbox.G={irreversible(cb){const f=future();cb(x=>f.resolve(x));return f;},or(a,b){const f=future();a.handle(x=>f.resolve(x));b.handle(x=>f.resolve(x));return f;}};
sandbox.hc={Original:{_hx_index:4}};sandbox.b1={invoke(fn,arg){fn(arg);}};
const frameMeta=JSON.parse(fs.readFileSync(path.join(ROOT,'animation-frames-summary.json')));
sandbox.Ie=function(){this.h={};};sandbox.Eh={Tile:anim=>({_hx_index:0,anim})};sandbox.za=function(name,a,b,c,animation){Object.assign(this,{name,animation});};
sandbox.th={atlases:Object.fromEntries([...frameMeta.map(m=>{const [width,height]=m.frames[0].orig.split(',').map(Number);return[m.name,{animation:{width,height,frames:Array.from({length:m.frame_count},(_,i)=>m.name+':'+i)}}];}),['wild',{animation:{frames:[0,1]}}],['wild_sticky',{animation:{width:350,height:350,frames:Array.from({length:25},(_,i)=>'sticky:'+i)}}]])};
const symbols=[...frameMeta.map(m=>({name:m.name.toUpperCase()})),{name:'WILD'}];
const animations=fn('game_animations').call({gameModel:{gameInfo:{symbols}}});
for(const symbol of symbols){const a=animations.h[symbol.name].anim.animation;assert.equal(a.fps,35);assert.equal(a.loop,false);assert.equal(a.resetFrame,null);}
const sticky=animations.h.WILD_STICKY.anim.animation;assert.equal(sticky.fps,30);assert.equal(sticky.loop,true);assert.equal(sticky.overlay,false);assert.equal(sticky.scale,1);
function runTile(animation){
 const writes=[],material={tile:'STATIC',width:61,height:55,getDiffuse(){return this.tile;},getFixedWidth(){return this.width;},getFixedHeight(){return this.height;},setDiffuse(t){this.tile=t;writes.push(t);},setFixedWidth(w){this.width=w;},setFixedHeight(h){this.height=h;}};
 const object={material,origTile:'STATIC',_loopIterations:0,_playCallback:null,_stopCallback:null,_animation:null,_time:0,_duration:0,_resetTile:null,currentFrameIndex:-1};
 for(const [name,id] of [['play','tile_animator_play'],['update','tile_animator_update'],['reset','tile_animator_reset'],['determineResetTile','tile_determine_reset'],['triggerCallbacks','tile_callbacks'],['set_startFrame','tile_set_start'],['set_endFrame','tile_set_end'],['set_origTile','tile_set_original']])object[name]=fn(id);
 const completion=object.play(animation);object.update(.001);assert.notEqual(material.tile,'STATIC');
 const duration=object._duration;object.update(duration+.001);
 assert.equal(completion.resolved,true);
 if(animation.loop){assert.equal(object._loopIterations,1);assert(object._animation);assert.notEqual(material.tile,'STATIC');}
 else{assert.equal(object._animation,null);assert.equal(material.tile,'STATIC');assert.equal(material.width,61);assert.equal(material.height,55);}
 return{fps:animation.fps,loop:animation.loop,frames:animation.animationData.frames.length,duration,final_tile:material.tile,restarted:!!object._animation,writes};
}
const tileCases=[...frameMeta.map(m=>runTile(animations.h[m.name.toUpperCase()].anim.animation)),runTile(sticky)];assert.equal(tileCases.filter(c=>!c.loop).reduce((n,c)=>n+c.frames,0),415);
// Original pd constructor proves .05 is a per-column delay, not clip speed.
const pd=new sandbox.pd('HIGH_1',null,.05,null,null,null,.1,null);assert.equal(pd.colDelay,.05);assert.equal(pd.delay,.1);
// Completion gates use .8s override or natural clip duration. Gate completion is
// distinct from the tile animator's own eventual original-frame reset above.
sandbox.jf={SymbolWin:()=>({})};
function presentation(duration,loop,delay){
 let activated=0,deactivated=0,plays=[];const timers=[],instance={};const done=future();
 const actor={_config:{animation:'A',bringToFront:true},_configDuration:duration,_model:{activateSymbolPresentation(){activated++;},deactivateSymbolPresentation(){deactivated++;}},getInstance(){return instance;},after(t){const f=future();timers.push({seconds:t,future:f});return f;}};
 const symbol={object:{animator:{duration:1.2,animations:{h:{A:{_hx_index:0,anim:{animation:{loop}}}}},playAnimation(name,d){plays.push([name,d]);return done;}}}};
 const wait=fn('symbol_present').call(actor,symbol,{},null,delay);assert.equal(activated,1);assert.equal(deactivated,0);assert.equal(instance.runDuration,duration==null?1.2:duration);assert.equal(timers.at(-1).seconds,instance.runDuration+delay);
 timers.at(-1).future.resolve();assert.equal(wait.resolved,true);assert.equal(deactivated,loop?0:1);
 return{duration_override:duration,loop,delay,run_duration:instance.runDuration,timer_seconds:timers.map(t=>t.seconds),deactivated,plays};
}
const presentationCases=[presentation(.8,false,0),presentation(null,false,.2),presentation(null,true,.1)];
// Execute actual mode-specific showWins choice, rather than a parallel policy.
sandbox.kd=function(){};sandbox.kd.BASE_NAME='model';sandbox.Y_={Summarized(...args){return{kind:'Summarized',args};},Serial(...args){return{kind:'Serial',args};}};
sandbox.Z_=function(wins,onWin,execution){Object.assign(this,{wins,onWin,execution});};
sandbox.S1=function(v){this.v=v;};sandbox.k1=function(v){this.v=v;};
sandbox.G.noise=x=>x;sandbox.G.inSequence=x=>({sequence:x});
function mode(mode,{turbo=false,superTurbo=false,mult=false}={}){
 let called;const specials=[],delays=[];const actor={owner:{_compMap:{h:{model:new sandbox.kd}}},presentSpecial(v){specials.push(v);},showWins(v){called=v;return{showWins:v};}};
 const state={slotModel:{reelActor:actor},casinoModel:{turbospin:turbo,superTurbospin:superTurbo},after(seconds){delays.push(seconds);return{seconds};}};
 const results=[{data:{symbol:'LOW_1',winMultipliers:mult?[2]:null,winAmount:'100',mask:'11111'}}];
 fn(mode==='Base'?'base_handle_grid_win':'train_handle_grid_win').call(state,results,[],false);
 const expected=mode==='Base'?(superTurbo||!mult?'Summarized':'Serial'):(turbo||superTurbo?'Summarized':'Serial');assert.equal(called.execution.kind,expected);
 if(mode==='Train')assert.equal(delays[0],turbo||superTurbo?0:.25);
 return{mode,turbo,superTurbo,mult,execution:called.execution,delays,specials};
}
const modeCases=[];for(const m of ['Base','Train'])for(const turbo of [false,true])for(const superTurbo of [false,true])for(const mult of [false,true])modeCases.push(mode(m,{turbo,superTurbo,mult}));
const idleCases=[];for(const feature of [false,true])for(const auto of [false,true])for(const force of [false,true]){let calls=0;fn('actor_idle_gate').call({_casinoModel:{featureMode:feature,autoplay:auto},_idleWins:[{}],triggerIdle(){calls++;}},force);assert.equal(calls,!feature&&(force||!auto)?1:0);idleCases.push({feature,auto,force,calls});}
// Execute seven original textured Wd registrations with original config/tween
// constructors and inert shader/tile/filter factories. No GPU image equivalence.
sandbox.c={t:'original-winline-texture',width:709,height:34};sandbox.gameModel={gameInfo:{lines:Array(15).fill([0,0,0,0,0])}};sandbox.W_={Full:'Full'};sandbox.dc={Linear:'Linear'};sandbox.xr='ProgressShader';sandbox.Sa='TilePlane';sandbox.U_={Shader(shaderConfig,tile,tileArgs){return{shaderConfig,tile,tileArgs};}};
sandbox.O_=function(type,args,startTweens,endTweens){Object.assign(this,{type,args,startTweens,endTweens});};
sandbox.Wd=(config,filters,duration)=>({config,filters,duration});
sandbox.qf={ReelWinFilter:v=>v};sandbox.ug={WinSymbolFilter:(include,exclude)=>({kind:'symbols',include,exclude}),WinStateFilter:(include,exclude)=>({kind:'state',include,exclude})};
sandbox.I_='IdleState';sandbox.th.atlases.misc={contents:{h:{winline:[{t:'original-winline-texture',width:709,height:34}]}}};
sandbox.d={kind:'reveal',exclude:['multiplier_presentation']};sandbox.p={kind:'settings',turbo:false,superTurbo:false};sandbox.m={kind:'settings',turbo:true,superTurbo:false};sandbox.J={kind:'settings',superTurbo:true};sandbox.w={kind:'state',exclude:['FreespinTrainResultState']};sandbox.A={kind:'state',include:['FreespinTrainResultState']};sandbox._={kind:'reveal',include:['multiplier_presentation']};
const winlineCases=evidence.winline_registrations.map(e=>{vm.runInContext(e.filters_source,sandbox);const v=vm.runInContext(e.source,sandbox);assert.equal(v.config.winlineType.tileArgs.scale,.7);assert.equal(v.config.winlineType.tileArgs.fixedWidth,709);assert.equal(v.config.winlineType.tileArgs.fixedHeight,34);assert.equal(v.config.offset.z,-.01);return{source_offset:e.start,filters:v.filters,duration_override:v.duration,col_delay_start:v.config.colDelayStart,col_delay_end:v.config.colDelayEnd,shader_start:v.config.winlineType.shaderConfig.startTweens.map(t=>({delay:t.delay,duration:t.duration,to:t.to,from:t.from})),shader_end:v.config.winlineType.shaderConfig.endTweens.map(t=>({delay:t.delay,duration:t.duration,to:t.to,from:t.from})),payline_reveal:v.config.paylineRevealMode};});
assert.deepEqual(winlineCases.map(v=>v.col_delay_start),[.1,0,0,0,.1,0,.1]);
assert.deepEqual(winlineCases.map(v=>v.duration_override),[.1,.2,.1,.2,null,null,null]);
