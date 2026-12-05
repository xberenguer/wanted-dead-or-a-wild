// Execute retained original function bodies. --write only creates this fixture;
// normal runs compare without changing the source or expected observations.
const fs = require('fs'), vm = require('vm'), crypto = require('crypto');
const path = require('path'), assert = require('assert');
const here = __dirname, fixture = JSON.parse(fs.readFileSync(path.join(here, 'source.json')));
for (const {source, sha256} of Object.values(fixture.functions))
  assert.equal(crypto.createHash('sha256').update(source).digest('hex'), sha256);
let random = 0, calls = [], dialog, color;
const math = Object.create(Math); math.random = () => random;
const future = () => ({handle() { return this; }});
class Object3d { set_y() {} set_z() {} set_visible() {} }
class Entity {
  add(component) { component.owner = this; return this; }
  addChild() { return this; }
}
class Dialog { constructor(config) { dialog = config; this.object = new Object3d(); } }
class NumberView {
  constructor() { this.object = new Object3d(); }
  countTo(value, duration) { calls.push({value, duration}); return future(); }
  cancel() {}
}
class Component { constructor() { this.object = new Object3d(); } }
function Vector(x,y,z,w) { Object.assign(this, {x,y,z,w}); }
const scope = {
  Math: math, G: {async(f) { f(() => {}); return future(); }, or: future, noise: x => x},
  Vc: () => new Entity(), th: {bitmapFonts: {h: {f: {toSdfFont() { return {}; }}}}, atlases: {digits: {}}},
  Hh: {FontCharacters() {}, TileCharacters() {}}, Zh: {fromDynamic: x => x},
  yh: {Tile: x => x}, Ml: {fromColor() {}}, bh: function(){},
  hacksawCasino: {Translation: {game: x => x}, MoneyHelper: {getDecimalDigits: () => 2, getDecimalSeparator: () => '.'},
    PubSub: {getChannel: () => ({publish() {}})}},
  xl: {Alpha: 0}, ve: {fromBacking: x => x}, be: Vector,
  Ie: class { constructor() { this.h = {}; } }, Ah: Dialog,
  we: {Color: x => x}, ut: function(){}, _t: function(){}, ct: function(){}, He: Entity,
  tu: function(){}, vh: NumberView, Th: function(){}, eo: {Always: 0},
  Fg: function(_, low) { return BigInt(low); },
  Dg: {divMod(a,b) { return {quotient: a/b, modulus: a%b}; }, toString: x => x.toString()},
  z: {colorTo(_, c) { color = c; }, tween: (_, c) => c},
  zc() {}, Oc() {}, Ot: tasks => { tasks.forEach(f => f()); return future(); }, Se: function(){},
  Sa: class extends Component {}, J_: class extends Component {},
};
// Constructors returning primitives ignore that value under `new`.
scope.Fg = function(_, low) { this.value = BigInt(low); };
scope.Dg.divMod = (a,b) => ({quotient: a/b.value, modulus: a%b.value});
vm.createContext(scope);
const load = key => vm.runInContext('(' + fixture.functions[key].source + ')', scope);
scope.wh = load('dialog_config'); scope.ye = load('tween_config');
const original = load('result');
const model = {styleData: {text: {featureHeader: {font:'f'}, totalWin: {font:'f'}, featureFooter: {font:'f'}}}};
const lines = ['kind\telapsed_ms\trandom\tvalue'];
const exitTweens = [], exitBackground = [];
scope.Sa.BASE_NAME = 'background'; scope.J_.BASE_NAME = 'reels';
scope.z.tween = (_, list) => { exitTweens.push(...list); return future(); };
scope.Oc = (_, alpha, duration) => exitBackground.push({alpha, duration});
for (const mode of ['Duel', 'Train', 'Dead']) {
exitTweens.length = exitBackground.length = 0;
load(mode === 'Duel' ? 'feature_exit' : 'feature_exit_' + mode.toLowerCase()).call({
  casinoModel: {turbospin:false}, backgroundScene: {}, baseScene: {},
  gameModel: {reelBg: {_compMap: {h: {background: new scope.Sa()}}}},
  slotModel: {reelActor: {owner: {_compMap: {h: {reels: new scope.J_()}}}}},
});
assert.equal(exitTweens.length, 2);
assert(exitTweens.every(x => x.duration === .25 && x.from.w === 1 && x.to.w === 0));
assert.deepEqual(exitBackground, [{alpha:.65, duration:.25}]);
lines.push(`pre-dialog-duration\t${mode}\t-\t${exitBackground[0].duration * 1000}`);
}
for (const amount of [0n, 1n, 5080n]) {
  calls = [];
  original({}, model, {featureRoundsPlayed:10, accumulatedWin:amount, betAmount:100n, autoplay:false},
    {getWinTierIndex: () => 0}, future(), () => future());
  assert.equal(calls.length, 1);
  lines.push(`count-duration\t${amount}\t-\t${calls[0].duration * 1000}`);
  assert.equal(color.from.w, 1); assert.equal(color.to.w, 1);
}
assert.equal(dialog.enterTween[0].duration, .5);
assert.equal(dialog.exitTween[0].duration, .25);
lines.push(`enter-duration\t-\t-\t${dialog.enterTween[0].duration * 1000}`);
lines.push(`exit-duration\t-\t-\t${dialog.exitTween[0].duration * 1000}`);
for (let elapsed = 0; elapsed <= 500; elapsed += 25) {
  for (const sample of [0, .125, .5, .875, 65535/65536]) {
    random = sample;
    const tween = dialog.enterTween[0], t = elapsed / 500;
    const alpha = tween.from.w + (tween.to.w - tween.from.w) * tween.curve(t);
    lines.push(`enter-alpha\t${elapsed}\t${sample}\t${alpha}`);
  }
}
const observed = lines.join('\n') + '\n', target = path.join(here, 'expected.tsv');
if (process.argv.includes('--write')) fs.writeFileSync(target, observed);
else assert.equal(observed, fs.readFileSync(target, 'utf8'));
console.log(`${lines.length - 1} original result timing/curve observations matched`);
