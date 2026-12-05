'use strict';
const fs=require('fs'),path=require('path'),vm=require('vm'),crypto=require('crypto'),assert=require('assert');
const ROOT=path.resolve(__dirname,'../../../assets/winfx'),OUT=fs.realpathSync(process.argv[2]);
for(const forbidden of [path.join(__dirname,'../..'),path.join(__dirname,'../../../assets')])assert(path.relative(fs.realpathSync(forbidden),OUT).startsWith('..'+path.sep));
for(const name of ['source-owners.bin','source-summary.json'])assert(!fs.lstatSync(path.join(OUT,name),{throwIfNoEntry:false}));
const prior=JSON.parse(fs.readFileSync(path.join(__dirname,'../line_presentation/registration-source.json'))),own=JSON.parse(fs.readFileSync(path.join(__dirname,'../line_owners/source.json')));
const doc={scope:own.scope+' Full-grid extension: declared native15-path table, all25 cells selected, one16ms cadence, replacement/reentrant policies0,2,5.',functions:{...prior.functions,...own.functions}};
for(const f of Object.values(doc.functions))assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
const fullInputs=JSON.parse(fs.readFileSync(path.join(__dirname,'inputs.json')));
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
const MaterialMap=method('map_ctor');for(const k of ['set','get','remove','keys','copy'])MaterialMap.prototype[k]=method('map_'+k);
sandbox.Y1=m=>{const a=Object.values(m.h);let i=0;return{hasNext:()=>i<a.length,next:()=>a[i++]}};
sandbox.He=class{add(a){this.comp=a;a.owner=this;return this}};
const fixtureOut=${JSON.stringify(OUT)};
sandbox.d={$haxeUID:100};
sandbox.ox=class{constructor(a){this.a=a;this.i=0}hasNext(){return this.i<this.a.length}next(){return this.a[this.i++]}};
sandbox.Xg=MaterialMap;
sandbox.m1={reduce:(m,f,seed)=>Object.entries(m.h).reduce((a,[k,v])=>f(a,{_0:k,_1:v}),seed)};
const parts=[Buffer.from('WLOWN002')],records=[];let ctx;
const u8=n=>parts.push(Buffer.from([n])),u16=n=>{const b=Buffer.alloc(2);b.writeUInt16LE(n);parts.push(b)},u64=n=>{const b=Buffer.alloc(8);b.writeBigUInt64LE(n);parts.push(b)},f64=n=>{const b=Buffer.alloc(8);b.writeDoubleLE(n);parts.push(b)};
sandbox.W={createInstance:method('type_create')};
sandbox.Ml={fromColor:()=>({})};sandbox.Je={NONE:{_hx_index:4}};
sandbox.F=function(){ctx.component=this;this.object={object:{flags:0,setTransform(t){this.transform=t}},addChild(){}}};
sandbox.Mh=method('tile_target_ctor');sandbox.Mh.prototype={setTile:method('tile_set'),get_material(){return this.tileElement.get_material()}};
sandbox.Sa=method('tile_component_ctor');sandbox.Sa.prototype=Object.create(sandbox.Mh.prototype);sandbox.Sa.prototype.createElement=method('tile_create_element');
sandbox.Yu=method('tile_config_ctor');sandbox.z.init=()=>{};sandbox.zt=function(){this.object={flags:0}};
sandbox.qa=function(){this.addChild=()=>{}};
sandbox.xt=function(){this.h={}};sandbox.Kn=function(){this.fixtureIndex=ctx.materials.length;this.record=ctx.calls.at(-1);this.component=ctx.component;ctx.materials.push(this);this.passes={set_depthTest(){},set_blendMode(){},addShader:s=>{this.shader=s;s.material=this},getShader:()=>this.shader};for(const name of ['setDiffuse','set_normalMap','set_props','set_blendMode','set_receiveShadows','set_castShadows','setFixedWidth','setFixedHeight'])this[name]=()=>{};this.getDefaultProps=()=>({});ctx.extra.set({},null)};
sandbox.au=method('material_ctor');sandbox.au.create=method('material_create');sandbox.ju=method('tile_element_ctor');sandbox.ju.create=method('tile_element_create');
sandbox.ju.prototype={set_mesh(m){this.mesh=m},get_mesh(){return this.mesh},get_material(){return this.mesh.material},position(){},createMeshDefault(material){return{material,scaleX:1,scaleY:1,scaleZ:1,flags:0}}};
sandbox.xr=function(){Object.assign(this,{_tweenVector:{x:0,y:1,z:0,w:0,_active:[],_scheduled:[],tweenSignal:new LeafSignal},time__:0,progress__:0,direction__:{x:1},fixtureIndex:ctx.shaders.length});ctx.shaders.push(this)};
sandbox.xr.prototype={set_x(v){this.progress__=v},set_y(v){this.direction__.x=Math.round(v<-1?-1:v>1?1:v)},set_z(){},set_w(){},tween:method('shader_tween'),update(dt){const before=ctx.where;ctx.where=this.fixtureIndex;ctx.updates.push(ctx.where);method('shader_update').call(this,dt);ctx.where=before}};
function table(values){const unique=[],ids=[],keys=new Map;for(const row of values){const b=Buffer.alloc(32);row.forEach((v,i)=>b.writeDoubleLE(v,i*8));const key=b.toString('hex');let id=keys.get(key);if(id==null){id=unique.length;keys.set(key,id);unique.push(row)}ids.push(id)}u16(values.length);u16(unique.length);for(const row of unique)row.forEach(f64);ids.forEach(u16)}
function state(){
 const instance=ctx.ledger.map(r=>{let flags=0,attached=0n,members=0n;const a=ctx.actors[r.bank],i=r.instance;if(i){flags=1|Number(i.showTrigger.resolved)*2|Number(r.trigger.resolved)*4|Number(i.completeTrigger.resolved)*8|Number(a.getInstance(r.win)===i)*16|Number(ctx.active.includes(i))*32|Number(r.finished)*64;for(const m of ctx.materials.filter(m=>m.record===r)){const p=m.component.object.object.transform,bit=1n<<BigInt(p.path*4+p.segment);if(m.component.owner&&m.component.owner.parent)attached|=bit;if(a._materials.get(m)?.includes(m.shader))members|=bit}}return{flags,attached,members,run:i==null?null:i.runDuration}});
 const maps=ctx.actors.map(a=>{const out=[],keys=a._materials.keys();while(keys.hasNext())out.push(keys.next().fixtureIndex);return out});
 return{instance,maps,durations:ctx.actors.map(a=>method('base_max_duration').call(a)),active:ctx.active.map(i=>i.fixtureRecord.id),attached:ctx.owner.children.map(o=>o.comp.get_material().fixtureIndex),poses:ctx.shaders.map(s=>[s._tweenVector.x,s._tweenVector.y,s.progress__,s.direction__.x])};
}
function writeState(s){u8(s.instance.length);for(const i of s.instance){u8(i.flags);u64(i.attached);u64(i.members);u8(i.run==null?0:1);if(i.run!=null)f64(i.run)}s.durations.forEach(f64);for(const ids of [s.maps[0],s.maps[1],s.active,s.attached]){u16(ids.length);ids.forEach(u16)}table(s.poses)}
function event(kind,r,path=255){const e={kind,id:r.id,path,where:ctx.where,state:state()};ctx.events.push(e);if(ctx.policy===2&&r.id===0&&kind===0&&!ctx.gateAction){ctx.gateAction=true;start(0,0)}if((ctx.policy===2||ctx.policy===3)&&r.id===0&&kind===1&&!ctx.removeAction){ctx.removeAction=true;start(0,0)}if(ctx.policy===6&&r.id===0&&kind===0&&!ctx.gateAction){ctx.gateAction=true;ctx.actors[0].clear();start(0,1)}}
function win(bank,role,alt){return{symbol:'3',mask:'1'.repeat(25),count:String(bank===0&&role===0?(ctx.policy===7?0:ctx.policy===8?75:5):5),winAmount:String(role===1?101:100),baseWinAmount:'100',winMultipliers:alt?[0]:null,paylineIds:[],pos:null}}
function start(bank,role){const r={bank,id:ctx.ledger.length,win:win(bank,role,ctx.ledger.length%2===0),instance:null,trigger:null,finished:false};ctx.ledger.push(r);ctx.calls.push(r);let area=0;const gate=ctx.actors[bank].start(r.win,{},null,null,sandbox.Kg.None,()=>{const path=area++;event(2,r,path);if(ctx.policy===5&&r.id===0&&path===(ctx.paths===1?0:1)&&!ctx.nested){ctx.nested=true;start(0,1);start(1,1)}});assert(gate);assert(r.instance);r.finished=true;ctx.calls.pop();gate.handle(()=>event(0,r));return r}
function end(role=0){ctx.actors[0].end(win(0,role,false))}
function writeFrame(frame){u16(frame.updates.length);frame.updates.forEach(u16);u16(frame.events.length);for(const e of frame.events){u8(e.kind);u8(e.id);u8(e.path);u16(e.where);writeState(e.state)}writeState(frame.state)}
const cadences=[[.016]];u16(7*1*1*3);
for(let variant=0;variant<7;variant++)for(const paths of [15])for(const cadence of cadences)for(const policy of [0,2,5]){
 ctx={paths,policy,calls:[],component:null,actors:[],materials:[],shaders:[],ledger:[],active:[],where:65535,updates:[],events:[],extra:new MaterialMap,owner:{children:[],addChild(e){this.children.push(e);e.parent=this},removeChild(e){sandbox.Un.remove(this.children,e);e.parent=null}}};
 for(const which of [variant,(variant+1)%7]){
  const entry=evidence.winline_registrations[which];vm.runInContext(entry.filters_source,sandbox);const config=vm.runInContext(entry.source,sandbox);config.config.lines=${JSON.stringify(fullInputs.lines)};assert.equal(config.config.lines.length,15);assert(config.config.lines.every(r=>r.length===5&&r.every(v=>Number.isInteger(v)&&v>=0&&v<5)));
  const actor={_config:config.config,_configDuration:config.duration,_instances:{h:{}},_materials:new MaterialMap,_scheduled:[],_predicates:[],_shadersEnabled:false,_model:{get_width:()=>5,get_height:()=>5,visibleSymbols:{},activePresentations:ctx.active,owner:ctx.owner},filter:()=>true,get_name:()=>'literal-owner',_lines:Array.from({length:15},(_,i)=>({fixtureIndex:i,splineRateInterpolation:{}})),getMidPoints:(curve,length)=>Array.from({length:length-1},(_,segment)=>({path:curve.fixtureIndex,segment})),tweenWinline(){throw Error('Unexpected ordinary outer tween')}};
  for(const name of ['start','update','end','clear','removeInstance','tweenWinlineShader','createWinlineSegment','createWinlineAsset','getLinesFromWin'])actor[name]=method('line_'+name);
  actor.createInstance=function(...args){const i=method('base_createInstance').apply(this,args),r=ctx.calls.at(-1);r.instance=i;r.trigger=i.trigger;i.fixtureRecord=r;i.completeTrigger.handle(()=>event(1,r));return i};actor.getInstance=method('base_getInstance');actor.after=method('after');ctx.actors.push(actor);
 }
 start(0,0);start(1,0);const initial={updates:ctx.updates,events:ctx.events,state:state()},frames=[];
 for(let frame=0;frame<80;frame++){
  ctx.updates=[];ctx.events=[];
  if(policy===0&&frame===1)start(0,0);
  if(policy===0&&frame===30)end();
  if(policy===1&&frame===40)start(0,0);
  if(policy===1&&frame===60)end();
  if(policy===3&&frame===30){end();end()}
  if(policy===4&&frame===1)start(0,0);
  if(policy===4&&frame===2)ctx.actors[0].clear();
  if(policy===4&&frame===3)start(0,1);
  if(policy===5&&frame===10)end();
  if(policy===5&&frame===11)end(1);
  if((policy===7||policy===8)&&frame===1)start(0,0);
  if((policy===7||policy===8)&&frame===4)end();
  const order=policy%2?[1,0]:[0,1];for(const bank of order)ctx.actors[bank].update(cadence[frame%cadence.length]);
  frames.push({updates:ctx.updates,events:ctx.events,state:state()});
 }
 u8(variant);u8((variant+1)%7);u8(paths);u8(policy);u8(cadence.length);u16(frames.length);cadence.forEach(f64);writeFrame(initial);frames.forEach(writeFrame);
 records.push({variant,paths,policy,cadence,line_rows:ctx.actors[0]._config.lines,frames:frames.length,callbacks:initial.events.length+frames.reduce((n,f)=>n+f.events.length,0),materials:ctx.materials.length});
}
const data=Buffer.concat(parts);fs.writeFileSync(path.join(fixtureOut,'source-owners.bin'),data);const summary={cases:records.length,frames:records.reduce((n,r)=>n+r.frames,0),callbacks:records.reduce((n,r)=>n+r.callbacks,0),bytes:data.length,sha256:crypto.createHash('sha256').update(data).digest('hex'),scope:${JSON.stringify(doc.scope)},records};fs.writeFileSync(path.join(fixtureOut,'source-summary.json'),JSON.stringify(summary,null,2)+'\\n');console.log(JSON.stringify({...summary,records:undefined}));

`;
const setup=fs.readFileSync(path.join(ROOT,'tools/source_probe_setup.cjs'),'utf8');vm.runInNewContext(setup+append,{require,console,__dirname:ROOT,Buffer});
