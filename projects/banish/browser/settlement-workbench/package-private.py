"""Package clean Git blobs/modes, retained split grants and original dependency notices."""
import hashlib,html,json,shutil,subprocess,zipfile
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1];P=R/'target/settlement-preview/BANISH';S=R/'target/settlement-release/BANISH'
def run(*args):return subprocess.check_output(list(map(str,args)),cwd=R)
def sha(b):return hashlib.sha256(b).hexdigest()
def write(p,v):p.parent.mkdir(parents=True,exist_ok=True);p.write_text(json.dumps(v,indent=2)+'\n',encoding='utf-8',newline='\n')
def copy(p,q):assert p.is_file() and not p.is_symlink();q.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(p,q)
status=run('git','status','--porcelain').strip();assert not status,('Clean committed source required',status.decode())
run('python',B/'verify-foundation.py');head=run('git','rev-parse','HEAD').decode().strip()
preview=json.loads((P/'build.json').read_text(encoding='utf-8'));assert preview['commit']==head and not preview['dirty']
core=json.loads((B/'.cache/core-qualification.json').read_text(encoding='utf-8'));assert core['cases']==491 and core['memory_max_bytes']==67108864 and core['raw_stdio_refusals']==3
if S.exists():
    assert S.resolve().parent==R.resolve()/'target/settlement-release';shutil.rmtree(S)
S.mkdir(parents=True)
runtime=['index.html','style.css','app.js','worker.js','pkg/banish_workbench.js','pkg/banish_workbench_bg.wasm','pkg/package.json']
for name in runtime:
    if not name.startswith('pkg/'):assert (P/name).read_bytes()==run('git','show',head+':browser/settlement-workbench/web/'+name)
    copy(P/name,S/name)
assert sha((S/runtime[5]).read_bytes())==core['wasm_sha256']
shutil.copytree(P/'source',S/'source')
for path in ['PRODUCT_PLAN.md','docs/world-builder-rubric.md']:assert (S/'source'/path).read_bytes()==run('git','show',head+':'+path)
(S/'LICENSE').write_bytes(run('git','show',head+':LICENSE'))
for name in ['BUILD.md','SOURCE-SCOPE.md']:(S/name).write_bytes(run('git','show',head+':browser/settlement-workbench/'+name))
entries=[];source=[]
for entry in run('git','ls-tree','-rz','--full-tree',head).split(b'\0'):
    if not entry:continue
    info,name=entry.split(b'\t');mode,kind,oid=info.decode().split();assert kind=='blob' and mode in ['100644','100755'];entries.append((mode,oid,name.decode()))
batch=subprocess.run(['git','cat-file','--batch'],input=('\n'.join(x[1] for x in entries)+'\n').encode(),cwd=R,capture_output=True,check=True).stdout;offset=0
with zipfile.ZipFile(S/'source.zip','w',compression=zipfile.ZIP_DEFLATED,compresslevel=9) as archive:
    archive.comment=head.encode()
    def member(name,data,mode='100644'):
        info=zipfile.ZipInfo('BANISH-source/'+name,(1980,1,1,0,0,0));info.compress_type=zipfile.ZIP_DEFLATED;info.external_attr=int(mode,8)<<16;archive.writestr(info,data)
    for mode,oid,name in entries:
        end=batch.index(b'\n',offset);header=batch[offset:end].split();size=int(header[2]);assert header[0].decode()==oid
        data=batch[end+1:end+1+size];offset=end+size+2;member(name,data,mode);source.append({'path':name,'mode':mode,'bytes':len(data),'sha256':sha(data)})
    assert offset==len(batch)
    member('.source-record.json',(json.dumps({'commit':head,'files':source},indent=2)+'\n').encode())
write(S/'source-files.json',source)
metadata=json.loads(run('cargo','+1.95.0','metadata','--manifest-path',B/'Cargo.toml','--locked','--format-version','1','--filter-platform','wasm32-unknown-unknown'))
native=json.loads(run('cargo','+1.95.0','metadata','--locked','--format-version','1'))
oracle=json.loads(run('cargo','+1.95.0','metadata','--manifest-path',B/'oracle/Cargo.toml','--locked','--format-version','1'))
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
    packages.append({'name':package['name'],'version':package['version'],'source':package.get('source')or'BANISH tracked first-party source','license_metadata':package['license'],'first_party':first_party,'manifest':Path(package['manifest_path']).relative_to(R).as_posix()if first_party else None,'notices':records,'scope':'portable target runtime/build closure; software declarations do not reclassify embedded content'})
# Native/oracle dependencies are source references for baseline verification;
# those binaries and third-party source packages are not distributed here.
references=[]
runtime_ids={p['id']for p in metadata['packages']}
for package in sorted({p['id']:p for p in native['packages']+oracle['packages']}.values(),key=lambda p:(p['name'],p['version'],str(p.get('source')))):
    if package['id']in runtime_ids or not package.get('source'):continue
    references.append({'name':package['name'],'version':package['version'],'source':package['source'],'license_metadata':package['license'],'scope':'original native/oracle dependency reference outside the portable closure; no distributed native binary or third-party source, no inferred license grant'})
write(S/'native-reference-dependencies.json',{'boundary':'Runtime/build notices are inventoried separately in dependencies.json. The original native MUDDLE cf13a86 reference has no repository LICENSE at that revision; no retroactive permission or native-binary redistribution grant is inferred. Delivered WASM uses existing licensed f3ed593 with verified retained production-code/value compatibility. Original native/oracle manifests and locks remain in the mixed-scope provenance source ZIP.','references':references})
write(S/'dependencies.json',packages)
rust=Path(run('rustc','+1.95.0','--print','sysroot').decode().strip())/'share/doc/rust';copy(rust/'COPYRIGHT-library.html',S/'rust/COPYRIGHT-library.html');notices=[]
for path in sorted((rust/'licenses').rglob('*')):
    if path.is_file():dest=S/'rust/licenses'/path.relative_to(rust/'licenses');copy(path,dest);notices.append({'path':dest.relative_to(S).as_posix(),'sha256':sha(dest.read_bytes())})
assert notices;write(S/'rust/provenance.json',{'rustc':run('rustc','+1.95.0','-vV').decode().strip(),'copyright_sha256':sha((S/'rust/COPYRIGHT-library.html').read_bytes()),'notices':notices})
legal=['<h1>BANISH licenses and notices</h1><p>Private source and artifacts. The original split license notice and prior grants are retained unchanged: software and ordinary software documentation use MIT; original non-software content uses CC BY-NC 4.0. Embedded BANISH story/content and third-party material keep their original scopes. Runtime/build notices cover the licensed portable dependency closure; native/oracle-only references and the historical missing-notice boundary are inventoried separately. No blanket reclassification or retroactive grant is inferred. Dependencies and the Rust runtime retain their own notices. See SOURCE-SCOPE for access and authority.</p><p><a href="LICENSE">Original split license notice</a> · <a href="SOURCE-SCOPE.md">Source/access scope</a> · <a href="source-files.json">Exact source inventory</a> · <a href="dependencies.json">Cargo declarations</a> · <a href="rust/COPYRIGHT-library.html">Rust runtime notices</a> · <a href="rust/provenance.json">Runtime provenance</a></p>']
for p in packages:
    legal.append('<h2>'+html.escape(p['name']+' '+p['version'])+'</h2><p>'+html.escape(p['license_metadata'] or 'See notices')+'</p>')
    for n in p['notices']:legal.append('<p><a href="'+html.escape(n['path'])+'">'+html.escape(n['kind'])+'</a></p>')
(S/'licenses.html').write_text('<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>BANISH licenses and notices</title><body>'+''.join(legal)+'</body></html>',encoding='utf-8')
write(S/'build.json',{'schema':'banish.design-desk.v1','commit':head,'dirty':False,'repository':'https://github.com/giodl73-repo/BANISH','full_git_archive':'https://github.com/giodl73-repo/BANISH/archive/'+head+'.zip','source_files':len(source),'source_zip_sha256':sha((S/'source.zip').read_bytes()),'wasm_sha256':core['wasm_sha256'],'rustc':run('rustc','+1.95.0','-vV').decode().strip(),'wasm_bindgen':'0.2.127','original_native_tests':8,'licensed_host_tests':6,'raw_stdio_refusals':3,'original_typed_values':448,'complete_native_wasm_outcomes':491,'browser_cases':22,'runtime_files':runtime,'dependency_groups':len(packages),'native_reference_groups':len(references),'rust_notice_files':len(notices),'memory_max_bytes':67108864,'core':core,'access':'Authenticated private Actions artifact; loopback serving only; no public deployment','scope':'Original BANISH First Winter model and Pilgrim Loss text host; complete native values/state/checkpoints/saves. Exploratory/prototype evidence, not production readiness, player balance, gamepack adoption or stable shared API. Runtime uses existing licensed MUDDLE revision; original historical native references are retained without inferred rights.'})
files=[{'path':p.relative_to(S).as_posix(),'bytes':p.stat().st_size,'sha256':sha(p.read_bytes())} for p in sorted(S.rglob('*')) if p.is_file()]
runtime_bytes=sum((S/p).stat().st_size for p in runtime);total=sum(p['bytes']for p in files)
assert runtime_bytes<=1048576 and (S/'source.zip').stat().st_size<=33554432 and total<=67108864
write(S/'inventory.json',{'commit':head,'runtime_bytes':runtime_bytes,'bytes_excluding_inventory':total,'files':files})
print(json.dumps({'commit':head,'source_files':len(source),'files':len(files)+1,'runtime_bytes':runtime_bytes,'bytes':total,'dependencies':len(packages),'rust_notices':len(notices)}))
