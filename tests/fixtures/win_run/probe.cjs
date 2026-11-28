'use strict';
const fs=require('fs'),path=require('path'),vm=require('vm'),assert=require('assert'),crypto=require('crypto');
const out=fs.realpathSync(process.argv[2]);
for(const root of [path.join(__dirname,'../..'),path.join(__dirname,'../../../assets')])assert(path.relative(fs.realpathSync(root),out).startsWith('..'+path.sep));
for(const n of ['summary-source.bin','summary-source.json'])assert(!fs.lstatSync(path.join(out,n),{throwIfNoEntry:false}));
const doc=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json')));
for(const f of Object.values(doc.functions))assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
const grid=JSON.parse(fs.readFileSync(path.join(__dirname,'../win_groups/source.json')));
for(const f of grid.snippets)assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
const lookup=n=>grid.snippets.find(f=>f.name===n).source;
const S={};vm.createContext(S);
vm.runInContext(`function Fg(high,low){this.high=high;this.low=low}
const toBig=v=>(BigInt(v.high)<<32n)|BigInt(v.low>>>0);
const fromBig=n=>new Fg(Number(BigInt.asIntN(32,n>>32n)),Number(BigInt.asIntN(32,n)));
const Rg={parseString:v=>fromBig(BigInt(v))},Dg={toString:v=>toBig(v).toString(),divMod:(a,b)=>({quotient:fromBig(toBig(a)/toBig(b)),modulus:fromBig(toBig(a)%toBig(b))})};
const Eg={ucompare:(a,b)=>(a>>>0)<(b>>>0)?-1:(a>>>0)>(b>>>0)?1:0};
const tr={parseInt:parseInt,string:String},sr={reduce:(a,f,seed)=>a.reduce(f,seed)},X={copy:v=>({...v})},Vn={findIndex:(a,p)=>a.findIndex(p)};
globalThis._={_casinoModel:{betAmount:fromBig(100n)},_model:{tiers:[{val:0},{val:1},{val:10},{val:100},{val:1000}]}};
globalThis.factor=${doc.functions.currency_prefix.source};
${['h','On','el'].map(lookup).join('\n')}
h.prototype={${lookup('forEach')}};
el.prototype=Object.create(h.prototype);el.prototype.${lookup('mapToGrid').replace('mapToGrid:','mapToGrid=')};
${doc.functions.constructor.source}
globalThis.summarize=${doc.functions.summary.source.slice('summarizeWins:'.length)};
globalThis.model={_model:{get_width:()=>5,get_height:()=>5,tiers:_._model.tiers}};
globalThis.setStake=n=>{_._casinoModel.betAmount=fromBig(BigInt(n))};`,S);
const win=(amount,count,mask)=>({symbol:3,mask:mask.toString(2).padStart(25,'0').split('').reverse().join(''),count:String(count),winAmount:String(amount),baseWinAmount:'1',winMultipliers:[2,3]});
const cases=[{stake:100,wins:[]},{stake:30,wins:[win(1,3,7),win(2,4,0x1084),win(3,5,0x1f00000)]},{stake:100,wins:[win('9007199254740993',5,1),win('9007199254740997',3,2)]}];
let seed=0x9e3779b9;function random(){seed^=seed<<13;seed^=seed>>>17;seed^=seed<<5;return seed>>>0}
for(let i=0;i<240;i++)cases.push({stake:[10,30,70,200,10000][random()%5],wins:Array.from({length:random()%16},()=>win(1+random(),1+random()%5,random()&0x1ffffff))});
const chunks=[Buffer.from('WRSUM001')];
const u8=n=>{const b=Buffer.alloc(1);b.writeUInt8(n);chunks.push(b)},u16=n=>{const b=Buffer.alloc(2);b.writeUInt16LE(n);chunks.push(b)},u32=n=>{const b=Buffer.alloc(4);b.writeUInt32LE(n);chunks.push(b)},u64=n=>{const b=Buffer.alloc(8);b.writeBigUInt64LE(BigInt(n));chunks.push(b)},f64=n=>{const b=Buffer.alloc(8);b.writeDoubleLE(n);chunks.push(b)};
u16(cases.length);const records=[];
for(const c of cases){
 S.setStake(c.stake);c.wins.forEach(w=>S.factor(w));
 const summary=S.summarize.call(S.model,c.wins,true,true,null);
 assert.equal(summary.symbol,null);assert.equal(summary.winMultipliers,null);assert.equal(summary.baseWinAmount,'0');assert.equal(summary.mask,'1'.repeat(25));
 u8(c.wins.length);u32(c.stake);
 for(const w of c.wins){u32([...w.mask].reduce((m,b,i)=>m|(b==='1'?1<<i:0),0)>>>0);u8(Number(w.count));u64(w.winAmount);f64(w.winFactor)}
 u32(0x1ffffff);u8(Number(summary.count));u64(summary.winAmount);f64(summary.winFactor);
 S.setStake(100);const converted={winAmount:summary.winAmount};S.factor(converted);f64(converted.winFactor);
 records.push({input:c,summary});
}
const data=Buffer.concat(chunks);fs.writeFileSync(path.join(out,'summary-source.bin'),data);
fs.writeFileSync(path.join(out,'summary-source.json'),JSON.stringify({scope:doc.scope,controlled_tier_thresholds:[0,1,10,100,1000],cases:records},null,2)+'\n');
console.log(JSON.stringify({passed:true,cases:cases.length,bytes:data.length,sha256:crypto.createHash('sha256').update(data).digest('hex')}));
