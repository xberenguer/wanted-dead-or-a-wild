'use strict';
const fs=require('fs'),vm=require('vm'),assert=require('assert'),path=require('path'),crypto=require('crypto');
const out=fs.realpathSync(process.argv[2]);
for(const root of[path.resolve(__dirname,'../..'),path.resolve(__dirname,'../../../assets')]){const r=path.relative(fs.realpathSync(root),out);assert(r.startsWith('..'+path.sep),'fixture/asset exports forbidden')}
for(const name of['fit-source.bin','fit-source.json'])assert(!fs.lstatSync(path.join(out,name),{throwIfNoEntry:false}),'fresh output required');
const source=JSON.parse(fs.readFileSync(path.join(__dirname,'source/fit.json'),'utf8'));
for(const f of Object.values(source.functions))assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
const S={Math,Ul:function Box(){},Ol:function Point(x,y,z){Object.assign(this,{x,y,z})},F:class RenderF{}};S.F.BASE_NAME='F';vm.createContext(S);
S.Ul.prototype.intersection=vm.runInContext('('+source.functions.intersection.source+')',S);
const fit=vm.runInContext('('+source.functions.fit.source+')',S);
function box(min,max){return{xMin:min[0],yMin:min[1],zMin:min[2],xMax:max[0],yMax:max[1],zMax:max[2]}}
const parents=[[[1,0,0,0],[0,1,0,0],[0,0,1,0]],[[.5,0,0,-2],[0,2,0,3],[0,0,1,.1]],[[0,-1,0,2],[-1,0,0,-.5],[0,0,-1,0]]];
const cases=[];
for(const allowed of[null,box([-1,-1,-1],[1,1,1]),box([0,-.3,-1],[2,.3,1])])
 for(const x of[-2,0,2])for(const y of[-1.5,0,1.5])for(const w of[.3,.894765625,3.2])for(const h of[.5701171875,2.4])
 for(const added of[null,box([-.5,-.5,-.1],[.8,.2,.1])])for(const parent of parents){
 const content=box([x-w/2,y-h/2,0],[x+w/2,y+h/2,0]);let transform=null;
 const f=new S.F;f.object={object:{parent:{globalToLocal:p=>({x:parent[0][0]*p.x+parent[0][1]*p.y+parent[0][2]*p.z+parent[0][3],y:parent[1][0]*p.x+parent[1][1]*p.y+parent[1][2]*p.z+parent[1][3],z:parent[2][0]*p.x+parent[2][1]*p.y+parent[2][2]*p.z+parent[2][3]})}},setScale:scale=>{assert.equal(transform,null);transform={scale}},set_x:x=>{transform.x=x},set_y:y=>{transform.y=y}};
 fit.call({_posContainer:{_compMap:{h:{F:f}}},_config:{getAddedBounds:()=>added}},allowed,content);
 cases.push({allowed,content,added,parent,transform});
 }
const blocks=[Buffer.from('WTFIT\x01\0\0','binary')];const count=Buffer.alloc(4);count.writeUInt32LE(cases.length);blocks.push(count);
const number=n=>{const b=Buffer.alloc(8);b.writeDoubleLE(n);blocks.push(b)};
const putBox=b=>{blocks.push(Buffer.from([b!==null?1:0]));if(b)for(const k of['xMin','yMin','zMin','xMax','yMax','zMax'])number(b[k])};
for(const c of cases){putBox(c.allowed);putBox(c.content);putBox(c.added);for(const row of c.parent)for(const n of row)number(n);blocks.push(Buffer.from([c.transform!==null?1:0]));if(c.transform)for(const k of['scale','x','y'])number(c.transform[k]);}
const data=Buffer.concat(blocks);fs.writeFileSync(path.join(out,'fit-source.bin'),data);fs.writeFileSync(path.join(out,'fit-source.json'),JSON.stringify({source_sha256:source.source_sha256,scope:'literal fitToBounds and Bounds.intersection; supplied affine parent inverse leaves, positive source-font-sized boxes; no camera/font-layout/GPU inference',cases},null,2)+'\n');
console.log(JSON.stringify({passed:true,cases:cases.length,bytes:data.length,sha256:crypto.createHash('sha256').update(data).digest('hex')}));
