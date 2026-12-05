const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const {S,recipes,calculate,fn,Vec,Signal}=require('./bootstrap.cjs'),D=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json'))),sha=b=>crypto.createHash('sha256').update(b).digest('hex');
assert.equal(sha(fs.readFileSync(path.join(__dirname,D.binding_source))),D.binding_source_sha256);
for(const f of Object.values(D.functions))assert.equal(sha(f.source),f.sha256);
S.Nt.cancel=fn(D.functions.cancel.source);S.Nt.cancelTween=fn(D.functions.cancel_tween.source);S.z.resetTween=fn(D.functions.reset.source);
const bytes=[Buffer.from('ZLIF\x01\0\0\0','binary')],u8=n=>bytes.push(Buffer.from([n])),u16=n=>{const b=Buffer.alloc(2);b.writeUInt16LE(n);bytes.push(b)},f64=n=>{const b=Buffer.alloc(8);b.writeDoubleLE(n);bytes.push(b)};
u8(120);let frames=0,events=0;const ids=[4,5,6,119,120,121,122,123,124,125];
for(let index=0;index<10;index++)for(const [di,deltas]of [[.016],[.04],[.013,.031,.002]].entries())for(let scenario=0;scenario<4;scenario++){
 const vector=()=>Object.assign(new Vec(0,0,0,1),{_active:[],_scheduled:[],tweenSignal:new Signal});let material={mshader:{color__:new Vec(.2,.5,.7,.9)}},scale=[.8,1.2,1],pending=[],group=0,inside=false;
 const owner={getRotationQuat:()=>({toEuler:()=>new Vec(0,0,0)})};
 const target={object:owner,position:vector(),rotation:vector(),scaling:vector(),color:vector(),custom:vector(),updateComplete:new Signal,getRotationQuat:owner.getRotationQuat,get_x:()=>0,get_y:()=>0,get_z:()=>0,getMaterials:()=>[material],set_x(){},set_y(){},set_z(){},setRotation(){},cancel:fn(D.functions.wrapper_cancel.source)};
 for(const [i,k]of ['X','Y','Z'].entries()){target['get_scale'+k]=()=>scale[i];target['set_scale'+k]=v=>scale[i]=v;}
 const values=v=>[v.x,v.y,v.z,v.w],snapshot=()=>[...values(target.scaling),...values(target.color),...scale,...values(material.mshader.color__)];
 const mark=(tag,id=0,success=false)=>pending.push({tag,id,success,state:snapshot()});
 function begin(list){const id=++group;S.z.tween(target,list).handle(success=>{mark(1,id,success);if(scenario===3&&id===1&&inside){mark(4);S.z.update(target,0);mark(5)}});mark(2,id);}
 S.z.init(target,null);const delay=[0,.07,.23][di];u8(index);u8(scenario);u8(deltas.length);deltas.forEach(f64);f64(delay);u16(181);begin(calculate(recipes[index],delay).tweens);
 for(let frame=0;frame<=180;frame++){
  if(frame===3){if(scenario===2)S.z.resetTween(target);else target.cancel(scenario===1);mark(3);}
  if(frame===4&&scenario===3){inside=true;begin(calculate(recipes[5],0).tweens);inside=false;}
  // The reentrant second begin is the actual update on frame4. Cancellation
  // and reset at frame3 advance no object clock and complete no raw future.
  if(frame>0&&frame!==3&&!(frame===4&&scenario===3))S.z.update(target,deltas[(frame-1)%deltas.length]);
  snapshot().forEach(f64);u8(pending.length);for(const e of pending){u8(e.tag);u8(e.id);u8(Number(e.success));e.state.forEach(f64);events++}pending=[];frames++;
 }
}
const data=Buffer.concat(bytes),report={cases:120,frames,events,sha256:sha(data),source_sha256:D.source_sha256,scope:'Literal zt.cancel, Nt.cancel/cancelTween, z.resetTween and target-bound z/Nt; includes reentrant update during old completion before new listener arming. Controlled source fields/future leaves; no Game or GPU claim.'};
if(process.argv[2]){const root=fs.realpathSync(path.join(__dirname,'../../../../../work/native-targets')),dest=path.resolve(process.argv[2]);assert.equal(path.dirname(dest),root);assert(!fs.lstatSync(dest,{throwIfNoEntry:false}));fs.writeFileSync(dest,data);fs.writeFileSync(dest+'.json',JSON.stringify(report,null,2)+'\n')}else{assert.deepEqual(data,fs.readFileSync(path.join(__dirname,'traces.bin')));assert.deepEqual(report,JSON.parse(fs.readFileSync(path.join(__dirname,'traces.json'))))}console.log(JSON.stringify(report));
