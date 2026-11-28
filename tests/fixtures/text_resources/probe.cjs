// Literal gd/engine/controller/number/font/fitting execution. TRS matrices,
// font-plane bounds, camera bounds and resource/scene factories are leaves.
const fs=require('fs'),path=require('path'),crypto=require('crypto'),assert=require('assert'),Module=require('module');
const base=path.join(__dirname,'../text_presentation/engine-widget.cjs');let code=fs.readFileSync(base,'utf8');
const expected='755112f22364ac591ac7c9017ffcab43785871385048589bd62cc647b3a302af';assert.equal(crypto.createHash('sha256').update(code).digest('hex'),expected,'base widget changed');
assert.equal(process.argv[7],'0'); // reserved; case environments run separately
const doc=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json')));
for(const f of Object.values(doc.functions))assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
const env=Number(process.argv[8]);assert([0,1,2].includes(env));
const models=[{p:[0,0,0],s:[1,1,1],bounds:[-.35,-.3,-10,.35,.3,10]},
 {p:[1.8,1.85,0],s:[1.2,.8,1],bounds:[-2,-2,-10,2,2,10]},
 {p:[-1.8,1.8,0],s:[-1.1,1.3,1],bounds:[-2,-2,-10,2,2,10]}];
const options=models[env];
// A complete affine model here is diagonal TRS. Include hidden vh numbers:
// original vh sets the raw object's 524288 bounds flag even when invisible.
const helper=`
const res=require(${JSON.stringify(path.join(__dirname,'../number_text/resource.cjs'))})(S);
const geometry=${JSON.stringify(options)};
function absolute(raw){
 const o=objectMap.get(raw),p=o?o.position:{x:0,y:0,z:0},s=o?o.scaling:{x:1,y:1,z:1};
 if(!raw.parent)return {p:[p.x,p.y,p.z],s:[s.x,s.y,s.z]};
 const a=absolute(raw.parent);return {p:a.p.map((v,i)=>v+a.s[i]*[p.x,p.y,p.z][i]),s:a.s.map((v,i)=>v*[s.x,s.y,s.z][i])};
}
function haxe(a){return {_11:a.s[0],_12:0,_13:0,_21:0,_22:a.s[1],_23:0,_31:0,_32:0,_33:a.s[2]}}
function box(raw,own=false){
 const o=objectMap.get(raw),a=absolute(raw);let bounds=null;
 if(o?.glyphSource?.()){
  const g=o.glyphSource(),xs=[g.left,g.right].map(x=>a.p[0]+a.s[0]*x),ys=[-g.height/2,g.height/2].map(y=>a.p[1]+a.s[1]*y);
  bounds={xMin:Math.min(...xs),xMax:Math.max(...xs),yMin:Math.min(...ys),yMax:Math.max(...ys),zMin:a.p[2],zMax:a.p[2]};
 }
 if(!own)for(const child of raw.children??[]){const b=box(child);if(!b)continue;if(!bounds)bounds={...b};else for(const k of['x','y','z']){bounds[k+'Min']=Math.min(bounds[k+'Min'],b[k+'Min']);bounds[k+'Max']=Math.max(bounds[k+'Max'],b[k+'Max'])}}
 return bounds;
}
Obj.prototype.getBounds=function(){return box(this.object)??{xMin:0,xMax:0,yMin:0,yMax:0,zMin:0,zMax:0}};
Obj.prototype.setScale=function(s){this.scaling.x=this.scaling.y=this.scaling.z=s};
S.Ul=function(){};S.Ul.prototype.intersection=ev(${JSON.stringify(doc.functions.intersection.source)});
S.Ol=function(x,y,z){Object.assign(this,{x,y,z})};
proto.resetFitTransform=ev(${JSON.stringify(doc.functions.reset.source)});
proto.fitToBounds=ev(${JSON.stringify(doc.functions.fit.source)});
const actualUpdate=ev(${JSON.stringify(doc.functions.update.source)});
class NumberComp extends NumberPart{
 constructor(name){super(0);base(this);bind(this.object,name);this.drawn=false;res.init(this,name,variant<=4?0:1);this.object.glyphSource=()=>this.glyphState}
 set_value(n){res.set.call(this,n);log('number.set_value',{name:this.object.debugName,value:n})}
 clone(){const n=new NumberComp(this.object.debugName+'.clone');for(const k of['x','y','z']){n.object.position[k]=this.object.position[k];n.object.scaling[k]=this.object.scaling[k]}return n}
 updateValue(dt){res.update.call(this,dt)}
 update(dt){F.prototype.update.call(this,dt);log('number.update',{name:this.object.debugName});this.updateValue(dt)}
}
`;
const old=code.split('\n').find(s=>s.startsWith('class NumberComp extends NumberPart'));assert(old);code=code.replace(old,helper);
const bind='o.debugName=name;return o';assert(code.includes(bind));
code=code.replace(bind,`o.debugName=name;o.object.getAbsPos=()=>haxe(absolute(o.object));o.object.globalToLocal=p=>{const a=absolute(o.object);return{x:(p.x-a.p[0])/a.s[0],y:(p.y-a.p[1])/a.s[1],z:(p.z-a.p[2])/a.s[2]}};return o`);
code=code.replace('worldF.object.object.scene=scene;','worldF.object.object.scene=scene;for(const[i,k]of["x","y","z"].entries()){worldF.object.position[k]=geometry.p[i];worldF.object.scaling[k]=geometry.s[i]}');
assert(code.includes('_config:{disableFitting:true,position:'));
code=code.replace('_config:{disableFitting:true,position:','_config:{getFitBounds:()=>({xMin:geometry.bounds[0],yMin:geometry.bounds[1],zMin:geometry.bounds[2],xMax:geometry.bounds[3],yMax:geometry.bounds[4],zMax:geometry.bounds[5]}),disableFitting:false,position:');
code=code.replace('resetFitTransform(){},','resetFitTransform:proto.resetFitTransform,fitToBounds:proto.fitToBounds,');
code=code.replace("componentUpdate.call(this,dt)}});","actualUpdate.call(this,dt)}});");
code=code.replace("for(const name of ['C','B','v'])S[name]={};","for(const name of ['C','B','v'])S[name]={x:0,y:0,z:.1};");
code=code.replace("S.Ws=function(config){log('text-created');","S.Ws=function(config){c._config.position=config.args[6];log('text-created');");
const prefix="log('frame-end',{outerScale:";assert(code.includes(prefix));
code=code.replace(prefix,`log('frame-end',{resources:{numberTransforms:[c._countup?absolute(c._countup.object.object):null,c._multiplierCountup?absolute(c._multiplierCountup.object.object):null],fit:(()=>{const o=c._posContainer._compMap.h.F.object;return[o.scaling.x,o.position.x,o.position.y]})(),bounds:box(c._posContainer._compMap.h.F.object.object),measured:c._currSize??null,amountWorld:c._countup?box(c._countup.object.object,true):null,multiplierWorld:c._multiplierCountup?box(c._multiplierCountup.object.object,true):null,amountGlyph:c._countup?.glyphState??null,multiplierGlyph:c._multiplierCountup?.glyphState??null},outerScale:`);
code=code.replace("{variant,hasMultipliers,overrideDuration,deltas,creationFrame:",`{model:geometry,environment:${env},variant,hasMultipliers,overrideDuration,deltas,creationFrame:`);
const child=new Module(base,module);child.filename=base;child.paths=module.paths;child._compile(code,base);
