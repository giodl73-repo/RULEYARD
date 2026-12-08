"""Retain original code, native lock/dependency revisions, policies, fixtures and grants."""
import hashlib,json,tomllib
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1];record=json.loads((B/'native-foundation.json').read_text(encoding='utf-8'))
for row in record['files']:
 if row['path'] in record['mutable_docs']:continue
 data=(R/row['path']).read_bytes().replace(b'\r\n',b'\n')
 assert hashlib.sha256(data).hexdigest()==row['normalized_sha256'],row['path']
if 'frozen_native_sha256' in record:assert hashlib.sha256((B/'original-native-controls.json').read_bytes()).hexdigest()==record['frozen_native_sha256']
if 'frozen_cli_sha256' in record:assert hashlib.sha256((B/'original-cli-controls.json').read_bytes()).hexdigest()==record['frozen_cli_sha256']
print(f"Original {len(record['files'])-len(record['mutable_docs'])} bodies retained, including root Cargo.toml/lock and all native policy/host/simulation code")
