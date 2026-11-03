"""Build an explicitly labelled local preview, including exact original source routes."""
import json,shutil,subprocess
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1];S=R/'target/settlement-preview/BANISH';record=R/'.source-record.json';gitless=record.exists()
if gitless:head=json.loads(record.read_text(encoding='utf-8'))['commit'];dirty=False
else:head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=R).decode().strip();dirty=bool(subprocess.check_output(['git','status','--porcelain'],cwd=R))
def source(path):return (R/path).read_bytes()if gitless else subprocess.check_output(['git','show',head+':'+path],cwd=R)
if S.exists():assert S.resolve().parent==R.resolve()/'target/settlement-preview';shutil.rmtree(S)
S.mkdir(parents=True)
for path in (B/'web').iterdir():(S/path.name).write_bytes(path.read_bytes()if dirty or gitless else source(path.relative_to(R).as_posix()))
shutil.copytree(B/'.cache/web',S/'pkg')
for name,path in [('LICENSE','LICENSE'),('BUILD.md','browser/settlement-workbench/BUILD.md'),('SOURCE-SCOPE.md','browser/settlement-workbench/SOURCE-SCOPE.md')]:(S/name).write_bytes((R/path).read_bytes()if dirty or gitless else source(path))
for path in ['PRODUCT_PLAN.md','docs/world-builder-rubric.md']:
 dest=S/'source'/path;dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(source(path))
core=json.loads((B/'.cache/core-qualification.json').read_text(encoding='utf-8'));(S/'build.json').write_text(json.dumps({'commit':head,'dirty':dirty,'status':'Development preview; full source/notices/replay/private delivery pending','core':core},indent=2)+'\n',encoding='utf-8',newline='\n')
(S/'source.zip').write_text('Development preview. Complete committed source requires package-private.py.\n',encoding='utf-8');(S/'licenses.html').write_text('<!doctype html><meta charset="utf-8"><title>Development notices</title><p>Preview only. Complete source-specific notices require packaging. <a href="LICENSE">Original split license</a> · <a href="SOURCE-SCOPE.md">Scope</a></p>',encoding='utf-8');print(S)
