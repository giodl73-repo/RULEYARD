"""Compare complete captured native reports/proposals against independent original CLI controls."""
from pathlib import Path
import argparse,json,subprocess,os
B=Path(__file__).resolve().parent;R=B.parents[1];C=B/'.cache';C.mkdir(exist_ok=True)
p=argparse.ArgumentParser();p.add_argument('--exe',required=True,type=Path);a=p.parse_args()
requests=json.loads((B/'original-control-requests.json').read_text(encoding='utf-8'));old=json.loads((C/'original-native-controls.json').read_text(encoding='utf-8'));assert old['independent_of_portable_adapter']and old['runs_per_control']==2
failures=[];outcomes=[]
for case,reference in zip(requests,old['controls'],strict=True):
 assert case['name']==reference['name'];raw=json.dumps(case['request'],ensure_ascii=False).encode('utf-8');p=subprocess.run([str(a.exe.resolve())],input=raw,capture_output=True);assert p.returncode==0,(case['name'],p.stderr.decode(errors='replace'))
 result=json.loads(p.stdout);projection={k:result[k]for k in ['exit_code','stdout','stderr','proposed_files']};expected={k:reference[k]for k in projection}
 if projection!=expected:
  failures.append(case['name']);(C/(str(len(failures))+'-native-mismatch.json')).write_text(json.dumps({'name':case['name'],'expected':expected,'actual':result},indent=2,ensure_ascii=False)+'\n',encoding='utf-8',newline='\n')
 wasm=json.loads(json.dumps(result));path_lines=0
 if os.name=='nt':
  for channel in ['stdout','stderr']:
   lines=[]
   for line in wasm[channel].splitlines(keepends=True):
    if line.startswith('| rooms\\synthetic |') or line.startswith('| Room | rooms\\synthetic |') or line.startswith('- rooms\\synthetic: '):
     line=line.replace('rooms\\synthetic','rooms/synthetic',1);path_lines+=1
    lines.append(line)
   wasm[channel]=''.join(lines)
 outcomes.append({'name':case['name'],'request':case['request'],'outcome':result,'wasm_outcome':wasm,'windows_path_display_lines':path_lines})
(C/'native-controls.json').write_text(json.dumps(outcomes,indent=2,ensure_ascii=False)+'\n',encoding='utf-8',newline='\n')
record={'original_cli_cases':len(requests),'complete_stdout_stderr_exit_and_proposals_match':not failures,'failures':failures,'platform':os.name,'windows_path_display_lines':sum(c['windows_path_display_lines']for c in outcomes),'path_boundary':'Only known synthetic-room pathname cells/diagnostic prefixes in Windows reference reports use POSIX separators for the WASM comparison. Raw original/native outputs remain retained and must match exactly. No policy values, numeric results, arbitrary user text or generated proposal bytes are normalized. Linux comparison needs no normalization.','scope':'CLI report/control-stage only; browser, privacy, source/package, notice and delivery qualification remains required'}
(C/'core-qualification.json').write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(record));assert not failures,('Inspect .cache/*-native-mismatch.json',failures)
