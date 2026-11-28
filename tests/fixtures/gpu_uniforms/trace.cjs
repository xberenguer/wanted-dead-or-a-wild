// Execute three pinned original functions; no full client, DOM, network or GPU.
'use strict';
const fs=require('fs'),path=require('path'),crypto=require('crypto'),vm=require('vm'),assert=require('assert/strict');
const meta=JSON.parse(fs.readFileSync(path.join(__dirname,'source.json'),'utf8'));
assert.equal(process.argv.length,3,'usage: node trace.cjs /path/to/original/main.js');
const raw=fs.readFileSync(process.argv[2]);const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
assert.equal(sha(raw),meta.original_sha256,'original client differs');const source=raw.toString('utf8');
function original(name){const r=meta.functions[name],s=source.slice(r.start,r.end);assert.equal(sha(s),r.sha256,name+' source slice differs');return vm.runInNewContext('('+s+')',{Float32Array,Array},{timeout:1000});}
const Constructor=original('constructor'),grow=original('grow'),upload=original('upload');
const b=new Constructor();assert(b.globals instanceof Float32Array);assert(b.params instanceof Float32Array);assert.equal(b.globals.length,0);assert.equal(b.params.length,0);
const size={globalsSize:2,paramsSize:1,texturesCount:0,bufferCount:0,globalsHandleCount:0,paramsHandleCount:0};grow.call(b,size);
assert.equal(b.globals.length,8);assert.equal(b.params.length,4);
// Expected words follow exact tie/boundary examples, rather than calling fround.
const cases=[
 [1+2**-24,'3f800000'],[1+3*2**-24,'3f800002'],[-0,'80000000'],
 [2**-149,'00000001'],[2**-150,'00000000'],[-(2**-150),'80000000'],
 [(2-2**-23)*2**127,'7f7fffff'],[Infinity,'7f800000']
];
for(let i=0;i<cases.length;i++)b.globals[i]=cases[i][0];
const word=v=>Array.from(new Uint32Array(v.buffer,v.byteOffset,v.length),x=>x.toString(16).padStart(8,'0'));
assert.deepEqual(word(b.globals),cases.map(c=>c[1]));b.params.set([0.1,-0.1,0.5,2]);
const calls=[];const driver={gl:{uniform4fv:(location,values)=>{assert(values instanceof Float32Array);calls.push({location,length:values.length,words:word(values)});}}};
const stage={globals:'globals',params:'params',shader:size};upload.call(driver,null,stage,b,0);upload.call(driver,null,stage,b,1);
assert.deepEqual(calls[0],{location:'globals',length:8,words:cases.map(c=>c[1])});assert.equal(calls[1].length,4);assert.deepEqual(calls[1].words,['3dcccccd','bdcccccd','3f000000','40000000']);
upload.call(driver,null,{globals:null,params:null,shader:size},b,0);upload.call(driver,null,{globals:null,params:null,shader:size},b,1);assert.equal(calls.length,2);
const g=b.globals,p=b.params;grow.call(b,{...size,globalsSize:1,paramsSize:0});assert.equal(b.globals,g);assert.equal(b.params,p);
grow.call(b,{...size,globalsSize:3,paramsSize:2});assert.equal(b.globals.length,12);assert.equal(b.params.length,8);assert.notEqual(b.globals,g);assert.notEqual(b.params,p);assert(b.globals.every(x=>Object.is(x,0)));assert(b.params.every(x=>Object.is(x,0)));
process.stdout.write(JSON.stringify({passed:true,scope:'Literal original buffer construction/growth and uniform4fv arguments with synthetic sentinel values; no actual tile draw, shader execution or GPU identity',original_sha256:meta.original_sha256,calls,initial_float32_storage:true,growth_float32_storage:true,no_growth_preserves_buffers:true,growth_replaces_with_zeroed_buffers:true,missing_locations_skip_upload:true,actual_tile_shader_precision_verified:false,gpu_pixels_verified:false},null,2)+'\n');
