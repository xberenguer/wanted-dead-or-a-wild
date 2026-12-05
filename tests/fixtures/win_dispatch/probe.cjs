// Original addReel + ArraySort + showWin + start/filter boundaries + G joins.
// Effect bodies/futures and graphics leaves remain explicitly controlled.
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const ROOT=path.resolve(__dirname,'../../..'),pin=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json')));
for(const[p,h]of Object.entries(pin.dependencies_sha256))assert.equal(crypto.createHash('sha256').update(fs.readFileSync(path.join(ROOT,p))).digest('hex'),h,p);
const {make}=require('../renderer_admission/probe.cjs');
const functions=JSON.parse(fs.readFileSync(path.join(__dirname,'../show_win/source.json'))).functions;
for(const f of Object.values(functions))assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
let outer=null,current=null,trace=[];
const note=s=>trace.push(current.tag+':'+s);
class Constant {constructor(value){this.value=value}compute(){}get(){return this.value}isComputed(){return true}underlying(){return null}}
class Future {
 constructor(){this.done=false;this.value=null;this.handlers=[];this.outer=outer;outer=null}
 getStatus(){return{_hx_index:this.done?3:1,result:new Constant(this.value)}}
 trigger(v=null){if(this.done)return;this.done=true;this.value=v;if(this.outer)trace.push(this.outer+':signal|'+(v??[]).map(x=>x.captureIndex).join(','));for(const h of this.handlers.slice())if(h.live)h.f(v);this.link?.cancel()}
 handle(f){if(this.done){f(this.value);return null}const h={live:true,f};this.handlers.push(h);return{cancel(){h.live=false}}}
}
class Lazy extends Future {constructor(f){super();this.arm=f}handle(f){const h=super.handle(f);if(this.arm){const a=this.arm;this.arm=null;this.link=a(v=>this.trigger(v))}return h}}
class LazyValue {constructor(f,from){this.f=f;this.from=from}}
class Sync extends Future {constructor(v){super();this.done=true;this.value=v}getStatus(){return{_hx_index:3,result:this.value}}handle(f){this.value.compute();f(this.value.get());return null}}
const ready=v=>{const f=new Future;f.trigger(v);return f};
const isCell=s=>s.captureKind==='Animation'||s.captureKind==='Tween';
const mask=s=>s.split('').reduce((v,c,i)=>v+(c==='1'?2**i:0),0);
const catalogs=[{wild:1,scatter:15<<11},{wild:0,scatter:0},{wild:0x1ffff,scatter:0x1ffff},{wild:1|(1<<16),scatter:(1<<11)|(1<<7)}];
function create(catalog){
 let api;
 const hooks={
  beforeStart(spec,w,phase,summary,publish){
   const entry=current,call={id:spec.captureIndex,start:null,end:null,result:-1};entry.calls.push(call);entry.active=call;
   note(`start|${call.id}|${mask(w.mask)}|${w.symbol??'-'}|${+!!publish}`);
   if(entry.mode===4&&!entry.child&&!entry.nested){entry.nested=true;invoke({...entry.test,mode:2,stick:false},'child',true)}
  },
  created(spec){
   note('create|'+spec.captureIndex);
   if(current.mode===6&&!current.changed&&isCell(spec)){
    current.changed=true;current.flags^=1;api.change({turbo:!!(current.flags&1)});note('flags|'+current.flags);
   }
  },
  started(spec,w,cells){
   const call=current.active;assert.equal(call.id,spec.captureIndex);call.result=cells;note('result|'+call.id+'|'+cells);
   if(cells<0)return null;
   call.start=(current.mode===2||(current.mode===1&&call.id%2===0))?ready(null):new Future;
   return call.start;
  },
  end(spec){
   const entry=current,call=entry.calls.filter(c=>c.result>=0)[entry.endIndex++];assert.equal(call.id,spec.captureIndex);note('end|'+call.id);
   if(entry.mode===3||spec.captureIndex%3===0){call.end=null;return null}
   call.end=(entry.mode===2||spec.captureIndex%3===2)?ready(null):new Future;return call.end;
  },
  returned(future){
   const entry=current;entry.future=future;note('returned');future.handle(v=>{note('complete|'+v.map(x=>x.captureIndex).join(','));if(entry.mode===7&&!entry.child)invoke({...entry.test,mode:2,stick:false},'child',true)});
  },
 };
 api=make(catalog,false,hooks);const S=api.sandbox;
 S.B1=Future;S.I1=Lazy;S.S1=Sync;S.k1=Constant;S.E1=LazyValue;S.T1={get:v=>{v.compute();return v.get()}};S.F1={Success:data=>({_hx_index:0,data})};S.R1={orNull:v=>v.data};S.v1={fromMany:hs=>({cancel(){for(const h of hs)h?.cancel()}})};S.G={};
 for(const name of['compute','get','underlying','isComputed'])LazyValue.prototype[name]=api.fn(functions[{compute:'lazy_compute',get:'lazy_get',underlying:'lazy_underlying',isComputed:'lazy_is_computed'}[name]].source);
 for(const k of['in_parallel','many','process_many','noise','map'])S.G[{in_parallel:'inParallel',process_many:'processMany'}[k]??k]=api.fn(functions[k].source);
 S.G.NOISE=ready(null);
 const channel={publish(kind){if(kind==='presentWin'||kind==='presentWinSummary')note('present|'+(kind==='presentWinSummary'?1:0));else if(kind==='showLine')note('line')}};
 api.instance._gameChannel=channel;S.hacksawCasino.PubSub.getChannel=()=>channel;
 const gridMask=g=>g.mData.reduce((m,v,i)=>m+(v?2**i:0),0);api.instance.hideSymbols=g=>note('hide|'+gridMask(g));api.instance.showSymbols=g=>note('show|'+gridMask(g));
 class Sticky {showStickies(){note('stick');if(current.mode===5&&!current.child&&!current.nested){current.nested=true;invoke({...current.test,mode:2,stick:false},'child',true)}}}Sticky.BASE_NAME='stick';S.j_=Sticky;S.X_=function(mask){this.mask=mask};api.instance.owner={_compMap:{h:{stick:new Sticky}}};
 function invoke(t,tag='parent',child=false){
  const previous=current;const entry={tag,test:t,flags:t.flags,mode:t.mode,child,calls:[],active:null,endIndex:0,nested:false,changed:false};current=entry;
  const flags=t.flags,win={turbo:!!(flags&1),autoplay:!!(flags&2),super_turbo:!!(flags&4),state:t.phase===9?1:(t.phase+flags)%3,reveal:(flags+t.summary)%4,large_win:!!(flags&4),total_factor:2,tier_offset:flags&1?0:.5,phase:t.phase,summary:t.summary,symbol:1,cents:123,count:3,mask:7,visible:Array.from({length:25},(_,i)=>[1,500+i]),stickied:null,sticky_present:0,result_present:null,position:null,stick:!!t.stick};
  outer=tag;api.run(win);assert.equal(outer,null);
  if(!child){
   for(let i=entry.calls.length-1;i>=0;i--){entry.calls[i].start?.trigger();note('action-s|'+i)}
   for(let i=entry.calls.length-1;i>=0;i--){entry.calls[i].end?.trigger();note('action-e|'+i)}
  }
  assert(entry.future.done);current=previous;
  if(previous)api.change({turbo:!!(previous.flags&1),autoplay:!!(previous.flags&2),super_turbo:!!(previous.flags&4)});
  return entry;
 }
 return{invoke,api};
}
let out='# Original full phase lists, constructor-time admission and parent joins; controlled bodies/futures.\n',cases=0,events=0,maxCalls=0;
for(let group=0;group<catalogs.length;group++){
 const catalog=catalogs[group],run=create(catalog);out+=`group|${catalog.wild},${catalog.scatter}\n`;
 const casesToRun=[];
 for(let phase=2;phase<=9;phase++)for(let summary=0;summary<3;summary++)for(let flags=0;flags<8;flags++)for(const mode of[0,1,2,3])casesToRun.push({phase,summary,flags,mode,stick:false});
 for(let flags=0;flags<8;flags++)for(const mode of[4,5,6,7])casesToRun.push({phase:mode===6?4:7,summary:0,flags,mode,stick:mode===5});
 for(const t of casesToRun){trace=[];const entry=run.invoke(t);maxCalls=Math.max(maxCalls,entry.calls.length);out+=`case|${t.phase},${t.summary},${t.flags},${t.mode},${+t.stick}\n`+trace.join('\n')+'\n';cases++;events+=trace.length}
}
const dest=path.join(__dirname,'expected.txt');if(process.argv.includes('--write')){assert(!fs.existsSync(dest));fs.writeFileSync(dest,out)}else assert.equal(out,fs.readFileSync(dest,'utf8'));
console.log(JSON.stringify({cases,events,maxCalls,sha256:crypto.createHash('sha256').update(out).digest('hex')}));
