// Replays pinned official source methods; no browser/server/device access.
const fs=require('fs'),path=require('path'),vm=require('vm'),crypto=require('crypto');
const ROOT=path.resolve(__dirname,'..');
if(!process.argv[2])throw Error('Usage: node replay_source.cjs OUTPUT_DIRECTORY [ORIGINAL_MAIN_JS]');
const OUT=path.resolve(process.argv[2]);fs.mkdirSync(OUT+'/fixtures',{recursive:true});
const setup=fs.readFileSync(__dirname+'/source_probe_setup.cjs','utf8');
const evidence=JSON.parse(fs.readFileSync(ROOT+'/source-extra.json','utf8'));
const extra=evidence.snippets;
if(process.argv[3]){const original=fs.readFileSync(process.argv[3]);if(crypto.createHash('sha256').update(original).digest('hex')!==evidence.source_sha256)throw Error('Original client SHA256 mismatch');}
const append=`
const extra=${JSON.stringify(extra)};
const queueUpdate=vm.runInContext('('+extra.symbol_queue_update.slice(extra.symbol_queue_update.indexOf('function'))+')',sandbox);
sandbox.Vn={count:e=>Object.keys(e.h).length};
function tileObject(){const material={tile:'STATIC',width:61,height:55,getDiffuse(){return this.tile;},getFixedWidth(){return this.width;},getFixedHeight(){return this.height;},setDiffuse(t){this.tile=t;},setFixedWidth(w){this.width=w;},setFixedHeight(h){this.height=h;}};const object={material,origTile:'STATIC',_loopIterations:0,_playCallback:null,_stopCallback:null,_animation:null,_time:0,_duration:0,_resetTile:null,currentFrameIndex:-1};for(const [name,id]of [['play','tile_animator_play'],['update','tile_animator_update'],['reset','tile_animator_reset'],['determineResetTile','tile_determine_reset'],['triggerCallbacks','tile_callbacks'],['set_startFrame','tile_set_start'],['set_endFrame','tile_set_end'],['set_origTile','tile_set_original']])object[name]=fn(id);return object;}
const cases=[];
for(const [name,delay]of [['high_1',0],['low_1',0],['high_1',.2],['low_1',.05],['WILD_STICKY',.1],['WILD_STICKY',0]]){
 const animation=name==='WILD_STICKY'?animations.h.WILD_STICKY.anim.animation:animations.h[name.toUpperCase()].anim.animation;
 const tile=tileObject(),wrapper={_queue:[],_activeAnimations:{h:{}},playTileAnimation(a){tile.play(a.animation);this._activeAnimations.h.A={_hx_index:0,anim:{animator:tile}};}};
 if(delay>0)wrapper._queue.push({delay,animationType:{_hx_index:0,anim:{animation}}});else wrapper.playTileAnimation({animation});
 const trace=[];for(const delta of [0,.016,.017,.033,.05,.1,.25,.37,.1,.2,1.1,.016,.5,.34,.9]){queueUpdate.call(wrapper,delta);const text=tile.material.tile;let frame=text==='STATIC'?-1:parseInt(text.slice(text.lastIndexOf(':')+1));trace.push({delta,frame,active:tile._animation!=null,loops:tile._loopIterations});}
 cases.push({name,frames:animation.animationData.frames.length,fps:animation.fps,loop:animation.loop,delay,trace});
}
const results={scope:'Literal original SymbolAnimator queue + TileTargetAnimator methods, with synthetic update cadence and original real clip frame counts.',tile_cases:cases};
fs.writeFileSync(${JSON.stringify(OUT+'/lifecycle-source-fixtures.json')},JSON.stringify(results,null,2)+'\\n');
let parts=[];function put(n,size){let b=Buffer.alloc(size);if(size===1)b.writeUInt8(n);else if(size===2)b.writeUInt16LE(n);else b.writeUInt32LE(n);parts.push(b);}function dbl(n){let b=Buffer.alloc(8);b.writeDoubleLE(n);parts.push(b);}put(cases.length,4);for(const c of cases){put(c.frames,2);put(c.fps,2);put(c.loop?1:0,1);put(0,1);put(c.trace.length,2);dbl(c.delay);for(const t of c.trace){dbl(t.delta);let b=Buffer.alloc(2);b.writeInt16LE(t.frame);parts.push(b);put(t.active?1:0,1);put(0,1);put(t.loops,4);}}fs.writeFileSync(${JSON.stringify(OUT+'/fixtures/tile-clocks.bin')},Buffer.concat(parts));
// Literal Winline.end must wait showTrigger even when its gate fired already.
const end=vm.runInContext('('+extra.winline_end.slice(extra.winline_end.indexOf('function'))+')',sandbox);let erases=0;const instance={trigger:future(),showTrigger:future(),completeTrigger:future()};const state={getInstance:()=>instance,removeInstance(){erases++;}};instance.trigger.resolve();const finish=end.call(state,{});assert.equal(erases,0);assert.equal(finish.resolved,false);instance.showTrigger.resolve();assert.equal(erases,1);assert.equal(finish.resolved,false);instance.completeTrigger.resolve();assert.equal(finish.resolved,true);
sandbox.Un={remove:(a,v)=>{const i=a.indexOf(v);if(i>=0)a.splice(i,1);}};
sandbox.ve={clone:e=>({...e}),set:(a,b)=>Object.assign(a,b),fromVector4:e=>e};
sandbox.Y=function(x,y,z,w){Object.assign(this,{x,y,z,w});};sandbox.Nt={};
for(const [name,key]of [['update','nt_update'],['setupTween','nt_setup'],['cancelUsedAxis','nt_cancel_axis']])sandbox.Nt[name]=vm.runInContext('('+extra[key].slice(extra[key].indexOf('function'))+')',sandbox);
function vector(values){const v={x:values[0],y:values[1],z:values[2]??1,w:1,_scheduled:[],_active:[]};v.tweenSignal={handlers:{invoke:e=>{sandbox.Un.remove(e._0.delay>0?v._scheduled:v._active,e._0)}}};return v;}
function tween(to,delay,duration,curve){return {to:{x:to[0],y:to[1],z:to[2]??null,w:null},from:null,delay,duration,time:0,curve,relative:false,curveDuration:null,repeat:false,onUpdate:null,onRepeat:null};}
const flashCases=[];for(const [rgb,scale,cadence]of [[[1,1,1],[1,1],[0,.025,.025,.025,.025,.025,.025,.025,.025,.025,.025,.025,.025,.025,.025,.025,.025,.1]],[[.3,.5,.65],[1.2,.8],[0,.016,.017,.016,.017,.016,.017,.016,.017,.016,.017,.016,.017,.016,.017,.016,.017,.016,.017,.016,.017,.1]],[[1,1,1],[1,1],[0,.1,.1,.1,.1,.1]],[[1,1,1],[1,1],[0,.2,.01,.1,.1,.1]]]){
 const color=vector(rgb),scaling=vector(scale);color._scheduled.push(tween([2.5,2.5,2.5],.1,.1,e=>-e*(e-2)),tween([1,1,1],.2,.1,e=>-e*(e-2)));
 scaling._active.push(sandbox.Nt.setupTween(scaling,tween([1.05,1.05,null],0,.2,e=>{e=2*(e<.5?e:1-e);return e<.5?2*e*e:--e*e*-2+1;})));
 const trace=[];for(const delta of cadence){sandbox.Nt.update(scaling,delta);sandbox.Nt.update(color,delta);trace.push({delta,rgb:[color.x,color.y,color.z],scale:[scaling.x,scaling.y],active:color._scheduled.length+color._active.length+scaling._active.length>0});}flashCases.push({rgb,scale,trace});
}
fs.writeFileSync(${JSON.stringify(OUT+'/flash-source-fixtures.json')},JSON.stringify({scope:'Literal original Nt.update/setupTween/cancelUsedAxis with the exact ordinary Turbo color and scale registrations; synthetic cadences and initial vectors.',cases:flashCases},null,2)+'\\n');
parts=[];put(flashCases.length,4);for(const c of flashCases){for(const v of [...c.rgb,...c.scale])dbl(v);put(c.trace.length,4);for(const t of c.trace){dbl(t.delta);for(const v of [...t.rgb,...t.scale])dbl(v);put(t.active?1:0,1);for(let i=0;i<7;i++)put(0,1);}}fs.writeFileSync(${JSON.stringify(OUT+'/fixtures/flash-clocks.bin')},Buffer.concat(parts));
console.log('6 original tile clock traces, literal Winline.end gate, and4 original flash cadence traces passed');

`;
vm.runInNewContext(setup+append,{require,console,__dirname:ROOT,Buffer});
