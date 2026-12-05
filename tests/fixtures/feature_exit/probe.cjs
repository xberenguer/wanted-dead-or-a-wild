const fs = require('fs'), path = require('path'), vm = require('vm');
const assert = require('assert'), crypto = require('crypto');
const source = JSON.parse(fs.readFileSync(path.join(__dirname, 'source.json')));
for (const f of Object.values(source.functions))
  assert.equal(crypto.createHash('sha256').update(f.source).digest('hex'), f.sha256);
let now = 0, tasks = [], tweens = [], events = [];
const note = (kind, value) => events.push(`${now}\t${kind}\t${value}`);
class Component { constructor(name) { this.object = {name}; } }
class Backdrop extends Component { setTile(tile, size) { note('reel-tile', `${tile}:${size}`); } }
class Background extends Component { swapBackground(tile) { note('background', tile); } }
class Reels extends Component {}
class Grid { constructor() { this.currentGrid = [[1,2,3,4,5]]; } }
Backdrop.BASE_NAME = 'bg'; Background.BASE_NAME = 'bg'; Reels.BASE_NAME = 'reels'; Grid.BASE_NAME = 'grid';
const scope = {
  G: {async(f) { f(() => note('resolved', 'base-ready')); return {}; }},
  Oc(_, target, duration) { tweens.push({at:now, target, duration}); note('scene-target', `${target}:${duration}`); },
  hacksawCasino: {PubSub: {getChannel: channel => ({publish: event => note('event', `${channel}:${event}`)})}},
  Sa: Backdrop, ha: Background, J_: Reels, kd: Grid,
  th: {images: {reel_bg:'base-reels', bg_main:'base-background'}},
  z: {colorTo(object, tween) { note('actor-opacity', `${object.name}:${tween.to.w}:${tween.duration}`); }},
  be: function(x,y,z,w) { Object.assign(this,{x,y,z,w}); }, ve: {fromBacking:x=>x},
};
vm.createContext(scope);
const load = key => vm.runInContext('('+source.functions[key].source+')', scope);
scope.ye = load('tween_config');
const grid = new Grid(), model = {gameMode:'freespins'};
const actor = {owner:{_compMap:{h:{grid, reels:new Reels('symbols')}}},
  setRevealMode(value) { note('reveal-mode', value); },
  get_revealActions() { return {setReel(name, _, value) { assert.equal(value, grid.currentGrid); note('reel', name); }}; }};
load('return_to_base')({removeScene:name=>note('remove',name)},
  {reelBg:{_compMap:{h:{bg:new Backdrop('backdrop')}}}, background:{_compMap:{h:{bg:new Background()}}}},
  model, {reelActor:actor}, [{},{}], seconds=>({handle(f) { tasks.push({at:now+seconds*1000,f}); }}));
assert.equal(model.gameMode, 'freespins');
assert.equal(tasks.length, 1); assert.equal(tasks[0].at, 500);
now = 499; assert(!events.some(x=>x.includes('resolved')));
now = 500; tasks[0].f(); assert.equal(model.gameMode, 'base');
assert.deepEqual(tweens, [{at:0,target:0,duration:.5},{at:500,target:1,duration:.5}]);
assert(events.includes('500\tresolved\tbase-ready'));
let text = 'time_ms\tkind\tvalue\n' + events.join('\n') + '\n';
for (const ms of [0,125,250,499,500,625,750,999,1000]) {
  const tween = ms < 500 ? tweens[0] : tweens[1];
  const config = new scope.ye({w:tween.target}, {w:ms<500?.65:0}, null, tween.duration);
  const t = Math.min(1,(ms-tween.at)/(config.duration*1000));
  const alpha = config.from.w + (config.to.w-config.from.w)*config.curve(t);
  text += `${ms}\topacity\t${alpha}\n`;
}
const target = path.join(__dirname,'expected.tsv');
if (process.argv.includes('--write')) fs.writeFileSync(target,text);
else assert.equal(text,fs.readFileSync(target,'utf8'));
console.log(`${events.length} original return events and9 opacity observations matched`);
