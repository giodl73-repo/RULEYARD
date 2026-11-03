"""Reconstruct and twice exercise original native code, without the JSON/WASM adapter."""
from pathlib import Path
import hashlib,json,os,subprocess,tempfile
B=Path(__file__).resolve().parent;R=B.parents[1];C=B/'.cache';C.mkdir(exist_ok=True)
foundation=json.loads((B/'native-foundation.json').read_text(encoding='utf-8'));seam=json.loads((B/'native-io-seam.json').read_text(encoding='utf-8'));requests=json.loads((B/'original-control-requests.json').read_text(encoding='utf-8'))
env=os.environ.copy();env.setdefault('CARGO_TARGET_DIR',str(R/'target/cargo'));env['CARGO_PROFILE_AMAZE_ORIGINAL_INHERITS']='dev';env['CARGO_NET_GIT_FETCH_WITH_CLI']='true'
def sha(data):return hashlib.sha256(data).hexdigest()
with tempfile.TemporaryDirectory(prefix='amaze original native ')as tmp:
 root=Path(tmp).resolve();source=root/'original';source.mkdir();rows=[]
 for row in foundation['files']:
  old=row['path']
  if not old.startswith('tools/amaze-harness/'):continue
  current=foundation['relocations'].get(old,old);data=(R/current).read_bytes().replace(b'\r\n',b'\n');rel=old.removeprefix('tools/amaze-harness/src/')
  if rel in seam['files']:
   text=data.decode('utf-8');assert sha(data)==seam['files'][rel]['normalized_after_sha256']
   for before,after in reversed(seam['files'][rel]['substitutions']):assert text.count(after)==1,(old,after);text=text.replace(after,before,1)
   data=text.encode('utf-8')
  assert sha(data)==row['sha256'],old
  dest=source/old;dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(data);rows.append({'path':old,'sha256':sha(data)})
 assert not list(source.rglob('.git')) and not list(source.rglob('.cargo'))
 result=subprocess.run(['cargo','+1.95.0','build','--locked','--manifest-path',str(source/'tools/amaze-harness/Cargo.toml'),'--bin','amaze','--profile','amaze-original'],cwd=source,env=env,capture_output=True);(C/'original-build.log').write_bytes(result.stdout+result.stderr);assert result.returncode==0,('See original-build.log',result.stderr.decode(errors='replace')[-1800:])
 exe=Path(env['CARGO_TARGET_DIR'])/'amaze-original'/('amaze.exe'if os.name=='nt'else'amaze');assert exe.is_file()
 def execute(case):
  with tempfile.TemporaryDirectory(prefix='packet ',dir=root)as packet:
   packet=Path(packet)
   for name,text in case['request']['files'].items():
    assert not Path(name).is_absolute()and'..'not in Path(name).parts
    dest=packet/name;dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(text.encode('utf-8'))
   p=subprocess.run([str(exe),*case['request']['args']],cwd=packet,capture_output=True)
   proposed={p.relative_to(packet).as_posix():p.read_text(encoding='utf-8')for p in sorted(packet.rglob('*'))if p.is_file()and p.read_bytes()!=case['request']['files'].get(p.relative_to(packet).as_posix(),'').encode('utf-8')}
   return {'name':case['name'],'exit_code':p.returncode,'stdout':p.stdout.decode('utf-8'),'stderr':p.stderr.decode('utf-8'),'proposed_files':proposed}
 first=[execute(case)for case in requests];second=[execute(case)for case in requests];assert first==second,'Original command outcomes are not repeatable; inspect before freezing'
 frozen=B/'original-native-controls.json'
 if frozen.exists():
  prior=json.loads(frozen.read_text(encoding='utf-8'));assert prior['original_source_files']==rows
  def portable_paths(controls):
   result=json.loads(json.dumps(controls))
   for control in result:
    for channel in ['stdout','stderr']:
     lines=[]
     for line in control[channel].splitlines(keepends=True):
      if line.startswith('| rooms\\synthetic |')or line.startswith('| Room | rooms\\synthetic |')or line.startswith('- rooms\\synthetic: '):line=line.replace('rooms\\synthetic','rooms/synthetic',1)
      lines.append(line)
     control[channel]=''.join(lines)
   return result
  assert portable_paths(prior['controls'])==portable_paths(first),'Original outcomes differ from retained native controls beyond declared platform pathname display'
 record={'baseline':foundation['baseline'],'platform':os.name,'original_source_files':rows,'original_executable_sha256':sha(exe.read_bytes()),'rustc':subprocess.check_output(['rustc','+1.95.0','-vV']).decode(),'independent_of_portable_adapter':True,'runs_per_control':2,'controls':first}
 output=C/'original-native-controls.json';output.write_text(json.dumps(record,indent=2,ensure_ascii=False)+'\n',encoding='utf-8',newline='\n')
 print(json.dumps({'controls':len(first),'original_source_files':len(rows),'twice_identical':True,'sha256':sha(output.read_bytes())}))
