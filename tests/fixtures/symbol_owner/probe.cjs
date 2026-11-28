const fs=require('fs'),vm=require('vm'),path=require('path'),assert=require('assert'),crypto=require('crypto');
const source=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json'))),tiles=JSON.parse(fs.readFileSync(path.join(__dirname,'../symbol_animation/source.json')));for(const d of[source,tiles])for(const p of Object.values(d.functions))assert.equal(crypto.createHash('sha256').update(p.source).digest('hex'),p.sha256);
for(const p of Object.values(source.constants))assert.equal(crypto.createHash('sha256').update(p.source).digest('hex'),p.sha256);
class Future{constructor(f){this.f=f;this.done=false;this.handlers=[];this.resolve=()=>{if(this.done)return;this.done=true;for(const h of this.handlers.splice(0))h(null)};this.resolve.future=this}eager(){this.f(this.resolve);return this}handle(h){if(this.done)h(null);else this.handlers.push(h);return this}}
const immediate=()=>{const f=new Future(e=>e(null));return f.eager()};
const S={Math,Object,Array,Un:{substr:(s,a,n)=>s.substr(a,n)},Ie:function(){this.h={}},G:{irreversible:f=>new Future(f),noise:x=>x},S1:function(){return immediate()},k1:function(){},b1:{invoke:(f,v)=>f(v)},hc:{Original:{_hx_index:4}},uc:{Default:{_hx_index:0}},Vn:{count:m=>Object.keys(m.h).length},ve:{fromBacking:v=>v},be:function(x,y,z,w){Object.assign(this,{x,y,z,w})},ar:{REFERENCE_SIZE:source.constants.reference_size.value},Eh:{Tile:anim=>({_hx_index:0,anim})},Jl:{None:0},eo:{Always:0},xl:{Alpha:0},nr:Error};vm.createContext(S);const literal=p=>vm.runInContext('('+p.source+')',S);const oc=literal(tiles.functions.constructor);for(const[n,p]of Object.entries(tiles.functions))if(!['constructor','config'].includes(n))oc.prototype[n]=literal(p);S.oc=oc;const cc=literal(tiles.functions.config);
S.za=literal(source.functions.tile_wrapper_ctor);S.nu=literal(source.functions.queue_item);const Ja=literal(source.functions.constructor);for(const[n,p]of Object.entries(source.functions))if(!['constructor','config','queue_item','tile_wrapper_ctor'].includes(n))Ja.prototype[n]=literal(p);const Config=literal(source.functions.config);
const names=['','LOW_1','HIGH_1','WILD_STICKY','OVERLAY','ALIAS'];const bits=v=>{if(v==null)return'-';const b=Buffer.alloc(8);b.writeDoubleLE(v);return b.readBigUInt64LE().toString(16).padStart(16,'0')};const tag=f=>f==null?'-':f.tag??'s';
function run(variant,commands){
 const clips=Array.from({length:4},(_,i)=>{const data={frames:Array.from({length:[42,41,25,6][i]},(_,j)=>({key:100+i*100+j})),width:[350,350,340,270][i],height:[350,350,340,240][i]};const args=[data,[35,35,30,20][i],i===2,0,null,null,i===1||i===3,i===1?0.48:i===3?1.25:1];if(i===3)args[8]={x:-.1,y:.2,z:.3};const c=Reflect.construct(cc,args);c.replace=i===3||i===1&&variant%2===1;c.remainAfterReplace=i===3;c.keepOverlayVisible=i===1&&variant%2===0;c.resetScale=i!==0||variant<2;return c});
 const defs=clips.map((c,i)=>new S.za(names[i+1],null,null,null,c,null));const catalog=new S.Ie;defs.forEach((d,i)=>catalog.h[names[i+1]]=S.Eh.Tile(d));catalog.h.ALIAS=S.Eh.Tile(defs[0]);
 const nodes=[];function node(tile,width,height){const material={tile,width,height,passes:{stencil:null},getDiffuse(){return this.tile},getFixedWidth(){return this.width},getFixedHeight(){return this.height},setDiffuse(t){this.tile=t},setFixedWidth(v){this.width=v},setFixedHeight(v){this.height=v}};const mesh={scaleX:width/512,scaleY:height/512,flags:131072,material};const n={id:nodes.length+1,name:'',parent:null,x:0,y:0,z:0,flags:131074,mesh,get_mesh:()=>mesh,getMaterials:()=>[material],getMeshes:()=>[mesh]};nodes.push(n);return n}
 const roots=[0,1].map((_,i)=>{const r={children:[],getObjectByName(name){return this.children.find(n=>n.name===name)},addChild(n){if(n.parent)n.parent.removeChild(n);this.children.push(n);n.parent=this},removeChild(n){const at=this.children.indexOf(n);if(at>=0)this.children.splice(at,1);n.parent=null}};const base=node({key:9001+i},350,350);base.name='Sym|Tile|';base.mesh.scaleX=.625;base.mesh.scaleY=.75;base.mesh.material.passes.stencil=778+i;r.addChild(base);return r});
 S.Yu=function(...args){this.tile=args[0];this.width=args[10];this.height=args[11]};S.ju={create:c=>node(c.tile,c.width,c.height)};
 const actors=roots.map(r=>new Ja(new Config({object:{object:r,getChildAt:i=>r.children[i]}},catalog,null,null)));
 const trace=[];const frame=t=>t?.key??'-',clip=c=>c==null?'-':clips.indexOf(c);
 function core(a){return[clip(a._animation),clip(a._transitionAnimation?.animation),a._transitionAnimation?.atFrame??'-',a.currentFrameIndex,a.startFrame??0,a.endFrame??0,a._endFrameOverride??'-',frame(a.origTile),frame(a._resetTile),bits(a._fixedWidthBefore),bits(a._fixedHeightBefore),bits(a._time),bits(a._duration),a._loopIterations,tag(a._playCallback),tag(a._stopCallback)].join('/')}
 function snapshot(){const owners=actors.map((a,i)=>{const active=Object.entries(a.get_activeAnimations().h).map(([name,v])=>[names.indexOf(name),v.anim.element.id,clip(v.anim.animation),core(v.anim.animator)].join(':')).join(',')||'-';const done=names.slice(1).flatMap((n,j)=>{const d=a._doneHandlers.h[n];return d==null?[]:[[j+1,tag(d),+d.future.done].join(':')]}).join(',')||'-';return[bits(a.duration),a.overrideAnimation==null?'-':a.overrideAnimation==='UNKNOWN'?99:names.indexOf(a.overrideAnimation),a._queue.map(q=>[defs.indexOf(q.animationType.anim),bits(q.delay)].join(':')).join(',')||'-',active,done,roots[i].children.map(n=>n.id).join(',')].join(';')}).join('~');const scene=nodes.map(n=>[n.id,n.parent==null?'-':roots.indexOf(n.parent)+1,n.name.startsWith('Anim|')?names.indexOf(n.name.slice(5)):0,n.flags,bits(n.x),bits(n.y),bits(n.z),n.mesh.flags,bits(n.mesh.scaleX),bits(n.mesh.scaleY),frame(n.mesh.material.tile),bits(n.mesh.material.width),bits(n.mesh.material.height),n.mesh.material.passes.stencil??'-'].join(':')).join(',');return owners+'#'+scene+'#'+clips.map(c=>[+c.loop,bits(c.fps)].join(':')).join(',')+'#'+defs.map(d=>[names.indexOf(d.name),frame(d.tile)].join(':')).join(',')}
 const capture=(stage,who='-',future='-')=>trace.push(stage+'|'+who+'|'+future+'|'+snapshot());
 function attach(f,who,t){f.resolve.tag=t;f.handle(()=>{capture('enter',who,t);if(t===1001)exec('p,1,2,0,1002');if(t===2001)exec('p,1,1,0.05,2002');if(t===3001){exec('c,1');exec('p,1,2,0,3002')}if(t===4001)exec('p,2,5,0,4002');if(t===5001)exec('s,1');if(t===6001){exec('c,1');exec('p,1,2,0,6002')}if(t===7001){exec('v,1,99');exec('p,1,2,0,7002');exec('v,1,0')}capture('leave',who,t)})}
 function exec(command){const[op,...p]=command.split(','),n=p.map(Number),a=actors[n[0]-1];switch(op){case'p':attach(a.playAnimation(names[n[1]]??'UNKNOWN',n[2]),n[0],n[3]);break;case'u':a.update(n[1]);break;case'c':a.cancel();break;case's':a.stop();break;case'v':a.overrideAnimation=n[1]?(names[n[1]]??'UNKNOWN'):null;break;case'f':a.setSpeed(n[1]);break;case't':a.stencilActiveAnimations(!!n[1]);break;default:throw Error(command)}}
 capture('initial');for(const command of commands){exec(command);capture(command)}return trace;
}
function cases(){const result=[];for(let variant=0;variant<3;variant++)for(let mode=0;mode<20;mode++)for(let cadence=0;cadence<3;cadence++){
 const dt=[1/30,1/60,.137][cadence],u=(n,who=1)=>Array.from({length:n},(_,i)=>`u,${who},${i%13===0?0:dt}`);let commands;
 if(mode===0)commands=['p,1,1,0,11',...u(90),'p,1,1,0,12',...u(90)];
 if(mode===1)commands=['p,1,2,0.1,11',...u(90),'p,1,2,0,12',...u(90)];
 if(mode===2)commands=['p,1,3,0.1,11',...u(100),'c,1',...u(10)];
 if(mode===3)commands=['p,1,1,0.3,11','p,1,2,0.2,12','c,1',...u(90)];
 if(mode===4)commands=['p,1,1,0.3,11','s,1',...u(90)];
 if(mode===5)commands=['p,1,2,0,11','p,1,4,0,12','t,1,1',...u(15),'c,1','p,1,4,0,13','t,1,0',...u(90),'c,1'];
 if(mode===6)commands=['p,1,1,0.2,11','p,1,1,0,12',...u(90)];
 if(mode===7)commands=['p,1,2,0,11','p,1,1,0,3001',...u(5),'c,1',...u(90)];
 if(mode===8)commands=['p,1,1,0,1001',...u(150)];
 if(mode===9)commands=['p,1,1,0.05,2001',...u(180)];
 if(mode===10)commands=['p,1,1,0.05,6001',...u(150)];
 if(mode===11)commands=['p,1,3,0,5001',...u(150),'c,1'];
 if(mode===12)commands=['p,1,1,0,7001',...u(150)];
 if(mode===13)commands=['p,1,1,0.5,11','p,2,5,0,12',...u(90),...u(90,2)];
 if(mode===14)commands=['v,1,2','p,1,1,0.1,11','v,1,0',...u(90),'p,1,99,0.1,12',...u(5)];
 if(mode===15)commands=['p,1,1,0,11','p,1,3,0.2,12','f,1,12',...u(90),'f,1,60',...u(90),'s,1',...u(90)];
 if(mode===16)commands=['p,1,2,0,11','p,1,4,0,12','c,1','c,1','p,1,2,0,13',...u(90)];
 if(mode===17)commands=['p,1,2,0.1,11','p,1,1,0,4001',...u(90),...u(90,2)];
 if(mode===18)commands=['p,1,2,0,11','p,2,2,0,12','s,1',...u(90,2),...u(90),'t,2,1','c,2'];
 if(mode===19)commands=['p,1,2,0.1,11','p,1,99,0,12',...u(90),'p,1,2,0,13',...u(90)];
 result.push({variant,mode,cadence,commands});}return result}
function replay(){let text='# Literal tile-only SymbolAnimator, controlled scene/future roots.\n',snapshots=0;for(const c of cases()){text+=`case|${c.variant},${c.mode},${c.cadence}\n`;const trace=run(c.variant,c.commands);snapshots+=trace.length;text+=trace.join('\n')+'\n'}return{text,snapshots,cases:cases().length}}
module.exports={run,cases,replay};if(require.main===module){const r=replay(),dest=path.join(__dirname,'goldens.txt');if(process.argv.includes('--write')){assert(!fs.existsSync(dest),'Refuse to overwrite source goldens');fs.writeFileSync(dest,r.text)}else assert.equal(fs.readFileSync(dest,'utf8'),r.text);console.log(JSON.stringify({cases:r.cases,snapshots:r.snapshots,sha256:crypto.createHash('sha256').update(r.text).digest('hex')}))}
