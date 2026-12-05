const fs=require('node:fs'),vm=require('node:vm'),path=require('node:path'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const data=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json')));
for(const f of Object.values(data.functions))assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
let nextOuter=null,trace=[];
const note=(label,s)=>trace.push(label+':'+s);
class Future {
 constructor(){this.done=false;this.value=null;this.handlers=[];this.outer=nextOuter;nextOuter=null}
 getStatus(){return{_hx_index:this.done?3:1,result:new Constant(this.value)}}
 trigger(v=null){if(this.done)return;this.done=true;this.value=v;if(this.outer)note(this.outer,'signal|'+(v??[]).map(x=>x.id).join(','));for(const h of this.handlers.slice())if(h.live)h.f(v);this.link?.cancel()}
 handle(f){if(this.done){f(this.value);return null}const h={live:true,f};this.handlers.push(h);return{cancel(){h.live=false}}}
}
class Lazy extends Future {constructor(f){super();this.arm=f}handle(f){const h=super.handle(f);if(this.arm){const a=this.arm;this.arm=null;this.link=a(v=>this.trigger(v))}return h}}
const ready=v=>{const f=new Future;f.trigger(v);return f};
class Constant {constructor(value){this.value=value}compute(){}get(){return this.value}isComputed(){return true}underlying(){return null}}
class LazyValue {constructor(f,from){this.f=f;this.from=from}}
class SyncFuture extends Future {constructor(value){super();this.value=value;this.done=true}getStatus(){return{_hx_index:3,result:this.value}}handle(f){this.value.compute();f(this.value.get());return null}}
class Grid {constructor(w,h,values){this.values=values}getValArea(){return{x:0,y:0,w:5,h:5}}}
class Stickies {showStickies(){note(this.label,'stick')}}Stickies.BASE_NAME='stickies';
const scope={Math,B1:Future,I1:Lazy,S1:SyncFuture,k1:Constant,E1:LazyValue,T1:{get:v=>{v.compute();return v.get()}},F1:{Success:data=>({_hx_index:0,data})},R1:{orNull:v=>v.data},v1:{fromMany:hs=>({cancel(){for(const h of hs)h?.cancel()}})},G:{},
 el:Grid,Kg:{None:{_hx_index:1}},X:{copy:x=>({...x})},X_:function(mask){this.mask=mask},j_:Stickies,
 tr:{parseInt:x=>Number.parseInt(x)},sr:{find:(a,f)=>a.find(f),filterNull:a=>a.filter(x=>x!=null)},
 // Selection/sort are controlled input boundaries, not a claim about Lg.sort.
 Lg:{sort(){}},Zf:function(){},Hf:function(){},Yf:function(){},og:{},hacksawCasino:{PubSub:{getChannel(){return{publish(){}}}}}};
vm.createContext(scope);const load=k=>vm.runInContext('('+data.functions[k].source+')',scope);
for(const name of['compute','get','underlying','isComputed'])LazyValue.prototype[name]=load({compute:'lazy_compute',get:'lazy_get',underlying:'lazy_underlying',isComputed:'lazy_is_computed'}[name]);
for(const k of['in_parallel','many','process_many','noise','map'])scope.G[{in_parallel:'inParallel',process_many:'processMany'}[k]??k]=load(k);
scope.G.NOISE=ready(null);const source=load('show_win'),MASK='1111100000000000000000000';
function states(pattern){return pattern===1?[[2,2,2],[2,2,2]]:pattern===2?[[1,2,0],[1,0,2]]:pattern===3?[[1,1,1],[0,0,0]]:pattern===5?[[0,0,0],[1,0,2]]:pattern===6?[[0,0,0],[1,1,1]]:[[0,0,0],[0,0,0]]}
function invoke(c,label,child=false){
 const [starts,ends]=states(c.pattern),sf=[new Future,new Future,new Future],ef=[new Future,new Future,new Future];
 for(let i=0;i<3;i++){if(starts[i]===2)sf[i].trigger();if(ends[i]===2)ef[i].trigger()}
 const actors=Array.from({length:3},(_,i)=>({id:c.pattern===5&&i===2?10:10+i,type:{_hx_index:1},start(w,_,phase,__,summary,publish){note(label,`start|${this.id}|${w.mask}|${w.symbol??'-'}|${+!!publish}`);if(c.pattern===6&&i===1)sf[0].trigger();return starts[i]===1?null:sf[i]},end(){note(label,'end|'+this.id);return ends[i]===1?null:ef[i]}}));
 const selected=child||c.pattern===4||c.phase<2?[]:actors.map(instance=>({instance}));
 const sticky=new Stickies;sticky.label=label;
 const channel={publish(kind){if(kind==='presentWin'||kind==='presentWinSummary')note(label,'present|'+(kind==='presentWinSummary'?1:0));else if(kind==='showLine')note(label,'line')}};
 scope.hacksawCasino.PubSub.getChannel=()=>channel;
 const model={get_width:()=>5,get_height:()=>5,get_symbols:()=>[{id:3,isScatter:false,name:'Q'}],messagePrefix:''};
 const owner={_reelModel:model,_reelActor:{get_turboMode:()=>null},_gameChannel:channel,owner:{_compMap:{h:{stickies:sticky}}},hideSymbols(){note(label,'hide')},showSymbols(){note(label,'show')}};
 for(const name of['_gridInitLines','_winInitLines','_winLines','_winExitLines','_gridExitLines','_idleLines','_lockPresentations'])owner[name]=selected;
 owner._specialLines={h:{test:selected}};
 const w={mask:MASK,symbol:'3',count:'3',winFactor:2,stick:c.stick},summary=c.summary===0?{_hx_index:1}:{_hx_index:0,v:c.summary===2};
 nextOuter=label;const f=source.call(owner,w,{_hx_index:c.phase,id:'test'},summary,!!c.suppress);assert.equal(nextOuter,null);note(label,'returned');
 f.handle(v=>{note(label,'complete|'+v.map(x=>x.id).join(','));if(c.pattern===7&&!child)invoke({...c,stick:true,pattern:4},'child',true)});
 if(child)return;
 for(const action of['s2','s0','s1','e1','e2','e0','s0','e0']){const i=+action[1];(action[0]==='s'?sf:ef)[i].trigger();note(label,'action|'+action)}
 assert(f.done);
}
let out='# Original ReelGridRenderer.showWin with controlled sorted registrations and actor futures.\n',cases=0,events=0;
for(let phase=0;phase<14;phase++)for(let summary=0;summary<3;summary++)for(let suppress=0;suppress<2;suppress++)for(let pattern=0;pattern<8;pattern++){
 trace=[];const stick=!!((phase+summary+suppress+pattern)%2);invoke({phase,summary,suppress,pattern,stick},'parent');out+=`case|${phase},${summary},${suppress},${pattern},${+stick}\n`+trace.join('\n')+'\n';events+=trace.length;cases++;
}
const target=path.join(__dirname,'expected.txt');if(process.argv.includes('--write')){assert(!fs.existsSync(target));fs.writeFileSync(target,out)}else assert.equal(out,fs.readFileSync(target,'utf8'));
console.log(JSON.stringify({cases,events,sha256:crypto.createHash('sha256').update(out).digest('hex')}));
