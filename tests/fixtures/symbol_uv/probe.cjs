const fs=require('fs'),path=require('path'),vm=require('vm'),crypto=require('crypto'),assert=require('assert');
const root=__dirname,d=JSON.parse(fs.readFileSync(path.join(root,'source.json'))),atlas=JSON.parse(fs.readFileSync(path.join(root,'atlas.json')));
for(const f of Object.values(d.functions))assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'),f.sha256);
for(const a of Object.values(atlas.atlases))assert.equal(crypto.createHash('sha256').update(Buffer.from(a.bytes,'hex')).digest('hex'),a.sha256);
const S={Math,Ol:function(x,y,z){Object.assign(this,{x,y,z})},Y:function(x,y,z,w){Object.assign(this,{x,y,z,w})},be:function(x,y,z,w){Object.assign(this,{x,y,z,w})},nr:function(s){return Error(s)},ve:{}};vm.createContext(S);const literal=k=>vm.runInContext('('+d.functions[k].source+')',S);
Object.assign(S.ve,{fromBacking:literal('backing'),to3dPoint:literal('point'),toVector4:literal('vector')});const props=literal('properties'),calculate=literal('calculate'),shader=literal('shader');
function tile(r){const size=atlas.atlases[r.atlas].size;return literal('atlas_item').call({createScale9Tile:literal('scale9')},{xy:r.xy,size:r.size,orig:r.original,offset:r.offset,split:null},{sub(x,y,width,height,dx,dy){return{x,y,width,height,dx,dy,innerTex:{width:size[0],height:size[1],wrap:{_hx_index:0}}}}}).t}
const fmt=v=>v==null?'-':Object.is(v,-0)?'-0':Number.isNaN(v)?'NaN':v===Infinity?'Inf':v===-Infinity?'-Inf':String(v),xyz=v=>[v.x,v.y,v.z],xyzw=v=>[v.x,v.y,v.z,v.w];const rows=[];
for(let i=0;i<atlas.regions.length+384;i++){
 const r=atlas.regions[i%atlas.regions.length],t=tile(r),extra=i>=atlas.regions.length,j=i-atlas.regions.length;
 const widths=[null,350,0,-1,193.5,Infinity,NaN],heights=[null,350,0,517.25,-100,NaN,-Infinity];
 const nullable=extra&&j>=256,nullableValues=[null,0,-0,1.25,NaN,Infinity];
 const w=extra?widths[j%7]:350,h=extra?heights[Math.floor(j/7)%7]:350,rep=extra?[[1,1,0],[2,1,0],[1,.5,3],[0,-1,-0]][Math.floor(j/3)%4]:[1,1,0];
 const rotation=extra?[0,Math.PI/2,-.3,Math.PI][j%4]:0,fit=extra?j%2:0,wrap=extra?j%3:0,tails=extra?[j%3-.5,j%5-2,j%7-3,j%11-5]:[0,0,0,0];
 const p=new props(t,null,null,null,null,null,w,h);const repeat=nullable?[nullableValues[j%6],nullableValues[(j+1)%6],nullableValues[(j+2)%6],nullableValues[(j+3)%6]]:[...rep,null];p.uvRepeat={x:repeat[0],y:repeat[1],z:repeat[2],w:repeat[3]};const tail=nullable?Array.from({length:8},(_,k)=>nullableValues[(j+k)%6]):tails.flatMap(v=>[v,null]);[p.uvPosition,p.uvScale,p.uvMargin,p.uvOffset].forEach((v,k)=>{v.z=tail[k*2];v.w=tail[k*2+1]});t.innerTex.wrap._hx_index=wrap;
 const map={keys(){let n=0;return{hasNext:()=>n<1,next:()=>n++}},get:()=>p},m={_diffuseTileProps:map,_uvRotation:rotation,_uvRotationFit:fit};calculate.call(m);
 const u={tileRotation__:{},uvRepeatEnable__:[],uvRepeat__:[],domainIntervals__:[],domainOffsets__:[],tilePositions__:[],tileOffsets__:[],tileBounds__:[],tileClampBounds__:[]};let error=false;
 try{shader.call(m,u)}catch(e){assert.equal(e.message,'Mirror type not supported');error=true}
 const input=[i,r.key,w,h,...repeat,rotation,fit,wrap,...tail],property=[...xyzw(p.uvPosition),...xyzw(p.uvScale),...xyzw(p.uvMargin),...xyzw(p.uvOffset),...xyzw(p.uvRepeat)];
 const out=error?[1]:[0,u.uvRepeatEnable__[0],...xyz(u.uvRepeat__[0]),...xyz(u.domainIntervals__[0]),...xyz(u.domainOffsets__[0]),...xyz(u.tilePositions__[0]),...xyz(u.tileOffsets__[0]),...xyzw(u.tileBounds__[0]),...xyzw(u.tileClampBounds__[0]),...xyzw(u.tileRotation__),u.uvRotation__,u.uvRotationFit__];
 rows.push([...input,...property,...out].map(fmt).join('\t'));
}
const regionText=atlas.regions.map(r=>{const t=tile(r);return [r.key,t.innerTex.width,t.innerTex.height,t.x,t.y,t.width,t.height,t.dx,t.dy,...r.original].join('\t')}).join('\n')+'\n';const rp=path.join(root,'regions.tsv');if(process.argv.includes('--write-regions')){assert(!fs.existsSync(rp));fs.writeFileSync(rp,regionText)}else assert.equal(fs.readFileSync(rp,'utf8'),regionText);
const routeText=atlas.regions.map(r=>[r.key,r.atlas,r.index].join('\t')).join('\n')+'\n';const routePath=path.join(root,'routes.tsv');if(process.argv.includes('--write-routes')){assert(!fs.existsSync(routePath));fs.writeFileSync(routePath,routeText)}else assert.equal(fs.readFileSync(routePath,'utf8'),routeText);
const text=rows.join('\n')+'\n',p=path.join(root,'cases.tsv');if(process.argv.includes('--write')){assert(!fs.existsSync(p));fs.writeFileSync(p,text)}else assert.equal(fs.readFileSync(p,'utf8'),text);
console.log(JSON.stringify({atlas_regions:atlas.regions.length,cases:rows.length,source_functions:Object.keys(d.functions).length,cases_sha256:crypto.createHash('sha256').update(text).digest('hex')}));
