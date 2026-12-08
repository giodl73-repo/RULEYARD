"""Replay all delivered source outside Git using a distinct fresh native profile."""
import argparse,hashlib,json,os,re,subprocess,tempfile,zipfile
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1];C=B/'.cache';p=argparse.ArgumentParser();p.add_argument('--bindgen',required=True,type=Path);a=p.parse_args()
env=os.environ.copy();env.setdefault('CARGO_TARGET_DIR',str(R/'target/cargo'));env.pop('BANISH_URL',None);env.pop('BANISH_SITE_DIR',None)
expected=json.loads((C/'native-controls.json').read_text(encoding='utf-8'))
with tempfile.TemporaryDirectory(prefix='banish delivered source ') as temp:
    temp=Path(temp).resolve();assert temp.parent==Path(tempfile.gettempdir()).resolve()
    with zipfile.ZipFile(R/'target/settlement-release/BANISH/source.zip') as archive:
        for member in archive.infolist():assert not Path(member.filename).is_absolute() and '..' not in Path(member.filename).parts and '\\' not in member.filename
        archive.extractall(temp)
        if os.name!='nt':
            for member in archive.infolist():os.chmod(temp/member.filename,(member.external_attr>>16)&0o777)
    root=temp/'BANISH-source';record=json.loads((root/'.source-record.json').read_text(encoding='utf-8'))
    assert subprocess.run(['git','rev-parse','--show-toplevel'],cwd=root,capture_output=True).returncode!=0 and not list(root.rglob('.git'))
    assert {p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file()}=={x['path']for x in record['files']}|{'.source-record.json'}
    for row in record['files']:
        path=root/row['path'];assert hashlib.sha256(path.read_bytes()).hexdigest()==row['sha256']
        if os.name!='nt':assert path.stat().st_mode&0o777==int(row['mode'],8)&0o777
    for path in root.rglob('*.rs'):path.touch()
    def run(argv,cwd=root,log='source-build.log'):
        result=subprocess.run(list(map(str,argv)),cwd=cwd,env=env,capture_output=True);(C/log).write_bytes(result.stdout+result.stderr);assert result.returncode==0,('See '+str(C/log),(result.stdout+result.stderr).decode(errors='replace')[-12000:]);return result.stdout.decode(errors='replace')
    wb=root/'browser/settlement-workbench'
    run(['python',wb/'build-core.py','--bindgen',a.bindgen.resolve(),'--native-profile','banish-replay'])
    run(['python',wb/'build-preview.py'],log='source-preview.log')
    assert json.loads((wb/'.cache/native-controls.json').read_text(encoding='utf-8'))==expected
    assert json.loads((wb/'.cache/native-qualification.json').read_text(encoding='utf-8'))['raw_stdio_refusals']==3
    assert json.loads((wb/'.cache/wasm-qualification.json').read_text(encoding='utf-8'))=={'cases':491,'failures':[]}
    native=(wb/'.cache/native-tests.log').read_text(encoding='utf-8');assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed;',native)))==8
    (C/'source-native.log').write_text(native,encoding='utf-8',newline='\n')
    run(['npm.cmd' if os.name=='nt' else 'npm','ci','--ignore-scripts'],cwd=wb,log='source-npm.log')
    result=json.loads(run(['node','node_modules/@playwright/test/cli.js','test','--reporter=json'],cwd=wb,log='source-browser.log'));stats=result['stats'];assert stats['expected']==22 and not any(stats.get(k,0)for k in ['unexpected','flaky','skipped']),stats
    (C/'source-replay.json').write_text(json.dumps({'commit':record['commit'],'source_files':len(record['files']),'native_tests':8,'licensed_host_tests':6,'raw_stdio_refusals':3,'original_typed_values':448,'complete_native_wasm_outcomes':491,'browser_checks':22,'cargo_profile':'banish-replay','temporary_root_outside_git':str(root),'binary_identity_claim':False},indent=2)+'\n',encoding='utf-8',newline='\n')
    print('Outside-Git complete source replay passed')
