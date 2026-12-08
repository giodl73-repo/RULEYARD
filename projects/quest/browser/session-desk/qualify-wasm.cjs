const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');
const core = require('./.cache/node/quest_session_desk.js');
const cases = JSON.parse(fs.readFileSync(path.join(__dirname,'.cache/native-packet-controls.json'),'utf8'));
const errors=[];
const browserControls=[];
// Only known fixture pathname display lines differ between Windows and wasm32.
// Retain the raw native references. Never normalize user text, policy or files.
const paths={
 'start-own':[['State written to state\\session.json','State written to state/session.json'],['Dice log: state\\dice_log.jsonl','Dice log: state/dice_log.jsonl']],
 'start-replaces-session':[['State written to state\\session.json','State written to state/session.json'],['Dice log: state\\dice_log.jsonl','Dice log: state/dice_log.jsonl']],
 'start-absent-module':[['ERROR: module not found: adventures\\missing\\module.md','ERROR: module not found: adventures/missing/module.md']],
 'start-missing-party':[['ERROR: party path not found: personas\\parties\\missing','ERROR: party path not found: personas/parties/missing']],
 'start-bad-heuristics':[['ERROR: No heuristics block in personas\\parties\\synthetic\\01-test.md','ERROR: No heuristics block in personas/parties/synthetic/01-test.md']],
 'bind-missing-adventure':[['Adventure directory not found: adventures\\missing','Adventure directory not found: adventures/missing']],
 'bind-own-ordered-module':[['Wrote adventures\\synthetic\\module.md','Wrote adventures/synthetic/module.md']],
 'bind-empty-existing-adventure':[['Wrote adventures\\synthetic\\module.md','Wrote adventures/synthetic/module.md']],
};
let displayLines=0;
for(const c of cases){
  const actual=JSON.parse(core.evaluate(JSON.stringify(c.request)));
  const expected=structuredClone(c.answer);
  for(const channel of ['stdout','stderr']){
    if(typeof expected[channel]!=='string')continue;
    let lines=expected[channel].split('\n');
    for(const [windows,posix]of paths[c.name]||[]){
      if(lines.includes(windows)){assert.equal(lines.filter(l=>l===windows).length,1);lines=lines.map(l=>l===windows?posix:l);displayLines++;}
    }
    expected[channel]=lines.join('\n');
  }
  try{assert.deepEqual(actual,expected);browserControls.push({name:c.name,raw:JSON.stringify(c.request),answer:actual});}catch(e){
    errors.push({name:c.name,fields:[...new Set([...Object.keys(actual),...Object.keys(expected)])].filter(k=>JSON.stringify(actual[k])!==JSON.stringify(expected[k]))});
  }
}
const result={cases:cases.length,failures:errors,windows_path_display_lines:displayLines,scope:'Core only; original raw native controls retained. Browser/source/package/private delivery unqualified.'};
fs.writeFileSync(path.join(__dirname,'.cache/wasm-qualification.json'),JSON.stringify(result,null,2)+'\n');
console.log(JSON.stringify(result));
assert.equal(errors.length,0);
const admissionFile=path.join(__dirname,'.cache/admission-controls.json');
if(fs.existsSync(admissionFile)){
  const admissions=JSON.parse(fs.readFileSync(admissionFile,'utf8'));
  for(const c of admissions){
    const expected=structuredClone(c.answer);
    if(c.name==='actual-host-file-absent-from-packet')expected.stderr=expected.stderr.replace('adventures\\wasm-no-fallback-canary\\module.md','adventures/wasm-no-fallback-canary/module.md');
    assert.deepEqual(JSON.parse(core.evaluate(c.raw)),expected,c.name);
    browserControls.push({name:c.name,raw:c.raw,answer:expected});
  }
  result.admission_and_native_failure_cases=admissions.length;
  fs.writeFileSync(path.join(__dirname,'.cache/wasm-qualification.json'),JSON.stringify(result,null,2)+'\n');
  console.log(JSON.stringify({admission_and_native_failure_cases:admissions.length,failures:[]}));
}
fs.writeFileSync(path.join(__dirname,'.cache/browser-controls.json'),JSON.stringify(browserControls)+'\n');
