// Literal z.init/update/tween + Nt vectors, against controlled live objects and
// material topology. Target setters and tween recipes are original functions.
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=x=>crypto.createHash('sha256').update(x).digest('hex'),D=JSON.parse(fs.readFileSync(path.join(__dirname,'../target_binding/source.json')));
for(const p of Object.values(D.functions))assert.equal(sha(p.source),p.sha256);
const refs=Object.fromEntries(['nt','xd','futures'].map(k=>{const b=fs.readFileSync(path.join(__dirname,'../target_binding',D[k].path));assert.equal(sha(b),D[k].sha256);return[k,JSON.parse(b)]}));
class Constant{constructor(v){this.value=v}get(){return this.value}compute(){}isComputed(){return true}underlying(){return null}}
class Future{constructor(){this.done=false;this.value=null;this.handlers=[]}getStatus(){return{_hx_index:this.done?3:1,result:new Constant(this.value)}}trigger(v){if(this.done)return;this.done=true;this.value=v;for(const h of this.handlers.slice())if(h.live)h.f(v);this.link?.cancel()}handle(f){if(this.done){f(this.value);return null}const h={live:true,f};this.handlers.push(h);return{cancel(){h.live=false}}}}
class Lazy extends Future{constructor(f){super();this.arm=f}start(){if(this.arm){const f=this.arm;this.arm=null;this.link=f(v=>this.trigger(v))}}handle(f){const h=super.handle(f);this.start();return h}eager(){this.start()}}
class Sync extends Future{constructor(v){super();this.done=true;this.value=v}getStatus(){return{_hx_index:3,result:this.value}}handle(f){this.value.compute();f(this.value.get());return null}}
class LazyValue{constructor(f,from){this.f=f;this.from=from}}
class Signal{constructor(){this.cells=[];this.handlers={invoke:v=>{for(const c of this.cells.slice())if(c.live)c.f(v);this.cells=this.cells.filter(c=>c.live)}}}listen(f){const c={live:true,f};this.cells.push(c);return{cancel:()=>c.live=false}}}
function Vec(x,y,z,w){Object.assign(this,{x,y,z,w})}
const S={Math,G:{},B1:Future,I1:Lazy,S1:Sync,k1:Constant,E1:LazyValue,T1:{get:v=>{v.compute();return v.get()}},F1:{Success:data=>({_hx_index:0,data})},R1:{orNull:v=>v.data},v1:{fromMany:hs=>({cancel(){for(const h of hs)h?.cancel()}})},Nt:{},z:{},z1:{nextTime:(s,p)=>{const f=new Future,c=s.listen(v=>{if(!p||p(v))f.trigger(v)});f.handle(()=>c.cancel());return f}},Un:{remove:(a,v)=>{const i=a.indexOf(v);if(i>=0)a.splice(i,1)}},ve:{clone:v=>new Vec(v.x,v.y,v.z,v.w),fromBacking:v=>v,fromVector4:v=>v,toVector4:v=>v,fromVector3:v=>new Vec(v.x,v.y,v.z,1),set:(v,n,force=false)=>{for(const k of['x','y','z','w'])v[k]=v[k]!=null||force?n[k]:null;return v}},be:Vec,Y:Vec,Qt:function(pos,scale,rotation,color){Object.assign(this,{pos,scale,rotation,color})},we:{Scale:v=>({_hx_index:2,v}),Color:v=>({_hx_index:3,v})}};
vm.createContext(S);const fn=s=>vm.runInContext('('+s+')',S),n=Object.fromEntries(refs.nt.evidence.map(e=>[e.id,e.source]));
S.ye=fn(n.vector_tween_ctor);S.ye.prototype.clone=function(){return new S.ye(S.ve.clone(this.to),this.from==null?null:S.ve.clone(this.from),this.delay,this.duration,this.time,this.curve,this.relative,this.curveDuration,this.repeat,this.onUpdate,this.onRepeat)};
for(const name of['tween','setupTween','cancelUsedAxis','update'])S.Nt[name]=fn(n['nt_'+name]);
for(const name of['compute','get','underlying','isComputed'])LazyValue.prototype[name]=fn(refs.futures.functions[{compute:'lazy_compute',get:'lazy_get',underlying:'lazy_underlying',isComputed:'lazy_is_computed'}[name]].source);
for(const name of['in_parallel','many','process_many','map'])S.G[{in_parallel:'inParallel',process_many:'processMany'}[name]??name]=fn(refs.futures.functions[name].source);
S.G.irreversible=fn(D.functions.irreversible.source);
for(const name of['init','tween','update'])S.z[name]=fn(D.functions[name].source);
const cap=require('../renderer_admission/setup.cjs').capture();cap.sandbox.ve.clone=v=>new cap.sandbox.be(v.x,v.y,v.z,v.w);cap.sandbox.ye.prototype.clone=S.ye.prototype.clone;
const ids=[4,5,6,119,120,121,122,123,124,125],recipes=ids.map(id=>cap.specs[id].config.tweens.map(t=>({_hx_index:t.kind==='Scale'?2:3,v:t.args[0]}))),calculate=fn(refs.xd.functions.calculateTweenData.source);

module.exports={S,recipes,calculate,fn,Vec,Signal};
