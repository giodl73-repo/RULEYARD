"""Build the original native oracle, packet adapter and exact WASM bindings."""
from pathlib import Path
import argparse,json,os,subprocess,hashlib
B=Path(__file__).resolve().parent;R=B.parents[1];C=B/'.cache';C.mkdir(exist_ok=True)
p=argparse.ArgumentParser();p.add_argument('--bindgen',required=True,type=Path);a=p.parse_args();bindgen=a.bindgen.resolve()
assert subprocess.check_output([str(bindgen),'--version']).decode().strip()=='wasm-bindgen 0.2.127'
for path in [R/'.cargo/config.toml',R/'.cargo/config']:
 if path.exists():assert '[patch.'not in path.read_text(encoding='utf-8'),'Use an isolated child checkout; preserve canonical owner overrides'
env=os.environ.copy();env.setdefault('CARGO_TARGET_DIR',str(R/'target/cargo'));env['CARGO_NET_GIT_FETCH_WITH_CLI']='true';target=Path(env['CARGO_TARGET_DIR']).resolve()
def run(args,name,custom=None):
 p=subprocess.run(list(map(str,args)),cwd=R,env=custom or env,capture_output=True);(C/name).write_bytes(p.stdout+p.stderr);assert p.returncode==0,('See '+str(C/name),(p.stdout+p.stderr).decode(errors='replace')[-2000:]);return p.stdout
run(['python',B/'verify-foundation.py'],'foundation.log')
run(['python',B/'capture-original.py'],'original-capture.log')
run(['cargo','+1.95.0','build','--locked','--release','--manifest-path',B/'Cargo.toml'],'native-build.log')
exe=target/'release'/('amaze-workbench-cli.exe'if os.name=='nt'else'amaze-workbench-cli')
run(['python',B/'qualify-native.py','--exe',exe],'native-qualification.log')
run(['python',B/'qualify-admission.py','--exe',exe],'admission-qualification.log')
wasm_env=env.copy();wasm_env['RUSTFLAGS']='-C link-arg=--max-memory=134217728'
run(['cargo','+1.95.0','build','--locked','--release','--target','wasm32-unknown-unknown','--lib','--manifest-path',B/'Cargo.toml'],'wasm-build.log',wasm_env)
for name,binding in [('node','nodejs'),('web','web')]:
 run([bindgen,target/'wasm32-unknown-unknown/release/amaze_workbench.wasm','--target',binding,'--out-dir',C/name],name+'-bindings.log')
 (C/name/'package.json').write_text(json.dumps({'type':'commonjs'if name=='node'else'module'})+'\n',encoding='utf-8',newline='\n')
run(['node',B/'qualify-wasm.cjs'],'wasm-qualification.log')
data=(C/'web/amaze_workbench_bg.wasm').read_bytes();assert data[:8]==b'\0asm\x01\0\0\0'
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
admission=json.loads((C/'admission-qualification.json').read_text(encoding='utf-8'))
q=json.loads((C/'core-qualification.json').read_text(encoding='utf-8'));q.update(wasm_cases=json.loads((C/'wasm-qualification.json').read_text())['cases'],admission_cases=admission['admission_cases'],raw_stdin_refusals=len(admission['stdin_refusals']),wasm_bytes=len(data),wasm_sha256=hashlib.sha256(data).hexdigest(),memory_max_bytes=maximum*65536,rustc=subprocess.check_output(['rustc','+1.95.0','-vV']).decode(),status='Core-stage qualification; browser/package/notices/private delivery not yet qualified')
(C/'core-qualification.json').write_text(json.dumps(q,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(q))
