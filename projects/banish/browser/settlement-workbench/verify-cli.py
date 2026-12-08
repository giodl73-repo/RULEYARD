"""Freeze/verify real retained native CLI stdout, independently of browser transport."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

B = Path(__file__).resolve().parent
R = B.parents[1]
p = argparse.ArgumentParser()
p.add_argument('--freeze', action='store_true')
a = p.parse_args()
target = Path(os.environ.get('CARGO_TARGET_DIR', R / 'target/cargo'))
binary = target / os.environ.get('BANISH_NATIVE_PROFILE', 'debug') / (
    'banish.exe' if os.name == 'nt' else 'banish')
cases = [
    ['--seed', 'first-winter-smoke'],
    ['--seed', 'first-winter-smoke', '--runs', '24', '--years', '5'],
    ['--seed', 'first-winter-smoke', '--compare-variants', '--runs', '24', '--years', '5'],
    ['--seed', 'first-winter-smoke', '--compare-profiles', '--runs', '24', '--years', '5'],
    ['--stream', 'playable', '--seed', 'slice-smoke'],
]


def capture():
    rows = []
    for args in cases:
        result = subprocess.run([str(binary.resolve()), *args], cwd=R, capture_output=True)
        assert result.returncode == 0 and not result.stderr, args
        rows.append({'args': args, 'stdout': result.stdout.decode()})
    return rows


rows = capture()
assert rows == capture()
path = B / 'original-cli-controls.json'
if a.freeze:
    assert not path.exists(), 'Never overwrite frozen CLI values'
    path.write_text(json.dumps(rows, indent=2) + '\n', encoding='utf-8', newline='\n')
    foundation = B / 'native-foundation.json'
    record = json.loads(foundation.read_text(encoding='utf-8'))
    record['frozen_cli_sha256'] = hashlib.sha256(path.read_bytes()).hexdigest()
    foundation.write_text(json.dumps(record, indent=2) + '\n', encoding='utf-8', newline='\n')
else:
    assert rows == json.loads(path.read_text(encoding='utf-8'))
print('Five original native CLI surfaces match twice, including default/playable and native comparisons')
