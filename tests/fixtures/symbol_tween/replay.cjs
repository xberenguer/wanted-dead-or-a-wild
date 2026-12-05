// Original Nt vectors plus xd.calculateTweenData, using the actual captured Wanted recipes.
// No renderer, GPU, target lookup, presentation-owner or game clock claim.
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const {capture}=require('../renderer_admission/setup.cjs');
const evidence=JSON.parse(fs.readFileSync(path.join(__dirname,'../text_tween/source.json')));
const E=Object.fromEntries(evidence.evidence.map(e=>{return[e.id,e.source]}));
const source=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json')));
for(const [id,sha]of Object.entries(source.reused_text_tween_sha256))assert.equal(crypto.createHash('sha256').update(E[id]).digest('hex'),sha);
for(const e of Object.values(source.functions))assert.equal(crypto.createHash('sha256').update(e.source).digest('hex'),e.sha256);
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

const captured=capture();
const fields=v=>['x','y','z','w'].map(k=>v[k]);
const channels={Scale:2,Color:3};
const recipes=[4,5,6,119,120,121,122,123,124,125].map(id=>captured.specs[id].config.tweens.map(t=>({_hx_index:channels[t.kind],v:t.args[0]})));
captured.sandbox.ve.clone=v=>new captured.sandbox.be(v.x,v.y,v.z,v.w);
captured.sandbox.ye.prototype.clone=function(){return new captured.sandbox.ye(captured.sandbox.ve.clone(this.to),this.from==null?null:captured.sandbox.ve.clone(this.from),this.delay,this.duration,this.time,this.curve,this.relative,this.curveDuration,this.repeat,this.onUpdate,this.onRepeat)};
captured.sandbox.we=Object.fromEntries(Object.entries(channels).map(([name,index])=>[name,v=>({_hx_index:index,v})]));
const calculate=captured.fn(source.functions.calculateTweenData.source);
const bytes=[Buffer.from('STWN\x01\0\0\0','binary')];
const u8=n=>bytes.push(Buffer.from([n]));const u16=n=>{const b=Buffer.alloc(2);b.writeUInt16LE(n);bytes.push(b)};const f64=n=>{const b=Buffer.alloc(8);b.writeDoubleLE(n);bytes.push(b)};
let cases=0,frames=0,completions=0;
u8(120);
for(let index=0;index<10;index++)for(const [di,deltas]of [[.016],[.04],[.013,.031,.002]].entries())for(let scenario=0;scenario<4;scenario++){
 const delay=[0,.07,.23][di],initial=scenario===1?[.7,1.4,.8,1,.2,.6,1.7,.5]:Array(8).fill(1);
 const vector=values=>Object.assign(new Vector(...values),{_active:[],_scheduled:[],tweenSignal:new Signal});
 const object={scale:vector(initial.slice(0,4)),color:vector(initial.slice(4)),updateComplete:new Signal};
 let events=[],id=0;
 const update=dt=>{S.Nt.update(object.scale,dt);S.Nt.update(object.color,dt);object.updateComplete.handlers.invoke(null)};
 const begin=list=>{const group=++id,futures=list.map(t=>S.Nt.tween(t._hx_index===2?object.scale:object.color,t.v));update(0);G.inParallel(futures).handle(values=>S.z1.nextTime(object.updateComplete).handle(()=>events.push({group,success:!values.includes(false)})))};
 const batch=calculate(recipes[index],delay);
 u8(index);u8(scenario);u8(deltas.length);deltas.forEach(f64);f64(delay);initial.forEach(f64);f64(batch.duration);u16(181);
 begin(batch.tweens);
 for(let frame=0;frame<=180;frame++){
  if(frame===5&&scenario===1){Object.assign(object.scale,new Vector(1.8,.3,.9,1));Object.assign(object.color,new Vector(.9,.1,.4,.7))}
  if(frame===8&&scenario===2)begin(calculate(recipes[7],0).tweens);
  if(frame===8&&scenario===3)begin([]);
  if(frame>0)update(deltas[(frame-1)%deltas.length]);
  [...fields(object.scale),...fields(object.color)].forEach(f64);u8(events.length);for(const e of events){u8(e.group);u8(Number(e.success));completions++}events=[];frames++;
 }
 assert(!object.scale._active.length&&!object.scale._scheduled.length&&!object.color._active.length&&!object.color._scheduled.length);cases++;
}
const data=Buffer.concat(bytes),report={source_sha256:source.source_sha256,scope:'Actual10 authored recipes; literal Nt and calculateTweenData, eager update(0), completion joins and next object update; controlled scale/color targets, future/signal adapters, no draw/owner/physical claim',cases,frames,completions,sha256:crypto.createHash('sha256').update(data).digest('hex')};
if(process.argv[2]){
 const dest=path.resolve(process.argv[2]),real=p=>fs.existsSync(p)?fs.realpathSync(p):path.join(real(path.dirname(p)),path.basename(p));
 const work=real(path.resolve(__dirname,'../../../../../work/symbol-tweens')),resolved=real(dest);assert(resolved.startsWith(work+path.sep));assert(!fs.existsSync(dest));fs.mkdirSync(dest,{recursive:true});fs.writeFileSync(path.join(dest,'traces.bin'),data);fs.writeFileSync(path.join(dest,'traces.json'),JSON.stringify(report,null,2)+'\n');
}else{assert.deepEqual(data,fs.readFileSync(path.join(__dirname,'traces.bin')));assert.deepEqual(report,JSON.parse(fs.readFileSync(path.join(__dirname,'traces.json'))))}
console.log(JSON.stringify(report));
