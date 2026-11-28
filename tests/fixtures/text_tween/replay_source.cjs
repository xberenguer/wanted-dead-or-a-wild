// Runs the literal original Nt methods and all eleven original text recipes.
// Geometry/material objects are absent; this verifies vectors and future order.
const fs=require('fs'),path=require('path'),vm=require('vm'),assert=require('assert');
let out=process.argv[2];if(!out)throw Error('Usage: node replay_source.cjs OUTPUT_WORK_DIRECTORY');
const resolved=p=>fs.existsSync(p)?fs.realpathSync(p):path.join(resolved(path.dirname(p)),path.basename(p));
out=resolved(path.resolve(out));
const inside=(p,root)=>{const r=path.relative(root,p);return r===''||(!r.startsWith('..'+path.sep)&&r!=='..'&&!path.isAbsolute(r))};
for(const root of[resolved(path.join(__dirname,'..')),resolved(path.join(__dirname,'../../../assets'))])assert(!inside(out,root),'exports must stay outside reference fixtures/assets');
for(const name of['recipes.json','traces.bin','traces.json']){const p=path.join(out,name);assert(!fs.lstatSync(p,{throwIfNoEntry:false}),'use a new work directory');assert(inside(resolved(p),out),'export escaped intended work directory')}
const evidence=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json'),'utf8'));
const E=Object.fromEntries(evidence.evidence.map(e=>[e.id,e.source]));
class Future{constructor(value,ready=false){this.value=value;this.ready=ready;this.callbacks=[]}handle(f){if(this.ready)f(this.value);else this.callbacks.push(f);return this}trigger(v){if(this.ready)return;this.ready=true;this.value=v;for(const f of this.callbacks.splice(0))f(v)}}
class Signal{constructor(){this.handlers={invoke:v=>{for(const c of this.cells.slice())if(c.active)c.f(v);this.cells=this.cells.filter(c=>c.active)}};this.cells=[]}listen(f){const c={f,active:true};this.cells.push(c);return{cancel:()=>c.active=false}}}
function Vector(x,y,z,w){Object.assign(this,{x,y,z,w})}
const done=v=>new Future(v,true);
const G={map:(f,fn)=>{const r=new Future;f.handle(v=>r.trigger(fn(v)));return r},inParallel:fs=>{const r=new Future,values=[];let n=fs.length;if(!n)r.trigger(values);fs.forEach((f,i)=>f.handle(v=>{values[i]=v;if(!--n)r.trigger(values)}));return r}};
const S={Math,G,Nt:{},z1:{nextTime:(signal,predicate)=>{const f=new Future;const c=signal.listen(v=>{if(!predicate||predicate(v))f.trigger(v)});f.handle(()=>c.cancel());return f}},Un:{remove:(a,x)=>{const i=a.indexOf(x);if(i>=0)a.splice(i,1)}},ve:{clone:v=>new Vector(v.x,v.y,v.z,v.w),fromBacking:x=>x,fromVector4:x=>x,set:(x,y,n=false)=>{for(const k of['x','y','z','w'])x[k]=x[k]!=null||n?y[k]:null;return x}},be:Vector,Y:Vector,
  oh:{Instant:(...args)=>args,MultiplyAdd:(...args)=>args},ja:function(resource){this.resource=resource},Hh:{TileCharacters:atlas=>atlas},th:{atlases:{digits:'digits',digits_winline:'digits_winline'}},eo:{Always:0},Sh:function(){},ah:function(){},rh:function(){},
  we:{Position:v=>({channel:0,v}),Scale:v=>({channel:2,v}),Color:v=>({channel:3,v})},Ud:config=>config,qf:{ReelWinFilter:x=>x},ug:new Proxy({},{get:()=>(()=>({}))}),I_:'IdleState',y:()=>{},k:()=>{},S:()=>{},B:{},C:{},te:()=>{},x:{},v:{},d:{},g:{},w:{},p:{},f:{},m:{},A:{},J:{},_:{},c:{}};
vm.createContext(S);const ev=s=>vm.runInContext('('+s+')',S);
S.gd=ev(E.text_config_constructor);S.ye=ev(E.vector_tween_ctor);
S.ye.prototype.clone=function(){return new S.ye(S.ve.clone(this.to),this.from==null?null:S.ve.clone(this.from),this.delay,this.duration,this.time,this.curve,this.relative,this.curveDuration,this.repeat,this.onUpdate,this.onRepeat)};
for(const name of['tween','setupTween','cancelUsedAxis','update'])S.Nt[name]=ev(E['nt_'+name]);
function curve(curve){const text=curve.toString();if(text.includes('Math.exp'))return 3;if(text.includes('-e*(e-2)'))return 1;if(text.includes('e*e'))return 2;for(const x of[0,.13,.5,.99,1])assert.equal(curve(x),x);return 0}
const fields=v=>v==null?null:['x','y','z','w'].map(k=>v[k]??null);
const recipes=[];
for(let index=0;index<11;index++){
 S.b=new Vector(0,0,.1);if([5,6,8,9,10].includes(index))S.b=ev(E['multiplied_style_'+index]);
 const config=ev(E['text_registration_'+index]);
 const encode=list=>list.map(({channel,v})=>{assert(!v.relative&&!v.repeat&&v.curveDuration==null&&!v.onUpdate&&!v.onRepeat);return{channel,to:fields(v.to),from:fields(v.from),delay:v.delay,duration:v.duration,curve:curve(v.curve)}});
 recipes.push({index,config,start:encode(config.startTweens),end:encode(config.endTweens)});
}
function run(recipe,deltas,endFrame){
 const vector=values=>Object.assign(new Vector(...values),{_active:[],_scheduled:[],tweenSignal:new Signal});
 const object={scale:vector([1,1,1,1]),color:vector([1,1,1,1]),updateComplete:new Signal};
 let events=[],id=0;
 const update=dt=>{S.Nt.update(object.scale,dt);S.Nt.update(object.color,dt);object.updateComplete.handlers.invoke(null)};
 function begin(list){const group=++id;const futures=list.map(t=>S.Nt.tween(t.channel===2?object.scale:object.color,t.v));update(0);G.inParallel(futures).handle(values=>S.z1.nextTime(object.updateComplete).handle(()=>events.push({group,success:!values.includes(false)})))}
 const snapshot=()=>{const r={scale:fields(object.scale),color:fields(object.color),events};events=[];return r};
 begin(recipe.config.startTweens);const frames=[snapshot()];
 for(let frame=1;frame<=90;frame++){if(frame===endFrame)begin(recipe.config.endTweens);update(deltas[(frame-1)%deltas.length]);frames.push(snapshot())}
 assert(frames.some(f=>f.events.some(e=>e.group===2)),JSON.stringify({variant:recipe.index,deltas,endFrame}));return{variant:recipe.index,deltas,endFrame,frames};
}
const cases=[];for(const recipe of recipes)for(const dt of[[.016],[.04],[.013,.031,.002]])for(const end of[8,30])cases.push(run(recipe,dt,end));
const bytes=[Buffer.from('WTWN\x01\x00\x00\x00','binary')];
const u8=n=>bytes.push(Buffer.from([n]));const f64=n=>{const b=Buffer.alloc(8);b.writeDoubleLE(n);bytes.push(b)};
u8(cases.length);
for(const c of cases){u8(c.variant);u8(c.deltas.length);for(const d of c.deltas)f64(d);u8(c.endFrame);u8(c.frames.length);for(const f of c.frames){for(const v of[...f.scale,...f.color])f64(v);u8(f.events.length);for(const e of f.events){u8(e.group);u8(Number(e.success))}}}
fs.mkdirSync(out,{recursive:true});
fs.writeFileSync(path.join(out,'recipes.json'),JSON.stringify(recipes.map(({config,...r})=>r),null,2)+'\n');
fs.writeFileSync(path.join(out,'traces.bin'),Buffer.concat(bytes));
fs.writeFileSync(path.join(out,'traces.json'),JSON.stringify({source_sha256:evidence.source_sha256,scope:'Literal Nt + all11 authored start/end recipes; z.tween eager update(0), join then next updateComplete reproduced; no text geometry/controller/GPU claim',cases},null,2)+'\n');
console.log(JSON.stringify({passed:true,recipes:recipes.length,cases:cases.length,frames:cases.reduce((n,c)=>n+c.frames.length,0)}));
