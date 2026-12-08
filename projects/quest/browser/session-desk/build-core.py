"""Rebuild original oracles, native adapter and actual wasm32 controls from source."""
from pathlib import Path
import argparse,hashlib,json,os,subprocess
B=Path(__file__).resolve().parent;W=B.parents[1];C=B/'.cache';C.mkdir(exist_ok=True)
p=argparse.ArgumentParser();p.add_argument('--bindgen',type=Path,required=True);a=p.parse_args();bindgen=a.bindgen.resolve()
assert subprocess.check_output([str(bindgen),'--version']).decode().strip()=='wasm-bindgen 0.2.127'
for name in ['.cargo/config.toml','.cargo/config']:
    p=W/name
    if p.exists():assert '[patch.'not in p.read_text(encoding='utf-8'),'Use an isolated checkout; preserve canonical owner overrides'
env=os.environ.copy();env['CARGO_NET_GIT_FETCH_WITH_CLI']='true';env.setdefault('CARGO_TARGET_DIR',str(W/'target/cargo'));target=Path(env['CARGO_TARGET_DIR']).resolve()
def run(args,log,custom=None):
    p=subprocess.run(list(map(str,args)),cwd=W,env=custom or env,capture_output=True);(C/log).write_bytes(p.stdout+p.stderr)
    assert p.returncode==0,(log,(p.stdout+p.stderr).decode(errors='replace')[-2000:]);return p.stdout
run(['python',B/'verify-foundation.py'],'foundation.log')
run(['python',B/'verify-upstream.py'],'upstream.log')
run(['python',B/'capture-original.py'],'original-capture.log')
run(['cargo','+1.95.0','test','--locked','--manifest-path',B/'Cargo.toml'],'portable-tests.log')
run(['cargo','+1.95.0','build','--locked','--release','--manifest-path',B/'Cargo.toml','--bin','quest-session-control'],'native-build.log')
exe=target/'release'/('quest-session-control.exe'if os.name=='nt'else'quest-session-control')
run(['python',B/'qualify-core.py','--exe',exe],'native-qualification.log')
run(['python',B/'qualify-admission.py','--exe',exe],'admission-qualification.log')
wasm_env=env.copy();wasm_env['RUSTFLAGS']='-C link-arg=--max-memory=134217728'
run(['cargo','+1.95.0','build','--locked','--release','--target','wasm32-unknown-unknown','--lib','--manifest-path',B/'Cargo.toml'],'wasm-build.log',wasm_env)
for name,kind in [('node','nodejs'),('web','web')]:
    run([bindgen,target/'wasm32-unknown-unknown/release/quest_session_desk.wasm','--target',kind,'--out-dir',C/name],name+'-bindings.log')
    (C/name/'package.json').write_text(json.dumps({'type':'commonjs'if name=='node'else'module'})+'\n',encoding='utf-8',newline='\n')
run(['node',B/'qualify-wasm.cjs'],'wasm-qualification.log')
data=(C/'web/quest_session_desk_bg.wasm').read_bytes();assert data[:8]==b'\0asm\x01\0\0\0'
def leb(data,pos):
    value=0;shift=0
    while True:
        n=data[pos];pos+=1;value|=(n&127)<<shift
        if n<128:return value,pos
        shift+=7;assert shift<=35
pos=8;maximum=None
while pos<len(data):
    kind=data[pos];size,start=leb(data,pos+1);end=start+size;assert end<=len(data)
    if kind==5:
        count,q=leb(data,start);assert count==1;flags,q=leb(data,q);assert flags==1;minimum,q=leb(data,q);maximum,q=leb(data,q);assert q==end and minimum<=maximum
    pos=end
assert maximum==2048
q=json.loads((C/'wasm-qualification.json').read_text(encoding='utf-8'));original=json.loads((C/'original-reconstruction.json').read_text(encoding='utf-8'))
inputs=[W/'Cargo.toml',W/'Cargo.lock',B/'Cargo.toml',B/'Cargo.lock',*sorted((W/'src').rglob('*.rs')),*sorted((B/'src').rglob('*.rs'))]
source_hashes={p.relative_to(W).as_posix():hashlib.sha256(p.read_bytes().replace(b'\r\n',b'\n')).hexdigest()for p in inputs}
q.update(original_native_tests=original['native_tests'],original_cli_cases=original['original_cli_cases'],typed_oracle_cases=original['typed_oracle_cases'],raw_stdin_refusals=2,wasm_bytes=len(data),wasm_sha256=hashlib.sha256(data).hexdigest(),memory_max_bytes=maximum*65536,rustc=subprocess.check_output(['rustc','+1.95.0','-vV']).decode(),build_source_sha256=source_hashes,build_source_normalization='CRLF to LF for textual Rust/Cargo build inputs only; delivered Git source bytes remain exact',status='Core-stage qualified only. Worker UI, browser, source/package/notices, private CI/main delivery and canonical snapshot remain required.')
(C/'core-qualification.json').write_text(json.dumps(q,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(q))
