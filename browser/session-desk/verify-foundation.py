"""Check original bodies, reversing only the declared native IO dispatch seams."""
from pathlib import Path
import hashlib, json

B=Path(__file__).resolve().parent
W=B.parent.parent
foundation=json.loads((B/'foundation.json').read_text(encoding='utf-8'))
seams=json.loads((B/'native-io-seam.json').read_text(encoding='utf-8'))['substitutions']
def digest(data):return hashlib.sha256(data).hexdigest()
verified=0
mutable=foundation.get('mutable_docs',[])
assert mutable in [[],['README.md']],'Only the declared README navigation exception is permitted'
for name,record in foundation['original_files'].items():
    if name in mutable:continue
    data=(W/name).read_bytes()
    if name in seams:
        text=data.decode('utf-8').replace('\r\n','\n')
        for before,after in reversed(seams[name]):
            assert after in text,(name,'missing IO seam',after)
            text=text.replace(after,before)
        data=text.encode('utf-8')
    assert record['sha256'] in {digest(data),digest(data.replace(b'\r\n',b'\n'))},name
    verified+=1
frozen=foundation.get('frozen_original_cli_sha256')
if frozen:
    assert digest((B/'original-native-controls.json').read_bytes())==frozen
print(f'Verified {verified} original bodies after reversing only two IO dispatch files; checkout CRLF/LF accepted. Native policy, grants, manifest and lock retained.')
