// Additions to the original Hearth catalog. Never renumber the base sheets.
const fs = require('node:fs'), sharp = require('sharp');
const assert = require('node:assert/strict');
process.chdir(__dirname);
const read = f => fs.readFileSync(f,'utf8').replace(/^\uFEFF/,'');
const json = f => JSON.parse(read(f));
const src = '../../../src/', dest = './';
const vault = '../../../../Concept Vault/';
const slug = key => key.toLowerCase().replace(/[^a-z0-9]+/g,'-').replace(/^-|-$/g,'');
function collect() {
  const keys = new Map();
  const add = (key,label=key) => keys.set(key,label);
  const portable = read(src+'editor/build/items.rs').split('catalog![')[1].split('];')[0];
  const items = [...portable.matchAll(/\(\s*(\d+)\s*,\s*"([^"]+)"/g)];
  assert(items.length >= 59,'Inventory catalog parse failed');
  items.forEach(([,id,name],i) => {
    assert.equal(+id,i,'Keep inventory IDs stable');
    add('Pickup '+name,name);
  });
  const native = read(src+'editor/build/categories.rs').split('let mut groups: Vec<Group> = vec![')[1].split('];')[0];
  for(const [,list] of native.matchAll(/vec!\[([^\]]*)\]/g))
    for(const [,key] of list.matchAll(/"([^"]+)"/g)) add(key);
  assert(keys.has('Bench') && keys.has('Wall'),'Build group parse failed');
  const recipes = read(src+'colony/pack/book.rs').split('static RECIPES:')[1].split('];')[0];
  for(const [,key] of recipes.matchAll(/\bProp\(\s*"([^"]+)"/g)) add(key);
  const cards = json(vault+'Library/HearthBuild/catalog.json').cards;
  for(const {key,name,kind,section,category} of cards) {
    if(kind==='Pickup' || kind==='Build' || section==='Gear' || section==='Items' || section==='Clothing'
       || ['Home','Build'].includes(section) && !['Studio','Scenes','Wallpaper'].includes(category))
      add(key,name);
  }
  // The placeable vessel shares the existing oak bucket inventory painting.
  if (keys.has('Water Bucket')) keys.set('Water Bucket', 'Wooden Bucket');
  return keys;
}
function resolve(keys,legacy,exists=fs.existsSync) {
  const result=[],missing=[];
  for(const [key,label] of keys) {
    const own = 'custom/'+slug(key)+'.png';
    const original = 'png/'+slug(label)+'.png';
    if(exists(own)) result.push([key,own]);
    else if(legacy.has(key)) continue;
    else if(exists(original)) result.push([key,original]);
    else missing.push(key+' → '+own);
  }
  if(missing.length) throw Error('Missing Hearth inventory artwork. Use imagegen with the 524 catalog and closest png/ references. Show the complete item, three-quarter view, simple beveled forms, matte faceted shading, transparent square, no label or frame. Save each PNG then run hearth_refs.py sync.\n'+missing.join('\n'));
  return result.sort(([a],[b])=>a<b?-1:a>b?1:0);
}
async function pack(key,file) {
  const img=sharp(file);
  const meta=await img.metadata();
  assert(meta.hasAlpha && Math.min(meta.width,meta.height)>=128,key+' needs a transparent PNG of at least 128px');
  const tile=await img.resize(146,146,{fit:'contain',background:'#00000000'})
    .extend({top:7,bottom:7,left:7,right:7,background:'#00000000'}).png().toBuffer();
  const alpha=await sharp(tile).extractChannel('alpha').raw().toBuffer();
  const area=alpha.filter(v=>v>128).length;
  assert(area>500 && area<20400,key+' needs an isolated, legible silhouette');
  return tile;
}
async function main() {
  if(process.argv.includes('--self-test')) {
    const keys=new Map([['Old','Old'],['Pickup Nail','Nail'],['New bench','New bench']]);
    const found=f=>['png/nail.png','custom/new-bench.png'].includes(f);
    assert.deepEqual(resolve(keys,new Set(['Old']),found),[['New bench','custom/new-bench.png'],['Pickup Nail','png/nail.png']]);
    keys.set('Missing','Missing');
    assert.throws(()=>resolve(keys,new Set(['Old']),found),/custom\/missing.png/);
    console.log('PASS'); return;
  }
  const entries=resolve(collect(),new Set(json('legacy-keys.json')));
  const layers=[];
  for(const [key,file] of entries) {
    const i=layers.length;
    layers.push({input:await pack(key,file),left:i%10*160,top:Math.floor(i/10)*160});
  }
  const atlas=await sharp({create:{width:1600,height:160*Math.max(1,Math.ceil(entries.length/10)),channels:4,background:'#00000000'}})
    .composite(layers).png().toBuffer();
  const write=process.argv.includes('--sync');
  for(const [name,data] of [['additions.png',atlas],['additions.json',Buffer.from(JSON.stringify(entries.map(e=>e[0]),null,2)+'\n')]]) {
    const target=dest+name;
    if(fs.existsSync(target)&&fs.readFileSync(target).equals(data)) continue;
    assert(write,'Stale '+name+'. Run python game/tools/hearth_refs.py sync');
    const tmp=target+'.'+process.pid+'.tmp';
    fs.writeFileSync(tmp,data); fs.renameSync(tmp,target);
  }
  console.log('Painted additions verified: '+entries.length);
}
module.exports={collect};
if(require.main===module) main().catch(e=>{console.error(e.message);process.exitCode=1});

