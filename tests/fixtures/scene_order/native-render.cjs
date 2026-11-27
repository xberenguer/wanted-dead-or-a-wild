'use strict';
// Original-camera/alpha-pass order for the native stopped grid and separate
// activated/pending Train foreground. This is not a GPU raster oracle.
const fs=require('fs'),path=require('path'),assert=require('assert');
const {camera,ordered}=require('./draw/probe.cjs');
const mask=0b1100011|(3<<12)|(1<<24)|(1<<23),epsilon=15259021896696422e-21;
const objects=[];
for(let cell=0;cell<25;cell++)objects.push({name:'backing'+cell,absPos:{_41:.01+(cell%5-2)*.55,_42:-.07+(2-(cell/5|0))*.5,_43:(24-cell)*epsilon}});
for(let cell=0;cell<25;cell++)if(mask&(1<<cell))objects.push({name:'sticky'+cell,absPos:{_41:.01+(cell%5-2)*.55,_42:-.07+(2-(cell/5|0))*.5,_43:.003+(24-cell)*epsilon}});
const result=ordered(camera(false),objects),bytes=Buffer.from(result.draw.map(x=>x.name.startsWith('backing')?Number(x.name.slice(7)):32+Number(x.name.slice(6))));
assert.equal(bytes.length,33);
const output=JSON.stringify({scope:'source object order for native backing/static-delay/glow composition; original camera/emit/depth sort; no GPU pixel claim',mask,objects,...result},null,2)+'\n';
for(const [name,data] of [['native-render.bin',bytes],['native-render.json',Buffer.from(output)]]){
 const p=path.join(__dirname,name);if(process.argv.includes('--write'))fs.writeFileSync(p,data);else assert(fs.readFileSync(p).equals(data),'Frozen source-order fixture changed: '+name);
}
console.log('Native stopped-grid/Train foreground source order matched');
