"""Run the real CLI over isolated supplied files; compare every output and mutation.

The reference is captured from the original executable before IO extraction.
This is a native extraction check, not WASM/browser/delivery qualification.
"""
from pathlib import Path
import argparse, json, os, subprocess, tempfile

B = Path(__file__).resolve().parent
p = argparse.ArgumentParser()
p.add_argument('--exe', required=True)
p.add_argument('--capture', action='store_true')
p.add_argument('--reference',type=Path)
a = p.parse_args()
exe = Path(a.exe).resolve()
requests = json.loads((B/'original-control-requests.json').read_text(encoding='utf-8'))
outcomes = []
for case in requests:
    with tempfile.TemporaryDirectory(prefix='quest-native-') as folder:
        root = Path(folder)
        for name, text in case['files'].items():
            target = root/name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(text.encode('utf-8'))
        env = os.environ.copy()
        env['MARATHON_STATE_DIR'] = 'state'
        result = subprocess.run([str(exe), *case['args']], cwd=root, env=env,
                                input=case.get('stdin','').encode('utf-8'),
                                capture_output=True, timeout=10)
        files = {f.relative_to(root).as_posix(): f.read_bytes().decode('utf-8')
                 for f in sorted(root.rglob('*')) if f.is_file()}
        outcomes.append({'name':case['name'], 'exit_code':result.returncode,
                         'stdout':result.stdout.decode('utf-8'),
                         'stderr':result.stderr.decode('utf-8'), 'files':files})
reference = a.reference or B/'original-native-controls.json'
if a.capture:
    if reference.exists():
        raise SystemExit('Refusing to replace a frozen original CLI reference')
    reference.write_text(json.dumps(outcomes,ensure_ascii=False,indent=2)+'\n',
                         encoding='utf-8',newline='\n')
else:
    expected = json.loads(reference.read_text(encoding='utf-8'))
    assert len(expected)==len(outcomes)
    differences = [x['name'] for x,y in zip(outcomes,expected) if x!=y]
    assert not differences, differences
print(json.dumps({'native_cli_cases':len(outcomes),'reference_captured':a.capture,
                  'stdout_stderr_exit_and_all_files_exact':not a.capture,
                  'scope':'native IO extraction only; WASM/UI/delivery not yet qualified'}))
