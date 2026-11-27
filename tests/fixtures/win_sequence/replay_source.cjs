// Exact original actor sequencer with controlled asynchronous presentation futures.
const fs=require('fs'), vm=require('vm'),path=require('path'),assert=require('assert'),crypto=require('crypto');
const ROOT=__dirname,OUT=process.argv[2];
if(!OUT)throw Error('Usage: node replay_source.cjs OUTPUT_WORK_DIRECTORY');
fs.mkdirSync(OUT,{recursive:true});
const evidence=JSON.parse(fs.readFileSync(path.join(ROOT,'source-evidence.json'),'utf8'));
const E=Object.fromEntries(evidence.evidence.map(e=>[e.id,e]));
const method=id=>E[id].source.slice(E[id].source.indexOf(':')+1);
const sequence=method('actor_sequence'),cancel=method('actor_cancel');
class Future{constructor(value,ready=false){this.value=value;this.ready=ready;this.callbacks=[];}handle(f){if(this.ready)f(this.value);else this.callbacks.push(f);return this;}eager(){return this;}trigger(v){if(this.ready)return;this.value=v;this.ready=true;for(const f of this.callbacks.splice(0))f(v);}resolve(v){this.trigger(v);}}
const done=v=>new Future(v,true),noise=done(null);
const G={NOISE:noise,noise:f=>G.map(f,()=>null),map:(f,fn)=>{const r=new Future;f.handle(v=>r.trigger(fn(v)));return r;},and:(a,b)=>{const r=new Future;let av,bv,ar=false,br=false;a.handle(v=>{av=v;ar=true;if(br)r.trigger({a:av,b:bv});});b.handle(v=>{bv=v;br=true;if(ar)r.trigger({a:av,b:bv});});return r;},merge:(a,b,f)=>G.map(G.and(a,b),r=>f(r.a,r.b)),inParallel:fs=>{const r=new Future;let left=fs.length,vs=Array(left);if(!left)r.trigger(vs);fs.forEach((f,i)=>f.handle(v=>{vs[i]=v;if(!--left)r.trigger(vs);}));return r;},irreversible:f=>{const r=new Future;f(v=>r.trigger(v));return r;}};
const sr={each:(a,f)=>a.forEach(f),filterNull:a=>a.filter(x=>x!=null),zip:(a,b)=>a.map((v,i)=>({_0:v,_1:b[i]})),reduce:(a,f,z)=>a.reduce(f,z),splitBy:(a,n)=>a.map(x=>[x]),find:(a,f)=>a.find(f),any:(a,f)=>a.some(f)};
function Fg(h,l){this.high=h;this.low=l;}
const box=n=>new Fg(0,n),un=x=>x.low;
const sandbox={Math,G,sr,Vn:{findIndex:(a,f)=>a.findIndex(f)},Rg:{parseString:s=>box(Number(s))},Dg:{divMod:(a,b)=>({quotient:box(Math.floor(un(a)/un(b))),modulus:box(un(a)%un(b))}),toString:a=>String(un(a))},Fg,Eg:{ucompare:(a,b)=>a===b?0:a>b?1:-1},tr:{parseInt:Number,string:String},S1:function(k){return done(k.value);},k1:function(value){this.value=value;},B1:Future,Kg:{None:{_hx_index:1},Some:v=>({_hx_index:0,v})},Gd:{Wins:execution=>({_hx_index:4,execution})},Y_:{Serial:()=>({_hx_index:1})},dh:{BASE_NAME:'sound'},lt:{gt:(a,b)=>a>b},Bc:{},he:(o,f)=>f.bind(o),Un:{remove:(a,x)=>{let i=a.indexOf(x);if(i>=0)a.splice(i,1);}},nr:Error};
function Cc(e){this._onCompleteCallbacks=[];this._clearFunctionsOnStop=true;this._runUntilResolved=false;this._timeUntilNextEvent=0;this._loop=false;this._running=false;this._index=0;this._funcs=[];this._autoupdate=e==null||e;}
sandbox.Cc=Cc;vm.createContext(sandbox);Cc.prototype=vm.runInContext('('+E.sequencer_prototype.source+')',sandbox);const actorSequence=vm.runInContext('('+sequence+')',sandbox),actorCancel=vm.runInContext('('+cancel+')',sandbox);
function run(name,execution,{phase=4,resolveOrder,doCancel=false,beat=null,group=null,repeat=null}={}){
 const trace=[],waits=[],timers=[],subscriptions=[],wins=[{symbol:'1',mask:'1000010000100000000000000',winAmount:'100',count:'3'},{symbol:'2',mask:'0100001000010000000000000',winAmount:'200',count:'3'}];
 execution.groupConfig=group;
 const obj={_currPhase:null,_cancelledWins:false,_sequencers:[],_completeOnCancelSequencers:[],_reels:{hasPhase:()=>true,endWins:()=>{trace.push(['clear']);return noise;}},_model:{tiers:[{val:1},{val:10}],messagePrefix:'',activePresentations:[],get_superTurbo:()=>false,get_turboMode:()=>null},_casinoModel:{betAmount:box(100),currentWin:box(0),featureRoundCurrentWin:box(0),winFactor:3,get_winFactorTierOffset:()=>0},_gameChannel:{subscribe:(e,f)=>{subscriptions.push(f);return f;},unsubscribe:()=>trace.push(['unsubscribe']),publish:(e,d)=>trace.push([e,d.winFactor])},owner:{getFromParentsByName:()=>({nextBeat:()=>{throw Error('beat unsupported in this probe');}})},getBeatSyncDivision:()=>beat,after:t=>{trace.push(['after',t]);const f=new Future;timers.push(f);return f;},showWin:(w,p,s,defer)=>{trace.push(['show',w.symbol,s._hx_index===1?'None':s.v?'Summary':'Individual',!!defer]);const f=new Future;waits.push(f);return f;},summarizeWins:(ws,center,allow,symbol)=>{trace.push(['summarize',!!center,!!allow,symbol??null]);return{symbol:symbol??'TOTAL',mask:'1100011000110000000000000',winAmount:'300',count:'6',winFactor:3,tier:1};}};
 obj.cancelWins=actorCancel;
 let all=actorSequence.call(obj,wins,w=>{trace.push(['onWin',w.symbol]);return noise;},{_hx_index:phase,execution},repeat);all.handle(()=>trace.push(['complete']));
 trace.push(['checkpoint','started',all.ready]);
 if(doCancel){actorCancel.call(obj).handle(()=>trace.push(['cancelComplete']));trace.push(['checkpoint','cancelled',all.ready]);}
 for(const i of resolveOrder??[0,1,2]){if(waits[i]){trace.push(['resolve',i]);waits[i].trigger([]);trace.push(['checkpoint','resolved',all.ready]);}}
 return{name,execution,phase,repeat,trace,created:waits.length,complete:all.ready};
}
const cases=[run('summarized-zero',{_hx_index:2,delay:0,center:true,allowMultipliers:true},{resolveOrder:[2,1,0]}),run('serial',{_hx_index:1},{resolveOrder:[0,1]}),run('init-parallel-phase',{_hx_index:1},{phase:3,resolveOrder:[1,0]}),run('summarized-deferred-end',{_hx_index:2,delay:0,center:true,allowMultipliers:true,delayEndPresentations:true},{resolveOrder:[0,1,2]}),run('cancel-serial-pending',{_hx_index:1},{doCancel:true,resolveOrder:[0]}),run('serial-group-merge',{_hx_index:1},{group:{merge:true,groupMultipliers:false},resolveOrder:[0,1]})];
assert.equal(cases[0].created,3);assert.equal(cases[1].created,2);assert.equal(cases[2].created,2);assert(cases.slice(0,5).every(c=>c.complete));
fs.writeFileSync(path.join(OUT,'sequence-source-traces.json'),JSON.stringify(cases,null,2)+'\n');
console.log('PASS',cases.map(c=>[c.name,c.created,c.complete]));

const traces=[Buffer.from('WSEQ\x01\x00\x00\x00','binary')];
for(const c of cases.slice(0,3)){const es=[];for(const e of c.trace){if(e[0]==='show')es.push(Buffer.from([1,{'1':0,'2':1,'TOTAL':255}[e[1]],{'None':0,'Individual':1,'Summary':2}[e[2]],Number(e[3])]));else if(e[0]==='resolve')es.push(Buffer.from([2,e[1],0,0]));else if(e[0]==='complete')es.push(Buffer.from([3,0,0,0]));}traces.push(Buffer.from([es.length]),...es);}
fs.writeFileSync(path.join(OUT,'sequence-traces.bin'),Buffer.concat(traces));
function Vector(x,y,z,w){Object.assign(this,{x,y,z,w})}
const oh={Instant:(duration,args)=>({kind:'Instant',duration,args}),MultiplyAdd:(duration,args)=>({kind:'MultiplyAdd',duration,args})};
const vecCtor=E.vector_tween_ctor.source;
const textSandbox={Math,oh,ve:{fromBacking:x=>x},be:Vector,ja:function(resource){this.resource=resource},Hh:{TileCharacters:(atlas)=>atlas},th:{atlases:{digits:'digits',digits_winline:'digits_winline'}},eo:{Always:0},Sh:function(start,remove){Object.assign(this,{start,remove})},ah:function(){},rh:function(){},we:{Scale:v=>v,Color:v=>v,Position:v=>v},Ud:(config,filters,duration)=>({config,filters,duration}),qf:{ReelWinFilter:x=>x},ug:new Proxy({},{get:(o,k)=>(...v)=>({kind:k,args:v})}),I_:'IdleState',y:()=>{},k:()=>{},S:()=>{},B:{},C:{},te:()=>{},x:{},v:{},d:{},g:{},w:{},p:{},f:{},m:{},A:{},J:{},_:{},c:{}};
vm.createContext(textSandbox);textSandbox.gd=vm.runInContext('('+E.text_config_constructor.source+')',textSandbox);textSandbox.ye=vm.runInContext('('+vecCtor+')',textSandbox);

const registrations=[];
for(const [i,e] of evidence.evidence.filter(e=>e.id.startsWith('text_registration_')).entries()){
 textSandbox.b=new Vector(0,0,.1);
 if([5,6,8,9,10].includes(i))textSandbox.b=vm.runInContext('('+E['multiplied_style_'+i].source+')',textSandbox);
 const r=vm.runInContext('('+e.source+')',textSandbox),c=r.config;
 registrations.push({index:i,source_offset:e.start,digits:c.resource.resource,delay:c.delay,completion_override:r.duration??null,countup:c.countupStyle,multiplied_countup:c.multipliedCountupStyle,start_tweens:c.startTweens.map(t=>({delay:t.delay,duration:t.duration})),end_tweens:c.endTweens.map(t=>({delay:t.delay,duration:t.duration}))});
}
fs.writeFileSync(path.join(OUT,'text-source-configs.json'),JSON.stringify(registrations,null,2)+'\n');
const tb=Buffer.alloc(8+11*63);tb.write('WTXC',0,'ascii');tb[4]=1;let at=8;
for(const r of registrations){tb.writeUInt32LE(r.source_offset,at);at+=4;for(const v of [r.delay,r.completion_override??NaN]){tb.writeDoubleLE(v,at);at+=8;}tb[at++]=Number(r.digits==='digits_winline');tb[at++]=Number(r.countup.kind==='MultiplyAdd');tb.writeDoubleLE(r.countup.duration,at);at+=8;tb[at++]=Number(r.multiplied_countup.kind==='MultiplyAdd');for(const v of [r.multiplied_countup.duration,Math.max(...r.start_tweens.map(t=>t.duration)),r.end_tweens[0].delay,r.end_tweens[0].duration]){tb.writeDoubleLE(v,at);at+=8;}}
assert.equal(at,tb.length);fs.writeFileSync(path.join(OUT,'text-configs.bin'),tb);
console.log('PASS: 11 original text configurations, source sequence order, portable binary goldens');
