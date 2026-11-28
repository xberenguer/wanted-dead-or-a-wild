const fs=require('fs'),vm=require('vm'),path=require('path'),crypto=require('crypto'),assert=require('assert');const root=__dirname,d=JSON.parse(fs.readFileSync(path.join(root,'source.json')));for(const f of Object.values(d.functions))assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
const S={Math,Gl:function(){this.identity()},Ol:function(x,y,z){Object.assign(this,{x,y,z})},Co:function(u,v){Object.assign(this,{u,v})},pi:function(points,indexes){Object.assign(this,{points,indexes})}};vm.createContext(S);const literal=k=>vm.runInContext('('+d.functions[k].source+')',S);
Object.assign(S.Gl.prototype,{identity:literal('matrix_identity'),multiply3x4:literal('multiply_affine'),multiply:literal('matrix_multiply')});const quat=literal('quat'),world=literal('world'),point=literal('point'),project=literal('project');
const Plane=literal('plane');Plane.prototype.translate=function(x,y,z){for(const p of this.points){p.x+=x;p.y+=y;p.z+=z}};Plane.prototype.addUVs=literal('plane_uvs');const plane=new Plane(1,1,true);plane.addUVs();assert.deepEqual(Array.from(plane.indexes),[0,1,2,2,1,3]);
const cameraFile=path.resolve(root,'../scene_order/draw/square-camera.json'),camera=JSON.parse(fs.readFileSync(cameraFile));
function matrixRows(m){return [1,2,3].flatMap(c=>[m['_1'+c],m['_2'+c],m['_3'+c],m['_4'+c]])}
function q(v){const [x,y,z,w]=v;return{x,y,z,w,toMatrix:quat}}
function object(t,parent=null,flags=0,follow=null,def=null){const n={x:t[0],y:t[1],z:t[2],scaleX:t[3],scaleY:t[4],scaleZ:t[5],qRot:q(t.slice(6)),absPos:new S.Gl,parent,flags,follow:follow?{absPos:follow,syncPos(){}}:null,defaultTransform:def,calcPrevAbsPos(){},syncPos(){},localToGlobal:point};world.call(n);return n}
const I=[0,0,0,1,1,1,0,0,0,1],format=v=>Object.is(v,-0)?'-0':String(v);let seed=0x5175c;
function random(){seed=(Math.imul(seed,1664525)+1013904223)>>>0;return ((seed>>>9)%2001-1000)/1000}
function pose(){return[random(),random(),random(),random()*2,random()*2,random()*2,random()/3,random()/3,random()/3,1]}
const lines=[],records=[];
for(let i=0;i<320;i++){
 const ancestor=i<16?I.slice():pose(),holder=i<16?[((i%5)-2)*.55,(2-Math.floor(i/5))*.5,i*.000015259,1,1,1,0,0,0,1]:pose(),element=i<16?[0,0,i%2?.01:0,1,1,1,0,0,0,1]:pose(),mesh=i<16?[0,0,0,350/512,350/512,1,0,0,0,1]:pose();
 const flagsE=i%7===0?2048:i%5===0?8:0,flagsM=i%11===0?2048:i%3===0?8:0;
 const ef=i%5===0?pose():null,mf=i%3===0?pose():null,ed=i%13===0?pose():null,md=i%17===0?pose():null;
 const a=object(ancestor),h=object(holder,a),followE=ef?object(ef).absPos:null,followM=mf?object(mf).absPos:null,defaultE=ed?object(ed).absPos:null,defaultM=md?object(md).absPos:null;
 const e=object(element,h,flagsE,followE,defaultE),m=object(mesh,e,flagsM,followM,defaultM);
 const vertices=plane.points.map(p=>{const v=m.localToGlobal(new S.Ol(p.x,p.y,p.z));const projected=project.call({m:camera.m},v.x,v.y,v.z,466,466,false,null);return [v.x,v.y,v.z,projected.x,projected.y,projected.z]});
 const origin=m.localToGlobal(new S.Ol(0,0,0));const cm=camera.m,r=origin.x*cm._13+origin.y*cm._23+origin.z*cm._33+cm._43,w=origin.x*cm._14+origin.y*cm._24+origin.z*cm._34+cm._44,depth=w>0?r/w:-r/w;
 const optional=t=>[t?1:0,...(t??I)];const input=[i,...ancestor,...holder,...element,...mesh,flagsE,flagsM,...optional(ef),...optional(mf),...optional(ed),...optional(md)];const output=[...matrixRows(m.absPos),origin.x,origin.y,origin.z,depth,...vertices.flat()];lines.push([...input,...output].map(format).join('\t'));records.push({i,depth});
}
const round=[];for(const x of[-6,-4,-2,-1.000000001,-1,-.999999999,0,2,4]){const identity=new S.Gl;const v=project.call({m:identity},x,0,0,1,1,true,null);round.push([x,v.x,v.y,v.z].map(format).join('\t'))}
const sortCases=[];for(const reverse of[false,true]){const entries=records.slice(0,32).map((v,index)=>({id:index,pass:{layer:index%3-1},obj:{absPos:{_41:index%2?0:index/10,_42:0,_43:index%2?0:index/20}}}));let head=null;for(const e of entries){e.next=head;head=e;}const list={current:head};literal('depth_sort').call({ctx:{camera:{m:camera.m,reverseDepth:reverse}}},false,list);const order=[];for(let e=list.current;e;e=e.next)order.push(e.id);sortCases.push({reverse,inputs:entries.map(e=>[e.id,e.pass.layer,e.obj.absPos._41,e.obj.absPos._42,e.obj.absPos._43]),order})}
const sortTsv=sortCases.map(c=>[+c.reverse,...c.inputs.flat(),...c.order].map(format).join('\t')).join('\n')+'\n';
const primitiveTsv=plane.points.flatMap((p,i)=>[p.x,p.y,p.z,plane.uvs[i].u,plane.uvs[i].v]).concat(plane.indexes).map(format).join('\t')+'\n';
const emit=literal('emit_rec'),visibility=[];
for(let flags=0;flags<256;flags++)for(const stat of[false,true]){
 function test(mesh){let count=0;const leaf={flags:2,children:[],follow:null,currentAnimation:null,calcAbsPos(){},calcPrevAbsPos(){},emit(){count++}};
 leaf.emitRec=emit;const object={flags,children:mesh?[]:[leaf],follow:null,currentAnimation:null,calcAbsPos(){},calcPrevAbsPos(){},emit(){if(mesh)count++}};emit.call(object,{forcedScreenRatio:1,computeVelocity:false,computingStatic:stat});return count>0}
 visibility.push([flags,+stat,+test(false),+test(true)].join('\t'));
}
const files={'visibility.tsv':visibility.join('\n')+'\n','primitive.tsv':primitiveTsv,'sort.tsv':sortTsv,'cases.tsv':lines.join('\n')+'\n','round.tsv':round.join('\n')+'\n','sort.json':JSON.stringify(sortCases,null,2)+'\n','primitive.json':JSON.stringify({points:plane.points,uvs:plane.uvs,indexes:plane.indexes},null,2)+'\n'};
for(const[name,text]of Object.entries(files)){const p=path.join(root,name);if(process.argv.includes('--write') || (process.argv.includes('--write-extra') && !fs.existsSync(p))){assert(!fs.existsSync(p));fs.writeFileSync(p,text)}else assert.equal(fs.readFileSync(p,'utf8'),text)}
console.log(JSON.stringify({world_projection_cases:lines.length,round_cases:round.length,sort_cases:sortCases.length,columns:lines[0].split('\t').length,cases_sha256:crypto.createHash('sha256').update(files['cases.tsv']).digest('hex')}));
