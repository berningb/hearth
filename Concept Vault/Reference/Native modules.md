# Native modules
[[Start Here]] · [[Verification]] · [[Agent lookup]]

Generated from game/src by handbook.py. Use a test name with -Filter or search a symbol with rg. Nested functions may appear here.

## colony/context/torch.rs
[Source](../../game/src/colony/context/torch.rs)

**Data** · ‘Target’

**Functions** · ‘faces’, ‘ground’, ‘supported’, ‘vacant’, ‘entry’, ‘options’, ‘finish’

## colony/context.rs
[Source](../../game/src/colony/context.rs)

**Data** · ‘Target’, ‘Command’, ‘Entry’

**Functions** · ‘new’, ‘blocked’, ‘site_label’, ‘menu_entry’, ‘options’, ‘issue’, ‘setup’

## colony/defense/bandits.rs
[Source](../../game/src/colony/defense/bandits.rs)

**Data** · ‘Camp’, ‘PARTS’

**Functions** · ‘activity’, ‘escape’, ‘vacant’, ‘site’, ‘recruit’, ‘build’, ‘tick’

## colony/defense/breach.rs
[Source](../../game/src/colony/defense/breach.rs)

**Functions** · ‘obstruction’, ‘chop’

## colony/defense/raids.rs
[Source](../../game/src/colony/defense/raids.rs)

**Data** · ‘Waves’, ‘Role’, ‘DraftGear’

**Functions** · ‘pick’, ‘kit’, ‘wave_attacker’, ‘undead’, ‘replay_undead’, ‘is_undead’, ‘armor_capacity’, ‘shield_raised’, ‘archer_draw’, ‘restart_chase’, ‘sprinting’, ‘arena_archer’, ‘exposed_joint’, ‘vulnerable_head’, ‘arena_name’, ‘crawl_blend’, ‘cripple_leg’, ‘combat_swing’, ‘zombie_armor’, ‘loadout’, ‘equip’, ‘spawn’, ‘tracked’, ‘legacy’, ‘keep_manual_gear’, ‘arm’, ‘stow_draft_gear’, ‘defend’, ‘hunt’, ‘populate_regions’, ‘tick_packs’, ‘tick’, ‘raid_line’

## colony/health/clinical.rs
[Source](../../game/src/colony/health/clinical.rs)

**Data** · ‘PEG_LEG’, ‘HOOK’, ‘WOOD_ARM’, ‘WOOD_LEG’, ‘PROSTHETIC’, ‘Clinical’, ‘Status’, ‘Needs’, ‘Treatment’, ‘BodyFunction’, ‘Operation’, ‘OpError’, ‘Procedure’

**Functions** · ‘status’, ‘needs’, ‘expose’, ‘treat’, ‘medicate’, ‘supplies’, ‘label’, ‘worst’, ‘procedure’, ‘bedside’, ‘give_dose’, ‘operate’, ‘body_function’, ‘implant_capacity’, ‘can_grip’, ‘limb_group’, ‘advance’, ‘patient’

## colony/health.rs
[Source](../../game/src/colony/health.rs)

**Data** · ‘Vitals’, ‘Injury’, ‘Trauma’, ‘Wound’, ‘LimbState’, ‘Key’, ‘Bone’, ‘Lodged’, ‘HINGE’, ‘Wrap’, ‘Patient’, ‘Treatment’

**Functions** · ‘cut_clots’, ‘fractures’, ‘blade’, ‘weapon’, ‘name’, ‘natural’, ‘needs_stitch’, ‘rate’, ‘splint’, ‘mobility’, ‘animal_speed’, ‘needs_rest’, ‘break_leg’, ‘hit’, ‘new’, ‘duration’, ‘needs_care’, ‘step’, ‘heal’, ‘infection_delay’, ‘urgent’, ‘limb_states’, ‘inspect’, ‘key’, ‘load’, ‘fighter’, ‘base_joint’, ‘joint’, ‘animal_death’, ‘hurt’, ‘expose’, ‘melee_hit’, ‘record’, ‘armor_stops’, ‘release_hunting_arrow’, ‘strike’, ‘incapacitate’, ‘serious’, ‘urgency’, ‘reset_auto_care’, ‘auto_care’, ‘rest_wounds’, ‘advance’, ‘due’, ‘shafts’, ‘dressing_pose’, ‘dressing_target’, ‘target’, ‘nearby’, ‘apply_step’, ‘finish’, ‘care’, ‘tick’

## colony/jobs/angling.rs
[Source](../../game/src/colony/jobs/angling.rs)

**Data** · ‘LANDING_REACH’, ‘CAST_REACH’, ‘BITE_WINDOW’, ‘STRAIN_WARNING’, ‘STRAIN_DANGER’, ‘Swimmer’, ‘Angling’, ‘RodButtons’

**Functions** · ‘rod_pull’, ‘new’, ‘sound’, ‘retrieve’, ‘bite’, ‘dip’, ‘distance’, ‘progress’, ‘counter’, ‘line_load’, ‘label’, ‘fight_tick’, ‘drop’, ‘landing’, ‘release_toss’, ‘rod_buttons’, ‘steer_rod’, ‘float_wave’, ‘cast_marker’, ‘lure_motion’, ‘fishing_pose’, ‘fishing_meter’, ‘fishing_line_load’, ‘fishing_lean’, ‘update_line’, ‘hooked’, ‘play_step’, ‘reel_sound’, ‘fishing_sound’, ‘fishing_audio’, ‘play_cue’, ‘PlaySoundW’

## colony/jobs/animal_work.rs
[Source](../../game/src/colony/jobs/animal_work.rs)

**Functions** · ‘action’, ‘order_action’, ‘plan’, ‘refresh’

## colony/jobs/build_now.rs
[Source](../../game/src/colony/jobs/build_now.rs)

**Data** · ‘Source’, ‘Payment’, ‘BuildStock’

**Functions** · ‘blueprint_at’, ‘footprint’, ‘supported_site’, ‘queue_blueprint’, ‘cancel_builds’, ‘sources’, ‘lot’, ‘reserve’, ‘read’, ‘excluding’, ‘for_site’, ‘stored’, ‘available’, ‘allows’, ‘shortage’, ‘supplies’, ‘build_blocker’, ‘blocker_for’, ‘direct_build’, ‘reach’, ‘face’, ‘resume’, ‘plan’, ‘refresh’, ‘valid’, ‘complete’, ‘pay_build’, ‘pay_strike’, ‘refund’, ‘cancel_blueprint’, ‘spend’, ‘give_hammer’

## colony/jobs/cooking.rs
[Source](../../game/src/colony/jobs/cooking.rs)

**Functions** · ‘position’, ‘within_reach’, ‘at_station’, ‘station_action’, ‘priority’, ‘skill’, ‘valid’, ‘cook_blocker’, ‘direct_cook’, ‘plan_rack’, ‘has_hide’, ‘plan’, ‘requested’, ‘plan_at’, ‘station_trip’, ‘finish’, ‘ingredient’

## colony/jobs/designated.rs
[Source](../../game/src/colony/jobs/designated.rs)

**Data** · ‘Cargo’, ‘Collection’, ‘Trip’, ‘Pickup’, ‘LooseTarget’, ‘LooseSnapshot’, ‘RADIUS’, ‘CarriedStock’

**Functions** · ‘resumable’, ‘river_cell’, ‘eq’, ‘pickup_snapshot’, ‘name’, ‘collect_order’, ‘at’, ‘collection_source’, ‘prune_collections’, ‘same_source’, ‘path’, ‘cell’, ‘current’, ‘take’, ‘river_loot’, ‘loose_pickups’, ‘handles’, ‘at_drop’, ‘loose’, ‘target’, ‘picking_apples’, ‘work_job’, ‘order’, ‘reserve_haul’, ‘lot’, ‘claimed_drops’, ‘claimed_drop’, ‘collecting’, ‘claims’, ‘unload’, ‘unload_indexed’, ‘storage_count’, ‘storage_count_indexed’, ‘load’, ‘load_indexed’, ‘valid’, ‘collect_kill’, ‘returning’, ‘incoming_stock’, ‘drop_cargo’, ‘finish_return’, ‘advance_bundle’, ‘finish’, ‘continue_haul’, ‘plan’, ‘mining_kind’, ‘is_mining’, ‘mining_pass’, ‘requested_marks’, ‘plan_marks’, ‘haul_mark’, ‘interrupt_for_haul’, ‘plan_pickups’, ‘goods’, ‘product_item’, ‘field_item’, ‘field_collection’, ‘finish_field’, ‘continue_harvest’, ‘send_harvest’, ‘take_yield’, ‘deliver_harvest’, ‘berries’, ‘matches’, ‘can_pick’, ‘stackable’, ‘can_split’, ‘fit’, ‘pack_loot’, ‘hand_load’, ‘extra_load’, ‘kind_is_full’, ‘next_collection’, ‘assign_nearby’, ‘direct_pickup’, ‘direct’, ‘direct_to’, ‘render_cargo’, ‘equipped_worker’, ‘clearing’

## colony/jobs/dispatch.rs
[Source](../../game/src/colony/jobs/dispatch.rs)

**Data** · ‘Request’

**Functions** · ‘start’

## colony/jobs/escort.rs
[Source](../../game/src/colony/jobs/escort.rs)

**Data** · ‘GRIP’

**Functions** · ‘leading’, ‘claim’, ‘handler’, ‘available’, ‘removed’, ‘eligible’, ‘blocked’, ‘start’, ‘plan’, ‘refresh’, ‘pace’, ‘yard’

## colony/jobs/fishing.rs
[Source](../../game/src/colony/jobs/fishing.rs)

**Data** · ‘REEL_AT’, ‘LAND_AT’, ‘BANK_DIRECTIONS’, ‘Target’, ‘Trip’, ‘STRIKE’

**Functions** · ‘new’, ‘resumable’, ‘cancel_fishing_order’, ‘fishing_pose’, ‘is_water’, ‘is_bank’, ‘clear_cast’, ‘gear’, ‘can_continue’, ‘scheduled’, ‘plan’, ‘cast’, ‘finish_trip’, ‘eel’, ‘reserved’, ‘clear_strike’, ‘swimming’, ‘live_eel’, ‘hunt_path’, ‘hunt_plan’, ‘hunt_scheduled’, ‘issue_hunt’, ‘hunt_continue’, ‘refresh_hunt’, ‘finish_hunt’, ‘shore’, ‘supply’

## colony/jobs/harvest.rs
[Source](../../game/src/colony/jobs/harvest.rs)

**Data** · ‘TREE_HITS’, ‘CONTAINER_HP’, ‘CONTAINER_SEGMENTS’, ‘BAR_HOLD’, ‘BAR_FADE’, ‘DAY’, ‘State’, ‘Supplies’, ‘Form’, ‘Debris’, ‘Game’, ‘GAME’, ‘fn’, ‘CORPSE_ROW’, ‘SKELETON_ROW’, ‘BREAK_DOWN’, ‘Fruit’, ‘GRAIN_YIELD’, ‘STAGE’, ‘BUSH_KINDS’, ‘APPLE_TREE’, ‘HEALWORT’, ‘PLANT_LABELS’, ‘SEED_FOOD’, ‘SEEDLING_SCALE’, ‘YOUNG_SCALE’, ‘BUSH_STICKS’, ‘Carcass’, ‘Hit’, ‘ResourceTarget’, ‘Models’, ‘SupplyText’, ‘Count’, ‘Tinted’, ‘Remnant’, ‘SceneKey’, ‘TreeBar’

**Functions** · ‘butcher_yield’, ‘species’, ‘steps’, ‘state’, ‘dropped’, ‘started’, ‘found_feather’, ‘product’, ‘ground_stacks’, ‘haulable_debris’, ‘same_haulable_debris’, ‘take_haulable_debris’, ‘wild_products’, ‘hunting_extras’, ‘extras’, ‘new’, ‘cuts’, ‘butcher_hint’, ‘store_wood’, ‘fragments’, ‘wood’, ‘blood_footprint’, ‘position’, ‘axis’, ‘remains’, ‘carcass_name’, ‘selection_label’, ‘selection_bounds’, ‘hit_dimensions’, ‘hit’, ‘tree’, ‘fruit_rate’, ‘fruit_plant’, ‘ripe_apples’, ‘bush’, ‘variety’, ‘bush_size’, ‘seedling’, ‘healwort_seedling’, ‘berry_item’, ‘fruit’, ‘bush_ready’, ‘search_bush’, ‘take_bush’, ‘pick_apples’, ‘take_apples’, ‘fell_for_stockpile’, ‘gather’, ‘base’, ‘loot’, ‘contents’, ‘withdraw’, ‘consume’, ‘sphere’, ‘trunk’, ‘animal_hit’, ‘chop’, ‘scatter’, ‘fallen’, ‘fallen_from’, ‘impact’, ‘advance’, ‘advance_growth’, ‘falling’, ‘aimed’, ‘available_body’, ‘check_empty’, ‘actions’, ‘take’, ‘stone_arrows’, ‘craft’, ‘worn’, ‘index’, ‘preview’, ‘setup’, ‘supply_text’, ‘flash’, ‘draw’, ‘breakable’, ‘container_damage’, ‘hit_container’, ‘container_bar’, ‘actor_hit’, ‘tree_bar’, ‘tree_bars’, ‘install’, ‘yard’

## colony/jobs/relocation.rs
[Source](../../game/src/colony/jobs/relocation.rs)

**Functions** · ‘placed_prop’, ‘movable’, ‘privy_front’, ‘cells’, ‘occupies’, ‘at_destination’, ‘destination_object_on_floor’, ‘designate_relocate’, ‘designate_relocate_on_floor’, ‘designate_checked’, ‘relocation_target’, ‘relocation_level’, ‘relocation_destination’, ‘can_relocate’, ‘task’, ‘object_index’, ‘relocation_carriers’, ‘order’, ‘valid’, ‘reserved_by_worker’, ‘source_in_use’, ‘delivery_path’, ‘pickup_path’, ‘plan’, ‘plan_at’, ‘refresh’, ‘finish’

## colony/jobs/saved_work.rs
[Source](../../game/src/colony/jobs/saved_work.rs)

**Data** · ‘Work’

**Functions** · ‘supported’, ‘safe_path’, ‘capture’, ‘valid’, ‘resume’, ‘restore’, ‘villager_map’, ‘round_trip’

## colony/jobs/tools.rs
[Source](../../game/src/colony/jobs/tools.rs)

**Data** · ‘Source’, ‘Pickup’, ‘Lot’, ‘Hold’, ‘Claims’, ‘SupplyRoute’, ‘SupplyWalk’

**Functions** · ‘work_speed’, ‘hunt_use’, ‘required’, ‘has_tool’, ‘equip_tool’, ‘trip’, ‘light_trip_with’, ‘prepare_lit’, ‘prepare_for_work’, ‘resumable’, ‘read’, ‘except’, ‘add’, ‘held’, ‘locked’, ‘free_drop’, ‘free_units’, ‘blocked’, ‘empty’, ‘describe’, ‘stock’, ‘supplies’, ‘matching_supplies’, ‘ground_seed_available’, ‘stored’, ‘pack’, ‘start’, ‘plan’, ‘advance’, ‘prepare’, ‘prepare_sources’, ‘collect’

## colony/jobs/work_gauntlet.rs
[Source](../../game/src/colony/jobs/work_gauntlet.rs)

**Functions** · ‘run’, ‘care_conflict’, ‘set_rank’, ‘kitchen_watch’, ‘mixed_rank_competition’, ‘is_cook’, ‘make_kitchen’

## colony/life/beds.rs
[Source](../../game/src/colony/life/beds.rs)

**Functions** · ‘is_bed’, ‘eligible’, ‘owner’, ‘assigned_bed’, ‘permits’, ‘sleep_denial’, ‘assign’, ‘clear_copy’

## colony/life/diet.rs
[Source](../../game/src/colony/life/diet.rs)

**Data** · ‘MealPolicy’

**Functions** · ‘next’, ‘label’, ‘cooked’, ‘may_eat’, ‘human_food’, ‘preference’, ‘comfort_bonus’

## colony/life/lighting.rs
[Source](../../game/src/colony/life/lighting.rs)

**Functions** · ‘carried’, ‘mounted’, ‘needs’, ‘camp_supplies’, ‘commit’, ‘take’, ‘light_site’, ‘needs_hands’, ‘equip’, ‘prepare’, ‘rate’, ‘check_support’

## colony/life/moodle_art.rs
[Source](../../game/src/colony/life/moodle_art.rs)

**Data** · ‘N’, ‘INK’, ‘PAPER’, ‘GLYPHS’

**Functions** · ‘tile’, ‘symbol’, ‘icon’

## colony/life/moodles.rs
[Source](../../game/src/colony/life/moodles.rs)

**Data** · ‘COUNT’, ‘STATES’, ‘HELP’, ‘State’, ‘Faces’, ‘Row’, ‘Hint’

**Functions** · ‘symbol’, ‘active’, ‘setup’, ‘update’

## colony/life/needs.rs
[Source](../../game/src/colony/life/needs.rs)

**Data** · ‘Needs’

**Functions** · ‘default’, ‘sleep_time’, ‘recover_seated’, ‘decay’, ‘efficiency’, ‘work_efficiency’, ‘reserve_factor’, ‘permits’, ‘wild’, ‘sow_zone’, ‘grow’, ‘covered_water’, ‘source’, ‘outhouse’, ‘toilet_at’, ‘is_seat’, ‘seat_tile’, ‘seat_at’, ‘water_sources’, ‘choices’, ‘choices_with_routes’, ‘satisfy’, ‘schedule’, ‘schedule_with_routes’, ‘worker’

## colony/life/privy.rs
[Source](../../game/src/colony/life/privy.rs)

**Data** · ‘DURATION’, ‘Visit’

**Functions** · ‘privy_odor’, ‘fixture’, ‘entrance’, ‘in_front’, ‘occupied’, ‘ready’, ‘door’, ‘privy_door’, ‘privy_at’, ‘visit_time’, ‘visit’

## colony/life/roof.rs
[Source](../../game/src/colony/life/roof.rs)

**Data** · ‘RainCover’

**Functions** · ‘shelter’, ‘refresh_rain_cover’, ‘under’, ‘torch_lit’, ‘covered’, ‘bed_position’, ‘rest_rate’, ‘bed_comfort’, ‘watch_bed_privacy’, ‘production_rate’

## colony/medical_ui.rs
[Source](../../game/src/colony/medical_ui.rs)

**Data** · ‘CareToggle’, ‘CarePanel’, ‘CareReadout’, ‘CareButton’, ‘UiState’

**Functions** · ‘setup’, ‘row’, ‘cycle’, ‘priority_label’, ‘item_count’, ‘readout’, ‘update’, ‘valid_operation’, ‘stage’, ‘install’

## colony/medicine/medical_emergency.rs
[Source](../../game/src/colony/medicine/medical_emergency.rs)

**Functions** · ‘ward’, ‘give’

## colony/medicine.rs
[Source](../../game/src/colony/medicine.rs)

**Data** · ‘Care’, ‘Key’, ‘Task’

**Functions** · ‘default’, ‘label’, ‘seconds’, ‘doctor’, ‘target’, ‘task’, ‘water_trip’, ‘down’, ‘bed’, ‘patient’, ‘approach’, ‘route’, ‘available’, ‘patient_at’, ‘care_blocker’, ‘visit_patient’, ‘emergency’, ‘respond’, ‘rounds’, ‘plan’, ‘fuel’, ‘follow’, ‘replacement’, ‘operation’, ‘finish’

## colony/mod.rs
[Source](../../game/src/colony/mod.rs)

**Data** · ‘BUILD_HITS’, ‘DAY_SECONDS’, ‘Colony’, ‘Person’, ‘SavedRank’, ‘NAMES’, ‘CHOPPING_AXE’, ‘WorkPose’, ‘Action’, ‘Job’, ‘WALK_SPEED’, ‘Pack’, ‘Control’, ‘Readout’, ‘DutyRow’, ‘ACTIONS’, ‘LABELS’, ‘DUTIES’, ‘GAME’

**Functions** · ‘resident’, ‘privy_busy’, ‘founder_settlement’, ‘started_alone’, ‘default’, ‘serialize’, ‘deserialize’, ‘initial_skill’, ‘normal_priority’, ‘read_warden_priority’, ‘cooking_at’, ‘route_points’, ‘priorities’, ‘warden_priority’, ‘set_warden_priority’, ‘work_rank’, ‘allows’, ‘permits_job’, ‘can_do_custody’, ‘cycle_priority’, ‘routine’, ‘cycle_hour’, ‘build_progress’, ‘active_work’, ‘work_pose’, ‘holds_stock’, ‘holds_furniture’, ‘stock_reach’, ‘stock_grip’, ‘show_bite’, ‘need_pose’, ‘activity’, ‘hunting_rank’, ‘treating_wound’, ‘eat_carried_meal’, ‘meal_policy’, ‘eat_carried_meal_with’, ‘has_food’, ‘eat_carried’, ‘pack_ration’, ‘drink_cup’, ‘admire’, ‘eat_portion’, ‘eat_ration’, ‘replay_thirst’, ‘new’, ‘warming’, ‘seated_at’, ‘resting’, ‘autonomous_rest’, ‘replan_if_awake’, ‘sleeping_bed’, ‘player_sleeping’, ‘wake’, ‘river_reservation’, ‘job’, ‘cancel’, ‘wait_for_work’, ‘assign’, ‘anchor’, ‘tile’, ‘center’, ‘label’, ‘crop’, ‘seconds’, ‘skill’, ‘snapshot_orders’, ‘restore_orders’, ‘direct’, ‘walk_floor’, ‘toggle_draft’, ‘work’, ‘meal_value’, ‘finish’, ‘next_grain’, ‘finish_with_routes’, ‘within_reach’, ‘manual’, ‘plan’, ‘ranked_work’, ‘start_scheduled’, ‘crop_action’, ‘assign_crop’, ‘try_crop’, ‘plan_crop’, ‘sleep’, ‘tick’, ‘advance_clock’, ‘advance_elapsed’, ‘test_advance’, ‘simulate’, ‘simulate_with_fish’, ‘setup’, ‘values’, ‘request’, ‘focus’, ‘buttons’, ‘display’, ‘shortcut’, ‘install’, ‘sleeping_town’

## colony/nav.rs
[Source](../../game/src/colony/nav.rs)

**Data** · ‘DIR’, ‘YardMask’, ‘Cell’, ‘Step’, ‘RelocationChecks’, ‘Routes’, ‘LIMIT’

**Functions** · ‘bucket’, ‘include’, ‘near’, ‘yard’, ‘room’, ‘shift’, ‘point’, ‘can_move’, ‘link’, ‘link_access’, ‘locate’, ‘pos’, ‘rebuild’, ‘ground_index’, ‘waypoint’, ‘connect_treads’, ‘chase’, ‘pursuit’, ‘firing_lane’, ‘escort_clear’, ‘clear_spawn’, ‘watch_water’, ‘nearest_work’, ‘prison_path’, ‘route’, ‘search’, ‘open_water’, ‘swim_point’, ‘return_to_bank’, ‘search_with_water’, ‘search_recording_failure’, ‘approach’, ‘river_path’, ‘adjacent_person’, ‘storage_route’, ‘pickup_path’, ‘floor_path’, ‘find’, ‘cooking_path’, ‘fixture_path’, ‘build_path’, ‘relocation_room’, ‘beside_relocation’, ‘relocation_sides’, ‘relocation_pocket’, ‘closed_area’, ‘can_approach_relocation’, ‘surface_height’, ‘relocation_path’, ‘fishing_bank’, ‘bed’, ‘bed_route’, ‘advance’, ‘inn’

## colony/pack/book/catalog_tests.rs
[Source](../../game/src/colony/pack/book/catalog_tests.rs)


## colony/pack/book/gathering.rs
[Source](../../game/src/colony/pack/book/gathering.rs)

**Data** · ‘Access’, ‘Bundle’, ‘Trip’

**Functions** · ‘pack’, ‘take’, ‘gather’, ‘available_stock’, ‘fetching’, ‘fetch_step’

## colony/pack/book/kitchen.rs
[Source](../../game/src/colony/pack/book/kitchen.rs)

**Data** · ‘TAN_SECONDS’, ‘Source’, ‘Ingredients’, ‘Batch’

**Functions** · ‘loose_hide’, ‘load_rack’, ‘advance_racks’, ‘butcher_choices’, ‘bench_rows’, ‘choice’, ‘selected’, ‘select’, ‘order’, ‘reorder’, ‘item’, ‘count’, ‘keep’, ‘any_keep’, ‘toggle_keep’, ‘clear’, ‘adjust’, ‘recipe’, ‘crafting’, ‘row_details’, ‘details’, ‘plan’, ‘stock’, ‘needed’, ‘satisfied’, ‘reserve’, ‘row_plan’, ‘available’, ‘has_retained_tool’, ‘next_batch’, ‘next_with’, ‘shortage’, ‘missing_label’, ‘missing’, ‘tool’, ‘ready’, ‘plan_worker’, ‘finish’, ‘finish_worker’

## colony/pack/book/overhead.rs
[Source](../../game/src/colony/pack/book/overhead.rs)

**Data** · ‘CraftRow’, ‘Overhead’

**Functions** · ‘output_item’, ‘update’

## colony/pack/book/queue.rs
[Source](../../game/src/colony/pack/book/queue.rs)

**Data** · ‘SavedBook’, ‘SavedOrder’

**Functions** · ‘snapshot’, ‘restore’, ‘select_order’, ‘selected_held’, ‘activate_next’, ‘toggle_selected’, ‘prioritize’, ‘enqueue_ready’, ‘remove_selected’, ‘reset_walk’, ‘reserved’, ‘free_stock’

## colony/pack/book/ui.rs
[Source](../../game/src/colony/pack/book/ui.rs)

**Data** · ‘PAPER’, ‘GOLD’, ‘QUIET’, ‘READY’, ‘NO’, ‘INK’, ‘EDGE’, ‘PANEL’, ‘Act’, ‘Line’, ‘Icon’

**Functions** · ‘text’, ‘button’, ‘setup’, ‘input’, ‘rack_progress’, ‘draw’

## colony/pack/book.rs
[Source](../../game/src/colony/pack/book.rs)

**Data** · ‘MATERIAL_ROWS’, ‘CATEGORIES’, ‘Output’, ‘Station’, ‘Stations’, ‘Recipe’, ‘Book’, ‘CraftOrder’, ‘From’, ‘Stock’, ‘GROUPS’, ‘ROWS’

**Functions** · ‘label’, ‘missing’, ‘at’, ‘for_kind’, ‘production_station’, ‘has’, ‘add’, ‘reinforces’, ‘retained’, ‘seconds’, ‘section’, ‘name’, ‘offcuts’, ‘title’, ‘cost’, ‘placed’, ‘masonry_cost’, ‘build_cost’, ‘construction_cost’, ‘garment_cost’, ‘camp_recipe’, ‘prop_craft_cost’, ‘source_anchor’, ‘recipes’, ‘arena_catalog’, ‘open_crafting’, ‘open_production’, ‘includes’, ‘preview_rect’, ‘enqueue’, ‘advance’, ‘status’, ‘eligible’, ‘allocate’, ‘read’, ‘inventory’, ‘limit’, ‘stage’, ‘production_in_reach’, ‘reachable_stations’, ‘placement_anchor’, ‘valid_site’, ‘make’, ‘source_name’, ‘sources’, ‘availability’, ‘visible’, ‘setup’, ‘one’, ‘pick’

## colony/pack/delivery.rs
[Source](../../game/src/colony/pack/delivery.rs)

**Data** · ‘Destination’, ‘Source’, ‘Order’

**Functions** · ‘quick_store’, ‘from’, ‘reachable’, ‘outline’, ‘target’, ‘from_row’, ‘deposit’, ‘take’, ‘edge_pan’, ‘new’, ‘advance’

## colony/pack.rs
[Source](../../game/src/colony/pack.rs)

**Data** · ‘Equipment’, ‘Drop’, ‘Session’, ‘TownLoot’, ‘Filter’, ‘Move’, ‘Bulk’, ‘REACH_SQ’, ‘GroundItem’, ‘GroundVisuals’

**Functions** · ‘work_use’, ‘worn_armor’, ‘has_water’, ‘refill_canteens’, ‘take_water’, ‘wet_clothing’, ‘dry_clothing’, ‘clothing_wetness’, ‘has_loose’, ‘work_uses’, ‘reinforced’, ‘default’, ‘armor_points’, ‘seed_count’, ‘fishing_bait’, ‘holds_rod’, ‘equip_fishing_rod’, ‘organize_legacy’, ‘selected_condition’, ‘outfit’, ‘sync_readied_gear’, ‘ready_staff’, ‘age’, ‘spoiled_stack’, ‘has_food’, ‘carry_speed’, ‘spend_food’, ‘take_ration’, ‘ammo’, ‘shoot’, ‘worn_bags’, ‘capture’, ‘load’, ‘apply’, ‘sync’, ‘valid’, ‘parent_bag’, ‘parent_offset’, ‘bag_available’, ‘open_inner’, ‘back_container’, ‘select_container’, ‘playing’, ‘prepare’, ‘group’, ‘place’, ‘begin’, ‘interrupted’, ‘progress’, ‘refresh_loot’, ‘discover’, ‘claim_loot’, ‘transfer’, ‘route_item’, ‘collect_into’, ‘extract’, ‘pack_wood’, ‘craft_nearby’, ‘interact’, ‘tabletop’, ‘tabletop_at’, ‘commit’, ‘drink_carried’, ‘use_supply’, ‘receive_catch’, ‘receive_ground’, ‘move_drop’, ‘take_drop’, ‘field_grain’, ‘ground’, ‘visibility’, ‘mark_source’, ‘ground_visibility’, ‘install’, ‘spill_body’, ‘item’, ‘setup’, ‘show’

## colony/people/captivity.rs
[Source](../../game/src/colony/people/captivity.rs)

**Data** · ‘Blocker’, ‘Retry’, ‘Custody’, ‘Service’

**Functions** · ‘advice’, ‘warding’, ‘job_label’, ‘duty_rank’, ‘defer’, ‘status’, ‘ordered’, ‘detained’, ‘busy’, ‘knock_out’, ‘button’, ‘label’, ‘cell’, ‘bed_for’, ‘action’, ‘rank’, ‘same_need’, ‘water’, ‘demands’, ‘patient’, ‘local_food’, ‘take’, ‘recover’, ‘bucket’, ‘independent’, ‘self_care’, ‘end_duty’, ‘serve’, ‘delivery’, ‘escort’, ‘treat’, ‘plan’, ‘release’, ‘tick’, ‘exercise’

## colony/people/cell.rs
[Source](../../game/src/colony/people/cell.rs)

**Data** · ‘SIDES’

**Functions** · ‘tile_at’, ‘tiles’, ‘route’, ‘demo’

## colony/people/visitors.rs
[Source](../../game/src/colony/people/visitors.rs)

**Data** · ‘Events’

**Functions** · ‘draw’, ‘guest’, ‘offer’, ‘decide’, ‘resolve’, ‘tick’

## colony/settlement/animals.rs
[Source](../../game/src/colony/settlement/animals.rs)

**Data** · ‘Order’, ‘Mark’

**Functions** · ‘unstarted’, ‘tile’, ‘prey’, ‘herd_eligible’, ‘paint’, ‘jobs’, ‘marks’, ‘finish’

## colony/settlement/discoveries.rs
[Source](../../game/src/colony/settlement/discoveries.rs)

**Data** · ‘PROJECTS’, ‘CULTIVATION’, ‘FIELD_CARE’, ‘SEED_SELECTION’, ‘STUDY_MINUTES’, ‘Research’

**Functions** · ‘eq’, ‘is_empty’, ‘complete’, ‘available’, ‘select’, ‘status’, ‘grain_yield’, ‘tending_progress’, ‘sowing_progress’, ‘advance’

## colony/settlement/filters.rs
[Source](../../game/src/colony/settlement/filters.rs)

**Data** · ‘FilterState’, ‘FilterGroup’, ‘WOOD’, ‘STONE’, ‘FOOD’, ‘SUPPLIES’, ‘GEAR’, ‘GROUPS’

**Functions** · ‘item_name’, ‘group_index’, ‘default_group’, ‘state’, ‘set_group’, ‘set_item’, ‘zone’

## colony/settlement/growing.rs
[Source](../../game/src/colony/settlement/growing.rs)

**Data** · ‘Growing’, ‘Crop’, ‘ALL’, ‘fn’, ‘CropWork’, ‘CropJob’

**Functions** · ‘default’, ‘next’, ‘seed_stock’, ‘sow_seed’, ‘fresh_seed’, ‘steal_seed’, ‘harvested_field’, ‘annual_crop’, ‘is_crop’, ‘ground_crop’, ‘soil’, ‘crop_work’, ‘crop_jobs’, ‘work’, ‘stage_job’, ‘finish_crop’, ‘farmer’

## colony/settlement/mining.rs
[Source](../../game/src/colony/settlement/mining.rs)

**Data** · ‘BlockHit’

**Functions** · ‘size_steps’, ‘resize’, ‘pick’, ‘pick_view’, ‘pick_physical’, ‘pick_at_cut’, ‘full_block’, ‘draw_hover’, ‘can_break’, ‘mark’, ‘break_block’, ‘clear_empty_orders’

## colony/settlement/mod.rs
[Source](../../game/src/colony/settlement/mod.rs)

**Data** · ‘Cell’, ‘Plan’, ‘Zone’, ‘Order’, ‘PickupKey’, ‘Kind’, ‘Tool’, ‘Stroke’, ‘PileIndex’

**Functions** · ‘empty’, ‘zone_at’, ‘area_at’, ‘in_growing_zone’, ‘stockpile’, ‘accepts’, ‘parse’, ‘exposed_slice_faces’, ‘visible’, ‘cell’, ‘forbidden’, ‘available’, ‘candidates’, ‘target’, ‘push’, ‘pause’, ‘paint’, ‘apply_stroke’, ‘mine_order’, ‘replace_work_orders’, ‘paint_swimmers’, ‘apply’, ‘room’, ‘new’, ‘merge_room’, ‘destination’, ‘destination_with_index’, ‘deposit’, ‘sticks’

## colony/settlement/work.rs
[Source](../../game/src/colony/settlement/work.rs)

**Data** · ‘OCHRE’, ‘FLOOR_OCHRE’, ‘BUILT’

**Functions** · ‘is_site_work’, ‘building’, ‘anchor’, ‘ground_object’, ‘is_floor’, ‘removable_prop’, ‘can_remove’, ‘object_matches’, ‘object_target’, ‘removal_order’, ‘mark_deconstruction’, ‘ground_paint’, ‘smoothed_height’, ‘drop_cell’, ‘claimable’, ‘candidates’, ‘neighbors’, ‘markable’, ‘valid’, ‘deconstruct’, ‘finish’

## colony/storage.rs
[Source](../../game/src/colony/storage.rs)

**Data** · ‘Goods’, ‘Bin’, ‘Cart’, ‘Storage’, ‘Place’, ‘STOCK_ITEMS’

**Functions** · ‘gear’, ‘default’, ‘seed_room’, ‘age_supplies’, ‘empty’, ‘from’, ‘capacity’, ‘default_crate_rules’, ‘garden_rules’, ‘rules’, ‘crate_rules’, ‘crate_rules_mut’, ‘world’, ‘anchor’, ‘bin’, ‘bin_mut’, ‘goods’, ‘goods_mut’, ‘limit’, ‘available_limit’, ‘fixture_accepts’, ‘allowed_fixture’, ‘accepts’, ‘put’, ‘move_goods’, ‘cart_slots’, ‘remove_cart_storage’, ‘cargo’, ‘stores’, ‘rank’, ‘ground_stocks’, ‘ordered’, ‘destinations’, ‘stockpile_food’, ‘food_sources’, ‘deposit’, ‘eat’, ‘take_grain’, ‘totals’, ‘used’, ‘transfer’, ‘boxes’, ‘migrate_tables’, ‘drop_point’, ‘nearby’, ‘equipment’, ‘open_crate’, ‘open_cart’, ‘toggle’, ‘ground_stores’, ‘access’, ‘occupancy’, ‘contents’, ‘take_gear’, ‘withdraw’, ‘take_bundle’, ‘remove_units’, ‘stow’, ‘stow_room’, ‘garden_stores’, ‘stow_loot’, ‘ingredient_wear’, ‘store_sticks’, ‘stocked_feeders’, ‘feeder’, ‘feed’, ‘ingredient_count’, ‘spend_ingredient’

## colony/triage.rs
[Source](../../game/src/colony/triage.rs)

**Functions** · ‘eligible’, ‘treat’, ‘patient’

## colony/watch/camp/bakery.rs
[Source](../../game/src/colony/watch/camp/bakery.rs)

**Data** · ‘Step’

**Functions** · ‘label’, ‘output’, ‘station’, ‘living’, ‘mill_reserve’, ‘claimed’, ‘enough_batches’, ‘ingredients’, ‘portions’, ‘mill_target’, ‘meal’, ‘start_batch’, ‘assign’, ‘finish’

## colony/watch/camp/clothes.rs
[Source](../../game/src/colony/watch/camp/clothes.rs)

**Functions** · ‘needs’, ‘unmet’, ‘assign’, ‘ready’, ‘sew’, ‘wear’

## colony/watch/camp/downtime.rs
[Source](../../game/src/colony/watch/camp/downtime.rs)

**Data** · ‘Step’, ‘TOOLS’, ‘PRACTICE’, ‘PRACTICE_CAP’

**Functions** · ‘label’, ‘goal’, ‘seconds’, ‘item’, ‘repair_parts’, ‘can_repair’, ‘can_practice’, ‘assign’, ‘finish’

## colony/watch/camp/growth.rs
[Source](../../game/src/colony/watch/camp/growth.rs)

**Data** · ‘Step’

**Functions** · ‘label’, ‘goal’, ‘seconds’, ‘item’, ‘inside_bed’, ‘bed_slot’, ‘furnish’, ‘assign’, ‘finish’

## colony/watch/camp/hunt.rs
[Source](../../game/src/colony/watch/camp/hunt.rs)

**Functions** · ‘migrate’, ‘safe_trip’, ‘carcasses’, ‘prey’, ‘assign’, ‘finish’

## colony/watch/camp/livestock.rs
[Source](../../game/src/colony/watch/camp/livestock.rs)

**Data** · ‘BUFFER_TILES’, ‘GRAZE_RADIUS’, ‘Step’

**Functions** · ‘label’, ‘goal’, ‘seconds’, ‘item’, ‘predators’, ‘clearance’, ‘retreat’, ‘deer’, ‘grain_reserve’, ‘assign’, ‘finish’

## colony/watch/camp/rooms.rs
[Source](../../game/src/colony/watch/camp/rooms.rs)

**Functions** · ‘role’, ‘purpose’, ‘ranked’, ‘homes’, ‘barracks’, ‘reachable_floors’, ‘bunks’, ‘sleeping_rooms’, ‘room_id’, ‘side_cells’, ‘stove_site’, ‘chapel’, ‘chapel_slots’, ‘chapel_site’, ‘plan’, ‘assign’

## colony/watch/camp.rs
[Source](../../game/src/colony/watch/camp.rs)

**Data** · ‘AXE’, ‘Task’, ‘Fixture’, ‘FIXTURES’, ‘STONE’, ‘UPSTAIRS_COST’

**Functions** · ‘fixture_kind’, ‘work_rank’, ‘permitted’, ‘label’, ‘goal’, ‘seconds’, ‘item’, ‘base’, ‘pos’, ‘ground’, ‘stock_tile’, ‘pile’, ‘put’, ‘spend’, ‘scatter’, ‘held’, ‘busy’, ‘order’, ‘local’, ‘pickup_count’, ‘gather_cells’, ‘gather’, ‘make’, ‘request’, ‘missing’, ‘setup_cost’, ‘pending_bed’, ‘needs_floor’, ‘privy_site’, ‘campsite’, ‘move_bedding’, ‘prepared’, ‘walkable_landing’, ‘connected_landings’, ‘upstairs_site’, ‘building_entrance’, ‘setup_floor’, ‘setup’, ‘wake_for_need’, ‘keep_logs’, ‘timber_work’, ‘supply_defense’, ‘construction_work’, ‘personal’, ‘assign’, ‘idle’, ‘finish’

## colony/watch/defense_check.rs
[Source](../../game/src/colony/watch/defense_check.rs)

**Functions** · ‘tick’, ‘check’

## colony/watch/defenses.rs
[Source](../../game/src/colony/watch/defenses.rs)

**Data** · ‘STREETS’

**Functions** · ‘gates’, ‘walls’, ‘lanes’, ‘bank’, ‘circuit’, ‘reserved’, ‘clear’, ‘soft’, ‘choose’, ‘plan’

## colony/watch/record.rs
[Source](../../game/src/colony/watch/record.rs)

**Data** · ‘Span’, ‘Recorder’

**Functions** · ‘stamp’, ‘duration’, ‘start’, ‘start_scenario’, ‘saving’, ‘write’, ‘flush’, ‘speed’, ‘note’, ‘elapsed’, ‘livelihood’, ‘result’, ‘build’, ‘event’, ‘stop’, ‘final_sample’, ‘observe’, ‘text’, ‘drop’

## colony/watch/townscape.rs
[Source](../../game/src/colony/watch/townscape.rs)

**Functions** · ‘reserved’, ‘design’, ‘needs_chapel’, ‘choose’, ‘build’, ‘open_entry’

## colony/watch.rs
[Source](../../game/src/colony/watch.rs)

**Functions** · ‘headless’, ‘prepare_custody’, ‘run_days’, ‘slot_sample’, ‘simulate’, ‘take_over’, ‘prepare_camp’, ‘open_ground’, ‘stocked_site’, ‘choose_store’, ‘field_site’, ‘founding_job’, ‘release’, ‘world’, ‘settlement’, ‘settlement_on’, ‘arrive’, ‘describe’, ‘indoor_beds’, ‘provisions’, ‘admission’, ‘weather’, ‘plan’

## combat/archery.rs
[Source](../../game/src/combat/archery.rs)

**Data** · ‘Strand’, ‘Arrow’, ‘Shot’, ‘REST’, ‘TIP’, ‘Flying’, ‘Target’, ‘Embedded’, ‘Flight’, ‘SHAFT’

**Functions** · ‘new’, ‘string’, ‘tilt’, ‘solve’, ‘palm’, ‘arms’, ‘tackle’, ‘from_fighter’, ‘sweep’, ‘position’, ‘projectile’, ‘depth’, ‘advance’, ‘surface_depth’, ‘embedded_pose’, ‘lodged_depth’, ‘preview’

## combat/fortify.rs
[Source](../../game/src/combat/fortify.rs)

**Data** · ‘LIMIT’, ‘GRID_X’, ‘GRID_Z’, ‘Fort’, ‘Plan’, ‘Ghost’

**Functions** · ‘center’, ‘cells’, ‘hits’, ‘boxes’, ‘push’, ‘arena’, ‘clear_spawn’, ‘label’, ‘allowed’, ‘obstacle’, ‘cover’, ‘intersection’, ‘strike’, ‘paint’, ‘input’, ‘resolve’

## combat/health.rs
[Source](../../game/src/combat/health.rs)

**Data** · ‘LABEL’, ‘MAX’, ‘Bleed’, ‘Drop’, ‘CorpsePool’, ‘BodyId’, ‘Pool’

**Functions** · ‘severity’, ‘leg’, ‘arm’, ‘walk_factor’, ‘draw_strength’, ‘melee_strength’, ‘armor_slot’, ‘protected’, ‘wound’, ‘summary’, ‘fracture’, ‘bleed_rate’, ‘rate’, ‘needs_stitch’, ‘heals_naturally’, ‘recover’, ‘lose_blood’, ‘corpse_pools’, ‘bleed’, ‘interval’, ‘drip’, ‘particles’

## combat/hit.rs
[Source](../../game/src/combat/hit.rs)

**Data** · ‘Hit’, ‘TownSurface’, ‘HitTest’

**Functions** · ‘owner’, ‘cast’, ‘first_contact’, ‘first_matching’, ‘blueprint’, ‘town_surface’, ‘fauna_hit’, ‘scenery’, ‘entry’, ‘trace’, ‘span’, ‘intersect’

## combat/melee.rs
[Source](../../game/src/combat/melee.rs)

**Functions** · ‘pick’, ‘pick_ray’, ‘in_reach’

## combat/palisade.rs
[Source](../../game/src/combat/palisade.rs)

**Data** · ‘STEPS’

**Functions** · ‘unit’, ‘links’, ‘preview_links’, ‘links_in’, ‘spans’, ‘spawn’

## combat/stash.rs
[Source](../../game/src/combat/stash.rs)

**Data** · ‘Snapshot’, ‘Save’

**Functions** · ‘folder’, ‘restore_inventory’, ‘matches’, ‘capture’, ‘apply’, ‘load’, ‘autosave’, ‘save_if_changed’

## combat/waves.rs
[Source](../../game/src/combat/waves.rs)

**Data** · ‘Waves’

**Functions** · ‘roster’, ‘equip_undead’, ‘wear_message’, ‘absorb_arrow’, ‘zombie_hit’, ‘over’, ‘nearest’, ‘start_waves’, ‘next_wave’, ‘wave_status’, ‘tick’

## content/embedded/lib.rs
[Source](../../game/src/content/embedded/lib.rs)


## content/library/animals.rs
[Source](../../game/src/content/library/animals.rs)

**Data** · ‘Clip’, ‘FaunaFrame’, ‘NamedFrame’, ‘Tracks’, ‘EelFrame’, ‘EelClip’, ‘EelMotion’, ‘EelRest’

**Functions** · ‘reload’, ‘stem’, ‘model’, ‘build’, ‘indices’, ‘interpolate’, ‘matrix’, ‘packed’, ‘turn’, ‘smooth’, ‘pulse’, ‘height’, ‘study’, ‘pose’, ‘deform’, ‘loose_pose’

## content/library/browser_catalog.rs
[Source](../../game/src/content/library/browser_catalog.rs)

**Functions** · ‘library_file’, ‘source’, ‘catalog’, ‘export_library’

## content/library/json.rs
[Source](../../game/src/content/library/json.rs)

**Data** · ‘Fields’

**Functions** · ‘label’, ‘field’, ‘wrap_field’

## content/library/mod.rs
[Source](../../game/src/content/library/mod.rs)

**Data** · ‘Type’, ‘Letter’, ‘Preview’, ‘Shelf’, ‘Card’, ‘FILTERS’, ‘NAV’, ‘Grid’

**Functions** · ‘fonts’, ‘load’, ‘cards’, ‘fallback_section’, ‘browse’, ‘model_variants’, ‘matches’, ‘new’, ‘capacity’, ‘detail_y’

## content/library/people.rs
[Source](../../game/src/content/library/people.rs)

**Functions** · ‘model’, ‘gear_key’, ‘bounds’, ‘mark_condition’, ‘build’, ‘skin’, ‘pose’

## content/library/sheet_mesh.rs
[Source](../../game/src/content/library/sheet_mesh.rs)

**Functions** · ‘triangles’, ‘export’

## content/library/sheets.rs
[Source](../../game/src/content/library/sheets.rs)

**Data** · ‘Viewer’

**Functions** · ‘filename’, ‘pan’, ‘size’, ‘zoom’

## content/library/stage.rs
[Source](../../game/src/content/library/stage.rs)

**Data** · ‘Models’, ‘Stage’

**Functions** · ‘atlas’, ‘id_for’, ‘bounds’, ‘new’, ‘animate’, ‘prop’

## content/workshop/capabilities.rs
[Source](../../game/src/content/workshop/capabilities.rs)

**Data** · ‘Profile’, ‘Registry’

**Functions** · ‘lookup’, ‘path’, ‘display’, ‘alias_of’, ‘variant_of’, ‘enabled’, ‘has’, ‘item_has’, ‘resident_flag’, ‘furniture_capacity’, ‘describe’

## content/workshop/mod.rs
[Source](../../game/src/content/workshop/mod.rs)

**Data** · ‘CardMap’, ‘SLOTS’, ‘MODEL_BYTES’

**Functions** · ‘parse_cards’, ‘card_metadata’, ‘discover’, ‘native’, ‘model_bytes’, ‘library_root’, ‘read_local’, ‘refresh’, ‘stable_ids’, ‘vault_model’, ‘scan’, ‘file’, ‘texture’, ‘valid’, ‘load’

## content/workshop/motion.rs
[Source](../../game/src/content/workshop/motion.rs)

**Functions** · ‘clips’

## content/workshop/people.rs
[Source](../../game/src/content/workshop/people.rs)

**Functions** · ‘clips’

## content/workshop/scenes.rs
[Source](../../game/src/content/workshop/scenes.rs)

**Functions** · ‘export’, ‘scene_keys’

## content/workshop/templates.rs
[Source](../../game/src/content/workshop/templates.rs)

**Functions** · ‘decode’, ‘flag’, ‘checked’, ‘number’, ‘title’

## content/workshop/vault.rs
[Source](../../game/src/content/workshop/vault.rs)

**Data** · ‘Live’, ‘fn’, ‘Watch’, ‘Stamp’, ‘Files’, ‘Monitor’, ‘Notes’

**Functions** · ‘snapshot’, ‘replace’, ‘reload’, ‘intern’, ‘permanent’, ‘models’, ‘generation’, ‘open’, ‘changed’, ‘drop’, ‘scan’, ‘install’, ‘poll’, ‘read’, ‘visible’, ‘label’

## editor/build/care.rs
[Source](../../game/src/editor/build/care.rs)

**Data** · ‘Action’, ‘Care’, ‘BANDAGE’

**Functions** · ‘allows_walking’, ‘duration’, ‘verb’, ‘status’, ‘note’, ‘begin’, ‘controls’, ‘eligible’, ‘targeted’, ‘tick’

## editor/build/carry.rs
[Source](../../game/src/editor/build/carry.rs)

**Data** · ‘POCKET_KG’, ‘LIMIT’, ‘CAPACITY’, ‘Bundle’, ‘Pack’, ‘SavedPack’, ‘CASE_CELLS’, ‘MOUNT’, ‘STRIDE’, ‘FLEX’, ‘CASE_BASE’, ‘POCKETS’, ‘PAGE’, ‘EPS’

**Functions** · ‘from’, ‘new’, ‘kind’, ‘limit’, ‘bag_slot’, ‘storable’, ‘starter’, ‘mass’, ‘cells’, ‘case_state’, ‘ring_count’, ‘valid_state’, ‘extra’, ‘take_sip’, ‘weight’, ‘rows’, ‘entry’, ‘withdraw’, ‘insert’, ‘wearing_bag’, ‘receive_loot’, ‘pack_item’, ‘unpack_item’, ‘pocket_weight’, ‘pocket_room’, ‘fits_pockets’, ‘carry_speed’, ‘single’, ‘sockets’, ‘accepts’, ‘mounts’, ‘child_id’, ‘parent_cell’, ‘bag_type’, ‘case_id’, ‘capacity’, ‘name’, ‘icon’, ‘age’, ‘remove’, ‘bag_icon’, ‘bag_name’, ‘containers’, ‘packed_count’, ‘carried’, ‘pour’, ‘pocket’, ‘pocket_mut’, ‘rings’, ‘contents’, ‘grid_len’, ‘capacity_label’, ‘commit_pack’, ‘restore’, ‘arrange’, ‘put_at’, ‘put_in’, ‘pull’, ‘stow_slot’

## editor/build/categories.rs
[Source](../../game/src/editor/build/categories.rs)

**Data** · ‘SECTIONS’, ‘COUNT’, ‘Group’, ‘TERRAIN_TAB’, ‘WALLPAPER’, ‘MENU_SECTIONS’, ‘MENU_TERRAIN’, ‘MENU_WALLPAPER’, ‘MenuCard’, ‘MenuPage’

**Functions** · ‘mountable’, ‘label’, ‘build_prop’, ‘category’, ‘menu_page’, ‘menu_location’, ‘menu_tabs’

## editor/build/construction.rs
[Source](../../game/src/editor/build/construction.rs)

**Data** · ‘D’, ‘Access’

**Functions** · ‘treads’, ‘going_up’, ‘corner’, ‘access_piece’, ‘access_cells’, ‘center’, ‘surface’, ‘supports’, ‘terrain’, ‘access’, ‘terrain_access_piece’, ‘terrain_stair_footprint’, ‘terrain_access_visible’, ‘clearance’, ‘terrain_access’, ‘access_shape’, ‘fit_terrain_access’, ‘fit_access’, ‘access_opening’, ‘opening_in’, ‘tool’, ‘faces’, ‘edge’, ‘rail’, ‘post’, ‘needed’, ‘apply’, ‘close_rooms’

## editor/build/icons.rs
[Source](../../game/src/editor/build/icons.rs)

**Data** · ‘KEYS’

**Functions** · ‘sheet’, ‘index’, ‘building_tile’, ‘build’

## editor/build/item_actions.rs
[Source](../../game/src/editor/build/item_actions.rs)

**Data** · ‘Menu’

**Functions** · ‘status’, ‘action’, ‘rows’, ‘height’

## editor/build/items.rs
[Source](../../game/src/editor/build/items.rs)

**Data** · ‘Use’, ‘Item’, ‘CATALOG’, ‘NAMES’, ‘PICKUP_KEYS’, ‘IDS’, ‘LEATHER_VEST’, ‘LINEN_SHIRT’, ‘MEAT_LIFETIME’, ‘REINFORCED’

**Functions** · ‘armor_slot’, ‘spoiled’, ‘age’, ‘tool’, ‘condition’, ‘pickup’, ‘portable’

## editor/build/paint.rs
[Source](../../game/src/editor/build/paint.rs)

**Data** · ‘Target’

**Functions** · ‘command’, ‘roof_cells’, ‘target’, ‘sample’, ‘apply’, ‘preview’

## editor/build/timed_action.rs
[Source](../../game/src/editor/build/timed_action.rs)


## editor/building.rs
[Source](../../game/src/editor/building.rs)

**Data** · ‘Build’

**Functions** · ‘stage’, ‘stage_paid’, ‘assemble’, ‘start’, ‘update’

## editor/controls.rs
[Source](../../game/src/editor/controls.rs)

**Functions** · ‘update_terrain_peel’, ‘update_camera’, ‘track_room_pointer’, ‘controls’, ‘editor_command’, ‘move_editor_camera’, ‘draw_terrain_grid’, ‘draw_prison_boundary’, ‘draw_selection’, ‘finish_pointer_drag’, ‘handle_building_tools’, ‘select_at_pointer’, ‘box_intersects’, ‘mark_deconstruction’, ‘pickup_hit’, ‘world_hit’, ‘highlight_world’, ‘inspect_pointer’, ‘game_selection_press’, ‘begin_selection_box’, ‘sync_drop_selection’, ‘select_world’

## editor/minimap.rs
[Source](../../game/src/editor/minimap.rs)

**Data** · ‘SIDE’, ‘FRAME’, ‘TOP’, ‘Overview’, ‘SurvivorCount’, ‘OverviewTexture’, ‘Mark’

**Functions** · ‘install’, ‘setup’, ‘dot’, ‘box_at’, ‘key_color’, ‘image’, ‘paint’, ‘set_box’, ‘update’

## editor/mod.rs
[Source](../../game/src/editor/mod.rs)

**Data** · ‘Edit’, ‘Drag’, ‘MAP_BYTE_LIMIT’, ‘SelectionLines’, ‘SkyLight’, ‘SaveJob’, ‘BuildingClick’, ‘DIRS’, ‘Cells’, ‘Ghost’, ‘BlueprintKey’, ‘BlueprintGhosts’

**Functions** · ‘discovered’, ‘cancel_selected_blueprint’, ‘selected_blueprint’, ‘inspect_target’, ‘center_surface’, ‘can_autopilot’, ‘control_resident’, ‘stop_autopilot’, ‘toggle_autopilot’, ‘set_workspace’, ‘inspect_death’, ‘sync_herd’, ‘single_world’, ‘world_selection_info’, ‘dragging’, ‘moving_objects’, ‘file’, ‘read’, ‘read_map’, ‘write’, ‘write_snapshot’, ‘save_named’, ‘play_map’, ‘reset_map’, ‘commit_reset’, ‘activate_map’, ‘active’, ‘starts_in_game’, ‘install’, ‘finish_save’, ‘autosave’, ‘scene’, ‘changed’, ‘checkpoint’, ‘building_press’, ‘objs’, ‘highest’, ‘cut_for_zoom’, ‘auto_cut’, ‘valid’, ‘paste’, ‘texture’, ‘import_map’, ‘export_map’, ‘cover_style’, ‘command’, ‘fit’, ‘plane’, ‘resize_mine’, ‘aim_mine’, ‘ground’, ‘ground_hit’, ‘held_sculpt_cell’, ‘bounds’, ‘visual_frame’, ‘local_ray’, ‘visit_objects’, ‘pick’, ‘side’, ‘set_half_position’, ‘snap’, ‘snap_cell’, ‘wall_row’, ‘proposal’, ‘brush_cells’, ‘terrain_targets’, ‘sculpt_step’, ‘stroke’, ‘cells’, ‘connected_core’, ‘shape’, ‘tile_at’, ‘corner_vertex’, ‘corner_hit’, ‘pick_corner’, ‘highlight_corner’, ‘cycle_corner’, ‘wall_side’, ‘run’, ‘wall_bounds’, ‘change_floor’, ‘edit_section’, ‘reshape’, ‘horizontal_hit’, ‘side_anchor’, ‘side_handle’, ‘exposed_strip’, ‘top_floor’, ‘resize_levels’, ‘roof_area’, ‘moving_buildings’, ‘building_destination’, ‘drag’, ‘villager_marker’, ‘selection_ring’, ‘building_base’, ‘selection_outlines’, ‘footprint_edges’, ‘highlight_footprint’, ‘highlight_object’, ‘framed’, ‘support_hit’, ‘select_support’, ‘auto_hit’, ‘outline’, ‘show_ghost’, ‘from’, ‘index’, ‘ghost_transform’, ‘ghost_model’, ‘tint_ghost’, ‘review’, ‘inventory_replay’, ‘eel_review’, ‘settlement_seed’, ‘open_watch’, ‘open_watch_seed’, ‘fishing_pond’, ‘fish_orders_review’, ‘fishing_review’

## editor/replay/frame_stats.rs
[Source](../../game/src/editor/replay/frame_stats.rs)

**Data** · ‘Phase’, ‘Work’, ‘COUNT’, ‘Timer’, ‘Frames’

**Functions** · ‘drop’, ‘phase’, ‘checkpoint_metrics’, ‘measure’, ‘memory_mib’, ‘logger’, ‘sample’, ‘reset_window’

## editor/replay/playback.rs
[Source](../../game/src/editor/replay/playback.rs)

**Data** · ‘READY_FILE’, ‘State’, ‘Finish’, ‘ExploreNotice’

**Functions** · ‘install’, ‘scripted’, ‘complete’, ‘title’, ‘handoff’, ‘hide_notice’, ‘verify_handoff’

## editor/replay/viewer.rs
[Source](../../game/src/editor/replay/viewer.rs)

**Data** · ‘HEIGHT’, ‘ASPECT’, ‘PortraitCamera’, ‘Portrait’, ‘Lodged’, ‘Piece’, ‘PortraitAccessory’, ‘WrappedPart’, ‘Wear’, ‘PackPreview’

**Functions** · ‘armor_wear’, ‘wraps’, ‘install’, ‘setup’, ‘sync_arrows’, ‘depth’, ‘show’, ‘show_pack’

## editor/targets.rs
[Source](../../game/src/editor/targets.rs)

**Data** · ‘Target’

**Functions** · ‘pickup’, ‘label’, ‘delete’, ‘visit’, ‘visit_simulation’, ‘visit_map’, ‘hit’

## entities/fauna/alarm.rs
[Source](../../game/src/entities/fauna/alarm.rs)

**Functions** · ‘threats’, ‘flee’, ‘sleeping’, ‘activity’, ‘needs’, ‘stats’, ‘counterattack’, ‘exchange’

## entities/fauna/arrivals.rs
[Source](../../game/src/entities/fauna/arrivals.rs)

**Data** · ‘LIMIT’, ‘HERD’

**Functions** · ‘count’, ‘advance’, ‘arrive’

## entities/fauna/art/aging.rs
[Source](../../game/src/entities/fauna/art/aging.rs)

**Data** · ‘Silvered’

**Functions** · ‘coats’

## entities/fauna/art/cat.rs
[Source](../../game/src/entities/fauna/art/cat.rs)

**Data** · ‘PARTS’

**Functions** · ‘swing’, ‘pose’

## entities/fauna/art/mod.rs
[Source](../../game/src/entities/fauna/art/mod.rs)

**Data** · ‘Kit’, ‘STRIDE’, ‘Blend’, ‘Fall’, ‘PickRoot’, ‘AnimalHead’, ‘SADDLED’, ‘WOLF’, ‘BEAR’, ‘Actor’

**Functions** · ‘install’, ‘saddle_piece’, ‘load’, ‘horse_stride’, ‘horse_cycle_distance’, ‘gallop’, ‘bob’, ‘pivot’, ‘step’, ‘leg’, ‘smooth’, ‘flight’, ‘horse_body’, ‘saddle’, ‘pose’, ‘size’, ‘from_rest’, ‘new’, ‘duration’, ‘joint’, ‘joint_index’, ‘actor_key’, ‘spawn’, ‘slack’, ‘animate’, ‘outfit’

## entities/fauna/art/predators.rs
[Source](../../game/src/entities/fauna/art/predators.rs)

**Data** · ‘Body’, ‘Part’, ‘Points’

**Functions** · ‘body’, ‘leg’, ‘kind’, ‘model’, ‘shape’, ‘recipe’, ‘strike_progress’, ‘pose’, ‘collapse’, ‘ground’

## entities/fauna/creatures.rs
[Source](../../game/src/entities/fauna/creatures.rs)

**Data** · ‘ADULT_DAY’, ‘ELDER_DAY’, ‘OLD_AGE’, ‘LIMIT’, ‘BIRTH_INTERVAL’, ‘Life’

**Functions** · ‘natural_death’, ‘need_levels’, ‘scale’, ‘herd_growth’, ‘old’, ‘label’, ‘founder’, ‘bird’, ‘nesting’, ‘brood’, ‘new’, ‘breeder’, ‘metabolism’, ‘energy’, ‘tick’, ‘aquatic’, ‘aquatic_traits’, ‘aquatic_sleep’, ‘tick_water’, ‘should_sleep’, ‘sleeping’, ‘update’, ‘breed’, ‘status’

## entities/fauna/death.rs
[Source](../../game/src/entities/fauna/death.rs)

**Data** · ‘Cause’, ‘Death’

**Functions** · ‘deprived’, ‘log’, ‘object’, ‘herd’, ‘remove’

## entities/fauna/life.rs
[Source](../../game/src/entities/fauna/life.rs)

**Data** · ‘Life’, ‘Stats’

**Functions** · ‘default’, ‘roll’, ‘random_size’, ‘founder_age’, ‘founder’, ‘adopt’, ‘stage’, ‘growth’, ‘size_label’, ‘stats’, ‘grown’, ‘old’, ‘scale’, ‘maturity’, ‘vigor’, ‘hp’, ‘attack’, ‘meat’, ‘label’, ‘fit’, ‘companion’, ‘tick’

## entities/fauna/mod.rs
[Source](../../game/src/entities/fauna/mod.rs)

**Data** · ‘BIRD’, ‘SQUIRREL’, ‘EEL’, ‘CAT’, ‘Kind’, ‘Animal’, ‘Cart’, ‘Fauna’, ‘Ride’, ‘FootingIndex’, ‘Hop’, ‘ASHFALL’

**Functions** · ‘creature_kind’, ‘creature’, ‘resident’, ‘awaken’, ‘has_cat’, ‘predator’, ‘yield_for’, ‘domestic’, ‘serialize’, ‘deserialize’, ‘cell’, ‘forward’, ‘dry_rest’, ‘ground’, ‘new’, ‘footing’, ‘footing_on’, ‘horse_template_key’, ‘need_levels’, ‘horse_action’, ‘draft’, ‘jump_height’, ‘settle’, ‘advance’, ‘advance_creatures’, ‘forage_seed’, ‘spawn’, ‘spawn_in’, ‘team_yard’, ‘new_animal’, ‘adopt_horses’, ‘wilderness’, ‘initialize_herd’, ‘populate’, ‘populate_at’, ‘carts’, ‘targets’, ‘reserve_all’, ‘hunt’, ‘remove_cart’, ‘remove_animal’, ‘remove_with_record’, ‘keeper’, ‘tend’, ‘trail’, ‘trail_to’, ‘seek’, ‘tick’, ‘simulate’, ‘reindex’, ‘mounted’, ‘riding_cart’, ‘cart_seated’, ‘first_cart’, ‘seat’, ‘halt’, ‘dismount’, ‘nearest’, ‘hitch’, ‘link_dray’, ‘feed’, ‘can_feed’, ‘give_food’, ‘load’, ‘draft_speed’, ‘waterline’, ‘bank_level’, ‘immersion’, ‘rotation’, ‘settle_cart’, ‘float_cart’, ‘drive’, ‘controls’, ‘galloping’, ‘mounted_jump’, ‘ride’, ‘change_saddle’, ‘mount’, ‘cart_horse’, ‘ridden’, ‘status’, ‘yard’

## entities/fauna/pasture.rs
[Source](../../game/src/entities/fauna/pasture.rs)

**Data** · ‘State’

**Functions** · ‘escort_route’, ‘needs_pen’, ‘assign_zone’, ‘zone_label’, ‘zone_activity’, ‘assigned’, ‘footing_at’, ‘cycle_zone’, ‘update’, ‘meadow’

## entities/fauna/pens.rs
[Source](../../game/src/entities/fauna/pens.rs)

**Functions** · ‘enclosed’

## entities/fauna/predators.rs
[Source](../../game/src/entities/fauna/predators.rs)

**Functions** · ‘seed’, ‘hunt’

## entities/fauna/traits.rs
[Source](../../game/src/entities/fauna/traits.rs)

**Data** · ‘People’, ‘Temper’, ‘Rhythm’, ‘Personality’

**Functions** · ‘random’, ‘labels’, ‘shy’, ‘curious’, ‘friendly’, ‘aggressive’, ‘clock’, ‘alarm_range_squared’, ‘nearest’, ‘steer’, ‘of’, ‘assign’

## entities/fauna/wagon.rs
[Source](../../game/src/entities/fauna/wagon.rs)

**Functions** · ‘capacity’, ‘cart_actions’, ‘horse_actions’, ‘available_actions’, ‘trigger’, ‘anchor’, ‘leader’, ‘candidate’, ‘free’, ‘partner’, ‘pair_near’, ‘across’, ‘formation’, ‘attach’, ‘clearance’, ‘can_link’, ‘dray_near’

## entities/player/art/fishing_pose.rs
[Source](../../game/src/entities/player/art/fishing_pose.rs)

**Data** · ‘COUNT’, ‘TIP’, ‘RELEASE_IMPACT’, ‘LET_GO’

**Functions** · ‘parent’, ‘ease’, ‘sample’, ‘present’, ‘release’

## entities/player/art/goblin.rs
[Source](../../game/src/entities/player/art/goblin.rs)

**Data** · ‘PARTS’

**Functions** · ‘joint’, ‘pose’, ‘strike’

## entities/player/interaction.rs
[Source](../../game/src/entities/player/interaction.rs)

**Data** · ‘Target’, ‘Menu’, ‘SEARCH_SECONDS’, ‘BushSearch’, ‘BushTask’

**Functions** · ‘select’, ‘distance’, ‘aperture’, ‘search_progress’, ‘picking_apples’, ‘rustling’, ‘bush_at’, ‘use_label’, ‘hover_interaction’, ‘has_target’, ‘clear_path’, ‘seed_choices’, ‘plant_site’, ‘planting_marker’, ‘nearby_loot’, ‘pick_use’, ‘use_cursor’

## entities/player/mod.rs
[Source](../../game/src/entities/player/mod.rs)

**Data** · ‘Door’, ‘MOVING_SPEED’, ‘BOW_REACH’, ‘FISTS’, ‘MeleeChain’, ‘Player’, ‘ENTRY_SECONDS’, ‘EntryCamera’, ‘Climb’, ‘BODY_RADIUS’, ‘Block’, ‘Scene’, ‘Bounds’, ‘Shot’, ‘SightCamera’

**Functions** · ‘sight_distance’, ‘player_melee’, ‘melee_reach’, ‘melee_damage’, ‘swing_angles’, ‘swing_slopes’, ‘start_pickup’, ‘pickup_reach’, ‘can_reach_zombie’, ‘advance’, ‘contains’, ‘clearance’, ‘intersects’, ‘yard_blocks’, ‘cell’, ‘rock_bounds’, ‘trunk_blocks’, ‘add_foliage’, ‘touches_foliage’, ‘loot_path’, ‘build’, ‘level_at’, ‘surface’, ‘stair_gap’, ‘floor_surface’, ‘enter’, ‘leave’, ‘entering’, ‘sees_interior’, ‘follow_crafter’, ‘cuts’, ‘clear_banks’, ‘in_brush’, ‘contestant_line’, ‘contestant_clear’, ‘blocked’, ‘interact’, ‘drop_tile’, ‘can_place_from’, ‘sleeping’, ‘walk_onto_stairs’, ‘step’, ‘walk’, ‘replay_arrow’, ‘aimed’, ‘guarded_power’, ‘facing_cursor’, ‘can_face’, ‘toggle_mining’, ‘sprint_input’, ‘movement_facing’, ‘advance_stride’, ‘chain_pose’, ‘face_swing’, ‘attack_uses_travel_direction’, ‘bow_sight’, ‘update_guard’, ‘aim’, ‘arrows’, ‘player’, ‘refresh_region’, ‘sees’, ‘in_sight’, ‘trace’, ‘trace_open’, ‘trace_distance’, ‘vision’

## entities/player/species.rs
[Source](../../game/src/entities/player/species.rs)

**Data** · ‘GOBLIN’, ‘GOBLIN_MODEL’, ‘Species’, ‘Capabilities’, ‘HUMANOID’, ‘Profile’, ‘HUMAN’, ‘GOBLIN_PROFILE’, ‘PROFILES’

**Functions** · ‘wear_outfit’, ‘can_ride’, ‘sight_multiplier’, ‘armor_scale’, ‘profile’, ‘person’, ‘for_placement’, ‘of’, ‘town_joint’, ‘load_model’

## entities/wildlife/art/animal_fall.rs
[Source](../../game/src/entities/wildlife/art/animal_fall.rs)

**Data** · ‘Pose’, ‘Contact’, ‘HARE_DURATION’

**Functions** · ‘support’, ‘ground’, ‘hinge’, ‘ramp’, ‘leg_pin’, ‘collapse’, ‘hare_collapse’

## entities/wildlife/art/brush_fall.rs
[Source](../../game/src/entities/wildlife/art/brush_fall.rs)

**Data** · ‘Clearing’

**Functions** · ‘pieces’, ‘pose’, ‘animate’

## entities/wildlife/art/residents.rs
[Source](../../game/src/entities/wildlife/art/residents.rs)

**Data** · ‘Clip’, ‘Pair’, ‘Resident’

**Functions** · ‘frame’, ‘valid’, ‘sample’, ‘animate’

## entities/wildlife/breeze.rs
[Source](../../game/src/entities/wildlife/breeze.rs)

**Data** · ‘Drift’

**Functions** · ‘velocity’, ‘eq’, ‘advance’

## entities/wildlife/ecology.rs
[Source](../../game/src/entities/wildlife/ecology.rs)

**Data** · ‘Forest’, ‘Falling’, ‘Overhead’, ‘SCARECROW_RADIUS’

**Functions** · ‘protected’, ‘scarecrow’, ‘scared’, ‘windborne’, ‘sapling’, ‘floor’, ‘land’, ‘spill’, ‘near_seed’, ‘bury’, ‘sprout’, ‘scatter’, ‘update’

## entities/wildlife/fish/eel.rs
[Source](../../game/src/entities/wildlife/fish/eel.rs)

**Data** · ‘SCALE’, ‘SLOT’, ‘Frame’, ‘Clip’, ‘Data’, ‘Vertex’, ‘Rig’, ‘Eel’

**Functions** · ‘load’, ‘frame’, ‘skin’, ‘clear’, ‘sites’, ‘spawn’, ‘spawn_at’, ‘refresh_growth’, ‘change’, ‘step’, ‘follow_lure’, ‘return_at’, ‘update’, ‘level’, ‘pos’

## entities/wildlife/fish/mod.rs
[Source](../../game/src/entities/wildlife/fish/mod.rs)

**Data** · ‘Perched’, ‘Catch’, ‘WaterCreature’, ‘Kit’, ‘Fish’, ‘School’, ‘Shoals’, ‘Kind’, ‘Float’

**Functions** · ‘rod_target’, ‘measure’, ‘is_eel’, ‘bite_radius’, ‘bank_reach’, ‘return_point’, ‘water_lane’, ‘approach’, ‘label’, ‘loot’, ‘collect’, ‘keep’, ‘install’, ‘load’, ‘wet’, ‘clearance’, ‘room’, ‘water_cells’, ‘sites’, ‘spawn’, ‘surface_sites’, ‘animate’, ‘entry’, ‘movement’, ‘threat’, ‘swim’, ‘lure_velocity’, ‘placed_eel’, ‘restock’

## entities/wildlife/fish/population.rs
[Source](../../game/src/entities/wildlife/fish/population.rs)

**Data** · ‘Resident’, ‘Pond’

**Functions** · ‘catch’, ‘grown’, ‘lookup’, ‘add’, ‘fits’, ‘living’, ‘release’, ‘school_size’, ‘breed’

## entities/wildlife/fish/profile.rs
[Source](../../game/src/entities/wildlife/fish/profile.rs)

**Data** · ‘FishStats’

**Functions** · ‘stage’, ‘stats’, ‘stats_at’, ‘stats_after’, ‘adult_length’, ‘model_scale_at’, ‘scale_for’, ‘radius’, ‘meat’, ‘inventory_label’, ‘power’, ‘details’

## entities/wildlife/fish/river/frogs.rs
[Source](../../game/src/entities/wildlife/fish/river/frogs.rs)

**Data** · ‘Site’, ‘Frog’

**Functions** · ‘on_log’, ‘new’, ‘depart’, ‘step’, ‘animate_frogs’

## entities/wildlife/fish/river/transport.rs
[Source](../../game/src/entities/wildlife/fish/river/transport.rs)

**Data** · ‘Wood’

**Functions** · ‘key’, ‘moving’, ‘remove’, ‘branch’, ‘drifting’, ‘within’, ‘drop_wood’, ‘land_branch’, ‘transport’

## entities/wildlife/fish/river.rs
[Source](../../game/src/entities/wildlife/fish/river.rs)

**Data** · ‘Find’, ‘Perch’, ‘River’

**Functions** · ‘same_source’, ‘in_reach’, ‘closest’, ‘store’, ‘aim’, ‘seed’, ‘surface’, ‘find’, ‘anchored’, ‘natural’, ‘nearby’, ‘occupied’, ‘perch’, ‘bank’, ‘refresh’, ‘animate’

## entities/wildlife/mod.rs
[Source](../../game/src/entities/wildlife/mod.rs)

**Data** · ‘Body’

**Functions** · ‘model_body’, ‘draft’, ‘support’, ‘valid’, ‘dog’, ‘toggle_dog’, ‘advance’, ‘strike_people’, ‘spawn’

## items/fixtures/lib.rs
[Source](../../game/src/items/fixtures/lib.rs)

**Data** · ‘Trestle’

**Functions** · ‘collider’, ‘load’

## items/goods/inventory.rs
[Source](../../game/src/items/goods/inventory.rs)

**Data** · ‘AXE’, ‘ARROWS’, ‘SWORD’, ‘RATION’, ‘LOG’, ‘PLANK’, ‘STICK’, ‘BONE’, ‘GRAIN’, ‘MEAT’, ‘APPLE’, ‘ROCK’, ‘BACKPACK’, ‘CLOTH’, ‘CUP’, ‘WAIST’, ‘CASE’, ‘RING’, ‘TORCH’, ‘TURKEY’, ‘SCOUT’, ‘TRAIL’, ‘RANGER’, ‘PORTER’, ‘BEDROLL’, ‘CANTEEN’, ‘DEER’, ‘HORSE’, ‘CHICKEN’, ‘HARE’, ‘FROG’, ‘FISH’, ‘PERCH’, ‘KOI’, ‘TURTLE’, ‘HIDE’, ‘FAT’, ‘FEATHERS’, ‘SHELL’, ‘STAFF’, ‘ROD’, ‘BAIT’, ‘BERRIES’, ‘BLUEBERRIES’, ‘BLACKBERRIES’, ‘FLOUR’, ‘BREAD’, ‘COOKED_MEAT’, ‘COTTON’, ‘STRING’, ‘BONE_DUST’, ‘EGG’, ‘BIRD_NEST’, ‘LEAF’, ‘WHEAT_SEED’, ‘COTTON_SEED’, ‘BERRY_SEED’, ‘BLUEBERRY_SEED’, ‘BLACKBERRY_SEED’, ‘APPLE_SEED’, ‘ACORN’, ‘PINECONE’, ‘LEATHER’, ‘SADDLE’, ‘KNIFE’, ‘SPEAR’, ‘WOLF’, ‘BEAR’, ‘HAMMER’, ‘PICKAXE’, ‘HOE’, ‘DIGGING_STICK’, ‘SHOVEL’, ‘SICKLE’, ‘SAW’, ‘NEEDLE’, ‘BASKET’, ‘HERB_SEED’, ‘HERB’, ‘MEDICINE’, ‘MEDKIT’, ‘PEG_LEG’, ‘HOOK’, ‘WOOD_ARM’, ‘WOOD_LEG’, ‘PROSTHETIC’, ‘SEEDS’, ‘fn’, ‘FOOD_ITEMS’, ‘RATION_INPUTS’

## items/goods/lib.rs
[Source](../../game/src/items/goods/lib.rs)


## items/inventory/mod.rs
[Source](../../game/src/items/inventory/mod.rs)

**Data** · ‘LOOT_START’, ‘EXTRA’, ‘POCKET_PAGE’, ‘GRID’, ‘DRAG_GRID’, ‘TAB_BASE’, ‘PLANKS_PER_LOG’, ‘STICK_DAMAGE’, ‘Loot’, ‘HAND’, ‘CRATE_SLOT’, ‘Gesture’, ‘Claim’, ‘Crate’, ‘Source’, ‘Nearby’, ‘Storage’

**Functions** · ‘has_favorite’, ‘packed_supply’, ‘has_rod’, ‘has_bait’, ‘use_bait’, ‘melee’, ‘hand_item’, ‘equipment_target’, ‘is_pocket’, ‘pocket_case’, ‘parent_slot’, ‘drag_origin’, ‘grid_cell’, ‘starter’, ‘favorite’, ‘toggle_favorite’, ‘consume_food’, ‘make_ration’, ‘use_wood’, ‘split_log’, ‘pocket_cells’, ‘pocket_pages’, ‘grow_pockets’, ‘free_pocket’, ‘spare’, ‘wear_at’, ‘set_wear’, ‘transport_state’, ‘swap_slots’, ‘wear_looted_armor’, ‘can_remove_armor’, ‘wear’, ‘owned_armor’, ‘take_slot’, ‘take_drop’, ‘receive_at’, ‘receive’, ‘store’, ‘store_catch’, ‘store_inner’, ‘bag_pages’, ‘bag_offset’, ‘pocket_page_index’, ‘parent_anchor’, ‘selected_grid_cell’, ‘visible_slot’, ‘bag_entry’, ‘source_entry’, ‘hotbar_source’, ‘slot_item’, ‘sync_hand’, ‘stow’, ‘select’, ‘toggle_bag’, ‘equip_packed_rod’, ‘equip’, ‘unequip’, ‘transfer’, ‘drop_item’, ‘hover_container’, ‘click’, ‘input’, ‘fonts’, ‘town’, ‘town_source’, ‘materials’, ‘crate_id’, ‘default’, ‘rows’, ‘choose’, ‘refresh’, ‘quick_store’, ‘deposit’, ‘withdraw’, ‘salvage’, ‘recover’

## items/inventory/preview.rs
[Source](../../game/src/items/inventory/preview.rs)

**Functions** · ‘preview_drop’

## main.rs
[Source](../../game/src/main.rs)

**Data** · ‘COUNT’, ‘Fighter’, ‘Yard’

**Functions** · ‘new’, ‘dir’, ‘face’, ‘default’, ‘change_mode’, ‘main’, ‘play’, ‘review’, ‘record’

## ui/hud/build.rs
[Source](../../game/src/ui/hud/build.rs)

**Functions** · ‘centered’, ‘title’, ‘meter’, ‘slot’, ‘loot_column’, ‘setup’, ‘needs_panel’

## ui/hud/inventory_panel.rs
[Source](../../game/src/ui/hud/inventory_panel.rs)

**Data** · ‘WANTS’

**Functions** · ‘pack_tip’, ‘storage_icon’, ‘branch’, ‘update_slots’, ‘wants’, ‘nearby_hint’

## ui/hud/mod.rs
[Source](../../game/src/ui/hud/mod.rs)

**Data** · ‘LabelId’, ‘Slot’, ‘LootIndex’, ‘LOOT_ROWS’, ‘LOOT_WIDTH’, ‘HealthTab’, ‘Viewer’, ‘PanelArea’, ‘Icons’, ‘POCKET_ICON’, ‘CRATE_ICON’, ‘CART_ICON’, ‘EquipSlot’, ‘DropOne’, ‘Close’, ‘Quick’, ‘PackUi’, ‘Dressing’, ‘Limb’, ‘CREAM’, ‘LayoutPart’, ‘Caption’, ‘GOLD’, ‘MUTED’, ‘INK’, ‘GREEN’, ‘PanelDrag’, ‘ActionPanel’, ‘ActionLine’, ‘ActionText’

**Functions** · ‘rgb’, ‘frame’, ‘rect’, ‘label’, ‘update’, ‘actions’

## ui/hud/tests.rs
[Source](../../game/src/ui/hud/tests.rs)

**Functions** · ‘hud_test_app’

## ui/interface/icons.rs
[Source](../../game/src/ui/interface/icons.rs)

**Data** · ‘TILE’, ‘EXTRA’, ‘GEAR’, ‘COLS’, ‘Icons’, ‘PAINTED_ITEMS’, ‘PAINTED_COLS’, ‘Studio’, ‘Sample’, ‘Warm’, ‘Spin’, ‘DisplayModel’, ‘DisplayCamera’

**Functions** · ‘names’, ‘atlas_rows’, ‘painted_inventory’, ‘painted_sheet’, ‘addition’, ‘get’, ‘rect’, ‘item’, ‘model_item’, ‘tile’, ‘watch_studio’, ‘install’, ‘reload’, ‘setup’, ‘house_preview’, ‘view’, ‘frame’, ‘spin’

## ui/interface/labels.rs
[Source](../../game/src/ui/interface/labels.rs)

**Data** · ‘Nameplate’, ‘ROW’, ‘ActorAnchor’, ‘Creatures’

**Functions** · ‘caption’, ‘reserve’, ‘actor_name’, ‘fauna_prop_name’, ‘overhead’, ‘hover’, ‘update’

## ui/interface/mod.rs
[Source](../../game/src/ui/interface/mod.rs)

**Data** · ‘EDGE’, ‘LEFT’, ‘TOP’, ‘GRID_TOP’, ‘ROW’, ‘GOLD’, ‘INK’, ‘MUTED’, ‘RULE’, ‘PAPER’, ‘TILE’, ‘BED_ROWS’, ‘Action’, ‘ToolbarIcon’, ‘TownLabel’, ‘TownTypeface’, ‘FloatingPanel’, ‘UseLine’, ‘LibraryShell’, ‘LibraryBody’, ‘Thumbnail’, ‘Library’, ‘MapPanel’, ‘Popup’, ‘Gauge’, ‘Page’, ‘Line’, ‘Context’, ‘FloorPicker’, ‘DragThumbnail’, ‘RECOVERY_WIDTH’, ‘RECOVERY_BOTTOM’, ‘RECOVERY_HEIGHT’, ‘ACTIONS_BOTTOM’, ‘SURFACES’, ‘Swatch’, ‘SurfacePage’, ‘PRESETS’, ‘WEATHER_WIDTH’, ‘WEATHER_TOP’, ‘WEATHER_HEIGHT’, ‘WEATHER_SEQUENCE’, ‘TRACK’, ‘RANGES’, ‘WeatherPart’, ‘GUIDE’, ‘SaveThumb’, ‘WorldValue’, ‘SituationItem’, ‘Preview’, ‘Summary’, ‘SkyDot’

**Functions** · ‘bed_candidates’, ‘selected_bed’, ‘bed_page_count’, ‘bed_page’, ‘change_bed_page’, ‘panel’, ‘rgb’, ‘scale’, ‘rect’, ‘text’, ‘button’, ‘library_section’, ‘card_label’, ‘card_name’, ‘use_lines’, ‘icon’, ‘tool’, ‘center’, ‘corner’, ‘roof_options’, ‘building_controls’, ‘scene_badges’, ‘paint_panel’, ‘terrain_panel’, ‘recovery_width’, ‘arena_hud’, ‘recovery_meter’, ‘build_library_body’, ‘matching_tab’, ‘reload_catalog’, ‘setup’, ‘bed_owner_panel’, ‘surfaces’, ‘advance_weather’, ‘track_y’, ‘weather_popup’, ‘field_guide’, ‘illustration’, ‘situation_cards’, ‘maps_popup’, ‘input’, ‘update’, ‘map_preview’, ‘orbit’, ‘sky_clock’

## ui/interface/snooze.rs
[Source](../../game/src/ui/interface/snooze.rs)

**Data** · ‘SleepZ’

**Functions** · ‘update’

## ui/interface/workspace.rs
[Source](../../game/src/ui/interface/workspace.rs)

**Data** · ‘PANES’, ‘Chooser’, ‘CloseCorner’, ‘Pane’, ‘Card’, ‘Drag’, ‘Layout’, ‘Desk’

**Functions** · ‘chooser’, ‘pane_enabled’, ‘toggle_pane’, ‘toggle_assets’, ‘new’, ‘matches’, ‘geometry’, ‘decode’, ‘pane_id’, ‘restore_layout’, ‘snapshot’, ‘stride’, ‘row’, ‘grid’, ‘height’, ‘span’, ‘persist’, ‘pointer’, ‘layout’

## ui/lib.rs
[Source](../../game/src/ui/lib.rs)


## ui/menu/mod.rs
[Source](../../game/src/ui/menu/mod.rs)

**Data** · ‘Bindings’, ‘Page’, ‘Menu’, ‘Screen’, ‘Landscape’, ‘MenuLight’, ‘LightKind’

**Functions** · ‘default’, ‘key_name’, ‘allowed’, ‘load’, ‘parse’, ‘names’, ‘pan’, ‘zoom’, ‘orbit’, ‘factor’, ‘encoded’, ‘change’, ‘save’, ‘new’, ‘playing’, ‘label’, ‘compact_button’, ‘soft_light’, ‘animate_landscape’, ‘setup’, ‘show_bindings’, ‘input’, ‘check’

## ui/menu/replays.rs
[Source](../../game/src/ui/menu/replays.rs)

**Data** · ‘Replay’, ‘fn’, ‘REPLAYS’, ‘Runner’, ‘Run’

**Functions** · ‘running’, ‘start’, ‘poll’, ‘drop’

## ui/menu/settings.rs
[Source](../../game/src/ui/menu/settings.rs)


## ui/settings.rs
[Source](../../game/src/ui/settings.rs)

**Data** · ‘Section’, ‘MenuLabel’, ‘Action’, ‘INK’, ‘GOLD’, ‘MUTED’, ‘RULE’, ‘DARK’, ‘ROW’, ‘SELECTED’, ‘X’, ‘WIDTH’, ‘GEAR’, ‘CLOSE’, ‘HOME’, ‘KEYS’, ‘SCREEN’, ‘SPEAKER’, ‘LAYERS’

**Functions** · ‘label’, ‘rect’, ‘heading’, ‘block’, ‘button’, ‘choice’, ‘icon’, ‘navigation’, ‘section’, ‘subheading’, ‘control_row’, ‘caps’, ‘binding’, ‘controls’, ‘speed’, ‘setting’, ‘setup’

## ui/settlement_ui/autopilot.rs
[Source](../../game/src/ui/settlement_ui/autopilot.rs)

**Data** · ‘Toggle’, ‘Autopilot’, ‘Tip’, ‘Badge’

**Functions** · ‘setup’, ‘controls’, ‘controls_position’, ‘update’, ‘press_in_direct_control’

## ui/settlement_ui/catalog.rs
[Source](../../game/src/ui/settlement_ui/catalog.rs)

**Data** · ‘GROUPINGS’, ‘FARMING’, ‘ADMIN_START’, ‘ITEMS’, ‘SLOTS’, ‘CRAFT_GROUPS’, ‘COST_TOOLTIP_WIDTH’, ‘FREE_PLACEMENT’, ‘Shelf’, ‘Part’, ‘Matches’

**Functions** · ‘category_title’, ‘start_crafting’, ‘leave_crafting’, ‘clear_search’, ‘search_label’, ‘type_search’, ‘setup’, ‘survival_pieces’, ‘pieces’, ‘find’, ‘cart_model’, ‘cost_details’, ‘stock_details’, ‘refresh’

## ui/settlement_ui/community.rs
[Source](../../game/src/ui/settlement_ui/community.rs)

**Data** · ‘Decisions’, ‘Choice’, ‘View’

**Functions** · ‘current’, ‘install’, ‘setup’, ‘choice’, ‘refresh’, ‘click’

## ui/settlement_ui/crate_panel.rs
[Source](../../game/src/ui/settlement_ui/crate_panel.rs)

**Functions** · ‘selected’, ‘setup’

## ui/settlement_ui/filters.rs
[Source](../../game/src/ui/settlement_ui/filters.rs)

**Data** · ‘ITEM_PAGE’, ‘State’, ‘Part’, ‘Action’, ‘ON’, ‘MIXED’, ‘OFF’, ‘SWATCHES’, ‘AMBER’, ‘LINE’, ‘TRACK’, ‘TABLE’, ‘FOOT’, ‘Control’, ‘Serif’, ‘Target’

**Functions** · ‘set_page’, ‘install’, ‘height’, ‘copy’, ‘typography’, ‘caption’, ‘line’, ‘colors’, ‘key’, ‘setup’, ‘rules’, ‘selected’, ‘rules_mut’, ‘counts’, ‘click’, ‘sync’, ‘state_mark’

## ui/settlement_ui/icons.rs
[Source](../../game/src/ui/settlement_ui/icons.rs)

**Data** · ‘N’

**Functions** · ‘icon’, ‘painted_icon’

## ui/settlement_ui/inspection.rs
[Source](../../game/src/ui/settlement_ui/inspection.rs)

**Data** · ‘ENOUGH’, ‘SHORT’, ‘View’

**Functions** · ‘selected’, ‘removal’, ‘act’, ‘draw’

## ui/settlement_ui/kitchen.rs
[Source](../../game/src/ui/settlement_ui/kitchen.rs)

**Data** · ‘HEIGHT’, ‘ROWS’, ‘FIRST’, ‘STEP’, ‘Kitchen’, ‘Icon’, ‘Line’, ‘Action’

**Functions** · ‘control’, ‘setup’, ‘drop_slot’, ‘update’

## ui/settlement_ui/management.rs
[Source](../../game/src/ui/settlement_ui/management.rs)

**Data** · ‘GREEN’, ‘ROW’, ‘BRASS’, ‘LIMIT’, ‘WORK_COLUMNS’, ‘WORK_LEFT’, ‘WORK_STEP’, ‘WORK_WIDTH’, ‘Sheet’, ‘Act’, ‘Page’, ‘Piece’, ‘View’, ‘AnimalRow’

**Functions** · ‘text’, ‘key’, ‘block’, ‘row’, ‘headers’, ‘title’, ‘footer’, ‘active’, ‘setup’, ‘install’, ‘position’, ‘input’, ‘view’, ‘render’

## ui/settlement_ui/mod.rs
[Source](../../game/src/ui/settlement_ui/mod.rs)

**Data** · ‘Root’, ‘Panel’, ‘SeedCount’, ‘GROW_HEIGHT’, ‘Dock’, ‘Row’, ‘Label’, ‘Button’, ‘COLORS’, ‘GOLD’, ‘PAPER’, ‘TILE’, ‘INK’, ‘MUTED’, ‘RULE’, ‘ZoneClipboard’, ‘Overlays’

**Functions** · ‘watch_read_only_button’, ‘install’, ‘rect’, ‘words’, ‘label’, ‘field’, ‘panel’, ‘button’, ‘bottom’, ‘close_zone’, ‘selected_room’, ‘current_room’, ‘room_target’, ‘zone_panel’, ‘setup’, ‘change_floor’, ‘change_mine_layer’, ‘click’, ‘sync’, ‘overlay’

## ui/settlement_ui/pawns/creature.rs
[Source](../../game/src/ui/settlement_ui/pawns/creature.rs)

**Data** · ‘View’

**Functions** · ‘title’, ‘hp’, ‘selected’, ‘dead’, ‘for_target’, ‘tab’

## ui/settlement_ui/pawns/gear/horse.rs
[Source](../../game/src/ui/settlement_ui/pawns/gear/horse.rs)

**Data** · ‘PAGE’, ‘Choice’, ‘PanelState’

**Functions** · ‘nearby’, ‘draw’, ‘click’, ‘transfer’

## ui/settlement_ui/pawns/gear/input.rs
[Source](../../game/src/ui/settlement_ui/pawns/gear/input.rs)

**Data** · ‘Hit’, ‘Overlay’, ‘Gesture’

**Functions** · ‘options’, ‘setup’, ‘cancel’, ‘manage’, ‘local’, ‘draw’

## ui/settlement_ui/pawns/gear/ops.rs
[Source](../../game/src/ui/settlement_ui/pawns/gear/ops.rs)

**Data** · ‘Source’, ‘Command’

**Functions** · ‘destination’, ‘take’, ‘put_away’, ‘equip’, ‘apply’, ‘setup’

## ui/settlement_ui/pawns/gear.rs
[Source](../../game/src/ui/settlement_ui/pawns/gear.rs)

**Data** · ‘EQUIPMENT’, ‘TILES’, ‘TILE_TOP’, ‘TILE_HEIGHT’, ‘TILE_STEP’, ‘Part’, ‘Item’, ‘Gear’, ‘View’

**Functions** · ‘centered’, ‘setup’, ‘from_loot’, ‘address’, ‘name’, ‘add’, ‘inspect’, ‘new’, ‘tile’, ‘swap’, ‘page_size’, ‘pages’, ‘button’, ‘render’

## ui/settlement_ui/pawns.rs
[Source](../../game/src/ui/settlement_ui/pawns.rs)

**Data** · ‘TABS’, ‘MOSS’, ‘SKY’, ‘CORAL’, ‘SHADE’, ‘WIDTH’, ‘State’, ‘Part’, ‘Action’, ‘Art’, ‘OrderIcon’, ‘Icon’, ‘Line’

**Functions** · ‘health_for’, ‘select’, ‘animal_icon’, ‘order_icons’, ‘install’, ‘action’, ‘stripe’, ‘setup’, ‘animal_action’, ‘click’, ‘portrait_joint’, ‘new’, ‘icon’, ‘bar’, ‘portrait’, ‘sync’

## ui/settlement_ui/roster.rs
[Source](../../game/src/ui/settlement_ui/roster.rs)

**Data** · ‘Card’, ‘RosterCamera’, ‘CargoOwner’, ‘Name’, ‘SLOTS’, ‘LAYER’

**Functions** · ‘install’, ‘setup’, ‘click’, ‘sync’, ‘studio’, ‘mirror’

## ui/settlement_ui/selection_actions.rs
[Source](../../game/src/ui/settlement_ui/selection_actions.rs)

**Data** · ‘Action’, ‘Symbols’

**Functions** · ‘caption’, ‘new’, ‘actions’, ‘run’, ‘draw’

## ui/settlement_ui/stocktree.rs
[Source](../../game/src/ui/settlement_ui/stocktree.rs)

**Data** · ‘WIDTH’, ‘Tree’, ‘Key’, ‘Caption’, ‘View’, ‘StockList’

**Functions** · ‘install’, ‘setup’, ‘counts’, ‘scan’, ‘refresh’

## ui/settlement_ui/tint.rs
[Source](../../game/src/ui/settlement_ui/tint.rs)

**Data** · ‘PALETTE’, ‘Cache’, ‘HeatView’, ‘Degrees’

**Functions** · ‘install’, ‘refresh’, ‘heat_color’, ‘temperature’

## ui/settlement_ui/work_menu.rs
[Source](../../game/src/ui/settlement_ui/work_menu.rs)

**Data** · ‘WIDTH’, ‘MAX_ROWS’, ‘WorkMenu’, ‘Popup’, ‘Heading’, ‘Choice’

**Functions** · ‘anchor’, ‘new’, ‘current’, ‘setup’, ‘update’

## visuals/animation/gait.rs
[Source](../../game/src/visuals/animation/gait.rs)

**Functions** · ‘cycles’, ‘bounce’, ‘arm’, ‘leg’

## visuals/animation/mod.rs
[Source](../../game/src/visuals/animation/mod.rs)

**Data** · ‘MELEE_CONTACT’

**Functions** · ‘melee_period’, ‘attack_profile’, ‘ramp’, ‘animate’, ‘undead_pose’, ‘crawl_pose’, ‘tend’, ‘left_side’, ‘use_left_hand’

## visuals/animation/stride.rs
[Source](../../game/src/visuals/animation/stride.rs)

**Data** · ‘Limbs’

**Functions** · ‘spawn’, ‘parent’, ‘part’, ‘pivot’, ‘pose’, ‘crawl’, ‘hinge’

## visuals/art/hand_tools.rs
[Source](../../game/src/visuals/art/hand_tools.rs)

**Functions** · ‘make’

## visuals/art/medical.rs
[Source](../../game/src/visuals/art/medical.rs)

**Functions** · ‘make’

## visuals/art/mod.rs
[Source](../../game/src/visuals/art/mod.rs)

**Data** · ‘BONES’, ‘Part’, ‘Gear’, ‘ClothingItem’, ‘RigRoot’, ‘ArmorFinish’, ‘Palisade’, ‘Fence’, ‘Solid’, ‘ArrowKit’, ‘BloodKit’, ‘BandageKit’, ‘HeldRoll’, ‘HandWeapons’, ‘LootKit’, ‘TownArmor’

**Functions** · ‘meadow’, ‘material’, ‘armor_finishes’, ‘armor_wear’, ‘undead_tint’, ‘town_undead_material’, ‘undead_palette’, ‘ground_stick’, ‘stick_yaw’, ‘setup’, ‘place’, ‘cutaway’, ‘field_blades’, ‘preview_bow’, ‘new’, ‘pose’, ‘fill_clothing’, ‘fill_staff’, ‘spawn_loot’, ‘medical_model’, ‘linen_tint’

## visuals/materials/lib.rs
[Source](../../game/src/visuals/materials/lib.rs)

**Data** · ‘WATER_SHADER’, ‘Ripples’, ‘BED_SHADER’, ‘Sediment’, ‘Bed’, ‘Lake’, ‘SHADER’, ‘Pattern’, ‘Finish’, ‘CLOTH’, ‘Surface’, ‘Linen’, ‘BASE_SIGHT’, ‘MASK’, ‘Sight’, ‘Veil’

**Functions** · ‘fragment_shader’, ‘install_water’, ‘luminous’, ‘load_finish’, ‘install_finish’, ‘install_cloth’, ‘default’, ‘range’, ‘alpha_mode’, ‘install_vision’

## visuals/rendering/lib.rs
[Source](../../game/src/visuals/rendering/lib.rs)


## visuals/rendering/models.rs
[Source](../../game/src/visuals/rendering/models.rs)

**Functions** · ‘read’

## visuals/rendering/piece.rs
[Source](../../game/src/visuals/rendering/piece.rs)

**Data** · ‘Piece’

**Functions** · ‘place’

## visuals/shaders/linen.wgsl
[Source](../../game/src/visuals/shaders/linen.wgsl)

**Functions** · ‘fragment’

## visuals/shaders/sight.wgsl
[Source](../../game/src/visuals/shaders/sight.wgsl)

**Data** · ‘Sight’

**Functions** · ‘reach’, ‘known’, ‘fragment’

## visuals/shaders/town_bed.wgsl
[Source](../../game/src/visuals/shaders/town_bed.wgsl)

**Functions** · ‘grain’, ‘drift’, ‘fragment’

## visuals/shaders/town_finish.wgsl
[Source](../../game/src/visuals/shaders/town_finish.wgsl)

**Functions** · ‘fragment’

## visuals/shaders/town_glow.wgsl
[Source](../../game/src/visuals/shaders/town_glow.wgsl)

**Functions** · ‘core’, ‘veil’

## visuals/shaders/town_water.wgsl
[Source](../../game/src/visuals/shaders/town_water.wgsl)

**Functions** · ‘fish_wake’, ‘reflected’, ‘fragment’

## world/buildings.rs
[Source](../../game/src/world/buildings.rs)

**Data** · ‘Buildings’, ‘CutWalls’, ‘HouseKit’, ‘WALL’, ‘WOOD’, ‘STONE’, ‘FLOOR_COLORS’, ‘DIR’, ‘Builder’, ‘Corner’, ‘Run’, ‘DoorStep’, ‘ROOFS’

**Functions** · ‘install’, ‘near_sides’, ‘setup’, ‘piece’, ‘panel’, ‘model’, ‘model_instance’, ‘inside’, ‘axis’, ‘at’, ‘next’, ‘covers’, ‘pivot’, ‘floor’, ‘band’, ‘fixture_at’, ‘fixture_matches’, ‘cell’, ‘perimeter’, ‘shared_passage’, ‘wall_layout’, ‘barriers’, ‘contains’, ‘door_steps’, ‘closed_pane_model’, ‘pane_owner’, ‘automatic’, ‘spans’, ‘sections’, ‘center’, ‘painted’, ‘wall_style’, ‘gable_style’, ‘roof_style’, ‘junction’, ‘freestanding’, ‘corner_wall’, ‘walls’, ‘roof_paint’, ‘pitched’, ‘stair’, ‘uncovered’, ‘roof_regions’, ‘roof_sections’, ‘exposed_drop’, ‘supports’, ‘support_bounds’, ‘storey’, ‘preview’, ‘railing’, ‘deck_tile’, ‘draw_supports’, ‘draw’, ‘render’

## world/fire.rs
[Source](../../game/src/world/fire.rs)

**Data** · ‘State’, ‘Thermal’, ‘HeatMap’, ‘Fire’, ‘Part’, ‘Ember’, ‘TORCH_WICK’

**Functions** · ‘default’, ‘hearth’, ‘lit’, ‘douse’, ‘refuel’, ‘relight’, ‘new’, ‘warmth’, ‘floor_at’, ‘room_temperature’, ‘warmth_at’, ‘barrier’, ‘supports_thermal_floor’, ‘light_reaches’, ‘thermal_unblocked’, ‘sample’, ‘advance’, ‘install’, ‘setup’, ‘attach_embers’, ‘prepare’, ‘torch_flame’, ‘torch’, ‘moving’, ‘spawn’, ‘spawn_at’, ‘torch_light’, ‘torch_power’, ‘pulse’, ‘tongue’, ‘spark’, ‘hiss’, ‘animate’, ‘two_floors’

## world/fog.rs
[Source](../../game/src/world/fog.rs)

**Data** · ‘RADIUS’, ‘TORCH_RADIUS’, ‘PATCH’, ‘Fog’

**Functions** · ‘revision’, ‘cell’, ‘visible’, ‘live’, ‘known’, ‘patch’, ‘drawn’, ‘update_fog’

## world/glow.rs
[Source](../../game/src/world/glow.rs)

**Data** · ‘SHADER’, ‘Halo’, ‘GlowPass’, ‘GlowPlugin’, ‘Pipelines’, ‘Pyramid’, ‘GlowNode’, ‘ViewQuery’

**Functions** · ‘build’, ‘finish’, ‘from_world’, ‘new’, ‘run’

## world/land/birds/foraging.rs
[Source](../../game/src/world/land/birds/foraging.rs)

**Data** · ‘Source’, ‘Cargo’

**Functions** · ‘seed’, ‘species’, ‘foods’, ‘forage_trip’, ‘forage_landed’, ‘release_in_flight’, ‘plant_food’, ‘take_plant_food’, ‘take_field_seed’

## world/land/birds/nesting.rs
[Source](../../game/src/world/land/birds/nesting.rs)

**Data** · ‘Nest’, ‘Harvest’, ‘Display’

**Functions** · ‘nest_target’, ‘carried_material’, ‘lose_material’, ‘build_trip’, ‘perch_offset’, ‘activity’, ‘available’, ‘tree_at’, ‘base’, ‘current’, ‘take’, ‘inspection’, ‘harvest_at’, ‘on_removal’, ‘decay_abandoned’, ‘advance’, ‘twig_pose’, ‘clear’, ‘sync’, ‘stage’

## world/land/birds.rs
[Source](../../game/src/world/land/birds.rs)

**Data** · ‘SCALE’, ‘TREES’, ‘Flock’, ‘Rig’, ‘Flight’

**Functions** · ‘roll’, ‘nearby’, ‘spawn’, ‘settled’, ‘depart’, ‘position’, ‘heading’, ‘pose’, ‘hinge’, ‘ground_roost’, ‘seed’, ‘update’

## world/land/craft_fixtures.rs
[Source](../../game/src/world/land/craft_fixtures.rs)

**Functions** · ‘load’

## world/land/fence.rs
[Source](../../game/src/world/land/fence.rs)

**Functions** · ‘prepare’, ‘arms’, ‘migrate’, ‘spawn’

## world/land/grain.rs
[Source](../../game/src/world/land/grain.rs)

**Data** · ‘GrainArt’, ‘Facets’

**Functions** · ‘new’, ‘mesh’, ‘plant’, ‘bed’, ‘crop_visibility’, ‘color’, ‘triangle’, ‘quad’, ‘wheat’, ‘crop_mesh’, ‘boll’, ‘tilled_soil’

## world/land/outline.rs
[Source](../../game/src/world/land/outline.rs)

**Data** · ‘Rim’, ‘RED’, ‘GREEN’

**Functions** · ‘color’, ‘fill’, ‘halo’, ‘update’

## world/land/shedding.rs
[Source](../../game/src/world/land/shedding.rs)

**Data** · ‘Litter’

**Functions** · ‘release’, ‘update’

## world/land.rs
[Source](../../game/src/world/land.rs)

**Data** · ‘CreatureRoot’, ‘Crop’, ‘BucketSurface’, ‘OuthouseDoor’, ‘CropKey’, ‘BushFruit’, ‘Mat’, ‘Landscape’, ‘SIDE’, ‘TerrainPeel’, ‘PeelLayer’, ‘RADIUS’, ‘RIM_STEPS’, ‘Cell’, ‘WATER’, ‘Patch’, ‘Kelp’, ‘Cache’, ‘PIVOTS’, ‘YardCat’, ‘Hare’, ‘Canopy’, ‘Sway’, ‘JOINTS’, ‘Tackle’, ‘Villager’, ‘LimbVisual’, ‘SawPart’, ‘Worn’

**Functions** · ‘object’, ‘crates’, ‘bucket_levels’, ‘outhouse_doors’, ‘from’, ‘berry_clusters’, ‘berry_parts’, ‘apple_clusters’, ‘apple_parts’, ‘berry_growth’, ‘crop_growth’, ‘install’, ‘forget’, ‘ashfall’, ‘actor_model’, ‘goblin_staff’, ‘reload’, ‘load’, ‘nearby_floors’, ‘nearby_tiles’, ‘cave_floors’, ‘for_floor’, ‘for_camera’, ‘layer_at’, ‘mining_surface’, ‘grid_height’, ‘hides_surface’, ‘is_cave’, ‘floor_locked’, ‘overlaps_patch’, ‘shows_object’, ‘visible_ground’, ‘grid_surface’, ‘sample’, ‘soil_bands’, ‘rectangles’, ‘child’, ‘sway_kelp’, ‘bed_depth’, ‘scatter’, ‘surface’, ‘patch’, ‘prop_height’, ‘cultivated_ground_crop’, ‘tilled_grain’, ‘natural_scale’, ‘fitted_access_parts’, ‘tree_top’, ‘prop’, ‘placement_y’, ‘palisade_preview’, ‘placement_preview’, ‘preview’, ‘render’, ‘wildlife_visibility’, ‘obscures’, ‘fade_trees’, ‘hare_pose’, ‘animate’, ‘search_motion’, ‘apple_pose’, ‘saw_stroke’, ‘saw_motion’, ‘saw_pose’, ‘build_pose’, ‘stock_pose’, ‘brush_aside’, ‘search_pose’, ‘walk_pose’, ‘ground_pose’, ‘look_stride’, ‘movement_pose’, ‘sleep_frame’, ‘sleeping_pose’, ‘swim_pose’, ‘spring_load’, ‘guard_pose’, ‘arena_cut’, ‘arena_punch’, ‘attack_pose’, ‘vault_pose’, ‘gesture_pose’, ‘bandage_pose’, ‘villagers’, ‘carried_bow’, ‘strap_transform’, ‘dress’

## world/light.rs
[Source](../../game/src/world/light.rs)

**Data** · ‘Key’, ‘Leaf’, ‘FENCE_GATE’, ‘Glow’, ‘Original’, ‘Source’, ‘Sky’

**Functions** · ‘gate_key’, ‘gate_leaf’, ‘gate_pose’, ‘leaf’, ‘open_doors’, ‘hinge_pose’, ‘doors’, ‘advance_hinges’, ‘bulb’, ‘source’, ‘window’, ‘light_multiplier’, ‘lamp’, ‘dusk’, ‘install’, ‘smooth’, ‘solar_angle’, ‘night_factor’, ‘sky’

## world/map.rs
[Source](../../game/src/world/map.rs)

**Data** · ‘COLORS’, ‘LEVEL’, ‘BUCKET_CAPACITY’, ‘Object’, ‘Map’, ‘ROOMS’, ‘HOMES’, ‘Town’, ‘TownRoot’, ‘TownUi’

**Functions** · ‘bucket_empty’, ‘mine_band’, ‘window_open’, ‘water_depth’, ‘flood_old_cuts’, ‘flood’, ‘tile’, ‘live_level’, ‘base’, ‘home’, ‘inspect_zone’, ‘cut_at’, ‘turn’, ‘kitchen_modes_empty’, ‘rack_idle’, ‘kitchen_empty’, ‘set_window_state’, ‘window_state’, ‘dead’, ‘max_hp’, ‘hp’, ‘offset’, ‘last_cell’, ‘center’, ‘tiles’, ‘ceiling_height’, ‘roof_color’, ‘hip’, ‘roof_at’, ‘wall_finish’, ‘wall_at’, ‘exposed_corner’, ‘corner_at’, ‘contains’, ‘pos’, ‘overlaps’, ‘at’, ‘fixture’, ‘inside’, ‘cell’, ‘next_id’, ‘frame’, ‘intersects’, ‘mine_piece’, ‘mine_allowed’, ‘reserved_air’, ‘allowed’, ‘furnish’, ‘refresh_decor’, ‘migrate_stoves’, ‘add_stove’, ‘place’, ‘place_constructed’, ‘place_with_furnishings’, ‘free_connector’, ‘connector’, ‘blank’, ‘generate’, ‘settlement_land’, ‘land’, ‘village’

## world/maps.rs
[Source](../../game/src/world/maps.rs)

**Data** · ‘CLEARING’, ‘CLEARING_SIZE’, ‘KINDS’, ‘DRY_PLAINS’, ‘LANDSCAPES’, ‘ROWS’, ‘Atlas’, ‘SIDE’

**Functions** · ‘default_landscape’, ‘name’, ‘short’, ‘water’, ‘refresh’, ‘open’, ‘current_selected’, ‘new_map’, ‘reset’, ‘roll’, ‘seed_label’, ‘select’, ‘preview_reset’, ‘cancel_reset’, ‘label’, ‘type_key’, ‘generate’, ‘seed_small_animals’, ‘clearing’, ‘starter_drops’, ‘preview’, ‘preview_layout’, ‘map_subtitle’, ‘terrain_thumbnail’

## world/room_furniture.rs
[Source](../../game/src/world/room_furniture.rs)

**Functions** · ‘load’

## world/rooms.rs
[Source](../../game/src/world/rooms.rs)

**Data** · ‘Label’, ‘Needs’, ‘Role’, ‘ROLES’, ‘SETS’, ‘DIR’, ‘RANK’, ‘Room’, ‘Index’, ‘Report’, ‘Cell’

**Functions** · ‘add’, ‘count’, ‘qualifies’, ‘active’, ‘amount’, ‘rate’, ‘count_item’, ‘at’, ‘build’, ‘family’, ‘accessible_storeys’, ‘refresh’, ‘local’, ‘at_position’, ‘factor’, ‘benefits’, ‘complete’, ‘inspect’, ‘browse’, ‘designate’, ‘overview’, ‘toggle_height’, ‘pair’

## world/simulation/lib.rs
[Source](../../game/src/world/simulation/lib.rs)

**Data** · ‘Timed’, ‘Actions’

**Functions** · ‘new’, ‘fraction’, ‘tick’, ‘default’, ‘front’, ‘iter’, ‘remove’, ‘promote’, ‘restore_progress’, ‘current_mut’, ‘len’, ‘push’, ‘cancel’, ‘advance’

## world/simulation/terrain.rs
[Source](../../game/src/world/simulation/terrain.rs)

**Data** · ‘Tile’

**Functions** · ‘floors’, ‘has_floor’, ‘stairs_from’, ‘add_floor’, ‘cavity’, ‘can_slice’, ‘open_cut_floor’, ‘carve’, ‘can_excavate’, ‘migrate_mine’, ‘bed’, ‘dry’

## world/smoke.rs
[Source](../../game/src/world/smoke.rs)

**Data** · ‘Fires’, ‘Puff’, ‘Flame’

**Functions** · ‘install’, ‘stove_for’, ‘outlet’, ‘rebuild’, ‘animate’

## world/weather.rs
[Source](../../game/src/world/weather.rs)

**Data** · ‘WeatherLines’, ‘GUST’, ‘Climate’, ‘RING’

**Functions** · ‘install’, ‘precipitation’, ‘advance_weather’, ‘weather’

## world/windows.rs
[Source](../../game/src/world/windows.rs)

**Data** · ‘Kind’, ‘Edge’, ‘Menu’

**Functions** · ‘state’, ‘barrier’, ‘blocker’, ‘start_vault’, ‘vault_phase’, ‘vault_sill’, ‘nearest_pane’, ‘change_pane’, ‘use_window’, ‘break_at_contact’
