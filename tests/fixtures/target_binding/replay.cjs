// Literal z.init/update/tween + Nt vectors, against controlled live objects and
// material topology. Target setters and tween recipes are original functions.
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=x=>crypto.createHash('sha256').update(x).digest('hex'),D=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json')));
for(const p of Object.values(D.functions))assert.equal(sha(p.source),p.sha256);
const refs=Object.fromEntries(['nt','xd','futures'].map(k=>{const b=fs.readFileSync(path.join(__dirname,D[k].path));assert.equal(sha(b),D[k].sha256);return[k,JSON.parse(b)]}));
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
const fields=v=>['x','y','z','w'].map(k=>v[k]);let frames=0,events=0;
const bytes=[Buffer.from('ZBND\x01\0\0\0','binary')],u8=n=>bytes.push(Buffer.from([n])),u16=n=>{const b=Buffer.alloc(2);b.writeUInt16LE(n);bytes.push(b)},u32=n=>{const b=Buffer.alloc(4);b.writeUInt32LE(n);bytes.push(b)},f64=n=>{const b=Buffer.alloc(8);b.writeDoubleLE(n);bytes.push(b)};
u8(120);
for(let index=0;index<10;index++)for(const [di,deltas]of [[.016],[.04],[.013,.031,.002]].entries())for(let scenario=0;scenario<4;scenario++){
 const vector=()=>Object.assign(new Vec(0,0,0,1),{_active:[],_scheduled:[],tweenSignal:new Signal});
 const material=rgba=>({mshader:{color__:new Vec(...rgba)}}),materials=[material([.2,.5,.7,.9]),material([1.4,.8,.3,.2]),material([.4,.9,.2,.7])];let children=[0,1];
 const owner={scaleX:1,scaleY:1,scaleZ:1,flags:32770,getRotationQuat:()=>({toEuler:()=>new Vec(0,0,0)})};
 const target={object:owner,position:vector(),rotation:vector(),scaling:vector(),color:vector(),custom:vector(),updateComplete:new Signal,getRotationQuat:()=>owner.getRotationQuat(),get_x:()=>0,get_y:()=>0,get_z:()=>0,get_scaleX:()=>owner.scaleX,get_scaleY:()=>owner.scaleY,get_scaleZ:()=>owner.scaleZ,getMaterials:()=>children.map(i=>materials[i]),set_x(){},set_y(){},set_z(){},setRotation(){}};
 for(const [axis,name]of [['X','x'],['Y','y'],['Z','z']])target['set_scale'+axis]=fn(D.functions['set_'+name].source);
 function setScale(v){for(const [i,k]of['X','Y','Z'].entries())target['set_scale'+k](v[i])}
 const scene=()=>({cache:[...fields(target.scaling),...fields(target.color)],scale:[owner.scaleX,owner.scaleY,owner.scaleZ],flags:owner.flags,materials:materials.flatMap(m=>fields(m.mshader.color__)),mask:children.reduce((m,i)=>m|(1<<i),0)});
 const encode=s=>{s.cache.forEach(f64);s.scale.forEach(f64);u32(s.flags);s.materials.forEach(f64);u8(s.mask)};
 setScale([.8,1.2,1]);S.z.init(target,null);if(scenario===1)S.z.update(target,0);if(scenario===2){setScale([1.4,.6,1.1]);Object.assign(materials[0].mshader.color__,new Vec(.7,.3,.2,.4))}
 let pending=[],group=0;const begin=list=>{const id=++group;S.z.tween(target,list).handle(success=>pending.push({id,success,scene:scene()}))};
 const delay=[0,.07,.23][di];u8(index);u8(scenario);u8(deltas.length);deltas.forEach(f64);f64(delay);u16(181);begin(calculate(recipes[index],delay).tweens);
 for(let frame=0;frame<=180;frame++){
  if(scenario===3){if(frame===3)children.push(2);if(frame===5){setScale([.65,1.5,.9]);Object.assign(materials[0].mshader.color__,new Vec(.1,.2,.3,.4))}if(frame===7)children=children.filter(i=>i!==0);if(frame===8)begin(calculate(recipes[7],0).tweens);if(frame===9)children=[];if(frame===12)children=[0,2];if(frame===70){Object.assign(materials[0].mshader.color__,new Vec(.6,.7,.8,.9));Object.assign(materials[2].mshader.color__,new Vec(.2,.3,.4,.3))}}
  if(frame>0)S.z.update(target,deltas[(frame-1)%deltas.length]);encode(scene());u8(pending.length);for(const e of pending){u8(e.id);u8(Number(e.success));encode(e.scene);events++}pending=[];frames++;
 }
}
const data=Buffer.concat(bytes),report={cases:120,frames,events,sha256:sha(data),source_sha256:D.source_sha256,scope:'Literal z.init/update/tween and Nt; original recipes, scale setters and G joins; controlled fields/material list and signal/future adapters; no GPU/physical/game clock claim'};
if(process.argv[2]){const dest=path.resolve(process.argv[2]),root=fs.realpathSync(path.resolve(__dirname,'../../../../../work/target-binding'));assert(path.dirname(dest)===root);assert(!fs.lstatSync(dest,{throwIfNoEntry:false}));fs.writeFileSync(dest,data);fs.writeFileSync(dest+'.json',JSON.stringify(report,null,2)+'\n')}else{assert.deepEqual(data,fs.readFileSync(path.join(__dirname,'traces.bin')));assert.deepEqual(report,JSON.parse(fs.readFileSync(path.join(__dirname,'traces.json'))))}
console.log(JSON.stringify(report));
