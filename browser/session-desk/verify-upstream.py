"""Check licensed runtime source and complete retained native production token identity."""
import hashlib,json,os,re,subprocess
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1];proof=json.loads((B/'upstream/muddle-compatibility.json').read_text(encoding='utf-8'))
def metadata(manifest):return json.loads(subprocess.check_output(['cargo','+1.95.0','metadata','--manifest-path',str(manifest),'--locked','--format-version','1'],cwd=R))
old=next(p for p in metadata(R/'Cargo.toml')['packages']if p['name']=='muddle-core');new_meta=metadata(B/'Cargo.toml');new=next(p for p in new_meta['packages']if p['name']=='muddle-core')
assert old['source'].endswith('#'+proof['original_native_revision']);assert new['source'].endswith('#'+proof['licensed_portable_revision'])
def blob(package,path):
 folder=Path(package['manifest_path']).parent;root=Path(subprocess.check_output(['git','rev-parse','--show-toplevel'],cwd=folder).decode().strip());rev=package['source'].split('#')[-1];relative=(folder/path).relative_to(root).as_posix();data=subprocess.check_output(['git','show',rev+':'+relative],cwd=root);return data,root
before,_=blob(old,Path('src/lib.rs'));after,root=blob(new,Path('src/lib.rs'))
def oid(data):return hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()
assert oid(before)==proof['original_core_blob'] and oid(after)==proof['licensed_core_blob']
license_bytes=subprocess.check_output(['git','show',proof['licensed_portable_revision']+':LICENSE'],cwd=root);assert oid(license_bytes)==proof['license_blob'] and license_bytes==(B/'upstream/MUDDLE-LICENSE').read_bytes()
def production(data):return data.decode().split('#[cfg(test)]')[0]
updated=production(after);updated=re.sub(r'^use rune_(?:core|derive)::[^\n]+;\n','',updated,flags=re.M);updated=re.sub(r'^pub const RUNE_COLLECTION_(?:ID|VERSION):[^\n]+;\n','',updated,flags=re.M);updated=updated.replace(', DeriveRuneContract','');updated=re.sub(r'^[ \t]*#\[rune(?:_field)?\(.*?\)\]\n','',updated,flags=re.M|re.S);updated=updated[:updated.index('pub const RUNE_CONTRACTS:')]
def tokens(text):return re.findall(r'"(?:\\.|[^"\\])*"|\S',text)
assert tokens(production(before))==tokens(updated)
assert hashlib.sha256(json.dumps(tokens(production(before)),ensure_ascii=False).encode()).hexdigest()==proof['original_production_tokens_sha256']
assert not any(p['name']=='muddle-core' and p['source'].endswith('#'+proof['original_native_revision'])for p in new_meta['packages'])
rune=next(p for p in new_meta['packages']if p['name']=='rune-core');assert rune['source'].endswith('#ad0097001138c63c12d23e5caef861eac0f5aed6')
folder=Path(rune['manifest_path']).parent;root=Path(subprocess.check_output(['git','rev-parse','--show-toplevel'],cwd=folder).decode().strip());notice=subprocess.check_output(['git','show','ad0097001138c63c12d23e5caef861eac0f5aed6:LICENSE'],cwd=root);assert oid(notice)=='e707a76ce49914fd2d4a292fd792a6223f998988'
print('Runtime uses existing licensed MUDDLE/RUNE pins; old native MUDDLE production tokens preserved after only named RUNE additions are removed')

assert not {'macroquad','miniquad','muddle-macroquad','muddle-window'}&{p['name']for p in new_meta['packages']}, 'Native graphical dependencies must not silently enter this portable closure'

rally=next(p for p in new_meta['packages']if p['name']=='rally-core')
assert rally['source'].endswith('#c2e4252c0b99999d7fed34345fe5dea969e9aff7')
notice,root=blob(rally,Path('LICENSE'))
assert notice==(B/'upstream/RALLY-LICENSE').read_bytes()
print('RALLY retains exact original QUEST revision and its existing MIT grant')
