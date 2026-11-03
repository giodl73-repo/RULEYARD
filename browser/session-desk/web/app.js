const $=id=>document.getElementById(id);
let mode='cli',catalog=false,files=new Map(),selected='',example=null,originalFile=null;
let worker=null,timer=null,generation=0,busy=false,pendingRaw=null,lastRaw=null,lastAnswer=null;
const presets={start:['start','--adventure','synthetic','--session','PRACTICE','--party','synthetic'],status:['status'],roll:['roll','1d20+5','--seed','practice-seed','--adv','--bless'],'set-route':['set-route','D'],resume:['resume'],'bind-module':['bind-module','synthetic'],help:['--help']};
const diceExample=[{expression:'1d20+5',advantage:true,bless:true,scene_id:1,beat_index:0,log_stub:'Practice check'},{expression:'2d6-1'}];
function status(text,error=false){$('status').textContent=text;$('status').classList.toggle('error',error);}
function download(name,data,type='application/octet-stream'){
  const blob=data instanceof Blob?data:new Blob([data],{type});const url=URL.createObjectURL(blob);const a=document.createElement('a');a.href=url;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);
}
function json(value){return JSON.stringify(value,null,2)+'\n';}
function clearWorker(){if(worker){worker.terminate();worker=null;}clearTimeout(timer);busy=false;$('run').disabled=false;$('run-raw').disabled=false;$('cancel').disabled=true;}
function clearAnswer(){
  lastAnswer=null;lastRaw=null;$('native-view').replaceChildren();$('game-actions').replaceChildren();$('proposal-list').replaceChildren();$('changes').hidden=true;$('answer').textContent='';$('summary').replaceChildren();$('result-kind').textContent='WAITING';
  for(const id of ['answer-download','request-download'])$(id).disabled=true;
  for(const id of ['stdout-download','stderr-download','save-download'])$(id).hidden=true;
}
function invalidate(message='Inputs changed. Run with Rust to get a new result.'){
  generation++;clearWorker();clearAnswer();pendingRaw=null;catalog=false;$('retry').hidden=true;status(message);
}
function activate(next){
  mode=next;
  for(const button of document.querySelectorAll('[data-mode]'))button.setAttribute('aria-pressed',String(button.dataset.mode===mode));
  for(const name of ['cli','dice','play'])$(name+'-controls').hidden=name!==mode;
  $('packet-editor').hidden=mode!=='cli';$('mode-help').hidden=mode==='cli';
}
function request(){
  if(catalog)return{operation:'catalog'};
  if(mode==='cli')return{operation:'cli',args:JSON.parse($('args').value),files:Object.fromEntries(files),stdin:$('stdin').value};
  if(mode==='dice')return{operation:'dice',seed:$('seed').value,rolls:JSON.parse($('rolls').value)};
  return{operation:'play',save:$('save').value||null,commands:$('commands').value.split(/\r?\n/).filter(s=>s.trim())};
}
function refreshRaw(){try{$('raw-request').value=json(request());}catch{}}
function renderFiles(preferred=selected){
  const select=$('file');select.replaceChildren();
  for(const name of files.keys()){const option=document.createElement('option');option.value=name;option.textContent=name;select.append(option);}
  selected=files.has(preferred)?preferred:(files.keys().next().value??'');select.value=selected;$('editor').value=files.get(selected)??'';$('editor').disabled=!selected;$('remove-file').disabled=!selected;
}
function adopt(r){
  catalog=r.operation==='catalog';if(catalog)return;
  activate(r.operation);
  if(r.operation==='cli'){files=new Map(Object.entries(r.files));$('args').value=json(r.args);$('stdin').value=r.stdin??'';renderFiles();}
  if(r.operation==='dice'){$('seed').value=r.seed;$('rolls').value=json(r.rolls);}
  if(r.operation==='play'){$('save').value=r.save??'';$('commands').value=r.commands.join('\n');}
}
function text(parent,tag,value,className){const node=document.createElement(tag);node.textContent=value;if(className)node.className=className;parent.append(node);return node;}
function preview(value){const lines=String(value).split('\n');let out=lines.slice(0,1000).join('\n');if(out.length>131072)out=out.slice(0,131072);return out.length<String(value).length?out+'\n\n[Preview shortened. Download the complete native output.]':out;}
function fact(label,value){const node=document.createElement('div');node.className='fact';text(node,'strong',value);text(node,'span',label);return node;}
function render(answer){
  lastAnswer=answer;$('answer-download').disabled=false;$('request-download').disabled=false;$('answer').textContent=preview(json(answer));$('result-kind').textContent=answer.kind==='refusal'?'REFUSAL':answer.operation==='cli'?'NATIVE EXIT '+answer.exit_code:'RUST REPORT';
  const summary=$('summary'),view=$('native-view');summary.replaceChildren();view.replaceChildren();$('game-actions').replaceChildren();
  if(answer.kind==='refusal'){text(summary,'h3','Input refused');text(summary,'p',answer.message,'error');status('Rust refused this input. No partial native report was produced.',true);return;}
  if(answer.operation==='cli'){
    text(summary,'h3','QUEST session command');text(summary,'p','Original stdout and stderr are retained. File changes below are proposals for this tab’s packet.');
    if(answer.stdout){text(view,'h3','Native stdout');const pre=text(view,'pre',preview(answer.stdout));pre.tabIndex=0;}
    if(answer.stderr){text(view,'h3','Native stderr');const pre=text(view,'pre',preview(answer.stderr),'error');pre.tabIndex=0;}
    $('stdout-download').hidden=false;$('stderr-download').hidden=false;
    const changes=Object.entries(answer.proposals),deleted=answer.deleted;$('proposal-list').replaceChildren();
    for(const [path,contents]of changes){const row=document.createElement('div');row.className='proposal';text(row,'code',path);text(row,'p',new TextEncoder().encode(contents).length+' UTF-8 bytes','hint');const button=text(row,'button','Download proposed file');button.className='secondary';button.addEventListener('click',()=>download(path.split('/').pop(),contents,'text/plain;charset=utf-8'));$('proposal-list').append(row);}
    for(const path of deleted){const row=document.createElement('div');row.className='proposal';text(row,'code','Delete '+path);$('proposal-list').append(row);}
    $('changes').hidden=!changes.length&&!deleted.length;
  }else if(answer.operation==='dice'){
    text(summary,'h3','A sequence from your seed');text(summary,'p','Rust seed position: '+answer.position+'. Complete results and errors are in the answer download.');
    const wrap=document.createElement('div');wrap.className='table-wrap';wrap.tabIndex=0;wrap.setAttribute('role','region');wrap.setAttribute('aria-label','Dice results; scroll horizontally for all fields');
    const table=document.createElement('table'),head=document.createElement('thead'),body=document.createElement('tbody'),tr=document.createElement('tr');
    for(const label of ['Roll','Expression','Rolled values','Kept','Bless','Total','Crit / fumble','Seed position'])text(tr,'th',label);head.append(tr);table.append(head,body);
    answer.outcomes.forEach((entry,index)=>{const row=document.createElement('tr'),r=entry.result.Ok;if(r){for(const v of [index+1,r.expression,r.rolls.join(', '),r.kept??'—',r.bless_roll??'—',r.total,`${r.crit} / ${r.fumble}`,r.seed_position])text(row,'td',v);}else{text(row,'td',index+1);const cell=text(row,'td',entry.result.Err);cell.colSpan=7;}body.append(row);});
    wrap.append(table);view.append(wrap);text(view,'p','Scroll the table sideways to see every field.','hint');
  }else if(answer.operation==='play'){
    text(summary,'h3',answer.room?.title??'AI-DM save result');
    if(answer.error_debug){text(view,'pre',preview(answer.error_debug),'error');text(summary,'p','The original save/checkpoint error is retained. No successful save is offered.');}
    else{
      text(summary,'p',answer.room?.description??'');const facts=document.createElement('div');facts.className='facts';for(const [key,label]of [['scene','Scene'],['party_hp','Party HP'],['party_focus','Focus'],['threat','Threat']])facts.append(fact(label,answer.state[key]));view.append(facts);
      text(view,'p',answer.state.last_dm_move);text(view,'p',answer.map??'','hint');
      const last=answer.transcript?.at(-1);if(last){const pre=text(view,'pre',preview(last.response));pre.tabIndex=0;}
      for(const hint of [...(answer.room?.exits??[]),...(answer.command_hints??[])]){const button=text($('game-actions'),'button',hint.command);button.className='secondary';button.title=hint.description??hint.label??hint.command;button.addEventListener('click',()=>{invalidate();$('commands').value=hint.command;refreshRaw();run();});}
      // The next turn carries the save returned by Rust, not a JS state simulation.
      $('save').value=answer.save_text;$('save-download').hidden=false;
    }
  }else{text(summary,'h3','Original QUEST surface');text(view,'pre',preview(answer.surface_debug));}
  status(answer.operation==='cli'&&answer.exit_code!==0?'Rust completed with native exit '+answer.exit_code+'. Read its original output.':'Rust task complete.',answer.operation==='cli'&&answer.exit_code!==0||!!answer.error_debug);
}
function runRaw(raw,adoptInputs=false){
  generation++;const token=generation;clearWorker();clearAnswer();pendingRaw=raw;lastRaw=raw;$('request-download').disabled=false;$('retry').hidden=true;busy=true;$('run').disabled=true;$('run-raw').disabled=true;$('cancel').disabled=false;status('Loading the Rust worker…');
  const failure=message=>{if(token!==generation)return;generation++;clearWorker();clearAnswer();lastRaw=raw;pendingRaw=raw;$('request-download').disabled=false;$('retry').hidden=false;status(message+' Original bytes, exact request and source links remain available.',true);};
  try{worker=new Worker(new URL('./worker.js',import.meta.url),{type:'module'});}catch(error){failure('Worker unavailable: '+error.message);return;}
  timer=setTimeout(()=>failure('Rust startup exceeded 10 seconds.'),10000);
  worker.onerror=event=>{event.preventDefault();failure('Rust worker unavailable. Check the compiled WASM download and retry.');};
  worker.onmessage=event=>{
    if(token!==generation)return;const message=event.data;
    if(message.type==='ready'){clearTimeout(timer);status('Running the original Rust task…');timer=setTimeout(()=>failure('Rust computation exceeded 8 seconds.'),8000);worker.postMessage({id:token,raw});}
    else if(message.type==='result'&&message.id===token){clearWorker();try{if(adoptInputs&&message.result.kind==='report')adopt(JSON.parse(raw));$('raw-request').value=raw;render(message.result);pendingRaw=null;}catch(error){failure('Result could not be displayed: '+error.message);}}
    else if(message.type==='startup-error'||message.type==='execution-error')failure('Rust task unavailable: '+message.message);
  };
}
function run(){try{runRaw(json(request()));}catch(error){invalidate('Input JSON is not valid: '+error.message);}}
async function boundedFetch(url,maxBytes){
  const abort=new AbortController();let deadline;const wait=new Promise((_,reject)=>{deadline=setTimeout(()=>{abort.abort();reject(new Error('Static file read exceeded 5 seconds'));},5000);});
  const task=(async()=>{const response=await fetch(url,{signal:abort.signal});if(!response.ok)throw new Error('Static file HTTP '+response.status);const reader=response.body.getReader();const parts=[];let size=0;while(true){const {value,done}=await reader.read();if(done)break;size+=value.length;if(size>maxBytes){void reader.cancel();throw new Error('Static file is too large');}parts.push(value);}const out=new Uint8Array(size);let at=0;for(const part of parts){out.set(part,at);at+=part.length;}return new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(out);})();
  try{return await Promise.race([task,wait]);}finally{clearTimeout(deadline);abort.abort();}
}
function reset(){if(!example)return;invalidate();originalFile=null;$('raw-download').disabled=true;$('upload').value='';adopt(structuredClone(example));$('question').value='start';$('seed').value='practice-seed';$('rolls').value=json(diceExample);$('save').value='';$('commands').value='look';refreshRaw();run();}
for(const button of document.querySelectorAll('[data-mode]'))button.addEventListener('click',()=>{invalidate();activate(button.dataset.mode);refreshRaw();});
$('question').addEventListener('change',()=>{invalidate();$('args').value=json(presets[$('question').value]);refreshRaw();});
for(const id of ['args','stdin','seed','rolls','commands','save'])$(id).addEventListener('input',()=>{invalidate();refreshRaw();});
$('raw-request').addEventListener('input',()=>invalidate('Exact JSON edited. Use “Run this exact JSON” to send it unchanged.'));
$('editor').addEventListener('input',()=>{invalidate();if(selected)files.set(selected,$('editor').value);refreshRaw();});
$('file').addEventListener('change',()=>{selected=$('file').value;$('editor').value=files.get(selected)??'';});
$('add-file').addEventListener('click',()=>{const path=$('new-path').value.trim();if(!path||files.has(path)){status('Choose a new, nonempty path. Existing files are preserved.',true);return;}invalidate();files.set(path,'');renderFiles(path);refreshRaw();});
$('remove-file').addEventListener('click',()=>{if(!selected)return;invalidate();files.delete(selected);renderFiles();refreshRaw();});
$('run').addEventListener('click',run);$('run-raw').addEventListener('click',()=>runRaw($('raw-request').value,true));
$('cancel').addEventListener('click',()=>{generation++;clearWorker();$('retry').hidden=!pendingRaw;status('Task cancelled. No result has been applied.');});
$('retry').addEventListener('click',()=>{if(pendingRaw!==null)runRaw(pendingRaw,true);});
$('new-game').addEventListener('click',()=>{invalidate();$('save').value='';$('commands').value='look';refreshRaw();run();});
$('reset').addEventListener('click',reset);
$('resume-example').addEventListener('click',async()=>{invalidate('Loading the supplied checkpoint example…');const token=generation;try{const raw=await boundedFetch('synthetic-resume-request.json',2097152);if(token!==generation)return;runRaw(raw,true);}catch(error){if(token===generation)status('Checkpoint example unavailable: '+error.message,true);}});
$('apply').addEventListener('click',()=>{if(lastAnswer?.operation!=='cli')return;const answer=lastAnswer;invalidate();for(const [p,t]of Object.entries(answer.proposals))files.set(p,t);for(const p of answer.deleted)files.delete(p);renderFiles();refreshRaw();status('Applied proposed changes to this tab’s packet. Run a new command to inspect them.');});
$('raw-download').addEventListener('click',()=>{if(originalFile)download(originalFile.name,originalFile);});
$('current-download').addEventListener('click',()=>{try{download('quest-current-request.json',json(request()),'application/json;charset=utf-8');}catch(error){status('Current input JSON is invalid: '+error.message,true);}});
$('answer-download').addEventListener('click',()=>{if(lastAnswer)download('quest-answer.json',json(lastAnswer),'application/json;charset=utf-8');});
$('request-download').addEventListener('click',()=>{if(lastRaw!==null)download('quest-exact-request.json',lastRaw,'application/json;charset=utf-8');});
$('stdout-download').addEventListener('click',()=>download('quest-stdout.txt',lastAnswer.stdout,'text/plain;charset=utf-8'));
$('stderr-download').addEventListener('click',()=>download('quest-stderr.txt',lastAnswer.stderr,'text/plain;charset=utf-8'));
$('save-download').addEventListener('click',()=>download('quest-session.muddle',lastAnswer.save_text,'text/plain;charset=utf-8'));
$('upload').addEventListener('change',async()=>{
  const file=$('upload').files[0];if(!file)return;invalidate('Reading your local file…');const token=generation;originalFile=file;$('raw-download').disabled=false;const kind=$('import-kind').value;
  if(file.size>2097152){status('File exceeds the 2 MiB request limit. Original bytes remain downloadable.',true);return;}
  let deadline;try{
    const bytes=await Promise.race([file.arrayBuffer(),new Promise((_,reject)=>{deadline=setTimeout(()=>reject(new Error('Local file read exceeded 5 seconds')),5000);})]);
    if(token!==generation)return;const raw=new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(bytes);
    runRaw(kind==='save'?json({operation:'play',save:raw,commands:[]}):raw,true);
  }catch(error){if(token===generation)status('File could not be read: '+error.message+'. Original bytes remain downloadable.',true);}finally{clearTimeout(deadline);}
});
$('rolls').value=json(diceExample);$('args').value=json(presets.start);$('stdin').value=json({narrative:'A supplied practice response.',advance_to_scene:1,state_updates:{events:[],route:'D'}});refreshRaw();
boundedFetch('synthetic-request.json',2097152).then(raw=>{example=JSON.parse(raw);if(generation===0)reset();}).catch(error=>{if(generation===0)status('Practice packet unavailable: '+error.message+'. You can still open your own request.',true);});
boundedFetch('build.json',262144).then(raw=>{const build=JSON.parse(raw);$('build').textContent=`${build.development?'Development preview · ':''}${build.dirty?'Working changes · ':''}Commit ${build.commit} · WASM SHA-256 ${build.wasm_sha256}`;if(build.development){$('source-zip').removeAttribute('href');$('source-zip').textContent='Complete source ZIP: final package only';}}).catch(()=>{$('build').textContent='Build metadata unavailable. Source and build documentation remain available; no verified release identity is inferred.';});
