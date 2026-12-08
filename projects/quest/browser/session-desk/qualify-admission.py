"""Exercise admitted native failures, boundary limits and actual no-host-fallback IO."""
from pathlib import Path
import argparse,copy,json,subprocess
B=Path(__file__).resolve().parent;W=B.parents[1]
p=argparse.ArgumentParser();p.add_argument('--exe',required=True);a=p.parse_args()
base={'operation':'cli','args':['status'],'files':{},'stdin':''}
cases=[]
def add(name,request,kind='refusal',exit_code=None):
    raw=request if isinstance(request,str)else json.dumps(request,ensure_ascii=False)
    cases.append((name,raw,kind,exit_code))
add('malformed-json','{bad');add('unknown-operation',{'operation':'unknown'})
add('duplicate-operation','{"operation":"catalog","operation":"catalog"}')
add('duplicate-files-field','{"operation":"cli","args":[],"files":{},"files":{}}')
add('duplicate-file-path','{"operation":"cli","args":[],"files":{"x":"a","x":"b"}}')
add('duplicate-args','{"operation":"cli","args":[],"args":[],"files":{}}')
add('unknown-field',{**base,'extra':True})
add('bom','\ufeff'+json.dumps(base));add('trailing-json',json.dumps(base)+'{}')
for path in ['../secret','/absolute','a\\b','a//b','./a','a/../b','x:y','x\0y','a/'+'x'*65]:add('path-'+repr(path),{**base,'files':{path:'x'}})
add('file-dir-collision',{**base,'files':{'x':'x','x/y':'y'}})
add('files129',{**base,'files':{f'{i}.md':''for i in range(129)}})
add('file-over128k',{**base,'files':{'x.md':'x'*131073}})
add('packet-over1m',{**base,'files':{f'{i}.md':('x'*4000+'\n')*32 for i in range(9)}})
add('line-over4096',{**base,'files':{'x.md':'x'*4097}})
add('lines-over2048',{**base,'files':{'x.md':'x\n'*2049}})
add('args97',{**base,'args':['x']*97});add('arg-over512',{**base,'args':['x'*513]})
add('stdin-over128k',{**base,'stdin':'x'*131073});add('raw-over2m',' '*2097153)
for expression in ['129d6','1d1000001','1d20+1000001']:add('dice-bound-'+expression,{**base,'args':['roll',expression]})
add('state-integer-width',{**base,'files':{'state/session.json':'{"session":{"scene_index":4294967296}}'}})
add('inbound-integer-width',{**base,'stdin':'{"advance_to_scene":4294967296}'})
add('sequence129',{'operation':'dice','seed':'x','rolls':[{'expression':'1d6'}]*129})
add('seed-over512',{'operation':'dice','seed':'x'*513,'rolls':[]})
add('metadata-over1m',{'operation':'dice','seed':'x','rolls':[{'expression':'1d6','scene_id':1000001}]})
add('commands129',{'operation':'play','commands':['look']*129})
add('command-over256',{'operation':'play','commands':['x'*257]})
add('save-over64k',{'operation':'play','save':'x'*65537,'commands':[]})
for counter in ['1000001','-1000001','-9223372036854775808']:
    saved=f'MUDDLE_SESSION_V1\ncurrent_room=table\nhost_checkpoint=scene=1;party_hp={counter};party_focus=3;threat=1;treasure_sealed=true;last_dm_move=x'
    add('checkpoint-bound-'+counter,{'operation':'play','save':saved,'commands':[]})
add('native-invalid-roll',{**base,'args':['roll','0d6']},'report',1)
add('native-both-flags',{**base,'args':['roll','1d20','--adv','--disadv','--bless']},'report',0)
add('admitted-sequence-boundary',{'operation':'dice','seed':'own','rolls':[{'expression':'128d1000000+1000000'}]},'report')
add('admitted-command-error',{'operation':'play','commands':['unknown']},'report')
canary=W/'adventures/wasm-no-fallback-canary';assert not canary.exists()
canary.mkdir();(canary/'module.md').write_text('SHOULD NEVER BE READ',encoding='utf-8')
add('actual-host-file-absent-from-packet',{**base,'args':['start','--adventure','wasm-no-fallback-canary','--session','X']},'report',1)
records=[]
try:
    for name,raw,kind,code in cases:
        result=subprocess.run([str(Path(a.exe).resolve())],cwd=W,input=raw.encode('utf-8'),capture_output=True,timeout=10)
        answer=json.loads(result.stdout)
        assert answer['kind']==kind,(name,answer)
        assert result.returncode==(2 if kind=='refusal'else 0),name
        if kind=='refusal':assert answer['partial_report']is False and not any(k in answer for k in ['stdout','files','proposals']),name
        if code is not None:assert answer['exit_code']==code,(name,answer)
        if name=='actual-host-file-absent-from-packet':assert 'SHOULD NEVER BE READ'not in result.stdout.decode() and 'module not found'in answer['stderr']
        records.append({'name':name,'raw':raw,'answer':answer})
finally:
    (canary/'module.md').unlink();canary.rmdir()
raw_refusals=[]
for raw in [b'\xff',b' '*2097153]:
    result=subprocess.run([str(Path(a.exe).resolve())],input=raw,capture_output=True,timeout=10)
    assert result.returncode==2 and json.loads(result.stdout)['kind']=='refusal'
    raw_refusals.append({'bytes':len(raw),'exit':result.returncode})
(B/'.cache/admission-controls.json').write_text(json.dumps(records,ensure_ascii=False,indent=2)+'\n',encoding='utf-8',newline='\n')
q={'admission_and_native_failure_cases':len(records),'raw_stdin_refusals':raw_refusals,'actual_host_canary_not_read':True}
(B/'.cache/admission-qualification.json').write_text(json.dumps(q,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(q))
