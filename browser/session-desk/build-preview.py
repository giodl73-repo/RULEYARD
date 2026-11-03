"""Build a labelled local UI preview; final source/package qualification is separate."""
from pathlib import Path
import hashlib,json,shutil,subprocess
B=Path(__file__).resolve().parent;W=B.parents[1];S=W/'target/session-preview/QUEST';C=B/'.cache'
assert (C/'web/quest_session_desk_bg.wasm').is_file()
if S.exists():
    assert S.resolve().parent==W.resolve()/'target/session-preview'and not S.is_symlink();shutil.rmtree(S)
S.mkdir(parents=True)
for p in (B/'web').iterdir():assert p.is_file()and not p.is_symlink();shutil.copyfile(p,S/p.name)
shutil.copytree(C/'web',S/'pkg')
for name in ['BUILD.md','SOURCE-SCOPE.md','synthetic-request.json','synthetic-resume-request.json']:shutil.copyfile(B/name,S/name)
record=W/'.source-record.json'
if record.exists():
    source=json.loads(record.read_text(encoding='utf-8'));head=source['commit'];dirty=False;license=(W/'LICENSE').read_bytes()
else:
    head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=W).decode().strip();dirty=bool(subprocess.check_output(['git','status','--porcelain'],cwd=W));license=subprocess.check_output(['git','show',head+':LICENSE'],cwd=W)
(S/'LICENSE').write_bytes(license)
q=json.loads((C/'core-qualification.json').read_text(encoding='utf-8'));wasm=(S/'pkg/quest_session_desk_bg.wasm').read_bytes();assert hashlib.sha256(wasm).hexdigest()==q['wasm_sha256']
(S/'build.json').write_text(json.dumps({'commit':head,'dirty':dirty,'development':True,'wasm_sha256':q['wasm_sha256'],'core':q},indent=2)+'\n',encoding='utf-8',newline='\n')
(S/'licenses.html').write_text('<!doctype html><meta charset="utf-8"><title>Development preview notices</title><p>Development preview: complete source/package and dependency/runtime notice qualification remain pending. <a href="LICENSE">Original split license</a> · <a href="SOURCE-SCOPE.md">Source and access scope</a> · <a href="BUILD.md">Build</a></p>',encoding='utf-8',newline='\n');print(S)
