"""Reconstruct exact pre-extraction native files outside Git; run real native oracles.

Uses original locked dependencies. No packet adapter or WASM crate is built here.
The shipped Windows reference stays frozen; Linux captures independent raw controls.
"""
from pathlib import Path
import hashlib,json,os,re,shutil,subprocess,tempfile
B=Path(__file__).resolve().parent;W=B.parents[1];C=B/'.cache';C.mkdir(exist_ok=True)
foundation=json.loads((B/'foundation.json').read_text(encoding='utf-8'))
seams=json.loads((B/'native-io-seam.json').read_text(encoding='utf-8'))['substitutions']
folder=Path(tempfile.mkdtemp(prefix='quest-original-')).resolve()
assert folder.parent==Path(tempfile.gettempdir()).resolve() and folder.name.startswith('quest-original-')
assert not any((folder/name).exists()for name in ['.git','.cargo'])
env=os.environ.copy();env['CARGO_NET_GIT_FETCH_WITH_CLI']='true';env['CARGO_PROFILE_QUEST_ORIGINAL_INHERITS']='dev'
env.setdefault('CARGO_TARGET_DIR',str(W/'target/cargo'));target=Path(env['CARGO_TARGET_DIR']).resolve()
def run(args,log,cwd=folder):
    p=subprocess.run(list(map(str,args)),cwd=cwd,env=env,capture_output=True)
    (C/log).write_bytes(p.stdout+p.stderr)
    assert p.returncode==0,(log,(p.stdout+p.stderr).decode(errors='replace')[-1500:])
    return p.stdout
rows=[]
try:
    for name,record in foundation['original_files'].items():
        if not(name in ['Cargo.toml','Cargo.lock','LICENSE']or name.startswith('src/')and name.endswith('.rs')or name.startswith('tests/fixtures/')):continue
        data=(W/name).read_bytes()
        if name in seams:
            text=data.decode('utf-8').replace('\r\n','\n')
            for before,after in reversed(seams[name]):assert after in text;text=text.replace(after,before)
            data=text.encode('utf-8')
        if hashlib.sha256(data).hexdigest()!=record['sha256']:data=data.replace(b'\r\n',b'\n')
        assert hashlib.sha256(data).hexdigest()==record['sha256'],name
        p=folder/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data);rows.append(name)
    (folder/'examples').mkdir()
    shutil.copy2(W/'examples/session-desk-oracle.rs',folder/'examples/session-desk-oracle.rs')
    run(['cargo','+1.95.0','test','--locked','--profile','quest-original'],'original-tests.log')
    text=(C/'original-tests.log').read_text(encoding='utf-8');tests=sum(map(int,re.findall(r'test result: ok\. (\d+) passed;',text)));assert tests==13
    run(['cargo','+1.95.0','build','--locked','--profile','quest-original','--bin','quest','--example','session-desk-oracle'],'original-build.log')
    suffix='.exe'if os.name=='nt'else''
    exe=C/('original-quest'+suffix);shutil.copy2(target/'quest-original'/('quest'+suffix),exe)
    reference=C/'original-platform-controls.json';reference.unlink(missing_ok=True)
    args=['python',B/'qualify-native.py','--exe',exe,'--reference',reference]
    run([*args,'--capture'],'original-reference-capture.log',W)
    run(args,'original-reference-second-pass.log',W)
    if os.name=='nt':assert json.loads(reference.read_text(encoding='utf-8'))==json.loads((B/'original-native-controls.json').read_text(encoding='utf-8')),'Frozen Windows reference changed'
    raw=run([target/'quest-original/examples'/('session-desk-oracle'+suffix)],'typed-oracle.log')
    typed=json.loads(raw);assert len(typed)>=41;(C/'typed-oracle.json').write_bytes(raw)
    result={'original_reconstructed_files':len(rows),'original_file_names':rows,'native_tests':tests,'original_cli_cases':72,'original_cli_passes':2,'typed_oracle_cases':len(typed),'platform':os.name,'locked_original_dependencies':True,'outside_git_and_project_overrides':True,'scope':'Native reference only; no adapter or WASM policy linked'}
    (C/'original-reconstruction.json').write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(result))
finally:
    assert folder.parent==Path(tempfile.gettempdir()).resolve() and folder.name.startswith('quest-original-') and not folder.is_symlink()
    shutil.rmtree(folder)
