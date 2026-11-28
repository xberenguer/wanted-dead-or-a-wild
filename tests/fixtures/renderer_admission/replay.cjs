const fs=require('fs'),path=require('path'),assert=require('assert'),crypto=require('crypto');
const {make}=require('./probe.cjs');
let rng=0x584d4291;function next(){rng^=rng<<13;rng^=rng>>>17;rng^=rng<<5;return rng>>>0}
const all=(1<<25)-1;
const catalogs=[{wild:1,scatter:15<<11},{wild:0,scatter:0},{wild:0x1ffff,scatter:0x1ffff},{wild:(1<<0)|(1<<16),scatter:(1<<11)|(1<<7)}];
const lines=['# Original client renderer admission; controlled catalog/grids/futures. See README.'];let count=0;
for(let group=0;group<catalogs.length;group++){
 const catalog=catalogs[group],original=make(catalog,group%2===1);
 lines.push(['group',catalog.wild,catalog.scatter].join('\t'));
 for(let k=0;k<596;k++){
  const phase=k<384?Math.floor(k/24):next()%16,summary=k<384?Math.floor(k/8)%3:next()%3,flags=k<384?k%8:next()%8;
  const t={phase,summary,turbo:!!(flags&1),autoplay:!!(flags&2),super_turbo:!!(flags&4),state:next()%3,reveal:next()%4,large_win:!!(next()%2),total_factor:[0,1,19,19.00001,20,100,'NaN','Infinity',-1][next()%9],tier_offset:[0,1,19,20,'NaN'][next()%5],symbol:next()%17,cents:k%7===0?0:123,count:k%11===0?75:3,mask:[all,0,31,0x1041041,next()&all][k%5],position:k%13===0?[next()%5,next()%5]:null,sticky_present:next()&all,result_present:k%3===0?null:next()&all};
  const pool=Array.from({length:10},(_,i)=>[next()%17,500+i]);
  t.visible=Array.from({length:25},()=>next()%7===0?null:pool[next()%10]);
  t.stickied=k%3===0?null:Array.from({length:25},()=>next()%3===0?pool[next()%10]:null);
  // Exercise null summary symbols, raw/merged wild presence and shared holders.
  if(summary===2||phase!==4)if(k%5===0)t.symbol=null;
  if(k%17===0){t.symbol=0;t.visible=Array(25).fill([0,100]);t.stickied=Array(25).fill([1,101]);t.sticky_present=1;t.result_present=k%2?0:all;t.mask=all;t.position=null}
  if(k>=528){const symbol=(k-528)%17;Object.assign(t,{phase:4,summary:0,turbo:Math.floor((k-528)/17)%2===1,autoplay:k>=562,super_turbo:false,state:0,reveal:k<562?1:0,large_win:false,total_factor:2,tier_offset:0,symbol,cents:123,count:3,mask:all,position:null,sticky_present:0,result_present:null,visible:Array(25).fill([symbol,700]),stickied:null})}
  const expected=original.run(t);const grid=g=>g==null?'-':g.map(c=>c?c.join(':'):'-').join(',');
  lines.push([t.phase,t.summary,(+t.turbo)|(+t.autoplay<<1)|(+t.super_turbo<<2),t.state,t.reveal,+t.large_win,t.total_factor,t.tier_offset,t.symbol??'-',t.cents,t.count,t.mask,t.position?.join(',')??'-',t.sticky_present,t.result_present??'-',grid(t.visible),grid(t.stickied),expected.map(x=>x.join(':')).join(',')||'-'].join('\t'));count++;
 }
}
const bytes=lines.join('\n')+'\n',dest=path.join(__dirname,'goldens.tsv');
if(process.argv.includes('--write')){assert(!fs.existsSync(dest),'Refuse to replace frozen goldens');fs.writeFileSync(dest,bytes)}else assert.equal(fs.readFileSync(dest,'utf8'),bytes,'Original-source replay drift');
console.log(JSON.stringify({cases:count,catalogs:catalogs.length,sha256:crypto.createHash('sha256').update(bytes).digest('hex'),scope:'Original dispatch/start/filter execution; controlled graphics/grid/future leaves; no renderer/timing/server metadata parity claim'}));
