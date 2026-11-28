// Execute literal gd.start through its actual CountupConfig position argument.
// Stop at that constructor: timing/ownership/rendering are separate fixtures.
const fs=require('fs'),path=require('path'),vm=require('vm'),crypto=require('crypto'),assert=require('assert');
const root=fs.realpathSync(process.argv[2]);
for(const forbidden of[path.resolve(__dirname,'../..'),path.resolve(__dirname,'../../../assets')]){
 const rel=path.relative(fs.realpathSync(forbidden),root);assert(rel.startsWith('..'+path.sep),'fixture/asset exports forbidden');
}
const dest=path.join(root,'placement-source.bin');assert(!fs.lstatSync(dest,{throwIfNoEntry:false}),'fresh export required');
const doc=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json')));
for(const f of Object.values(doc.functions))assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
class Grid{
 constructor(w,h,data){Object.assign(this,{mW:w,mH:h,mData:data??Array(w*h).fill(null)})}
 eachCells(f){this.mData.forEach((v,i)=>f(v,{x:i%this.mW,y:Math.floor(i/this.mW)}))}
 forEach(f){this.mData=this.mData.map((v,i)=>f(v,i%this.mW,Math.floor(i/this.mW)))}
}
const STOP={};let captured;
const S={Math,el:Grid,V:function(x,y,w,h){Object.assign(this,{x,y,w,h})},
 Kg:{None:{_hx_index:1}},tr:{parseInt:x=>parseInt(x,10)},id:function(){},rl:{id:x=>x.id},
 Rg:{parseString:BigInt},Fg:function(high,low){assert.equal(high,0);this.value=BigInt(low)},
 Dg:{divMod:(a,b)=>({quotient:a/b.value,modulus:a%b.value}),toString:String},
 z1:{trigger:()=>({listen(){}})},Ws:function(){},Ys:function(...args){captured=args[6];throw STOP},
 be:function(x,y,z,w){Object.assign(this,{x,y,z,w})},ve:{fromBacking:x=>x},oh:{MultiplyAdd:()=>({}),Instant:()=>({})},
 we:{Scale:x=>x},ye:function(){}};
vm.createContext(S);const ev=x=>vm.runInContext('('+x+')',S);
Grid.prototype.getValArea=ev(doc.functions.area.source);Grid.prototype.position=ev(doc.functions.position.source);
const start=ev(doc.functions.start.source);
const masks=new Set([0x1ffffff,1,(1<<24),1|(1<<4)|(1<<24)]);
for(let i=0;i<25;i++)masks.add(1<<i);
for(let y=0;y<5;y++)masks.add(31<<(5*y));
let x=0x12345678;for(let i=0;i<128;i++){x^=x<<13;x^=x>>>17;x^=x<<5;masks.add((x>>>0)&0x1ffffff||1)}
const rows=[];
for(const reg of doc.offset_assignments){
 assert.equal(crypto.createHash('sha256').update(reg.assignment).digest('hex'),reg.assignment_sha256);
 const offset=ev(reg.expression);
 for(const cell of[[.55,.5],[1,1],[.7,.3]])for(const mask of masks){
  let area;captured=null;
  const ctx={_model:{get_width:()=>5,get_height:()=>5,get_symSize:()=>({x:cell[0],y:cell[1]}),currentGrid:new Grid(5,5)},
   _instances:{h:{}},_config:{offset,delay:.05},getSymbolGrid:()=>({}),filter:()=>true,
   createInstance:()=>({}),after:()=>({handle:f=>f()})};
  const win={id:'fixture',mask:Array.from({length:25},(_,i)=>mask&(1<<i)?'1':'0').join(''),symbol:'1',winAmount:'100',winMultipliers:null};
  const grid=new Grid(5,5,Array.from({length:25},(_,i)=>!!(mask&(1<<i))));area=grid.getValArea(true);
  try{start.call(ctx,win,{},0,null,S.Kg.None)}catch(e){if(e!==STOP)throw e}
  assert(captured&&Object.values(captured).filter(v=>v!==null).every(Number.isFinite));
  rows.push({variant:reg.variant,mask,cell,area,position:[captured.x,captured.y,captured.z]});
 }
}
const b=Buffer.alloc(8+rows.length*49);b.write('WPLC');b.writeUInt32LE(rows.length,4);let at=8;
for(const r of rows){b.writeUInt8(r.variant,at++);b.writeUInt32LE(r.mask,at);at+=4;for(const n of r.cell){b.writeDoubleLE(n,at);at+=8}for(const k of['x','y','w','h'])b.writeUInt8(r.area[k],at++);for(const n of r.position){b.writeDoubleLE(n,at);at+=8}}
assert.equal(at,b.length);fs.writeFileSync(dest,b);console.log('Literal gd/grid placements:',rows.length,'cases,',b.length,'bytes');
