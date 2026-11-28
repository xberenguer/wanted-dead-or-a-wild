'use strict';
const fs=require('fs'),path=require('path'),vm=require('vm'),crypto=require('crypto'),assert=require('assert');
const ROOT=path.resolve(__dirname,'../../../assets/winfx'),OUT=fs.realpathSync(process.argv[2]);
for(const forbidden of [path.join(__dirname,'../..'),path.join(__dirname,'../../../assets')])assert(path.relative(fs.realpathSync(forbidden),OUT).startsWith('..'+path.sep));
for(const name of ['lifecycle-source.bin','lifecycle-summary.json'])assert(!fs.lstatSync(path.join(OUT,name),{throwIfNoEntry:false}));
const doc=JSON.parse(fs.readFileSync(path.join(__dirname,'registration-source.json')));
for(const f of Object.values(doc.functions))assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
const append=`
const methods=${JSON.stringify(doc.functions)};
const method=name=>vm.runInContext('('+methods[name].source+')',sandbox);
class LeafFuture{
 constructor(){this.resolved=false;this.value=undefined;this.callbacks=[]}
 handle(f){if(this.resolved)f(this.value);else this.callbacks.push(f);return this}
 trigger(v){if(this.resolved)return;this.resolved=true;this.value=v;for(const f of this.callbacks.splice(0))f(v)}
 resolve(v){this.trigger(v)}eager(){return this}
}
class LeafSignal{constructor(){this.listeners=[];this.handlers={invoke:e=>{for(const f of [...this.listeners])f(e)}}}}
const immediate=v=>{const f=new LeafFuture;f.trigger(v);return f};
sandbox.B1=LeafFuture;sandbox.S1=function(v){return immediate(v)};sandbox.k1=function(v){return v};
sandbox.G={NOISE:immediate(null),map:(a,fn)=>{const f=new LeafFuture;a.handle(v=>f.trigger(fn(v)));return f},inParallel:a=>{a=a.filter(x=>x!=null);const f=new LeafFuture,values=Array(a.length);let n=a.length;if(!n)f.trigger(values);a.forEach((v,i)=>v.handle(x=>{values[i]=x;if(!--n)f.trigger(values)}));return f}};
sandbox.z1={nextTime:(signal,predicate)=>{const f=new LeafFuture;const listener=e=>{if(!predicate||predicate(e)){sandbox.Un.remove(signal.listeners,listener);f.trigger(e)}};signal.listeners.push(listener);return f}};
sandbox.Un={remove:(a,v)=>{const at=a.indexOf(v);if(at>=0)a.splice(at,1)}};
sandbox.lt={sub:(a,b)=>a-b,leq:(a,b)=>a<=b};
sandbox.ve={fromBacking:v=>v,clone:v=>({...v}),set:(a,b)=>Object.assign(a,b),fromVector4:v=>v};sandbox.Y=function(x,y,z,w){Object.assign(this,{x,y,z,w})};
sandbox.Nt={tween:method('nt_tween'),setupTween:method('nt_setupTween'),cancelUsedAxis:method('nt_cancelUsedAxis'),update:method('nt_update')};
sandbox.ye.prototype.clone=method('tween_clone');
sandbox.de={prototype:{update:method('shader_update'),tween:method('shader_tween')}};
sandbox.Kc={prototype:{update:method('component_update')}};
sandbox.nd=method('instance_ctor');sandbox.rl={id:method('key')};sandbox.ir={__cast:x=>x};sandbox.nr={thrown:v=>Error(v)};
sandbox.Mh=function(){};sandbox.id=function(){};sandbox.V_=function(line,winLineSize){Object.assign(this,{line,winLineSize})};
sandbox.Kg={None:{_hx_index:1}};sandbox.jf={AreaWin:()=>({})};sandbox.z={resetTween:()=>{}};
sandbox.sr={each:(a,fn)=>a.forEach(fn),at:(a,ids)=>ids.map(i=>a[i]),filterNull:a=>a.filter(x=>x!=null),pushIf:(a,yes,v)=>{if(yes)a.push(v)},reduce:(a,fn,seed)=>a.reduce(fn,seed)};
sandbox.Vn={empty:a=>a.length===0,has:(a,v)=>a.includes(v)};sandbox.tr={parseInt:parseInt,string:String};
sandbox.el=class{constructor(w,h,data){this.mW=w;this.mH=h;this.mData=data}getValArea(){return{x:0,y:0,w:5,h:5}}};
sandbox.W_.Full={_hx_index:0};
const shaderEnum=sandbox.U_.Shader;sandbox.U_.Shader=(...args)=>({_hx_index:2,...shaderEnum(...args)});
let uid=0;
class MaterialMap{
 constructor(){this.h={__keys__:{}}}
 set(k,v){if(k.__id__==null)k.__id__=++uid;this.h.__keys__[k.__id__]=k;this.h[k.__id__]=v}
 get(k){return this.h[k.__id__]}
 remove(k){const yes=this.h.__keys__[k.__id__]!=null;delete this.h.__keys__[k.__id__];delete this.h[k.__id__];return yes}
 keys(){const a=Object.keys(this.h.__keys__).map(k=>this.h.__keys__[k]);let i=0;return{hasNext:()=>i<a.length,next:()=>a[i++]}}
 copy(){const m=new MaterialMap;for(const k of Object.keys(this.h.__keys__))m.set(this.h.__keys__[k],this.h[k]);return m}
}
sandbox.Y1=m=>{const a=Object.values(m.h);let i=0;return{hasNext:()=>i<a.length,next:()=>a[i++]}};
sandbox.He=class{add(a){this.comp=a;a.owner=this;return this}};
const parts=[Buffer.from('WLINLC01')],records=[];let ctx;
const u8=n=>parts.push(Buffer.from([n])),u16=n=>{const b=Buffer.alloc(2);b.writeUInt16LE(n);parts.push(b)},f64=n=>{const b=Buffer.alloc(8);b.writeDoubleLE(n);parts.push(b)};
function poseTable(){return ctx.shaders.map(s=>[s._tweenVector.x,s._tweenVector.y,s.progress__,s.direction__.x])}
function table(values){
 const unique=[],ids=[],keys=new Map;
 for(const row of values){const b=Buffer.alloc(32);row.forEach((v,i)=>b.writeDoubleLE(v,i*8));const key=b.toString('hex');let id=keys.get(key);if(id==null){id=unique.length;keys.set(key,id);unique.push(row)}ids.push(id)}
 u8(unique.length);for(const row of unique)row.forEach(f64);ids.forEach(u8);
}
function flags(){return Number(ctx.instance.showTrigger.resolved)|(Number(ctx.ending)<<1)|(Number(ctx.erasing)<<2)|(Number(ctx.gate)<<3)|(Number(ctx.instance.completeTrigger.resolved)<<4)|(Number(ctx.owner.children.length>0)<<5)}
function event(kind){ctx.events.push({kind,where:ctx.where,flags:flags(),poses:poseTable()})}
sandbox.W={createInstance:(type,args)=>{
 if(type===sandbox.xr){
  const shader={_tweenVector:{x:0,y:1,z:0,w:0,_active:[],_scheduled:[],tweenSignal:new LeafSignal},time__:0,progress__:0,direction__:{x:1},set_x(v){this.progress__=v},set_y(v){this.direction__.x=Math.round(v<-1?-1:v>1?1:v)},set_z(){},set_w(){},tween:method('shader_tween')};
  shader.fixtureIndex=ctx.shaders.length;ctx.shaders.push(shader);
  shader.update=dt=>{ctx.where=shader.fixtureIndex;ctx.updates.push(ctx.where);method('shader_update').call(shader,dt);ctx.where=255};return shader;
 }
 assert.equal(type,sandbox.Sa);
 const material={passes:{addShader(s){this.shader=s},getShader(){return this.shader}}};
 return{object:{object:{flags:0,setTransform(){}}},get_material:()=>material};
}};
const cadences=[[.016],[.048],[.013,.031,.002]];
u16(7*2*5*3*3);
for(let variant=0;variant<7;variant++)for(const paths of [1,15])for(const winCount of [0,3,5,6,75])for(const cadence of cadences)for(let policy=0;policy<3;policy++){
 uid=0;ctx={shaders:[],where:255,ending:false,erasing:false,gate:false,events:[],updates:[],timers:0,owner:{children:[],addChild(e){this.children.push(e);e.parent=this},removeChild(e){sandbox.Un.remove(this.children,e);e.parent=null}}};
 const entry=evidence.winline_registrations[variant];vm.runInContext(entry.filters_source,sandbox);const config=vm.runInContext(entry.source,sandbox);
 config.config.lines=Array.from({length:15},(_,i)=>Array(5).fill(i<paths?0:4));
 const actor={_config:config.config,_configDuration:config.duration,_instances:{h:{}},_materials:new MaterialMap,_scheduled:[],_predicates:[],_shadersEnabled:false,
 _model:{get_width:()=>5,get_height:()=>5,visibleSymbols:{},activePresentations:[],owner:ctx.owner},filter:()=>true,get_name:()=> 'literal-line',
 _lines:Array.from({length:15},(_,i)=>({fixtureIndex:i,splineRateInterpolation:{}})),
 getMidPoints:(curve,length)=>Array.from({length:length-1},(_,segment)=>({path:curve.fixtureIndex,segment})),
 tweenWinline(){throw Error('Unexpected outer tweens in ordinary shader configs')},
 };
 for(const name of ['start','update','end','clear','removeInstance','tweenWinlineShader','createWinlineSegment','createWinlineAsset','getLinesFromWin'])actor[name]=method('line_'+name);
 actor.createInstance=method('base_createInstance');actor.getInstance=method('base_getInstance');
 const remove=actor.removeInstance;actor.removeInstance=function(...args){ctx.erasing=true;return remove.apply(this,args)};
 actor.after=function(seconds){const f=method('after').call(this,seconds);f.handle(()=>ctx.timers++);return f};
 const win={symbol:'3',mask:'11111'+'0'.repeat(20),count:String(winCount),winAmount:'100',baseWinAmount:'100',winMultipliers:null,paylineIds:[],pos:null};
 const gate=actor.start(win,{},null,null,sandbox.Kg.None,()=>{});ctx.instance=actor.getInstance(win);assert(ctx.instance);ctx.instance.completeTrigger.handle(()=>event(1));
 gate.handle(()=>{ctx.gate=true;event(0);if(policy===0){ctx.ending=true;for(let i=0;i<8;i++)actor.end(win)}});
 const actualPaths=ctx.shaders.length/4;assert.equal(actualPaths,winCount>0&&winCount<=5?paths:0);const initial={events:ctx.events,flags:flags(),poses:poseTable()};const frames=[];
 for(let frame=0;frame<120;frame++){
  ctx.events=[];ctx.updates=[];ctx.timers=0;ctx.where=255;
  if((frame===1&&policy===1)||(frame===0&&policy===2)){ctx.ending=true;for(let i=0;i<(policy===1?3:8);i++)actor.end(win)}
  
  actor.update(cadence[frame%cadence.length]);
  frames.push({timers:ctx.timers,updates:ctx.updates,events:ctx.events,flags:flags(),poses:poseTable()});
  if(ctx.instance.completeTrigger.resolved)break;
 }
 u8(variant);u8(paths);u8(winCount);u8(actualPaths);u8(policy);u8(cadence.length);u16(frames.length);cadence.forEach(f64);
 u8(initial.events.length);u8(initial.flags);for(const e of initial.events){u8(e.kind);u8(e.where);u8(e.flags);table(e.poses)}table(initial.poses);
 for(const frame of frames){u8(frame.timers);u8(frame.updates.length);u8(frame.events.length);u8(frame.flags);frame.updates.forEach(u8);for(const e of frame.events){u8(e.kind);u8(e.where);u8(e.flags);table(e.poses)}table(frame.poses)}
 records.push({variant,paths,winCount,actualPaths,policy,cadence,frames:frames.length,callbacks:initial.events.length+frames.reduce((n,f)=>n+f.events.length,0)});
}
const data=Buffer.concat(parts);fs.writeFileSync(${JSON.stringify(path.join(OUT,'lifecycle-source.bin'))},data);
fs.writeFileSync(${JSON.stringify(path.join(OUT,'lifecycle-summary.json'))},JSON.stringify({scope:${JSON.stringify(doc.scope)},cases:records},null,2)+'\\n');
console.log(JSON.stringify({cases:records.length,frames:records.reduce((n,c)=>n+c.frames,0),callbacks:records.reduce((n,c)=>n+c.callbacks,0),bytes:data.length,sha256:crypto.createHash('sha256').update(data).digest('hex')}));
`;
const setup=fs.readFileSync(path.join(ROOT,'tools/source_probe_setup.cjs'),'utf8');
vm.runInNewContext(setup+append,{require,console,__dirname:ROOT,Buffer});
