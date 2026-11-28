const fs=require('fs'),vm=require('vm'),path=require('path'),assert=require('assert'),crypto=require('crypto');
const d=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json')));for(const p of Object.values(d.functions))assert.equal(crypto.createHash('sha256').update(p.source).digest('hex'),p.sha256);
class Future{constructor(){this.done=false;this.handlers=[]}getStatus(){return{_hx_index:this.done?3:1,result:null}}trigger(){if(this.done)return;this.done=true;for(const h of this.handlers.slice())if(h.live)h.f(null);if(this.link)this.link.cancel()}handle(f){if(this.done){f(null);return null}const h={live:true,f};this.handlers.push(h);return{cancel(){h.live=false}}}}
class Lazy extends Future{constructor(f){super();this.arm=f}handle(f){const h=super.handle(f);if(this.arm){const a=this.arm;this.arm=null;this.link=a(()=>this.trigger())}return h}}
const ready=()=>{const f=new Future;f.trigger();return f};
const S={Math,Object,B1:Future,I1:Lazy,pf:function(a,b){this.cancel=()=>{a?.cancel();b?.cancel()}},S1:function(){return ready()},k1:function(){},Ie:function(){this.h={}},g:function(){this._scheduled=[];this._predicates=[]},sd:{SymbolWin:{_hx_index:0}},$e:{Actor:0},Un:{remove:(a,v)=>{const i=a.indexOf(v);if(i>=0)a.splice(i,1)}},nr:{thrown:s=>Error(s)},tr:{string:String},lt:{sub:(a,b)=>a-b,leq:(a,b)=>a<=b},m1:{reduce:(map,f,init)=>Object.entries(map.h).reduce((a,[k,v])=>f(a,{_0:k,_1:v}),init)},jf:{SymbolWin:(win,name,pos)=>({win,name,pos})},G:{NOISE:ready()}};
vm.createContext(S);const fn=n=>vm.runInContext('('+d.functions[n].source+')',S);S.G.first=fn('first');S.G.or=fn('or');S.rl={id:fn('key')};S.nd=fn('instance_ctor');const Kc=fn('base_ctor');for(const n of['createInstance','end','clearInstances','clear','getInstance','get_maxDuration'])Kc.prototype[n]=fn(n);const present=fn('present'),after=fn('after'),update=fn('component_update');
const bits=v=>{if(v==null)return'-';if(Number.isNaN(v))return'nan';const b=Buffer.alloc(8);b.writeDoubleLE(v);return b.readBigUInt64LE().toString(16).padStart(16,'0')};
function run(mode,policy){
 const duration=[undefined,null,.8,0][mode%4],delay=mode%2?.05:0,initialRun=[1.2,0,undefined][Math.floor(mode/4)%3],requestedLoop=mode>=12,front=mode%2===0,publish=mode%3!==0;
 const model={activePresentations:[]},actor=new Kc([],S.sd.SymbolWin,null,duration,0,false),win={symbol:'1',mask:'11111'+'0'.repeat(20),count:'3',winAmount:'100',baseWinAmount:'100',winMultipliers:null,paylineIds:null,pos:null,fixture_id:4294967301};actor._model=model;actor._config={animation:'LOW_1',bringToFront:front};
 const entries=[],cells=[],trace=[],refs=[0,0];let acted=false,current=null;
 function create(){const e=actor.createInstance(win,{_hx_index:4});e.id=entries.length+1;entries.push(e);return e}create();
 function snapshot(){return[+actor._indefinite,entries.map(e=>[e.id,+(actor.getInstance(win)===e),+model.activePresentations.includes(e),+(e.trigger!=null),+e.showTrigger.done,+e.completeTrigger.done,bits(e.runDuration),bits(e.maxDuration),bits(e.delay)].join(':')).join(','),actor._scheduled.length,refs.join(',')].join('#')}
 function capture(name,id='-'){trace.push(name+'|'+id+'|'+snapshot())}
 function action(kind){if(acted)return;if((policy===1&&kind==='activate')||(policy===3&&kind==='play')){acted=true;actor.end(win)}else if((policy===2&&kind==='activate')||(policy===4&&kind==='play')||(policy===6&&kind==='publish')){acted=true;const e=actor.getInstance(win);if(e){e.completeTrigger.trigger(null);delete actor._instances.h[S.rl.id(win)]}create()}else if(policy===5&&kind==='deactivate'){acted=true;actor._indefinite=true}else if(policy===8&&kind==='deactivate'){acted=true;update.call(actor,0)}else if(policy===7&&kind==='complete'){acted=true;cells[0].f.trigger()}}
 model.activateSymbolPresentation=(asset,f)=>{refs[asset.id]++;capture('activate',current.id);action('activate')};model.deactivateSymbolPresentation=(asset,f)=>{refs[asset.id]--;capture('deactivate',asset.cellId);action('deactivate')};
 actor.after=function(seconds){const f=after.call(this,seconds);capture('after:'+bits(seconds),current.id);return f};
 capture('initial');
 for(let i=0;i<2;i++){
  const c={id:i+1,f:new Future};cells.push(c);current=c;const loop=i===0?requestedLoop:!requestedLoop,run=i===0?initialRun:.3;
  const animator={duration:run,animations:{h:{LOW_1:{_hx_index:0,anim:{animation:{loop}}}}},playAnimation(){capture('play',c.id);action('play');if(policy===9)c.f.trigger();return c.f}},asset={id:i,cellId:c.id,object:{animator}};
  c.returned=present.call(actor,asset,win,{x:i,y:0},delay,publish?()=>{capture('publish',c.id);action('publish')}:null);capture('return',c.id);
 }
 for(const c of cells)c.returned.handle(()=>{capture('complete',c.id);action('complete')});capture('observed');
 const commands=['u,0','s,1','u,0.02','u,0.05','s,2','u,0.4','h','e','u,1.3','u,0','s,1'];
 for(const op of commands){const [p,v]=op.split(',');if(p==='u')update.call(actor,Number(v));else if(p==='s')cells[Number(v)-1].f.trigger();else if(p==='h'){for(const e of entries)e.showTrigger.trigger(null)}else if(p==='e')actor.end(win);capture(op)}
 return trace;
}
let text='# Literal SymbolAnimation.presentSymbol with actual Kc instances and Component timers.\n',snapshots=0;for(let mode=0;mode<24;mode++)for(let policy=0;policy<10;policy++){text+=`case|${mode},${policy}\n`;const t=run(mode,policy);text+=t.join('\n')+'\n';snapshots+=t.length}
const p=path.join(__dirname,'goldens.txt');if(process.argv.includes('--write')){assert(!fs.existsSync(p));fs.writeFileSync(p,text)}else assert.equal(fs.readFileSync(p,'utf8'),text);console.log(JSON.stringify({cases:240,snapshots,sha256:crypto.createHash('sha256').update(text).digest('hex')}));
