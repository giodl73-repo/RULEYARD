"""Replay every delivered source byte outside Git, with fresh native tests and browser tasks."""
from pathlib import Path
import argparse,hashlib,json,os,re,subprocess,tempfile,zipfile
B=Path(__file__).resolve().parent;R=B.parents[1];C=B/'.cache';p=argparse.ArgumentParser();p.add_argument('--bindgen',required=True,type=Path);a=p.parse_args();bindgen=a.bindgen.resolve()
env=os.environ.copy();env.setdefault('CARGO_TARGET_DIR',str(R/'target/cargo'));env['CARGO_NET_GIT_FETCH_WITH_CLI']='true';env['CARGO_PROFILE_QUEST_REPLAY_INHERITS']='dev';env.pop('QUEST_URL',None);env.pop('QUEST_SITE_DIR',None)
expected=json.loads((C/'native-packet-controls.json').read_text(encoding='utf-8'))
with tempfile.TemporaryDirectory(prefix='quest delivered source ')as tmp:
 temp=Path(tmp).resolve();assert temp.parent==Path(tempfile.gettempdir()).resolve()
 with zipfile.ZipFile(R/'target/session-release/QUEST/source/QUEST-source.zip')as archive:
  for entry in archive.infolist():assert not Path(entry.filename).is_absolute()and'..'not in Path(entry.filename).parts and'\\'not in entry.filename
  archive.extractall(temp)
  if os.name!='nt':
   for entry in archive.infolist():os.chmod(temp/entry.filename,(entry.external_attr>>16)&0o777)
 root=temp/'QUEST-source';record=json.loads((root/'.source-record.json').read_text(encoding='utf-8'));assert subprocess.run(['git','rev-parse','--show-toplevel'],cwd=root,capture_output=True).returncode!=0 and not list(root.rglob('.git'))
 assert {f.relative_to(root).as_posix()for f in root.rglob('*')if f.is_file()}=={r['path']for r in record['files']}|{'.source-record.json'}
 for row in record['files']:
  path=root/row['path'];assert hashlib.sha256(path.read_bytes()).hexdigest()==row['sha256']
  if os.name!='nt':assert path.stat().st_mode&0o777==int(row['mode'],8)&0o777
 for path in root.rglob('*.rs'):path.touch()
 def run(args,cwd=root,log='source-build.log'):
  result=subprocess.run(list(map(str,args)),cwd=cwd,env=env,capture_output=True);(C/log).write_bytes(result.stdout+result.stderr);assert result.returncode==0,('See '+str(C/log),(result.stdout+result.stderr).decode(errors='replace')[-2000:]);return result.stdout.decode('utf-8')
 wb=root/'browser/session-desk'
 run(['python',wb/'build-core.py','--bindgen',bindgen])
 assert json.loads((wb/'.cache/native-packet-controls.json').read_text(encoding='utf-8'))==expected
 wasm=json.loads((wb/'.cache/wasm-qualification.json').read_text(encoding='utf-8'));assert wasm['cases']==113 and wasm['admission_and_native_failure_cases']==47 and not wasm['failures']
 admission=json.loads((wb/'.cache/admission-qualification.json').read_text(encoding='utf-8'));assert admission['admission_and_native_failure_cases']==47 and len(admission['raw_stdin_refusals'])==2 and admission['actual_host_canary_not_read']
 run(['python',wb/'build-preview.py'],log='source-preview.log')
 run(['cargo','+1.95.0','test','--locked','--manifest-path',root/'Cargo.toml','--profile','quest-replay'],log='source-native.log')
 native=(C/'source-native.log').read_text(encoding='utf-8');assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed;',native)))==13
 run(['npm.cmd'if os.name=='nt'else'npm','ci','--ignore-scripts'],cwd=wb,log='source-npm.log')
 result=json.loads(run(['node','node_modules/@playwright/test/cli.js','test','--reporter=json'],cwd=wb,log='source-browser.log'));stats=result['stats'];assert stats['expected']==21 and not any(stats.get(k,0)for k in ['unexpected','flaky','skipped'])
 (C/'source-replay.json').write_text(json.dumps({'commit':record['commit'],'source_files':len(record['files']),'native_tests':13,'original_cli_cases':72,'typed_oracle_cases':41,'native_wasm_cases':113,'admission_cases':47,'raw_stdin_refusals':2,'browser_checks':21,'cargo_profile':'quest-replay','temporary_root_outside_git':str(root),'binary_identity_claim':False},indent=2)+'\n',encoding='utf-8',newline='\n');print('Complete source replay outside Git passed')
