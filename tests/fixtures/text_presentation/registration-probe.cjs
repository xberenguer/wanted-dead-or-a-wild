'use strict';
const fs=require('fs'),vm=require('vm'),assert=require('assert'),path=require('path'),crypto=require('crypto');
const out=fs.realpathSync(process.argv[2]);
for(const root of[path.resolve(__dirname,'../..'),path.resolve(__dirname,'../../../assets')]){const r=path.relative(fs.realpathSync(root),out);assert(r.startsWith('..'+path.sep),'fixture/asset exports forbidden')}
for(const name of['registration-source.bin','registration-source.json'])assert(!fs.lstatSync(path.join(out,name),{throwIfNoEntry:false}),'fresh output required');
const doc=JSON.parse(fs.readFileSync(path.join(__dirname,'source/source-evidence.json'),'utf8'));const E=Object.fromEntries(doc.evidence.map(e=>[e.id,e.source]));
class Future{constructor(){this.callbacks=[]}handle(f){this.callbacks.push(f);return this}trigger(value){for(const f of this.callbacks.splice(0))f(value)}}
const S={B1:Future,lt:{sub:(a,b)=>a-b,leq:(a,b)=>a<=b},Un:{remove:(a,v)=>{const i=a.indexOf(v);if(i>=0)a.splice(i,1)}}};vm.createContext(S);
const method=id=>vm.runInContext('('+E[id].slice(E[id].indexOf(':')+1)+')',S);const after=method('component_after'),update=method('component_update');
// Actual constructor-evaluated delay/override values, not a parallel timing table.
const configBytes=fs.readFileSync(path.join(__dirname,'../win_sequence/text-source-configs.json'));assert.equal(crypto.createHash('sha256').update(configBytes).digest('hex'),'94e3dcf15b415a73739843a60c3b53b3f62bc48b003cd4993701f77f08f1a866','source registration config drift');const configs=JSON.parse(configBytes);
const descriptions=[
 {requests:[[0,1],[0,2],[1,3],[5,4]],deltas:[.04],steps:20},
 {requests:[[0,7],[0,7],[10,3],[2,4]],deltas:[.016],steps:80},
 {requests:Array.from({length:11},(_,i)=>[i,i+1]).concat([[1,20],[1,21]]),deltas:[.013,.031,.002],steps:80},
];
const cases=[];
for(const desc of descriptions){
 let frame=0;const trace=[],owners=[],banks=Array.from({length:11},()=>({_scheduled:[],_predicates:[],after}));
 desc.requests.forEach(([variant,key],id)=>{
  const old=owners.find(o=>o.variant===variant&&o.key===key&&o.lookup);if(old){old.lookup=false;old.ended=true}
  const owner={variant,key,id,lookup:true,ended:false};owners.push(owner);const cfg=configs[variant],bank=banks[variant];
  bank.after(cfg.delay).handle(()=>{
   trace.push({frame,kind:0,id});
   if(cfg.completion_override!==null)bank.after(cfg.completion_override).handle(()=>{if(!owner.ended){trace.push({frame,kind:1,id});owner.lookup=false;owner.ended=true}});
  });
 });
 const frames=[];
 for(frame=1;frame<=desc.steps;frame++){const start=trace.length,dt=desc.deltas[(frame-1)%desc.deltas.length];for(const bank of banks)update.call(bank,dt);frames.push({events:trace.slice(start),live:banks.reduce((n,b)=>n+b._scheduled.length,0)})}
 cases.push({...desc,frames});
}
const parts=[Buffer.from('WTRG\x01\0\0\0','binary'),Buffer.from([cases.length])];const dbl=v=>{const b=Buffer.alloc(8);b.writeDoubleLE(v);parts.push(b)};
for(const c of cases){parts.push(Buffer.from([c.requests.length,c.deltas.length,c.steps]));for(const [v,key]of c.requests)parts.push(Buffer.from([v,key]));for(const dt of c.deltas)dbl(dt);for(const f of c.frames){parts.push(Buffer.from([f.events.length,f.live]));for(const e of f.events)parts.push(Buffer.from([e.kind,e.id]));}}
const data=Buffer.concat(parts);fs.writeFileSync(path.join(out,'registration-source.bin'),data);fs.writeFileSync(path.join(out,'registration-source.json'),JSON.stringify({source_sha256:doc.source_sha256,scope:'literal Component.after/update with source-evaluated gd delays/overrides; configured creation and null-trigger callbacks; no child entity updates, resource geometry or pixels',cases},null,2)+'\n');console.log(JSON.stringify({passed:true,cases:cases.length,component_frames:cases.reduce((n,c)=>n+c.steps,0),sha256:crypto.createHash('sha256').update(data).digest('hex')}));
