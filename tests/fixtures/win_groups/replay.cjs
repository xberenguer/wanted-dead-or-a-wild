// Execute the pinned original Pc function and grid helpers. BigInt models only
// the haxe.Int64 parse/toString boundary; original split-word add/carry is intact.
const fs=require('fs'),path=require('path'),vm=require('vm'),crypto=require('crypto');
const base=__dirname,provenance=JSON.parse(fs.readFileSync(path.join(base,'source.json')));
for(const p of provenance.snippets)if(crypto.createHash('sha256').update(p.source).digest('hex')!==p.sha256)throw Error('Changedsource '+p.name);
const lookup=name=>provenance.snippets.find(p=>p.name===name).source;
const context=vm.createContext({});
const helpers=`function Fg(high,low){this.high=high;this.low=low}
const Rg={parseString(value){if(value==null)throw Error('MissingBaseAmount');const n=BigInt(value);return new Fg(Number(BigInt.asIntN(32,n>>32n)),Number(BigInt.asIntN(32,n)))}};
const Dg={toString(v){return ((BigInt(v.high)<<32n)|BigInt(v.low>>>0)).toString()}};
const Eg={ucompare(a,b){return (a>>>0)<(b>>>0)?-1:(a>>>0)>(b>>>0)?1:0}};
const tr={string:String,parseInt:parseInt},sr={reduce(a,fn,seed){return a.reduce(fn,seed)}};
`;
const code=helpers+['h','On','el'].map(lookup).join('\n')+'\nh.prototype={'+lookup('forEach')+'};\nel.prototype=Object.create(h.prototype);el.prototype.'+lookup('mapToGrid').replace('mapToGrid:','mapToGrid=')+';\n'+lookup('Pc')+'\nglobalThis.group=Pc;';
vm.runInContext(code,context);
const cases=[];const win=(symbol,mask,count,amount,base=null,wm=null)=>({symbol,mask:mask.toString(2).padStart(25,'0').split('').reverse().join(''),count:String(count),winAmount:String(amount),baseWinAmount:base==null?null:String(base),winMultipliers:wm});
cases.push([], [win(2,7,3,123)], [win(2,7,3,123,null,[])]);
cases.push([win(2,7,3,101,10,[2,5]),win(2,0x1084,5,202,20,[2,5]),win(2,0x1000000,4,303,30,[5,2])]);
cases.push([win(9,1,5,10),win(1,2,4,20),win(9,4,3,30),win(2,8,5,40),win(1,16,3,50)]);
cases.push([win(3,1,5,1),win(3,2,3,2,null,[0]),win(3,4,4,3,null,[])]);
cases.push([win(3,1,5,1,7,[0]),win(3,2,3,2,null,null)]);
cases.push([win(3,1,5,1,null,null),win(3,2,3,2,8,[0])]);
cases.push([win(4,1,5,'9007199254740993','9007199254740995',[3]),win(4,2,3,'9007199254740997','9007199254740999',[3])]);
cases.push([win(4,1,5,'9223372036854775807','-9223372036854775808',[3]),win(4,2,3,1,-1,[3])]);
let seed=0x6d2b79f5;function random(){seed^=seed<<13;seed^=seed>>>17;seed^=seed<<5;return seed>>>0}
const multipliers=[null,[],[0],[2],[5],[2,3],[3,2],[100,2,3,4,5]];
for(let i=0;i<240;i++){
 const a=[],n=random()%16;
 for(let j=0;j<n;j++)a.push(win(random()%8,random()&0x1ffffff,1+random()%5,String(BigInt(random())*137n),random()%3===0?null:String(BigInt(random())*59n),multipliers[random()%multipliers.length]));
 cases.push(a);
}
const chunks=[];const u8=n=>{const b=Buffer.alloc(1);b.writeUInt8(n);chunks.push(b)},u16=n=>{const b=Buffer.alloc(2);b.writeUInt16LE(n);chunks.push(b)},u32=n=>{const b=Buffer.alloc(4);b.writeUInt32LE(n);chunks.push(b)},i64=n=>{const b=Buffer.alloc(8);b.writeBigInt64LE(BigInt(n));chunks.push(b)};
chunks.push(Buffer.from('WINGRP01'));u16(cases.length);let failed=0;
for(const input of cases){
 const events=JSON.parse(JSON.stringify(input)).map((data,index)=>({at:'gridwin',data:{...data,ordinal:index}}));let result=null;
 try{result=context.group(events,5,5)}catch(e){if(!String(e).includes('MissingBaseAmount'))throw e;failed++}
 u8(input.length);u8(result===null?1:0);
 for(const w of input){u8(w.symbol);u32([...w.mask].reduce((a,c,j)=>a|(c==='1'?1<<j:0),0)>>>0);u8(Number(w.count));i64(w.winAmount);u8(w.baseWinAmount==null?0:1);i64(w.baseWinAmount??0);u8(w.winMultipliers==null?0:1);u8(w.winMultipliers?.length??0);for(let j=0;j<5;j++)u16(w.winMultipliers?.[j]??0)}
 if(result!==null){u8(result.length);u8(result.some(x=>!!x.data.winMultipliers)?1:0);for(const {data:w} of result){u8(w.ordinal);u32([...w.mask].reduce((a,c,j)=>a|(c==='1'?1<<j:0),0)>>>0);u8(Number(w.count));i64(w.winAmount);u8(w.baseWinAmount==null?0:1);i64(w.baseWinAmount??0)}}
}
const output=Buffer.concat(chunks),target=path.join(base,'source-cases.bin');
if(process.argv.includes('--write'))fs.writeFileSync(target,output);else if(!fs.readFileSync(target).equals(output))throw Error('Frozenoriginalsourcefixturechanged');
console.log(JSON.stringify({cases:cases.length,source_failures:failed,bytes:output.length,sha256:crypto.createHash('sha256').update(output).digest('hex')}));
