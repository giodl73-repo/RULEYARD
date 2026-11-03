const fs=require('fs'),assert=require('assert'),wasm=require('./.cache/node/banish_workbench.js');
const rows=JSON.parse(fs.readFileSync('.cache/native-controls.json','utf8'));for(const row of rows)assert.deepStrictEqual(JSON.parse(wasm.evaluate(row.request)),row.response,row.label);
fs.writeFileSync('.cache/wasm-qualification.json',JSON.stringify({cases:rows.length,failures:[]}));console.log(rows.length+' complete native/WASM outcomes match');
