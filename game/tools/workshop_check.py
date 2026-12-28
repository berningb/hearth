"""Validate reviewed Workshop requirements against the installed browser's last QA run."""
from collections import Counter
from hashlib import sha256
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REGISTRY = ROOT.parent / 'Concept Vault/Catalog/Asset states.json'
LIB = Path(os.getenv('HEARTH_LIBRARY', ROOT / 'workshop/library'))
BUILD = LIB / 'HearthBuild'
KIT = 'Workshop/Game/assets/wildlife'

def read(path):
    return json.loads(path.read_bytes())

def digest(path):
    return sha256(path.read_bytes()).hexdigest()

def validate(reuse=(),hashes=None,scene_keys=None):
    def fingerprint(path):
        if hashes is not None:
            for root in (LIB.parent,ROOT):
                if path.is_relative_to(root):
                    key=path.relative_to(root).as_posix()
                    if key in hashes:return hashes[key]
        if path.name in ('ui.js', 'view.js') and not path.exists():
            path = path.parent / 'archive/browser' / path.name
        return digest(path)
    errors = []
    def check(ok, message):
        if not ok:
            errors.append(message)
    contract = read(REGISTRY)
    cards = {c['key']:c for c in read(BUILD/'catalog.json')['cards']}
    states = read(BUILD/'states.json')
    tested = read(BUILD/'coverage.json')
    expected = contract['assets']
    visible = dict(tested['visible'])
    check(len(visible)==len(tested['visible']), 'Repeated visible key')
    for name in ['ui.js','view.js','library/HearthBuild/catalog.json','library/HearthBuild/scenes.json','library/HearthBuild/states.json']:
        check(fingerprint(LIB.parent/name)==tested['hashes'].get(name), 'Stale browser QA for '+name)
    for key in sorted(set(visible)^set(expected)):
        errors.append(('Unreviewed asset ' if key in visible else 'Missing asset ')+key)
    refs = Counter(key for group in visible.values() for key in group)
    for key in sorted(set(refs)|(set(cards)-{KIT})):
        check(refs[key]==1 and key in cards, 'Missing, orphaned or repeated alias '+key)
    check(KIT not in visible and {'Hare','Workshop/Parts/bird/bird'}<=visible.keys(), 'Keep wildlife sources split')
    for name in ['hen','gobbler','courser','stag','pond_koi','pond_perch','pond_frog','pond_turtle']:
        check(sum(k.rsplit('/',1)[-1]==name for k in visible)==1,'Expected one live creature card for '+name)
    models = {c['file'] for c in cards.values() if c['file']}
    for path in LIB.rglob('*.glb'):
        rel = path.relative_to(LIB.parent).as_posix()
        check(rel in models, 'Unregistered Workshop model '+rel)
    for source in (ROOT/'assets').rglob('*'):
        if 'node_modules' in source.parts or source.suffix.lower() not in ('.glb','.sculta','.png','.jpg','.jpeg','.webp','.wav','.ogg','.mp3','.flac'):
            continue
        if source.suffix.lower()=='.sculta':
            mirror = next((q for q in (LIB/'Game/art').rglob(source.name) if q.is_file()), LIB/'Game/art'/source.name)
        else:
            mirror = LIB/'Game'/source.relative_to(ROOT)
        check(mirror.is_file() and fingerprint(source)==fingerprint(mirror),'Missing or stale game mirror '+str(source.relative_to(ROOT)))
    for name in models:
        check((LIB.parent/name).is_file(),'Missing source '+name)
    if scene_keys is None:scenes=read(BUILD/'scenes.json')
    for key,c in cards.items():
        if not c['file']:
            if scene_keys is None:
                idx=scenes['byKey'].get(key)
                present=idx is not None and scenes['models'].get(str(idx))
            else:present=bool(scene_keys.get(key))
            check(present, 'Missing 3D assembly '+key)
        if key!=KIT:
            check(bool(states.get(key)), 'No tested states '+key)
    seen = {}
    for key,aliases in visible.items():
        if key not in expected or key not in cards:
            continue
        item = expected[key]
        check(sorted(aliases)==sorted([key]+item.get('aliases',[])), 'Review changed aliases for '+key)
        path = cards[key]['file']
        if path and (LIB.parent/path).exists():
            h = fingerprint(LIB.parent/path)
            check(h==item.get('sha256'), 'Changed source needs review '+key)
            if h in seen:
                check({seen[h],key}=={'Chest','Pickup Jewelry box'},'Duplicate model '+seen[h]+' and '+key)
            else:
                seen[h]=key
        if key in reuse:continue
        actual = states.get(key,[])
        labels = [s[0] for s in actual]
        check(len(labels)==len(set(labels)) and all(labels),'Duplicate or empty state '+key)
        required=item['states']
        check(required and sorted(required)==sorted(('+' if timed else '')+name for name,timed,_ in actual),'State or playback mismatch '+key)
        check(any(s.startswith('+') for s in required) or bool(item.get('staticReason')), 'Missing static reason '+key)
        check(item.get('controls',{})==tested['controls'].get(key),'Missing or changed selectors '+key)
        for name,options in item.get('controls',{}).items():
            check(name and len(options)>1 and all(options),'Empty selector '+key)
    print(f'Workshop: {len(visible)} visible assets, {sum(len(states.get(k,[])) for k in visible)} states, {len(errors)} issues')
    return errors

def main():
    try:
        errors=validate()
    except (OSError, KeyError, ValueError, TypeError) as exc:
        raise SystemExit(f'Workshop evidence unavailable: {exc}') from exc
    if errors:
        raise SystemExit('\n'.join(errors[:20])+'\nSee Concept Vault/Catalog/Workshop acceptance.md')

if __name__=='__main__':
    main()
