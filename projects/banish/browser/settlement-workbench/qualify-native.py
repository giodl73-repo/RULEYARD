"""Original old-version values versus licensed portable core; retain full WASM controls."""
import hashlib,json,os,re,subprocess
from pathlib import Path
from debug_projection import parse,exact
B=Path(__file__).resolve().parent;R=B.parents[1];C=B/'.cache';C.mkdir(exist_ok=True);T=Path(os.environ.get('CARGO_TARGET_DIR',R/'target/cargo'))
binary=T/'release'/('banish-workbench-control.exe'if os.name=='nt'else'banish-workbench-control');old=T/os.environ.get('BANISH_NATIVE_PROFILE','debug')/('banish-muddle.exe'if os.name=='nt'else'banish-muddle')
arc=['choose resume','inspect manifest','pack memory','go trail','scout route','ration supplies','go crossing','resolve loss','go camp','light hearth','closeout']
save_path=C/'original-resume.muddle';result=subprocess.run([str(old.resolve()),'--save',str(save_path.resolve())],input=('\n'.join(arc)+'\nquit\n').encode(),capture_output=True,cwd=R);assert result.returncode==0,result.stderr.decode(errors='replace');(C/'original-muddle-cli.log').write_bytes(result.stdout+result.stderr);original_save=save_path.read_bytes().decode();assert original_save.startswith('MUDDLE_SESSION_V1\n')
rows=[];reports={}
def call(label,raw,kind,debug=None):
 result=subprocess.run([str(binary.resolve())],input=raw.encode(),capture_output=True);assert not result.stderr
 value=json.loads(result.stdout);assert value['kind']==kind and result.returncode==(0 if kind=='report'else 2),(label,value.get('kind'),value.get('code'),result.returncode)
 if debug is not None:assert value['native_debug']==debug,label
 if kind=='report':reports[label]=value
 rows.append({'label':label,'request':raw,'response':value})
original=json.loads((B/'original-native-controls.json').read_text(encoding='utf-8'))
for c in original:
 request=c['request'].copy()
 if request['operation']=='resume':request['save']=original_save
 call(c['label'],json.dumps(request,ensure_ascii=False),'report',c['native_debug'])
 n=reports[c['label']]['native'];op=request['operation']
 fields={'catalog':['variants','profiles','surface','readiness_scope'],'single':['variant','profile','result'],'batch':['variant','profile','results','summary'],'variant':['variant','profile','results','summary','comparison','comparison_status','improved_count'],'profile':['variant','profile','results','summary','comparison','comparison_status','improved_count'],'play':['outcome','session','state','save','save_text','snapshot'],'resume':['result','state']}[op]
 exact(parse(c['native_debug']),[n[key]for key in fields],c['label'])

single={'operation':'single','seed':'first-winter-smoke','years':5,'variant':'baseline','profile':'exile-village'}
def case(label,value,ok=True):call(label,json.dumps(value,ensure_ascii=False),'report'if ok else'refusal')
for n,ok in [(128,True),(129,False)]:case('seed UTF8 bytes '+str(n),{**single,'seed':'x'*n},ok)
for n,ok in [(64,True),(65,False)]:case('seed Unicode '+str(n),{**single,'seed':'é'*n},ok)
case('years upper',{**single,'years':20});case('years upper plus1',{**single,'years':21},False)
case('variant work upper',{'operation':'variant','seed':'max-work','years':20,'runs':64,'variant':'hard-winter','profile':'storm-cycle'})
case('batch runs plus1',{'operation':'batch','seed':'x','years':5,'runs':65,'variant':'baseline','profile':'exile-village'},False)
case('compare runs below native minimum',{'operation':'profile','seed':'x','years':5,'runs':23,'profile':'exile-village'},False)
case('unknown variant',{**single,'variant':'invented'},False);case('unknown profile',{**single,'profile':'invented'},False)
play={'operation':'play','save':None,'commands':[]}
for n,ok in [(128,True),(129,False)]:case('command count '+str(n),{**play,'commands':['look']*n},ok)
for n,ok in [(256,True),(257,False)]:case('command bytes '+str(n),{**play,'commands':['x'*n]},ok)
case('unknown native command',{**play,'commands':['nonsense']});case('guided blocked native command',{**play,'commands':['go camp']})
case('repeat native hearth',{**play,'commands':arc+['light hearth']})
case('play imported checkpoint',{'operation':'play','save':original_save,'commands':[]})
case('resume then repeat hearth',{'operation':'play','save':original_save,'commands':['light hearth']})
case('CRLF save',{'operation':'play','save':original_save.replace('\n','\r\n'),'commands':[]})
for label,save in [('bad header','bad'),('BOM save','\ufeff'+original_save),('wrong room',original_save.replace('current_room=winter-camp','current_room=missing')),('duplicate checkpoint',original_save+'\nhost_checkpoint=x'),('bad checkpoint',original_save.replace('selected_choice%3Dresume','unknown%3Dresume')),('bad checkpoint boolean',original_save.replace('manifest_ready%3Dtrue','manifest_ready%3Dmaybe')),('out-of-range checkpoint integer',original_save.replace('continuity%3D4','continuity%3D2147483648'))]:case(label,{'operation':'play','save':save,'commands':[]})
assert 'continuity%3D4'in original_save and 'selected_choice%3Dresume'in original_save, 'Mutation fixtures must match encoded native bytes'
case('unsafe checkpoint counter bounds',{'operation':'play','save':original_save.replace('continuity%3D4','continuity%3D2147483647'),'commands':['light hearth']},False)
case('unsafe checkpoint string bounds',{'operation':'play','save':original_save.replace('selected_choice%3Dresume','selected_choice%3D'+'x'*129),'commands':[]},False)
case('save bytes plus1',{'operation':'play','save':'x'*65537,'commands':[]},False)
raw=json.dumps(single);call('request exact max',raw+' '*(262144-len(raw)),'report');call('request plus1',raw+' '*(262145-len(raw)),'refusal')
for label,raw in [('bad JSON','{'),('array','[]'),('null','null'),('extra field','{"operation":"catalog","approved":true}'),('duplicate operation','{"operation":"catalog","operation":"single"}'),('fraction year','{"operation":"single","seed":"x","years":1.5,"variant":"baseline","profile":"exile-village"}'),('huge year','{"operation":"single","seed":"x","years":4294967296,"variant":"baseline","profile":"exile-village"}'),('huge runs','{"operation":"batch","seed":"x","years":5,"runs":4294967296,"variant":"baseline","profile":"exile-village"}'),('null commands','{"operation":"play","save":null,"commands":null}'),('extra authority','{"operation":"play","save":null,"commands":[],"release_ready":true}')]:call(label,raw,'refusal')
for raw in [b'\xff',b' '*(262146),b'{}'+b' '*(1048576)]:
 r=subprocess.run([str(binary.resolve())],input=raw,capture_output=True);assert r.returncode==2 and not r.stderr and json.loads(r.stdout)['kind']=='refusal'
for label in ['bad header','BOM save','wrong room','duplicate checkpoint','bad checkpoint','bad checkpoint boolean','out-of-range checkpoint integer']:
 assert 'Err'in reports[label]['native']['result'],label
assert reports['variant|exile-village|baseline']['native']['comparison_status']=='regressed'
assert reports['batch|0']['native']['results']==[]
assert reports['play|11']['native']['state']['continuity']==4
assert reports['repeat native hearth']['native']['state']['continuity']==5
assert reports['play imported checkpoint']['native']['state']==reports['play|11']['native']['state']
assert reports['resume then repeat hearth']['native']['state']['continuity']==5
assert reports['unknown native command']['native']['outcome']['Err']['variant']=='UnknownCommand'
assert reports['CRLF save']['native']==reports['play imported checkpoint']['native']
(C/'native-controls.json').write_text(json.dumps(rows,ensure_ascii=False)+'\n',encoding='utf-8',newline='\n')
record={'cases':len(rows),'original_typed_values':448,'raw_stdio_refusals':3,'original_native_tests':8,'original_muddle_revision':'cf13a86b6ee9126da37f596fce467e9c4be46d60','licensed_portable_muddle_revision':'f3ed593128bdcd242057c8e71a707945d679524e','complete_original_value_match':True,'failures':[]}
(C/'native-qualification.json').write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(record))
