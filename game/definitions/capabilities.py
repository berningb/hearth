"""Hearth gameplay taxonomy. Parent paths grant roles, roles grant native capabilities.

A model variant shares appearance navigation only. It cannot acquire an item ID,
a resident rig or a native action just by sharing a label with another asset.
"""
from pathlib import Path
import json
import re

ROOT = Path(__file__).resolve().parent
OUTPUT = ROOT.parent / 'src' / 'content' / 'workshop' / 'capability_catalog.json'
GAME = 'Workshop/Game/assets/'
FURN = 'Furniture & fixtures/'
GOBLIN = GAME+'goblin'
SECTIONS = ('Entities','Environment','Agriculture','Construction','Furniture & fixtures',
            'Equipment','Appearance','Resources','Consumables','Transportation','Prefabs','Development')

# Common behaviors can belong to unrelated types. A role is a reusable bundle.
ROLES = {
    'Humanoid': 'direct_control work meet_needs wear_outfit wear_armor hold_item ride interact',
    'Mount': 'carry_rider accept_feed pull_cart tie jump swim',
    'Wildlife': 'roam',
    'Timber tree': 'fell produce_timber',
    'Orchard': 'pick_apple',
    'Seat': 'sit',
    'Storage': 'store',
    'Bed': 'sleep speed_up_time',
    'Surface': 'support_items',
    'Light': 'emit_light',
    'Stove': 'heat emit_smoke emit_light',
    'Water source': 'drink_at wash',
    'Well': 'refill',
    'Privy': 'use_privy',
    'Workbench': 'craft_at_table',
    'Cargo vehicle': 'store towable ride_cart fit_wheels',
    'Pickup': 'pick_up transfer drop',
    'Melee': 'equip attack',
    'Axe': 'chop split butcher break_window',
    'Armor': 'equip protect repair_durability',
    'Pack': 'equip carry_contents',
    'Food': 'eat',
    'Vessel': 'drink fill pour empty',
    'Paned opening': 'open close vault break_pane',
    'Building': 'enter',
    'Furnished prefab': 'furnish',
    'Multi-storey building': 'connect_floors',
    'Pack attachment': 'attach',
    'Craft material': 'craft_with',
    'Barrier': 'block_path',
    'Ground cover': 'walk_through',
    'River wood': 'collect_generated_wood',
    'Hitch model': 'show_hitch',
    'Small prop': 'set_on_surface',
    'Outfit model': 'supply_outfit',
    'Visual prop': 'place_model',
    'Medical bed': 'treat_patient',
}
# Inherit from every prefix in order, then compose any object-specific roles.
INHERIT = {
    'Entities/People':'Humanoid',
    'Entities/Animals/Mammals/Horse':'Mount',
    'Environment/Vegetation/Trees':'Timber tree',
    FURN+'Seating':'Seat',
    FURN+'Sleeping':'Bed',
    FURN+'Storage':'Storage',
    FURN+'Work surfaces':'Surface',
    FURN+'Water supply':'Water source|Well',
    FURN+'Sanitation':'Privy',
    'Transportation/Carts':'Cargo vehicle',
    'Transportation/Wagons':'Cargo vehicle',
    'Equipment/Carrying equipment/Packs':'Pack',
    'Consumables/Drinks':'Vessel',
    'Prefabs/Rooms':'Building',
}
# Only actual native kinds can use furniture storage. Legacy names remain supported.
STORAGE = dict(Bench=8, Desk=8, Counter=16, Bookcase=16, Crate=20, Box=20,
               Shelf=32, Cabinet=32, Cupboard=32, Chest=48, Closet=48, Wardrobe=48)
STORAGE.update({'Bird feeder':5, 'Seed basket':8, 'Fermentation barrel':8,
                 'Water barrel':16, 'Medicine cabinet':16, 'Locked chest':48,
                 'Feeding trough':12, 'Water trough':12, 'Games table':4,
                 'Large table':24, 'Bar counter':16, 'Weapon rack':12})
EXTRA = {
    'Bench':'Storage','Desk':'Storage','Counter':'Storage','Shelf':'Surface','Crate':'Surface',
    'Table':'Workbench','Stove':'Stove|Surface','Lamp':'Light','Lantern':'Light',
    'Tree':'Orchard','Apple tree':'Orchard','Maple':'Orchard','Water':'Water source',
    'Window':'Paned opening','Casement':'Paned opening','Curtains':'Paned opening',
    'Pickup Axe':'Melee|Axe','Pickup Sword':'Melee','Pickup Knife':'Melee','Pickup Spear':'Melee','Pickup Staff':'Melee','Pickup Stick':'Melee',
    'Pickup Cooked Meat':'Food','Pickup Bread':'Food','Pickup Blueberries':'Food','Pickup Blackberries':'Food','Pickup Berries':'Food','Pickup Apple':'Food','Pickup Ration':'Food',
}
BERRY_BUSHES = ('Red berry bush', 'Blueberry bush', 'Blackberry bush')
LOCAL = {
    "Pickup Carpenter's hammer":'equip build',
    'Pickup Pickaxe':'equip mine',
    'Pickup Stone hoe':'equip till',
    'Pickup Digging stick':'equip till',
    'Pickup Shovel':'equip dig',
    'Pickup Sickle':'equip harvest',
    'Pickup Hand saw':'equip split',
    'Pickup Sewing needle':'equip sew',
    'Pickup Woven basket':'equip gather',
    'Pickup Sword':'break_window','Pickup Bow':'equip shoot','Pickup Arrows':'ammunition',
    'Pickup Jewelry box':'store_rings','Pickup Bandages':'treat','Pickup Amber ring':'admire',
    'Pickup Torch':'emit_light','Pickup Log':'split',
    'Pickup Cloth':'repair make_bandages','Pickup Meat':'pack_ration','Pickup Grain':'pack_ration',
    'Pickup Apple':'feed_horse pack_ration','Pickup Ration':'heat_ration',
    'Door':'open close','Opening':'pass_through','Stairs':'climb','Ladder':'climb',
    'Grain':'sow grow tend harvest','Bush':'clear_bush search_bush grow_berries pick_berries','Pickup Berries':'pack_ration','Pickup Blueberries':'pack_ration','Pickup Blackberries':'pack_ration','Rock':'block_path',
    'Bridge':'cross_water','Water':'paint_water support_aquatic_life supply_river_salvage','Hare':'roam swim','Gate':'pass_between_posts','Fence Gate':'pass_between_posts',
    'Floor':'lay_floor guard_edges','Balcony':'lay_floor guard_edges','Railing':'guard_edges',
    'Wall':'build_wall','Open wall':'remove_wall','Raise':'raise_ground','Dig':'lower_ground',
    'Flatten':'level_ground','Grass':'paint_ground','Sand':'paint_ground','Path':'paint_ground',
    'Butcher Table':'craft_and_place butcher_carcass butcher_catch block_path',
    'Tanning Rack':'craft_and_place tan_hide block_path',
    'Sawbench':'craft_and_place saw_timber block_path',
    'Grain Grinder':'craft_and_place mill_grain block_path',
    'Fireplace':'craft_and_place bake_bread block_path',
    'Firepit':'craft_and_place bake_bread block_path',
    'Pickup Flour':'bake_bread',
    'Crate':'craft_and_place','Chest':'craft_and_place','Rug':'walk_over',
    'Bird feeder':'craft_and_place block_path', 'Scarecrow':'craft_and_place block_path',
    'Seed basket':'craft_and_place block_path',
    GAME+'ironwheel':'fit_iron_wheels',GAME+'dray':'add_cover',GAME+'coveredwagon':'remove_cover',
    GAME+'manger':'fill_trough',GAME+'dunecoil':'bite',GAME+'cat':'roam',GAME+'hen':'accept_grain',
    GAME+'eel':'stock_eel catch',GOBLIN:'built_in_staff',
}

def classify(key,section,category):
    if key=='Pickup Horse saddle':return 'Equipment/Riding equipment'
    if key=='Pickup Healwort seeds':return 'Agriculture/Crops'
    if key=='Pickup Healwort leaves':return 'Consumables/Medicine'
    if key=='Pickup Fishing rod':return 'Equipment/Tools/Fishing'
    if key=='Pickup Fishing bait':return 'Consumables/Fishing' 
    """Return primary type, independently of legacy authoring group and save ID."""
    stem=key.rsplit('/',1)[-1]
    item=key.removeprefix('Pickup ')
    if key=='Healwort':return 'Agriculture/Crops'
    if key=='Hospital bed':return FURN+'Sleeping'
    if section=='World':
        if category=='People' or key==GOBLIN:return 'Entities/People'
        if category=='Animals' or stem=='shoal':
            if stem in ('truffle','morel','piplet'):return 'Entities/Fantasy creatures'
            if stem in ('ashfall','courser'):return 'Entities/Animals/Mammals/Horse'
            if stem in ('cat','stag','Hare'):return 'Entities/Animals/Mammals'
            if stem in ('hen','gobbler','hawk','bird'):return 'Entities/Animals/Birds'
            if stem in ('dunecoil','pond_turtle'):return 'Entities/Animals/Reptiles'
            if stem=='pond_frog':return 'Entities/Animals/Amphibians'
            if stem in ('pond_koi','pond_perch','eel','shoal'):return 'Entities/Animals/Fish'
            return 'Entities/Animals'
        if category=='Carts':
            return 'Transportation/'+{'dray':'Carts','coveredwagon':'Wagons','ironwheel':'Wheels'}.get(stem,'Harnesses')
        if category=='Farming':return 'Agriculture/'+('Crops' if key in ('Grain','Healwort') else 'Feeding stations')
        if category=='Terrain':return 'Development/Editor tools' if key in ('Raise','Dig','Flatten') else 'Environment/Terrain'
        if category=='Rocks':return 'Environment/Geology/'+('Pebbles' if stem=='pebbles' else 'Rock')
        if category=='Trees':
            if key=='Bush' or key in BERRY_BUSHES:return 'Environment/Vegetation/Bushes'
            if stem=='forestkit':return 'Development/Model kits'
            if stem.startswith('river_'):return 'Environment/Water/Aquatic debris'
            return 'Environment/Vegetation/Trees'
        if category=='Plants':
            return 'Environment/Vegetation/'+('Flowers' if 'flower' in stem.lower() else 'Grasses' if 'sedge' in stem.lower() else 'Aquatic plants')
        if category=='Water':
            if key=='Bridge':return 'Construction/Bridges'
            if stem=='waterkit':return 'Development/Model kits'
            if stem in ('drop','ripple'):return 'Development/Visual effects'
            return 'Environment/Water/'+{'lakebed':'Lakebed','shore':'Shoreline','shell':'Aquatic debris','drift':'Aquatic debris'}.get(stem,'Water surface')
    if section=='Build':
        if stem in ('croft','burgh'):return 'Appearance/Outfit presets'
        if category in ('Buildings','Rooms','Scenes') or key=='Keep':return 'Prefabs/'+('Buildings' if key=='Keep' else category)
        if category=='Supports':return 'Construction/Structural supports/'+('Braces' if stem=='braced' else 'Beams' if stem in ('header','crownbar') else 'Posts')
        if key in ('Stairs','Ladder'):return 'Construction/Vertical access'
        if category=='Doors':return 'Construction/Openings/'+('Doors' if key=='Door' else 'Passages' if key=='Opening' else 'Windows')
        if stem in ('Railing','stonerail','woodrail','Fence','Fence Gate'):return 'Construction/Railings and fences'
        if category=='Defense':return 'Construction/Fortifications'
        return 'Construction/'+category
    if section=='Home':
        if category=='Studio':return 'Development/Test assets'
        if category=='Kits' or stem=='stovekit':return 'Development/Model kits'
        if key in ('Bench','Chair','Sofa'):return FURN+'Seating'
        if key=='Bed':return FURN+'Sleeping'
        if key in ('Table','Desk','Counter','Sawbench'):return FURN+'Work surfaces'
        if key=='Well':return FURN+'Water supply'
        if key=='Outhouse':return FURN+'Sanitation'
        return FURN+{'Kitchen':'Cooking','Decor':'Decorations'}.get(category,category)
    if section=='Clothing':
        if category in ('Containers','Packs'):return 'Equipment/Carrying equipment/Packs'
        if category=='Hair' and stem in ('Braided Whiskers','Forked Beard','Handlebar','Horseshoe','Imperial','Pencil','Walrus'):return 'Appearance/Facial hair'
        return 'Appearance/'+{'Outfits':'Outfit presets','Hoods':'Headwear/Hoods','Hats':'Headwear/Hats',
                              'Garments':'Clothing','Glasses':'Eyewear'}.get(category,category)
    if section=='Gear':
        if category=='Weapons':
            weapon=item if key.startswith('Pickup ') else stem.split(' ',1)[-1]
            return 'Equipment/Weapons/Melee/'+weapon.title()
        if category=='Archery':return 'Equipment/Weapons/'+('Ammunition' if key=='Pickup Arrows' else 'Ranged')
        if category in ('Armor','Boots','Gloves'):
            return 'Equipment/Armor/'+{'Boots':'Feet','Gloves':'Hands','Helmet':'Head','Legs':'Legs'}.get(item,{'Boots':'Feet','Gloves':'Hands'}.get(category,'Torso'))
        if stem=='hoe':return 'Agriculture/Farm equipment'
        return 'Equipment/'+category
    if section=='Items':
        if key in ('Chest','Crate'):return FURN+'Storage'
        if key=='Pickup Jewelry box':return 'Equipment/Carrying equipment/Cases'
        if key=='Pickup Staff':return 'Equipment/Weapons/Melee/Staff'
        if stem in ('blood','bandage'):return 'Development/Visual effects'
        if category=='Food':return 'Consumables/'+('Prepared food' if item in ('Ration', 'Bread', 'Cooked Meat') else 'Raw food')
        if category in ('Medicine','Drinks'):return 'Consumables/'+category
        if category in ('Carcasses','Catches'):return 'Resources/'+category
        if item in ('Bone','Hide','Animal fat','Feathers','Turtle shell') or stem=='fragments':return 'Resources/Animal products'
        if item in ('Plank','Cloth','Flour','Leather') or stem in ('Leather','boards'):return 'Resources/Processed materials'
        if stem in ('Rock','Basalt','Flint','Obsidian') or item=='Rock':return 'Resources/Raw materials/Stone'
        if stem=='Cotton':return 'Resources/Raw materials/Fibers'
        if category=='Materials' and stem!='Oak':return 'Resources/Raw materials/Metals'
        return 'Resources/Raw materials/Wood'
    raise ValueError((key,section,category))

def profile(key, section, category):
    path = classify(key, section, category)
    stem = key.split('/')[-1]
    display = {'Villager':'Human', GOBLIN:'Goblin'}.get(key)
    variant = 'Bush' if key in BERRY_BUSHES else None
    if key == 'Apple tree':
        variant = 'Tree'
    if path == 'Entities/People' and not display:
        variant = 'Villager'
    if key.startswith('Workshop/Meadow/'):
        variant = re.sub(r'\d+$','',stem).title()
    if key.startswith('Workshop/Wardrobe/Weapons/'):
        owner = 'Workshop/Wardrobe/Weapons/Basalt '+stem.split(' ',1)[1]
        if owner != key:
            variant=owner
    grants={}
    def give(role):
        for capability in ROLES[role].split():
            grants[capability]=role
    for parent,roles in INHERIT.items():
        if path==parent or path.startswith(parent+'/'):
            for role in roles.split('|'):
                give(role)
    if key.startswith('Pickup '):
        give('Pickup')
        if key in ('Pickup Healwort leaves','Pickup Herbal medicine','Pickup Medical supplies','Pickup Bandages'):
            grants['treat']='Local'
        if key in ('Pickup Peg leg','Pickup Hand hook','Pickup Wooden arm','Pickup Wooden leg','Pickup Fitted prosthetic'):
            grants['attach_prosthetic']='Local'
        if key=='Pickup Healwort seeds':
            grants['plant_seed']='Local'
        if path.startswith('Equipment/Armor/'):
            give('Armor')
        if category in ('Carcasses','Catches'):
            grants['butcherable']='Carcass'
    if key in ('Cottage','Bakery','Inn','Market','Workshop','Tower','Keep'):
        give('Building')
    if 'enter' in grants and key != 'Room':
        give('Furnished prefab')
    if key in ('Inn','Market','Tower','Keep'):
        give('Multi-storey building')
    if key=='Hospital bed':give('Medical bed')
    if key in ('Kitchen','Cottage','Bakery','Inn','Market','Workshop'):
        grants['fit_stove']='Local'
    if key in ('Pickup Torch','Pickup Bedroll','Pickup Water cup','Pickup Canteen',
               'Pickup Berries','Pickup Blueberries','Pickup Blackberries','Pickup Bread','Pickup Egg','Pickup Cooked Meat','Pickup Apple','Pickup Cloth','Pickup Rock'):
        give('Pack attachment')
    if key.startswith('Pickup ') and path.startswith(('Resources/Raw materials/', 'Resources/Processed materials','Resources/Animal products')):
        give('Craft material')
    if key in ('Fence','Stakes','Palisade'):give('Barrier')
    if key in ('Flowers','Lily','Sedge'):give('Ground cover')
    if key in ('Bowl','Mug','Vase','Plant','Lantern'):give('Small prop')
    if key in (GAME+'river_birch', GAME+'river_snag', GAME+'river_twig'):give('River wood')
    if key in (GAME+'leadline',GAME+'yoke'):give('Hitch model')
    if key in (GAME+'croft',GAME+'burgh'):give('Outfit model')
    if key in (GAME+'dunecoil',GAME+'piplet',GAME+'morel',GAME+'truffle'):
        give('Wildlife')
    if stem in ('pond_frog','pond_turtle','pond_koi','pond_perch','shoal'):
        grants['catch']='Aquatic life'
    if stem in ('stag','hen','gobbler','ashfall','courser','Hare'):
        grants['yield_carcass']='Game animal'
    if stem in ('stag','hen','gobbler'):
        grants['roam']='Herd'
    for role in EXTRA.get(key,'').split('|'):
        if role:give(role)
    if key=='Healwort':
        grants.update({cap:'Local' for cap in 'sow grow tend harvest'.split()})
    local_key = 'Bush' if key in BERRY_BUSHES else key
    for cap in LOCAL.get(local_key,'').split():
        grants[cap]='Local'
    if not grants:
        give('Visual prop')
    entry=dict(path=path,grants=grants)
    if display:entry['display']=display
    if variant:entry['variant']=variant
    if key in STORAGE:entry['capacity']=STORAGE[key]
    return entry

NATIVE_ROOM_PROPS = {
    "Altar": ("Furniture & fixtures/Decor", ["craft_and_place"]),
    "Animal bed": ("Furniture & fixtures/Animal care", ["craft_and_place"]),
    "Anvil": ("Furniture & fixtures/Work surfaces", ["craft_and_place"]),
    "Armor stand": ("Furniture & fixtures/Storage", ["craft_and_place"]),
    "Artwork": ("Furniture & fixtures/Decor", ["craft_and_place"]),
    "Banner": ("Furniture & fixtures/Decor", ["craft_and_place"]),
    "Bar counter": ("Furniture & fixtures/Work surfaces", ["craft_and_place", "store", "support_items"]),
    "Bathtub": ("Furniture & fixtures/Utilities", ["craft_and_place"]),
    "Crib": ("Furniture & fixtures/Sleeping", ["craft_and_place"]),
    "Door bar": ("Furniture & fixtures/Security", ["craft_and_place"]),
    "Feeding trough": ("Furniture & fixtures/Animal care", ["craft_and_place", "store"]),
    "Fermentation barrel": ("Furniture & fixtures/Storage", ["craft_and_place", "store"]),
    "Fine workbench": ("Furniture & fixtures/Work surfaces", ["craft_and_place"]),
    "Forge": ("Furniture & fixtures/Work surfaces", ["craft_and_place"]),
    "Games table": ("Furniture & fixtures/Work surfaces", ["craft_and_place", "store", "support_items"]),
    "Herbalist table": ("Furniture & fixtures/Work surfaces", ["craft_and_place"]),
    "Instrument": ("Furniture & fixtures/Decor", ["craft_and_place"]),
    "Large table": ("Furniture & fixtures/Work surfaces", ["craft_and_place", "store", "support_items"]),
    "Locked chest": ("Furniture & fixtures/Storage", ["craft_and_place", "store"]),
    "Medicine cabinet": ("Furniture & fixtures/Storage", ["craft_and_place", "store"]),
    "Nesting box": ("Furniture & fixtures/Animal care", ["craft_and_place"]),
    "Stonecutting bench": ("Furniture & fixtures/Work surfaces", ["craft_and_place"]),
    "Stool": ("Furniture & fixtures/Seating", ["craft_and_place", "sit"]),
    "Throne": ("Furniture & fixtures/Seating", ["craft_and_place", "sit"]),
    "Training dummy": ("Furniture & fixtures/Training", ["craft_and_place"]),
    "Water Bucket": ("Furniture & fixtures/Sanitation", ["craft_and_place"]),
    "Water barrel": ("Furniture & fixtures/Storage", ["craft_and_place", "store"]),
    "Water trough": ("Furniture & fixtures/Animal care", ["craft_and_place", "store"]),
    "Weapon rack": ("Furniture & fixtures/Storage", ["craft_and_place", "store"]),
}

def compile_catalog(rows):
    assets={}; aliases={}
    for key,row in rows.items():
        if not row['resources']:continue
        assets[key]=row['profile']
        for alias in row['resources']['aliases']:
            if alias in aliases:raise ValueError('duplicate alias '+alias)
            aliases[alias]=key
    # Ground Bone Dust already has an inventory sprite and shares the bone pickup model.
    if 'Pickup Bone Dust' not in assets and 'Pickup Bone' in assets:
        assets['Pickup Bone Dust'] = dict(assets['Pickup Bone'], variant='Pickup Bone')
    for key, (path, capabilities) in NATIVE_ROOM_PROPS.items():
        if key in assets or key in aliases:
            raise ValueError('native room prop conflicts with Workshop card '+key)
        entry = dict(path=path, grants={capability:'Local' for capability in capabilities})
        if key in STORAGE:
            entry['capacity'] = STORAGE[key]
        assets[key] = entry
    if assets.keys() & aliases.keys():raise ValueError('alias shadows a card')
    for k,x in assets.items():
        if 'variant' in x:
            parent=assets[x['variant']]
            if 'variant' in parent or parent['path']!=x['path']:raise ValueError(k)
        if x['path'].split('/')[0] not in SECTIONS:raise ValueError(k)
    return dict(assets=assets,aliases=aliases)

if __name__=='__main__':
    import templates
    data=compile_catalog(templates.catalog())
    OUTPUT.write_text(json.dumps(data,ensure_ascii=False,sort_keys=True,indent=1)+'\n',encoding='utf8')
    print(len(data['assets']),'cards,',len(data['aliases']),'aliases')
