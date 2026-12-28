"""Hearth catalog search and reversible publishing. No writes to game source or saves."""
from forge import *
from PIL import Image
from functools import lru_cache
PROJECT=Path(__file__).resolve().parents[2]
GAME=Path(os.getenv('HEARTH_PROJECT',PROJECT/'game'))
EXE=Path(os.getenv('HEARTH_EXE',PROJECT/'Hearth.exe'))
PACK=EXE.parent/'HearthPack'
SLOTS={**{f'studio{i}':'.glb' for i in range(1,5)},'villager':'.glb','grass':'.png','path':'.png','sand':'.png'}
ALIASES=['animals animal wildlife stag courser hare bird hen gobbler goblin frog turtle koi perch shoal','horse courser','deer stag','gobbler turkey','goblin warrior','chicken hen','rabbit hare','grass sedge meadow','rock pebbles rocks','villager npc human farmer person character hero','wood timber planks wooden','chest trunk storage pixchest','lantern lamp light pixlantern','tree pine fir maple forest','blade sword weapon','table chair desk bench furniture','crate box container','rock stone boulder','armor armour helmet breastplate boots gloves','home house cottage building','grass meadow turf lawn','water lake river pond','bow longbow archery','hair beard face head','jog walk run sprint cycle motion animation','floor tile path paving','wall brick masonry','woodcut axe hatchet','fish shoal']
def words(s):
 return {v for v in re.findall('[a-z]+',s.lower()) if len(v)>1 and v not in ('the','new','and','for','with','make','build','create','game','model','hearth')}
@lru_cache(2048)
def tags(p,stamp,size):
 if size>32_000_000:return ''
 try:
  if p.suffix=='.glb':
   with p.open('rb') as f:
    head=f.read(20);n=int.from_bytes(head[12:16],'little')
    if n>12_000_000:return ''
    data=json.loads(f.read(n))
   return ' '.join(x.get('name','') for x in data['nodes'])
  if p.suffix=='.sculta':return ' '.join(re.findall(r'^(\w+)\s*=',p.read_text(encoding='utf8'),re.M))
  if p.name=='recipe.json':
   a=read(p);return ' '.join(str(a.get(k,'')) for k in ('name','kind','hat','gear','beard'))
 except (OSError,KeyError,ValueError,TypeError,AttributeError):pass
 return ''
def search(q,limit=16):
 keys=words(q);expanded=keys.copy()
 for a in list(keys):
  if a.endswith('s'):expanded.add(a[:-1])
 for group in ALIASES:
  if words(group)&expanded:expanded.update(words(group))
 hits=[]
 for root in [GAME/'assets',LIB]:
  for p in root.rglob('*'):
   if not p.is_file() or 'node_modules' in p.parts or p.suffix.lower() not in ('.png','.jpg','.jpeg','.glb','.sculta','.wav','.ogg','.mp3','.webp','.json','.flac'):continue
   st=p.stat();base=words(p.stem);alltags=base|words(str(p.relative_to(root)))|words(tags(p,st.st_mtime_ns,st.st_size))
   found=alltags&expanded
   if not found:continue
   score=10*len(base&keys)+4*len(found&keys)+3*len(base&expanded)+len(found)
   hits.append((score,dict(file=rel(p) if root==LIB else str(p),matches=sorted(found),source='Workshop' if root==LIB else 'Hearth')))
 hits.sort(key=lambda h:-h[0])
 return dict(query=q,project=str(GAME),projectAvailable=(GAME/'assets').is_dir(),count=len(hits),matches=[v for _,v in hits[:limit]],recipes=[k for k in types if k in expanded])
def status():
 data={}
 for slot,ext in SLOTS.items():
  f=PACK/(slot+ext);meta=f.with_suffix('.json')
  if f.is_file():
   try:
    m=read(meta);data[slot]=m['file'] if m.get('target')==f.name and hashlib.sha256(f.read_bytes()).hexdigest()==m['hash'] else 'External file'
   except (OSError,KeyError,ValueError):data[slot]='External file'
 return dict(game=str(EXE),available=EXE.is_file(),slots=data)
def publish(o):
 slot=o['slot']
 if slot not in SLOTS:raise ValueError('Unknown game slot')
 if not EXE.is_file():raise ValueError('Game unavailable. Check HEARTH_EXE.')
 PACK.mkdir(exist_ok=True);dest=PACK/(slot+SLOTS[slot]);meta=dest.with_suffix('.json')
 if dest.is_symlink() or meta.is_symlink() or PACK.is_symlink() or PACK.is_junction():raise ValueError('Use a regular game pack directory')
 source=o.get('file');payload=None
 if source:
  p=local(source)
  if p.stat().st_size>16*1024*1024:raise ValueError('16 MB maximum')
  if dest.suffix=='.png':
   import io
   with Image.open(p) as im:
    if max(im.size)>2048:raise ValueError('Use an image up to 2048 pixels wide and high')
    buf=io.BytesIO();im.convert('RGB').save(buf,format='PNG');payload=buf.getvalue()
  else:
   if p.suffix!='.glb' or p.relative_to(LIB).parts[0] not in ('Parts','Characters','Variants','Reliefs','Scenes'):raise ValueError('Choose a Workshop-generated model')
   from workshop import inspect
   inspect(p)
   payload=p.read_bytes();g=json.loads(payload[20:20+int.from_bytes(payload[12:16],'little')]);nodes=g['nodes']
   if not 1<=len(nodes)<=2048 or any('mesh' not in n or n.get('children') for n in nodes):raise ValueError('Use 1–2048 flat mesh nodes')
   if sum(g['accessors'][m['primitives'][0]['attributes']['POSITION']]['count'] for m in g['meshes'])>500000:raise ValueError('Too many vertices')
   if slot=='villager' and (not all(n['name'].startswith('villager_') for n in nodes) or {n['name'].split('_')[1] for n in nodes}!={'body','head','armL','armR','legL','legR'}):raise ValueError('Use a Character maker model with the villager rig')
  metadata=dict(file=rel(p),hash=hashlib.sha256(payload).hexdigest(),target=dest.name)
 if dest.exists():
  d=PACK/'History'/uuid.uuid4().hex;d.mkdir(parents=True)
  shutil.copyfile(dest,d/dest.name)
  if meta.is_file():shutil.copyfile(meta,d/meta.name)
 if payload is None:
  if o.get('reset') is not True:raise ValueError('Choose a file or explicitly reset the slot')
  dest.unlink(missing_ok=True);meta.unlink(missing_ok=True)
 else:
  tmp=PACK/(uuid.uuid4().hex+'.tmp');tmp.write_bytes(payload);tmp.replace(dest)
  tmp=PACK/(uuid.uuid4().hex+'.tmp');save(tmp,metadata);tmp.replace(meta)
 return status()

