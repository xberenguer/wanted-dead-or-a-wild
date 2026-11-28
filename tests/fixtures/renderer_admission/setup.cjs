const fs=require('fs'),vm=require('vm'),path=require('path'),assert=require('assert'),crypto=require('crypto');
const REPO=path.resolve(__dirname,'../../..');
const evidence=JSON.parse(fs.readFileSync(path.join(REPO,'assets/winfx/presentation-source-evidence.json'))), E=Object.fromEntries(evidence.evidence.map(e=>[e.id,e]));
const source=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json'))),pinned=source.functions;
for(const [id,sha]of Object.entries(source.reused_sha256))if(id!=='text_config_constructor')assert.equal(crypto.createHash('sha256').update(E[id].source).digest('hex'),sha);
for(const p of [...Object.values(pinned),...Object.values(E)]) if(p.source&&p.sha256) assert.equal(crypto.createHash('sha256').update(p.source).digest('hex'),p.sha256);
const vector=function(x,y,z,w){Object.assign(this,{x,y,z,w})},sandbox={Math,Array,Object,parseInt,be:vector,ve:{fromBacking:v=>v},o:()=>'',eo:{Always:'Always'},iu:{All:{_hx_index:0}},$e:{Actor:'Actor'},console};vm.createContext(sandbox);
const fn=source=>vm.runInContext('('+source+')',sandbox);
for(const [name,id]of [['pd','symbol_animation_config_ctor'],['L_','winline_config_ctor'],['ye','vector_tween_ctor'],['zd','renderer_config_ctor']])sandbox[name]=fn(E[id].source);
const text=JSON.parse(fs.readFileSync(path.join(REPO,'tests/fixtures/win_sequence/source-evidence.json'))).evidence.find(e=>e.id==='text_config_constructor');assert.equal(crypto.createHash('sha256').update(text.source).digest('hex'),source.reused_sha256.text_config_constructor);sandbox.gd=fn(text.source);
for(const name of ['Ad','O_'])sandbox[name]=fn(pinned[name].source);
sandbox.Ie=function(){this.h={}};sandbox.es=function(start,end){Object.assign(this,{start,end})};sandbox.ns=sandbox.es;
for(const name of ['dd','md','G_','xd','ed','ad']){sandbox[name]=function(){};sandbox[name].leafName=name}
sandbox.sd={SymbolWin:{_hx_index:0},SymbolWinAction:{_hx_index:1},ScatterTriggered:{_hx_index:6},ScatterLanded:{_hx_index:4},SymbolLanded:{_hx_index:3},ReelAnimation:{_hx_index:7}};
const enumNames={qf:['ReelWinFilter','ReelAttentionFilter','ReelStickyFilter'],ug:['WinSymbolFilter','WinStickyFilter','WinStateFilter','WinRevealModeFilter','WinSettingsFilter','CountupWinFilter','TotalWinFactorFilter'],hg:['Text','Winline','Tween','Animation','Action']};
for(const [domain,names]of Object.entries(enumNames)){sandbox[domain]={};for(const name of names)sandbox[domain][name]=fn(pinned[domain+'_'+name].source);}
const specs=[];for(const name of ['Text','Winline','Tween','Animation','Action']){const source=sandbox.hg[name];sandbox.hg[name]=(...args)=>{const r=source(...args);r.captureIndex=specs.length;r.captureKind=name;specs.push(r);return r}}
for(const name of ['Ud','Wd','Ld','jd','Yd','Hd'])sandbox[name]=fn(pinned[name].source);
function tag(domain){return new Proxy({},{get:(o,k)=>(...args)=>({domain,kind:k,args})})}
for(const name of ['we','Wf','Lf','od','hd','cd','Hh','ig','ng','Nd','Bd','U_','oh'])sandbox[name]=tag(name);
for(const name of ['ld','ud','Tr','ja','Sh','ah','rh','td','j_','Ha','S1','k1','H_'])sandbox[name]=function(...args){this.leaf=name;this.args=args};
for(const name of ['I_','M_','F_','B_'])sandbox[name]={__name__:pinned[name].name};
sandbox.$_='ReelSpinActor';sandbox.Sa='TilePlane';sandbox.xr='ProgressShader';sandbox.W_={Full:{_hx_index:0}};sandbox.dc={Linear:'Linear'};
sandbox.th={spines:{reel_attention:'reel_attention'},atlases:{misc:{contents:{h:{winline:[{t:'winline',width:709,height:34}]}}},digits:'digits',digits_winline:'digits_winline'}};
sandbox.eh={eq:(a,b)=>a==b};sandbox.Vn={exists:(a,p)=>a.some(p)};sandbox.sr={filterNull:a=>a.filter(x=>x!=null),pad:(a)=>a,reduce:(a,f,v)=>a.reduce(f,v)};sandbox.m1={fromArray:a=>a};sandbox.Un={cca:a=>a};sandbox.tr={random:()=>{throw Error('Unexpected random during registration capture')}};
sandbox.Ce=class{constructor(p,f){this.r=new RegExp(p,f)}match(s){return this.r.test(s)}};
const symbols=['WILD','LOW_1','LOW_2','LOW_3','LOW_4','LOW_5','HIGH_1','HIGH_2','HIGH_3','HIGH_4','HIGH_5','DUEL','FS_TRAIN','FS_DUEL','FS_DEAD','MULTIPLIER','BLANK'].map((name,id)=>({name,id,isWild:name==='WILD',isScatter:Number(name==='DUEL'||name.startsWith('FS_'))}));
function capture(catalog=symbols){
 specs.length=0;
const STOP={};let captured;sandbox.J_=function(config){captured=config;throw STOP};
const context={gameModel:{gameInfo:{symbols:catalog,lines:Array.from({length:15},()=>[0,0,0,0,0])}},getAnimations:()=>({unused:true}),getSymbolConfigs:()=>({unused:true})};
try{fn(E.wanted_reel_setup.source.slice('addReel:'.length)).call(context,{})}catch(error){if(error!==STOP)throw error}
assert(captured,'Renderer capture did not run');
return {symbols:catalog,specs:[...specs],renderer:captured,sandbox,fn};
}
module.exports={capture,symbols};
