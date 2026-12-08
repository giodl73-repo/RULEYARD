"""Verify every packaged/served byte and complete source modes, notices and routes."""
import argparse,hashlib,io,json,subprocess,urllib.parse,urllib.request,zipfile
from html.parser import HTMLParser
from pathlib import Path
B=Path(__file__).resolve().parent;p=argparse.ArgumentParser();p.add_argument('--site',type=Path,default=B.parents[1]/'target/session-release/QUEST');p.add_argument('--base-url');p.add_argument('--git-root',type=Path);a=p.parse_args();S=a.site.resolve()
def sha(b):return hashlib.sha256(b).hexdigest()
inventory=json.loads((S/'inventory.json').read_text(encoding='utf-8'));expected={p['path']:p for p in inventory['files']}
assert len(expected)==len(inventory['files'])
assert {p.relative_to(S).as_posix() for p in S.rglob('*') if p.is_file()}==set(expected)|{'inventory.json'}
def read(name):
    assert (S/name).resolve().is_relative_to(S);data=(S/name).read_bytes()
    if a.base_url:
        with urllib.request.urlopen(urllib.parse.urljoin(a.base_url,name),timeout=15) as response:assert response.status==200 and response.read()==data,name
    return data
read('inventory.json')
for name,row in expected.items():data=read(name);assert len(data)==row['bytes'] and sha(data)==row['sha256'],name
build=json.loads(read('build.json'));assert build['commit']==inventory['commit'];assert sha(read('source/QUEST-source.zip'))==build['source_zip_sha256'];assert sha(read('pkg/quest_session_desk_bg.wasm'))==build['wasm_sha256']
source=json.loads(read('source-files.json'))
if a.git_root:
    tree=subprocess.check_output(['git','ls-tree','-rz','--full-tree',build['commit']],cwd=a.git_root)
    rows=[]
    for entry in tree.split(b'\0'):
        if not entry:continue
        info,name=entry.split(b'\t');mode,kind,oid=info.decode().split();assert kind=='blob';rows.append((name.decode(),mode,oid))
    assert [(r['path'],r['mode'])for r in source]==[(name,mode)for name,mode,oid in rows]
    batch=subprocess.run(['git','cat-file','--batch'],input=('\n'.join(oid for name,mode,oid in rows)+'\n').encode(),cwd=a.git_root,capture_output=True,check=True).stdout;offset=0
    for row,(name,mode,oid)in zip(source,rows):
        end=batch.index(b'\n',offset);header=batch[offset:end].split();size=int(header[2]);assert header[0].decode()==oid
        data=batch[end+1:end+1+size];offset=end+size+2;assert len(data)==row['bytes'] and sha(data)==row['sha256'],name
    assert offset==len(batch)
with zipfile.ZipFile(io.BytesIO(read('source/QUEST-source.zip'))) as archive:
    assert archive.comment.decode()==build['commit'] and len(archive.namelist())==len(source)+1
    assert json.loads(archive.read('QUEST-source/.source-record.json'))=={'commit':build['commit'],'files':source}
    for row in source:
        name='QUEST-source/'+row['path'];data=archive.read(name);info=archive.getinfo(name)
        assert sha(data)==row['sha256'] and len(data)==row['bytes'] and info.external_attr>>16==int(row['mode'],8) and info.date_time==(1980,1,1,0,0,0),name
    foundation=json.loads(archive.read('QUEST-source/browser/session-desk/foundation.json'))
    seam=json.loads(archive.read('QUEST-source/browser/session-desk/native-io-seam.json'))
    assert foundation['mutable_docs']==['README.md']
    direct=0;verified=0
    for name,row in foundation['original_files'].items():
        if name in foundation['mutable_docs']:continue
        data=archive.read('QUEST-source/'+name)
        if name in seam['substitutions']:
            text=data.decode('utf-8')
            for before,after in reversed(seam['substitutions'][name]):
                assert after in text,(name,after)
                text=text.replace(after,before)
            data=text.encode('utf-8')
        else:direct+=1
        assert sha(data)==row['sha256'],name
        verified+=1
    assert direct==1327 and verified==1329
    assert read('LICENSE')==archive.read('QUEST-source/LICENSE')
    for name in ['synthetic-request.json','synthetic-resume-request.json']:
        assert read(name)==archive.read('QUEST-source/browser/session-desk/'+name)
    assert build['core']['original_cli_cases']==72 and build['core']['typed_oracle_cases']==41 and build['core']['cases']==113
    assert build['core']['admission_and_native_failure_cases']==47 and build['core']['raw_stdin_refusals']==2
    assert build['core']['build_source_sha256']
    for name,digest in build['core']['build_source_sha256'].items():assert sha(archive.read('QUEST-source/'+name).replace(b'\r\n',b'\n'))==digest,('Compiled core source mismatch',name)
    refs=json.loads(read('native-reference-dependencies.json'));assert refs['references']
    dependencies=json.loads(read('dependencies.json'));assert len(dependencies)==25
    assert not {'macroquad','miniquad','muddle-macroquad','muddle-window'}&{p['name']for p in dependencies}
    assert sha(archive.read('QUEST-source/browser/session-desk/original-native-controls.json'))==foundation['frozen_original_cli_sha256']
    for package in dependencies:
        assert package['notices']
        for notice in package['notices']:assert sha(read(notice['path']))==notice['sha256']
        if package['first_party']:
            manifest=archive.read('QUEST-source/'+package['manifest']);assert b'license = "MIT"'in manifest
            assert any(read(n['path'])==manifest for n in package['notices'])
        if package['name']in ['muddle-core','rally-core']:
            name='MUDDLE'if package['name']=='muddle-core'else'RALLY'
            original=archive.read('QUEST-source/browser/session-desk/upstream/'+name+'-LICENSE')
            assert any(read(n['path'])==original for n in package['notices'])

runtime=json.loads(read('rust/provenance.json'));assert sha(read('rust/COPYRIGHT-library.html'))==runtime['copyright_sha256']
for row in runtime['notices']:assert sha(read(row['path']))==row['sha256']
class Links(HTMLParser):
    def handle_starttag(self,tag,attrs):
        for key,value in attrs:
            if key in ['href','src'] and value and not urllib.parse.urlparse(value).scheme and not value.startswith('#'):assert ('index.html' if value=='./' else urllib.parse.unquote(value.split('#')[0])) in expected,('Missing route',value)
for name in ['index.html','licenses.html']:Links().feed(read(name).decode())
result={'commit':build['commit'],'files':len(expected)+1,'bytes':inventory['bytes_excluding_inventory'],'source_files':len(source),'dependencies':build['dependency_groups'],'rust_notices':build['rust_notice_files'],'served_all_bytes':bool(a.base_url),'all_source_matches_git':bool(a.git_root),'original_raw_files_protected':direct,'original_files_verified_after_io_seam':verified,'io_only_files':len(seam['substitutions']),'byte_identical_relocations':0,'frozen_hash_exact':True,'repository_wide_license_file_present':True}
(B/'.cache').mkdir(exist_ok=True);(B/'.cache/package-qualification.json').write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(result))
