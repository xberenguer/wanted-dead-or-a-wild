const fs=require('node:fs'),vm=require('node:vm'),path=require('node:path'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json')));for(const f of Object.values(fixture.functions))assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
class Future{constructor(){this.done=false;this.value=null;this.handlers=[]}getStatus(){return{_hx_index:this.done?3:1,result:{value:this.value}}}trigger(v=null){if(this.done)return;this.done=true;this.value=v;for(const h of this.handlers.slice())if(h.live)h.f(v);this.link?.cancel()}handle(f){if(this.done){f(this.value);return null}const h={live:true,f};this.handlers.push(h);return{cancel(){h.live=false}}}}
class Lazy extends Future{constructor(f){super();this.arm=f}handle(f){const h=super.handle(f);if(this.arm){const a=this.arm;this.arm=null;this.link=a(v=>this.trigger(v))}return h}}
const ready=v=>{const f=new Future;f.trigger(v);return f};
const samples=['mode\tturbo\ttime_ms\tkind\tvalue'];
for(const[mode,key]of[['Duel','feature_exit'],['Train','feature_exit_train'],['Dead','feature_exit_dead']])for(const turbo of[false,true]){
 let now=0,tweens=[],events=[],ambient=[];
 const note=(kind,value)=>{events.push({kind,value});samples.push(`${mode}\t${+turbo}\t${now}\t${kind}\t${value}`)};
 class Backing{constructor(){this.object={name:'backing'}}}Backing.BASE_NAME='backing';
 class Symbols{constructor(){this.object={name:'symbols'}}}Symbols.BASE_NAME='symbols';
 const scope={Math,B1:Future,I1:Lazy,S1:function(v){return ready(v?.value)},k1:function(v){this.value=v},T1:{get:v=>v?.value??null},F1:{Success:data=>({_hx_index:0,data})},R1:{orNull:v=>v.data},v1:{fromMany:hs=>({cancel(){for(const h of hs)h?.cancel()}})},G:{},
 sr:{each:(a,f)=>a.forEach(f),pushIf:(a,condition,v)=>{if(condition)a.push(v)}},be:function(x,y,z,w){Object.assign(this,{x,y,z,w})},ve:{fromBacking:x=>x},we:{Color:x=>x},Sa:Backing,J_:Symbols,
 sh:function(color,duration){this.color=color;this.duration=duration},ih:function(config){this.config=config;this.tweenDone=new Future},
 zc(_,actualTurbo){note('duel-prepare',+actualTurbo)},z:{tween(object,list){const f=new Future;tweens.push({object,list,f});note('start',object.name);return f}}};
 vm.createContext(scope);const load=k=>vm.runInContext('('+fixture.functions[k].source+')',scope);
 for(const k of['in_parallel','many','process_many','noise','map'])scope.G[{in_parallel:'inParallel',process_many:'processMany'}[k]??k]=load(k);
 scope.sh=load('ambient_config');scope.Se=load('group_options');scope.Ot=load('parallel_group');scope.ye=load('tween_config');scope.Oc=load('scene_rgb');
 const scene={add(c){ambient.push(c.config);return this}};
 const model={reelBg:{_compMap:{h:{backing:new Backing}}},trainRobberyElements:{trainSpeed:{dispose(){note('dispose','train-speed')}}},deadHandElements:{focusEffect:{dispose(){note('dispose','dead-focus')}}}};
 const actor={casinoModel:{turbospin:turbo},backgroundScene:scene,baseScene:scene,gameModel:model,slotModel:{reelActor:{owner:{_compMap:{h:{symbols:new Symbols}}}}}};
 const result=load(key).call(actor);assert.equal(tweens.length,2);assert.equal(ambient.length,2);for(const a of ambient){assert.equal(a.duration,.25);assert.equal(a.curve,null);assert.deepEqual([a.color.x,a.color.y,a.color.z,a.color.w],[.65,.65,.65,null])}
 const c=tweens[0].list[0];for(const t of tweens){assert.equal(t.list.length,1);assert.equal(t.list[0].duration,.25);assert.equal(t.list[0].from.w,1);assert.equal(t.list[0].to.w,0)}
 for(now of[0,1,25,50,125,200,249,250]){const t=now/250;note('alpha',c.from.w+(c.to.w-c.from.w)*c.curve(t));note('scene-rgb',1+(.65-1)*t)}
 now=250;assert(!result.done);tweens[0].f.trigger();assert(!result.done);assert(!events.some(e=>e.kind==='dispose'));note('first-complete','pending');tweens[1].f.trigger();assert(result.done);note('both-complete','resolved');
 assert.equal(events.filter(e=>e.kind==='dispose').length,mode==='Duel'?0:1);
 if(mode==='Duel')assert.equal(events.find(e=>e.kind==='duel-prepare').value,+turbo);
}
const text=samples.join('\n')+'\n',target=path.join(__dirname,'expected.tsv');
if(process.argv.includes('--write')){assert(!fs.existsSync(target));fs.writeFileSync(target,text)}else assert.equal(text,fs.readFileSync(target,'utf8'));
console.log(`${samples.length-1} original actor-entry events/opacity observations across6 normal/turbo cases matched`);
