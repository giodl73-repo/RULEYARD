const fs=require('node:fs'),assert=require('node:assert/strict'),path=require('node:path');
const root=__dirname,core=require(path.join(root,'.cache/node/amaze_workbench.js'));
const cases=JSON.parse(fs.readFileSync(path.join(root,'.cache/native-controls.json'),'utf8'));
const failed=[];for(const c of cases){const actual=JSON.parse(core.evaluate(JSON.stringify(c.request)));try{assert.deepEqual(actual,c.wasm_outcome);}catch{failed.push(c.name);fs.writeFileSync(path.join(root,'.cache/wasm-mismatch-'+failed.length+'.json'),JSON.stringify({name:c.name,expected:c.wasm_outcome,actual},null,2)+'\n');}}
const result={cases:cases.length,failures:failed};fs.writeFileSync(path.join(root,'.cache/wasm-qualification.json'),JSON.stringify(result,null,2)+'\n');console.log(JSON.stringify(result));assert.equal(failed.length,0);
const admissionPath=path.join(root,'.cache/admission-controls.json');if(fs.existsSync(admissionPath)){const controls=JSON.parse(fs.readFileSync(admissionPath,'utf8'));for(const c of controls)assert.deepEqual(JSON.parse(core.evaluate(c.raw)),c.outcome,c.name);console.log(JSON.stringify({admission_cases:controls.length,failures:[]}));}
