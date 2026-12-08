"""Freeze complete independent original typed values twice; never overwrite."""
import argparse,hashlib,json,subprocess
from pathlib import Path
B=Path(__file__).resolve().parent;p=argparse.ArgumentParser();p.add_argument('--binary',required=True,type=Path);p.add_argument('--freeze',action='store_true');a=p.parse_args()
seeds=['first-winter-smoke','design-desk','','é/冬'];variants=['baseline','storehouse-first','shelter-first','forester-camp','hard-winter'];profiles=['exile-village','society-survival','story-colony','deep-fortress','storm-cycle'];arc=['choose resume','inspect manifest','pack memory','go trail','scout route','ration supplies','go crossing','resolve loss','go camp','light hearth','closeout']
def capture():
 result=subprocess.run([str(a.binary.resolve())],capture_output=True,check=True);assert not result.stderr
 data=result.stdout;offset=0;rows=[]
 while offset<len(data):
  end=data.index(b'\n',offset);label,size=data[offset:end].rstrip(b'\r').rsplit(b' ',1);size=int(size);offset=end+1;debug=data[offset:offset+size].decode();offset+=size
  if data[offset:offset+2]==b'\r\n':offset+=2
  else:assert data[offset:offset+1]==b'\n';offset+=1
  label=label.decode();parts=label.split('|');op=parts[0];request={'operation':op}
  if op=='single':request.update(seed=seeds[int(parts[1])],variant=variants[int(parts[2])],profile=profiles[int(parts[3])],years=int(parts[4]))
  if op=='batch':request.update(seed=seeds[0],variant=variants[0],profile=profiles[0],years=5,runs=int(parts[1]))
  if op=='variant':request.update(seed=seeds[0],profile=parts[1],variant=parts[2],years=5,runs=24)
  if op=='profile':request.update(seed=seeds[0],profile=parts[1],years=5,runs=24)
  if op=='play':request.update(save=None,commands=arc[:int(parts[1])])
  rows.append({'label':label,'request':request,'native_debug':debug})
 return rows
rows=capture();assert rows==capture(),'Original typed values not repeatable';path=B/'original-native-controls.json'
if a.freeze:
 assert not path.exists(),'Refuse to overwrite frozen values';path.write_text(json.dumps(rows,indent=2,ensure_ascii=False)+'\n',encoding='utf-8',newline='\n')
 f=B/'native-foundation.json';record=json.loads(f.read_text(encoding='utf-8'));record['frozen_native_sha256']=hashlib.sha256(path.read_bytes()).hexdigest();f.write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8',newline='\n')
else:assert rows==json.loads(path.read_text(encoding='utf-8'))
print(len(rows),'complete original typed values match twice; old locked MUDDLE remains the independent baseline')
