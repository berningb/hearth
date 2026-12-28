"""Index current game art. Never overwrite modified Workshop assets."""
from bridge import GAME
from forge import *
from concurrent.futures import ThreadPoolExecutor
def sync():
 for p in (GAME/'assets').rglob('*'):
  if 'node_modules' in p.parts or not p.is_file():continue
  ext=p.suffix.lower()
  if ext not in ('.png','.glb','.sculta'):continue
  if ext=='.sculta':
   existing=next((q for q in (LIB/'Game/art').rglob(p.name) if q.is_file()),None)
   dst=existing or (LIB/'Game/art'/p.name)
  else:
   dst=LIB/'Game'/p.relative_to(GAME)
  if dst.exists():
   if dst.read_bytes()!=p.read_bytes():print('Local version differs',dst)
  else:
   dst.parent.mkdir(exist_ok=True,parents=True);shutil.copy2(p,dst)
def split(src):
 groups={}
 for l in src.read_text().splitlines():
  m=re.match(r'^(\w+)\s*=',l)
  if m:groups.setdefault(m[1].split('_')[0],[]).append(l)
 for k,ls in groups.items():
  dest=LIB/'Parts'/k/(k+'.sculta')
  if dest.exists():continue
  dest.parent.mkdir(exist_ok=True,parents=True)
  dest.write_text('units("m")\n'+'\n'.join(ls)+'\n')
def render(p):
 from workshop import icon
 try:
  if not p.with_suffix('.glb').exists() and p.parent.parent.name=='Parts':sculta(p)
  asset=A/(p.stem+'.glb')
  meadow=A/'meadow'/(p.stem+'.glb')
  f=asset if p.is_relative_to(ART) and asset.is_file() else meadow if p.is_relative_to(ART) and meadow.is_file() else p.with_suffix('.glb')
  if f.is_file() and not (ROOT/'thumbs'/(hashlib.sha256(f.read_bytes()).hexdigest()+'.png')).exists():icon(f,True)
 except Exception as e: print(p.name,str(e)[:110],flush=True)
if __name__=='__main__':
 sync()
 for n in 'forestkit lakebed groundItems wildlife waterkit stovekit palisade curves blood roofkit wallkit windowkit corners fortparts fortkit hawk'.split():
  src=art_source(n)
  if src.is_file():split(src)
 with ThreadPoolExecutor(3) as pool:list(pool.map(render,[*ART.rglob('*.sculta'),*(LIB/'Parts').glob('*/*.sculta')]))
