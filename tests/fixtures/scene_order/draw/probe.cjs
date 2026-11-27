'use strict';
const replay=require('../replay.cjs');
const fs=require('fs'),path=require('path'),vm=require('vm'),assert=require('assert');
const doc=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json'),'utf8')),E=doc.functions;
const S={Math,cg:{},z:{update(){}},sr:{find:(a,f)=>a.find(f),eachi:(a,f)=>a.forEach(f),each:(a,f)=>a.forEach(f),any:(a,f)=>a.some(f),pushIf:(a,p,x)=>{if(p)a.push(x)}},ar:{MIN_DEPTH_PRECISON:15259021896696422e-21}};vm.createContext(S);const literal=k=>vm.runInContext('('+E[k].source+')',S);
S.Gl=function(){};S.Gl.prototype.zero=literal('matrix_zero');S.Gl.prototype.multiply=literal('matrix_multiply');S.Gl.prototype.identity=literal('matrix_identity');S.Gl.prototype.initScale=literal('matrix_scale');S.Gl.prototype.initInverse=literal('matrix_inverse');
S.Ol=function(x=0,y=0,z=0){Object.assign(this,{x,y,z})};S.On=function(x=0,y=0){Object.assign(this,{x,y})};
S.Wl=function(){};S.Wl.prototype.loadMatrix=function(){};S.ve={fromBacking:x=>x,to3dPoint:x=>new S.Ol(x.x,x.y,x.z)};S.be=function(x,y,z,w){Object.assign(this,{x,y,z,w})};
S.dn=literal('camera_constructor');for(const[k,n]of[['camera_update','update'],['camera_matrix','makeCameraMatrix'],['camera_frustum','makeFrustumMatrix'],['camera_inverse','getInverseViewProj']])S.dn.prototype[n]=literal(k);
S.$=literal('viewport_constructor');S.Q={BASE_NAME:'app'};S.pt={BASE_NAME:'scene'};
const cases=[];
function matrixData(m){return Object.fromEntries(Object.entries(m).filter(([k])=>/^_[1-4][1-4]$/.test(k)))}

function camera(reverseDepth,screenRatio=1){const camera=new S.dn;const scene={camera};const config=new S.$(null,null,null,new S.be(0,0,10,null),null,null,100,null,null,null,null);literal('viewport_init').call({_config:config,owner:{getFromParentsByName:n=>n==='app'?{}:{scene3d:scene}}});camera.reverseDepth=reverseDepth;camera.screenRatio=screenRatio;camera.update();return camera}
S.cg.getSymbol=literal('get_symbol');
function holder(name){const raw={name,parent:null},w={object:raw,z:0,get_parent(){return raw.parent},set_z(v){this.z=v},get_z(){return this.z}};return w}
for(const active of[false,true])for(const reverseDepth of[false,true]){
 const rawRoot={children:[],addChild(x){if(x.parent)x.parent.removeChild(x);x.parent=this;this.children.push(x)},removeChild(x){this.children=this.children.filter(y=>y!==x);x.parent=null}};
 const assets=Array.from({length:25},(_,cell)=>{const object=holder('cell'+cell);rawRoot.addChild(object.object);return{object:{id:0,object,restingZPosition:0},cell}});
 const grid={mW:5,mH:5,mData:assets,mapCells:literal('grid_map'),filterDuplicates:literal('grid_distinct')};
 const model={visibleSymbols:{},stickiedGrid:grid,animationZOffset:.001,sortDirection:{_hx_index:0},get_symbols:()=>[{id:0,zPos:0}],getCellSortIndex:literal('cell_sort_index'),getSymbolZ:literal('symbol_z'),_activeSymbolPresentations:{h:{},set(a,n){a.__id__??=a.object.object.name;this.h[a.__id__]=n}}};
 model.sortGrid=literal('model_sort');model.sortGrid(grid,.002);assert.deepEqual(rawRoot.children.map(x=>x.name),Array.from({length:25},(_,i)=>'cell'+i));
 const resting=assets.map(x=>x.object.restingZPosition);
 assert(resting.every((z,i)=>Math.abs(z-(.002+(24-i)*S.ar.MIN_DEPTH_PRECISON))<1e-16));
 if(active)for(const a of assets)literal('activate').call(model,a,true);
 const cameraNow=camera(reverseDepth),nodes=assets.map((a,cell)=>({cell,pass:{layer:0},obj:{absPos:{_41:(cell%5-2)*.55,_42:(2-(cell/5|0))*.5,_43:a.object.object.z}},next:null}));
 // Actual h3d emit prepends; this initial order is deliberately reversed.
 // Strict per-cell Z differences, not emission/UID order, decide final sorting.
 nodes.reverse();for(let i=0;i<nodes.length-1;i++)nodes[i].next=nodes[i+1];
 const passes={current:nodes[0]};literal('depth_sort').call({ctx:{camera:cameraNow}},false,passes);
 const order=[];for(let n=passes.current;n;n=n.next)order.push(n.cell);
 assert.deepEqual(order,Array.from({length:25},(_,i)=>24-i));
 cases.push({active,reverseDepth,camera:{pos:cameraNow.pos,target:cameraNow.target,up:cameraNow.up,rightHanded:cameraNow.rightHanded,fovY:cameraNow.fovY,zNear:cameraNow.zNear,zFar:cameraNow.zFar},resting_z:resting,active_z:assets.map(x=>x.object.object.z),draw_order:order,emission_order:nodes.map(x=>x.cell),matrix:{...cameraNow.m}});
}
// Source emitPass prepends each mesh; stable depth sort runs afterward.
S.oi=function(){};
function ordered(cameraNow,objects){const ctx={allocPool:null,allocFirst:null,passes:[]};for(const o of objects)literal('emit_pass').call(ctx,{layer:o.layer??0,passId:0},o);const before=[];for(let n=ctx.passes[0];n;n=n.next)before.push(n.obj.name);const passes={current:ctx.passes[0]};literal('depth_sort').call({ctx:{camera:cameraNow}},false,passes);const after=[];for(let n=passes.current;n;n=n.next)after.push({name:n.obj.name,depth:n.depth,world:{x:n.obj.absPos._41,y:n.obj.absPos._42,z:n.obj.absPos._43},layer:n.pass.layer});return{emission:objects.map(o=>o.name),prepended:before,draw:after}}
S.dc={Linear:{_hx_index:0}};
for(const keepSymbolState of[false,true])for(const reverseDepth of[false,true]){
 const rawRoot={children:[],addChild(x){if(x.parent)x.parent.removeChild(x);x.parent=this;this.children.push(x)},removeChild(x){this.children=this.children.filter(y=>y!==x);x.parent=null}};
 const make=(name,cell)=>{const w=holder(name);rawRoot.addChild(w.object);return{object:{id:0,object:w,restingZPosition:0},cell,name}};
 const ordinary=Array.from({length:25},(_,i)=>make('ordinary'+i,i));
 const stickyCells=[1,8,13],sticky=Array.from({length:25},(_,i)=>stickyCells.includes(i)?make('sticky'+i,i):null);
 const makeGrid=mData=>({mW:5,mH:5,mData,mapCells:literal('grid_map'),filterDuplicates:literal('grid_distinct')});
 const visible=makeGrid(ordinary),stickied=makeGrid(sticky);
 const model={visibleSymbols:visible,stickiedGrid:stickied,animationZOffset:.001,sortDirection:{_hx_index:0},get_symbols:()=>[{id:0,zPos:0}],getCellSortIndex:literal('cell_sort_index'),getSymbolZ:literal('symbol_z'),_activeSymbolPresentations:{h:{},set(a,n){a.__id__??=a.object.object.name;this.h[a.__id__]=n}}};
 model.sortGrid=literal('model_sort');model.sortGrid(visible,0);
 for(const i of[0,12,24])literal('activate').call(model,ordinary[i],true);
 for(const i of[1,8])literal('activate').call(model,sticky[i],true);
 // Source keep=true alias/SpinProps branch hides its distinct backing; actual
 // Train keep=false creates a separate sticky and leaves backing visible.
 const nodes=ordinary.filter((a,i)=>!keepSymbolState||!stickyCells.includes(i)).map(a=>({name:a.name,kind:[0,12,24].includes(a.cell)?'ordinary-active':'ordinary-static',absPos:{_41:.01+(a.cell%5-2)*.55,_42:-.07+(2-(a.cell/5|0))*.5,_43:a.object.object.z}}));
 for(const i of stickyCells){const a=sticky[i];nodes.push({name:a.name,kind:i===1?'sticky-pending-static':i===8?'sticky-active-glow':'sticky-rest-before-actor',absPos:{_41:.01+(i%5-2)*.55,_42:-.07+(2-(i/5|0))*.5,_43:a.object.object.z}})}
 // Literal getMidPoints on a controlled horizontal source-sized path. The
 // line spline leaf supplies z0 points and identity orientation; no GPU art.
 const spline={getCurveSegment(i){return{getPoint(t){return{x:(i-2+t)*.55,y:0,z:0,w:1}},getOrientation(){const m=new S.Gl;m.identity();return m}}}};
 const matrices=literal('winline_midpoints').call({_config:{lineShape:S.dc.Linear,offset:new S.be(0,0,-.01,0)}},spline,5);
 assert.deepEqual(Array.from(matrices,m=>Number(m._43.toFixed(3))),[-.01,-.009,-.008,-.007]);
 for(let i=0;i<matrices.length;i++){const m=matrices[i];nodes.push({name:'line'+i,kind:'winline-segment',absPos:{_41:.01+m._41,_42:-.07+m._42,_43:m._43}})}
 nodes.unshift({name:'cabinet',kind:'original-reel-background',absPos:{_41:0,_42:.15,_43:-.02}});
 const result=ordered(camera(reverseDepth),nodes);
 const expected=['cabinet','line0','line1','line2','line3',...Array.from({length:25},(_,i)=>24-i).filter(i=>(!keepSymbolState||!stickyCells.includes(i))&&![0,12,24].includes(i)).map(i=>'ordinary'+i),'ordinary24','ordinary12','ordinary0','sticky13','sticky8','sticky1'];
 assert.deepEqual(result.draw.map(x=>x.name),expected);
 cases.push({kind:'mixed-stage-alpha',keepSymbolState,reverseDepth,parent_offset:{x:.01,y:-.07,z:0},hidden_visible_backing_cells:keepSymbolState?stickyCells:[],stage_note:'sticky1 is activated immediately but still shows its static face during the tile delay; sticky13 is an explicit controlled pre-actor resting state, not a claimed normal rendered frame',objects:nodes,...result});
}
for(const names of[['first','second'],['second','first']]){const r=ordered(camera(false),names.map(name=>({name,absPos:{_41:0,_42:0,_43:.2}})));assert.deepEqual(r.draw.map(x=>x.name),names.toReversed());cases.push({kind:'exact-depth-tie-prepend',...r})}
// Distinct pass layers precede depth in the original comparator.
{const r=ordered(camera(false),[{name:'layer1-far',layer:1,absPos:{_41:0,_42:0,_43:-.1}},{name:'layer0-near',layer:0,absPos:{_41:0,_42:0,_43:.2}}]);assert.deepEqual(r.draw.map(x=>x.name),['layer0-near','layer1-far']);cases.push({kind:'layer-before-depth',...r})}
replay.write(path.join(__dirname,'trace.json'),JSON.stringify({source_sha256:doc.source_sha256,scope:'literal Wanted-configured camera/matrix, grid sortZ/activate, emitPass prepend and H3D alpha depthSort; mixed static/active/pending-sticky/glow/line fixtures with controlled planar geometry; no GPU/stencil-raster/pixel capture or full normal-frame claim',cases},null,2)+'\n');
const square=camera(false,1);replay.write(path.join(__dirname,'square-camera.json'),JSON.stringify({source_sha256:doc.source_sha256,viewport:{width:466,height:466},pos:square.pos,target:square.target,up:square.up,fovY:square.fovY,rightHanded:square.rightHanded,zNear:square.zNear,zFar:square.zFar,m:matrixData(square.m),mcam:matrixData(square.mcam),mproj:matrixData(square.mproj),inverse:matrixData(square.getInverseViewProj())},null,2)+'\n');
module.exports={camera,literal,matrixData,ordered,source:doc};
console.log(cases.length+' literal camera/gridZ/mixed alpha/emit-tie/layer cases passed');
