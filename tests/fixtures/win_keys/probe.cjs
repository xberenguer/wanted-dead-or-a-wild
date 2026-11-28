'use strict';
// Literal original function produces every expected key before Rust sees it.
const fs=require('fs'),path=require('path'),vm=require('vm'),crypto=require('crypto'),assert=require('assert');
const requested=path.resolve(process.argv[2]);
for(let p=requested;;p=path.dirname(p)){
 assert(!fs.lstatSync(p).isSymbolicLink(),'Export parent is a symlink');
 if(path.dirname(p)===p)break;
}
const out=fs.realpathSync(requested),repo=path.resolve(__dirname,'../../..');
assert([path.join(repo,'target'),path.resolve(repo,'../../work')].some(root=>{
 const rel=path.relative(root,out);return rel!==''&&!rel.startsWith('..'+path.sep)&&!path.isAbsolute(rel);
}),'Export must stay inside target/ or workspace work/');
const doc=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json')));
assert.equal(crypto.createHash('sha256').update(doc.key.source).digest('hex'),doc.key.sha256);
assert.equal(crypto.createHash('sha256').update(doc.reduce.source).digest('hex'),doc.reduce.sha256);
const original=vm.runInNewContext('('+doc.key.source+')',{sr:{reduce:vm.runInNewContext('('+doc.reduce.source+')')}});
const masks=['0'.repeat(25),'1'.repeat(25),'10101'+'01010'.repeat(5).slice(0,20)];
const symbols=[null,'0','3','10','null','symbol_ä'];
const counts=['0','3','05','75'];
const amounts=['0','100','00100','-9','9223372036854775807'];
const multipliers=[null,[],[0],[2],[2,3],[3,2],[0,2,0],[100,100,100,100,100],[65535]];
const ids=[null,[],[0],[1,23],[31,2],[2,31],[11,2],[1,1,1],Array.from({length:15},(_,i)=>i)];
const positions=[null,{x:0,y:0},{x:-2,y:3},{x:1.25,y:1000000}];
const cases=[];
function add(symbol,mask,count,amount,winMultipliers,paylineIds,pos){
 const input={symbol,mask,count,winAmount:amount,winMultipliers,paylineIds,pos};
 cases.push({input,key:original(input)});
}
const base=['3',masks[1],'5','100',null,[],null];
for(let field=0;field<7;field++)for(const value of [symbols,masks,counts,amounts,multipliers,ids,positions][field]){
 const c=[...base];c[field]=value;add(...c);
}
// Independent seeded selections, plus directed collision/reversal cases above.
let random=0x72504b31;
function pick(a){random^=random<<13;random^=random>>>17;random^=random<<5;return a[(random>>>0)%a.length]}
for(let i=0;i<768;i++)add(pick(symbols),pick(masks),pick(counts),pick(amounts),pick(multipliers),pick(ids),pick(positions));
const buffers=[Buffer.from('WKEYSC01')];
const byte=v=>buffers.push(Buffer.from([v]));
const short=v=>{const b=Buffer.alloc(2);b.writeUInt16LE(v);buffers.push(b)};
const text=s=>{const b=Buffer.from(s);short(b.length);buffers.push(b)};
const number=Buffer.alloc(4);number.writeUInt32LE(cases.length);buffers.push(number);
function array(values){byte(values==null?0:1);if(values!=null){byte(values.length);values.forEach(short)}}
for(const {input:i,key} of cases){
 if(i.symbol==null)short(65535);else text(i.symbol);
 text(i.mask);text(i.count);text(i.winAmount);
 byte(i.pos==null?0:1);if(i.pos!=null){text(String(i.pos.x));text(String(i.pos.y))}
 array(i.winMultipliers);array(i.paylineIds);text(key);
}
const payload=Buffer.concat(buffers);
const summary={cases:cases.length,bytes:payload.length,sha256:crypto.createHash('sha256').update(payload).digest('hex'),source_sha256:doc.key.sha256};
for(const name of ['source-keys.bin','source-summary.json'])assert(!fs.existsSync(path.join(out,name)));
fs.writeFileSync(path.join(out,'source-keys.bin'),payload);
fs.writeFileSync(path.join(out,'source-summary.json'),JSON.stringify(summary,null,2)+'\n');
console.log(JSON.stringify(summary));
