// Literal original setup, filters, phase dispatch and component start methods.
// Grid/graphics/future leaves are controlled. No GPU, timing or server-odds claim.
const fs=require('fs'),path=require('path'),assert=require('assert');
const {capture,symbols}=require('./setup.cjs');
const P=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json'))).functions;
const E=Object.fromEntries(JSON.parse(fs.readFileSync(path.join(__dirname,'../../../assets/winfx/presentation-source-evidence.json'))).evidence.map(e=>[e.id,e]));
class Grid {
 constructor(w,h,data=Array(w*h).fill(null)){this.mW=w;this.mH=h;this.mData=data}
 getCenterResized(w,h){assert.equal(w,this.mW);assert.equal(h,this.mH);return this}
 mapCells(f){return this.mData.map((v,i)=>f(v,{x:i%this.mW,y:Math.floor(i/this.mW)}))}
 mapToGrid(f){return new Grid(this.mW,this.mH,this.mapCells(f))}
 mapCellsByMask(m,f){return this.mapCells((v,p)=>m.mData[p.y*this.mW+p.x]?f(v,p):null)}
 getValArea(){const cells=this.mapCells((v,p)=>v?p:null).filter(Boolean);if(!cells.length)return{x:0,y:0,w:0,h:0};const xs=cells.map(p=>p.x),ys=cells.map(p=>p.y),x=Math.min(...xs),y=Math.min(...ys);return{x,y,w:Math.max(...xs)-x+1,h:Math.max(...ys)-y+1}}
}
const pending={handle(){return this},trigger(){},getStatus(){return{_hx_index:0}}};
function make(catalog={wild:1,scatter:(1<<11)|(1<<12)|(1<<13)|(1<<14)},remap=false,hooks=null){
 const supplied=symbols.map((s,i)=>({...s,id:remap?i*7+3:i,isWild:!!(catalog.wild&(1<<i)),isScatter:Number(!!(catalog.scatter&(1<<i)))}));
 const {specs,renderer,sandbox:S,fn}=capture(supplied);const accepted={};
 S.Gd={Idle:{_hx_index:9}};S.el=Grid;S.B1=function(){return pending};S.G={NOISE:pending,inParallel:()=>pending,map:()=>pending,noise:()=>pending};S.Kg={None:{_hx_index:1}};
 S.Jf={Any:0,Or:1,And:2};S.Yg=Map;S.cg={getSymbol:a=>a?.symbol??null,getId:a=>a?.symbol?.id??null};S.rl={id:()=> 'controlled-key'};S.tr={parseInt:parseInt};S.id=fn(P.filter_args_ctor.source);S.kd={BASE_NAME:'model'};S.X={copy:o=>({...o})};
 S.sr={...S.sr,find:(a,f)=>a.find(f),each:(a,f)=>a.forEach(f),all:(a,f)=>a.every(f),any:(a,f)=>a.some(f),containsAnyExact:(a,b)=>a.some(v=>b.includes(v)),distinct:(a,eq=(x,y)=>x===y)=>a.filter((v,i)=>!a.slice(0,i).some(o=>eq(o,v))),groupByAppend:(a,key,m)=>{for(const v of a)m.get(key(v)).push(v);return m}};
 S.Vn={...S.Vn,filter:(g,f)=>g.mData.filter(f),has:(a,v)=>a.includes(v),find:(a,f)=>a.find(f)};S.Un={...S.Un,remove:(a,v)=>{const i=a.indexOf(v);if(i>=0)a.splice(i,1)}};
 S.Lg={};for(const name of ['sort','rec','doMerge','rotate','gcd','lower','upper','swap'])S.Lg[name]=fn(P['sort_'+name].source);
 S.Hf=function(){};S.Zf=function(){};S.hacksawCasino={PubSub:{getChannel:()=>({publish(){}})}};
 let input,attempts=[],visible,stickied,sticky,result;
 const actor={get_turbo:()=>input.turbo,get_superTurbo:()=>input.super_turbo,get_turboMode:()=>0,isLargeWin:()=>input.large_win,getStickies:()=>sticky};
 const casino={fsmController:{get_currentStateName:()=>['Other','IdleState','FreespinTrainResultState'][input.state]},get_winFactorTierOffset:()=>input.tier_offset};
 const model={get_width:()=>5,get_height:()=>5,get_symbols:()=>supplied,getRevealMode:()=>['other','multiplier_presentation','full_duel','bonusfeaturewon'][input.reveal],presentedSymbolAttentions:new Map(),presented:{h:{}},eventGrid:null,messagePrefix:''};
 const slot={reelActor:actor};const base={};for(const name of ['filter','filterSymbol','filterSymbolName','filterSticky','filterState','filterSettings','filterRevealMode','filterCountupWin','filterTotalWinFactor','getSymbolGrid'])base[name]=fn(P[name].source);
 const starts={base:fn(E.base_presentation_start.source.slice(6)),text:fn(E.text_presentation_start.source.slice(6)),line:fn(E.winline_start.source.slice(6)),action:fn(P.action_start.source)};
 const instances=specs.map(spec=>{
  const kind=spec.captureKind,isCell=kind==='Tween'||kind==='Animation';
  const self=Object.assign(Object.create(base),{type:spec.type,_filters:spec.filters,_model:model,_reelActor:actor,_casinoModel:casino,_slotModel:slot,_gridConf:{getCellDelays:m=>m.mapToGrid(()=>0)},_instances:{h:{}},_presentationIndex:spec.captureIndex,_configDuration:spec.duration,_config:spec.config,owner:{getFromParentsByName:()=>model},get_name:()=>kind,get_maxDuration:()=>0,after:()=>pending,_gameChannel:{publish(){}},presentSymbol:(_a,_w,p)=>{self.cells|=1<<(p.y*5+p.x);return pending},createInstance:(...args)=>{self.didStart=true;hooks?.created?.(spec,...args);if(!isCell)throw accepted;return{delay:0,trigger:pending,showTrigger:pending,completeTrigger:pending}}});
  if(kind==='Action')self._config={endAtQuickStop:false};
  return{instance:{captureIndex:spec.captureIndex,type:spec.type,start(win,h,phase,u,summary,callback){hooks?.beforeStart?.(spec,win,phase,summary,callback);self.didStart=false;self.cells=0;let future;try{future=starts[isCell?'base':kind.toLowerCase()==='winline'?'line':kind.toLowerCase()].call(self,win,h,phase,u,summary,callback)}catch(error){if(error!==accepted)throw error;future=pending}attempts.push([spec.captureIndex,future!=null?self.cells:-1]);return hooks?.started?hooks.started(spec,win,future!=null?self.cells:-1):future},end:win=>hooks?.end?.(spec,win)??null}};
 });
 const map=list=>list?.map(s=>instances[s.captureIndex])??null;
 const rr={_reelModel:model,_reelActor:actor,_gameChannel:{publish(){}},hideSymbols(){},showSymbols(){},_specialLines:{h:{}},_lockPresentations:[]};
 for(const key of ['gridInitLines','winInitLines','winLines','winExitLines','gridExitLines','idleGridInitLines','idleWinInitLines','idleLines','idleWinExitLines','idleGridExitLines'])rr['_'+key]=map(renderer[key]);
 for(const [k,list] of Object.entries(renderer.specialLines.h))rr._specialLines.h[k]=map(list);
 const show=fn(E.grid_renderer_show_win.source.slice(8));
 function run(test){
  input={...test};for(const k of ['total_factor','tier_offset'])if(typeof input[k]==='string')input[k]=Number(input[k]);casino.autoplay=input.autoplay;casino.winFactor=input.total_factor;
  const objects=new Map();const grid=values=>new Grid(5,5,values.map(v=>{if(v==null)return null;const[s,o]=v;if(!objects.has(o))objects.set(o,{symbol:{...supplied[s],presented:[]}});const a=objects.get(o);assert.equal(a.symbol.id,supplied[s].id,'Aliased assets must have identical symbols');return a}));
  visible=grid(test.visible);stickied=test.stickied?grid(test.stickied):null;sticky=new Grid(5,5,Array.from({length:25},(_,i)=>test.sticky_present&(1<<i)?0:null));result=test.result_present==null?null:new Grid(5,5,Array.from({length:25},(_,i)=>test.result_present&(1<<i)?0:null));
  model.eventGrid=result;model.visibleSymbols=visible;model.settledSymbols=visible;model.stickiedGrid=stickied;actor.currentEndRevealArgs=result?{passThroughConfig:{result}}:null;
  attempts=[];const win={mask:Array.from({length:25},(_,i)=>test.mask&(1<<i)?'1':'0').join(''),symbol:test.symbol==null?null:String(supplied[test.symbol].id),winAmount:String(test.cents),count:String(test.count),winFactor:input.total_factor,pos:test.position?{x:test.position[0],y:test.position[1]}:null};
  const phase={_hx_index:Math.min(test.phase,13),id:test.phase===14?'fullColor':test.phase===15?'halfColor':'unknown'};if(test.phase>=14)phase._hx_index=12;
  const summary=test.summary===0?S.Kg.None:{_hx_index:0,v:test.summary===2};win.stick=!!test.stick;const future=show.call(rr,win,phase,summary,!!test.suppress_end);hooks?.returned?.(future);return attempts;
 }
 return{run,specs,renderer,sandbox:S,fn,instance:rr,model,change(values){Object.assign(input,values);casino.autoplay=input.autoplay;casino.winFactor=input.total_factor}};
}
module.exports={make};
if(require.main===module){const t={turbo:false,super_turbo:false,autoplay:false,state:0,reveal:0,large_win:false,total_factor:1,tier_offset:0,phase:4,summary:0,symbol:1,cents:10,count:3,mask:31,visible:Array.from({length:25},(_,i)=>[1,i]),sticky_present:0};console.log(make().run(t))}
