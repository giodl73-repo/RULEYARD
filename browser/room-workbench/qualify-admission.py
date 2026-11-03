"""Exercise real bounded packet/CLI execution, including invalid bytes and absent filesystem fallback."""
from pathlib import Path
import argparse,json,subprocess,tempfile,copy
B=Path(__file__).resolve().parent;C=B/'.cache';p=argparse.ArgumentParser();p.add_argument('--exe',required=True,type=Path);a=p.parse_args();exe=a.exe.resolve();packet=json.loads((B/'synthetic-packet.json').read_text(encoding='utf-8'));cases=[]
def add(name,value,kind='refusal'):
 cases.append({'name':name,'raw':value if isinstance(value,str)else json.dumps(value,ensure_ascii=False),'expected_kind':kind})
def changed(name,key,value):
 q=copy.deepcopy(packet);q[key]=value;add(name,q)
for name,raw in [('empty',''),('bad-json','{'),('duplicate-args','{"args":[],"args":[],"files":{}}'),('duplicate-path','{"args":[],"files":{"a":"x","a":"y"}}'),('unknown-field','{"args":[],"files":{},"x":0}'),('missing-files','{"args":[]}'),('bad-args','{"args":0,"files":{}}'),('bad-value','{"args":[],"files":{"a":0}}'),('surrogate','{"args":[],"files":{"a":"\\ud800"}}')]:add(name,raw)
for name,path in [('parent','../x'),('absolute','/x'),('windows','C:\\x'),('backslash','rooms\\x'),('long-component','a'*65),('deep','/'.join(['a']*9))]:changed('path-'+name,'files',{path:'x'})
changed('file-directory-collision','files',{'a':'x','a/b':'y'});changed('args-count','args',['help']*97);changed('arg-bytes','args',['a'*513]);changed('arg-utf8-bytes','args',['é'*257]);changed('file-count','files',{f'a{i}':'x'for i in range(129)})
add('request-bytes',' '*2097153)
for name,text in [('file-size','a'*131073),('line-size','a'*4097),('line-count','\n'*2049),('table-rows','| a |\n'*129),('beat-range','P1-P1001'),('beat-overflow','P4294967296')]:changed(name,'files',{'a.md':text})
for name,path,text in [
 ('timing-fields','rooms/synthetic/SCENES.md',packet['files']['rooms/synthetic/SCENES.md'].replace('| 4 | 3 | 7 |','| 1001 | 3 | 7 |')),
 ('build-fields','rooms/synthetic/BUILD.md',packet['files']['rooms/synthetic/BUILD.md'].replace('| C2 | 3 | 2 |','| C2 | 1001 | 2 |')),
 ('brief-target','rooms/synthetic/BRIEF.md','Target session: 1001')]:
 q=copy.deepcopy(packet);assert text!=q['files'][path];q['files'][path]=text;add(name,q)
for name,args in [('runs',['simulate','--room','rooms/synthetic','--runs','129']),('target',['optimize','--room','rooms/synthetic','--target','1001']),('actual',['analyze','--room','rooms/synthetic','--actual','P1=1001']),('ops',['ops','--room','rooms/synthetic','--stagger','1001']),('players',['record','--room','rooms/synthetic','--run','x','--actual','P1=1','--players','1001'])]:changed('command-'+name,'args',args)
add('missing-catalog',{'args':['inventory','--catalog','absent.md'],'files':{}},'report')
with tempfile.TemporaryDirectory(prefix='amaze IO canary ')as tmp:
 canary=Path(tmp)/'canary.md';canary.write_text('PRIVATE_FILESYSTEM_CANARY_NOT_PACKET_DATA',encoding='utf-8');add('no-native-filesystem-fallback',{'args':['inventory','--catalog',str(canary)],'files':{}},'report')
 for case in cases:
  result=subprocess.run([str(exe)],input=case['raw'].encode('utf-8'),capture_output=True);out=json.loads(result.stdout);assert out['kind']==case['expected_kind'],(case['name'],out)
  assert result.returncode==(2 if out['kind']=='refusal'else 0),case['name'];assert 'PRIVATE_FILESYSTEM_CANARY_NOT_PACKET_DATA'not in result.stdout.decode()
  if out['kind']=='refusal':assert out['partial_report']is False and set(out)=={'kind','message','partial_report'}
  if case['name']in ['missing-catalog','no-native-filesystem-fallback']:assert out['exit_code']==1 and 'path is absent from the supplied packet'in out['stderr']
  case['outcome']=out
stdin=[]
for name,raw in [('invalid-utf8',b'\xff'),('oversize-stdin',b' '*2097153)]:
 p=subprocess.run([str(exe)],input=raw,capture_output=True);out=json.loads(p.stdout);assert p.returncode==2 and out['kind']=='refusal'and out['partial_report']is False;stdin.append(name)
(C/'admission-controls.json').write_text(json.dumps(cases,indent=2,ensure_ascii=False)+'\n',encoding='utf-8',newline='\n');record={'admission_cases':len(cases),'stdin_refusals':stdin,'failures':[]};(C/'admission-qualification.json').write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(record))
