from pathlib import Path
import os, subprocess, re, math, random, json, hashlib, struct, shutil, uuid
from PIL import Image
ROOT=Path(__file__).resolve().parent
LIB=ROOT/'library'
ART=LIB/'Game/art'
A=LIB/'Game/assets'
def art_source(name):
 stem=Path(name).stem
 direct=ART/(stem+'.sculta')
 if direct.is_file():return direct
 hits=sorted(p for p in ART.rglob(stem+'.sculta') if p.is_file())
 return hits[0] if hits else direct
def safe(s):
 return re.sub('[^a-zA-Z0-9_-]','-',str(s))[:55].strip('-') or 'item'
def output(category,name):
 p=LIB/category/(safe(name)+'-'+uuid.uuid4().hex[:7]);p.mkdir(parents=True);return p
def rel(p):
 p=Path(p)
 try:return p.relative_to(ROOT).as_posix()
 except ValueError:return (Path('library')/p.resolve().relative_to(LIB.resolve())).as_posix()
def save(p,obj):p.write_text(json.dumps(obj,indent=2,allow_nan=False),encoding='utf8')
def read(p):return json.loads(p.read_text(encoding='utf-8-sig'))
def local(s):
 p=ROOT/s
 q=p.resolve()
 if not q.is_relative_to(LIB.resolve()) or not q.is_file():raise ValueError('Select a library file')
 return p if p.is_file() else q
def number(x,low,high):
 v=float(x)
 if not low<=v<=high:raise ValueError(f'Expected {low} to {high}')
 return round(v,4)
def sculta(p):
 cli=os.getenv('SCULTA_CLI') or next((Path(os.getenv('LOCALAPPDATA',''))/'npm-cache/_npx').glob('*/node_modules/sculta-3d/bin/sculta.mjs'),None)
 cmd=['node',str(cli)] if cli else ['sculta']
 r=subprocess.run(cmd+['eval','--scene','--strict','--out',p.with_suffix('.glb').name,p.name],cwd=p.parent,capture_output=True,timeout=150,creationflags=getattr(subprocess,'CREATE_NO_WINDOW',0))
 if r.returncode:raise ValueError((r.stderr+r.stdout).decode(errors='replace')[:600])
 return rel(p.with_suffix('.glb'))
def build(folder,name,lines):
 p=folder/(safe(name)+'.sculta')
 p.write_text('units("m")\n'+'\n'.join(lines)+'\n')
 # Avoid recompiling identical editable source. Keep the new variant independently editable.
 data=p.read_bytes()
 for category in ['Parts','Characters','Variants','Scenes','Reliefs']:
  for old in (LIB/category).glob('*/*.sculta'):
   glb=old.with_suffix('.glb')
   if old!=p and glb.is_file() and glb.stat().st_mtime_ns>=old.stat().st_mtime_ns and old.read_bytes()==data:
    shutil.copyfile(glb,p.with_suffix('.glb'))
    return rel(p.with_suffix('.glb'))
 return sculta(p)
def component(src,key=''):
 return [l for l in art_source(src).read_text().splitlines() if re.match(r'^\w+\s*=',l) and l.startswith(key)]
def color(hex):
 if not re.fullmatch('[a-fA-F0-9]{6}',hex):raise ValueError('Use a six digit color')
 return 'color('+','.join(str(round(x/255,5)) for x in bytes.fromhex(hex))+')'
def tint(line,h):
 return re.sub(r'color\([^)]+\)',color(h),line)
def shade(h,f):
 return ''.join('%02x'%min(255,int(c*f)) for c in bytes.fromhex(h))
def box(id,x,y,z,w,d,h,c):
 return f'{id} = box({w},{d},{h},z0=0) | move({x},{y},{z}) | {color(c)}'
SKIN=['fce1c6','f3c59f','efae79','d79160','b9734b','935536','6d3929','49271f']
WARDROBE=dict.fromkeys('Hairstyles Mustaches Glasses Necklaces Earrings Rings Capes Equipment Shields Weapons'.split())
WARDROBE.update(Hats='helmet',Hoods='helmet',Clothing='chest',Armor='chest',Gloves='gloves',Boots='boots',Handcuffs='gloves')
EXCLUSIVE=[('Hats','Hoods'),('Clothing','Armor'),('Gloves','Handcuffs'),('Capes','Equipment')]
def character_options(o):
 o=dict(o)
 tone=o.get('skinTone')
 if tone and tone!='Custom':
  if str(tone) not in '1 2 3 4 5 6 7 8'.split():raise ValueError('Choose skin tone 1 to 8')
  o['skin']=SKIN[int(tone)-1]
 for pair in EXCLUSIVE:
  if all(o.get('ward'+s) not in (None,'','None') for s in pair):raise ValueError('Choose either '+pair[0]+' or '+pair[1])
 return o

def outfit(o):
 for slot,armor in WARDROBE.items():
  name=o.get('ward'+slot)
  if not name or name=='None':continue
  if not isinstance(name,str) or not re.fullmatch(r'[A-Za-z0-9 _-]+',name):raise ValueError('Invalid wardrobe item')
  src=local('library/Wardrobe/'+slot+'/'+name+'.sculta')
  yield slot,armor,[l for l in src.read_text().splitlines() if l.startswith('villager_')]

def character(o):
 o=character_options(o)
 lines=[];hat=o.get('hat','None');gear=o.get('gear',[])
 if isinstance(gear,str):gear=gear.split(',')
 wear=list(outfit(o))
 gear=[g for g in gear if g not in {armor for slot,armor,_ in wear}]
 slots={slot for slot,_,_ in wear}
 hair_keys='623021 804027 a3562c 8c4322 a1542d 77371e'.split()
 covered=bool(slots & {'Hats','Hoods'}) or 'helmet' in gear or hat=='Straw'
 if slots & {'Hats','Hoods'}:hat='None'
 for l in component('villager'):
  if slots & {'Clothing','Armor'} and l.startswith('villager_body_') and int(l.split(' =')[0].split('_')[-1])>=3:continue
  k=l.split('_')[2]
  if k in hair_keys and ('Hairstyles' in slots or o.get('bald')):continue
  for keys,channel in [('296964 3d8980 367c70','coat'),('623021 804027 a3562c 8c4322 a1542d 77371e','hair'),('efae79 e99c69 e9a16a f2cf94 ce9743 d88150 e88c62','skin'),('543d36','legs')]:
   if k in keys.split() and o.get(channel):
    l=tint(l,shade(o[channel].strip('#'),sum(bytes.fromhex(k))/({'hair':240,'coat':315,'skin':533,'legs':199}[channel])))
  lines.append(l)
 for slot,_,parts in wear:
  if slot=='Hairstyles' and (covered or o.get('bald')):continue
  for part in parts:
   dye=part.split('_')[2]
   if slot in ('Hairstyles','Mustaches') and dye in hair_keys+['693625'] and o.get('hair'):
    part=tint(part,shade(o['hair'].strip('#'),sum(bytes.fromhex(dye))/224))
   lines.append(part)
 lines.extend(l for l in component('armor') if l.split('_')[3] in gear)
 if hat=='Straw' and 'helmet' not in gear:
  lines+=['villager_head_d8a852_brim = cyl(.467,.047,segs=12,z0=1.694) | '+color('d8a852'),'villager_head_f2c676_hat = cone(.317,.23,.21,segs=12,z0=1.717) | '+color('f2c676'),'villager_head_97532c_band = cyl(.32,.049,segs=12,z0=1.733) | '+color('97532c')]
 if o.get('beard') and 'Mustaches' not in slots:lines.append(box('villager_head_693625_beard',0,-.226,1.16,.368,.115,.155,o.get('hair','#693625').strip('#')))
 return lines
def furniture(k):
 def b(*args):return box('wood'+str(len(out)),*args)
 out=[];w,d,h={'table':(1.55,.88,.8),'bench':(1.5,.46,.46),'chair':(.52,.5,.47),'house':(4,3,2.7),'fence':(2,.14,1),'block':(1,1,1)}[k]
 if k=='house':
  out.append(b(0,0,0,w,d,h,'dfbd86'))
  for x in [-1.92,-.82,.82,1.92]:out.append(b(x,-1.52,0,.16,.16,h,'624132'))
  out.append(b(0,-1.56,0,1.1,.15,1.92,'905133'))
  for i in range(9):out.append(b(0,0,h+i*.14,4.45,3.56-i*.39,.15,'94422a' if i%2 else 'b65b38'))
 elif k=='fence':
  for x in [-.93,.93]:out.append(b(x,0,0,.14,d,h,'724731'))
  for z in [.28,.73]:out.append(b(0,-.06,z,w,.1,.14,'af754a'))
 elif k=='block':out.append(b(0,0,0,1,1,1,'99aaa5'))
 else:
  for x in [-1,1]:
   for y in [-1,1]:out.append(b(x*(w/2-.066),y*(d/2-.066),0,.097,.097,1 if k=='chair' and y==1 else h-.07,'72402a'))
  for i in range(4):out.append(b(0,(i-1.5)*d/4,h-.078,w,d/4-.006,.078,['b27849','be8853','9d6340','b57844'][i]))
  if k=='chair':out.append(b(0,.19,.75,w,.083,.24,'ae6842'))
 return out
parts={'tree':'forestkit:maple','pine':'forestkit:fir','rock':'rocks:rock','lantern':'pixlantern:pixlantern','chest':'pixchest:pixchest','stove':'stovekit:stove','villager':'villager:villager','tower':'forttower:forttower','bridge':'waterkit:bridge','wall':'wallkit:wall','sword':'sword:sword','bird':'wildlife:bird','rabbit':'wildlife:hare'}
for k in ['crate','mug','bowl','flowers','vase']:parts[k]='forestkit:'+k
types=list(parts)+['table','bench','chair','house','fence','block']
def recipe(k):
 if k not in types:raise ValueError('Unknown object '+k)
 if k not in parts:return furniture(k)
 src,key=parts[k].split(':');lines=component(src,key+'_')
 if not lines:raise ValueError('Missing part '+k)
 return lines
def place(lines,i,x,y,z,s,angle=0):
 for j,l in enumerate(lines):
  yield f'p{i}_{j} = '+l.split('=',1)[1]+f' | scale({s},{s},{s}) | rot(0,0,{angle}) | move({x},{y},{z})'
def scene(o):
 items=o['items']
 if not 1<=len(items)<=80:raise ValueError('Use 1–80 objects')
 lines=[];used=set();bounds=[3,3]
 for i,a in enumerate(items):
  k=a['kind'];x,y,z=[number(a.get(c,0),-100,100) for c in 'xyz'];s=number(a.get('scale',1),.03,15);r=number(a.get('yaw',0),-360,360)
  if k not in used and k in types:
   if not (LIB/'Parts'/k/(k+'.glb')).exists():
    d=LIB/'Parts'/k;d.mkdir(exist_ok=True,parents=True);build(d,k,recipe(k))
   used.add(k)
  lines.extend(place(reusable(k),i,x,y,z,s,r))
  bounds=[max(bounds[0],abs(x)+s*2),max(bounds[1],abs(y)+s*2)]
 if o.get('ground',True):lines.append(box('ground',0,0,-.12,2*bounds[0],2*bounds[1],.12,'779466'))
 d=output('Scenes',o.get('name','Layout'));save(d/'layout.json',o)
 return dict(file=build(d,'Scene',lines),layout=rel(d/'layout.json'),parts=sorted(set(a["kind"] for a in items)))
def make(tool,o):
 name=o.get('name') or tool
 if tool=='scene':return scene(o)
 if tool=='settlement':
  rng=random.Random(int(o.get('seed',7)));n=int(number(o.get('count',6),1,18));items=[]
  for i in range(n):
   x=(i%3-1)*7;y=(i//3-(math.ceil(n/3)-1)/2)*7
   items.extend([dict(kind='house',x=x,y=y),dict(kind=rng.choice(['pine','tree','rock']),x=x+2.9,y=y+.7,scale=.72),dict(kind=rng.choice(['bench','crate','flowers']),x=x-1.3,y=y-2.2)])
  return scene(dict(name=name,items=items))
 if tool=='character':
  rng=random.Random(int(o.get('seed',1)));files=[]
  for i in range(int(number(o.get('count',1),1,20))):
   a=dict(o)
   if i:a.update(coat=rng.choice(['315e79','96443c','57507a','557346','ae7832']),hair=rng.choice(['41241c','b37539','c6b6a0','532f28']),beard=rng.choice([True,False]))
   d=output('Characters',name);save(d/'recipe.json',a);files.append(build(d,name,character(a)))
  return dict(file=files[0],files=files)
 if tool=='part':
  k=o['kind'];lines=recipe(k);s=number(o.get('scale',1),.05,10)
  if o.get('tint'):lines=[tint(l,shade(o['tint'].strip('#'),.78+.07*(i%5))) for i,l in enumerate(lines)]
  d=output('Variants',name);save(d/'recipe.json',o)
  return dict(file=build(d,name,list(place(lines,0,0,0,0,s))),source=k)
 raise ValueError(tool)


def custom():
 return {p.parent.name:p for group,name in [('Characters','recipe'),('Variants','recipe'),('Reliefs','blocks')] for p in (LIB/group).glob('*/'+name+'.json') if p.resolve().is_relative_to((LIB/group).resolve()) and list(p.parent.glob('*.glb'))}
def reusable(k):
 if k in types:return recipe(k)
 path=custom().get(k)
 if not path:raise ValueError('Missing reusable part')
 obj=read(path)
 if path.parent.parent.name=='Characters':return character(obj)
 if path.parent.parent.name=='Variants':
  lines=recipe(obj['kind'])
  if obj.get('tint'):lines=[tint(l,shade(obj['tint'].strip('#'),.78+.07*(i%5))) for i,l in enumerate(lines)]
  return list(place(lines,0,0,0,0,number(obj.get('scale',1),.05,10)))
 return block_lines(obj)
def block_lines(obj):
 return [box('pixel_'+str(i),*(number(v,-20,20) for v in row[:6]),row[6]) for i,row in enumerate(obj['blocks'][:700])]
