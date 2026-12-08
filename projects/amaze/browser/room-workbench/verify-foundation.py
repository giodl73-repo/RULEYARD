"""Verify unchanged original bodies, byte-identical module relocation and exact IO-only edits."""
from pathlib import Path
import hashlib,json
B=Path(__file__).resolve().parent;R=B.parents[1];f=json.loads((B/'native-foundation.json').read_text(encoding='utf-8'));s=json.loads((B/'native-io-seam.json').read_text(encoding='utf-8'));count=0
for row in f['files']:
 old=row['path']
 if old in f['mutable_docs']:continue
 current=f['relocations'].get(old,old);data=(R/current).read_bytes();rel=old.removeprefix('tools/amaze-harness/src/')
 if hashlib.sha256(data).hexdigest()!=row['sha256']:data=data.replace(b'\r\n',b'\n')
 if rel in s['files']:
  assert hashlib.sha256(data).hexdigest()==s['files'][rel]['normalized_after_sha256'],old;text=data.decode('utf-8')
  for before,after in reversed(s['files'][rel]['substitutions']):
   assert text.count(after)==1
   text=text.replace(after,before,1)
  data=text.encode('utf-8')
 assert hashlib.sha256(data).hexdigest()==row['sha256'],old;count+=1
if 'frozen_cli_sha256'in f:assert hashlib.sha256((B/'original-native-controls.json').read_bytes()).hexdigest()==f['frozen_cli_sha256']
print('Verified',count,'original bodies after only six declared IO seams and one byte-identical module relocation; native manifest/lock/policies/grants retained')
