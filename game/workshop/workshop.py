from forge import *
import argparse,sys,io
from functools import lru_cache
from PIL import ImageDraw
KINDS={'.glb':'Model','.sculta':'Source','.json':'Data',**{'.'+x:'Image' for x in ['png','jpg','jpeg','webp','bmp']},**{'.'+x:'Audio' for x in ['wav','ogg','mp3','flac']}}
def inspect(p):
 b=p.read_bytes()
 if b[:4]!=b'glTF' or len(b)!=int.from_bytes(b[8:12],'little') or b[16:20]!=b'JSON':raise ValueError('Malformed GLB')
 g=json.loads(b[20:20+int.from_bytes(b[12:16],'little')])
 if any('uri' in s for k in ('images','buffers') for s in g.get(k,[])):raise ValueError('Only self-contained GLBs supported')
 prim=[s for m in g['meshes'] for s in m['primitives']]
 a=g['accessors'];pos=[a[s['attributes']['POSITION']] for s in prim]
 dims=[round(max(x['max'][i] for x in pos)-min(x['min'][i] for x in pos),3) for i in range(3)]
 return dict(native=bool(g.get('skins') or g.get('animations')),nodes=len(g['nodes']),triangles=sum(a[s.get('indices',s['attributes']['POSITION'])]['count']//3 for s in prim),materials=len(g.get('materials',[])),localExtents=dims,groups=sorted(set(n.get('name','').split('_')[0] for n in g['nodes'])))
def import_file(name,b):
 p=Path(name);ext=p.suffix.lower()
 if ext not in KINDS or ext=='.json':raise ValueError('Use GLB, Sculta source, image or sound')
 if KINDS[ext]=='Image':
  with Image.open(io.BytesIO(b)) as im:
   if im.width*im.height>40000000:raise ValueError('40 MP maximum')
   im.verify()
 digest=hashlib.sha256(b).hexdigest()
 for f in LIB.rglob('*'+ext):
  if f.is_file() and f.stat().st_size==len(b) and hashlib.sha256(f.read_bytes()).hexdigest()==digest:return dict(file=rel(f),duplicate=True)
 dest=output('Imports',p.stem)/(safe(p.stem)+ext);dest.write_bytes(b)
 if ext=='.glb':
  try:inspect(dest)
  except Exception:dest.unlink();raise
 return dict(file=rel(dest))
@lru_cache(4096)
def describe(p,stamp,size):
 k=KINDS[p.suffix.lower()];info=dict(file=rel(p),name=p.stem,kind=k,group=p.relative_to(LIB).parts[0],bytes=size,time=stamp,sha=hashlib.sha256(p.read_bytes()).hexdigest())
 try:
  if k=='Model':info.update(inspect(p))
  if k=='Image':
   with Image.open(p) as im:info['pixels']=im.size
 except Exception as e:info['issue']=str(e)
 return info
def motion_setup(data):
 p=local(data['file'])
 if not p.resolve().is_relative_to((LIB/'Imports').resolve()) or p.suffix.lower()!='.glb':raise ValueError('Choose an imported GLB')
 sha=hashlib.sha256(p.read_bytes()).hexdigest()
 if sha!=data.get('sha') or inspect(p)['native']:raise ValueError('Source changed or has an authored rig')
 family=data.get('family')
 if family not in ('Tree','Shrub','Vegetation','Ball','Loose object','Fixed fixture or surface','Needs review'):raise ValueError('Unknown setup')
 source=data.get('from',family)
 if source!=family and not any(x['key']==source for x in read(LIB/'HearthBuild/catalog.json')['cards']):raise ValueError('Missing source')
 dest=ROOT/'motion-setups.json'
 setups=read(dest) if dest.exists() else {}
 setups[sha]=dict(family=family,**{'from':source})
 tmp=dest.with_suffix('.'+uuid.uuid4().hex+'.tmp')
 save(tmp,setups)
 tmp.replace(dest)
 return {'saved':True}
def catalog(o):
 setups=read(ROOT/'motion-setups.json') if (ROOT/'motion-setups.json').exists() else {}
 files=[];seen={}
 for p in LIB.rglob('*'):
  if not p.is_file() or p.suffix.lower() not in KINDS or not p.resolve().is_relative_to(LIB.resolve()):continue
  st=p.stat();a=describe(p,st.st_mtime,st.st_size).copy()
  if a['group']=='Imports' and a['sha'] in setups:a['motionSetup']=setups[a['sha']]
  if a['sha'] in seen:a['duplicate']=seen[a['sha']]
  seen[a['sha']]=a['file']
  thumb=ROOT/'thumbs'/(a['sha']+'.png')
  if thumb.exists():a['thumb']=rel(thumb)
  if o.get('q','').lower() in (a['file']+' '+' '.join(a.get('groups',[]))).lower() and o.get('kind',a['kind'])==a['kind']:files.append(a)
 return sorted(files,key=lambda x:-x['time'])
def icon(p,thumb=False,angle='iso'):
 if thumb and p.parent.name in ('Equipment','Capes') and p.parent.parent.name=='Wardrobe':angle='back'
 if angle not in ['iso','front','right','top','back','left']:raise ValueError('Invalid angle')
 if p.suffix!='.glb':raise ValueError('Select a model')
 src=p.with_suffix('.sculta')
 if p.parent==A:src=art_source(src.name)
 if not src.exists() or not (src.is_relative_to(ART) or src.relative_to(LIB).parts[0] in ['Characters','Scenes','Variants','Parts','Reliefs','Wardrobe','Meadow']):raise ValueError('Select a workshop model with Sculta source')
 if thumb:
  dest=ROOT/'thumbs'/(hashlib.sha256(p.read_bytes()).hexdigest()+'.png')
  dest.parent.mkdir(exist_ok=True)
 else:dest=output('Icons',p.stem)/(p.stem+'.png')
 cli=os.getenv('SCULTA_CLI') or next((Path(os.getenv('LOCALAPPDATA',''))/'npm-cache/_npx').glob('*/node_modules/sculta-3d/bin/sculta.mjs'),None)
 cmd=['node',str(cli)] if cli else ['sculta']
 r=subprocess.run(cmd+['render','--scene','--view',angle,'--size','384' if thumb else '768','--out',str(dest),str(src)],capture_output=True,timeout=90,creationflags=getattr(subprocess,'CREATE_NO_WINDOW',0))
 if r.returncode:raise ValueError('Renderer failed. Check the Sculta source.')
 im=Image.open(dest).convert('RGBA');ImageDraw.floodfill(im,(0,0),(0,0,0,0),thresh=40)
 ImageDraw.Draw(im).rectangle((0,0,60,20),fill=(0,0,0,0));im=im.crop(im.getbbox());s=max(im.size);bg=Image.new('RGBA',(s+24,s+24));bg.paste(im,((s+24-im.width)//2,(s+24-im.height)//2));bg.thumbnail((256,256) if thumb else (512,512));bg.save(dest)
 return rel(dest)
def motion(o):
 pace=number(o.get('speed',1.6),.2,5);amp=number(o.get('swing',.56),0,1.4);lift=number(o.get('lift',.12),0,.4)
 frames=[]
 for j in range(48):
  phase=j*math.tau/48;frame={}
  for side,sign in [('L',1),('R',-1)]:
   a=amp*math.sin(phase)*sign
   frame['arm'+side]=[round(a,5),0]
   frame['leg'+side]=[round(-a,5),round(.62*(math.cos(a)-1)+.172*abs(math.sin(a))-.046*math.sin(a)+lift*max(0,sign*math.cos(phase))**2,5)]
  frames.append(frame)
 p=output('Motion',o.get('name','Jog'))/'cycle.json';save(p,dict(speed=pace,swing=amp,lift=lift,frames=frames,units='X radians, Y offset in metres',rig='villager'))
 return dict(file=rel(p))
def vault_cards():
 import bridge
 sys.path.insert(0,str(bridge.GAME)) if str(bridge.GAME) not in sys.path else None
 import hearth_refs
 data=hearth_refs.refresh()
 return {'differences':len(data['issues']),'cards':{k:{'uri':v['uri'],'notes':v['notes'][:1800]} for k,v in data['cards'].items()}}

def run(tool,o):
 import bridge
 if tool=='reuse':return bridge.search(o.get('q',''))
 if tool=='game':return bridge.status()
 if tool=='publish':return bridge.publish(o)
 if tool=='vault-cards':return vault_cards()
 if tool=='motion-setup':return motion_setup(o)
 if tool=='template-catalog':return template_module().catalog()
 if tool=='template-save':return template_module().save(o['id'],o['changes'])
 if tool=='launch':
  if not bridge.EXE.is_file():raise ValueError('Hearth.exe missing')
  subprocess.Popen([str(bridge.EXE),'--build'],cwd=bridge.EXE.parent)
  return bridge.status()
 if tool in ('character','scene','part','settlement','motion','texture','depth','relief','icon'):
  topic={'character':'villager armor hair','motion':'villager motion','settlement':'house tree bench','texture':'texture grass stone','depth':'scene','relief':'relief','icon':'icon'}.get(tool,'')
  terms=' '.join([topic,str(o.get('name','')),str(o.get('kind','')),str(o.get('category','')),str(o.get('file',''))]+[str(i.get('kind','')) for i in o.get('items',[])])
  check=bridge.search(terms,8)
  r=generate(tool,o)
  r['reuseCheck']=check
  return r
 return generate(tool,o)
def generate(tool,o):
 if tool=='library':return dict(files=catalog(o),types=types,custom=list(custom()),slots=WARDROBE,exclusive=EXCLUSIVE,tones=SKIN,sets=read(ROOT/'sets.json'),materials=read(ROOT/'materials.json'))
 if tool=='audit':
  files=catalog(o);return dict(count=len(files),issues=[a for a in files if 'issue' in a],duplicates=[(a['file'],a['duplicate']) for a in files if 'duplicate' in a],large=[a['file'] for a in files if a.get('triangles',0)>50000])
 if tool=='icon':return dict(file=icon(local(o['file']),angle=o.get('view','iso')))
 if tool=='motion':return motion(o)
 if tool=='audio':return dict(files=catalog(dict(kind='Audio',q=o.get('q',''))))
 if tool in ['texture','depth']:
  from vision import process
  return process(tool,o)
 if tool=='relief':
  from vision import relief
  r=relief(o)
 else:r=make(tool,o)
 for f in r.get('files',[r['file']]):
  try:icon(local(f),True)
  except Exception as e:r['thumbnailWarning']=str(e)
 return r
TOOLS=['game','publish','reuse','launch','relief','library','audit','icon','motion','audio','texture','depth','scene','settlement','character','part','vault-cards','motion-setup','template-catalog','template-save']
def template_module():
 from bridge import GAME
 folder=str(GAME/'definitions')
 if folder not in sys.path:sys.path.insert(0,folder)
 import templates
 return templates

def main():
 parser=argparse.ArgumentParser(description='Hearth Workshop · pass JSON via --job file or stdin (-)')
 parser.add_argument('tool',choices=TOOLS+['import','thumbnails'])
 parser.add_argument('--job')
 parser.add_argument('--input')
 args=parser.parse_args()
 if args.tool=='thumbnails':
  for a in catalog({'kind':'Model'}):
   if not a.get('thumb'):
    try:icon(local(a['file']),True)
    except Exception as e:print(a['file'],str(e),file=sys.stderr)
  return
 o=(json.load(sys.stdin) if args.job=='-' else read(Path(args.job))) if args.job else {}
 if args.input:
  f=Path(args.input);r=import_file(f.name,f.read_bytes());o['image']=r['file']
 if args.tool=='relief' and 'boxes' not in o and o.get('items'):o['boxes']=[a['box'] for a in o['items'] if a.get('box')]
 if args.tool=='import' and not args.input:raise ValueError('Missing --input')
 print(json.dumps(r if args.tool=='import' else run(args.tool,o),indent=2))
if __name__=='__main__':
 try:main()
 except Exception as e:print(json.dumps({'error':str(e)}),file=sys.stderr);sys.exit(1)

