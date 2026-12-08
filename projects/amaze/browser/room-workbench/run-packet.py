"""Feed exact packet bytes to the native CLI without shell-specific stdin redirection."""
import argparse,subprocess
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--exe',required=True,type=Path);p.add_argument('--input',required=True,type=Path);a=p.parse_args()
raise SystemExit(subprocess.run([str(a.exe.resolve())],input=a.input.read_bytes()).returncode)
