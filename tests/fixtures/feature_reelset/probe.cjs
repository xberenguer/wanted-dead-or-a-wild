// Literal original setReel/model/legacy reset flow. Controlled math, assets,
// futures and geometry leaves are explicitly scoped; no result/odds claim.
const replay=require('../scene_order/replay.cjs');
// Literal client pool/model/Grid/reset methods. Geometry/material/animation
// leaf objects are controlled spies; no complete normal spin or GPU is claimed.
const fs=require('fs'),vm=require('vm'),assert=require('assert'),path=require('path');
const evidence=JSON.parse(fs.readFileSync(path.join(__dirname,'../scene_order/train_lifecycle/source.json'),'utf8'));
const extra=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json'),'utf8'));const crypto=require('crypto');
for(const input of [evidence,extra]){assert.equal(input.source_sha256,'2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d');for(const [key,fn] of Object.entries(input.functions)){assert.equal(crypto.createHash('sha256').update(fn.source).digest('hex'),fn.sha256,'literal source changed: '+key);}}
const E={...evidence.functions,...extra.functions},trace=[];let stage='init',serial=0;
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
for(const [key,name] of [['grid_get_col','getCol'],['grid_set_col','setCol'],['grid_clone','clone'],['grid_cell_size','setCellSize'],['grid_scroll_position','setScrollPosition']])S.el.prototype[name]=literal(key);
S.il={patchCol:literal('patch_column')};
// All selected positions/pitches below are exactly representable halves. These
// arithmetic leaves do not claim arbitrary fixed-point rounding equivalence.
class ExactHalf { constructor(v){assert(Number.isFinite(v));this.v=v}toFloat(){return this.v}multiply(o){return new ExactHalf(this.v*o.v)}divide(o){return new ExactHalf(this.v/o.v)}negate(){return new ExactHalf(-this.v)}modulo(o){return new ExactHalf(this.v%o.v)}ceilTo(){assert(Number.isInteger(this.v*2));return this} }
S.r1={fromFloat:x=>new ExactHalf(x)};S.h1={fromInt:x=>new ExactHalf(x),zero:new ExactHalf(0),equals:(a,b)=>a.v===b.v};
S.Vd={IDLE:'literal-IDLE'};S.Cd=function(index,offset,state,_a,_b,_c,_d,pos){this.index=index;this.state=state;this.pos=pos};
S.kd=function(){};S.kd.BASE_NAME='literal-model';Object.setPrototypeOf(model,S.kd.prototype);
S.be=function(x,y,z,w){Object.assign(this,{x:x??0,y:y??0,z:z??0,w:w??0})};S.ve.fromBacking=x=>x;
model._reelSets={h:{}};model.get_reelSet=()=>model.reelSet;
for(const [key,name] of [['model_use_reelset','useReelset'],['model_refresh_data','refreshReelData'],['model_patch_data','patchReelData']])model[name]=literal(key);
model.positionGrid=literal('model_position_grid');model.sortGrid=literal('model_sort_grid');model.getCellSortIndex=literal('model_cell_sort');model.getSymbolZ=literal('model_symbol_z');model.sortDirection={_hx_index:0};S.ar.MIN_DEPTH_PRECISON=15259021896696422e-21;S.z.update=(object,delta)=>record('eager',{asset:object.asset,delta});
const resets={_model:model,_reels:Array.from({length:5},(_,index)=>({index,pos:new ExactHalf(index*.5)})),resetPatched:literal('legacy_reset_patched')};
const reveal={_model:model,_reels:resets,setReel:literal('reveal_set_reel')};
const initial=Array.from({length:25},(_,i)=>1+i%3);stage='initial';model.setGrid(grid(initial),false);model.visibleSymbols.columnIndexes=[0,1,2,3,4];model.visibleSymbols._cellSize={x:.55,y:.5};
model.positionGrid();
for(const a of assets)a.resetBlur=()=>record('resetBlur',{asset:a.key});
for(const cell of [23,0,12])model.activateSymbolPresentation(model.visibleSymbols.mData[cell],false);
function identities(){return model.visibleSymbols.mData.map(a=>({key:a.object.key,id:a.object.id,uid:a.object.__id__??null}))}
const before=JSON.stringify(identities());
model._reelSets.h.freespins_duel=new S.el(5,9,Array.from({length:45},(_,i)=>1+i%3));
stage='direct-duel-setReel';const oldGrid=model.currentGrid;reveal.setReel('freespins_duel',null,oldGrid);assert.equal(model.currentGrid,oldGrid);assert.equal(JSON.stringify(identities()),before);
assert.deepEqual(resets._reels.map(r=>r.pos.toFloat()),[0,.5,1,1.5,2]);
assert.equal(trace.filter(r=>r.stage===stage&&r.event==='resetBlur').length,25);assert.equal(trace.filter(r=>r.stage===stage&&r.event==='eager').length,25);
assert.equal(trace.filter(r=>r.stage===stage&&r.event==='reset.begin').length,0);
assert.equal(trace.filter(r=>r.stage===stage&&r.event==='factory').length,0);
snapshot('same-grid-entry-keeps-ids-uids-activity');
// Exercise the literal Duel entry's two separately completed futures.
function deferred(name){let resolved=false,value,handlers=[];return{handle(f){record('future.handle',{name});if(resolved)f(value);else handlers.push(f);return this},resolve(x){assert(!resolved);resolved=true;value=x;record('future.complete',{name});for(const f of handlers)f(x)}}}
S.tr.parseInt=x=>parseInt(x,10);S.C_=function FreespinDuelSpinState(){};
const dialog=deferred('source-dialog'),transition=deferred('source-entry-transition');
const actor={owner:{_compMap:{h:{[S.kd.BASE_NAME]:model}}},get_revealActions:()=>reveal};
const casino={accumulatedWin:0,getEventData:()=>({bonusFeatureWon:'freespins_duel',bonusFeatureCount:'10'}),popEvent(){record('casino.popEvent')}};
const enter={appModel:{resizeSignal:{emit:x=>record('resize',x)},stageSize:{x:466,y:466}},casinoModel:casino,slotModel:{reelActor:actor},publish:(channel,event,data)=>record('publish',{channel,event,data}),showFreespinDialog:()=>dialog,featureEnterSceneTransition:()=>transition,sceneModel:{removeScene:name=>record('scene.remove',{name})},fsm:{goto:state=>record('fsm.goto',{name:state.name})}};
stage='duel-enter-before-dialog';literal('duel_enter').call(enter);assert.equal(casino.gameMode,'freespins');assert.equal(casino.featureCounter,10);assert.equal(JSON.stringify(identities()),before);assert(!trace.some(r=>r.stage===stage&&r.event==='eager'));
stage='duel-enter-dialog-complete';dialog.resolve();assert.equal(JSON.stringify(identities()),before);assert.equal(trace.filter(r=>r.stage===stage&&r.event==='eager').length,25);assert(!trace.some(r=>r.event==='scene.remove'));
stage='duel-enter-transition-complete';transition.resolve();assert.equal(JSON.stringify(identities()),before);assert(trace.some(r=>r.event==='scene.remove'&&r.name==='featureSplash'));assert.equal(actor,enter.slotModel.reelActor);
// Source common exit delays its reel-set restoration until after(.5).
S.Sa=function(){};S.Sa.BASE_NAME='tile';S.J_=function(){};S.J_.BASE_NAME='anim';S.ha=function(){};S.ha.BASE_NAME='background';
const tile=new S.Sa;tile.object={name:'tile'};tile.setTile=(asset,size)=>record('tile.set',{asset,size});
const animation=new S.J_;animation.object={name:'animation'};
const bg=new S.ha;bg.swapBackground=asset=>record('background.swap',{asset});
actor.owner._compMap.h.tile=tile;actor.owner._compMap.h.anim=animation;
actor.setRevealMode=mode=>record('reveal.mode',{mode});
S.ye=function(...args){this.args=args};S.z.colorTo=(object)=>record('colorTo',{name:object.name});S.Oc=(scenes,alpha,duration)=>record('scene.fade',{alpha,duration});S.th={images:{reel_bg:'reel-bg',bg_main:'base-background'}};
S.hacksawCasino={PubSub:{getChannel:channel=>({publish:(event,data)=>record('channel.publish',{channel,event,data})})}};
S.G={async:work=>{const result=deferred('common-exit-result');work(value=>result.resolve(value));return result}};
const delay=deferred('after-.5');model._reelSets.h.default=new S.el(5,9,Array.from({length:45},(_,i)=>1+(i+1)%3));
const gameModel={reelBg:{_compMap:{h:{tile}}},background:{_compMap:{h:{background:bg}}}};
stage='exit-before-delay';const beforeExit=JSON.stringify(identities());literal('common_feature_exit')({removeScene:name=>record('scene.remove',{name})},gameModel,casino,{reelActor:actor},['base-background-scene','base-scene'],seconds=>{assert.equal(seconds,.5);record('after',{seconds});return delay});
assert.equal(model._currentReelSet,'freespins_duel');assert.equal(JSON.stringify(identities()),beforeExit);assert(!trace.some(r=>r.stage===stage&&r.event==='eager'));
stage='exit-after-delay';delay.resolve();assert.equal(casino.gameMode,'base');assert.equal(model._currentReelSet,'default');assert.equal(JSON.stringify(identities()),beforeExit);assert.equal(trace.filter(r=>r.stage===stage&&r.event==='eager').length,25);
// Dead's entry selects an empty data bank without setGrid(currentGrid).
const deadDialog=deferred('dead-dialog'),deadTransition=deferred('dead-transition');S.w_=function FreespinDeadSpinState(){};
model._reelSets.h.freespins_dead_empty=new S.el(5,9,new Array(45).fill(0));
const dead={...enter,showFreespinDialog:()=>deadDialog,featureEnterSceneTransition:()=>deadTransition};const beforeDead=JSON.stringify(identities()),oldCurrent=model.currentGrid;
stage='dead-enter-before-dialog';literal('dead_enter').call(dead);assert.equal(casino.featureCounter,3);assert.equal(model._currentReelSet,'default');
stage='dead-enter-after-dialog';deadDialog.resolve();assert.equal(model._currentReelSet,'freespins_dead_empty');assert.notEqual(model.currentGrid,oldCurrent);assert.equal(JSON.stringify(identities()),beforeDead);assert(!trace.some(r=>r.stage===stage&&r.event==='eager'));
stage='dead-enter-after-transition';deadTransition.resolve();assert.equal(JSON.stringify(identities()),beforeDead);
// Controlled precondition: intervening Dead reveal results have settled to
// this visible grid. No claim is made about their timing/outcome generation.
model.currentGrid=grid(initial);
model._reelSets.h.freespins_dead=new S.el(5,9,Array.from({length:45},(_,i)=>1+i%3));
const stopVisuals=new Error('controlled downstream Showdown visuals boundary');
S.He=function(){record('showdown.visualBoundary');throw stopVisuals};
stage='showdown-enter-prefix';
assert.throws(()=>literal('dead_showdown').call({slotModel:{reelActor:actor}}),error=>error===stopVisuals);
assert.equal(model._currentReelSet,'freespins_dead');assert.equal(JSON.stringify(identities()),beforeDead);
assert.equal(trace.filter(r=>r.stage===stage&&r.event==='eager').length,25);
assert.equal(trace.filter(r=>r.stage===stage&&r.event==='resetBlur').length,25);
const showdownTrace=trace.filter(r=>r.stage===stage);
assert.equal(showdownTrace[0].event,'reveal.mode');assert.equal(showdownTrace[0].mode,'multiplier_presentation');
assert.equal(showdownTrace.at(-1).event,'showdown.visualBoundary');
console.log(JSON.stringify({passed:true,events:trace.length,identities_retained:25,reset_blur_per_current_grid_set:25,animator_resets:trace.filter(r=>r.event==='reset.begin').length,new_objects_after_setup:trace.filter(r=>r.stage!=='init'&&r.stage!=='initial'&&r.event==='factory').length,entry_future_order:true,exit_wait_seconds:.5,dead_empty_bank_does_not_replace_visible_objects:true,showdown_rebind_precedes_visuals:true}));
replay.write(path.join(__dirname,'trace.json'),JSON.stringify(trace,null,2)+'\n');
