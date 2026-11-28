// Reuse the pinned literal gd/entity harness, replacing only its numerical
// resource stand-in with actual eu formatting and Wu.showChars execution.
const fs=require('fs'),path=require('path'),assert=require('assert'),Module=require('module'),crypto=require('crypto');
const base=path.join(__dirname,'../text_presentation/engine-widget.cjs');let code=fs.readFileSync(base,'utf8');
const expected='755112f22364ac591ac7c9017ffcab43785871385048589bd62cc647b3a302af';
// Require the exact audited harness before applying the numerical resource hook.
assert.equal(crypto.createHash('sha256').update(code).digest('hex'),expected,'widget harness drift');
const old=code.split('\n').find(l=>l.startsWith('class NumberComp extends NumberPart'));
assert(old);
code=code.replace(old,`const numbers=require(${JSON.stringify(path.join(__dirname,'resource.cjs'))})(S);
class NumberComp extends NumberPart{
 constructor(name){super(.14);base(this);bind(this.object,name);this.drawn=false;numbers.init(this,name,variant<=4?0:1)}
 set_value(n){numbers.set.call(this,n);log('number.set_value',{name:this.object.debugName,value:n})}
 clone(){return new NumberComp(this.object.debugName+'.clone')}
 updateValue(dt){numbers.update.call(this,dt)}
 update(dt){F.prototype.update.call(this,dt);log('number.update',{name:this.object.debugName});this.updateValue(dt)}
}`);
assert(code.includes("log('frame-end',{outerScale:"));
code=code.replace("log('frame-end',{outerScale:","log('frame-end',{numberGlyphs:[c._countup?.glyphState??null,c._multiplierCountup?.glyphState??null],outerScale:");
const child=new Module(base,module);child.filename=base;child.paths=module.paths;child._compile(code,base);
