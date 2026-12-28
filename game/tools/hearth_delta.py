"""Local dependency signatures and deterministic recall for the Hearth reference index."""
from pathlib import Path
import hashlib,json,os,re,time
from collections import defaultdict
P=Path(__file__).resolve().parent.parent
V=P.parent/'Concept Vault'
C=V/'Catalog'
MEM=V/'Frog memory.md'
LOG=C/'Frog log.md'
MAP=C/'Dependency map.md'
RULES=V/'Frog lessons'
SHARED=('materials.json','sets.json')
CODE=('tools/hearth_delta.py','tools/hearth_refs.py','tools/handbook.py','tools/hearth_open.py')
def hashval(value):
    return hashlib.sha256(json.dumps(value,sort_keys=True,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
def sha(path):
    with path.open('rb') as s:return hashlib.file_digest(s,'sha256').hexdigest()
def snapshot(w, fingerprints=None, *, verify=False):
    """Return content hashes. Only routine lookups may reuse a previous hash."""
    files={}
    fresh={}
    def signature(path):
        # Use stat(path) for file identity. Windows DirEntry.stat omits the inode.
        st=os.stat(path)
        return [st.st_dev,st.st_ino,st.st_size,st.st_mtime_ns,st.st_ctime_ns]

    def record(path,key):
        if fingerprints is None:
            files[key]=sha(Path(path))
            return
        # Never attach a digest to a newer file if a writer races the read.
        for _ in range(3):
            stat=signature(path)
            saved=fingerprints.get(key)
            if not verify and saved and saved[0]==stat:
                files[key]=saved[1]
                fresh[key]=saved
                return
            value=sha(Path(path))
            if signature(path)==stat:
                files[key]=value
                fresh[key]=[stat,value]
                return
        raise RuntimeError('Changing reference input: '+key)

    def scan(folder,prefix):
        with os.scandir(folder) as entries:
            for entry in entries:
                name=entry.name
                if name.startswith('.') or name.endswith('.tmp'):continue
                if entry.is_dir():
                    if entry.is_symlink() or name=='node_modules' or (prefix=='vault/' and name=='Progress'):continue
                    scan(entry.path,prefix+name+'/')
                    continue
                if prefix.startswith('vault/') and not name.lower().endswith(('.md','.json')):continue
                if prefix.startswith('src/') and not name.endswith(('.rs','.wgsl','.json')) and name!='Cargo.toml':continue
                record(entry.path,prefix+name)

    for root,prefix in [(V,'vault/'),(P/'assets','assets/'),(P/'src','src/'),(w/'library','library/')]:
        if root.is_dir():scan(root,prefix)
    for root,names in [(P,CODE),(w,SHARED+('bridge.py','workshop.py'))]:
        for name in names:
            f=root/name
            if f.is_file():record(f,name)
    if fingerprints is not None:
        fingerprints.clear()
        fingerprints.update(fresh)
    return files
def scene_index(scene):
    geo=[hashval(g) for g in scene['geometry']]
    parts={}
    for key,i in scene['byKey'].items():
        model=scene['models'].get(str(i),[])
        pieces={str(row[0]):geo[row[0]] if type(row[0])==int and 0<=row[0]<len(geo) else 'missing' for row in model}
        parts[key]=(hashval([i,model,pieces]),list(pieces))
    return {'parts':parts,'motion':{k:hashval(v) for k,v in scene['motion'].items()}}
def graph(rows,contract,cards,states,scene,files):
    links=defaultdict(set)
    fingerprints={}
    global_sources=set(CODE+SHARED+('bridge.py','workshop.py','src/content/workshop/mod.rs','src/content/library/mod.rs','src/editor/build/categories.rs','library/HearthBuild/cards.png'))
    global_sources.update(f for f in files if f.startswith('src/') and f.endswith('/Cargo.toml'))
    # Include referenced project symbols as candidate dependencies, even in non-rendering modules.
    hits=defaultdict(set)
    for f in files:
        if not f.startswith('src/') or f.endswith('/Cargo.toml'):continue
        text=(P/f).read_text(encoding='utf8',errors='replace')
        for ident in re.findall(r'"([^"\n]{1,128})"|\bKind::(\w+)',text):
            hits[(ident[0] or ident[1]).casefold()].add(f)
    for k,row in rows.items():
        names=[k,*row['aliases']]
        paths=set(row['sources'])
        for f in list(paths):
            if f.startswith('library/Game/'):paths.add(f[len('library/Game/'):])
        if k in ('Hare','Workshop/Parts/bird/bird'):
            paths.update(('assets/models/creatures/wildlife/wildlife.glb','library/Creatures/wildlife/wildlife.glb','library/Creatures/wildlife/wildlife.sculta'))
        parts={};motions={}
        edges=set()
        for name in names:
            edges.add('id:'+name)
            for word in (name,name.rsplit('/',1)[-1],row['name']):
                paths.update(hits[word.casefold()])
                if word.lower() in scene['motion']:motions[word.lower()]=scene['motion'][word.lower()]
            if name in scene['parts']:
                parts[name],ids=scene['parts'][name]
                edges.update('mesh:'+i for i in ids)
                paths.add('src/content/workshop/scenes.rs')
        if motions:
            paths.update(('src/content/workshop/motion.rs','src/visuals/animation/mod.rs','src/entities/fauna/mod.rs','src/entities/fauna/art/mod.rs'))
            edges.update('motion:'+n for n in motions)
        if row['category'].endswith('/ Animals'):paths.add('src/entities/fauna/mod.rs')
        edges.update('state:'+n for n in row['states'])
        paths.add('vault/'+row['note'])
        edges.update(paths)
        for src in edges:links[src].add(k)
        fingerprints[k]=hashval([contract[k],[cards.get(n) for n in names],
            states.get(k),motions,parts,{f:files.get(f) for f in paths|global_sources}])
    for src in global_sources:links[src].update(rows)
    return {k:sorted(v) for k,v in sorted(links.items())},fingerprints
def affected(now,old):
    return sorted(k for k in set(now)|set(old) if now.get(k)!=old.get(k))
def impact(data,query):
    graph=data['links']
    q=query.lower().strip().replace('\\','/')
    matches=[k for k in graph if k.lower() in (q,'id:'+q,'state:'+q,'motion:'+q)]
    if not matches and q:matches=[k for k in graph if q in k.lower()]
    targets=sorted({n for k in matches for n in graph[k]})
    result=dict(matches=matches[:8],count=len(targets),assets=targets[:24])
    if len(targets)==1:
        result['depends_on']=[k for k,v in graph.items() if targets[0] in v and len(v)<len(data['cards']) and not k.startswith('mesh:')][:40]
    return result
def pages(render,write,errors,data,old,slug):
    rows=data['cards']
    def ref(k):
        return '[['+slug(k)+'|'+rows[k]['name']+']]'
    body='# Dependency map\n\n[[Frog memory]] · [[Reuse library]] · [[Motion library]]\n\nSelect an asset to inspect it. The lists below show shared inputs and source references. A code reference is a reason to check a card, not proof of in-game behavior.\n'
    for title,prefixes in [('Animation clips',('motion:',)),('Shared art',('assets/','library/')),('Code references',('src/',))]:
        body+='\n## '+title+'\n'
        for src,keys in data['links'].items():
            if not src.startswith(prefixes) or (len(keys)<2 and title=='Shared art'):continue
            body+='\n- `'+src+'` · '+str(len(keys))+' · '+', '.join(ref(k) for k in keys[:8])+(' …' if len(keys)>8 else '')+'\n'
    body+='\n## Lookup\n\nUse `python game/tools/hearth_refs.py impact Hare` or replace Hare with a source path, motion name or state. Use `mesh:768` for a geometry reference from the current export.\n'
    render(MAP,body+'\n','\n',write,errors)
    changed=affected(data['keys'],old.get('keys',{}))
    resolved=sorted(set(old.get('issues',[]))-set(errors))
    events=list(old.get('events',[]))
    if not events and LOG.is_file():
        saved=re.search(r'<!-- reference-history:([0-9a-f]+) -->',LOG.read_text(encoding='utf8'))
        if saved:
            try:events=json.loads(bytes.fromhex(saved[1]).decode('utf8'))[:25]
            except (ValueError,TypeError):events=[]
    # Carry a verified history across rebuilds. Never attribute a cause to a fix from timing alone.
    past=old.get('snapshot',{})
    inputs=[f for f in sorted(set(past)|set(old.get('_latest',{}))) if past.get(f)!=old['_latest'].get(f) and f not in ('vault/Catalog/Frog log.md','vault/Catalog/Dependency map.md')]
    if write and (changed or resolved or set(errors)!=set(old.get('issues',[]))):
        events.insert(0,dict(time=old['_run_time'],count=len(changed),sample=changed[:5],inputs=inputs[:4] if past else [],issues=len(errors),cleared=resolved[:3]))
    data['events']=events[:25]
    body='# Frog log\n\n[[Frog memory]] · [[Dependency map]]\n\nReference checks only. Browser playback, gameplay and artistic quality require separate evidence.\n\n## Open differences\n\n'
    def safe(x):return re.sub(r'[\[\]<>\\`\r\n]',' ',str(x))[:160]
    body+=('\n'.join('- '+safe(x) for x in errors[:20]) or 'None.')+'\n\n## Recent changes\n'
    for e in data['events']:
        body+='\n- '+e['time']+' · '+str(e['count'])+' affected · '+str(e['issues'])+' differences. '+', '.join(safe(k) for k in e['sample'])+'\n'
        for f in e.get('inputs',[]):body+='  - Input - '+safe(f)+'\n'
        for issue in e['cleared']:body+='  - Cleared · '+safe(issue)+'\n'
    body+='\n<!-- reference-history:'+json.dumps(data['events'],ensure_ascii=False).encode().hex()+' -->\n'
    render(LOG,body+'\n','\n',write,errors)
def lessons():
    out=[]
    for path in [MEM,*sorted(RULES.glob('*.md'))]:
        if not path.exists() or path.name.startswith("Review-"):continue
        for line in path.read_text(encoding='utf-8-sig').splitlines():
            m=re.fullmatch(r'- \[([a-zA-Z0-9 _,-]{1,100})\] (.{1,300})',line)
            if m:out.append([m[1].lower().split(),m[2]])
    return out
def reviewed(evidence,role):
    for path in sorted(RULES.glob('Review-*.md'),key=lambda p:p.stat().st_mtime_ns,reverse=True):
        try:
            raw=path.read_text(encoding='utf-8-sig')
            body,scope=raw.rsplit('\n\nScope\n\n    ',1)
            fields=json.loads(scope)
            if fields['evidence']!=evidence or fields['role']!=role:continue
            if fields['source']:
                name,digest=fields['source']
                source=(V.parent/name).resolve()
                if not source.is_relative_to(V.parent) or not source.is_file() or sha(source)!=digest:continue
            text=body.split('[[Frog memory]]\n\n',1)[1]
            if 0<len(text)<=300:return text
        except (ValueError,TypeError,KeyError,IndexError,OSError):continue
def recall(data,terms,assets,role):
    words=set(terms)|{x['id'].lower() for x in assets[:3]}
    scored=[]
    for tags,text in data.get('lessons',[]):
        hits=words.intersection(tags)
        if hits or role in tags:scored.append((len(hits)*3+int(role in tags),text))
    if assets:
        key=assets[0]['id']
        user=data['cards'][key]['notes']
        if user:scored.append((5,'Asset note for '+key+': '+' '.join(user.split())[:155]))
        for e in data.get('events',[]):
            if e['count']>5 or key not in e['sample']:continue
            if e['cleared']:scored.append((2,'Previously cleared reference issue: '+e['cleared'][0][:125]))
            break
    return [t for _,t in sorted(scored,reverse=True)[:2]]
