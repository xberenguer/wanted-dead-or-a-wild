'use strict';
const replay=require('../replay.cjs');
const fs=require('fs'),path=require('path'),vm=require('vm'),assert=require('assert');
const doc=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json'),'utf8')),E=doc.functions;
const named=(name,index)=>({name,_hx_index:index});
const S={eo:{LessEqual:named('LessEqual',7),Always:named('Always',0),Equal:named('Equal',2)},xl:{Alpha:named('Alpha',1),None:named('None',0)},Je:{NONE:{}},Jl:{Back:'Back',Both:'Both',None:'None'},ao:{Add:'Add'},$l:{One:'One',Zero:'Zero',SrcAlpha:'SrcAlpha',OneMinusSrcAlpha:'OneMinusSrcAlpha'},Id:{REFRESH:{}},ve:{fromBacking:x=>x},be:function(x,y,z,w){Object.assign(this,{x,y,z,w})},z:{init(){}}};vm.createContext(S);const literal=k=>vm.runInContext('('+E[k].source+')',S);
S.Yu=literal('tile_config_constructor');S.ju={create:c=>c};
const lineConfig=literal('tileplane_create').call({_config:{scale:.7,tile:{label:'controlled-original-winline-resource'},fixedWidth:1,fixedHeight:1}},{});
assert.equal(lineConfig.blendMode,S.xl.Alpha);assert.equal(lineConfig.depthTest,S.eo.LessEqual);
let symbolConfig;const stop={};S.ju.create=c=>{symbolConfig=c;throw stop};try{literal('from_tile')({t:{label:'controlled-original-symbol-resource'},width:350,height:350},0,{},null,S.eo.Always)}catch(e){if(e!==stop)throw e}
assert.equal(symbolConfig.blendMode,S.xl.Alpha);assert.equal(symbolConfig.depthTest,S.eo.Always);
function pass(){const p={stencil:null};for(const n of['blendOp','blendAlphaOp','blendSrc','blendAlphaSrc','blendDst','blendAlphaDst','depthWrite','culling','enableLights','depthTest'])p['set_'+n]=v=>{p[n]=v};p.setPassName=v=>p.passName=v;p.setBlendMode=literal('pass_blend');return p}
S.au=function(){this.passes=pass();this.textureShader=null;this.getDefaultProps=literal('material_default_props');this.refreshProps=literal('material_refresh');this.set_props=x=>{this.props=x;this.refreshProps()};this.set_blendMode=literal('material_blend');this.set_castShadows=x=>{this.castShadows=x};this.set_receiveShadows=x=>{this.receiveShadows=x};this.getPass=()=>({set_culling(){}});this.setDiffuse=()=>{};this.setFixedWidth=()=>{};this.setFixedHeight=()=>{}};S.au.create=literal('tile_material_create');
S.qa=function(){this.flags=0};S.zt=function(object){this.object=object};
const Tile=literal('tile_constructor');let lastMaterial;Tile.prototype.createMeshDefault=function(mat){lastMaterial=mat;throw stop};
S.ju.create=c=>c;const CabinetConfig=literal('tileplane_config_constructor'),cabinetConfig=literal('tileplane_create').call({_config:new CabinetConfig({label:'controlled-original-reel_bg'},1.6,S.xl.Alpha,S.eo.Always,1,1,null)},{});
const profiles=[];
for(const[name,cfg]of[['winline',lineConfig],['static-or-sticky-original',symbolConfig],['cabinet',cabinetConfig]]){
 try{new Tile(cfg)}catch(e){if(e!==stop)throw e}
 const m=lastMaterial,p=m.passes;
 assert.equal(p.passName,'alpha');assert.equal(p.depthWrite,true);assert.equal(p.culling,'Back');assert.equal(p.blendSrc,'SrcAlpha');assert.equal(p.blendDst,'OneMinusSrcAlpha');assert.equal(p.blendAlphaSrc,'One');assert.equal(p.blendAlphaDst,'OneMinusSrcAlpha');assert.equal(m.castShadows,false);assert.equal(m.receiveShadows,false);assert.equal(p.stencil,null);
 profiles.push({name,depthTest:p.depthTest.name,depthWrite:p.depthWrite,culling:p.culling,blendSrc:p.blendSrc,blendDst:p.blendDst,blendAlphaSrc:p.blendAlphaSrc,blendAlphaDst:p.blendAlphaDst,passName:p.passName,passLayerDefault:0,castShadows:m.castShadows,receiveShadows:m.receiveShadows,stencil:p.stencil,scope:'literal actual resource creator → Yu defaults → Tile ctor → TileMaterial.create → actual Material refresh/blend; controlled material storage and mesh stop leaf'});
}
const StencilConfig=literal('stencil_config_constructor'),sc=new StencilConfig(null,null,null,null);assert.equal(sc.keepSymbolsStenciled,false);
let lastFunc;S.uo=function(){this.setFunc=(...args)=>{lastFunc=args}};
const materials=[{passes:{stencil:null}}];literal('symbol_add_stencil')(materials[0]);assert.equal(lastFunc[0],S.eo.Equal);assert.deepEqual(lastFunc.slice(1),[1,1,0]);
literal('symbol_stencil').call({stenciled:true,object:{getMaterials:()=>materials}},false);assert.equal(materials[0].passes.stencil,null);
// Execute the actual Wanted animation declarations for controlled LOW_1/WILD
// metadata. Only flag/resource binding is inspected; no tile pixels are played.
S.Ie=function(){this.h={}};S.th={atlases:{}};for(const name of['low_1','wild','wild_sticky'])S.th.atlases[name]={animation:{frames:['controlled-resource-frame'],width:350,height:350}};
S.cc=literal('tile_animation_constructor');S.za=function(name,animator,tile,element,animation,isSymbol){Object.assign(this,{name,animation})};S.Eh={Tile:anim=>({_hx_index:0,anim})};
const animations=literal('wanted_animations').call({gameModel:{gameInfo:{symbols:[{name:'LOW_1'},{name:'WILD'}]}}}).h;
const animationProfiles=[];
for(const name of['LOW_1','WILD','WILD_STICKY']){const a=animations[name].anim.animation;assert.equal(a.overlay,false);assert.equal(a.keepStencil,false);assert.equal(a.depthTest,S.eo.Always);assert.equal(a.fps,name==='WILD_STICKY'?30:35);assert.equal(a.loop,name==='WILD_STICKY');animationProfiles.push({name,fps:a.fps,loop:a.loop,overlay:a.overlay,keepStencil:a.keepStencil,depthTest:a.depthTest.name,scope:'literal cc/getAnimations declarations; controlled metadata/resource leaves'})}
assert(!E.play_tile.source.includes('stencil'));
const copyCases=[];
for(const baseStencil of[null,{label:'controlled-existing-equal-stencil'}]){
 const activePass={stencil:{label:'old-active-stencil'}};
 const target={_config:{symbol:{object:{getChildAt:()=>({getMeshes:()=>[{material:{passes:{stencil:baseStencil}}}]})}}},_activeAnimations:{h:{WILD_STICKY:{_hx_index:0,anim:{element:{get_mesh:()=>({material:{passes:activePass}})}}}}}};
 literal('stencil_animations').call(target);assert.equal(activePass.stencil,baseStencil);copyCases.push({base:baseStencil,defaultCopyResult:activePass.stencil});
 literal('stencil_animations').call(target,false);assert.equal(activePass.stencil,null);
}
const glCalls=[],driver={curTarget:null,rightHanded:false,curColorMask:15,curStEnabled:true,defStencil:{opBits:0,maskBits:0},gl:{disable:n=>glCalls.push(['disable',n]),enable:n=>glCalls.push(['enable',n]),colorMask(){}},selectMaterialBits(){},selectStencilBits(op,mask){glCalls.push(['bits',op,mask])}};
const select=literal('gl_select_material');select.call(driver,{bits:0,culling:{_hx_index:1},colorMask:15,stencil:null});assert.equal(driver.curStEnabled,false);assert.deepEqual(glCalls[0],['disable',2960]);
select.call(driver,{bits:0,culling:{_hx_index:1},colorMask:15,stencil:{opBits:2,maskBits:1}});assert.equal(driver.curStEnabled,true);assert(glCalls.some(x=>x[0]==='enable'&&x[1]===2960));
replay.write(path.join(__dirname,'material-trace.json'),JSON.stringify({source_sha256:doc.source_sha256,profiles,animation_profiles:animationProfiles,animation_stencil_copy:copyCases,gl_null_stencil_disables_test:{calls:glCalls,scope:"literal GlDriver.selectMaterial with GL-call logger; no raster/shader capture"},symbol_stencil:{wanted_keepSymbolsStenciled_default:false,enabled_compare:['Equal',1,1,0],set_stenciled_false_removes_pass_stencil:true},scope:'source material constructor/default/control-flow proof; no GPU shader compilation, stencil raster, depth precision or pixel blending capture'},null,2)+'\n');
console.log('3 actual-source material paths + 3 animation configs + stencil-copy assertions passed');
