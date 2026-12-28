# Regression tests
[[Start Here]] · [[Verification]] · [[Agent lookup]]

Generated from game/src by handbook.py. Use a test name with -Filter or search a symbol with rg. Nested functions may appear here.

## colony/context/torch.rs
[Source](../../game/src/colony/context/torch.rs)

- torch_command_rechecks_wall_and_consumes_only_on_arrival

## colony/context.rs
[Source](../../game/src/colony/context.rs)

- forced_river_rock_uses_bank_reach_without_stockpile
- floor_click_walks_over_water_and_preserves_deconstruction_tool
- object_work_inherits_the_selected_villager_menu
- bird_hunt_follows_saved_mark_and_fails_safely_after_removal
- bush_options_recheck_ripeness_and_keep_plant_after_harvest
- pick_berries_keeps_each_variety_and_respects_forbidden_and_distant_plants
- animal_command_targets_one_animal_even_when_they_share_a_tile
- hunter_finishes_return_before_another_hunt_now
- plan_choice_retains_site_until_materials_arrive

## colony/defense/raids.rs
[Source](../../game/src/colony/defense/raids.rs)

- arena_rounds_restart_in_daylight_after_intermission
- night_cycle_light_and_equipment
- armor_survives_reload_and_breaks_on_contact
- wall_stops_contact
- bow_spends_ammo_then_switches_to_owned_weapon
- packed_armor_preserves_wear_and_breaks_under_attack
- arena_roster_gear_and_counters
- runner_chases_after_windup_contact_or_non_leg_hit
- archer_uses_ammo_at_range_and_stops_drawing_up_close
- night_wave_batters_the_gate_without_opening_it_and_walks_through_after_removal
- axeman_breaks_adjacent_palisade_in_three_swings
- exposed_foot_interrupts_zombie_and_crawl_survives_reload
- draft_holds_station_and_only_damages_after_contact
- draft_preserves_owned_gear_pauses_work_and_allows_movement
- undraft_stows_gear_left_equipped_by_an_older_build
- draft_draws_a_packed_weapon_without_losing_the_held_tool
- raid_crosses_dead_body_and_flanks_live_blocker
- raid_column_spreads_to_separate_attack_positions
- zombies_chase_and_hit

## colony/health/clinical.rs
[Source](../../game/src/colony/health/clinical.rs)

- untreated_wound_becomes_ill_and_medicine_reduces_infection
- amputation_and_replacement_change_permanent_body_function
- losing_a_hand_and_installing_a_hook_preserves_the_other_arm
- wound_infection_survives_reload_and_dose_reduces_both_sites
- active_bleeding_remains_a_medical_emergency
- local_infection_is_visible_and_systemic_damage_uses_elapsed_time

## colony/health.rs
[Source](../../game/src/colony/health.rs)

- cuts_roll_once_and_escalate_after_ten_seconds
- dressing_keeps_remaining_bandages_in_the_selected_hotbar_slot
- treat_item_stitches_and_dresses_one_bleed_without_holding_a_key
- walking_dresses_but_interrupts_stitches_and_splints
- splint_no_partial_spend_and_animal_recovery
- nearby_care_checks_distance_interruption_and_supplies
- bleeding_and_care_follow_the_same_rules_for_every_species
- arrow_then_stitches_then_dressing_and_old_saves
- three_armored_hits_then_lodged_arrow_and_bleeding
- hare_wounds_persist_and_kill

## colony/jobs/angling.rs
[Source](../../game/src/colony/jobs/angling.rs)

- mouse_pull_has_a_neutral_center_and_scales_with_window_width
- reel_time_cannot_land_a_fish_still_in_the_pond
- opposing_rod_and_reel_each_slow_actual_swimmer
- counterpull_and_reel_turn_a_running_fish_toward_shore
- strain_turns_line_red_and_release_restores_its_color
- loose_line_retrieves_gradually_and_release_cools_every_run
- large_koi_run_longer_pull_harder_and_need_more_reel_windows
- running_fish_snaps_overreeled_line_and_countering_lands_it

## colony/jobs/animal_work.rs
[Source](../../game/src/colony/jobs/animal_work.rs)

- hunter_tracks_the_designation_and_releases_cancelled_targets
- hunter_stores_whole_kill_before_second_mark_even_after_reload
- rest_override_suppresses_daytime_orders

## colony/jobs/build_now.rs
[Source](../../game/src/colony/jobs/build_now.rs)

- palisade_spends_only_allowed_stockpile_logs_across_stacks
- builder_finishes_the_gate_and_both_palisades_at_exact_cost
- construction_waits_for_a_builder_and_saves_each_strike
- build_now_saves_blueprint_and_spends_exact_materials_across_strikes
- cancellation_refunds_only_spent_materials_once_after_reload
- station_and_unpaid_builder_share_one_bill_until_cancel
- construction_cancels_cleanly_and_rechecks_supplies

## colony/jobs/cooking.rs
[Source](../../game/src/colony/jobs/cooking.rs)

- sawbench_context_assigns_the_clicked_station_and_rejects_missing_logs
- spinner_and_bench_share_materials_and_use_crafting_priority
- idle_rack_fetches_loose_hide_without_an_order
- tanning_rack_requires_hide_and_fulfills_the_clicked_order
- a_single_flour_cannot_supply_a_haul_and_a_stove
- two_stations_cannot_promise_one_flour_and_releasing_work_unblocks_the_other
- cooking_work_reserves_station_and_reassigns_interrupted_batch
- cooking_work_defaults_legacy_workers_and_excludes_workers_without_skill
- direct_grinder_handoff_respects_queue_and_restores_normal_priority

## colony/jobs/designated.rs
[Source](../../game/src/colony/jobs/designated.rs)

- fitted_cave_stairs_mark_from_surface_and_are_dismantled_from_the_landing
- mining_side_layers_can_extend_below_the_workers_feet
- mining_one_layer_roof_and_individual_slices_survive_reload
- mining_full_block_then_three_flights_and_second_level_base
- mining_two_levels_keep_surface_paths_and_separate_work_faces
- mining_legacy_roof_restores_surface
- mining_tunnel_advances_from_open_face_and_survives_reload
- mining_down_keeps_a_step_out_and_moves_loose_stone
- mining_order_yields_haulable_stone_and_respects_forbidden_pickups
- marked_trees_fall_and_two_workers_move_all_logs_to_stockpile
- gather_and_right_click_store_legacy_logs_and_general_items
- directed_forage_poses_only_after_arrival_and_stops_when_canceled
- bush_gather_continues_to_loose_sticks_but_spares_ripe_bushes
- rock_pickup_fills_pockets_without_taking_other_goods_or_crossing_radius
- separate_haul_items_survive_interruption_and_save
- stick_menu_fills_remaining_room_and_leaves_excess
- painted_haul_interrupts_enabled_workers_and_skips_unmarked_neighbors
- stick_haul_collects_before_unloading_and_leaves_stored_goods
- deep_river_marks_allow_swimming_and_a_dry_delivery
- direct_pickup_takes_clicked_drop_without_stockpile
- direct_marked_work_transfers_to_selected_villager
- direct_haul_survives_save_with_cargo_and_deleted_destination
- harvest_carries_both_picks_before_storing_only_the_new_fruit
- cancellation_stops_felling_and_right_click_harvests_selected_villager

## colony/jobs/escort.rs
[Source](../../game/src/colony/jobs/escort.rs)

- automatic_and_direct_escort_attach_only_at_pickup_and_release_inside
- large_stock_can_be_led_through_a_gate
- escort_cancels_on_reassignment_and_reload_releases_the_line

## colony/jobs/fishing.rs
[Source](../../game/src/colony/jobs/fishing.rs)

- fishing_off_allows_direct_order_and_walks_to_both_stores_before_cast
- fishing_does_not_take_rod_if_no_bait_or_duplicate_removed_supplies
- assigned_fisher_restocks_only_bait_from_a_stockpile
- single_tile_fishing_click_marks_one_of_two_overlapping_swimmers
- right_click_fish_menu_assigns_selected_fisher_and_rejects_stale_catch
- right_click_eel_menu_assigns_selected_hunter_and_rejects_stale_catch
- fishing_orders_follow_saved_catches_cancel_and_show_cast_and_reel
- idle_fisher_walks_to_bank_casts_and_keeps_one_catch_after_reload
- losing_the_fish_after_cast_clears_pose_without_granting_a_catch

## colony/jobs/harvest.rs
[Source](../../game/src/colony/jobs/harvest.rs)

- dismantling_a_body_spills_gear_without_leaving_a_second_skeleton
- berry_planting_keeps_variety_through_growth_move_reload_and_harvest
- bush_search_stages_pick_and_regrow
- wild_healwort_yields_leaves_and_regrows_after_reload
- bush_search_full_pockets_drop_once
- bush_search_removal_and_loot_survive_reload
- only_offer_feeding_with_an_apple_and_consume_it_once
- turkey_needs_two_axe_hits_and_survives_pickup_and_reload
- turkey_condition_survives_storage_and_body_loot
- turkey_full_pockets_and_legacy_portions
- nearby_carcasses_are_whole_and_recheck_range
- fiber_materials_keep_quantities_through_pockets_storage_and_reload
- animal_products_have_mesh_icons_and_survive_storage_and_death
- catch_keeps_measurements_through_save_pack_drop_and_axe
- every_species_requires_axe_and_yields_exact_products_once
- nearby_wood_stacks_recheck_reach_and_share_pack_counts
- axe_splits_one_inventory_drop_at_a_time
- axe_harvest_individual_wood_and_save
- character_hits_refresh_flash_and_health_timer
- hunger_containers_break_in_four_or_five_hits_and_spill_once
- tree_bar_tracks_real_hits_refreshes_fades_and_stops_on_fall
- shot_respects_cover_and_partially_looted_deer_decays_across_save

## colony/jobs/relocation.rs
[Source](../../game/src/colony/jobs/relocation.rs)

- relocation_survives_interruption_and_save_then_moves_original
- queued_upper_bed_preserves_ownership_and_uses_the_stairs_after_reload
- native_utility_and_decor_props_are_movable_without_a_separate_allowlist
- relocated_outhouse_keeps_a_usable_entrance_and_waits_for_occupants
- relocation_rejects_occupied_and_reserved_footprints

## colony/jobs/saved_work.rs
[Source](../../game/src/colony/jobs/saved_work.rs)

- moving_a_chair_resumes_the_carry_or_rejects_a_cancelled_destination
- saved_hunt_follows_the_mark_when_the_animal_moves_and_drops_cancelled_claims
- saved_camp_load_and_supply_commit_planks_only_once
- handoff_between_pickup_and_unload_delivers_exactly_once
- nested_equipment_and_loose_goods_keep_ownership_across_repeated_loads
- walking_keeps_destination_across_first_navigation_rebuild
- load_mid_surgery_keeps_the_bed_and_unspent_operation_time
- crafting_progress_survives_a_reload_while_station_materials_are_short
- saved_medical_pickup_claim_releases_on_cancel_and_resumes_once
- pickup_after_a_reload_commits_once_and_ignores_a_deleted_target
- legacy_save_with_committed_cargo_resumes_delivery_without_recreating_work

## colony/jobs/tools.rs
[Source](../../game/src/colony/jobs/tools.rs)

- ingredient_claim_uses_only_one_unit_per_stop_and_cancels_immediately

## colony/life/beds.rs
[Source](../../game/src/colony/life/beds.rs)

- bed_assignment_survives_save_and_reindex_and_enforces_direct_sleep

## colony/life/diet.rs
[Source](../../game/src/colony/life/diet.rs)

- medical_emergency_meal_policy_prefers_cooked_but_allows_raw_fallback
- medical_emergency_cooked_only_preserves_food_until_meal_is_available
- human_meals_exclude_grain_under_every_policy

## colony/life/lighting.rs
[Source](../../game/src/colony/life/lighting.rs)

- rain_changes_work_light_and_shared_sight_on_the_correct_wall_face
- night_worker_collects_a_stocked_torch_only_when_it_can_burn
- wet_workers_keep_their_supplies_and_recover_under_a_completed_floor
- workers_spend_one_recipe_and_free_their_hand_for_tools
- night_worker_prefers_a_backpack_and_keeps_one_torch_after_reload

## colony/life/moodles.rs
[Source](../../game/src/colony/life/moodles.rs)

- active_only_and_severity_order
- icons_fit_and_are_distinct

## colony/life/needs.rs
[Source](../../game/src/colony/life/needs.rs)

- empty_reserves_reduce_work_and_recover_after_food_and_water
- urgent_privy_requires_an_outhouse_even_on_arrival
- comfort_is_passive_and_sitting_requires_furniture
- controlled_hunger_cannot_offer_eating_on_self
- manual_jobs_offer_toilets_but_leave_hare_orders_to_workers
- field_skips_water_and_structures_tends_twice_and_replants
- timed_action_water_trip_chains_only_while_safe
- urgent_thirst_routes_to_bank_and_checks_source_on_arrival
- priorities_permissions_and_old_saves
- nearby_social_recovery_helps_both_and_effort_costs_stamina

## colony/life/privy.rs
[Source](../../game/src/colony/life/privy.rs)

- privy_smell_fades_without_stacking_and_follows_relocation
- privy_visit_excludes_other_workers_and_finishes_outside
- privy_route_door_seat_and_exit_follow_all_four_facings

## colony/medicine/medical_emergency.rs
[Source](../../game/src/colony/medicine/medical_emergency.rs)

- two_doctors_one_dose_interrupted_fetch_and_disabled_doctor
- cooked_stock_beats_carried_raw_and_strict_meals_wait
- damp_garment_keeps_water_and_condition_through_handoff
- comfort_increases_work_without_changing_walk_rate
- poured_water_is_charged_once_and_roof_blocks_rain
- rescue_and_tend_critical_patient_once
- operation_interruption_preserves_materials_and_exact_side
- clock_pauses_and_cold_exposure_recovers_faster_in_bed
- bedside_menu_reserves_exact_patient_and_spends_one_bandage_at_completion
- rescue_permission_interrupts_ordinary_work_without_doctor_rank
- bedridden_patient_gets_fruit_and_a_single_drink_without_wasting_supplies
- ill_sole_doctor_gets_an_ordinary_bed_and_awaits_a_qualified_replacement
- stale_dose_cannot_charge_an_unrelated_item_or_repeat_during_cooldown

## colony/mod.rs
[Source](../../game/src/colony/mod.rs)

- uninterrupted_sleep_survives_rebuilds_and_does_not_restart
- uninterrupted_sleep_yields_to_draft_and_forced_work
- fish_growth_clock_respects_pause_speed_and_midnight
- village_has_two_workers_and_legacy_maps_default_to_empty_colony
- retired_roadmap_fields_load_without_restoring_retired_state
- route_avoids_water_steep_steps_and_crates
- jobs_reserve_targets_then_haul_and_feed
- grain_cannot_be_harvested_twice

## colony/nav.rs
[Source](../../game/src/colony/nav.rs)

- moving_obstacle_at_the_only_delivery_face_releases_without_rebuilding
- yard_mask_keeps_cart_edges_across_wrapped_buckets
- mining_walk_speed_respects_mobility
- build_stairs_connect_an_excavated_floor_to_the_surface
- fitted_access_routes_to_a_high_deck_and_back
- an_upper_deck_requires_a_ladder_to_reach_the_ground_below_it
- tired_worker_opens_door_reaches_bed_and_returns
- gate_routes_hold_both_steps_and_avoid_posts
- villagers_leave_and_return_through_each_gate_of_a_closed_palisade
- settlers_use_door_steps_after_terrain_edit
- no_bed_through_walls_or_missing_stairs
- one_sleeper_per_bed
- bed_assignment_routes_owner_exclusively_even_when_unreachable
- crafting_fixtures_block_cells_and_leave_an_adjacent_work_position

## colony/pack/book/catalog_tests.rs
[Source](../../game/src/colony/pack/book/catalog_tests.rs)

- reinforced_gear_has_forty_uses_and_rejects_invalid_wear
- tools_are_single_portable_recipes_and_preserve_condition_until_breakage
- catalog_sections_and_sort_follow_display_names
- favorites_and_ready_first_are_respected
- recipe_times_match_hand_table_and_placed_work
- hand_list_excludes_bench_tools_and_bench_orders_survive_reload

## colony/pack/book/kitchen.rs
[Source](../../game/src/colony/pack/book/kitchen.rs)

- drying_survives_save_pause_and_order_changes_without_double_output
- bench_skips_missing_retained_tool_and_can_make_an_empty_backpack
- butcher_uses_remaining_portions_and_falls_back_to_available_order
- keep_planks_pauses_for_hauling_then_resumes_after_use
- sawbench_saves_both_orders_and_spends_each_piece_once
- meat_orders_use_one_raw_portion_and_age_on_ground
- kitchen_orders_survive_reload_and_recheck_every_stack
- kitchen_cancel_and_mixed_storage_keep_exact_quantities
- station_rows_save_priority_and_skip_missing_batches

## colony/pack/book/queue.rs
[Source](../../game/src/colony/pack/book/queue.rs)

- held_batch_survives_urgent_insertion_and_reload_without_extra_claims
- saved_queue_keeps_partial_work_and_releases_only_canceled_inputs

## colony/pack/book/ui.rs
[Source](../../game/src/colony/pack/book/ui.rs)

- book_shows_costs_and_refreshes_after_a_bag_changes

## colony/pack/book.rs
[Source](../../game/src/colony/pack/book.rs)

- sawbench_preserves_hand_split_and_requires_a_nearby_station_for_extra_sticks
- grain_to_bread_requires_the_right_reachable_station_and_survives_reload
- healwort_leaves_craft_medicine_and_medical_supplies_at_their_stations
- cooked_meat_station_nearby_and_expiry
- clothing_uses_finished_materials_and_only_racks_consume_hide
- registry_has_reachable_inputs_and_real_outputs
- hand_craft_visits_two_crates_before_spending
- combine_nested_and_selected_storage_and_rollback_when_blocked
- timed_action_craft_snapshots_orders_and_rechecks_before_spending
- timed_action_craft_interrupts_before_commit
- craft_batches_respect_favorites_and_exact_output
- spin_cotton_then_shape_a_bow_at_the_bench
- nearby_leather_is_spent_only_when_saddle_fits
- deer_hide_to_saddle_survives_reload_and_horse_loss
- fishing_gear_crafts_uses_stacks_and_survives_reload
- cart_is_opt_in_and_new_pack_round_trips
- cooked_meat_keeps_age_in_storage_and_split_stacks
- full_pockets_leave_meat_on_ground
- full_output_keeps_ground_materials
- crafting_excludes_builds_and_checks_the_exact_station
- crafting_cannot_place_tables_or_charge_materials

## colony/pack/delivery.rs
[Source](../../game/src/colony/pack/delivery.rs)

- placement_pans_only_at_edges_and_follows_camera_rotation
- shift_store_uses_nearest_reachable_and_honors_selection

## colony/pack.rs
[Source](../../game/src/colony/pack.rs)

- field_grain_hides_only_loose_grain_at_the_crop_surface
- release_only_removes_catch_when_water_is_reachable
- second_starter_can_fish_without_crafting
- ration_requires_food_space_and_selected_hotbar_slot
- migrate_wood_once_and_keep_slots_after_reload
- nearby_body_transfers_only_claimed_stacks_and_supplies
- loot_one_craft_equip_and_reload_two_bodies
- old_bones_wait_for_space_and_do_not_duplicate
- villager_equipment_roundtrip_is_independent_of_arena
- legacy_pack_gets_one_sword_without_displacing_gear
- map_keeps_ground_item_quantity_and_condition
- river_pickup_is_atomic_and_persists
- river_rock_recovery_body_loot_and_crafting
- tab_round_trip_keeps_inventory_selection
- crate_open_isolates_store_and_preserves_stack_through_reload
- cargo_opens_inventory_and_accepts_nearby_drag_without_pocket_space
- cart_nearby_obeys_reach_and_shares_stock
- bulk_takes_all_and_respects_interruptions
- cursor_places_on_top_of_raised_table
- dynamic_pockets_pin_hotbar_and_preserve_late_slots
- pockets_enforce_exact_mass_across_hand_armor_and_stacks
- wearable_bags_keep_one_payload_in_pockets_and_on_reload
- loaded_bag_overflow_ground_loot_and_recovery
- medical_items_keep_templates_counts_transfers_reload_and_death
- medical_pickup_refuses_full_inventory_without_debiting_drop
- medical_item_is_not_consumed_without_a_patient_need
- hand_medicine_consumes_only_for_needed_patient_and_respects_timer_and_priority
- seeds_transfer_and_keep_counts_and_favorites_after_reload
- nesting_items_keep_counts_after_save_and_split
- porter_death_and_recovery_keep_mounted_water
- new_pack_recipes_swaps_and_loaded_storage
- berries_split_store_drop_and_eat_after_reload
- process_fat_shell_and_feathers
- torch_recipe_straps_and_loaded_pack_roundtrip
- explicit_container_drops_keep_the_requested_cell
- nested_case_moves_intact_and_only_accepts_rings
- cup_volume_and_repair_are_atomic_across_bags
- nearby_recipe_rechecks_visibility_and_full_output
- meals_cool_and_age_in_saved_bags_and_stores
- packed_ammo_and_bandages_are_consumed_once
- old_empty_bags_sort_once_and_protect_hotbar
- container_grid_and_world_rows_are_independent
- decay_spills_remaining_equipment_once

## colony/settlement/animals.rs
[Source](../../game/src/colony/settlement/animals.rs)

- saved_hunt_follows_animal_and_cancel_clears_current_mark
- tamed_game_can_be_slaughtered_for_haulable_food

## colony/settlement/discoveries.rs
[Source](../../game/src/colony/settlement/discoveries.rs)

- research_respects_prerequisites_pause_save_and_living_population

## colony/settlement/filters.rs
[Source](../../game/src/colony/settlement/filters.rs)

- item_exception_and_group_reset_are_sparse_and_stable
- item_overrides_serialize_and_legacy_groups_keep_defaults
- seed_group_and_supplies_can_change_independently
- all_catalog_items_have_a_valid_group_and_display_name

## colony/settlement/growing.rs
[Source](../../game/src/colony/settlement/growing.rs)

- batched_field_scan_matches_each_direct_order_after_edits
- crop_order_requires_seed_consumes_it_and_theft_clears_the_sowing
- growing_zone_sows_extension_before_replanting_old_ground
- previous_crop_matures_before_the_new_selection_and_seed_choice_survives_reload
- perennial_seed_choices_create_their_matching_plant
- growing_zone_bounds_edits_and_policy_round_trip
- completed_discoveries_change_the_actual_crop_cycle
- growing_zone_sows_and_delivers_harvest_only_when_allowed

## colony/settlement/mining.rs
[Source](../../game/src/colony/settlement/mining.rs)

- mining_scroll_changes_only_the_size_of_new_targets
- cave_cutaway_aims_at_the_visible_floor
- partial_mining_stays_inside_the_hovered_full_block
- mining_hits_one_block_and_reveals_the_block_behind_it
- mining_down_passes_the_old_surface_limit_and_reloads

## colony/settlement/mod.rs
[Source](../../game/src/colony/settlement/mod.rs)

- mining_opens_the_cap_over_a_previously_carved_bank
- plans_and_item_permissions_round_trip_independently
- stockpile_priority_recheck_and_conservation
- rectangles_save_and_cancel
- clearing_delivers_and_supplies_real_meals
- freehand_stockpile_preserves_the_inside_of_an_l

## colony/settlement/work.rs
[Source](../../game/src/colony/settlement/work.rs)

- pointed_deconstruction_marks_only_the_hovered_piece_once
- mine_and_deconstruct_preserve_salvage_and_dont_remove_objects_during_tick
- smooth_and_paint_change_only_the_designated_surfaces

## colony/storage.rs
[Source](../../game/src/colony/storage.rs)

- partial_stack_and_rejected_transfer_keep_the_remainder
- overflow_cannot_destroy_stock
- planks_move_between_ordinary_slots_and_stock
- priority_filters_and_full_stores_fall_back_without_losing_goods
- ground_jobs_cannot_reach_through_a_floor
- filtered_transfers_keep_rejected_stock
- gear_survives_save_and_drop_without_duplication
- cart_mass_follows_contents_and_dismantle_requires_free_space
- garden_storage_limits_items_and_a_feeder_spends_one_portion
- table_is_only_a_surface
- space_filters_and_furniture_roundtrip
- foods_survive_drop_pack_and_storage

## colony/triage.rs
[Source](../../game/src/colony/triage.rs)

- urgent_care_waits_until_sleep_finishes
- urgent_villager_stops_work_and_uses_one_bandage
- severe_wound_without_supplies_does_not_stall_villager
- minor_cut_does_not_interrupt_work

## colony/watch/camp/bakery.rs
[Source](../../game/src/colony/watch/camp/bakery.rs)

- emergency_milling_keeps_seed_for_recovery
- parallel_food_batches_reserve_inputs_before_claiming_station
- mill_capacity_scales_with_food_demand

## colony/watch/camp/rooms.rs
[Source](../../game/src/colony/watch/camp/rooms.rs)

- watch_pews_need_a_chapel_and_keep_the_aisle_open

## colony/watch/camp.rs
[Source](../../game/src/colony/watch/camp.rs)

- barracks_recruits_without_grain_or_medicine_then_splits
- stockpile_leaves_the_street_open_and_privies_keep_their_distance
- outside_bed_takes_priority_over_new_bedding
- upstairs_expansion_links_sleeping_room_and_clear_landing

## colony/watch/defense_check.rs
[Source](../../game/src/colony/watch/defense_check.rs)

- game_clock_crossings_and_repairs

## colony/watch/defenses.rs
[Source](../../game/src/colony/watch/defenses.rs)

- gate_first_then_timbers_with_a_clear_street_and_material_costs
- no_timber_spent_on_a_blocked_road_or_intersecting_plan
- timber_only_start_marks_trees_and_keeps_all_entrances_open
- peaceful_watch_builds_by_a_river_while_housing_is_in_progress

## colony/watch/townscape.rs
[Source](../../game/src/colony/watch/townscape.rs)

- watch_requires_paid_floors_and_walls

## colony/watch.rs
[Source](../../game/src/colony/watch.rs)

- medical_watch_fifty_days
- assigned_sleep_and_clothing_are_individual
- new_settlements_preserve_the_chosen_founders
- solo_naked_autopilot_progresses_from_gathering_to_farming_and_building
- live_takeover_starts_watch_work_without_replacing_the_settlement
- watch_zones_require_a_worker_and_recheck_the_ground

## combat/archery.rs
[Source](../../game/src/combat/archery.rs)

- partial_draw_lands_on_ground_without_following_the_target
- full_draw_stays_straight_with_an_injured_arm
- depth_scales_with_draw

## combat/fortify.rs
[Source](../../game/src/combat/fortify.rs)

- yard_cover_blocks_both_axes_and_leaves_clear_spawns
- fast_drag_fills_and_erases_only_available_cells
- rotated_gate_leaves_passage_and_reserves_three_cells
- barricade_survives_mode_change_until_last_hit

## combat/health.rs
[Source](../../game/src/combat/health.rs)

- bleeding_stops_only_after_dressing
- soft_garments_reduce_damage_without_stopping_hits
- injury_is_local

## combat/melee.rs
[Source](../../game/src/combat/melee.rs)

- reach_depends_on_the_weapon_and_the_point_struck
- cursor_selects_the_visible_limb_through_a_corpse_but_not_a_wall

## combat/palisade.rs
[Source](../../game/src/combat/palisade.rs)

- palisade_rounds_elbows_and_rejoins_after_removal

## combat/stash.rs
[Source](../../game/src/combat/stash.rs)

- legacy_yard_save_gets_sticks_and_consumption_survives_reload
- save_round_trip
- failed_save_retries_unchanged_inventory_after_backoff

## combat/waves.rs
[Source](../../game/src/combat/waves.rs)

- waves_preserve_player_and_ignore_dead_targets
- undead_arrow_rules

## content/library/animals.rs
[Source](../../game/src/content/library/animals.rs)

- library_animals_use_rig_tracks_and_same_part_order

## content/library/browser_catalog.rs
[Source](../../game/src/content/library/browser_catalog.rs)

- native_catalog_maps_every_build_card

## content/library/json.rs
[Source](../../game/src/content/library/json.rs)

- profile_formats_values_and_keeps_long_paths

## content/library/mod.rs
[Source](../../game/src/content/library/mod.rs)

- library_layout_and_search
- filters_combine_section_category_and_features
- library_taxonomy_and_related_model_selection

## content/library/people.rs
[Source](../../game/src/content/library/people.rs)

- preview_seat_preserves_hip_and_moves_legs
- bow_and_seated_preview_use_local_anchors

## content/library/sheet_mesh.rs
[Source](../../game/src/content/library/sheet_mesh.rs)

- encodes_world_triangles_and_base_color

## content/library/sheets.rs
[Source](../../game/src/content/library/sheets.rs)

- stable_sheet_paths_and_zoom

## content/workshop/capabilities.rs
[Source](../../game/src/content/workshop/capabilities.rs)

- canonical_profiles_and_model_variants_resolve
- capabilities_compose_without_leaking_between_siblings

## content/workshop/mod.rs
[Source](../../game/src/content/workshop/mod.rs)

- workshop_metadata_uses_stable_ids_and_valid_labels
- loose_workshop_files_load_without_receipts_within_size_limit
- workshop_validates_rig_and_rejects_broken_models
- library_cards_place_and_round_trip

## content/workshop/scenes.rs
[Source](../../game/src/content/workshop/scenes.rs)

- scene_keys_preserve_pickup_and_build_identity

## content/workshop/templates.rs
[Source](../../game/src/content/workshop/templates.rs)

- template_contract

## content/workshop/vault.rs
[Source](../../game/src/content/workshop/vault.rs)

- vault_events_and_note_lifecycle

## editor/build/care.rs
[Source](../../game/src/editor/build/care.rs)

- fracture_uses_one_stick_and_bandage_after_stationary_application
- deep_yard_wound_requires_stitch_then_dressing

## editor/build/carry.rs
[Source](../../game/src/editor/build/carry.rs)

- bags_grow_to_weight_limit_and_preserve_sparse_saves
- inner_bag_limit_sockets_and_ancestor_mass_survive_reload
- late_boxes_keep_their_parent_and_respect_its_weight
- loaded_pack_survives_drop_and_reload_without_nesting

## editor/build/categories.rs
[Source](../../game/src/editor/build/categories.rs)

- library_categories_cover_each_asset_once
- container_routes
- build_menu_taxonomy_preserves_every_registered_action

## editor/build/construction.rs
[Source](../../game/src/editor/build/construction.rs)

- enclosing_a_room_and_opening_a_wall
- deck_edges_and_supports

## editor/build/icons.rs
[Source](../../game/src/editor/build/icons.rs)

- construction_sheet_covers_current_cards_and_tools

## editor/build/item_actions.rs
[Source](../../game/src/editor/build/item_actions.rs)

- catalog_ids_and_actions

## editor/build/paint.rs
[Source](../../game/src/editor/build/paint.rs)

- shift_bucket_stops_at_one_wall_and_sampling_restores_its_finish
- roof_brush_keeps_width_at_edges_and_ignores_old_paint

## editor/build/timed_action.rs
[Source](../../game/src/editor/build/timed_action.rs)

- queue_pauses_orders_and_cancels_without_double_commit

## editor/building.rs
[Source](../../game/src/editor/building.rs)

- empty_storage_allows_the_whole_floor_stroke
- floor_stroke_rechecks_stock_and_only_bills_new_tiles
- furniture_requires_every_input_in_storage

## editor/controls.rs
[Source](../../game/src/editor/controls.rs)

- free_selection_tracks_fractional_reverse_drag_and_rotated_edges
- selecting_crate_opens_storage_rules_and_close_deselects
- empty_click_keeps_pawn_until_drag_or_new_target
- build_delete_world_and_mixed_selection_round_trip
- build_cart_click_obeys_depth_and_clears_old_object_selection
- small_seed_click_tracks_stack_when_other_items_disappear

## editor/minimap.rs
[Source](../../game/src/editor/minimap.rs)

- settlement_minimap_masks_unseen_land_and_dims_memory

## editor/mod.rs
[Source](../../game/src/editor/mod.rs)

- switching_workspaces_preserves_map_and_blocks_editor_shortcuts
- designer_releases_and_rejects_pawn_control
- interrupted_snapshot_and_failed_publish_keep_the_existing_town
- reset_preview_cancel_and_commit_isolate_slots
- roof_opens_before_closeup
- mining_scroll_extends_the_picked_face_without_shifting_it
- held_dig_does_not_chase_exposed_tiles
- ground_picks_visible_tops_cliffs_and_pits
- cut_stairs_end_at_the_lip_in_every_rotation
- mining_grid_uses_the_cut_floor_and_rock_cap
- fitted_access_preview_uses_height_and_rotation_after_reload
- sculpt_targets_respect_cut_plane_steps_and_occupied_tiles
- villagers_use_the_current_floor_and_ignore_click_jitter
- alt_drag_moves_props_in_half_steps_and_saves_negative_coordinates
- border_door_has_one_opening_and_no_automatic_window_in_its_span
- selection_rings_follow_the_footprint_at_floor_height
- building_selection_outlines_ground_footprint_once
- building_drag_preview_matches_release_and_rejects_overlap
- fixture_half_steps_stay_along_wall_and_stop_at_corners
- wall_highlight_spans_only_clicked_storey_and_side
- balcony_column_is_pickable_only_when_visible
- column_click_stops_at_support_and_double_click_selects_house
- alt_wall_drag_keeps_only_the_moved_span_highlighted
- down_arrow_removes_entire_raised_patch_and_undo_restores_it
- lower_overhang_fills_only_selected_tiles_and_stops_at_ground
- lower_roof_drag_targets_only_exposed_strip
- height_handle_inserts_and_removes_multiple_floors
- wall_rows_snap_to_the_first_grid_line_without_overshooting
- cutaway_walls_are_not_roof_sections
- junction_can_be_selected_from_either_wall
- prevent_trimming_ground_to_disconnected_or_narrow_strips
- local_corner_survives_save_and_origin_change
- connected_water_fills_depressions_only
- partial_edges_and_sections
- double_click_keeps_the_whole_building_draggable_from_its_contents
- stacked_town_roundtrip_and_copy
- repeatable_map_seeds
- existing_local_slots_load_without_writing

## editor/replay/viewer.rs
[Source](../../game/src/editor/replay/viewer.rs)

- town_container_camera_excludes_character_and_restores_it_on_back

## editor/targets.rs
[Source](../../game/src/editor/targets.rs)

- moved_cart_shaft_and_wagon_can_be_picked_along_with_other_yard_targets
- one_builder_list_includes_placed_and_simulated_objects

## entities/fauna/alarm.rs
[Source](../../game/src/entities/fauna/alarm.rs)

- wounded_game_keeps_mark_and_yields_once_after_reload
- sprint_spares_tame_stock_and_counter_is_local

## entities/fauna/arrivals.rs
[Source](../../game/src/entities/fauna/arrivals.rs)

- dry_edge_only_and_bounded_clock_arrivals

## entities/fauna/art/cat.rs
[Source](../../game/src/entities/fauna/art/cat.rs)

- cat_walk_wraps_and_alternates_paws

## entities/fauna/art/mod.rs
[Source](../../game/src/entities/fauna/art/mod.rs)

- courser_jump_tracks_saddle_and_reaches_before_landing
- collapse_ends_in_saved_pose
- gallop_cadence_and_ground_contact
- hoof_stance_is_planted_and_knee_meets

## entities/fauna/creatures.rs
[Source](../../game/src/entities/fauna/creatures.rs)

- water_wakes_land_animals_and_only_fish_sleep_while_swimming
- registered_animals_inherit_needs_sleep_and_hunt_eligibility
- hare_flees_and_cannot_jump_into_the_pawn
- hare_pair_birth_load_and_old_age_preserve_object_indices

## entities/fauna/life.rs
[Source](../../game/src/entities/fauna/life.rs)

- pair_birth_growth_death_and_reload

## entities/fauna/mod.rs
[Source](../../game/src/entities/fauna/mod.rs)

- indexed_watch_footing_matches_full_probes
- placed_horses_roam_mount_ride_and_reload
- free_horse_trapped_by_market_recovers_and_ignores_blocked_trough
- ride_saved_herd_when_fixture_supplied
- reserve_hunt_and_roundtrip
- herd_rests_for_serious_injuries_but_keeps_going_with_a_cut
- tamed_game_can_survive_the_meadow_without_troughs
- trough_portions_and_night_rest
- goblin_inherits_horse_riding_after_placement_and_reload
- shift_gallop_respects_condition
- carts_follow_down_steps_and_fall_after_the_horse
- cart_team_cannot_climb_a_sheer_wall
- walking_cart_rounds_corners_without_swinging_across_the_road
- build_delete_cart_keeps_remaining_team_and_cargo_together
- bench_train_weight_and_unhitch
- livestock_route_around_fence
- wagon_pair_drives_from_both_horses_and_releases_on_loss
- covered_storage_persists_and_full_wagon_cannot_shrink
- direct_dray_target_and_wheel_resistance
- tether_persists_and_releases_when_post_removed
- cat_stays_dry_walks_and_finds_one_feather_across_reload
- hare_hops_swims_and_returns_to_dry_ground
- animals_swim_jump_land_and_respect_cliffs
- raised_bank_uses_waterline_for_route_and_takeoff
- swimmer_finishes_bank_jump_before_resting
- saddle_jump_lands_and_cannot_double_jump
- trains_ford_and_recover_on_the_far_bank
- riding_crosses_water_without_a_cart
- residents_walk_avoid_water_save_and_block
- starter_stock_cannot_spawn_on_a_placed_snake

## entities/fauna/pasture.rs
[Source](../../game/src/entities/fauna/pasture.rs)

- brush_extends_pasture_and_cycle_skips_stockpiles
- pasture_walk_save_resize_and_delete

## entities/fauna/pens.rs
[Source](../../game/src/entities/fauna/pens.rs)

- poultry_cross_gate_and_detect_breach

## entities/fauna/predators.rs
[Source](../../game/src/entities/fauna/predators.rs)

- predator_contacts_follow_position_orientation_and_height

## entities/fauna/traits.rs
[Source](../../game/src/entities/fauna/traits.rs)

- all_registered_animals_keep_personality_after_reload
- clock_and_people_preferences_change_behavior

## entities/player/art/fishing_pose.rs
[Source](../../game/src/entities/player/art/fishing_pose.rs)

- casting_line_stays_attached_to_palm_tip_and_float
- grip_follows_mouse_and_tip_flexes_back_toward_line
- catch_arcs_from_water_into_both_hands
- heavier_catch_widens_grip_and_sits_below_face
- released_catch_leaves_palms_continuously_and_hits_water

## entities/player/art/goblin.rs
[Source](../../game/src/entities/player/art/goblin.rs)

- goblin_walk_wraps_and_alternates_legs
- goblin_staff_strike_thrusts_then_returns
- goblin_profile_keeps_attachments_and_closes_both_loops

## entities/player/mod.rs
[Source](../../game/src/entities/player/mod.rs)

- guard_covers_the_front_and_preserves_rear_damage
- delivery_walks_to_picked_chest_and_never_drops_rejected_items
- delivery_picks_cart_and_replans_when_it_moves
- delivery_straight_three_tile_boundary
- world_drop_walks_into_range_before_taking_the_item
- blocked_jump_ignores_cursor_while_airborne
- cursor_facing_uses_torso_height_and_ignores_the_dead_zone
- takeover_centers_smoothly_from_the_build_camera
- health_panel_allows_walking_and_hard_landings_break_shins
- walking_crosses_corpses_but_stops_at_living_actors
- bow_draw_slows_walking_and_suppresses_sprint_until_release
- moving_melee_tracks_until_contact_then_keeps_the_strike_direction
- backpedaling_reverses_the_current_stride_without_resetting_it
- walking_tracks_cursor_independently_of_travel_without_guard
- walking_bow_tracks_cursor_without_redirecting_travel
- guard_interrupts_sprint_and_keeps_cursor_facing_after_release
- sprinting_does_not_face_the_cursor
- looking_while_running_faces_the_cursor
- walking_keeps_the_walk_cycle_until_sprint
- takeover_keeps_live_position_and_allows_walking_out_of_a_prop
- offset_lamp_allows_movement_and_shots_at_saved_position
- shots_use_one_arrow_and_preserve_full_draw_height
- roofs_follow_camera_occlusion_and_indoors
- walk_through_open_wall_and_stop_at_balcony_rail
- window_controls_and_arrow_barriers_work_on_both_sides
- vault_menu_checks_landing_and_crosses_both_ways
- wildlife_tracks_facing_and_stays_hidden_after_capture
- arena_turns_use_editor_sight_and_occlusion
- sight_respects_doors_windows_and_facing
- tower_windows_show_room_but_hide_ground_beyond
- distant_window_passes_sight_without_peeling_facade
- extended_sight_tracks_species_training_and_effects
- rotated_window_reveals_only_visible_house_and_upper_floor
- gate_opens_only_the_center_and_closes_from_either_side
- automatic_door_blocks_until_used
- walking_respects_live_cart_wagon_and_trough_bounds
- arena_foliage_slows_without_supporting_or_blocking_feet
- canopy_is_passable_but_round_trunk_stops_walkers
- wade_swim_and_climb_onto_bank
- box_jump_lands_holds_and_steps_off
- jump_has_rise_fall_and_landing
- straight_bank_seams_do_not_deflect_or_snag_the_player
- banks_keep_body_clear_in_pits_and_around_corners
- jump_from_bank_edge_clears_one_unit_but_stops_at_taller_cliffs
- plant_apple_grow_pick_and_regrow
- berry_planting_scrolled_choice_cost_cancel_water_and_collision
- bush_search_tap_progress_cancel_and_finish
- room_props_block_their_new_position_after_rotation_and_reload
- cooking_fixtures_keep_rotated_collision_after_relocation_and_reload
- scenery_in_a_pit_supports_feet_without_blocking_the_air_above
- jump_across_or_into_one_tile_hole_and_back_out
- exterior_door_steps_follow_edits_and_support_walking
- mining_stair_keys_change_floor_and_walker_stops_at_rock
- walk_two_height_steps_and_jump_three
- terrain_stairs_walk_from_surface_to_cut_and_back
- fitted_access_walks_or_climbs_to_the_selected_storey
- walking_into_stairs_climbs_in_both_directions
- shore_fishing_requires_a_live_bite_and_keeps_the_selected_fish
- catch_each_swimmer_with_e_and_prevent_repeat_catches_after_reload
- river_cursor_e_collects_while_swimming_and_from_shore
- crate_cursor_requests_storage_for_the_aimed_crate
- arena_chest_prefers_aim_then_nearest_reachable_storage
- bed_cursor_fast_forwards_across_midnight_and_e_wakes_without_target
- side_entry_into_stairwell_falls_to_lower_floor
- stairs_require_clear_upper_landing
- goblin_is_a_saved_controllable_settler
- sticks_are_weak_blunt_melee_weapons
- arena_punches_are_short_blunt_attacks
- staff_reach_beats_sword_and_favorites_hold_id_48
- people_keep_card_and_control_after_reload

## entities/player/species.rs
[Source](../../game/src/entities/player/species.rs)

- npc_profiles_cover_model_gear_riding_and_legacy_saves

## entities/wildlife/art/animal_fall.rs
[Source](../../game/src/entities/wildlife/art/animal_fall.rs)

- collapse_contact_and_links

## entities/wildlife/art/brush_fall.rs
[Source](../../game/src/entities/wildlife/art/brush_fall.rs)

- debris_settles_then_disappears

## entities/wildlife/art/residents.rs
[Source](../../game/src/entities/wildlife/art/residents.rs)

- installed_residents_have_finite_moving_rigs

## entities/wildlife/ecology.rs
[Source](../../game/src/entities/wildlife/ecology.rs)

- forest_preserves_falling_items_and_caches_across_save
- only_loose_seeds_on_open_soil_take_root
- only_finished_scarecrows_deter_nearby_birds

## entities/wildlife/fish/eel.rs
[Source](../../game/src/entities/wildlife/fish/eel.rs)

- eel_swims_three_clips_inside_real_water_and_avoids_dry_maps
- custom_eel_requires_room_and_survives_reload

## entities/wildlife/fish/mod.rs
[Source](../../game/src/entities/wildlife/fish/mod.rs)

- bank_reach_stops_at_first_water_and_accounts_for_body_size
- bait_at_bank_is_reachable_but_bait_across_land_is_not
- surface_life_respects_bridges_spacing_and_population_budget
- nearby_motion_scares_fish_between_bursts
- shoal_uses_connected_water_and_detects_entry

## entities/wildlife/fish/population.rs
[Source](../../game/src/entities/wildlife/fish/population.rs)

- separated_pairs_restock_without_overcrowding
- released_eel_keeps_traits_and_grows_after_reload

## entities/wildlife/fish/profile.rs
[Source](../../game/src/entities/wildlife/fish/profile.rs)

- school_has_distinct_stable_ages_lengths_and_mass
- growth_survives_reload_and_asymptotes_to_adult_size

## entities/wildlife/fish/river/frogs.rs
[Source](../../game/src/entities/wildlife/fish/river/frogs.rs)

- frog_leaves_bank_swims_rides_another_log_and_survives_pickup

## entities/wildlife/fish/river/transport.rs
[Source](../../game/src/entities/wildlife/fish/river/transport.rs)

- fallen_stick_crosses_cells_saves_and_beaches_once

## entities/wildlife/fish/river.rs
[Source](../../game/src/entities/wildlife/fish/river.rs)

- log_reach_includes_both_ends_and_rotates
- river_wood_varies_with_seed_and_avoids_bridges

## entities/wildlife/mod.rs
[Source](../../game/src/entities/wildlife/mod.rs)

- quadruped_leaps_from_deep_water_onto_a_raised_bank
- water_and_bridge_match_footing
- landing_uses_gravity_and_clears_vertical_speed

## items/inventory/mod.rs
[Source](../../game/src/items/inventory/mod.rs)

- double_click_nested_bag_moves_between_panes_and_returns_to_page
- town_bag_button_moves_to_pockets_and_back
- town_input_distinguishes_shift_click_and_dragging_outside
- wood_moves_merges_drops_and_splits_without_loss
- nearby_click_takes_one_then_shift_takes_the_remainder
- hotbar_deposit_moves_only_the_visible_item_and_never_merges_weapons
- empty_crate_accepts_worn_equipment_and_keeps_each_piece_distinct
- full_bag_or_overflow_does_not_consume_crate_contents
- quick_transfer_respects_selection_and_distance
- dragging_onto_held_pocket_stows_and_swaps_the_visible_items
- equipped_items_never_duplicate_in_backpack
- dropped_armor_cannot_be_toggled_back_on
- alternate_chest_clothes_keep_identity_condition_and_slot_across_saves
- pickup_merges_recovered_ammo
- held_sticks_keep_their_stack_until_the_last_one_is_used
- items_in_backpack_can_equip_to_empty_hand
- worn_loot_keeps_individual_condition
- drag_hover_preserves_original_cell_across_tabs
- held_item_reserves_its_number_until_stowed
- same_species_catches_keep_separate_profiles_when_swapped

## items/inventory/preview.rs
[Source](../../game/src/items/inventory/preview.rs)

- preview_honors_shift_weight_socket_and_case_rules

## ui/hud/inventory_panel.rs
[Source](../../game/src/ui/hud/inventory_panel.rs)

- wants_follow_lowest_unmet_needs

## ui/hud/tests.rs
[Source](../../game/src/ui/hud/tests.rs)

- hotbar_shows_hand_without_duplicating_or_hiding_pocket_items
- bag_tabs_and_worn_items_use_model_tiles
- container_zoom_starts_at_each_worn_icon_and_fills_the_same_sheet
- fitted_pack_loop_labels_follow_equipment
- focused_panels_never_reserve_a_hidden_loot_column
- switching_bags_keeps_pockets_and_hides_nearby
- nested_pack_grid_replaces_pockets_and_shows_both_sets_of_loops
- bag_page_draws_and_targets_the_same_item
- nearby_container_tree_keeps_slots_and_reveals_hover_text
- drag_tint_tracks_the_hovered_cell_and_clears_on_release
- all_portable_items_share_inventory_and_recipe_art
- town_sheet_keeps_tabs_inside_viewport_and_exclusive

## ui/interface/icons.rs
[Source](../../game/src/ui/interface/icons.rs)

- painted_items_have_unique_padded_tiles

## ui/interface/labels.rs
[Source](../../game/src/ui/interface/labels.rs)

- overhead_identifies_named_villagers_and_excludes_self
- overhead_shows_every_visible_creature_once_without_a_cursor
- hover_matches_live_fauna_order
- labels_stack_and_stay_on_screen
- labels_include_stack_counts

## ui/interface/mod.rs
[Source](../../game/src/ui/interface/mod.rs)

- bed_panel_is_independent_of_editor_visibility
- selecting_a_bed_exposes_the_entire_resident_roster
- recovery_tracks_swing_until_ready
- build_tab_tracks_variant_family_across_catalog_changes
- cycle_follows_web_presets_and_pauses_with_motion

## ui/interface/workspace.rs
[Source](../../game/src/ui/interface/workspace.rs)

- restart_preserves_legacy_docks_hidden_panels_and_collapse
- hide_restore_preserves_build_selection
- panel_bounds_and_asset_columns
- global_search_uses_display_name_and_filter

## ui/menu/mod.rs
[Source](../../game/src/ui/menu/mod.rs)

- town_bindings_reject_conflicts
- camera_settings_preserve_old_key_files_and_validate_speed

## ui/settlement_ui/catalog.rs
[Source](../../game/src/ui/settlement_ui/catalog.rs)

- build_shelves_include_live_construction_tools
- admin_shelf_uses_real_pickups_and_leaves_stock_unspent
- build_hover_matches_material_charges

## ui/settlement_ui/filters.rs
[Source](../../game/src/ui/settlement_ui/filters.rs)

- crate_uses_stockpile_buttons_and_retains_disabled_contents_after_reload
- contents_rows_cover_mixed_items_and_clamp_after_hauling

## ui/settlement_ui/inspection.rs
[Source](../../game/src/ui/settlement_ui/inspection.rs)

- every_portable_catalog_item_opens_its_own_panel

## ui/settlement_ui/management.rs
[Source](../../game/src/ui/settlement_ui/management.rs)

- wildlife_shows_stats_and_hare_order
- animal_rows_use_current_positions_and_ignore_missing_targets
- work_shows_crafting_fishing_and_mining_as_separate_priorities

## ui/settlement_ui/mod.rs
[Source](../../game/src/ui/settlement_ui/mod.rs)

- mining_layer_buttons_step_without_existing_tunnels

## ui/settlement_ui/pawns/creature.rs
[Source](../../game/src/ui/settlement_ui/pawns/creature.rs)

- selected_death_survives_herd_compaction_and_carcass_reload
- living_selection_shows_only_supported_tabs_and_dog_orders

## ui/settlement_ui/pawns/gear/horse.rs
[Source](../../game/src/ui/settlement_ui/pawns/gear/horse.rs)

- loaded_pack_survives_horse_reload_and_drops_once

## ui/settlement_ui/pawns/gear/ops.rs
[Source](../../game/src/ui/settlement_ui/pawns/gear/ops.rs)

- equip_and_remove_rod_across_worn_bag_and_save
- split_drop_and_reject_stale_stack
- worn_pack_drop_keeps_its_contents_and_invalid_equip_is_atomic

## ui/settlement_ui/pawns/gear.rs
[Source](../../game/src/ui/settlement_ui/pawns/gear.rs)

- pawn_grid_swaps_and_gaps_survive_reload_without_moving_pack_contents
- inspecting_gear_preserves_ownership_and_lists_a_pawn_inventory

## ui/settlement_ui/pawns.rs
[Source](../../game/src/ui/settlement_ui/pawns.rs)

- selection_opens_log_without_overriding_manual_tabs_or_collapse
- portrait_has_a_target_for_every_joint

## ui/settlement_ui/stocktree.rs
[Source](../../game/src/ui/settlement_ui/stocktree.rs)

- inventory_ignores_field_drops_and_counts_stored_items_once
- stockpiled_carcass_feeds_grinder_once
- spinner_storage_keeps_string_until_cloth_is_ordered

## visuals/animation/mod.rs
[Source](../../game/src/visuals/animation/mod.rs)

- crawl_plants_alternate_hands_and_dies_prone
- undead_stance_and_landing

## visuals/animation/stride.rs
[Source](../../game/src/visuals/animation/stride.rs)

- articulated_contact_recovery_and_reset
- actual_body_and_armor_drive_all_segments

## visuals/art/mod.rs
[Source](../../game/src/visuals/art/mod.rs)

- meadow_variants_load_with_named_swatches
- dunecoil_piece_transforms_roundtrip
- town_undead_preserve_shading_and_only_eyes_glow
- corpse_pools_track_bodies_and_survive_drop_expiration
- town_blood_pools_on_raised_ground_and_merges
- medical_pickup_models_cover_every_new_item

## world/buildings.rs
[Source](../../game/src/world/buildings.rs)

- entry_treads_rotate_with_shifted_doors_and_stop_at_land
- curved_cells_replace_two_edges_and_one_slab_at_all_rotations
- both_loose_edges_find_same_owner_without_crossing_storeys
- courtyard_and_corner_cut_have_one_wall_per_exposed_edge
- roof_fills_only_uncovered_lower_cells
- shut_casement_uses_glazing_and_room_state
- fixture_belongs_to_one_building_floor_and_face
- automatic_omits_manual_fixtures_and_closed_edges
- automatic_shared_passage_has_one_owner_and_respects_opposite_wall
- shared_opening_respects_last_edit_from_either_room
- terrace_rails_stop_at_other_roofs_upstairs_rooms_and_stairs
- gables_follow_finish_and_local_wall_paint_on_both_axes
- roof_paint_preserves_ridges_and_wall_finishes_are_per_face
- tile_overrides_use_relative_positions_and_distinct_wall_faces
- color_and_finish_are_independent
- partial_roofs_and_stairwells_partition_without_overlap

## world/fire.rs
[Source](../../game/src/world/fire.rs)

- flame_tracks_light_and_sparks_rise_inside_each_hearth
- medical_emergency_wall_blocks_warmth
- medical_emergency_water_douses_hearth_and_it_requires_dryness_to_relight
- medical_emergency_exposed_fire_and_worn_clothing_accumulate_rain
- medical_emergency_rain_and_shallow_flood_wet_pawns_and_reach_health_exposure
- double_height_room_carries_heat_into_upper_air
- upstairs_heat_requires_a_real_stair_connection

## world/fog.rs
[Source](../../game/src/world/fog.rs)

- settlement_shared_sight_tracks_movement_and_remembers_only_explored_tiles
- torch_sight_tracks_rain_shelter_reload_and_pickup

## world/land/birds/foraging.rs
[Source](../../game/src/world/land/birds/foraging.rs)

- berry_foraging_consumes_ripe_crop_and_releases_one_seed

## world/land/birds/nesting.rs
[Source](../../game/src/world/land/birds/nesting.rs)

- nest_requires_returns_survives_reload_and_hatches_once

## world/land/birds.rs
[Source](../../game/src/world/land/birds.rs)

- save_keeps_flight_and_never_reseeds_hunted_birds
- birds_enter_from_outside_while_flock_is_alive

## world/land/fence.rs
[Source](../../game/src/world/land/fence.rs)

- fence_corners_share_post_and_stop_at_edges

## world/land/outline.rs
[Source](../../game/src/world/land/outline.rs)

- only_hovered_unreachable_targets_are_red
- mask_keeps_interior_clear

## world/land.rs
[Source](../../game/src/world/land.rs)

- berry_clusters_grow_in_place_and_preview_matches_pickup
- a_flat_patch_batches_but_painted_steps_keep_their_footprints
- mined_bank_mesh_keeps_the_roof_and_separate_voids
- zoom_cutaway_opens_nearby_caves_but_keeps_water_visible
- floor_lock_opens_cave_at_selected_depth_without_cutting_distant_land
- water_and_dry_land_have_one_shared_bank_across_a_patch_boundary
- tree_fade_follows_camera_and_clears_above_crown
- brushing_sweeps_outward_without_moving_boots_or_occupied_arm
- stock_motion_supports_goods_between_both_hands
- bush_search_reaches_with_both_hands_then_recovers
- side_vault_plants_gloves_and_sweeps_both_boots_laterally
- idle_bow_string_faces_up_for_every_heading
- sleeper_faces_up_with_head_at_pillow
- run_has_contact_and_flight_without_clipping
- movement_preview
- guard_raises_hands_and_keeps_feet_on_the_walk_cycle
- melee_reaches_forward_and_returns_to_guard
- staff_thrusts_forward_then_sweeps_and_recovers
- sneak_stays_low_and_has_support
- support_boot_stays_planted
- looking_sideways_steps_across_instead_of_forward
- meal_reaches_mouth_then_hand_returns

## world/light.rs
[Source](../../game/src/world/light.rs)

- both_gate_leaves_clear_the_opening
- door_progress_survives_rebuilt_leaf_and_releases_after_crossing
- open_door_clears_center_and_keeps_its_hinge_fixed
- both_orbits_cast_longer_opposing_shadows_near_the_horizon

## world/map.rs
[Source](../../game/src/world/map.rs)

- furnished_rooms_resize_without_removing_user_props
- support_visibility_round_trips_and_defaults_to_visible

## world/maps.rs
[Source](../../game/src/world/maps.rs)

- clearing_starts_with_three_villagers_and_work_targets
- draft_matches_preview
- settlement_terrain_survives_reset_with_dry_founders

## world/rooms.rs
[Source](../../game/src/world/rooms.rs)

- combined_rooms_follow_doors_and_removal
- chosen_room_survives_reload_and_rechecks_furniture
- stacked_rooms_need_a_clear_landing_and_count_their_own_beds
- double_height_reserves_air_after_reload_and_rejects_existing_floors
- heat_stays_on_its_storey

## world/smoke.rs
[Source](../../game/src/world/smoke.rs)

- stoves_route_to_top_and_migrate_once

## world/weather.rs
[Source](../../game/src/world/weather.rs)

- freezing_precipitation_is_mixed
- rotating_weather_only_changes_future_motion
