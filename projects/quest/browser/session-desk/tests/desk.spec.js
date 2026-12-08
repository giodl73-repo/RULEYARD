import {test,expect}from '@playwright/test';
import fs from 'node:fs/promises';
import path from 'node:path';
const base=process.env.QUEST_URL??'http://127.0.0.1:49312/QUEST/';
const B=path.resolve(import.meta.dirname,'..');
const sample=JSON.parse(await fs.readFile(path.join(B,'synthetic-request.json'),'utf8'));
async function done(page){await expect(page.locator('#status')).toContainText(/Rust task complete|Rust completed with native exit/);}
async function open(page){await page.goto(base);await done(page);}
async function answer(page){return JSON.parse(await page.locator('#answer').textContent());}
async function run(page){await page.locator('#run').click();await done(page);return answer(page);}
async function download(page,selector){const event=page.waitForEvent('download');await page.locator(selector).click();const file=await event;return{bytes:await fs.readFile(await file.path()),name:file.suggestedFilename()};}
async function upload(page,bytes,name='own.json'){await page.locator('#upload').setInputFiles({name,mimeType:'application/octet-stream',buffer:Buffer.isBuffer(bytes)?bytes:Buffer.from(bytes)});}

test('start proposals require explicit apply; status uses the resulting packet',async({page})=>{
  await open(page);let result=await answer(page);expect(result.proposals['state/session.json']).toBeTruthy();
  let current=JSON.parse((await download(page,'#current-download')).bytes);expect(current.files['state/session.json']).toBeUndefined();
  await page.locator('#apply').click();await expect(page.locator('#answer-download')).toBeDisabled();
  await page.locator('#question').selectOption('status');result=await run(page);expect(result.stdout).toContain('SESSION: PRACTICE');expect(result.stdout).toContain('test-fighter');
});
test('all six original commands and native help are reachable',async({page})=>{
  await open(page);await page.locator('#apply').click();
  for(const name of ['status','roll','set-route','bind-module','help']){await page.locator('#question').selectOption(name);expect((await run(page)).exit_code).toBe(0);}
  await page.locator('#question').selectOption('resume');expect((await run(page)).exit_code).toBe(1);
  await page.locator('#resume-example').click();await done(page);expect((await answer(page)).stdout).toContain('Inbound response validated.');
});
test('own PC contents, session label and complete packet are sent to real Rust',async({page})=>{
  await open(page);await page.locator('#file').selectOption('personas/parties/synthetic/01-test.md');const old=await page.locator('#editor').inputValue();await page.locator('#editor').fill(old.replace('**HP** 28','**HP** 31'));
  await page.locator('#args').fill(JSON.stringify(['start','--adventure','synthetic','--session','OWN-雪','--party','synthetic']));
  const result=await run(page);expect(result.stdout).toContain('HP 31');expect(JSON.parse(result.proposals['state/session.json']).session.session).toBe('OWN-雪');
});
test('supplied checkpoint resume preserves events and proposes checkpoint deletion',async({page})=>{
  await open(page);await page.locator('#resume-example').click();await done(page);const result=await answer(page);expect(result.deleted).toContain('state/checkpoint.json');expect(result.proposals['state/event_log.jsonl']).toContain('attack');
  const before=JSON.parse((await download(page,'#current-download')).bytes);expect(before.files['state/checkpoint.json']).toBeTruthy();
  await page.locator('#apply').click();await page.locator('#question').selectOption('status');const after=await run(page);expect(after.stdout).toContain('ROUTE: D');expect(after.stdout).toContain('attack');expect(after.stdout).toContain('PENDING CHECKPOINT: none');
});
test('seeded sequence retains flags, native errors and Rust seed positions',async({page})=>{
  await open(page);await page.getByRole('button',{name:'02 · Seeded dice'}).click();await page.locator('#seed').fill('own-雪-🌱');await page.locator('#rolls').fill(JSON.stringify([{expression:'1d20+5',advantage:true,bless:true},{expression:'bad'},{expression:'2d6-1',disadvantage:true}]));
  const result=await run(page);expect(result.seed).toBe('own-雪-🌱');expect(result.outcomes[1].result.Err).toBeTruthy();expect(result.outcomes[1].position_after).toBe(result.outcomes[0].position_after);await expect(page.getByRole('region',{name:/Dice results/})).toBeVisible();
});
test('original AI-DM turns carry Rust saves and resume the same table',async({page})=>{
  await open(page);await page.getByRole('button',{name:'03 · AI-DM table'}).click();let result=await run(page);expect(result.current_room).toBe('table');
  for(const command of ['go scene','scout room','advance scene','enemy turn','rally party','go treasure','unseal treasure']){await page.locator('#game-actions').getByRole('button',{name:command,exact:true}).click();await done(page);result=await answer(page);}
  expect(result.state.treasure_sealed).toBe(false);const save=await download(page,'#save-download');expect(save.bytes.toString()).toContain('MUDDLE_SESSION_V1');
  await page.locator('#new-game').click();await done(page);await page.locator('#import-kind').selectOption('save');await upload(page,save.bytes,'own.muddle');await done(page);expect((await answer(page)).state).toEqual(result.state);expect((await download(page,'#raw-download')).bytes).toEqual(save.bytes);
});
test('native argument failure remains a complete report; admission is separate',async({page})=>{
  await open(page);await page.locator('#args').fill('["unknown"]');let result=await run(page);expect(result.kind).toBe('report');expect(result.exit_code).toBe(2);expect(result.stderr).toContain('unknown command');
  await page.locator('#args').fill(JSON.stringify(['roll','129d6']));await page.locator('#run').click();await expect(page.locator('#result-kind')).toHaveText('REFUSAL');result=await answer(page);expect(result.partial_report).toBe(false);await expect(page.locator('#changes')).toBeHidden();
});
test('exact upload bytes, current JSON, sent request and reports remain separate',async({page})=>{
  await open(page);const request={...sample,args:['status'],files:{...sample.files,'notes/own.md':'Own CRLF\r\n雪 <img src="https://invalid.example/never">\r\n'}};const raw=' \r\n'+JSON.stringify(request,null,2).replaceAll('\n','\r\n')+'\r\n';
  await upload(page,raw);await done(page);expect((await download(page,'#raw-download')).bytes).toEqual(Buffer.from(raw));expect((await download(page,'#request-download')).bytes).toEqual(Buffer.from(raw));
  const current=JSON.parse((await download(page,'#current-download')).bytes);expect(current.files['notes/own.md']).toBe(request.files['notes/own.md']);const full=JSON.parse((await download(page,'#answer-download')).bytes);expect(full).toEqual(await answer(page));expect((await download(page,'#stdout-download')).bytes.toString()).toBe(full.stdout);expect((await download(page,'#stderr-download')).bytes.toString()).toBe(full.stderr);expect(await page.locator('#editor img').count()).toBe(0);
});
test('duplicate keys and BOM are refused before inputs are adopted',async({page})=>{
  await open(page);const before=await page.locator('#args').inputValue();for(const raw of ['{"operation":"cli","args":[],"files":{"x":"1","x":"2"}}','\ufeff'+JSON.stringify(sample)]){
    await upload(page,raw,'invalid.json');await expect(page.locator('#result-kind')).toHaveText('REFUSAL');expect(await page.locator('#args').inputValue()).toBe(before);expect((await download(page,'#raw-download')).bytes).toEqual(Buffer.from(raw));
  }
});
test('invalid UTF8 and oversized uploads retain exact original downloads',async({page})=>{
  await open(page);for(const bytes of [Buffer.from([0xff,0,0x80]),Buffer.alloc(2097153,32)]){await upload(page,bytes,'opaque.bin');await expect(page.locator('#status')).toContainText(/could not be read|exceeds/);expect((await download(page,'#raw-download')).bytes).toEqual(bytes);await expect(page.locator('#answer-download')).toBeDisabled();}
});
test('missing WASM retry uses the exact imported request',async({page})=>{
  await page.route('**/*.wasm',route=>route.abort());await page.goto(base);await expect(page.locator('#status')).toContainText('unavailable');const raw='\n'+JSON.stringify({...sample,args:['status']})+'\n';await upload(page,raw);await expect(page.locator('#status')).toContainText('unavailable');
  await page.unroute('**/*.wasm');await page.locator('#retry').click();await done(page);expect((await answer(page)).args).toEqual(['status']);expect((await download(page,'#request-download')).bytes).toEqual(Buffer.from(raw));
});
test('editing invalidates exports but selecting another file preserves the result',async({page})=>{
  await open(page);await page.locator('#file').selectOption('personas/parties/synthetic/01-test.md');await expect(page.locator('#answer-download')).toBeEnabled();await page.locator('#editor').fill('own edited contents');await expect(page.locator('#answer-download')).toBeDisabled();await expect(page.locator('#changes')).toBeHidden();
});
test('cancel and stale worker messages cannot apply a result',async({page})=>{
  await page.addInitScript(()=>{const Real=window.Worker;window.Worker=class{constructor(...args){this.real=new Real(...args);window.__oldWorker=this;this.real.onmessage=e=>this.onmessage?.(e);}postMessage(msg){this.id=msg.id;this.real.postMessage=()=>{};}terminate(){this.real.terminate();}};});
  await page.goto(base);await expect(page.locator('#status')).toContainText('Running the original');await page.locator('#cancel').click();await expect(page.locator('#status')).toContainText('cancelled');await page.evaluate(()=>window.__oldWorker.onmessage?.({data:{type:'result',id:window.__oldWorker.id,result:{kind:'report',operation:'cli',stdout:'STALE',stderr:'',exit_code:0,proposals:{},deleted:[]}}}));await expect(page.locator('#answer-download')).toBeDisabled();await expect(page.locator('#native-view')).not.toContainText('STALE');
});
test('worker startup and compute deadlines recover with a retry route',async({page})=>{
  await page.route('**/worker.js',route=>route.fulfill({contentType:'application/javascript',body:'self.onmessage=()=>{};'}));await page.goto(base);await expect(page.locator('#status')).toContainText('startup exceeded',{timeout:15000});await expect(page.locator('#retry')).toBeVisible();
  await page.unroute('**/worker.js');await page.route('**/worker.js',route=>route.fulfill({contentType:'application/javascript',body:'self.postMessage({type:"ready"});self.onmessage=()=>{};'}));await page.locator('#retry').click();await expect(page.locator('#status')).toContainText('computation exceeded',{timeout:12000});await page.unroute('**/worker.js');await page.locator('#retry').click();await done(page);
});
test('local read deadline and stale reads retain the newest file',async({page})=>{
  await page.addInitScript(()=>{const original=File.prototype.arrayBuffer;File.prototype.arrayBuffer=function(){if(this.name==='slow.json')return new Promise(()=>{});return original.call(this);};});await open(page);
  await upload(page,JSON.stringify(sample),'slow.json');await expect(page.locator('#status')).toContainText('read exceeded',{timeout:8000});const newer=JSON.stringify({...sample,args:['status']});await upload(page,newer,'new.json');await done(page);expect((await download(page,'#raw-download')).bytes).toEqual(Buffer.from(newer));
});
test('a late successful file read cannot replace a newer imported packet',async({page})=>{
  await page.addInitScript(()=>{const original=File.prototype.arrayBuffer;File.prototype.arrayBuffer=function(){const result=original.call(this);return this.name==='late.json'?result.then(bytes=>new Promise(resolve=>setTimeout(()=>resolve(bytes),700))):result;};});await open(page);
  await upload(page,JSON.stringify({...sample,args:['start','--adventure','synthetic','--session','OLD','--party','synthetic']}),'late.json');
  const newer=JSON.stringify({...sample,args:['status']});await upload(page,newer,'new.json');await done(page);await page.waitForTimeout(850);expect((await answer(page)).args).toEqual(['status']);expect((await download(page,'#raw-download')).bytes).toEqual(Buffer.from(newer));
});
test('supplied native text remains inert and inputs make no external requests',async({page})=>{
  const external=[];page.on('request',r=>{if(new URL(r.url()).origin!==new URL(base).origin)external.push(r.url());});await open(page);
  const marker='<img src="https://invalid.example/leak">';const save='MUDDLE_SESSION_V1\ncurrent_room=table\nhost_checkpoint=scene=1;party_hp=24;party_focus=3;threat=1;treasure_sealed=true;last_dm_move='+marker;
  await upload(page,JSON.stringify({operation:'play',save,commands:[]}));await done(page);expect((await answer(page)).state.last_dm_move).toBe(marker);await expect(page.locator('#native-view')).toContainText(marker);expect(await page.locator('img').count()).toBe(0);expect(external).toEqual([]);
});
test('metadata failure preserves independent docs, source and compiled artifact routes',async({page,request})=>{
  await page.route('**/build.json',route=>route.fulfill({status:500,body:'unavailable'}));await open(page);await expect(page.locator('#build')).toContainText('metadata unavailable');for(const route of ['BUILD.md','SOURCE-SCOPE.md','LICENSE','licenses.html','pkg/quest_session_desk_bg.wasm','synthetic-request.json'])expect((await request.get(new URL(route,base).href)).ok()).toBe(true);
  const build=await(await request.get(new URL('build.json',base).href)).json();if(!build.development){const source=await request.get(new URL('source/QUEST-source.zip',base).href);expect(source.ok()).toBe(true);expect((await source.body()).subarray(0,2).toString()).toBe('PK');await expect(page.locator('#source-zip')).toHaveAttribute('href','source/QUEST-source.zip');}
});
test('390px layout and keyboard keep dice table and exports reachable',async({page})=>{
  await page.setViewportSize({width:390,height:844});await open(page);await page.getByRole('button',{name:'02 · Seeded dice'}).click();await run(page);const region=page.getByRole('region',{name:/Dice results/});await region.focus();await page.keyboard.press('ArrowRight');expect(await region.evaluate(e=>e.scrollWidth>e.clientWidth)).toBe(true);expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);await page.locator('#request-download').focus();await expect(page.locator('#request-download')).toBeFocused();await page.screenshot({path:path.join(B,'.cache/qa/dice-mobile.png'),fullPage:true});
});
test('all independently checked controls execute in the actual web worker',async({page})=>{
  await open(page);const cases=JSON.parse(await fs.readFile(path.join(B,'.cache/browser-controls.json'),'utf8'));expect(cases.length).toBe(160);
  const failures=await page.evaluate(async cases=>{
    const w=new Worker(new URL('worker.js',location.href),{type:'module'});await new Promise((resolve,reject)=>{w.onmessage=e=>e.data.type==='ready'?resolve():reject(e.data);w.onerror=reject;});const errors=[];
    try{for(let id=0;id<cases.length;id++){const c=cases[id];const actual=await new Promise((resolve,reject)=>{w.onmessage=e=>e.data.id===id?resolve(e.data.result):reject(e.data);w.postMessage({id,raw:c.raw});});if(JSON.stringify(actual)!==JSON.stringify(c.answer))errors.push(c.name);}}finally{w.terminate();}return errors;
  },cases);expect(failures).toEqual([]);
});
test('desktop and mobile native results remain readable with recorded observations',async({page,browser})=>{
  const observations=[];
  for(const [name,width,height]of [['desktop',1440,1000],['mobile',390,844]]){
    await page.setViewportSize({width,height});let start=performance.now();await open(page);observations.push({task:'initial supplied start',viewport:name,elapsed_ms:performance.now()-start});
    await page.screenshot({path:path.join(B,`.cache/qa/session-${name}.png`),fullPage:true});
    await page.getByRole('button',{name:'03 · AI-DM table'}).click();await page.locator('#commands').fill('go scene\nscout room\nadvance scene\nenemy turn');start=performance.now();const result=await run(page);observations.push({task:'four native AI-DM turns',viewport:name,elapsed_ms:performance.now()-start});expect(result.current_room).toBe('encounter');
    expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);await page.screenshot({path:path.join(B,`.cache/qa/table-${name}.png`),fullPage:true});
  }
  await fs.writeFile(path.join(B,'.cache/browser-observations.json'),JSON.stringify({browser:browser.version(),user_agent:await page.evaluate(()=>navigator.userAgent),platform:process.platform,arch:process.arch,node:process.version,headless:true,loopback:true,throttling:'none',mobile_scope:'390px desktop Chromium viewport; not a physical mobile device',timing_scope:'Includes browser automation and polling; not a device or network guarantee',observations},null,2)+'\n');
});
