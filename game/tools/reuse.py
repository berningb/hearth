"""Find reusable art before starting a Hearth task. Reads both catalogs without copying."""
from pathlib import Path
import os,sys,json
root=Path(__file__).resolve().parent.parent
workshop=Path(os.getenv('HEARTH_WORKSHOP',Path(__file__).resolve().parent.parent/'workshop'))
os.environ['HEARTH_PROJECT']=str(root)
sys.path.insert(0,str(workshop))
if not (workshop/'bridge.py').is_file():sys.exit('Set HEARTH_WORKSHOP to the Workshop installation directory')
from bridge import search
if __name__=='__main__':
 if len(sys.argv)<2:sys.exit('Usage: python game/tools/reuse.py "parts to find"')
 result=search(' '.join(sys.argv[1:]))
 result['library']=str(workshop)
 from hearth_refs import search as references
 result['references']=references(result['query'])
 print(json.dumps(result,indent=2))
