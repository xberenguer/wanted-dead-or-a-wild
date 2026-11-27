const replay=require('../replay.cjs');
// Literal client pool/model/Grid/reset methods. Geometry/material/animation
// leaf objects are controlled spies; no complete normal spin or GPU is claimed.
const fs=require('fs'),vm=require('vm'),assert=require('assert'),path=require('path');
const evidence=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json'),'utf8'));
const E=evidence.functions,trace=[];let stage='init',serial=0;
const record=(event,data={})=>trace.push({stage,event,...data});
const S={Math,Object,Array,parseFloat,console,d:{$haxeUID:100},sr:{},Re:{},Fe:{},cg:{},z:{},er:{prototype:{}},nr:{thrown:x=>new Error(x)},tr:{string:String},ar:{REFERENCE_SIZE:512},ju:class Tile{},m1:{values:m=>Object.values(m.h)},_1:{equality:(a,b)=>a===b},ve:{toVector4:x=>x},Ie:class StringMap{constructor(){this.h={}}},On:function(x,y=0){Object.assign(this,{x,y})},Un:{substr:(s,a,n)=>s.substr(a,n)}};
S.sr.each=(a,f)=>{for(const x of a??[])f(x)};S.sr.eachi=(a,f)=>{(a??[]).forEach(f)};S.sr.find=(a,f)=>a.find(f);S.sr.filterNull=a=>(a??[]).filter(x=>x!=null);S.sr.any=(a,f)=>(a??[]).some(f);S.sr.reduce=(a,f,initial)=>a.reduce(f,initial);S.sr.pushIf=(a,p,x)=>{if(p)a.push(x)};S.sr.distinct=(a,eq=(x,y)=>x===y)=>a.filter((x,i)=>!a.slice(0,i).some(y=>eq(x,y)));
S.Re.toArray=(a,start,len)=>a.slice(start,start+len);
vm.createContext(S);const literal=k=>vm.runInContext('('+E[k].source+')',S);
S.he=literal('bound_method_helper');
for(const[k,name]of[['array_blit','blit'],['array_nullify','nullify']])S.Re[name]=literal(k);
S.Fe.compute=literal('pool_growth');S.f=literal('pool_constructor');
for(const[k,name]of[['pool_preallocate','preallocate'],['pool_get','get'],['pool_put','put'],['pool_resize','resize']])S.f.prototype[name]=literal(k);
S.h=literal('grid_base_ctor');S.el=literal('grid_ctor');S.el.prototype=Object.create(S.h.prototype);
for(const[k,name]of[['grid_set_all','setAll'],['grid_get_row','getRow'],['grid_set_row','setRow'],['grid_each','forEach']])S.h.prototype[name]=literal(k);
for(const[k,name]of[['grid_resize','getCenterResized'],['grid_map','mapCells'],['grid_each_cell','eachCells'],['grid_map_grid','mapToGrid'],['grid_map_mask','mapToGridByMask'],['grid_map_cells_mask','mapCellsByMask'],['grid_each_mask','eachCellsByMask'],['grid_get_data','get_dataGrid'],['grid_set_data','set_dataGrid'],['grid_distinct','filterDuplicates'],['grid_position','position']])S.el.prototype[name]=literal(k);
for(const[k,name]of[['get_symbol','getSymbol'],['get_id','getId'],['symbol_on_grid','setSymbolOnGrid']])S.cg[name]=literal(k);
S.rg={ObjectSymbol:object=>({_hx_index:0,object})};S.n1={max:a=>Math.max(...a)};S.xt=class IntMap{constructor(){this.h={}}};S.p_=function(){};S.d_=function(){};S.Md={Spin:model=>({model})};for(const n of['q_','fh','j_']){S[n]=function(){};S[n].BASE_NAME=n;}
S.z.init=literal('tween_init');S.z.resetTween=literal('tween_reset');S.z.update=()=>{};S.z.returnHome=o=>{record('symbol.returnHome',{asset:o.asset});return {handle(){}}};S.er.prototype.reset=literal('asset_reset');
const objectReset=literal('object_reset'),animatorCancel=literal('animator_cancel');
const V=(x,y=x,z=x,w=1)=>({x,y,z,w});
function rawNode(name){return{name,parent:null,children:[],getRotationQuat(){return{toEuler:()=>V(0)}},removeChild(x){this.children=this.children.filter(v=>v!==x);x.parent=null},addChild(x){if(x.parent)x.parent.removeChild(x);x.parent=this;this.children.push(x)}}}
function wrapper(raw,asset){const w={object:raw,asset,position:V(0),rotation:V(0),scaling:V(1),color:V(1),home:{pos:V(0),rotation:V(0),scale:V(1),color:V(1)},visible:true,setPosition(x,y,z){record('holder.setPosition',{asset,x,y,z});Object.assign(this.position,{x,y,z})},setRotation(x,y,z){Object.assign(this.rotation,{x,y,z})},setScale(x){record('holder.setScale',{asset,x});Object.assign(this.scaling,{x,y:x,z:x})},set_visible(x){this.visible=x;record('visible',{asset,value:x})},set_name(x){raw.name=x},get_parent(){return raw.parent},set_z(z){this.position.z=z},get_x(){return this.position.x},get_y(){return this.position.y},get_z(){return this.position.z},set_x(x){this.position.x=x},set_y(y){this.position.y=y},getMaterials(){return this.materials??[]},getMeshes(){return[]},cancel(){record('holder.cancel',{asset})},remove(){record('holder.remove',{asset});if(raw.parent)raw.parent.removeChild(raw)},getRotationQuat(){return{toEuler:()=>V(0)}}};return w}
const assets=[];
function attach(descriptor){this._attachments.h[descriptor.id]=descriptor;record('attachment.restored',{asset:this.key,id:descriptor.id})}
function makeAsset(id){const key=++serial,holder=rawNode('holder'+key),tile=new S.ju;Object.assign(tile,{parent:holder,children:[],flags:0,scaleX:350/512,scaleY:350/512,get_mesh(){return this},get_material(){return{setDiffuse(){},setFixedWidth(){},setFixedHeight(){}}}});holder.children.push(tile);const object=wrapper(holder,key),symbolObject=wrapper(tile,key);symbolObject.materials=[{mshader:{color__:V(1)}}];const a={id,key,object,symbolObject,size:{x:1,y:1},flags:0,velocity:0,_lastSpeed:0,restingZPosition:0,_attachments:{h:{},clear(){this.h={}}},get_attachments(){return this._attachments},attach,resetBlur(){},set_stenciled(x){this.stenciled=x;record('stenciled',{asset:key,value:x})},tile:{},tile2:null,_tileDimensions:{x:350,y:350},clone(){return makeAsset(id)},reset(){record('reset.begin',{asset:key});objectReset.call(this);record('reset.end',{asset:key})},update(){},getFirstMaterial(){return null}};a.animator={_config:{symbol:a},_activeAnimations:{h:{}},_doneHandlers:{h:{}},_queue:[],overrideAnimation:null,cancel(){record('animator.cancel',{asset:key});animatorCancel.call(this)},stencilActiveAnimations(){}};assets.push(a);record('factory',{asset:key,symbol:id});return a}
const configs=[1,2,3].map(id=>({id,name:'controlled-'+id,size:{x:1,y:1},asset:{object:{size:{x:1,y:1},clone:()=>makeAsset(id)}},initState:{_hx_index:3},rotation:{_hx_index:1}}));
const root=rawNode('reel-root'),renderer=new S.q_();renderer.object={object:root,addChild:r=>root.addChild(r)};
renderer.addAsset=literal('add_asset');renderer.removeAsset=literal('remove_asset');
const model={initialWidth:5,initialHeight:5,_config:{gridHeightMargin:0},get_symbols:()=>configs,revealProps:{_hx_index:3},reactProps:null,cloneMarginRows:false,animationZOffset:.001,_symbolStates:{h:{}},_activeSymbolPresentations:{h:{__keys__:{}}},get_stencil:()=>({keepSymbolsStenciled:true}),owner:{_compMap:{h:{q_:renderer}},getFromParentsByName:()=>renderer},get_width:()=>5,get_height:()=>5,get_symSize:()=>({x:.55,y:.5}),sortGrid(){record('sortGrid')},positionGrid(){record('positionGrid')}};
model._activeSymbolPresentations.set=literal('map_set');model._activeSymbolPresentations.keys=literal('map_keys');model._activeSymbolPresentations.remove=literal('map_remove');
S.ox=function(a){this.a=a;this.i=0;this.hasNext=()=>this.i<a.length;this.next=()=>a[this.i++]};
for(const[k,name]of[['model_set_grid','setGrid'],['model_create_symbol','createSymbol'],['model_remove_symbol','removeSymbol'],['model_activate','activateSymbolPresentation'],['model_deactivate','deactivateSymbolPresentation'],['model_deactivate_asset','deactivateAsset']])model[name]=literal(k);
renderer._reelModel=model;literal('model_init').call(model);
function grid(ids){return new S.el(5,5,ids)}
function snapshot(name){const it=model._activeSymbolPresentations.keys(),active=[];while(it.hasNext()){const a=it.next();active.push([a.key,a.__id__,model._activeSymbolPresentations.h[a.__id__]])}const pools={};for(const[id,p]of Object.entries(model.symPools.h))pools[id]={size:p.size,capacity:p.mCapacity,stack:p.mPool.slice(0,p.size).map(x=>x.object.key)};record('snapshot',{name,visible:model.visibleSymbols.mData.map(x=>x?.object.key??null),sticky:model.stickiedGrid?.mData.map(x=>x?.object.key??null)??null,active,pools});}
stage='fresh25';const first=Array.from({length:25},(_,i)=>1+i%3);model.setGrid(grid(first),false);assert.equal(model.visibleSymbols.mData.length,25);assert(assets.every(a=>a.__id__==null));snapshot('fresh25-no-uid');
stage='activate';for(const cell of[23,0,12,1])model.activateSymbolPresentation(model.visibleSymbols.mData[cell],false);model.activateSymbolPresentation(model.visibleSymbols.mData[23],false);snapshot('activation-order-not-allocation-order');let target=model.visibleSymbols.mData[23],oldUid=target.object.__id__;model.deactivateSymbolPresentation(target,false);assert.equal(model._activeSymbolPresentations.h[oldUid],1);model.deactivateSymbolPresentation(target,false);assert.equal(model._activeSymbolPresentations.h.__keys__[oldUid],undefined);model.activateSymbolPresentation(target,false);assert.equal(target.object.__id__,oldUid);snapshot('reinsertion-retains-uid');
stage='replace-grid';const before=model.visibleSymbols.mData.slice(),second=first.map((id,i)=>i%2?1+id%3:id),savedAttachment={id:'controlled-attachment',element:rawNode('controlled-attachment')};before[1].object._attachments.h[savedAttachment.id]=savedAttachment;model.setGrid(grid(second),false);assert.equal(model.visibleSymbols.mData[1].object._attachments.h[savedAttachment.id],savedAttachment);assert.equal(before[1].object._attachments.h[savedAttachment.id],undefined);for(let i=0;i<25;i++)if(i%2===0)assert.equal(model.visibleSymbols.mData[i],before[i]);snapshot('setGrid-alternating-replacements');
stage='replace-all';const old=model.visibleSymbols.mData.slice(),third=second.map(id=>1+id%3);model.setGrid(grid(third),false);assert(model.visibleSymbols.mData.every((a,i)=>a!==old[i]));snapshot('setGrid-all-replacements');
stage='queued-cancel';const queuedSymbol=model.visibleSymbols.mData[0],queued=queuedSymbol.object;model.activateSymbolPresentation(queuedSymbol,false);assert(Number.isInteger(queued.__id__));queued.animator._queue=[{delay:.2,animationType:{_hx_index:0,anim:{label:'controlled-delayed'}}}];queued.animator._activeAnimations.h['test']={_hx_index:0,anim:{animator:{cancel(){record('tile.cancel.callback',{asset:queued.key})}}}};queued.animator.overrideAnimation='old';queued.object.color.x=.3;queued.object.scaling.x=1.05;const queuedUid=queued.__id__;model.removeSymbol(model.visibleSymbols.mData[0]);assert.equal(queued.animator._queue.length,1);assert.equal(Object.keys(queued.animator._activeAnimations.h).length,0);assert.equal(queued.animator.overrideAnimation,null);assert.equal(queued.object.color.x,1);assert.equal(queued.object.scaling.x,1);assert.equal(queued.__id__,queuedUid);assert.equal(model._activeSymbolPresentations.h.__keys__[queuedUid],undefined);const pool=model.symPools.h[queued.id],poolSize=pool.size;renderer.removeAsset({_hx_index:0,object:queued});assert.equal(pool.size,poolSize);snapshot('cancel-retains-delayed-queue-and-uid');
stage='pool-reuse';const reused=model.createSymbol(queued.id);assert.equal(reused.object,queued);assert.equal(queued.animator._queue.length,1);assert.equal(queued.__id__,queuedUid);record('reused',{asset:queued.key,uid:queued.__id__??null,queue:queued.animator._queue.length});
stage='queued-dispatch-after-reuse';let dispatched=0;
S.Vn={count:m=>Object.keys(m.h).length};
queued.animator.playTileAnimation=function(clip){dispatched++;assert.equal(clip.label,'controlled-delayed');record('queued.tile.dispatch',{asset:queued.key,label:clip.label,delta:.201})};
literal('animator_update').call(queued.animator,.201);
assert.equal(dispatched,1);assert.equal(queued.animator._queue.length,0);assert.equal(queued.__id__,queuedUid);
// Controlled membership fixture: no sticky presentation actors are installed.
// This deliberately proves grid/pool operations separately from real WILD_STICKY
// animation registration/start. It is not a claim that the real game has no actors.
S.Yf=function(x,y,id,turbo,factor){Object.assign(this,{x,y,id,turbo,factor})};
S.G={inParallel:a=>({handle(f){f?.(a);return this}}),noise:x=>x};
renderer._config={hideSymbolsUnderSticky:false};renderer.hideStickyPosDuringReveal=false;
renderer._stickyPresentations=[];renderer._reelActor={get_turboMode:()=>null};
renderer._gameChannel={publish:(event,payload)=>record('publish',{name:event,payload})};
renderer.positionSym=literal('position_sticky');renderer.showStickies=literal('sticky_show');renderer.removeSticky=literal('remove_sticky');
function activeKeys(){const it=model._activeSymbolPresentations.keys(),a=[];while(it.hasNext())a.push(it.next().key);return a}
for(const [cell,keepResult]of[[2,false],[3,true]]){
 stage='sticky-'+(keepResult?'keep-result':'keep-backing');
 const original=model.visibleSymbols.mData[cell],originalUid=original.object.__id__;
 const activeBefore=activeKeys(),uidCounter=S.d.$haxeUID;
 const mask=new S.el(5,5,Array.from({length:25},(_,i)=>i===cell));
 renderer.showStickies(mask,true,false);
 const backing=model.visibleSymbols.mData[cell];
 assert.equal(model.stickiedGrid.mData[cell],original);
 assert.notEqual(backing,original);assert.equal(backing.object.id,original.object.id);
 assert.equal(model.stickiedMask.mData[cell],true);
 assert.deepEqual(activeKeys(),activeBefore);
 assert.equal(original.object.__id__,originalUid);assert.equal(S.d.$haxeUID,uidCounter);
 record('sticky.membership-not-activity',{cell,sticky:original.object.key,backing:backing.object.key,stickyUid:originalUid??null,active:activeKeys(),spinPropsBackingDistinct:true});
 renderer.removeSticky(original,new S.On(cell%5,cell/5|0),keepResult);
 assert.equal(model.stickiedGrid.mData[cell],null);assert.equal(model.stickiedMask.mData[cell],false);
 assert.equal(model.visibleSymbols.mData[cell],keepResult?original:backing);
 if(keepResult)assert.equal(model.currentGrid.mData[cell],original.object.id);
 assert.deepEqual(activeKeys(),activeBefore);
 record('sticky.removed',{cell,keepResult,visible:model.visibleSymbols.mData[cell].object.key});
 snapshot('sticky-removed');
}
const last={source:evidence.source_url,sha256:evidence.source_sha256,scope:'literal pool/init/setGrid/activeMap/remove/rr.reset/Ja.cancel/update/he; controlled 1x1 configs and geometry/material/attachment/clip-dispatch leaf spies; controlled one-cell sticky membership with no presentation actors and SpinProps distinct backing/remove branches; not a full normal spin or genuine sticky animation playback',trace};replay.write(path.join(__dirname,'trace.json'),JSON.stringify(last,null,2)+'\n');console.log('PASS literal pool + fresh25 + two setGrid replacements + active refs/reinsert + reset queue/pool reuse + delayed dispatch + controlled sticky/backing branches',trace.length,'events');
module.exports={S,literal,model,renderer,assets,grid,snapshot,record,evidence};
