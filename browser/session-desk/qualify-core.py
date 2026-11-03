"""Compare full native packet outcomes against the pre-extraction CLI and typed oracle."""
from pathlib import Path
import argparse,json,subprocess
B=Path(__file__).resolve().parent
p=argparse.ArgumentParser();p.add_argument('--exe',required=True);a=p.parse_args()
cases=json.loads((B/'original-control-requests.json').read_text(encoding='utf-8'))
reference=B/'.cache/original-platform-controls.json'
if not reference.exists():reference=B/'original-native-controls.json'
expected=json.loads(reference.read_text(encoding='utf-8'))
out=[]
def evaluate(request):
    p=subprocess.run([str(Path(a.exe).resolve())],input=json.dumps(request,ensure_ascii=False).encode('utf-8'),capture_output=True,timeout=10)
    assert p.returncode==0,p.stderr.decode(errors='replace')
    answer=json.loads(p.stdout);assert answer['kind']=='report',answer
    return answer
for case,reference in zip(cases,expected,strict=True):
    request={'operation':'cli',**{k:case[k]for k in ['args','files','stdin']}}
    answer=evaluate(request)
    for key in ['stdout','stderr','exit_code','files']:
        assert answer[key]==reference[key],(case['name'],key)
    changes={p:t for p,t in reference['files'].items()if case['files'].get(p)!=t}
    deleted=sorted(set(case['files'])-set(reference['files']))
    assert answer['proposals']==changes and answer['deleted']==deleted,case['name']
    out.append({'name':case['name'],'request':request,'answer':answer})
oracle=B/'.cache/typed-oracle.json'
typed=0
if oracle.exists():
    for case in json.loads(oracle.read_text(encoding='utf-8')):
        answer=evaluate(case['request'])
        for key,expected in case['expected'].items():assert answer.get(key)==expected,(case['name'],key)
        out.append({'name':case['name'],'request':case['request'],'answer':answer});typed+=1
(B/'.cache').mkdir(exist_ok=True)
(B/'.cache/native-packet-controls.json').write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n',encoding='utf-8',newline='\n')
print(json.dumps({'original_cli_cases':len(cases),'independent_typed_cases':typed,'full_stdout_stderr_exit_files_proposals_deletions_match':True,'scope':'Native core comparison; compiled WASM/browser/delivery remain separate gates'}))
