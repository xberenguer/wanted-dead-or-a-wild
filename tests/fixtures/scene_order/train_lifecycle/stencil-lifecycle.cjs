'use strict';
const replay=require('../replay.cjs');
// Call-target/state fixture, not a full normal spin or game-state replay.
const fs=require('fs'),vm=require('vm'),path=require('path'),assert=require('assert');
const B=require('./probe.cjs'),{S,model,renderer,assets,grid}=B;
const d=JSON.parse(fs.readFileSync(path.join(__dirname,'lifecycle-source.json'),'utf8'));
const fn=k=>vm.runInContext('('+d.functions[k].source+')',S),events=[];
S.eo={Equal:{_hx_index:2,name:'Equal'}};S.uo=function(){this.setFunc=(...args)=>{this.args=args}};
S.rr={addStencil:fn('symbol_add_stencil')};
S.cg.hasSymbolFlag=fn('symbol_flag');S.su={Result:{_hx_index:0},CenteredResult:{_hx_index:1},HiddenDuringReveal:{_hx_index:2}};
S.h.prototype.getCol=fn('grid_get_col');
function install(a,initial=false){
 const raw=a.symbolObject.object,material=a.symbolObject.materials[0];material.passes??={stencil:null};for(const method of['setDiffuse','setFixedWidth','setFixedHeight'])material[method]??=()=>{};
 raw.material=material;raw.get_mesh=()=>raw;raw.get_material=()=>material;raw.getMeshes=()=>[{material}];raw.getMaterials=()=>[material];
 a.object.materials=[material];a.object.getChildAt=i=>a.object.object.children[i];
 a.set_stenciled=function(value){events.push({event:'set_stenciled',asset:this.key,value});return fn('symbol_stencil').call(this,value)};
 a.animator.stencilActiveAnimations=function(value){events.push({event:'stencilActiveAnimations',asset:a.key,value:value??true});return fn('stencil_animations').call(this,value)};
 if(initial)a.set_stenciled(false);return a;
}
for(const a of assets)install(a,true);
const create=model.createSymbol;model.createSymbol=function(...args){const symbol=create.apply(this,args);install(symbol.object);return symbol};
model.get_stencil=()=>({keepSymbolsStenciled:false,revealBehavior:{_hx_index:0}});model.currentReelAttentions={h:{}};model.messagePrefix='';
renderer._config.hideSymbolsUnderSticky=true;renderer._config.useStencil=true;renderer.hideStickyPosDuringReveal=false;
const stickyCell=4,backing=model.visibleSymbols.mData[stickyCell];
const mask=new S.el(5,5,Array.from({length:25},(_,i)=>i===stickyCell));
renderer.showStickies(mask,false,false); // literal Train act argument keepSymbolState=false
const sticky=model.stickiedGrid.mData[stickyCell];install(sticky.object);
assert.notEqual(sticky,backing);assert.equal(model.visibleSymbols.mData[stickyCell],backing);assert.equal(backing.object.object.visible,true);
const basePass=sticky.object.symbolObject.materials[0].passes;
assert.equal(basePass.stencil,null);assert.equal(sticky.object.stenciled,false);
// The source WILD_STICKY declaration is non-overlay. This controlled active
// descriptor therefore points at the SAME original tile, not a separate mesh.
sticky.object.animator._activeAnimations.h.WILD_STICKY={_hx_index:0,anim:{element:sticky.object.symbolObject.object,animator:{update(){},cancel(){}}}};
model.activateSymbolPresentation(sticky,true);const stickyUid=sticky.object.__id__;
function state(phase){const visible=model.visibleSymbols.mData.filter(Boolean);const s={phase,sticky:sticky.object.key,uid:sticky.object.__id__,sticky_stencil:basePass.stencil,sticky_stenciled:sticky.object.stenciled,active_mesh_same_base:sticky.object.animator._activeAnimations.h.WILD_STICKY.anim.element===sticky.object.symbolObject.object,visible_backing:visible.some(x=>x===backing)?backing.object.object.visible:null,visible_equal_count:visible.filter(x=>x.object.symbolObject.materials[0].passes.stencil!=null).length};events.push({event:'state',...s});return s}
state('new-sticky-pending-static');sticky.object.animator.stencilActiveAnimations();state('new-sticky-ready-loop');
const startCell=fn('legacy_start_cell');
renderer._reveal={start(){for(let col=0;col<5;col++)for(const symbol of model.visibleSymbols.getCol(col,[]).filter(Boolean))startCell(symbol);return{handle(){}}}};
const startReveal=fn('start_reveal');
for(let spin=1;spin<=2;spin++){
 const before=events.length;startReveal.call(renderer);const spinState=state('spin'+spin+'-visible-start-callback');
 assert.equal(spinState.visible_equal_count,25);assert.equal(backing.object.object.visible,true);
 assert.equal(basePass.stencil,null);assert.equal(sticky.object.stenciled,false);assert.equal(sticky.object.__id__,stickyUid);
 assert(!events.slice(before).some(x=>x.event==='set_stenciled'&&x.asset===sticky.object.key));
 // Actual endReel per-visible-symbol callback and its queued after(0). The
 // real visible grid has margin rows here; controlled null margins preserve
 // the same recipient row coordinates without simulating rolling/fillers.
 model.visibleSymbols=model.visibleSymbols.getCenterResized(5,7,null);const queued=[];
 S.__endContext={_model:model,after(){return{handle(f){queued.push(f)}}}};
 const endCell=vm.runInContext('(function(h){return ('+d.functions.legacy_end_cell.source+')})(__endContext)',S);
 model.visibleSymbols.eachCells((symbol,cell)=>{if(symbol)endCell({symbol,cell})});
 assert(queued.length===25);for(const f of queued)f();
 const endState=state('spin'+spin+'-end-visible-callbacks');assert.equal(endState.visible_equal_count,0);assert.equal(basePass.stencil,null);
 const ids=model.currentGrid.mData.slice();model.setGrid(grid(ids),false);const ready=state('spin'+spin+'-landed-setGrid-ready');
 assert.equal(ready.visible_equal_count,0);assert.equal(basePass.stencil,null);assert.equal(sticky.object.__id__,stickyUid);
 assert.equal(model.stickiedGrid.mData[stickyCell],sticky);
}
// A later new sticky leaves the old loop/material and the new cell's backing.
const newCell=3,newBacking=model.visibleSymbols.mData[newCell];renderer.showStickies(new S.el(5,5,Array.from({length:25},(_,i)=>i===newCell)),false,false);
assert.equal(model.visibleSymbols.mData[newCell],newBacking);assert.equal(newBacking.object.object.visible,true);assert.equal(model.stickiedGrid.mData[stickyCell],sticky);assert.equal(basePass.stencil,null);state('later-new-sticky-ready-old-loop-retained');
replay.write(path.join(__dirname,'stencil-lifecycle-trace.json'),JSON.stringify({source_sha256:d.source_sha256,scope:'literal Train keep=false showStickies, SymbolObject stencil setter, Ja stencil copier, renderer startReveal, LegacySpin start/end per-visible-symbol callbacks and model.setGrid; actual callback recipients with controlled active non-overlay tile pointer/null margins/queued-after flush; NOT a full normal spin, RNG, phase timing, real tile animation or GPU raster replay',counts:d.counts,events},null,2)+'\n');
console.log('PASS controlled Train sticky/backing stencil targets across two source callback waves',events.length,'events');
