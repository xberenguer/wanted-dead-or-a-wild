// Literal eu.set_value/update and Wu.showChars. The geometry leaves are
// original atlas canvas dimensions, with no materials/GPU or fitting claims.
const fs=require('fs'),path=require('path'),vm=require('vm'),crypto=require('crypto'),assert=require('assert');
const source=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json')));
for(const f of Object.values(source.functions))assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
const meta=JSON.parse(fs.readFileSync(path.join(__dirname,'../../../assets/countup/metadata.json')));
class Obj{constructor(w,h){Object.assign(this,{w,h,x:0,y:0,z:0,scaleX:1,scaleY:1,scaleZ:1,flags:0})}clone(){return new Obj(this.w,this.h)}getMaterials(){return[]}getBounds(){return{xMin:-this.w/512*this.scaleX/2,xMax:this.w/512*this.scaleX/2,yMin:-this.h/512*this.scaleY/2,yMax:this.h/512*this.scaleY/2}}setRotation(){}setPosition(x,y,z){Object.assign(this,{x,y,z})}}
class Wrap{constructor(object){this.object=object}get_name(){return this.object.name}get_x(){return this.object.x}get_y(){return this.object.y}get_z(){return this.object.z}set_x(x){this.object.x=x}set_visible(){}setPosition(...v){this.object.setPosition(...v)}}
const geometry={Math,parseFloat,ar:{REFERENCE_SIZE:512},sr:{each:(a,f)=>a.forEach(f),reduce:(a,f,z)=>a.reduce(f,z),filterNull:a=>a.filter(x=>x!=null)},Un:{cca:(s,i)=>s.charCodeAt(i)},xl:{Alpha:0},io:{Linear:0},yc:{stencil(){}},zt:Wrap,z:{init(){}},nr:{thrown:e=>Error(e)}};
vm.createContext(geometry);const show=vm.runInContext('('+source.functions.showChars.source+')',geometry);
module.exports=function(S){
 S.qa={prototype:{update(){}}};S.Un.substr=(s,a,n)=>n==null?s.substr(a):s.substr(a,n);
 S.x1={trimCharsRight:(s,t)=>{while(s.length&&t.includes(s[s.length-1]))s=s.slice(0,-1);return s}};
 const set=vm.runInContext('('+source.functions.set.source+')',S),update=vm.runInContext('('+source.functions.update.source+')',S);
 return {
  init(n,name,font){
   n._countupConfig={showDecimals:!name.startsWith('multiplier'),showMinimumDecimals:false,decimalDigits:2,decimalSeparator:'.',thousandSeparator:null};
   n.prefix=name.startsWith('multiplier')?'x':null;n.suffix=null;n._textTweenColor=new S.Gt(1,1,1,1);n._updateTextTrigger=S.z1.trigger();n.glyphState=null;
   const gs=meta.glyphs.filter(g=>g.font===font),field={_lastW:0,_strings:[],_resourceObjects:{h:Object.fromEntries(gs.map(g=>[g.char,new Obj(...g.canvas)]))},_avgCharW:gs.reduce((a,g)=>a+g.canvas[0],0)/gs.length,_charH:gs[0].canvas[1],_config:{scale:.7,rotation:{x:0,y:0,z:0}},getMaterials:()=>[],get_anchor:()=>({_hx_index:4}),addChild(){}};
   n._textElement={update(){},showText(text,reset){
    field._strings=[];show.call(field,text,reset,font?-.02:-.08,{_hx_index:2});
    const bs=field._strings.filter(s=>s.object).map(s=>{const o=s.object.object,b=o.getBounds();return{min:o.x+b.xMin,max:o.x+b.xMax,height:b.yMax-b.yMin}});
    const left=Math.min(...bs.map(b=>b.min)),right=Math.max(...bs.map(b=>b.max));
    n.drawn=true;n.glyphState={text,lastWidth:field._lastW,left,right,height:Math.max(...bs.map(b=>b.height)),width:right-left};
   }};
  },set,update
 };
};
