const fs=require('fs'),vm=require('vm'),path=require('path');
const ROOT=path.resolve(__dirname,'../../../assets/winfx');
const setup=fs.readFileSync(ROOT+'/tools/source_probe_setup.cjs','utf8');
const extra=JSON.parse(fs.readFileSync(ROOT+'/source-extra.json','utf8')).snippets;
const OUT=fs.realpathSync(process.argv[2]);
for(const forbidden of [path.join(__dirname,'../..'),path.join(__dirname,'../../../assets')]){
 const rel=path.relative(fs.realpathSync(forbidden),OUT);if(!rel.startsWith('..'+path.sep))throw Error('fixture/asset exports forbidden');
}
for(const name of ['line-source-traces.bin','line-source-traces.json'])if(fs.lstatSync(path.join(OUT,name),{throwIfNoEntry:false}))throw Error('fresh output required');
const append=`
const extra=${JSON.stringify(extra)};
sandbox.Un={remove:(a,v)=>{const i=a.indexOf(v);if(i>=0)a.splice(i,1);}};
sandbox.ve={fromBacking:e=>e,clone:e=>({...e}),set:(a,b)=>Object.assign(a,b),fromVector4:e=>e};sandbox.Y=function(x,y,z,w){Object.assign(this,{x,y,z,w})};sandbox.Nt={};
for(const [name,key] of [['update','nt_update'],['setupTween','nt_setup'],['cancelUsedAxis','nt_cancel_axis']])sandbox.Nt[name]=vm.runInContext('('+extra[key].slice(extra[key].indexOf('function'))+')',sandbox);
const originalEnd=vm.runInContext('('+extra.winline_end.slice(extra.winline_end.indexOf('function'))+')',sandbox);
function many(fs){const f=future();let n=fs.length;if(!n)f.resolve();for(const a of fs)a.handle(()=>{if(!--n)f.resolve()});return f;}
function add(v,raw,delay){const t={...raw,to:raw.to?{...raw.to}:null,from:raw.from?{...raw.from}:null,delay:raw.delay+delay,done:future()};if(t.delay>0)v._scheduled.push(t);else v._active.push(sandbox.Nt.setupTween(v,t));return t.done;}
function vector(){const v={x:0,y:1,z:0,w:1,_active:[],_scheduled:[]};v.tweenSignal={handlers:{invoke:e=>{sandbox.Un.remove(e._0.delay>0?v._scheduled:v._active,e._0);e._0.done.resolve(e._1)}}};return v;}
const configs=evidence.winline_registrations.map(e=>{vm.runInContext(e.filters_source,sandbox);return vm.runInContext(e.source,sandbox)});
const cases=[];
for(let variant=0;variant<7;variant++)for(const count of [1,3])for(const cadence of [[0,.025,.025,.05,.1,.1,.1,.1,.1,.1,.1,.1,.1,.1,.1,.1,.1,.1],[0,.2,.01,.1,.17,.25,.4,.5],[0,.1,.1,.1,.1,.1,.1,.1,.1,.1,.1,.1]]){
 const config=configs[variant].config,source=config.winlineType.shaderConfig,vectors=Array.from({length:count*4},vector);
 const instance={trigger:future(),showTrigger:future(),completeTrigger:future()},all=[];let revealed=false,erasing=false,removed=false;
 function erase(){erasing=true;const fs=[];vectors.forEach((v,i)=>source.endTweens.forEach(t=>fs.push(add(v,t,(i%4)*config.colDelayEnd))));many(fs).handle(()=>{removed=true;instance.completeTrigger.resolve()});}
 vectors.forEach((v,i)=>source.startTweens.forEach(t=>all.push(add(v,t,(i%4)*config.colDelayStart))));
 many(all).handle(()=>{revealed=true;instance.showTrigger.resolve()});
 const state={getInstance:()=>instance,removeInstance:erase};
 const trace=[];for(let tick=0;tick<cadence.length;tick++){if(tick===2)originalEnd.call(state,{});for(const v of vectors)sandbox.Nt.update(v,cadence[tick]);trace.push({delta:cadence[tick],revealed,erasing,removed,poses:vectors.map(v=>[v.x,v.y])});}
 cases.push({variant,count,end_tick:2,trace});
}
fs.writeFileSync(${JSON.stringify(OUT+'/line-source-traces.json')},JSON.stringify(cases,null,2)+'\\n');
const parts=[Buffer.from('WLNT\\x01\\x00\\x00\\x00','binary')];let h=Buffer.alloc(4);h.writeUInt32LE(cases.length);parts.push(h);
for(const c of cases){parts.push(Buffer.from([c.variant,c.count,c.end_tick,c.trace.length]));for(const t of c.trace){let h=Buffer.alloc(12);h.writeDoubleLE(t.delta);h[8]=Number(t.revealed);h[9]=Number(t.erasing);h[10]=Number(t.removed);parts.push(h);for(const p of t.poses){let b=Buffer.alloc(16);b.writeDoubleLE(p[0]);b.writeDoubleLE(p[1],8);parts.push(b);}}}
fs.writeFileSync(${JSON.stringify(OUT+'/line-source-traces.bin')},Buffer.concat(parts));console.log('PASS: '+cases.length+' original Nt + Winline.end traces across all7variants,1/3paths,3cadences');
`;
vm.runInNewContext(setup+append,{require,console,__dirname:ROOT,Buffer});
