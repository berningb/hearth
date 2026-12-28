"""Hearth reference catalog. No model calls, game publishing or approval writes."""
from pathlib import Path
import argparse,contextlib,hashlib,json,os,re,sys,time,uuid,io,msvcrt,threading
from urllib.parse import urlencode,quote
P=Path(__file__).resolve().parent.parent
V=P.parent/'Concept Vault'
C=V/'Catalog'
NOTES=C/'Assets'
W=Path(os.environ.get('HEARTH_WORKSHOP',P/'workshop')).resolve()
L=W/'library'
B=L/'HearthBuild'
CACHE=Path(os.environ['LOCALAPPDATA'])/'HearthReferences'
import hearth_delta as delta
INDEX=CACHE/'verified-v3.json'
MARK='<!-- hearth:editable -->'
sys.path.insert(0,str(W))
import bridge
def read(path):return json.loads(path.read_text(encoding='utf-8-sig'))
def digest(text):return hashlib.sha256(text.encode()).hexdigest()
def slug(key):
    return 'H-'+re.sub('[^a-z0-9]+','-',key.lower()).strip('-')[:70].rstrip('-')+'-'+digest(key)[:8]
def uri(path):return 'obsidian://open?'+urlencode({'vault':V.name,'file':path.relative_to(V).as_posix()},quote_via=quote)
def preview(key,state=''):
    return 'hearth-preview://open/'+digest(key+'\0'+state)[:24]
def put(path,text,old=None):
    path.parent.mkdir(exist_ok=True,parents=True)
    if old==text:return
    tmp=path.with_name('.'+uuid.uuid4().hex+'.tmp')
    try:
        tmp.write_text(text,encoding='utf8',newline='')
        if old is not None and (not path.is_file() or path.read_text(encoding='utf8')!=old):raise RuntimeError('Concurrent edit: '+path.name)
        if old is None:tmp.rename(path)
        else:os.replace(tmp,path)
    finally:tmp.unlink(missing_ok=True)
def store(path,obj):
    raw=json.dumps(obj,ensure_ascii=False,separators=(',',':'))
    put(path,raw,path.read_text(encoding='utf8') if path.exists() else None)
@contextlib.contextmanager
def guard():
    CACHE.mkdir(exist_ok=True,parents=True)
    with (CACHE/'catalog.lock').open('a+b') as f:
        deadline=time.monotonic()+35
        while True:
            try:
                f.seek(0);msvcrt.locking(f.fileno(),msvcrt.LK_NBLCK,1)
                break
            except OSError:
                if time.monotonic()>deadline:raise TimeoutError('Reference lock busy')
                time.sleep(.075)
        yield
def tokens(text):
    vals=re.findall('[a-z0-9]+',re.sub('([a-z])([A-Z])',r'\1 \2',text).lower())
    return {s for s in vals if len(s)>1}|{s[:-1] for s in vals if len(s)>3 and s.endswith('s')}
def stamp():
    return delta.hashval(delta.snapshot(W))
def render(path,body,default,write,issues):
    if path.is_symlink() or not path.resolve().is_relative_to(C.resolve()):
        issues.append('Unexpected link at '+path.name)
        return ''
    head='<!-- hearth:generated '+digest(body)+' -->\n'+body+MARK
    old=path.read_text(encoding='utf8') if path.exists() else None
    tail=default
    if old is not None:
        generated,sep,tail=old.partition(MARK)
        first,_,content=generated.partition('\n')
        if not sep or MARK in tail or first!='<!-- hearth:generated '+digest(content)+' -->':
            issues.append('Protected edit or missing boundary: '+path.name)
            return tail
    if head+tail!=old:
        if write:put(path,head+tail,old)
        else:issues.append(('Missing ' if old is None else 'Outdated ')+path.name)
    return tail
def preview_states(contract):
    states=read(B/'states.json')
    # Native previews can add poses beyond the legacy exported clip set.
    for key,entry in contract.items():
        rows=states.setdefault(key,[])
        names={row[0] for row in rows}
        for state in entry['states']:
            label=state.removeprefix('+')
            if label not in names:rows.append([label,state.startswith('+'),'Library preview'])
    return states

def build(write,old,fileset,full=False):
    errors=[]
    contract=read(C/'Asset states.json')['assets']
    cards={r['key']:r for r in read(B/'catalog.json')['cards']}
    states=preview_states(contract)
    if not contract or not cards or not states:raise ValueError('Empty catalog')

    if len(cards)!=len(read(B/'catalog.json')['cards']):
        from collections import defaultdict
        copies=defaultdict(set)
        for card in read(B/'catalog.json')['cards']:copies[card['key']].add((card['name'],card.get('file')))
        for k,variants in copies.items():
            if len(variants)>1:errors.append('Conflicting catalog identity '+k)
    rows={};byname={};groups={};seen=set()
    for key,item in contract.items():
        name=slug(key)
        if name in seen:raise ValueError('ID collision '+name)
        seen.add(name)
        for a in [key,*item.get('aliases',[])]:
            if a.casefold() in byname and byname[a.casefold()]!=key:errors.append('Duplicate alias '+a)
            byname[a.casefold()]=key
        if key not in cards:errors.append('Missing catalog ID '+key);continue
        c=cards[key];label=c['name'];category=c['section']+' / '+c['category']
        keys=[key,*item.get('aliases',[])]
        paths=[]
        for k in keys:
            f=cards.get(k,{}).get('file')
            if not f:continue
            model=(W/f).resolve()
            if not model.is_relative_to(L.resolve()):errors.append('Invalid model '+f);continue
            model=L/model.relative_to(L.resolve())  # Keep Workshop-relative paths across the vault junction.
            sources=[model,model.with_suffix('.sculta')]
            if model.parent==L/'Game/assets':
                sources.append(L/'Game/art'/(model.stem+'.sculta'))
                sources.extend(sorted((L/'Game/art').rglob(model.stem+'.sculta')))
            for file in sources:
                if file.is_file() and file not in paths:paths.append(file)
        doc=NOTES/(name+'.md')
        groups.setdefault(category,[]).append((label,key,name))
        body=f'# {label}\n\n[[Reuse library]] · {category} · [Open in Hearth]({preview(key)})\n\n**Game ID** `{key}`  \n**Reference** `{name}`\n'
        if len(keys)>1:body+='\n**Source aliases** '+', '.join('`'+s+'`' for s in keys[1:])+'\n'
        if paths:body+='\n## Source files\n\n'+''.join(f'- [{f.relative_to(W).as_posix()}](<{f.as_uri()}>)\n' for f in paths)
        body+='\n## Preview states\n\n'
        for title,timed,origin in states.get(key,[]):
            body+=f'- [{title}]({preview(key,title)}) · '+('Motion' if timed else 'Still')+' · '+origin+'\n'
        if item.get('staticReason'):body+='\n'+item['staticReason']+'\n'
        for control,opts in item.get('controls',{}).items():body+='\n**'+control+'** '+', '.join(opts)+'\n'
        body+='\n## Reuse notes\n\nEdit below this line. Include search terms, fitting advice and related asset links.\n\n'
        # Sync must never resurrect an asset removed in Obsidian.
        known = key in old.get('cards',{})
        if known and not doc.exists():
            errors.append('Removed asset note retained as missing: '+doc.name)
            tail=''
        else:
            tail=render(doc,body,'\n\n',write,errors).strip()
        rows[key]=dict(name=label,category=category,aliases=keys[1:],note=doc.relative_to(V).as_posix(),uri=uri(doc),notes=tail,states=[a[0] for a in states.get(key,[])],sources=[p.relative_to(W).as_posix() for p in paths])
    for doc in NOTES.glob('*.md'):
        if doc.stem not in seen:errors.append('Unmapped note retained: '+doc.name)
    body='# Reuse library\n\n[[Motion library]] · [[Reference workflow]] · [[Workshop acceptance]] · [[Asset catalog]]\n\n'+str(len(rows))+' reviewed assets. Select a record for source files, states and editable notes.\n'
    for cat,entries in sorted(groups.items()):
        body+='\n## '+cat+'\n\n'+''.join(f'- [[{name}|{title}]] · `{key}`\n' for title,key,name in sorted(entries))
    render(C/'Reuse library.md',body+'\n','\n',write,errors)
    actions={}
    for key,row in rows.items():
        for label,timed,origin in states.get(key,[]):
            if timed:actions.setdefault(label,[]).append((origin,row['name'],key))
    motion='# Motion library\n\n[[Reuse library]] · [[Reference workflow]]\n\nChoose an action, then click an asset to inspect its state in Hearth. The source label distinguishes game motion from staged examples.\n\n'
    motion+=' · '.join(f'[[#{label}|{label}]]' for label in sorted(actions,key=str.casefold))+'\n'
    for label in sorted(actions,key=str.casefold):
        motion+='\n## '+label+'\n'
        for origin in sorted({o for o,n,k in actions[label]}):
            names=[(n,k) for o,n,k in actions[label] if o==origin]
            motion+='\n**'+origin+'**  \n'+' · '.join(f'[{n}]({preview(k,label)})' for n,k in sorted(names))+'\n'
    render(C/'Motion library.md',motion+'\n','\n',write,errors)
    previous=old.get('snapshot',{})
    scene_key='library/HearthBuild/scenes.json'
    scene=old.get('scene') if not full and previous.get(scene_key)==fileset.get(scene_key) and previous.get('tools/hearth_delta.py')==fileset['tools/hearth_delta.py'] else None
    if not scene:scene=delta.scene_index(read(B/'scenes.json'))
    links,keys=delta.graph(rows,contract,cards,states,scene,fileset)
    reuse={k for k in keys if old.get('keys',{}).get(k)==keys[k]} if not full and not old.get('issues') else set()
    extra=dict(keys=keys,links=links,scene=scene,lessons=delta.lessons(),checked=len(keys)-len(reuse),reused=len(reuse))
    dict_proxy=dict(cards=rows,**extra)
    delta.pages(render,write,errors,dict_proxy,dict(old,_latest=fileset),slug)
    extra['events']=dict_proxy['events']
    notes=[]
    for f in V.rglob('*.md'):
        if V/'Progress' in f.parents or NOTES in f.parents or delta.RULES in f.parents or any(a.startswith('.') for a in f.relative_to(V).parts) or f.name in ('Dependency map.md','Frog log.md','Frog memory.md','Motion library.md','Reuse library.md','Native modules.md','Regression tests.md'):continue
        text=f.read_text(encoding='utf-8-sig')
        for section in re.split('(?m)^## ',text):
            if section.strip():notes.append([f.relative_to(V).as_posix(),section.splitlines()[0][:90],sorted(tokens(section))])
    files=[]
    for folder in [L,P/'assets']:
        for f in folder.rglob('*'):
            if f.suffix.lower() not in ('.sculta','.glb','.png','.jpg','.webp','.wav','.mp3','.ogg','.flac','.jpeg','.bmp','.json') or B in f.parents or 'node_modules' in f.parts or not f.is_file():continue
            st=f.stat()
            tags=bridge.tags(f,fileset.get(f.relative_to(W if folder==L else P).as_posix(),st.st_mtime_ns),st.st_size)
            files.append([f.relative_to(W if folder==L else P).as_posix(),sorted(tokens(tags))])
    import handbook
    with contextlib.redirect_stdout(io.StringIO()) as out:
        try:handbook.check({f:f.read_text(encoding='utf-8-sig') for f in V.rglob('*.md') if not any(k.startswith('.') for k in f.relative_to(V).parts)})
        except SystemExit:errors.extend(out.getvalue().splitlines()[:-1])
    return dict(cards=rows,notes=sorted(notes),files=sorted(files),issues=errors,**extra)
def cached_index():
    try:
        doc=read(INDEX)
        seal=doc.pop('seal',None)
        if seal==delta.hashval(doc):return doc
    except (OSError,ValueError,TypeError,AttributeError):pass
    return {}
def refresh(force=False, *, verify=False):
    with guard():
        old=cached_index()
        fingerprints=old.get('fingerprints',{}).copy()
        before=delta.snapshot(W,fingerprints,verify=force or verify)
        if not force and old.get('snapshot')==before:
            if fingerprints!=old.get('fingerprints'):
                old['fingerprints']=fingerprints
                store(INDEX,dict(old,seal=delta.hashval(old)))
            return dict(old,checked=0,reused=len(old['cards']),warm=True)
        old['_run_time']=time.strftime('%Y-%m-%d %H:%M:%S')
        for _ in range(3):
            data=build(True,old,before,force)
            after=delta.snapshot(W,fingerprints,verify=force or verify)
            if after==before:break
            before=after
        else:raise RuntimeError('Catalog is changing. Retry after the current export.')
        data.update(snapshot=after,stamp=delta.hashval(after),fingerprints=fingerprints)
        store(INDEX,dict(data,seal=delta.hashval(data)))
        return data
def search(query,data=None,role=None):
    data=data or refresh()
    terms=tokens(query)-set('the and for from item using new with will before create build make review find in to on at draft asset game model check test all this that reuse geometry code about short local inspect compare analyze of or files file workshop hearth which named source is related candidate return referenced id only please provide output list exactly answer existing can could would should one give me we our suitable possible name matching suggest scene use reusable parts design looking build new needed if how what appropriate references reference result results'.split())
    if not terms:terms=tokens(query)
    expanded=set(terms)
    for family in bridge.ALIASES+['cat kitten feline quadruped hare rabbit','dog canine quadruped courser','pony horse courser','sofa couch']:
        if tokens(family)&terms:expanded.update(tokens(family))
    def rank(t,extra=()):
        t=tokens(t)
        return len(t&terms)*50+len(t&expanded)*3+len(terms&set(extra))*6
    def top(items,n):
        return [v for score,k,v in sorted(items,key=lambda x:(-x[0],x[1]))[:n] if score]
    assets=[]
    for key,c in data['cards'].items():
        a=rank(key+' '+c['name']+' '+' '.join(c['aliases']),tokens(c['notes']+' '+c['category']+' '+' '.join(c['states'])))
        if terms&tokens(c['notes']):a+=20
        if key.lower()==query.strip().lower() or slug(key) in query.lower():a+=500
        if key.startswith('Pickup ') and not terms.intersection(tokens('food meat drops inventory carcass pickup whole loot resource')) and not terms.intersection(tokens(key+' '+c['name'])):continue
        if a:assets.append((a,key,dict(id=key,name=c['name'],match='direct' if terms&tokens(key+' '+c['name']) else 'related',note=Path(c['note']).stem)))
    files=top(((rank(Path(f).stem,t),f,f) for f,t in data['files']),4)
    notes=top(((rank(Path(f).stem+' '+title,t)+len(expanded&set(t))+(5 if 'Creatures' in title and 'hare' in expanded else 0),f,f+'#'+title) for f,title,t in data['notes'] if not f.endswith('Reference workflow.md')),2)
    selected=top(assets,4)
    result=dict(assets=selected,files=files,notes=notes,differences=len(data['issues']))
    if role:
        result['memory']=delta.recall(data,terms,selected,role)
        signatures=[data['keys'][a['id']] for a in selected]
        result['evidence']=delta.hashval([signatures,[data['snapshot'].get(x) for x in files],
            [data['snapshot'].get('vault/'+n.split('#')[0]) for n in notes],data['issues']])
        reviewed=delta.reviewed(result['evidence'],role) if not data['issues'] else None
        if reviewed:result['reviewed']=reviewed
    return result
def check(full=False):
    with guard():
        cached=cached_index()
        before=delta.snapshot(W)
        current=cached.get('snapshot')==before
        if current and not full:
            data=dict(cached,checked=0,reused=len(cached['cards']))
        else:data=build(False,cached,before,full)
        errors=data['issues']
        if not current:errors.append('Stale or missing index. Run sync.')
        if full and current and any(cached.get(k)!=data[k] for k in ('cards','files','notes','keys','links','lessons')):errors.append('Index differs from full scan')
        print(f"{len(data['cards'])} assets, {sum(len(c['states']) for c in data['cards'].values())} states, {len(errors)} differences | {data['checked']} checked, {data['reused']} cached")
        if errors:
            print('\n'.join(errors[:15]));sys.exit(1)
if __name__=='__main__':
    args=argparse.ArgumentParser()
    args.add_argument('command',choices=['sync','check','search','impact','watch'])
    args.add_argument('terms',nargs='*')
    args.add_argument('--full',action='store_true')
    args.add_argument('--role')
    a=args.parse_args()
    if a.command in ('sync','check'):
        import subprocess
        result = subprocess.run(['node', str(P/'assets/icons/painted/additions.cjs'), '--'+a.command])
        if result.returncode:
            sys.exit(result.returncode)
    if a.command=='check':check(a.full)
    elif a.command=='sync':
        result=refresh(a.full,verify=True)
        print(len(result['cards']),'assets,',len(result['files']),'files,',len(result['issues']),'differences |',result['checked'],'checked,',result['reused'],'cached')
        if result['issues']:print(*result['issues'][:8],sep='\n');sys.exit(1)
    elif a.command=='watch':
        from hearth_watch import watch
        watch()
    elif a.command=='impact':print(json.dumps(delta.impact(refresh(),' '.join(a.terms))))
    else:print(json.dumps(search(' '.join(a.terms),role=a.role)))
