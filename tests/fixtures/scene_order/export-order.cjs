'use strict';
// Portable expected orders from the literal emitPass/depthSort replay JSON.
const fs=require('fs'),path=require('path'),replay=require('./replay.cjs');
const doc=JSON.parse(fs.readFileSync(path.join(__dirname,'draw/trace.json'),'utf8'));
const rows=['# source_sha256='+doc.source_sha256,'case\tkeep_symbol_state\treverse_depth\tdraw_index\tname\tlayer\tworld_x\tworld_y\tworld_z\tprojected_depth\temission_index'];
doc.cases.forEach((c,index)=>{
 // These seven cases use literal emitPass, unlike the first four isolated
 // equal-stage checks that deliberately construct a pre-sort linked list.
 if(!c.draw)return;
 c.draw.forEach((o,rank)=>rows.push([index,c.keepSymbolState??'',c.reverseDepth??false,rank,o.name,o.layer,o.world.x,o.world.y,o.world.z,o.depth,c.emission.indexOf(o.name)].join('\t')));
});
replay.write(path.join(__dirname,'native-order.tsv'),rows.join('\n')+'\n');
console.log('Native order TSV matches '+(rows.length-2)+' literal pass-sort entries');
