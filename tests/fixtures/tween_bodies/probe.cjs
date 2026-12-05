// Literal xd present/end, Kc owners, G joins/maps, grid methods and delays.
// Tween/target/future signal leaves are declared inputs; no GPU/NT execution.
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const D=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json'))),sha=b=>crypto.createHash('sha256').update(b).digest('hex');
for(const f of Object.values(D.functions))assert.equal(sha(f.source),f.sha256);
const refs=Object.fromEntries(Object.entries(D.reused).map(([k,v])=>{const b=fs.readFileSync(path.join(__dirname,v.path));assert.equal(sha(b),v.sha256);return[k,JSON.parse(b)]}));
const {capture}=require('../renderer_admission/setup.cjs'),captured=capture();
let context=null,executing=null;
const withCell=(cell,f)=>{const old=executing;if(cell)executing=cell;try{return f()}finally{executing=old}};
class Constant {constructor(value){this.value=value}compute(){}get(){return this.value}isComputed(){return true}underlying(){return null}}
class Future {
 constructor(){this.done=false;this.value=null;this.handlers=[]}
 getStatus(){return{_hx_index:this.done?3:1,result:new Constant(this.value)}}
 trigger(v=null){if(this.done)return;this.done=true;this.value=v;withCell(this.cell,()=>{for(const h of this.handlers.slice())if(h.live)h.f(v)});this.link?.cancel()}
 handle(f){if(this.done){withCell(this.cell,()=>f(this.value));return null}const h={live:true,f};this.handlers.push(h);return{cancel(){h.live=false}}}
}
class Lazy extends Future {constructor(f){super();this.arm=f}handle(f){const h=super.handle(f);if(this.arm){const a=this.arm;this.arm=null;this.link=a(v=>this.trigger(v))}return h}}
class LazyValue {constructor(f,from){this.f=f;this.from=from}}
class SyncFuture extends Future {constructor(value){super();this.value=value;this.done=true}getStatus(){return{_hx_index:3,result:this.value}}handle(f){this.value.compute();withCell(this.cell,()=>f(this.value.get()));return null}}
const ready=v=>{const f=new Future;f.trigger(v);return f};
class Grid {constructor(w,h,data){Object.assign(this,{mW:w,mH:h,mData:data??Array(w*h).fill(null)})}forEach(f){this.mData.forEach((v,i)=>f(v,i%this.mW,Math.floor(i/this.mW)))}mapToGridByMask(mask,f){return new Grid(this.mW,this.mH,this.mData.map((v,i)=>mask.mData[i]?f(v,{x:i%this.mW,y:Math.floor(i/this.mW)}):null))}}
const S={Math:Object.assign(Object.create(Math),{random:()=>{context.draws++;return .75}}),Object,
 B1:Future,I1:Lazy,S1:SyncFuture,k1:Constant,E1:LazyValue,T1:{get:v=>{v.compute();return v.get()}},F1:{Success:data=>({_hx_index:0,data})},R1:{orNull:v=>v.data},v1:{fromMany:hs=>({cancel(){for(const h of hs)h?.cancel()}})},G:{},
 Ie:function(){this.h={}},g:function(){this._scheduled=[];this._predicates=[]},sd:{SymbolWin:{_hx_index:0}},$e:{Actor:0},Un:{remove:(a,v)=>{const i=a.indexOf(v);if(i>=0)a.splice(i,1)}},nr:{thrown:s=>Error(s)},tr:{string:String},lt:{sub:(a,b)=>a-b,leq:(a,b)=>a<=b},
 m1:{reduce:(map,f,init)=>Object.entries(map.h).reduce((a,[k,v])=>f(a,{_0:k,_1:v}),init)},jf:{SymbolWin:(win,name,pos)=>({win,name,pos})},el:Grid,On:function(x,y){Object.assign(this,{x,y})},sr:{each:(a,f)=>a.forEach(f)},xt:function(){this.h={}},Vn:{count:m=>Object.keys(m.h).length},z:{}};
vm.createContext(S);const load=source=>vm.runInContext('('+source+')',S),fn=(group,name)=>load(refs[group].functions[name].source);
for(const name of['compute','get','underlying','isComputed'])LazyValue.prototype[name]=fn('futures',{compute:'lazy_compute',get:'lazy_get',underlying:'lazy_underlying',isComputed:'lazy_is_computed'}[name]);
for(const k of['in_parallel','many','process_many','noise','map'])S.G[{in_parallel:'inParallel',process_many:'processMany'}[k]??k]=fn('futures',k);S.G.NOISE=ready(null);
S.rl={id:fn('instances','key')};S.nd=fn('instances','instance_ctor');const Kc=fn('instances','base_ctor');
for(const n of['createInstance','clearInstances','clear','getInstance','get_maxDuration'])Kc.prototype[n]=fn('instances',n);
S.Kc=Kc;S.t_=fn('grid','grid_ctor');S.t_.prototype.getCellDelays=fn('grid','grid_delays');
const Xd=load(D.functions.xd_ctor.source);Xd.prototype=Object.create(Kc.prototype);for(const n of['end','calculateTweenData','presentSymbol'])Xd.prototype[n]=fn('tweens',n);
Xd.prototype.getSymbolGrid=fn('admission','getSymbolGrid');
Grid.prototype.getCenterResized=load(D.functions.grid_resize.source);Grid.prototype.eachCells=load(D.functions.grid_each.source);Grid.prototype.mapToGrid=load(D.functions.grid_map.source);
S.we={Scale:v=>({_hx_index:2,v}),Color:v=>({_hx_index:3,v})};
captured.sandbox.ve.clone=v=>new captured.sandbox.be(v.x,v.y,v.z,v.w);
captured.sandbox.ye.prototype.clone=function(){return new captured.sandbox.ye(captured.sandbox.ve.clone(this.to),this.from==null?null:captured.sandbox.ve.clone(this.from),this.delay,this.duration,this.time,this.curve,this.relative,this.curveDuration,this.repeat,this.onUpdate,this.onRepeat)};
const update=fn('instances','component_update'),after=fn('instances','after');
const bits=v=>{if(v==null)return'-';if(Number.isNaN(v))return'nan';const b=Buffer.alloc(8);b.writeDoubleLE(v);return b.readBigUInt64LE().toString(16).padStart(16,'0')};
const getTarget=load(D.functions.get_target.source);
const IDS=[4,5,6,119,120,121,122,123,124,125],MASK=23;
function run(index,mode,policy){
 const spec=captured.specs[IDS[index]],config={...spec.config,tweens:spec.config.tweens.map(t=>({_hx_index:t.kind==='Scale'?2:3,v:t.args[0]}))},actor=new Xd(config,[],S.sd.SymbolWin,spec.duration,IDS[index]);
 const c=context={draws:0,refs:[0,0,0,0],trace:[],entries:[],cells:[],section:'start',current:null,nextCell:0,acted:false,mode,policy};
 const win={symbol:'1',mask:Array.from({length:25},(_,i)=>MASK&(1<<i)?'1':'0').join(''),count:'3',winAmount:'100',baseWinAmount:'100',winMultipliers:null,paylineIds:null,pos:null,fixture_id:4294967301};
 const model={activePresentations:[],get_width:()=>5,get_height:()=>5};actor._model=model;
 const phase=mode===4?{_hx_index:0}:mode===5?null:{_hx_index:4};
 const assets=Array.from({length:4},(_,i)=>({id:i+1,object:{object:mode===1&&i===0?null:{asset:i+1},getTarget(e){const cell=executing??c.current;note('target',cell.id);action('target');return getTarget.call(this,e)}}}));
 const makeGrid=()=>new Grid(5,5,Array.from({length:25},(_,i)=>[0,1].includes(i)?assets[0]:[2,4].includes(i)?assets[1]:null));
 model.visibleSymbols=makeGrid();model.settledSymbols=makeGrid();model.stickiedGrid=mode===1?new Grid(5,5,Array(25).fill(null)):null;
 let selectedGrid=null;
 function snapshot(){return[c.entries.map(e=>[e.id,e.win.fixture_id,+(actor.getInstance(win)===e),+model.activePresentations.includes(e),+(e.trigger!=null),+e.showTrigger.done,+e.completeTrigger.done,bits(e.runDuration),bits(e.maxDuration),bits(e.endDuration),bits(e.delay)].join(':')).join(','),actor._scheduled.length,c.refs.join(','),c.draws].join('#')}
 function note(name,id='-'){c.trace.push(name+'|'+id+'|'+snapshot())}
 function create(){const old=actor.getInstance(win);if(old){old.completeTrigger.trigger(null);delete actor._instances.h[S.rl.id(win)]}const e=actor.createInstance({...win,fixture_id:4294967301+c.entries.length},phase);e.id=c.entries.length+1;c.entries.push(e);for(const [name,f]of[['gate',e.trigger],['show',e.showTrigger],['ownercomplete',e.completeTrigger]])f.handle(()=>note(name,e.id));note('created',e.id);return e}
 function end(){const old=c.section;c.section='end';const f=actor.end(win),h=c.entries.find(e=>e.completeTrigger===f);note('end',h?.id??'-');c.section=old}
 function action(kind){if(c.acted)return;if(policy===1&&kind==='activate'&&c.section==='start'){c.acted=true;create()}else if(policy===2&&kind==='activate'&&c.section==='start'){c.acted=true;end()}else if(policy===3&&kind==='activate'&&c.section==='end'){c.acted=true;selectedGrid.mData[1]=assets[2];model.visibleSymbols=new Grid(5,5,Array(25).fill(assets[3]));model.settledSymbols=model.visibleSymbols}else if(policy===5&&kind==='target'&&c.section==='start'){c.acted=true;create()}else if(policy===6&&kind==='tween'&&c.section==='start'){c.acted=true;end()}else if(policy===7&&kind==='deactivate'){c.acted=true;update.call(actor,0)}else if(policy===8&&kind==='publish'){c.acted=true;create()}else if(policy===9&&kind==='complete'){c.acted=true;end()}}
 const getGrid=actor.getSymbolGrid;actor.getSymbolGrid=function(p){selectedGrid=getGrid.call(this,p);note('grid',p?String(p._hx_index):'-');return selectedGrid};
 model.activateSymbolPresentation=(asset)=>{if(c.section==='end'){c.current={id:++c.nextCell,asset,kind:'end'};c.cells.push(c.current)}c.refs[asset.id-1]++;note('activate',c.current.id);action('activate')};
 model.deactivateSymbolPresentation=asset=>{const cell=executing??c.current;c.refs[asset.id-1]--;note('deactivate:'+(cell.returned?Number(cell.returned.getStatus()._hx_index===3):'-'),cell.id);action('deactivate')};
 actor.after=function(seconds){const f=after.call(this,seconds);note('after:'+bits(seconds),c.current.id);return f};
 S.z.tween=(_target,list)=>{const cell=c.current;note('tween:'+list.length,cell.id);action('tween');if(mode===2)return null;const f=mode===3?ready(true):new Future;f.cell=cell;cell.raw=f;return f};
 create();if(mode===4)c.entries[0].runDuration=NaN;if(policy===4)actor._indefinite=true;
 if(mode===5)end();
 for(let i=0;i<2;i++){const cell={id:++c.nextCell,asset:assets[i],kind:'start'};c.cells.push(cell);c.current=cell;const f=actor.presentSymbol(assets[i],win,{x:i,y:0},[.05,.1][i],mode===3?null:()=>{note('publish:'+win.fixture_id,cell.id);action('publish')});cell.returned=f;note('return:'+Number(f.getStatus()._hx_index===3),cell.id)}
 function observe(){for(const cell of c.cells.filter(x=>x.kind==='start'))if(!cell.observed){cell.observed=true;cell.returned.handle(()=>{note('complete',cell.id);action('complete')})}note('observed')}
 if(mode!==4)observe();
 for(const command of ['u,0','u,0.06','s,1','s,2','o','e','h','e','all','u,0.1','u,1','s,1']){
  const [op,v]=command.split(',');if(op==='u')update.call(actor,Number(v));else if(op==='s')c.cells[Number(v)-1]?.raw?.trigger(false);else if(op==='o'){if(mode===4)observe()}else if(op==='e')end();else if(op==='h'){const old=c.section;c.section='end';for(const e of c.entries.slice())e.showTrigger.trigger(null);c.section=old}else if(op==='all'){for(const cell of c.cells.slice())cell.raw?.trigger(false)}note(command);
 }
 return c.trace;
}
let text='# Literal xd bodies with actual shared Kc, G maps/joins, phase grid and delays; controlled tween futures.\n',events=0,cases=0;
for(let index=0;index<10;index++)for(let mode=0;mode<6;mode++)for(let policy=0;policy<10;policy++){const trace=run(index,mode,policy);text+=`case|${index},${mode},${policy}\n`+trace.join('\n')+'\n';events+=trace.length;cases++}
if(process.argv[2]){const dest=path.resolve(process.argv[2]),root=fs.realpathSync(path.resolve(__dirname,'../../../../../work/tween-bodies'));assert(path.dirname(dest)===root);assert(!fs.lstatSync(dest,{throwIfNoEntry:false}));fs.writeFileSync(dest,text)}else{const expected=fs.readFileSync(path.join(__dirname,'expected.txt'),'utf8');if(expected!==text){const a=expected.split('\n'),b=text.split('\n'),at=a.findIndex((s,i)=>s!==b[i]);throw Error(`Replay mismatch line${at}: ${a[at]} != ${b[at]}`)}}
console.log(JSON.stringify({cases,events,sha256:sha(text)}));
