const assert=require('assert');
function interpreter(d){
 const functions=new Map(d.functions.map(f=>[f.ref,f]));let globals,calls;
 const copy=v=>v&&typeof v==='object'?structuredClone(v):v;
 const binary=(a,b,op)=>Array.isArray(a)?a.map((v,i)=>binary(v,Array.isArray(b)?b[i]:b,op)):Array.isArray(b)?b.map(v=>binary(a,v,op)):op(a,b);
 function get(id,scope){if(functions.has(id))return{function:id};assert(id in scope||id in globals,'unset '+id);return copy(id in scope?scope[id]:globals[id])}
 function assign(node,scope,value){assert('var'in node);const id=node.var;(id in scope?scope:globals)[id]=copy(value);return value}
 function invoke(id,args){const f=functions.get(id),scope={};f.args.forEach((id,i)=>scope[id]=copy(args[i]));try{return evaluate(f.body,scope)}catch(r){if(r&&r.returning)return r.value;throw r}}
 function evaluate(e,scope){
  if(e==null)return null;
  if('block'in e){let out;for(const n of e.block)out=evaluate(n,scope);return out}
  if('constant'in e)return e.constant;
  if('var'in e)return get(e.var,scope);
  if('global'in e)return{global:e.global};
  if('parenthesis'in e)return evaluate(e.parenthesis,scope);
  if('swizzle'in e){const value=evaluate(e.expr,scope),a=[...e.swizzle].map(c=>value['xyzw'.indexOf(c)]);return a.length===1?a[0]:a}
  if('array'in e)return evaluate(e.array,scope)[evaluate(e.index,scope)];
  if('if'in e)return evaluate(e.if,scope)?evaluate(e.then,scope):evaluate(e.else,scope);
  if('decl'in e){return scope[e.decl]=copy(evaluate(e.value,scope))}
  if('return'in e)throw{returning:true,value:evaluate(e.return,scope)};
  if('op'in e){
   if(e.op==='OpAssign')return assign(e.left,scope,evaluate(e.right,scope));
   const left=evaluate(e.left,scope);
   if(e.op==='OpBoolAnd')return left&&evaluate(e.right,scope);
   const right=evaluate(e.right,scope);
   let value;
   if((e.op==='OpMult'||e.op==='AssignOp:OpMult')&&right&&right.matrix2){const [c0,c1]=right.matrix2;value=[left[0]*c0[0]+left[1]*c0[1],left[0]*c1[0]+left[1]*c1[1]]}
   else{const op={OpAdd:(a,b)=>a+b,OpSub:(a,b)=>a-b,OpMult:(a,b)=>a*b,OpNotEq:(a,b)=>a!==b,OpEq:(a,b)=>a===b,OpGte:(a,b)=>a>=b,OpLte:(a,b)=>a<=b,'AssignOp:OpMult':(a,b)=>a*b,'AssignOp:OpAdd':(a,b)=>a+b}[e.op];assert(op,e.op);value=binary(left,right,op)}
   return e.op.startsWith('AssignOp:')?assign(e.left,scope,value):value;
  }
  if('call'in e){
   const fn=evaluate(e.call,scope),args=e.args.map(n=>evaluate(n,scope));if(fn.function)return invoke(fn.function,args);
   switch(fn.global){
    case 'Mat2':return{matrix2:args};
    case 'Vec2':return args.length===1?[args[0],args[0]]:args;
    case 'Vec4':return args.length===1?[args[0],args[0],args[0],args[0]]:args;
    case 'Abs':return Array.isArray(args[0])?args[0].map(Math.abs):Math.abs(args[0]);
    case 'Sin':return Math.sin(args[0]);
    case 'Mod':return binary(args[0],args[1],(a,b)=>a-b*Math.floor(a/b));
    case 'Clamp':return binary(binary(args[0],args[1],Math.max),args[2],Math.min);
    case 'Mix':return binary(binary(args[0],1-args[2],(a,b)=>a*b),binary(args[1],args[2],(a,b)=>a*b),(a,b)=>a+b);
    case 'Texture':{const id=args[0],uv=args[1];calls.push([id,...uv]);return texture(id,uv)}
    default:throw Error(fn.global);
   }
  }
  throw Error(JSON.stringify(e));
 }
 return function run(uniforms,uv,pixel){
  const u=uniforms[0];globals={2:uv,7:0,20:1,9:pixel,11:uniforms.length,12:uniforms.map(u=>u.repeat),13:uniforms.map(u=>u.repeat_enabled),14:uniforms.map(u=>u.domain_intervals),15:uniforms.map(u=>u.domain_offsets),16:uniforms.map(u=>u.tile_positions),17:uniforms.map(u=>u.tile_offsets),18:uniforms.map(u=>u.bounds),19:uniforms.map(u=>u.clamp_bounds),21:u.rotation,22:u.fit,23:u.tile_rotation};calls=[];
  invoke(d.functions.find(f=>f.kind==='Vertex').ref,[]);const vertex={quad:copy(globals[24]),calculated:copy(globals[8]),domain:copy(globals[25]),domain2:copy(globals[26])??null};invoke(d.functions.find(f=>f.kind==='Fragment').ref,[]);return{vertex,calls,rgba:globals[9]};
 }
}
function texture(i,[u,v]){return[u,v,u*.25+v*.5+i*.125,.2+i*.35+u*.1+v*.15]}
module.exports={interpreter,texture};
