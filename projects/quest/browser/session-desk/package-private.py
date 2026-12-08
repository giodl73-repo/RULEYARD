"""Package clean Git blobs/modes, retained split grants and original dependency notices."""
import hashlib,html,json,shutil,subprocess,zipfile
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1];P=R/'target/session-preview/QUEST';S=R/'target/session-release/QUEST'
def run(*args):return subprocess.check_output(list(map(str,args)),cwd=R)
def sha(b):return hashlib.sha256(b).hexdigest()
def write(p,v):p.parent.mkdir(parents=True,exist_ok=True);p.write_text(json.dumps(v,indent=2)+'\n',encoding='utf-8',newline='\n')
def copy(p,q):assert p.is_file() and not p.is_symlink();q.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(p,q)
status=run('git','status','--porcelain').strip();assert not status,('Clean committed source required',status.decode())
run('python',B/'verify-foundation.py');head=run('git','rev-parse','HEAD').decode().strip()
preview=json.loads((P/'build.json').read_text(encoding='utf-8'));assert preview['commit']==head and not preview['dirty']
core=json.loads((B/'.cache/core-qualification.json').read_text(encoding='utf-8'));assert core['original_cli_cases']==72 and core['typed_oracle_cases']==41 and core['cases']==113 and core['memory_max_bytes']==134217728 and core['admission_and_native_failure_cases']==47 and core['raw_stdin_refusals']==2
assert core['build_source_sha256']
for name,digest in core['build_source_sha256'].items():assert sha(run('git','show',head+':'+name).replace(b'\r\n',b'\n'))==digest,('Stale compiled core source',name)
browser=json.loads((B/'.cache/browser-qualification.json').read_text(encoding='utf-8'))['stats'];assert browser['expected']==21 and not any(browser.get(k,0)for k in ['unexpected','flaky','skipped'])
if S.exists():
    assert S.resolve().parent==R.resolve()/'target/session-release';shutil.rmtree(S)
S.mkdir(parents=True)
runtime=['index.html','style.css','app.js','worker.js','pkg/quest_session_desk.js','pkg/quest_session_desk_bg.wasm','pkg/package.json','synthetic-request.json','synthetic-resume-request.json']
for name in runtime:
    if not name.startswith('pkg/'):
        path='browser/session-desk/'+(name if name in ['synthetic-request.json','synthetic-resume-request.json']else'web/'+name);assert (P/name).read_bytes()==run('git','show',head+':'+path)
    copy(P/name,S/name)
assert sha((S/runtime[5]).read_bytes())==core['wasm_sha256']
(S/'LICENSE').write_bytes(run('git','show',head+':LICENSE'))
for name in ['BUILD.md','SOURCE-SCOPE.md']:(S/name).write_bytes(run('git','show',head+':browser/session-desk/'+name))
advisory=S/'upstream/native-graphics-advisory.json';advisory.parent.mkdir(parents=True,exist_ok=True);advisory.write_bytes(run('git','show',head+':browser/session-desk/upstream/native-graphics-advisory.json'))
entries=[];source=[]
for entry in run('git','ls-tree','-rz','--full-tree',head).split(b'\0'):
    if not entry:continue
    info,name=entry.split(b'\t');mode,kind,oid=info.decode().split();assert kind=='blob' and mode in ['100644','100755'];entries.append((mode,oid,name.decode()))
batch=subprocess.run(['git','cat-file','--batch'],input=('\n'.join(x[1] for x in entries)+'\n').encode(),cwd=R,capture_output=True,check=True).stdout;offset=0
(S/'source').mkdir()
with zipfile.ZipFile(S/'source/QUEST-source.zip','w',compression=zipfile.ZIP_DEFLATED,compresslevel=9) as archive:
    archive.comment=head.encode()
    def member(name,data,mode='100644'):
        info=zipfile.ZipInfo('QUEST-source/'+name,(1980,1,1,0,0,0));info.compress_type=zipfile.ZIP_DEFLATED;info.external_attr=int(mode,8)<<16;archive.writestr(info,data)
    for mode,oid,name in entries:
        end=batch.index(b'\n',offset);header=batch[offset:end].split();size=int(header[2]);assert header[0].decode()==oid
        data=batch[end+1:end+1+size];offset=end+size+2;member(name,data,mode);source.append({'path':name,'mode':mode,'bytes':len(data),'sha256':sha(data)})
    assert offset==len(batch)
    member('.source-record.json',(json.dumps({'commit':head,'files':source},indent=2)+'\n').encode())
write(S/'source-files.json',source)
metadata=json.loads(run('cargo','+1.95.0','metadata','--manifest-path',B/'Cargo.toml','--locked','--format-version','1','--filter-platform','wasm32-unknown-unknown'))
native=json.loads(run('cargo','+1.95.0','metadata','--manifest-path',R/'Cargo.toml','--locked','--format-version','1'))
packages=[]
for package in sorted(metadata['packages'],key=lambda p:(p['name'],p['version'])):
    folder=Path(package['manifest_path']).parent;records=[];first_party=not package.get('source')
    if first_party:
        path=folder/'Cargo.toml';dest=S/'licenses/declarations'/(package['name']+'-Cargo.toml');dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(run('git','show',head+':'+path.relative_to(R).as_posix()));records.append({'path':dest.relative_to(S).as_posix(),'sha256':sha(dest.read_bytes()),'kind':'exact first-party Cargo software-license declaration; embedded content scope remains in LICENSE/SOURCE-SCOPE'})
    elif package['source'].startswith('git+'):
        repo=Path(subprocess.check_output(['git','rev-parse','--show-toplevel'],cwd=folder).decode().strip());rev=package['source'].split('#')[-1]
        tree=subprocess.check_output(['git','ls-tree','--name-only',rev],cwd=repo).decode().splitlines()
        names=[n for n in tree if n.upper().startswith(('LICENSE','LICENCE','NOTICE','COPYRIGHT','COPYING'))]
        assert names,('No original notice for a distributed runtime/build dependency',package['name'],package['source'])
        for name in names:
            data=subprocess.check_output(['git','show',rev+':'+name],cwd=repo);dest=S/'licenses/dependencies'/(package['name']+'-'+package['version'])/name;dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(data);records.append({'path':dest.relative_to(S).as_posix(),'sha256':sha(data),'kind':'exact upstream repository notice at immutable dependency revision','upstream_commit':rev,'upstream_path':name})
    else:
        notices=[p for p in folder.iterdir()if p.is_file()and p.name.upper().startswith(('LICENSE','NOTICE','COPYRIGHT','UNLICENSE','COPYING'))]
        if package.get('license_file'):notices.append(folder/package['license_file'])
        assert notices,('Missing registry dependency notices',package['name'])
        for i,path in enumerate(sorted(set(notices))):
            dest=S/'licenses/dependencies'/(package['name']+'-'+package['version'])/(str(i)+'-'+path.name);copy(path,dest);records.append({'path':dest.relative_to(S).as_posix(),'sha256':sha(dest.read_bytes()),'kind':'original registry dependency notice'})
    packages.append({'name':package['name'],'version':package['version'],'source':package.get('source')or'QUEST tracked first-party source','license_metadata':package['license'],'first_party':first_party,'manifest':Path(package['manifest_path']).relative_to(R).as_posix()if first_party else None,'notices':records,'scope':'portable target runtime/build closure; software declarations do not reclassify embedded content'})
# Native/oracle dependencies are source references for baseline verification;
# those binaries and third-party source packages are not distributed here.
references=[]
assert not {'macroquad','miniquad','muddle-macroquad','muddle-window'}&{p['name']for p in metadata['packages']}
def identity(p):
    source=p.get('source')or''
    return (p['name'],p['version'],source.split('?')[0].split('#')[0],source.split('#')[-1]if source.startswith('git+')else source)
runtime_ids={identity(p)for p in metadata['packages']}
for package in sorted({p['id']:p for p in native['packages']}.values(),key=lambda p:(p['name'],p['version'],str(p.get('source')))):
    if identity(package)in runtime_ids or not package.get('source'):continue
    references.append({'name':package['name'],'version':package['version'],'source':package['source'],'license_metadata':package['license'],'scope':'original native/oracle dependency reference outside the portable closure; no distributed native binary or third-party source, no inferred license grant'})
write(S/'native-reference-dependencies.json',{'boundary':'Actual portable runtime/build notices are in dependencies.json. Original native MUDDLE cf13a86 has no root LICENSE at that revision; no retroactive permission or native binary redistribution grant is inferred. Native GUI/MUDDLE references and original manifests/locks remain in the mixed-scope source ZIP; their binaries and upstream source are not bundled. Macroquad remains outside the portable closure; no native security clearance is claimed.','references':references})
write(S/'dependencies.json',packages)
rust=Path(run('rustc','+1.95.0','--print','sysroot').decode().strip())/'share/doc/rust';copy(rust/'COPYRIGHT-library.html',S/'rust/COPYRIGHT-library.html');notices=[]
for path in sorted((rust/'licenses').rglob('*')):
    if path.is_file():dest=S/'rust/licenses'/path.relative_to(rust/'licenses');copy(path,dest);notices.append({'path':dest.relative_to(S).as_posix(),'sha256':sha(dest.read_bytes())})
assert notices;write(S/'rust/provenance.json',{'rustc':run('rustc','+1.95.0','-vV').decode().strip(),'copyright_sha256':sha((S/'rust/COPYRIGHT-library.html').read_bytes()),'notices':notices})
legal=['<h1>QUEST licenses and notices</h1><p>Private source and artifacts. The original split license notice and prior grants are retained unchanged: software and ordinary software documentation use MIT; original non-software content uses CC BY-NC 4.0. Embedded QUEST story/content and third-party material keep their original scopes. Runtime/build notices cover the licensed portable dependency closure; native/oracle-only references and the historical missing-notice boundary are inventoried separately. No blanket reclassification or retroactive grant is inferred. Dependencies and the Rust runtime retain their own notices. See SOURCE-SCOPE for access and authority.</p><p><a href="LICENSE">Original split license notice</a> · <a href="SOURCE-SCOPE.md">Source/access scope</a> · <a href="source-files.json">Exact source inventory</a> · <a href="dependencies.json">Cargo declarations</a> · <a href="rust/COPYRIGHT-library.html">Rust runtime notices</a> · <a href="rust/provenance.json">Runtime provenance</a></p>']
for p in packages:
    legal.append('<h2>'+html.escape(p['name']+' '+p['version'])+'</h2><p>'+html.escape(p['license_metadata'] or 'See notices')+'</p>')
    for n in p['notices']:legal.append('<p><a href="'+html.escape(n['path'])+'">'+html.escape(n['kind'])+'</a></p>')
legal.append('<p><a href="native-reference-dependencies.json">Native-only source references</a> · <a href="upstream/native-graphics-advisory.json">Native graphics advisory boundary</a></p>')
(S/'licenses.html').write_text('<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>QUEST licenses and notices</title><body>'+''.join(legal)+'</body></html>',encoding='utf-8')
write(S/'build.json',{'schema':'quest.session-desk.v1','commit':head,'dirty':False,'development':False,'repository':'https://github.com/giodl73-repo/QUEST','full_git_archive':'https://github.com/giodl73-repo/QUEST/archive/'+head+'.zip','source_files':len(source),'source_zip_sha256':sha((S/'source/QUEST-source.zip').read_bytes()),'wasm_sha256':core['wasm_sha256'],'rustc':run('rustc','+1.95.0','-vV').decode().strip(),'wasm_bindgen':'0.2.127','original_native_tests':13,'original_cli_cases':72,'typed_oracle_cases':41,'native_wasm_cases':113,'admission_cases':47,'raw_stdin_refusals':2,'browser_cases':21,'runtime_files':runtime,'dependency_groups':len(packages),'native_reference_groups':len(references),'rust_notice_files':len(notices),'memory_max_bytes':134217728,'core':core,'access':'Authenticated private Actions download; loopback serving only; no public deployment','scope':'Original QUEST session commands, sequential seeded dice and synthetic AI-DM host on editable supplied packets. Complete outputs, file proposals/deletions and native saves; no campaign canon, prep review, observed playtest, closeout, rubric ratification or shared SDK claim.'})
files=[{'path':p.relative_to(S).as_posix(),'bytes':p.stat().st_size,'sha256':sha(p.read_bytes())} for p in sorted(S.rglob('*')) if p.is_file()]
runtime_bytes=sum((S/p).stat().st_size for p in runtime);total=sum(p['bytes']for p in files)
assert runtime_bytes<=1048576 and (S/'source/QUEST-source.zip').stat().st_size<=33554432 and total<=67108864
write(S/'inventory.json',{'commit':head,'runtime_bytes':runtime_bytes,'bytes_excluding_inventory':total,'files':files})
print(json.dumps({'commit':head,'source_files':len(source),'files':len(files)+1,'runtime_bytes':runtime_bytes,'bytes':total,'dependencies':len(packages),'rust_notices':len(notices)}))
