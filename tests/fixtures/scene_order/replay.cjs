'use strict';
const fs=require('fs'),assert=require('assert'),path=require('path');
// A replay is a check by default. Baseline changes always need --write.
function write(file,data){
 if(process.argv.includes('--write')){fs.writeFileSync(file,data);return}
 assert(fs.existsSync(file),'Missing frozen fixture '+path.basename(file)+'; deliberate regeneration requires --write');
 assert.strictEqual(fs.readFileSync(file,'utf8'),String(data),'Source replay changed '+path.basename(file)+'; inspect source/probe changes before deliberate --write');
}
module.exports={write};
