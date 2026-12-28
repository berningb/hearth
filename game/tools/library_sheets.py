"""Generate Library sheets from the opt-in, unscaled Hearth studio export."""
import argparse,ctypes,json
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont

render=ctypes.CDLL(str(Path(__file__).resolve().parent.parent/"work/sheet_raster.dll")).render
render.argtypes=[ctypes.c_void_p,ctypes.c_size_t,ctypes.c_size_t,ctypes.c_void_p,ctypes.c_size_t]
render.restype=None

def load(path):
    a=np.fromfile(path,dtype=[('xyz','<f4',(3,3)),('color','u1',(3,))])
    if not len(a) or not np.isfinite(a['xyz']).all():raise ValueError(str(path))
    c=a['color']/255.
    return a['xyz'].astype('f4'),np.where(c<=.04045,c/12.92,((c+.055)/1.055)**2.4)

def rgb(c):
    return np.clip(np.where(c<.0031308,12.92*c,1.055*c**(1/2.4)-.055)*255+.5,0,255).astype('uint8')

def project(f,a,e):
    a,e=np.radians([a,e]);s,c=np.sin(a),np.cos(a);u,v=np.sin(e),np.cos(e)
    return f@np.array([[c,0,-s],[u*s,-v,u*c],[v*s,u,v*c]]).T

def drawmesh(canvas,f,col,box,a,e,k,focus=None):
    x,y,w,h=box
    p=project(f,a,e)
    mid=(p.min((0,1))+p.max((0,1)))/2 if focus is None else project(np.array(focus),a,e)
    p=(p-mid)*k+[w/2,h/2,0]
    norm=np.cross(p[:,1]-p[:,0],p[:,2]-p[:,0])
    norm/=np.maximum(1e-10,np.linalg.norm(norm,axis=1)[:,None])
    norm*=np.where(norm[:,2:3]<0,-1,1)
    light=np.maximum(0,norm@[-.55,-.72,.42])
    shade=.55+.62*light-.14*norm[:,1]
    colors=rgb(col*shade[:,None]+(.045*light**8)[:,None])
    assert canvas.flags.c_contiguous and canvas.shape==(h,w,3)
    triangles=np.ascontiguousarray(np.column_stack((p.reshape(-1,9),colors)),dtype='f4')
    render(canvas.ctypes.data,w,h,triangles.ctypes.data,len(triangles))

def terrain_samples(f,col,key):
    # Sample the block faces in town_land::preview at the four-tile atlas scale.
    # These fragments exist only in the rasterizer. Bounds and counts use the export.
    root=Path(__file__).resolve().parents[2]
    texture,tint={'Sand':('sand.png',[1.55,1.38,1.26]),
                  'Water':('sand.png',[.18,.78,1.08]),
                  'Path':('path.png',[1.18,1.13,1.04])}.get(key,('grass.png',[1,1,1]))
    src=root/'Concept Vault/Library/Textures'/texture
    if not src.exists():
        src=root/'game/assets'/('house/floor7.png' if key=='Path' else texture)
    tex=np.asarray(Image.open(src).convert('RGB'))/255
    tiles=3 if key in ('Raise','Dig') else 1
    mask=np.all(rgb(col)==([46,199,255] if key=='Water' else [255,255,255]),axis=1)
    assert mask.sum()==12*tiles**2
    fs=[f[~mask]];cs=[col[~mask]]
    for pair in f[mask].reshape(-1,2,3,3):
        lo=pair.min((0,1));hi=pair.max((0,1))
        u,v=np.flatnonzero(hi>lo)
        if u==1:u,v=v,u
        # Preserve the source plane, sampling at regular cell centres.
        nx=24 if tiles==1 else 12
        ny=nx if v!=1 else 4
        i,j=np.meshgrid(np.arange(nx),np.arange(ny))
        uv=(np.column_stack([i.ravel(),j.ravel()])[:,None,:]+np.array([[0,0],[1,0],[1,1],[0,0],[1,1],[0,1]]))/[nx,ny]
        xyz=np.broadcast_to(lo,(*uv.shape[:2],3)).copy()
        xyz[:,:,[u,v]]+=uv*(hi-lo)[[u,v]]
        origin=np.clip(np.floor(((hi+lo)[[0,2]]*.5+.5)*tiles),0,tiles-1)
        ij=((origin+uv.mean(1))/4*np.array(tex.shape[1::-1])).astype(int)
        base=np.clip(tex[ij[:,1],ij[:,0]]*tint,0,1)
        fs.append(xyz.reshape(-1,3,3))
        cs.append(np.repeat(np.where(base<=.04045,base/12.92,((base+.055)/1.055)**2.4),2,axis=0))
    return np.concatenate(fs),np.concatenate(cs)

def plate(path,out,card,S):
    name=card['name']
    hen=card['key']=='Workshop/Game/assets/hen'
    f,col=load(path);size=np.ptp(f,axis=(0,1))
    triangle_count=len(f)
    if card['textured']:f,col=terrain_samples(f,col,card['key'])
    paper='#F7F3E9';ink='#173B34';red='#AB482A';rule='#B4B7A7'
    im=Image.new('RGB',(1600*S,1100*S),paper);d=ImageDraw.Draw(im)
    def txt(x,y,t,sz=15,font='consolab',color=ink,anchor='lm'):
        d.text((x*S,y*S),t,font=ImageFont.truetype('C:/Windows/Fonts/'+font+'.ttf',round(S*sz)),fill=color,anchor=anchor)
    def rect(x,y,w,h,c):
        d.rectangle((x*S,y*S,(x+w)*S-1,(y+h)*S-1),fill=c)
    def line(x,y,w,h=1,c=rule):rect(x,y,w,h,c)
    def section(x,y,num,t):
        txt(x,y,num,16,'consolab',red);txt(x+36,y,t,16)
    views=[]
    def view(x,y,w,h,a,e,k,shadow=0,focus=None):
        if shadow:
            span=np.ptp(project(f,a,e),axis=(0,1))*k
            ground=y+(h+span[1])/2-3
            shadow=min(shadow,span[0]*.58)
            for i in range(36):
                t=1-i/36;v=int(35*(1-t*t)**2)
                d.ellipse(((x+w/2-shadow*t)*S,(ground-shadow*t*.1)*S,(x+w/2+shadow*t)*S,(ground+shadow*t*.1)*S),fill=(247-v,243-v,233-v))
        views.append(((x*S,y*S,w*S,h*S),a,e,k*S,focus))
    def fit(w,h,angles):
        return min(min(np.array([w,h])/np.maximum(np.ptp(project(f,a,e),axis=(0,1))[:2],1e-9)) for a,e in angles)
    rect(0,0,1600,63,ink)
    txt(48,32,'H E A R T H',27,'georgiab',paper)
    txt(269,33,'/    ASSET LIBRARY',16,'consolab',paper)
    txt(1552,33,f"{card['section'].upper()}    /    PLATE  {card['number']:03d}",16,'consolab',paper,'rm')
    width=ImageFont.truetype('C:/Windows/Fonts/georgiab.ttf',64).getlength(name)
    sz=min(64,64*271/max(1,width))
    if sz>=24:
        txt(48,123,name,sz,'georgiab')
    else:
        split=min(range(1,len(name)),key=lambda i:abs(i-len(name)/2)+(0 if name[i]==' ' else 15))
        for j,t in enumerate([name[:split],name[split:]]):
            txt(48,104+j*32,t.strip(),min(29,64*272/ImageFont.truetype('C:/Windows/Fonts/georgiab.ttf',64).getlength(t)),'georgiab')
    txt(51,181,'Domestic hen' if hen else card['group'],min(22,420/len(card['group'])),'georgiai',red)
    line(51,216,191,2,ink)
    txt(51,242,'MODEL BOUNDS   /   CM',14)
    for i,(label,val) in enumerate(zip(['Width','Height','Depth'],size)):
        txt(51,275+30*i,label,17,'georgia')
        txt(240,275+30*i,f'{val*100:.1f}',17,'consolab',ink,'rm')
    a,e={'Cutwall':(19,21),'Mushroom monster':(-28,2)}.get(name,(-49,14))
    view(306,86,536,514,a,e,fit(510,504,[(a,e)]),202)
    txt(51,580,'01   THREE-QUARTER',16)
    line(860,91,1,501)
    section(899,103,'02','ORTHOGRAPHIC VIEWS')
    ang=[(0,0),(180,0),(-90,0),(0,90)]
    k=fit(276,174,ang)
    for i,((a,e),lab) in enumerate(zip(ang,['FRONT','BACK','SIDE','TOP'])):
        x=898+340*(i%2);y=136+235*(i//2)
        line(x,y+181,310)
        view(x,y,310,181,a,e,k)
        txt(x+155,y+201,lab,14,'consolab',ink,'mm')
    line(48,618,1504,2,ink);section(48,647,'03','TURNAROUND')
    txt(1552,647,'45°  INCREMENTS',14,'consolab',red,'rm')
    k=fit(154,136,[(a,8) for a in range(0,360,45)])
    for i in range(8):
        x=48+i*188
        view(x,671,188,142,i*45,8,k,55)
        txt(x+94,835,str(i*45)+'°',15,'consolab',ink,'mm')
        if i:line(x,690,1,109)
    line(48,865,1504,2,ink)
    if hen:
        section(48,895,'04','DETAILS')
        details=[('COMB', [0,.62,.165],-77,12,810),('BEAK',[0,.50,.26],-52,9,820),('WING',[-.17,.295,-.06],-66,14,343),('FEET',[0,.041,.022],-32,18,712)]
    else:
        section(48,895,'04','DETAILS')
        details=[]
        # Aim at real triangle centres near each projected region, including hollow assets.
        for lab,a,e,fx,fy in [('UPPER',-25,22,.47,.21),('LOWER',20,12,.55,.79),('SIDE',-72,22,.31,.47),('REAR',145,18,.66,.44)]:
            pv=project(f,a,e)
            span=np.ptp(pv,axis=(0,1))
            uv=(pv.mean(1)-pv.min((0,1)))/np.maximum(span,1e-8)
            index=np.argmin((uv[:,0]-fx)**2+(uv[:,1]-fy)**2-.025*uv[:,2])
            details.append((lab,f[index].mean(0),a,e,2.55*min(212/max(span[0],1e-8),112/max(span[1],1e-8))))
    for i,(lab,pt,a,e,k) in enumerate(details):
            x=48+230*i
            rect(x,920,212,112,'#E6E3D7');view(x,920,212,112,a,e,k,0,pt)
            txt(x+106,1057,lab,14,'consolab',ink,'mm')
    x=1000
    section(x,895,'05','BASE COLORS' if not card['textured'] else 'SAMPLED TERRAIN COLORS')
    palette=list(dict.fromkeys('#%02X%02X%02X'%tuple(c) for c in rgb(col)))
    if len(palette)>7:
        from collections import Counter
        palette=[c for c,_ in Counter('#%02X%02X%02X'%tuple(c) for c in rgb(col)).most_common(7)]
    step=(1552-x)//len(palette)
    if step<68:raise ValueError('Too many swatches')
    for i,c in enumerate(palette):
        rect(x+i*step,920,step-7,75,c);txt(x+i*step,1016,c,14)
    txt(x,1057,f"LIBRARY MODEL    /    {triangle_count:,} TRIANGLES",14,'consola')
    pix=np.array(im)
    for box,a,e,k,focus in views:
        x,y,w,h=box
        region=pix[y:y+h,x:x+w]
        q=3 if S==1 else 2
        samples=region.repeat(q,0).repeat(q,1)
        drawmesh(samples,f,col,(0,0,w*q,h*q),a,e,k*q,focus)
        region[:]=samples.reshape(h,q,w,q,3).mean((1,3))
    if S==2:
        tmp=out.with_suffix('.tmp')
        Image.fromarray(pix).save(tmp,format='PNG',compress_level=3)
        tmp.replace(out)
    else:
        Image.fromarray(pix).save(out)
    return triangle_count

def generate(job):
    path,out,c,S=job
    return plate(path,out,c,S)

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('folder',type=Path)
    p.add_argument('output',type=Path)
    p.add_argument('--preview',action='store_true')
    p.add_argument('--only',nargs='+')
    p.add_argument('--jobs',type=int,default=8)
    args=p.parse_args()
    rows=json.loads((args.folder/'cards.json').read_text())
    geo=json.loads((args.folder/'geometry.json').read_text())
    args.output.mkdir(exist_ok=True,parents=True)
    jobs=[]
    assert len(set(c['file'] for c in rows))==len(rows)
    for i,c in enumerate(rows,1):
        if args.only and str(c['id']) not in args.only:continue
        data=geo[str(c['id'])]
        c.update(data,number=i)
        path=args.folder/f"{c['id']}.bin"
        assert path.stat().st_size==39*c['triangles']>0,c
        assert Path(c['file']).name==c['file'] and c['file'].endswith('.png')
        jobs.append((path,args.output/c['file'],c,1 if args.preview else 2))
    with ProcessPoolExecutor(max_workers=args.jobs) as pool:
        for i,n in enumerate(pool.map(generate,jobs),1):
            if i%25==0 or i==len(jobs):print(i,'of',len(jobs),flush=True)
    if not args.preview and not args.only:
        for _,out,c,_ in jobs:
            with Image.open(out) as im:
                assert im.size==(3200,2200)
                im.verify()
        (args.output/'index.json').write_text(json.dumps(rows,indent=1))
if __name__=='__main__':main()
