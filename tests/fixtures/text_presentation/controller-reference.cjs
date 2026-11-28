// Executes literal original controller/Nt/z methods; render/font bounds are fixtures.
const fs=require('fs'),vm=require('vm'),assert=require('assert'),path=require('path');
const sourceRoot=path.join(__dirname,'source');
const doc=JSON.parse(fs.readFileSync(path.join(sourceRoot,'source-evidence.json'),'utf8'));
const functions=JSON.parse(fs.readFileSync(path.join(sourceRoot,'functions.json'),'utf8')).functions;
const crypto=require('crypto');for(const [name,item]of Object.entries(functions)){assert.equal(crypto.createHash('sha256').update(item.source).digest('hex'),item.sha256,'literal helper changed '+name)}
const original=null;
const E=Object.fromEntries(doc.evidence.map(e=>[e.id,e.source]));
function fnAt(needle){assert(functions[needle],needle);return functions[needle].source;}
class Future{constructor(value,ready=false){this.value=value;this.ready=ready;this.callbacks=[];}handle(f){if(this.ready)f(this.value);else this.callbacks.push(f);return this;}trigger(v){if(this.ready)return;this.ready=true;this.value=v;for(const f of this.callbacks.splice(0))f(v);}eager(){return this;}}
const done=v=>new Future(v,true);
class Signal{constructor(){this.cells=[];this.busy=false;this.queue=[];this.handlers={invoke:v=>this.invoke(v)};}listen(cb){const c={cb,active:true};this.cells.push(c);return{cancel:()=>c.active=false};}invoke(v){if(this.busy){this.queue.push(v);return;}this.busy=true;const n=this.cells.length;for(let i=0;i<n;i++)if(this.cells[i].active)this.cells[i].cb(v);this.busy=false;this.cells=this.cells.filter(c=>c.active);if(this.queue.length)this.invoke(this.queue.shift());}}
const G={NOISE:done(null),map:(a,f)=>{const b=new Future;a.handle(v=>b.trigger(f(v)));return b;},and:(a,b)=>{const r=new Future;let ac=false,bc=false,av,bv;a.handle(v=>{ac=true;av=v;if(bc)r.trigger({a:av,b:bv});});b.handle(v=>{bc=true;bv=v;if(ac)r.trigger({a:av,b:bv});});return r;},noise:a=>G.map(a,()=>null),irreversible:f=>{const r=new Future;f(v=>r.trigger(v));return r;},inParallel:a=>{const r=new Future;let n=a.length;const v=[];if(!n)r.trigger(v);a.forEach((x,i)=>x.handle(x=>{v[i]=x;if(!--n)r.trigger(v);}));return r;}};
const z1={trigger:()=>new Signal,nextTime:(s,p)=>{const f=new Future;const t=s.listen(v=>{if(!p||p(v))f.trigger(v);});f.handle(()=>t.cancel());return f;}};
function Vec(x=0,y=0,z=0,w=1){Object.assign(this,{x,y,z,w});}
function be(x,y,z,w){Object.assign(this,{x,y,z,w});}
function TV(x=0,y=0,z=0,w=1){Vec.call(this,x,y,z,w);this._active=[];this._scheduled=[];this.tweenSignal=new Signal;this.get_isTweening=()=>!!(this._active.length+this._scheduled.length);}
const ve={fromBacking:x=>x,fromVector4:x=>x,clone:x=>new be(x.x,x.y,x.z,x.w),set:(x,y,n=false)=>{for(const k of['x','y','z','w'])x[k]=x[k]!=null||n?y[k]:null;return x;}};
const sandbox={Math,G,z1,Nt:{},z:{},ve,be,Y:Vec,Gt:TV,Un:{remove:(a,x)=>{const i=a.indexOf(x);if(i>=0)a.splice(i,1);}},sr:{reduce:(a,f,z)=>a.reduce(f,z),filterNull:a=>a.filter(x=>x!=null)},t1:{sum:a=>a.reduce((x,y)=>x+y,0),max:a=>Math.max(...a)},fc:{findIndexi:(a,f)=>a.findIndex(f)},ir:{__cast:x=>x},B1:Future,S1:function(k){return done(k.value);},k1:function(value){this.value=value;},F1:{Success:data=>({_hx_index:0,data})},he:(o,f)=>f.bind(o),nr:Error,lt:{sub:(a,b)=>a-b,leq:(a,b)=>a<=b,gt:(a,b)=>a>b},Je:{RIGHT:0,LEFT:1,TOP:2,BOTTOM:3},pt:{BASE_NAME:'scene'},D:null};
vm.createContext(sandbox);
const ev=s=>vm.runInContext('('+s+')',sandbox);
sandbox.ye=ev(E.vector_tween_ctor);sandbox.ye.prototype.clone=function(){return new sandbox.ye(ve.clone(this.to),this.from==null?null:ve.clone(this.from),this.delay,this.duration,this.time,this.curve,this.relative,this.curveDuration,this.repeat,this.onUpdate,this.onRepeat);};
sandbox.we={Position:v=>({_hx_index:0,v}),Rotate:v=>({_hx_index:1,v}),Scale:v=>({_hx_index:2,v}),Color:v=>({_hx_index:3,v})};
for(const name of['tween','cancelUsedAxis','cancel','setupTween','cancelTween','update','getDuration'])sandbox.Nt[name]=ev(fnAt('Nt.'+name+'=function'));
for(const name of['tween','update'])sandbox.z[name]=ev(fnAt('z.'+name+'=function'));
sandbox.ah=ev(fnAt('function(e,t,n,i,s,a,r,l,o){this.multiplicative=!1'));
sandbox.rh=function(tweens){this.tweens=tweens??null;};sandbox.lh=sandbox.rh;
sandbox.Sh=function(start,remove){Object.assign(this,{start:start??null,remove:remove??null});};
sandbox.oh={Instant:(duration,args)=>({_hx_index:2,duration,args}),MultiplyAdd:(duration,args)=>({_hx_index:0,duration,args}),Counting:(duration,countupDuration,args)=>({_hx_index:3,duration,countupDuration,args})};
sandbox._h=ev(fnAt('function(e,t,n,i,s,a,r,l,o,h,u){this.countToSum=!0'));
sandbox.hh=function(index,multiplier,value){Object.assign(this,{index,multiplier,value});};sandbox.ch=function(duration,value,multiplied){Object.assign(this,{duration,value,multiplied});};
function Cc(){this._onCompleteCallbacks=[];this._timeUntilNextEvent=0;this._running=false;this._index=0;this._funcs=[];this._loop=false;this._autoupdate=false;}
sandbox.Cc=Cc;Cc.prototype=ev(E.sequencer_prototype);
class Obj{constructor(width){this.width=width;this.visible=true;this.position=new TV;this.rotation=new TV;this.scaling=new TV(1,1,1,1);this.color=new TV(1,1,1,1);this.custom=new TV;this.updateComplete=new Signal;this.object={getRotationQuat:()=>({toEuler:()=>({x:0,y:0,z:0})}),getAbsPos:()=>({_11:1,_12:0,_13:0,_21:0,_22:1,_23:0,_31:0,_32:0,_33:1})};}set_visible(v){this.visible=v;}get_z(){return this.position.z;}set_z(v){this.position.z=v;}setPosition(x,y,z){Object.assign(this.position,{x,y,z});}getBounds(){return{xMin:-this.width/2,xMax:this.width/2,yMin:-.02,yMax:.02};}getMaterials(){return[];}setRotation(){} }
for(const[a,b]of[['x','position.x'],['y','position.y'],['z','position.z'],['scaleX','scaling.x'],['scaleY','scaling.y'],['scaleZ','scaling.z']]){const[k,p]=b.split('.');Obj.prototype['get_'+a]=function(){return this[k][p]};Obj.prototype['set_'+a]=function(v){this[k][p]=v};}
function F(object){this.object=object;}F.BASE_NAME='F';sandbox.F=F;
const numberCountTo=ev(fnAt('countTo:function(e,t,n,i){null==n&&(n=!0)'));
class NumberPart{constructor(width){this.object=new Obj(width);this._valueTween=new TV;this._endValue=0;this._startValue=0;this._centerReset=false;this._updateTrigger=new Signal;this.suffix=null;}countTo(...a){return numberCountTo.apply(this,a);}set_value(x){if(this._valueTween.get_isTweening())sandbox.Nt.cancel(this._valueTween);this._valueTween.x=x;}set_suffix(s){this.suffix=s;}cancel(){sandbox.Nt.cancel(this._valueTween);}clear(){this._valueTween._active=[];this._valueTween._scheduled=[];}skip(){sandbox.Nt.cancel(this._valueTween,true);this.updateValue(0);}updateValue(dt){sandbox.Nt.update(this._valueTween,dt);this._updateTrigger.invoke(null);}update(dt){sandbox.z.update(this.object,dt);this.updateValue(dt);}}
const methods={show:'countup_show',skip:'countup_skip',showInstantStep:'countup_instant',showMultiplyStep:'countup_multiply',showMultiplier:'countup_multiplier',tweenMultiplyCountups:'countup_tween_multiply'};
const proto={};for(const[k,id]of Object.entries(methods))proto[k]=ev(E[id].slice(E[id].indexOf(':')+1));
proto.makeTweensInstant=ev(fnAt('makeTweensInstant:function'));
proto.getMultiplierTargets=ev(fnAt('getMultiplierTargets:function'));
const componentUpdate=ev(E.component_update.slice(E.component_update.indexOf(':')+1)),after=ev(E.component_after.slice(E.component_after.indexOf(':')+1));
function run(name,style,dt,multiply=true,skipAt=-1,instant=false,chainStyle=null,suffix=null){
 let time=0,frame=0;const trace=[],controller=Object.create(proto);const amount=new NumberPart(.14),container=new Obj(0);
 Object.assign(controller,{_countup:amount,_scheduled:[],_predicates:[],_startArgs:null,_stepSequence:null,_cancelled:false,_skip:false,inited:true,_maxSize:null,_config:{disableFitting:true},_doneTriggers:{h:{},set(k,v){this.h[k.__id__]=v;},remove(k){delete this.h[k.__id__];}},owner:{_compMap:{h:{F:new F(container)}},getFromParentsByName:()=>({scene3d:{camera:{update(){}}}})},_tweenContainer:{_compMap:{h:{F:new F(container)}}},resetFitTransform(){},getStepBounds(){return done({_hx_index:0,data:{}});},addCountup(){},addMultiplier(){this._multiplierCountup=new NumberPart(.08);this._addedMultiplierCountup=new NumberPart(.08);this._multiplierCountup.object.set_visible(false);this._addedMultiplierCountup.object.set_visible(false);},onSkip:()=>done(null),after});
 for(const[k,event]of[['_showTrigger','show'],['_multiplyStartTrigger','start'],['_multiplyTrigger','apply'],['_multiplyRemoveTrigger','remove'],['_multiplyResultTrigger','result']]){controller[k]=new Signal;controller[k].listen(value=>trace.push({frame,time,event,value}));}
 const step=new sandbox._h(multiply?10:2,style,multiply?2:null,null,null,null,multiply?[2,3]:null);step.__id__=1;step.suffix=suffix;
 let future=controller.show(step,instant,false,true,multiply||!!chainStyle);future.handle(()=>{if(chainStyle){trace.push({frame,time,event:'base-complete'});const next=new sandbox._h(10,chainStyle,2,null,null,null,[2,3]);next.__id__=2;future=controller.show(next,false,false,true,true);future.handle(()=>trace.push({frame,time,event:'complete'}));}else trace.push({frame,time,event:'complete'});});
 const poses=[];
 for(frame=1;frame<=180;frame++){const delta=dt[(frame-1)%dt.length];time+=delta;if(frame===skipAt)controller.skip();componentUpdate.call(controller,delta);sandbox.z.update(container,delta);controller._countup.update(delta);controller._multiplierCountup.update(delta);controller._addedMultiplierCountup.update(delta);poses.push({frame,time,amount:amount._valueTween.x,multiplier:controller._multiplierCountup._valueTween.x,amountX:amount.object.position.x,multiplierX:controller._multiplierCountup.object.position.x,amountScale:amount.object.scaling.x,multiplierScale:controller._multiplierCountup.object.scaling.x,amountY:amount.object.position.y,amountZ:amount.object.position.z,multiplierY:controller._multiplierCountup.object.position.y,multiplierZ:controller._multiplierCountup.object.position.z,amountScaleZ:amount.object.scaling.z,multiplierScaleZ:controller._multiplierCountup.object.scaling.z,suffix:amount.suffix,amountStart:amount._startValue,amountEnd:amount._endValue,multiplierStart:controller._multiplierCountup._startValue,multiplierEnd:controller._multiplierCountup._endValue,amountCenterReset:amount._centerReset,multiplierCenterReset:controller._multiplierCountup._centerReset,visible:amount.object.visible,multiplierVisible:controller._multiplierCountup.object.visible,complete:future.ready,timers:controller._scheduled.map(t=>t.when)});if(future.ready&&frame>10&&poses.slice(-5).every(p=>p.amountScale===1))break;}
 return{name,dt,skipAt,instant,multiply,suffix,trace,poses};
}
module.exports={sandbox,proto,original,fnAt,componentUpdate,after,NumberPart,Obj,F,Signal,Future,G,Cc,ev};
