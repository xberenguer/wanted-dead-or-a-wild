const fs=require('fs'),vm=require('vm'),path=require('path'),assert=require('assert'),crypto=require('crypto');
const source=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json')));for(const p of Object.values(source.functions))assert.equal(crypto.createHash('sha256').update(p.source).digest('hex'),p.sha256);
class Future{constructor(f){this.f=f;this.done=false;this.handlers=[];this.resolve=()=>{if(this.done)return;this.done=true;for(const h of this.handlers)h(null)};}eager(){this.f(this.resolve);return this}handle(h){if(this.done)h(null);else this.handlers.push(h);return this}}
const S={Math,Jl:{None:0},eo:{Always:0},xl:{Alpha:0},ve:{fromBacking:v=>v},be:function(x,y,z,w){Object.assign(this,{x,y,z,w})},G:{irreversible:f=>new Future(f)},b1:{invoke:(f,v)=>f(v)},hc:{Original:{_hx_index:4}},uc:{Default:{_hx_index:0}}};vm.createContext(S);const literal=p=>vm.runInContext('('+p.source+')',S);const configCtor=literal(source.functions.config),ctor=literal(source.functions.constructor);for(const[name,p]of Object.entries(source.functions))if(!['constructor','config'].includes(name))ctor.prototype[name]=literal(p);
function descriptors(variant){return [42-(variant%2),25,9,4,3].map((n,i)=>{
 const data={frames:Array.from({length:n},(_,j)=>variant%2===1&&i===2&&j===3?null:{key:100+i*100+j}),width:71+i*13,height:62+i*9};
 const args=[data,[35,30,25,40,15][i],i===1||i===4,i===2?2:i===3?1:0,i===2?{_hx_index:0}:i===3?{_hx_index:3,frame:1}:i===4?{_hx_index:1}:null,i===2?6:i===4?1:null];
 args[16]=variant%2===1&&i===3?1:0;
 return Reflect.construct(configCtor,args);
})}

const bits=v=>{if(v==null)return '-';const b=Buffer.alloc(8);b.writeDoubleLE(v);return b.readBigUInt64LE().toString(16).padStart(16,'0')};
function snapshot(a,configs,material){const callback=f=>f==null?'-':f.tag??'s';const tile=t=>t?.key??'-';const index=c=>c==null?'-':configs.indexOf(c);
 return [index(a._animation),index(a._transitionAnimation?.animation),a._transitionAnimation?.atFrame??'-',a.currentFrameIndex,a.startFrame??0,a.endFrame??0,a._endFrameOverride??'-',tile(a.origTile),tile(a._resetTile),bits(a._fixedWidthBefore),bits(a._fixedHeightBefore),bits(a._time),bits(a._duration),a._loopIterations,callback(a._playCallback),callback(a._stopCallback),...material.tiles.flatMap((v,i)=>[tile(v),bits(material.widths[i]),bits(material.heights[i])]),configs.reduce((m,c,i)=>m|(+c.loop<<i),0),tile(a.get_currentFrame())].join('/')}
function run(variant,commands){
 const configs=descriptors(variant);const staticTile=variant%3===0?null:variant%3===1?configs[0].animationData.frames[0]:{key:9000};
 const material={tiles:[staticTile,{key:9001}],widths:[57,null],heights:[63,97],getDiffuse(t=0){return this.tiles[t]},getFixedWidth(t=0){return this.widths[t]},getFixedHeight(t=0){return this.heights[t]},setDiffuse(v,t=0){this.tiles[t]=v},setFixedWidth(v,t=0){this.widths[t]=v},setFixedHeight(v,t=0){this.heights[t]=v}};
 const a=new ctor(material);const trace=[];const state=()=>snapshot(a,configs,material);
 function capture(stage,tag='-'){trace.push(stage+'|'+tag+'|'+state())}
 const reset=r=>r<0?null:r<5?{_hx_index:r,...(r===3?{frame:1}:{})}:r===5?{_hx_index:3,frame:-5}:{_hx_index:3,frame:99};
 function attach(f,tag){f.resolve.tag=tag;f.handle(()=>{capture('enter',tag);if(tag===1001)exec('p,1,1,-1,-1,1002');if(tag===2001)exec('p,0,0,-1,-1,2002');if(tag===3001)exec('p,2,-1,-1,-1,3002');if(tag===5001)exec('s,0,-1,5002');if(tag===8001)exec('p,0,0,-1,-1,8002');if(tag===6001)exec('s,1,4,6002');if(tag===6002)exec('p,0,0,-1,-1,6003');if(tag===7001){exec('c');exec('p,0,0,-1,-1,7002')}if(tag===9001){exec('p,2,-1,-1,-1,9002');exec('c')}if(tag===9002)exec('p,0,0,-1,-1,9003');if(tag===10001)exec('u,0.03');if(tag===11001){exec('p,0,0,-1,-1,11002');exec('s,0,-1,11003')}capture('leave',tag)})}
 function exec(command){const [op,...v]=command.split(',');const n=v.map(Number);if(op==='p'){const[i,loop,r,t,tag]=n;const transition=t<0?null:t===0?{_hx_index:0}:t===1?{_hx_index:1,frame:3}:{_hx_index:2};attach(a.play(configs[i],loop<0?null:!!loop,reset(r),transition),tag)}else if(op==='u')a.update(n[0]);else if(op==='s'){const[mode,r,tag]=n;attach(a.stop(mode<2?{_hx_index:mode}:mode===2?{_hx_index:2,frame:2}:mode===3?{_hx_index:3}:{_hx_index:2,frame:99},reset(r)),tag)}else if(op==='c')a.cancel();else throw Error(command);}
 capture('initial');for(const command of commands){exec(command);capture(command)}return trace;
}
function cases(){const out=[];for(let variant=0;variant<3;variant++)for(let mode=0;mode<21;mode++)for(let cadence=0;cadence<4;cadence++){
 const dt=[1/30,1/60,.017,.137][cadence];const updates=n=>Array.from({length:n},(_,i)=>'u,'+(i%11===0?0:dt));let commands;
 if(mode===0)commands=['p,0,-1,-1,-1,11',...updates(100),'p,0,-1,-1,-1,12',...updates(100)];
 if(mode===1)commands=['p,1,1,-1,-1,11',...updates(150),'c'];
 if(mode===2)commands=['p,0,-1,-1,-1,11',...updates(5),'p,2,-1,-1,-1,12',...updates(90)];
 if(mode>=3&&mode<=6)commands=['p,0,-1,-1,-1,11',...updates(9),'s,'+(mode-3)+',-1,12',...updates(100),'s,1,4,13'];
 if(mode===7)commands=Array.from({length:7},(_,r)=>['p,0,0,'+r+',-1,'+(11+r),...updates(10),'c']).flat();
 if(mode===8)commands=['p,0,-1,-1,-1,11',...updates(5),'p,1,1,-1,0,12',...updates(120),'c'];
 if(mode===9)commands=['p,2,-1,-1,-1,11','p,3,-1,-1,'+(cadence%2?2:1)+',12',...updates(100)];
 if(mode===10)commands=['p,0,0,-1,-1,1001',...updates(160),'c'];
 if(mode===11)commands=['p,1,1,-1,-1,2001',...updates(160),'c'];
 if(mode===12)commands=['p,0,-1,-1,-1,3001','s,0,-1,81','c',...updates(100)];
 if(mode===13)commands=['p,1,1,-1,-1,5001',...updates(160),'c'];
 if(mode===14)commands=['p,0,-1,-1,-1,11','s,1,-1,8001','c',...updates(100)];
 if(mode===15)commands=['p,0,0,-1,-1,11','p,3,-1,-1,2,12',...updates(100),'c'];
 if(mode===16)commands=['p,0,0,-1,-1,6001',...updates(160),'c'];
 if(mode===17)commands=['p,1,1,-1,-1,7001',...updates(160),'c'];
 if(mode===18)commands=['p,0,0,-1,-1,9001',...updates(160),'c'];
 if(mode===19)commands=['p,1,1,-1,-1,10001',...updates(160),'c'];
 if(mode===20)commands=['p,0,0,-1,-1,11001',...updates(160),'c'];
 out.push({variant,mode,cadence,commands});
 }return out}
function replay(){let text='# Literal TileTargetAnimator; controlled material/future leaves.\n';let rows=0;for(const c of cases()){text+='case|'+[c.variant,c.mode,c.cadence].join(',')+'\n';const trace=run(c.variant,c.commands);rows+=trace.length;text+=trace.join('\n')+'\n'}return {text,rows,cases:cases().length}}
module.exports={descriptors,run,cases,replay,snapshot,ctor};
if(require.main===module){const r=replay(),dest=path.join(__dirname,'goldens.txt');if(process.argv.includes('--write')){assert(!fs.existsSync(dest),'Refuse to overwrite frozen source goldens');fs.writeFileSync(dest,r.text)}else assert.equal(fs.readFileSync(dest,'utf8'),r.text);console.log(JSON.stringify({cases:r.cases,snapshots:r.rows,sha256:crypto.createHash('sha256').update(r.text).digest('hex')}))}
