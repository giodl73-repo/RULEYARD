"""Build a clearly labelled local preview from current UI and qualified WASM bytes."""
from pathlib import Path
import hashlib,json,shutil,subprocess
B=Path(__file__).resolve().parent;R=B.parents[1];S=R/'target/room-preview/AMAZE';C=B/'.cache'
assert (C/'web/amaze_workbench_bg.wasm').is_file()
if S.exists():assert S.resolve().parent==R.resolve()/'target/room-preview';shutil.rmtree(S)
S.mkdir(parents=True)
for p in (B/'web').iterdir():assert p.is_file()and not p.is_symlink();shutil.copyfile(p,S/p.name)
shutil.copytree(C/'web',S/'pkg')
for name in ['BUILD.md','SOURCE-SCOPE.md','synthetic-packet.json']:shutil.copyfile(B/name,S/name)
record=R/'.source-record.json'
if record.exists():
 source=json.loads(record.read_text(encoding='utf-8'));head=source['commit'];dirty=False;license=(R/'LICENSE').read_bytes()
else:
 head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=R).decode().strip();dirty=bool(subprocess.check_output(['git','status','--porcelain'],cwd=R));license=subprocess.check_output(['git','show',head+':LICENSE'],cwd=R)
(S/'LICENSE').write_bytes(license)
q=json.loads((C/'core-qualification.json').read_text(encoding='utf-8'));wasm=(S/'pkg/amaze_workbench_bg.wasm').read_bytes();assert hashlib.sha256(wasm).hexdigest()==q['wasm_sha256']
(S/'build.json').write_text(json.dumps({'commit':head,'dirty':dirty,'development':True,'wasm_sha256':q['wasm_sha256'],'core':q},indent=2)+'\n',encoding='utf-8',newline='\n')
(S/'licenses.html').write_text('<!doctype html><meta charset="utf-8"><title>Development preview notices</title><p>Development preview: complete dependency/runtime notices and source/package qualification remain pending. <a href="LICENSE">Original split license</a> · <a href="SOURCE-SCOPE.md">Source and access scope</a> · <a href="BUILD.md">Build</a></p>',encoding='utf-8',newline='\n')
print(S)
