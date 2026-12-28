const sharp=require('sharp'),fs=require('fs'),assert=require('node:assert/strict');
process.chdir(require('path').join(__dirname,'..'));
const assets='../', inv='./', catalog='catalog/', clear='#00000000';
const blank=(width,height,background=clear)=>sharp({create:{width,height,channels:4,background}});
const slots={},names=[];
const rows=fs.readFileSync(catalog+'catalog-rows.txt','utf8').trim().split(/\r?\n/);
const tile=(input,i,size,cols)=>({input,left:i%cols*size,top:Math.floor(i/cols)*size});
async function unpack(){
 const {data,info:{width:w,height:h}}=await sharp(catalog+'catalog-524.png').removeAlpha().raw().toBuffer({resolveWithObject:true});
 assert.deepEqual([w,h],[4680,3742]);
 fs.mkdirSync('png',{recursive:true});
 for(const row of rows){
  let [l,r,t,b,...keys]=row.split(' ');
  [l,r,t,b]=[l,r,t,b].map(v=>Math.round(v*w/3552));
  const col=x=>{let s=0;for(let y=t+4;y<b;y++)s+=data[(y*w+x)*3+1];return s};
  const edges=Array.from({length:keys.length+1},(_,i)=>{
   let x=Math.round(l+i*(r-l)/keys.length),best=x;
   for(let q=x-15;q<=x+15;q++)if(col(q)+Math.abs(q-x)*18<col(best)+Math.abs(best-x)*18)best=q;
   return best;
  });
  for(const [i,key] of keys.entries()){
   assert(!slots[key],key);
   const cut={'carpenters-hammer':6,'wooden-animal-call':12,'decorative-basket':8,'ceramic-figurine':8,'plant-support-stake':4}[key]||0;
   const left=edges[i],width=edges[i+1]-left,height=b-t-cut,buf=Buffer.alloc(width*height*4);
   let x0=width,x1=0,y0=height,y1=0;
   for(let y=0;y<height;y++)for(let x=0;x<width;x++){
    let p=3*((t+y)*w+x+left),j=4*(y*width+x);
    const R=data[p],G=data[p+1],B=data[p+2];
    const a=R<56&&G-R>9&&B-R>9&&Math.abs(G-B)<6 ? 0 : Math.min(1,Math.max(0,(Math.max(R-30,G-53,B-55))/10));
    if(!a)continue;
    buf[j]=R;buf[j+1]=G;buf[j+2]=B;buf[j+3]=Math.round(255*a);
    x0=Math.min(x0,x);y0=Math.min(y0,y);x1=Math.max(x1,x);y1=Math.max(y1,y);
   }
   const seen=new Set();
   x0=width;y0=height;x1=y1=0;
   for(let j=0;j<width*height;j++){
    if(seen.has(j)||!buf[4*j+3])continue;
    const part=[j];seen.add(j);
    for(const n of part)for(const q of [n-1,n+1,n+width,n-width]){
     if(!seen.has(q)&&buf[4*q+3]){part.push(q);seen.add(q)}
    }
    if(part.length<20||part.every(q=>q<width*3||q>=width*(height-5))){
     for(const n of part)buf[4*n+3]=0;
     continue;
    }
    for(const n of part){
     const x=n%width,y=Math.floor(n/width);
     x0=Math.min(x0,x);y0=Math.min(y0,y);x1=Math.max(x1,x);y1=Math.max(y1,y);
    }
   }
   assert(x1-x0>12&&y1-y0>12,key);
   if(x0===0||x1===width-1)console.log('edge',key,x0,width-x1-1,y0,height-y1-1);
   slots[key]=await sharp(buf,{raw:{width,height,channels:4}}).extract({left:x0,top:y0,width:x1-x0+1,height:y1-y0+1}).resize(146,146,{fit:'contain',background:clear}).extend({left:7,right:7,top:7,bottom:7,background:clear}).png().toBuffer();
   names.push(key);fs.writeFileSync('png/'+key+'.png',slots[key]);
  }
 }
 assert.equal(names.length,524);
 await blank(960,880,'#202825').composite(await Promise.all(names.map(async(k,i)=>tile(await sharp(slots[k]).resize(40).png().toBuffer(),i,40,24)))).png().toFile(catalog+'catalog-review.png');
}
unpack().then(pack).then(() => {
 require('node:child_process').execFileSync(process.execPath,['additions.cjs','--sync'],{stdio:'inherit'});
});




async function pack(){
 const items=[...fs.readFileSync('../../../src/editor/build/items.rs','utf8').split('catalog![')[1].split('];')[0].matchAll(/\(\s*(\d+),\s*"([^"]+)"/g)];
 const alias={Chest:'chestplate',Legs:'leg-armor',Boots:'armored-boots',Gloves:'armored-gloves',Grain:'wheat','Whole frog':'frog','Whole perch':'perch','Whole koi':'koi','Whole turtle':'turtle'};
 // Preserve the original sheet and pockets slot. additions.cjs packs later items.
 const ids=items.slice(0,59).map(([,id,name],i)=>{
  assert.equal(+id,i);const key=alias[name]||name.toLowerCase().replaceAll(' ','-');assert(slots[key],name);return key;
 });
 assert.equal(new Set(ids).size,59);
 const nav=['quill','iron-shield','bow','traveling-map','carpenters-hammer','fishing-rod'];
 const build={Curtains:'curtains',Bench:'bench',Table:'wooden-table',Chair:'wooden-chair',Bed:'bed',Desk:'writing-desk',Shelf:'bookshelf',Cabinet:'cabinet',Closet:'wardrobe',Bowl:'wooden-bowl',Mug:'water-cup',Lamp:'oil-lamp',Lantern:'lantern',Vase:'vase',Rug:'rug',Chest:'wooden-chest',Saw:'hand-saw',Knife:'kitchen-knife',Hammer:'carpenters-hammer',Wood:'log',Grain:'wheat',Flowers:'wildflower-bouquet',Rock:'rock',Sand:'sand',Dig:'shovel',Crate:'crate'};
 const keys=[...fs.readFileSync('../../../src/editor/build/icons.rs','utf8').split('];')[0].matchAll(/"([^"]+)"/g)].map(m=>m[1]);
 const extra={bandage:'bandages',pockets:'pockets',cart:'handcart',crate:'crate',cooked_meat:'cooked-meat',ration:'ration'};
 const inventory=await blank(1600,960).composite([...ids,"pockets"].map((k,i)=>tile(slots[k],i,160,10))).png().toBuffer();
 const navigation=await blank(576,96).composite(await Promise.all(nav.map(async(k,i)=>tile(await sharp(slots[k]).resize(96).png().toBuffer(),i,96,6)))).png().toBuffer();
 const {data,info}=await sharp(catalog+'original-build.png').ensureAlpha().raw().toBuffer({resolveWithObject:true});
 for(const [name,k] of Object.entries(build)){
  const i=keys.indexOf(name);assert(i>=0&&slots[k],name);
  const {left,top}=tile(null,i,160,10);
  const src=await sharp(slots[k]).raw().toBuffer();
  for(let y=0;y<160;y++)src.copy(data,4*((top+y)*info.width+left),640*y,640*(y+1));
 }
 const builder=await sharp(data,{raw:info}).png().toBuffer();
 for(const [file,k] of Object.entries(extra))fs.writeFileSync(inv+file+'.png',slots[k]);
 fs.writeFileSync(inv+'inventory.png',inventory);
 fs.writeFileSync(assets+'ui/menu-navigation.png',navigation);
 fs.writeFileSync(assets+'ui/build-icons.png',builder);
 fs.writeFileSync(catalog+'mapping.json',JSON.stringify({ids,nav,build,extra},null,2)+'\n');
 const preview=await sharp(inventory).resize(400).png().toBuffer();
 await blank(400,288,'#202825').composite([{input:preview,left:0,top:0},{input:await sharp(navigation).resize(192).png().toBuffer(),left:8,top:248}]).png().toFile(catalog+'in-game-size.png');
 console.log(ids.length,nav.length,Object.keys(build).length);
}


