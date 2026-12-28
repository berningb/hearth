use super::*;

fn update_terrain_peel(t: &mut Town, e: &Edit) {
    let at = e.focus.xz().floor().as_ivec2();
    t.terrain_peel = if e.player
            .as_ref()
            .is_some_and(|p| p.fishing_pose().is_some())
        || t.mine_view_origin.is_some()
    {
        None
    } else if let Some(floor) = t.map.view_floor {
        Some(town_land::TerrainPeel::for_floor(at, floor, t.terrain_peel))
    } else if e.auto {
        town_land::TerrainPeel::for_camera(&t.map, at, e.zoom, t.terrain_peel)
    } else {
        None
    };
}

fn update_camera(e: &Edit, yaw: f32, tr: &mut Transform, projection: &mut Projection) {
    let dir = Quat::from_rotation_y(yaw) * vec3(0., e.pitch.sin(), e.pitch.cos());
    *tr = Transform::from_translation(e.focus + dir * e.zoom.max(180.)).looking_to(-dir, Vec3::Y);
    if let Projection::Orthographic(p) = projection {
        p.scaling_mode = bevy::render::camera::ScalingMode::FixedVertical {
            viewport_height: e.zoom,
        };
    }
}
fn track_room_pointer(t: &mut Town, ray: Option<Ray3d>) {
    if !t.track_rooms {
        t.cursor_cell=None;
        t.room_hover=None;
    } else if let Some(pointer) = ray {
        // Picking already applies the camera cut, diagonal frame and missing tiles.
        // Keep a room-local tile for inspection and a world tile for heat samples.
        if let Some((i, hit)) = pick(t, pointer, true) {
            let room = &t.map.objects[i];
            let local = tile_at(room, hit);
            let world = t.map.frame(room).transform_point(
                vec3(local.x as f32 + 0.5, 0., local.y as f32 + 0.5));
            t.room_hover = Some((local, room.level));
            t.cursor_cell = Some(world.xz().floor().as_ivec2());
        } else {
            let cell = ground(&t.map, pointer);
            t.room_hover = None;
            t.cursor_cell = t.map.inside(cell).then_some(cell);
        }
    } else if !t.over_ui && !t.zone_ui {
        t.room_hover = None;
        t.cursor_cell = None;
    }
}

pub(super) fn controls(
    library: Res<town_ui::Library>,
    mut town: ResMut<Town>,
    mut edit: ResMut<Edit>,
    mut menu: ResMut<menu::Menu>,
    replay: Res<crate::replay_playback::State>,
    time: Res<Time>,
    win: Single<&Window>,
    mut cam: Single<
        (&Camera, &GlobalTransform, &mut Transform, &mut Projection),
        (
            With<Camera3d>,
            Without<viewer::PortraitCamera>,
            Without<crate::town_icons::Studio>,
        ),
    >,
    key: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    wheel: Res<AccumulatedMouseScroll>,
    mut grid: Gizmos,
    picker: hit::HitTest,
    globals: Query<&GlobalTransform>,
    mut lines: Gizmos<SelectionLines>,
) {
    use KeyCode::*;
    let (t, e) = (&mut *town, &mut *edit);
    e.ghost = None;
    e.sync_herd(&mut t.map.colony.fauna);
    sync_drop_selection(t,e);
    e.world_selection
        .retain(|id| !matches!(id, targets::Target::Catch(key, _) if t.map.caught.contains(key)));
    if e.watch {
        move_editor_camera(t, e, &win, &key, &mouse, &motion, &wheel, &time,
            key.pressed(ShiftLeft), false, false, false);
        let (camera, global, tr, projection) = &mut *cam;
        update_camera(e, t.yaw, tr, projection);
        building::update(t, e, tr.rotation, win.height(), &mut lines);
        let cursor = win.cursor_position().filter(|_| win.focused && !t.zone_ui && !t.over_ui);
        let ray = cursor.and_then(|p| camera.viewport_to_world(global, p).ok());
        track_room_pointer(t, ray);
        let gold = Color::srgb(1., 0.81, 0.13);
        highlight_world(t, &picker, &mut lines, &e.world_selection, gold);
        draw_selection(t, e, &mut lines, false, gold);
        let alt = key.any_pressed([AltLeft, AltRight]);
        if mouse.just_pressed(MouseButton::Left) && cursor.is_some() {
            command(t, e, "Deselect");
        }
        inspect_pointer(t, e, &win, camera, global, tr, &mouse, &picker, &mut lines, cursor, ray, alt);
        e.selection_origin = None;
        return;
    }
    if t.game_only {
        building::update(
            t,
            e,
            cam.2.rotation,
            win.height(),
            &mut lines,
        );
    }
    t.mine_hover = None;
    let left = MouseButton::Left;
    let building_release =
        if !mouse.pressed(left) || mouse.just_pressed(left) || key.just_pressed(Escape) {
            e.building_placement
                .take()
                .filter(|_| mouse.just_released(left) && !key.just_pressed(Escape))
        } else {
            None
        };
    if key.just_pressed(Escape) {
        e.library_drag = false;
    }
    if library.moving_panel {
        return;
    }
    if key.just_pressed(Escape) && e.selection_origin.take().is_some() {
        t.selected = None;
        e.multi.clear();
        e.world_selection.clear();
        return;
    }
    if key.just_pressed(Escape)
        && let Some(d) = e.drag.take()
    {
        if t.map != d.before {
            t.map = d.before;
            changed(t, e);
        }
        t.selected = d.indices.first().copied();
        if let Some((_, _, k, span)) = e.wall
            && let Some(i) = t.selected
        {
            let anchor = if d.edge == Some(k) {
                d.anchor
            } else {
                side_anchor(&t.map.objects[i], k)
            };
            e.wall = Some((i, anchor, k, span));
        }
        t.cut = d.initial_cut;
        e.multi.clear();
        e.world_selection.clear();
        e.section = None;
        return;
    }
    if library.maps_open
        || library.weather_open
        || library.help_open
        || library.layers_open
        || library.panels_open
    {
        return;
    }
    let shift = key.any_pressed([ShiftLeft, ShiftRight]);
    let alt = key.any_pressed([AltLeft, AltRight]);
    let ctrl = key.any_pressed([ControlLeft, ControlRight]);
    let can_deconstruct = t.game_only
        && win.focused
        && !t.over_ui
        && !t.zone_ui
        && !t.items_open
        && !t.map.colony.open
        && !shift
        && !alt
        && !ctrl;
    let at = time.elapsed_secs();
    let mut action = t.command.take();
    let middle = mouse.pressed(MouseButton::Middle);
    if t.map.colony.storage.open || t.items_open && e.player.is_none() {
        return;
    }
    let inspector_control = action.as_deref() == Some("Control");
    if inspector_control
        && !t.selected.is_some_and(|idx| {
            t.map.objects.get(idx).is_some_and(|o| o.kind == "Villager" && !o.dead() && o.resident())
        })
    {
        return;
    }
    let toggle = key.just_pressed(KeyK) || inspector_control;
    if (t.editor_only || e.watch) && toggle {
        return;
    }
    if e.player.is_some() && toggle {
        town_player::leave(t, e);
        return;
    }
    // Replays also allow direct control after the scripted walkthrough.
    if toggle && !t.game_only && *replay != crate::replay_playback::State::Exploring {
        if action.as_deref() == Some("Control") {
            action = None;
        }
    } else if toggle && !e.dragging() {
        e.world_selection.clear();
        town_player::enter(t, e);
        action = None;
    }
    if e.player.is_some() {
        if key.just_pressed(KeyZ) && !t.items_open && win.focused {
            t.map.colony.open = !t.map.colony.open;
        }
        let scroll = wheel.delta.y
            / if wheel.unit == bevy::input::mouse::MouseScrollUnit::Pixel {
                48.
            } else {
                1.
            };
        let orbit = middle;
        let delta = if orbit { motion.delta } else { Vec2::ZERO };
        let (camera, global, tr, projection) = &mut *cam;
        let aim = win
            .cursor_position()
            .and_then(|p| camera.viewport_to_world(global, p).ok());
        let deconstruct_key = if [e.bindings.jump, e.bindings.crouch].contains(&KeyX) {
            F8
        } else {
            KeyX
        };
        if can_deconstruct && !orbit && !toggle && key.just_pressed(deconstruct_key) {
            mark_deconstruction(t, e, &picker, aim);
        }
        if let Some(player) = e.player.as_mut() {
            let focused = win.focused && !toggle && !orbit;
            let mine_key = if [e.bindings.jump, e.bindings.crouch].contains(&KeyM) {
                F7
            } else {
                KeyM
            };
            if focused && key.just_pressed(mine_key) {
                player.toggle_mining(t);
            }
            if t.tool == "Plan:Mine"
                && alt
                && scroll != 0.
                && focused
                && !t.over_ui
                && !t.items_open
                && !t.map.colony.open
            {
                use crate::settlement::mining;
                mining::resize(&mut t.map, scroll);
                let size = mining::size_steps(&t.map) as f32 * 0.25;
                player.feedback = Some((format!("Mining size {size:.2} m"), 1.5));
            }
            player.rod_buttons(
                &mouse,
                t.tool != "Plan:Mine" && focused && (!t.over_ui || player.fishing_pose().is_some()),
            );
            player.steer_rod(
                win.cursor_position().filter(|_| win.focused && !orbit),
                win.width(),
            );
        }
        let stride = town_player::walk(
            t,
            e,
            &key,
            time.delta_secs(),
            win.focused && !toggle && !orbit && mouse.pressed(MouseButton::Right),
            delta,
            if alt { 0. } else { scroll },
            aim.filter(|_| !t.over_ui && !orbit && win.focused && !toggle),
            &picker,
        );
        update_terrain_peel(t, e);
        town_player::aim(
            t,
            e,
            &mouse,
            &key,
            aim,
            &picker,
            &globals,
            win.focused && !toggle && !orbit,
            time.delta_secs(),
            &mut lines,
        );
        if let Some(player) = e.player.as_mut() {
            player.advance_stride(stride);
        }
        update_camera(e, t.yaw, tr, projection);
        if t.tool == "Plan:Mine" || t.map.view_floor.is_some() {
            draw_terrain_grid(t, &mut grid);
        }
        return;
    }
    if action.as_deref() == Some("Maps") {
        t.command = action;
        return;
    }
    if action.as_deref() == Some("Menu") {
        menu.open = true;
        e.drag = None;
        e.selection_origin = None;
        e.stroke = None;
        return;
    }
    if !t.editor_only
        && (t.game_only || t.map.plan.enabled)
        && !t.items_open
        && win.focused
        && (key.just_pressed(PageDown) || key.just_pressed(PageUp))
    {
        crate::settlement_ui::change_floor(t, e, key.just_pressed(PageDown));
        return;
    }
    let (handle, palette_drag, action) = editor_command(t, e, &key, &mouse, alt, ctrl, action);
    // Settlement panel clicks must leave the inspected animal selected.
    if t.tool != "Select" || mouse.just_pressed(left) && !t.over_ui && !t.zone_ui {
        e.world_selection.clear();
        e.blueprint = None;
    }
    if t.selected.is_some() || !t.game_only || key.just_pressed(Escape) {
        e.blueprint = None;
    }
    let terrain = matches!(
        t.tool.as_str(),
        "Grow"
            | "Water"
            | "Path"
            | "Grass"
            | "Sand"
            | "Dig"
            | "Raise"
            | "Flatten"
            | "Erase"
            | "Paint"
    );
    move_editor_camera(
        t, e, &win, &key, &mouse, &motion, &wheel, &time, shift, alt, ctrl, terrain,
    );
    let (camera, global, tr, projection) = &mut *cam;
    update_camera(e, t.yaw, tr, projection);
    // Planning and ordinary selection share the editor camera. A right-drag still pans.
    use crate::settlement::{self, Tool};
    let planning = Tool::parse(&t.tool);
    let cursor = win
        .cursor_position()
        .filter(|_| !t.over_ui && !t.zone_ui && win.focused);
    let ray = cursor.and_then(|p| camera.viewport_to_world(global, p).ok())
        .filter(|r| {
            if t.map.fog.layout == 0 { return true; }
            let at = ground(&t.map, *r);
            t.map.fog.known(at) && e.discovered(at)
        });
    track_room_pointer(t, ray);
    t.map.mine_top = None;
    update_terrain_peel(t, e);
    draw_terrain_grid(t, &mut grid);
    if can_deconstruct
        && key.just_pressed(KeyX)
        && !middle
        && !e.dragging()
        && !mouse.pressed(left)
        && !mouse.pressed(MouseButton::Right)
    {
        if e.cancel_selected_blueprint(t) { return; }
        mark_deconstruction(t, e, &picker, ray);
        return;
    }
    if let Some(key) = &e.blueprint {
        if let Some(index) = key.index(t) {
            let site = &t.map.plan.blueprints[index];
            let center = t.map.frame(site).transform_point(site.center().with_y(t.map.base(site) + 0.06));
            lines.circle(Isometry3d::new(center, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                0.52 * site.w.max(site.d) as f32, Color::srgb(1., 0.81, 0.13));
        } else {
            e.blueprint = None;
        }
    }
    let aimed = |t: &Town, ray: Ray3d| {
        if matches!(planning, Some(Tool::Cancel | Tool::Deconstruct))
            && let Some((i, _)) = pick(t, ray, false)
            && crate::construction::terrain_access_piece(&t.map.objects[i])
        {
            return settlement::work::anchor(&t.map, &t.map.objects[i]);
        }
        if t.map.view_floor.is_some() {
            return ground(&t.map, ray).to_array();
        }
        match world_hit(t, Some(&picker), ray, f32::MAX).map(|(_, id)| id) {
            Some(targets::Target::Animal(i))
                if matches!(
                    planning,
                    Some(Tool::Hunt | Tool::Tame | Tool::Slaughter | Tool::Cancel)
                ) =>
            {
                return t.map.colony.fauna.animals[i]
                    .position
                    .xz()
                    .floor()
                    .as_ivec2()
                    .to_array();
            }
            Some(targets::Target::Object(i))
                if matches!(
                    planning,
                    Some(
                        Tool::Hunt
                            | Tool::Tame
                            | Tool::Slaughter
                            | Tool::Cancel
                            | Tool::Deconstruct
                            | Tool::Mine
                            | Tool::CutPlants
                            | Tool::PaintBuilding
                            | Tool::PaintFloor
                            | Tool::RemovePaint
                    )
                ) =>
            {
                return settlement::work::anchor(&t.map, &t.map.objects[i]);
            }
            Some(targets::Target::Drop(i)) => {
                return Vec3::from_array(t.map.drops[i].at)
                    .xz()
                    .floor()
                    .as_ivec2()
                    .to_array();
            }
            Some(targets::Target::Debris(i)) => {
                return t.map.debris[i]
                    .position()
                    .xz()
                    .floor()
                    .as_ivec2()
                    .to_array();
            }
            Some(targets::Target::River(cell, _)) => return cell.to_array(),
            _ => {}
        }
        if let Some((i, _)) = pick(t, ray, false) {
            let o = &t.map.objects[i];
            if crate::town_harvest::tree(o) || crate::town_harvest::bush(&o.kind) {
                return [o.x, o.z];
            }
        }
        ground(&t.map, ray).to_array()
    };
    let right = MouseButton::Right;
    if t.game_only && t.tool == "Plan:Relocate" {
        t.zone_hover = None;
        if mouse.just_pressed(right) || key.just_pressed(Escape) {
            command(t, e, "Deselect");
            return;
        }
        let Some(ray) = ray else { return };
        let gold = Color::srgb_u8(246, 203, 100);
        if let Some(i) = t.selected.filter(|&i| i < t.map.objects.len()) {
            let (to,level,y)=if let Some((room,point))=pick(t,ray,true){
                let room=&t.map.objects[room];
                if t.map.frame(room)!=Transform::IDENTITY {
                    t.notice="Choose an aligned room for relocation".into();
                    return;
                }
                (tile_at(room,point),room.level,t.map.base(room)+0.12)
            }else{
                let to=ground(&t.map,ray);
                if !t.map.inside(to){return;}
                (to,0,t.map.tile(to.x,to.y).height as f32*0.25)
            };
            let o = &t.map.objects[i];
            let (lo, hi) = bounds(&t.map, o, t.cut);
            framed(&mut lines, t.map.frame(o), lo, hi, gold);
            let end = vec3(to.x as f32+o.w as f32*0.5,y+0.09,to.y as f32+o.d as f32*0.5);
            let start=t.map.frame(o).transform_point(o.center().with_y(town_land::placement_y(&t.map,o)+0.3));
            lines.line(start, end, gold);
            lines.cuboid(Transform::from_translation(end).with_scale(vec3(o.w as f32,0.08,o.d as f32)),gold);
            if mouse.just_pressed(left) {
                t.notice = match crate::town_colony::designate_relocate_on_floor(&mut t.map, i, to,level) {
                    Ok(msg) => {
                        e.dirty = true;
                        t.selected = None;
                        msg
                    }
                    Err(msg) => msg,
                };
            }
        } else if let Some((i, _)) = pick(t, ray, false) {
            let o = &t.map.objects[i];
            let (lo, hi) = bounds(&t.map, o, t.cut);
            framed(&mut lines, t.map.frame(o), lo, hi, gold);
            if mouse.just_pressed(left) {
                if !crate::town_colony::can_relocate(&t.map, i) {
                    t.notice = "Choose a movable item on the ground or a floor".into();
                    return;
                }
                if crate::town_colony::relocation_target(&t.map, i).is_some() {
                    t.notice = "Already marked. Use Cancel on either end to stop the move.".into();
                    return;
                }
                t.selected = Some(i);
                t.notice = format!("Move {}  /  Choose destination", o.kind);
            }
        } else if mouse.just_pressed(left) {
            command(t, e, "Deselect");
            t.dock = crate::settlement_ui::Dock::Closed;
        }
        return;
    }
    if let Some(tool) = planning {
        t.order_press = None;
        if mouse.just_pressed(right) || key.just_pressed(Escape) {
            t.tool = "Select".into();
            t.map.mine_top = None;
            t.zone_hover = None;
            t.zone_drag = None;
            t.zone_brush = None;
            t.zone = None;
            t.notice.clear();
            return;
        }
        if tool == Tool::Mine {
            t.zone_hover = None;
            t.zone_drag = None;
            t.zone_brush = None;
            let Some(ray) = ray else { return };
            let block = settlement::mining::pick_view(&t.map, ray, t.terrain_peel);
            let limit = block
                .as_ref()
                .map_or(f32::MAX, |hit| ray.origin.distance(hit.point));
            if t.map.view_floor.is_none()
                && let Some((_, targets::Target::Object(index))) =
                    world_hit(t, Some(&picker), ray, limit)
                && t.map.objects[index].kind == "Rock"
            {
                let at = settlement::work::anchor(&t.map, &t.map.objects[index]);
                t.zone_hover = Some(at);
                if mouse.just_pressed(left) {
                    let order = settlement::Order {
                        at,
                        kind: settlement::Kind::Mine,
                    };
                    e.dirty |= settlement::mining::mark(&mut t.map, order);
                }
            } else if let Some(hit) = block {
                t.mine_hover = Some(hit.order);
                if mouse.just_pressed(left) {
                    if settlement::mining::mark(&mut t.map, hit.order) {
                        e.dirty = true;
                        t.notice = "Block marked".into();
                    } else if !settlement::mining::can_break(&t.map, hit.order) {
                        t.notice = "This block is protected".into();
                    }
                }
            }
            return;
        }
        let point = ray
            .map(|r| ground(&t.map, r))
            .filter(|p| t.map.inside(*p))
            .map(|p| p.to_array());
        let single = if mouse.just_released(left)
            && !matches!(
                tool,
                Tool::Plan
                    | Tool::RemovePlan
                    | Tool::Stockpile
                    | Tool::Pasture
                    | Tool::Growing
                    | Tool::Expand
                    | Tool::Shrink
                    | Tool::Delete
                    | Tool::Select
                    | Tool::Stairs
                    | Tool::Smooth
            ) {
            ray.map(|r| aimed(t, r))
        } else {
            None
        };
        t.zone_hover = point;
        if mouse.just_pressed(left) {
            t.zone_drag = point;
            t.zone_brush = (point.is_some()
                && !shift
                && !t.zone_rect
                && matches!(
                    tool,
                    Tool::Stockpile | Tool::Pasture | Tool::Growing | Tool::Expand | Tool::Shrink
                ))
            .then(settlement::Stroke::default);
        }
        if let Some(brush) = &mut t.zone_brush {
            if let Some(p) = point {
                brush.push(p)
            } else {
                brush.pause()
            }
        }
        if mouse.just_released(left) {
            if let (Some(a), Some(b)) = (t.zone_drag.take(), point) {
                let (a, b) = if a == b
                    && let Some(hit) = single
                {
                    (hit, hit)
                } else {
                    (a, b)
                };
                let inspect = tool == Tool::Select
                    || (a == b
                        && matches!(tool, Tool::Stockpile | Tool::Pasture | Tool::Growing)
                        && t.zone_brush
                            .as_ref()
                            .is_none_or(|brush| brush.cells.len() <= 1)
                        && t.map.plan.area_at(a).is_some());
                if inspect {
                    let zone = t.map.plan.area_at(a).map(|z| z.id);
                    t.inspect_zone(zone);
                    return;
                }
                (t.zone, t.notice) = if let Some(brush) = t.zone_brush.take() {
                    settlement::apply_stroke(&mut t.map, tool, t.zone, a, brush)
                } else if matches!(tool, Tool::Fish | Tool::Cancel) {
                    let pointed = if a == b {
                        // Overlapping swimmers share a tile. Pick the closest visible
                        // fish to the cursor, leaving multi-tile drags as area orders.
                        ray.and_then(|r| {
                            picker
                                .catches
                                .iter()
                                .filter_map(|(fish, tr, v)| {
                                    if !v.get()
                                        || !fish.rod_target()
                                        || t.map.caught.contains(&fish.key)
                                    {
                                        return None;
                                    }
                                    let offset = tr.translation() - r.origin;
                                    let depth = offset.dot(*r.direction);
                                    let miss = (offset - *r.direction * depth).length_squared();
                                    (depth > 0. && miss <= 0.32 * 0.32).then_some((miss, fish.key))
                                })
                                .min_by(|a, b| a.0.total_cmp(&b.0))
                                .map(|(_, key)| key)
                        })
                    } else {
                        None
                    };
                    let swimmers = picker
                        .catches
                        .iter()
                        .filter(|(_, _, v)| v.get())
                        .map(|(&catch, tr, _)| (catch, tr.translation()));
                    settlement::paint_swimmers(&mut t.map, tool, t.zone, a, b, swimmers, pointed)
                } else {
                    settlement::paint(&mut t.map, tool, t.zone, a, b)
                };
                if tool != Tool::Select {
                    e.dirty = true;
                }
            }
        }
        if !mouse.pressed(left) {
            t.zone_drag = None;
            t.zone_brush = None;
        }
        return;
    }
    t.zone_hover = None;
    t.zone_drag = None;
    t.zone_brush = None;
    if t.zone_ui {
        t.order_press = None;
        return;
    }
    if mouse.just_pressed(right) {
        t.order_press = cursor;
    }
    if mouse.just_released(right)
        && let Some(start) = t.order_press.take()
        && cursor.is_some_and(|p| p.distance(start) < 5.)
        && t.tool == "Select"
        && let Some(actor) = t.selected.filter(|&i| {
            t.map.objects.get(i).is_some_and(|o| {
                !o.dead()
                    && (o.person.is_some()
                        || (o.dog_order.is_some() && crate::town_fauna::wildlife::dog(o)))
            })
        })
        && let Some(r) = ray
    {
        if t.map.objects[actor].person.is_none()
            && crate::town_fauna::wildlife::dog(&t.map.objects[actor])
        {
            let at = ground(&t.map, r);
            t.map.objects[actor].dog_order = Some(at.to_array());
            e.dirty = true;
            return;
        }
        let hit = pick(t, r, false);
        let floor = hit.map(|(i, _)| i).filter(|&i| {
            let o = &t.map.objects[i];
            o.kind == "Floor" && o.mine_floor.is_none() && t.map.view_floor.is_none()
        });
        if t.game_only && !t.map.objects[actor].person.as_ref().unwrap().drafted {
            use crate::town_colony::{LooseTarget, context::Target as JobTarget};
            use targets::Target;
            let limit = hit.map_or(f32::MAX, |(i, v)| {
                r.origin
                    .distance(visual_frame(t, &t.map.objects[i]).transform_point(v))
            });
            let live = world_hit(t, Some(&picker), r, limit).and_then(|(_, id)| {
                Some(match id {
                    Target::Drop(i) => JobTarget::Loose(LooseTarget::Drop(i)),
                    Target::Debris(i) => JobTarget::Loose(LooseTarget::Debris(i)),
                    Target::River(cell, _) => JobTarget::Loose(LooseTarget::River(cell)),
                    Target::Trough(i) => JobTarget::Trough(i),
                    Target::Animal(i) => JobTarget::Animal(i),
                    Target::Catch(key, item) => {
                        let (_, world, _) = picker
                            .catches
                            .iter()
                            .find(|(c, _, v)| c.key == key && v.get())?;
                        JobTarget::Fish(crate::town_fish::Catch { key, item }, world.translation())
                    }
                    Target::Object(i) => JobTarget::Object(i),
                    Target::Cart(_) | Target::Fallen => return None,
                })
            });
            let cell = floor
                .map(|i| settlement::work::anchor(&t.map, &t.map.objects[i]))
                .unwrap_or_else(|| ground(&t.map, r).to_array());
            let ground_target = JobTarget::Ground(cell);
            let blueprint = t
                .map
                .plan
                .blueprints
                .iter()
                .filter_map(|site| {
                    let (lo, hi) = bounds(&t.map, site, 99);
                    let ray = local_ray(r, t.map.frame(site));
                    let distance = RayCast3d::new(ray.origin, ray.direction, 4096.)
                        .aabb_intersection_at(&Aabb3d {
                            min: lo.into(),
                            max: hi.into(),
                        })?;
                    (distance < limit)
                        .then_some((distance, JobTarget::Ground(site.pos().to_array())))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, target)| target);
            let marked = t.map.plan.plans.contains(&cell);
            let mine = (!t.map.plan.orders.is_empty())
                .then(|| settlement::mining::pick_view(&t.map, r, t.terrain_peel))
                .flatten()
                .filter(|b| {
                    r.origin.distance(b.point) < limit
                        && t.map.plan.orders.iter().any(|o| {
                            o.at == b.order.at
                                && matches!(
                                    o.kind,
                                    settlement::Kind::Slice(..) | settlement::Kind::Tunnel(_)
                                )
                        })
                })
                .map(|b| JobTarget::Ground(b.order.at));
            let targets = [
                live,
                blueprint,
                marked.then_some(ground_target),
                mine,
                hit.map(|(i, _)| JobTarget::Object(i)),
                Some(ground_target),
            ];
            if let Some(menu) = targets
                .into_iter()
                .flatten()
                .find_map(|target| crate::settlement_ui::WorkMenu::new(t, actor, target, start))
            {
                t.work_menu = Some(menu);
                return;
            }
        }
        if let Some(index) = floor {
            t.notice = crate::town_colony::walk_floor(&mut t.map, actor, index);
            e.dirty = true;
            return;
        }
        let at = aimed(t, r);
        let kind = if t.map.view_floor.is_some() {
            None
        } else {
            settlement::target(&t.map, at)
        };
        t.notice = crate::town_colony::direct(&mut t.map, actor, at, kind);
        e.dirty = true;
        return;
    }
    let gold = Color::srgb(1., 0.81, 0.13);
    let editing_outline =
        alt || mouse.pressed(left) && e.drag.as_ref().is_some_and(|d| d.edge.is_some());
    if e.selection_origin.is_none() {
        highlight_world(t, &picker, &mut lines, &e.world_selection, gold);
        draw_selection(t, e, &mut lines, editing_outline, gold);
    }
    if inspect_pointer(t, e, &win, camera, global, tr, &mouse, &picker, &mut lines, cursor, ray, alt) { return; }
    if mouse.just_pressed(left) {
        e.library_drag = palette_drag
            && action.as_deref() == Some(&t.tool)
            && !matches!(t.tool.as_str(), "Select" | "Pan" | "Orbit");
    }
    let armed = e.library_drag;
    if !mouse.pressed(left) {
        e.library_drag = false;
    }
    if let Some(origin) = e.selection_origin {
        if let Some(cursor) = win.cursor_position()
            && (mouse.pressed(left) || mouse.just_released(left))
        {
            let rect = Rect::from_corners(origin, cursor);
            if begin_selection_box(t, e, rect) {
                let a = rect.min;
                let b = rect.max;
                let corners = [a, vec2(b.x, a.y), b, vec2(a.x, b.y), a];
                lines.linestrip(
                    corners.into_iter().filter_map(|point| {
                        camera
                            .viewport_to_world(global, point)
                            .ok()
                            .map(|ray| ray.get_point(5.))
                    }),
                    gold,
                );
                let overlaps = |frame: Transform, lo: Vec3, hi: Vec3| {
                    let project = |v| {
                        camera
                            .world_to_viewport(global, frame.transform_point(v))
                            .ok()
                    };
                    let center = (lo + hi) * 0.5;
                    let c = project(center)?;
                    let half = (hi - lo) * 0.5;
                    let axes = [
                        project(center + Vec3::X * half.x)? - c,
                        project(center + Vec3::Y * half.y)? - c,
                        project(center + Vec3::Z * half.z)? - c,
                    ];
                    box_intersects(rect, c, axes).then_some(())
                };
                let mut seen = std::collections::HashSet::new();
                targets::visit(t, Some(&picker), |id, frame, lo, hi| {
                    if !seen.contains(&id) && overlaps(frame, lo, hi).is_some() {
                        seen.insert(id);
                        match id {
                            targets::Target::Object(i) => e.multi.push(i),
                            _ => e.world_selection.push(id),
                        }
                    }
                });
                t.selected = e.multi.first().copied();
            }
            highlight_world(t, &picker, &mut lines, &e.world_selection, gold);
            draw_selection(t, e, &mut lines, editing_outline, gold);
        }
        if !mouse.pressed(left) || mouse.just_released(left) {
            e.selection_origin = None;
        }
        return;
    }
    finish_pointer_drag(t, e, &win, camera, global, &mouse, alt);
    if t.over_ui && e.drag.is_none() && handle.is_none()
        || matches!(t.tool.as_str(), "Pan" | "Orbit")
    {
        return;
    }
    let Some(ray) = win
        .cursor_position()
        .and_then(|p| camera.viewport_to_world(global, p).ok())
    else {
        return;
    };
    let p = ground(&t.map, ray);
    if !e.discovered(p) || !t.map.fog.known(p) { return; }
    if let Some(k) = handle
        && e.drag.is_none()
        && let Some(i) = t.selected
        && mouse.pressed(left)
    {
        let o = &t.map.objects[i];
        if k == 4 && !home(o) {
            return;
        }
        let height = side_handle(&t.map, o, k % 4).y;
        let start = plane(local_ray(ray, t.map.frame(o)), height)
            .xz()
            .floor()
            .as_ivec2();
        e.multi.clear();
        e.corner = None;
        e.section = None;
        if k != 4 {
            e.wall = None;
        }
        e.drag = Some(Drag {
            cursor_y: win.cursor_position().unwrap().y,
            initial_cut: t.cut,
            steps: 0,
            anchor: side_anchor(o, k % 4),
            span: 128,
            grab: start.as_vec2(),
            start,
            before: t.map.clone(),
            indices: vec![i],
            edge: Some(if k == 4 { 6 } else { k }),
            height,
            copy: false,
        });
        return;
    }
    if t.map.view_floor.is_none()
        && handle_building_tools(t, e, ray, p, &mouse, &mut lines, armed, shift, alt, gold)
    {
        return;
    }
    let mut hit = pick(t, ray, false);
    let mut support = None;
    if t.tool == "Select" || !alt && t.tool == "Erase" {
        if e.fixture_rev != t.revision {
            e.fixtures = town_buildings::automatic(&t.map);
            e.supports = town_buildings::support_bounds(&t.map);
            e.fixture_rev = t.revision;
        }
        let fixture = auto_hit(t, e, ray, hit);
        {
            let limit = fixture
                .as_ref()
                .map(|(f, v)| (f, *v))
                .or_else(|| hit.map(|(i, v)| (&t.map.objects[i], v)))
                .map_or(f32::MAX, |(o, v)| {
                    ray.origin.distance(visual_frame(t, o).transform_point(v))
                });
            let target = world_hit(t, Some(&picker), ray, limit);
            support = support_hit(t, e, ray, target.map_or(limit, |v| v.0));
            if support.is_none()
                && let Some((_, id)) = target
            {
                highlight_world(t, &picker, &mut lines, &[id], gold);
                if mouse.just_pressed(left) || armed && mouse.just_released(left) {
                    select_world(t, e, id);
                    if t.tool == "Erase" {
                        command(t, e, "Delete");
                        e.stroke = None;
                    }
                }
                return;
            }
        }
        if let Some((i, lo, hi)) = support {
            framed(&mut lines, t.map.frame(&t.map.objects[i]), lo, hi, gold);
            if !mouse.just_pressed(left) {
                return;
            }
            if t.tool == "Erase" {
                select_support(t, e, (i, lo, hi));
                command(t, e, "Delete");
                e.stroke = None;
                return;
            }
            hit = Some((i, (lo + hi) * 0.5));
            if e.building_click.as_ref().is_some_and(|last| last.whole) {
                e.building_click = None;
            }
        } else if let Some((f, v)) = fixture {
            let (a, b) = bounds(&t.map, &f, t.cut);
            framed(&mut lines, t.map.frame(&f), a, b, gold);
            if !mouse.just_pressed(left) {
                return;
            }
            let i = t.map.objects.len();
            t.map.objects.push(f);
            e.fixture_rev = 0;
            hit = Some((i, v));
        }
    }
    if t.tool == "Select" {
        select_at_pointer(
            t, e, ray, p, &win, &mouse, &mut lines, shift, alt, ctrl, gold, at, hit, support,
        );
        return;
    }
    let press = mouse.just_pressed(left) || armed && mouse.just_released(left);
    if t.tool == "Paint" {
        if press {
            e.last_paint = None;
            e.stroke = None;
        }
        let sampling = mouse.just_pressed(MouseButton::Middle);
        if let Some(target) = paint::target(t, p, hit, shift, sampling) {
            target.preview(t, &mut lines, gold);
            if sampling {
                target.sample(t);
            } else if (press || (!armed && mouse.pressed(left) && e.stroke.is_some()))
                && e.last_paint.as_ref() != Some(&target)
            {
                if e.last_paint.is_none() {
                    checkpoint(e, t.map.clone());
                }
                target.apply(t);
                e.last_paint = Some(target);
                changed(t, e);
            }
        }
        if press {
            e.stroke = Some(p);
        }
        return;
    }
    if terrain {
        if press {
            e.sculpted.clear();
            e.sculpt_ray = None;
        }
        // Digging can expose a different column under a stationary cursor.
        // Only re-target a held sculpt stroke when the pointer or camera moves.
        let p = if !press && mouse.pressed(left) && sculpt_step(t, shift).is_some() {
            held_sculpt_cell(e.sculpt_ray, e.stroke, ray, p)
        } else {
            p
        };
        e.sculpt_ray = Some(ray);
        let footprint = brush_cells(&t.map, p, t.brush);
        let targets = sculpt_step(t, shift).map(|step| terrain_targets(&t.map, &footprint, step));
        for (i, &q) in footprint.iter().enumerate() {
            let tile = t.map.tile(q.x, q.y);
            let lo = vec3(q.x as f32, tile.height as f32 * 0.25 + 0.04, q.y as f32);
            let (color, target) = match &targets {
                Some(entries) => match entries[i] {
                    None => (Color::srgb(1., 0.22, 0.15), None),
                    Some(_) if mouse.pressed(left) && !armed && e.sculpted.contains(&q) => {
                        (gold, None)
                    }
                    Some(n) => (gold, Some(n)),
                },
                None => (
                    match t.tool.as_str() {
                        "Water" => Color::srgb(0.19, 0.8, 1.),
                        "Grass" => Color::srgb(0.53, 0.95, 0.23),
                        "Erase" => Color::srgb(1., 0.31, 0.2),
                        _ => gold,
                    },
                    None,
                ),
            };
            // Keep the dig cue on the visible face. Selection lines draw
            // through terrain, so an underground box looks like another tile.
            outline(&mut lines, lo, lo + vec3(1., 0.01, 1.), color);
            if let Some(n) = target {
                if n > tile.bed() {
                    let dest = lo.with_y(n as f32 * 0.25 + 0.04);
                    let tint = Color::srgb(0.44, 1., 0.42);
                    outline(&mut lines, dest, dest + vec3(1., 0.01, 1.), tint);
                    lines.line(lo, dest, tint);
                } else if n < tile.bed() {
                    let tint = Color::srgb(0.35, 0.84, 1.);
                    for (x, z) in [(1., 1.), (-1., 1.), (1., -1.), (-1., -1.)] {
                        let corner = lo + vec3(0.5 - x * 0.4, 0., 0.5 - z * 0.4);
                        lines.linestrip(
                            [
                                corner + Vec3::X * x * 0.16,
                                corner,
                                corner + Vec3::Z * z * 0.16,
                            ],
                            tint,
                        );
                    }
                }
            }
        }
        if press && !(t.tool == "Erase" && hit.is_some()) {
            checkpoint(e, t.map.clone());
        }
        if press || !armed && mouse.pressed(left) && e.stroke.is_some() && e.stroke != Some(p) {
            stroke(t, e, p, hit, shift);
            e.stroke = Some(p);
        }
    } else if let Some(o) = proposal(alt, t, ray, p, hit) {
        if o.mine_floor.is_none()
            && press
            && !armed
            && o.kind == "Wall"
            && o.group == 0
            && !o.diagonal
        {
            e.wall_start = Some(plane(ray, t.map.tile(p.x, p.y).height as f32 * 0.25).xz());
            return;
        }
        let (lo, hi) = bounds(&t.map, &o, 99);
        let ok = t.map.allowed(&o);
        e.ghost = Some((o.clone(), ok));
        if !fixture(&o.kind) {
            let frame = t.map.frame(&o);
            let (origin, size) = crate::construction::terrain_stair_footprint(&o)
                .unwrap_or_else(|| (o.pos(), ivec2(o.w, o.d)));
            for x in -2..size.x + 2 {
                for z in -2..size.y + 2 {
                    let dx = x.abs_diff(x.clamp(0, size.x - 1)) as f32;
                    let dz = z.abs_diff(z.clamp(0, size.y - 1)) as f32;
                    let alpha = 0.52 * (1. - dx.hypot(dz) / 3.).powi(2);
                    let color = if ok {
                        Color::srgba(1., 0.97, 0.69, alpha)
                    } else {
                        Color::srgba(1., 0.28, 0.12, alpha)
                    };
                    let y = if o.group != 0 {
                        lo.y + 0.16
                    } else {
                        o.mine_floor
                            .unwrap_or(t.map.tile(origin.x + x, origin.y + z).height)
                            as f32
                            * 0.25
                            + 0.04
                    };
                    let point = |a: f32, b: f32| {
                        frame.transform_point(vec3(
                            (origin.x + x) as f32 + a,
                            y,
                            (origin.y + z) as f32 + b,
                        ))
                    };
                    grid.linestrip(
                        [
                            point(0.05, 0.05),
                            point(0.95, 0.05),
                            point(0.95, 0.95),
                            point(0.05, 0.95),
                            point(0.05, 0.05),
                        ],
                        color,
                    );
                }
            }
        }
        framed(
            &mut lines,
            t.map.frame(&o),
            lo,
            hi,
            if ok {
                Color::srgb(0.35, 1., 0.71)
            } else {
                Color::srgb(1., 0.27, 0.17)
            },
        );
        let house = home(&o);
        if house && mouse.just_pressed(left) && !armed {
            e.building_placement = Some(t.tool.clone());
        }
        let place = if house {
            mouse.just_released(left) && (armed || building_release.as_ref() == Some(&t.tool))
        } else {
            press || !armed && mouse.pressed(left) && e.stroke.is_some() && e.stroke != Some(p)
        };
        if place {
            if (press || house) && (!t.game_only || t.build_admin) {
                checkpoint(e, t.map.clone());
            }
            e.stroke = Some(p);
            if ok {
                if t.game_only && !t.build_admin {
                    building::start(t, e, o.kind.clone(), vec![o], None);
                    return;
                }
                if fixture(&o.kind) {
                    t.map.objects.retain(|a| {
                        !(fixture(&a.kind)
                            && a.mine_floor == o.mine_floor
                            && a.level == o.level
                            && a.group == o.group
                            && a.pos() == o.pos()
                            && a.yaw == o.yaw)
                    });
                }
                t.selected = None;
                e.multi.clear();
                let npc = crate::town_species::for_placement(&o.kind)
                    .filter(|_| !o.decor && o.kind != "Villager");
                if !o.decor && !crate::town_fauna::wildlife::valid(&t.map, &o) {
                    t.notice = "Place this creature on open ground with room to move.".into();
                    return;
                }
                if o.kind == crate::town_fauna::EEL && !o.decor {
                    if !crate::town_fish::placed_eel(&t.map, &o) {
                        t.notice="Place the eel in open deep water with a full tile clear on every side.".into();
                        return;
                    }
                    crate::town_fish::restock(&mut t.map, o.pos());
                }
                let idx = t.map.place(o);
                if let Some(profile) = npc
                    && idx.is_some()
                {
                    crate::town_fauna::awaken(&mut t.map);
                    t.notice = format!(
                        "{} joined the settlement. Select and right-click to give orders.",
                        profile.label
                    );
                }
                e.ghost = None;
                changed(t, e);
                if (house || armed || npc.is_some()) && !shift {
                    t.selected = idx;
                    t.tool = "Select".into();
                    e.stroke = None;
                }
            } else {
                t.notice = "That space is occupied".into();
            }
        }
    } else if press && matches!(t.tool.as_str(), "Stairs" | "Ladder") {
        t.notice = "Aim at a landing with a clear path to another height. R rotates.".into();
    }
    if mouse.just_released(left) {
        e.stroke = None;
    }
}

pub(super) fn editor_command(
    t: &mut Town,
    e: &mut Edit,
    key: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    alt: bool,
    ctrl: bool,
    mut action: Option<String>,
) -> (Option<usize>, bool, Option<String>) {
    use KeyCode::*;
    let left = MouseButton::Left;
    if !t.over_ui || key.just_pressed(KeyR) || key.just_pressed(KeyY) {
        for (code, name) in [
            (KeyR, "Rotate"),
            (
                KeyX,
                if e.corner.is_some() {
                    "Square"
                } else {
                    "Delete"
                },
            ),
            (Delete, "Delete"),
            (KeyG, "Grid"),
            (KeyP, "Paint"),
            (
                KeyY,
                if e.corner.is_some() {
                    "Corner"
                } else {
                    "Finish"
                },
            ),
            (PageUp, "Up"),
            (PageDown, "Down"),
            (KeyV, "Select"),
        ] {
            if key.just_pressed(code) && !ctrl {
                action = Some(name.into());
            }
        }
    }
    if ctrl {
        for (code, name) in [
            (KeyZ, "Undo"),
            (KeyA, "AllWalls"),
            (KeyY, "Redo"),
            (KeyC, "Copy"),
            (KeyV, "Paste"),
            (KeyS, "Save"),
        ] {
            if key.just_pressed(code) {
                action = Some(name.into());
            }
        }
    }
    if t.game_only {
        // A pending editor selection can survive the workspace transition.
        // Only a live settlement may translate Delete into a work designation.
        if t.active && !t.choosing_map
            && !t.over_ui && !t.zone_ui && !t.items_open && !t.map.colony.open
            && !alt && !ctrl && key.just_pressed(Delete)
            && action.as_deref() == Some("Delete")
            && t.tool == "Select"
            && t.dock == crate::settlement_ui::Dock::Closed
            && t.selected
                .and_then(|i| t.map.objects.get(i))
                .is_some_and(crate::settlement::work::removable_prop)
        {
            action = Some("DeconstructSelected".into());
        }
        action = action.filter(|cmd| {
            (cmd == "Rotate"
                && t.dock == crate::settlement_ui::Dock::Catalog
                && t.selected.is_none()
                && t.tool != "Select"
                && !t.tool.starts_with("Plan:"))
                || matches!(
                    cmd.as_str(),
                    "DeconstructSelected"
                        | "RemoveFence"
                        | "UpgradeFence"
                        | "Save"
                        | "Deselect"
                        | "Select"
                        | "Zoom+"
                        | "Zoom-"
                        | "Grid"
                )
        });
    }
    let handle = action
        .as_deref()
        .and_then(|cmd| cmd.strip_prefix("Handle "))
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&k| k <= 4);
    if handle.is_some() {
        action = None;
    }
    let palette_drag = action.is_some() && mouse.just_pressed(left) && t.over_ui;
    if action.as_deref() == Some("Rotate") && matches!(t.tool.as_str(), "Raise" | "Dig") {
        action = Some(if t.tool == "Raise" { "Dig" } else { "Raise" }.into());
    }
    if alt && action.as_deref() == Some("Rotate") {
        action = Some("Rotate45".into());
    }
    if let Some(ref cmd) = action {
        if matches!(
            cmd.as_str(),
            "Deselect" | "Contents" | "AllWalls" | "Undo" | "Redo" | "Delete" | "Paste"
        ) || cmd.starts_with("EditFloor ")
        {
            e.building_click = None;
            if cmd != "Delete" {
                e.support = None;
            }
        }
        command(t, e, cmd);
    }
    if sculpt_step(t, false).is_some() {
        t.brush = t.brush.clamp(1, 9);
    }
    (handle, palette_drag, action)
}

fn move_editor_camera(
    t: &mut Town,
    e: &mut Edit,
    win: &Window,
    key: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    motion: &AccumulatedMouseMotion,
    wheel: &AccumulatedMouseScroll,
    time: &Time,
    shift: bool,
    alt: bool,
    ctrl: bool,
    terrain: bool,
) {
    use KeyCode::*;
    let left = MouseButton::Left;
    let middle = mouse.pressed(MouseButton::Middle);
    let scroll = wheel.delta.y
        / if wheel.unit == bevy::input::mouse::MouseScrollUnit::Pixel {
            48.
        } else {
            1.
        };
    if !alt && e.drag.is_none() {
        e.span = 1;
    }
    if !t.over_ui && scroll != 0. {
        if alt && t.tool == "Plan:Mine" {
            if win.focused && !t.zone_ui {
                crate::settlement::mining::resize(&mut t.map, scroll);
            }
        } else if alt && t.tool == "Select" {
            e.span = (e.span + scroll.signum() as i32).clamp(1, 128);
        } else if alt && terrain || (t.tool == "Paint" && matches!(t.paint_target, 0 | 1 | 2 | 5)) {
            let max = if sculpt_step(t, false).is_some() {
                9
            } else {
                12
            };
            t.brush = (t.brush + scroll.signum() as i32).clamp(1, max);
        } else {
            e.target_zoom =
                (e.target_zoom * (-0.105 * scroll * e.bindings.zoom()).exp()).clamp(2.5, 360.);
            e.anchor = win
                .cursor_position()
                .map(|v| (v - vec2(win.width(), win.height()) * 0.5) / win.height().max(1.))
                .unwrap_or_default();
        }
    }
    if (middle || t.tool == "Orbit" && mouse.pressed(left)) && !t.over_ui && t.tool != "Paint" {
        e.plan = false;
        t.yaw -= motion.delta.x * 0.008 * e.bindings.orbit();
        e.pitch = (e.pitch + motion.delta.y * 0.006 * e.bindings.orbit()).clamp(0.25, 1.48);
    }
    let rot = Quat::from_rotation_y(t.yaw);
    let previous = e.zoom;
    let delta = e.target_zoom - e.zoom;
    e.zoom += if delta.abs() < 0.001 {
        delta
    } else {
        delta * (1. - (-19. * time.delta_secs().min(0.06)).exp())
    };
    if previous != e.zoom {
        e.focus += rot * vec3(e.anchor.x, 0., e.anchor.y / e.pitch.sin()) * (previous - e.zoom);
        if e.auto {
            auto_cut(t, e);
        }
    }
    let axis = |a, b| key.pressed(a) as i32 as f32 - key.pressed(b) as i32 as f32;
    if !ctrl {
        e.focus += rot
            * vec3(axis(KeyD, KeyA), 0., axis(KeyS, KeyW)).normalize_or_zero()
            * e.zoom
            * time.delta_secs().min(0.05)
            * e.bindings.pan()
            * if shift { 1.3 } else { 0.58 };
    }
    if !t.over_ui && (mouse.pressed(MouseButton::Right) || t.tool == "Pan" && mouse.pressed(left)) {
        e.focus -= rot
            * vec3(motion.delta.x, 0., motion.delta.y / e.pitch.sin())
            * (e.zoom / win.height().max(1.));
    }
    let limit = t.map.size as f32 * 0.5;
    let center = t.map.world_center.as_vec2().extend(0.).xzy();
    e.focus = e.focus.clamp(center + vec3(-limit, -32., -limit), center + vec3(limit, 40., limit));
}

fn draw_terrain_grid(t: &Town, grid: &mut Gizmos) {
    let view = t.map.view_floor;
    let mining = t.tool == "Plan:Mine";
    if mining
        || t.grid
        || matches!(
            t.tool.as_str(),
            "Plan:Stockpile" | "Plan:Pasture" | "Plan:Growing" | "Plan:Expand" | "Plan:Shrink"
        )
    {
        let c = if mining {
            Color::srgba(0.7, 0.85, 0.86, 0.34)
        } else {
            Color::srgba(0.09, 0.18, 0.10, 0.33)
        };
        let cutaway = t
            .map
            .mine_band()
            .is_some_and(|(bottom, _)| view == Some(bottom));
        // Coalesce level runs, keeping grid lines on the raised banks and in pits.
        let half = t.map.size / 2;
        for swap in [false, true] {
            let pos = |a: i32, b: i32| t.map.world_center + if swap { ivec2(b, a) } else { ivec2(a, b) };
            for a in -half..=half {
                let height = |b| {
                    let p = pos(a.min(half - 1), b);
                    let q = pos((a - 1).max(-half), b);
                    let h = |v: IVec2| {
                        let tile = t.map.tile(v.x, v.y);
                        match t.terrain_peel {
                            Some(peel) => peel
                                .grid_height(&t.map, v)
                                .unwrap_or_else(|| town_land::grid_surface(tile, None, false)),
                            None => town_land::grid_surface(tile, view, cutaway),
                        }
                    };
                    h(p).max(h(q))
                };
                let mut start = -half;
                let mut y = height(start);
                for b in (1 - half)..=half {
                    let next = if b == half { i32::MAX } else { height(b) };
                    if y != next {
                        let pt = |i| {
                            let v = pos(a, i);
                            vec3(v.x as f32, y as f32 * 0.001 + 0.018, v.y as f32)
                        };
                        grid.line(pt(start), pt(b), c);
                        start = b;
                        y = next;
                    }
                }
            }
        }
    }
}

fn draw_prison_boundary(t: &Town, lines: &mut Gizmos<SelectionLines>) {
    let Some(o) = t.selected.and_then(|i| t.map.objects.get(i)) else { return; };
    let bed = if o.prison_bed {
        o
    } else if let Some(p) = o.person.as_deref().filter(|p| p.custody.detained())
        && let Some(b) = crate::town_colony::captivity::bed_for(&t.map, p)
    {
        b
    } else {
        return;
    };
    let cells = crate::town_colony::cell::tiles(&t.map, bed);
    let frame = t.map.frame(bed);
    let gold = Color::srgb(1., 0.63, 0.13);
    let y = t.map.base(bed) + 0.19;
    for &at in &cells {
        for step in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            if cells.contains(&(at + step)) { continue; }
            let normal = step.as_vec2();
            let middle = at.as_vec2() + Vec2::splat(0.5) + normal * 0.5;
            let along = vec2(-normal.y, normal.x) * 0.5;
            let point = |v: Vec2| frame.transform_point(vec3(v.x, y, v.y));
            lines.line(point(middle - along), point(middle + along), gold);
        }
    }
}

fn draw_selection(
    t: &Town,
    e: &mut Edit,
    lines: &mut Gizmos<SelectionLines>,
    editing_outline: bool,
    gold: Color,
) {
    draw_prison_boundary(t, lines);
    if t.tool != "Select" || t.selected.is_some() || e.fixture_rev != t.revision {
        e.support = None;
    }
    if let Some((i, lo, hi)) = e.support
        && let Some(o) = t.map.objects.get(i)
        && o.level <= t.cut_at(i)
    {
        framed(lines, t.map.frame(o), lo, hi, gold);
    } else if let Some(c) = e.corner
        && Some(c.0) == t.selected
    {
        highlight_corner(lines, t, c, gold);
    } else if editing_outline
        && let Some((i, p, k, span)) = e.wall
        && Some(i) == t.selected
        && let Some(o) = t.map.objects.get(i)
        && home(o)
    {
        if o.level <= t.cut {
            let (lo, hi) = wall_bounds(&t.map, o, p, k, span);
            framed(lines, visual_frame(t, o), lo, hi, gold);
        }
    } else if editing_outline
        && let Some((i, a, b)) = e.section
        && Some(i) == t.selected
        && let Some(o) = t.map.objects.get(i)
    {
        let y = bounds(&t.map, o, t.cut).1.y + if t.cut == o.level { 0.04 } else { 0.15 };
        for p in cells(o) {
            if p.cmpge(a.min(b)).all() && p.cmple(a.max(b)).all() {
                let lo = vec3(p.x as f32, y, p.y as f32);
                framed(lines, t.map.frame(o), lo, lo + vec3(1., 0.025, 1.), gold);
            }
        }
    } else if t.selected.is_some() {
        for i in selection_outlines(&t.map, objs(t, e)) {
            let o = &t.map.objects[i];
            if t.map.live_level(o) <= t.cut {
                if home(o) {
                    highlight_footprint(lines, &t.map, o, gold);
                } else {
                    let (lo, hi) = bounds(&t.map, o, t.cut);
                    highlight_object(lines, t, o, lo, hi, gold);
                    if t.map.view_floor.is_none() && crate::ecology::scarecrow(o) {
                        // Follow the ground across terraces and clip at the map edge.
                        let center = o.center().xz();
                        let mut previous = None;
                        for step in 0..=160 {
                            let angle = std::f32::consts::TAU * step as f32 / 160.;
                            let p = center + Vec2::from_angle(angle) * crate::ecology::SCARECROW_RADIUS;
                            let cell = p.floor().as_ivec2();
                            let point = t.map.inside(cell).then(|| {
                                let y = t.map.tile(cell.x, cell.y).height as f32 * 0.25;
                                vec3(p.x, y + 0.07, p.y)
                            });
                            if let (Some(a), Some(b)) = (previous, point) {
                                lines.line(a, b, gold);
                            }
                            previous = point;
                        }
                    }
                }
            }
        }
    }
}

fn finish_pointer_drag(
    t: &mut Town,
    e: &mut Edit,
    win: &Window,
    camera: &Camera,
    global: &GlobalTransform,
    mouse: &ButtonInput<MouseButton>,
    alt: bool,
) {
    let left = MouseButton::Left;
    // Use the final pointer position even when movement and release share a frame.
    if (mouse.pressed(left) || mouse.just_released(left))
        && let Some(cursor) = win.cursor_position()
        && let Some(mut d) = e.drag.take()
    {
        if matches!(d.edge, Some(5 | 6)) {
            let rise = d.cursor_y - cursor.y;
            let steps = (rise / 44.).round().clamp(-15., 15.) as i32;
            if steps != d.steps {
                d.steps = steps;
                let area = if d.edge == Some(5) {
                    Some(e.section.map_or((d.anchor, d.anchor), |(_, a, b)| (a, b)))
                } else {
                    None
                };
                let mut map = d.before.clone();
                let selected = resize_levels(&mut map, d.indices[0], steps, area);
                if valid(&map, &(0..map.objects.len()).collect::<Vec<_>>()) {
                    t.notice = if steps != 0 && map == d.before {
                        "Cannot reshape this section".into()
                    } else {
                        String::new()
                    };
                    if map != t.map {
                        if d.initial_cut != 99 {
                            t.cut = map.objects[selected].level;
                        }
                        t.selected = Some(selected);
                        if let Some((_, p, k, span)) = e.wall {
                            let o = &map.objects[selected];
                            e.wall = Some((
                                selected,
                                if o.contains(p) && !o.contains(p + DIRS[k]) {
                                    p
                                } else {
                                    side_anchor(o, k)
                                },
                                k,
                                span,
                            ));
                        }
                        e.multi.clear();
                        t.map = map;
                        changed(t, e);
                    }
                } else {
                    t.notice = "Blocked by another building".into();
                }
            }
        } else if mouse.just_released(left)
            && (!d.moving_buildings() || !t.over_ui)
            && let Ok(ray) = camera.viewport_to_world(global, cursor)
        {
            drag(t, e, &d, ray, alt);
        }
        e.drag = Some(d);
    }
    if mouse.just_released(left)
        && let Some(d) = e.drag.take()
    {
        if d.before != t.map {
            if matches!(d.edge, Some(5 | 6)) {
                e.section = None;
            }
            checkpoint(e, d.before);
        }
    }
    if !mouse.pressed(left) && !mouse.just_released(left) {
        e.stroke = None;
        e.drag = None;
    }
    if !crate::construction::tool(&t.tool)
        || !mouse.pressed(left) && !mouse.just_released(left)
        || t.over_ui && mouse.just_released(left)
    {
        e.wall_start = None;
    }
}

fn handle_building_tools(
    t: &mut Town,
    e: &mut Edit,
    ray: Ray3d,
    p: IVec2,
    mouse: &ButtonInput<MouseButton>,
    lines: &mut Gizmos<SelectionLines>,
    armed: bool,
    shift: bool,
    alt: bool,
    gold: Color,
) -> bool {
    let left = MouseButton::Left;
    if crate::construction::tool(&t.tool) && !(t.tool == "Wall" && t.diagonal) {
        let level = if t.cut == 99 { 0 } else { t.cut };
        let y = t.map.tile(p.x, p.y).height as f32 * 0.25 + level as f32 * LEVEL + 0.12;
        let guess = plane(ray, y).xz().floor().as_ivec2();
        let y = t
            .map
            .objects
            .iter()
            .filter(|b| home(b) && !b.diagonal && b.level == level)
            .map(|b| {
                (
                    (guess - guess.clamp(b.pos(), b.pos() + ivec2(b.w - 1, b.d - 1)))
                        .abs()
                        .element_sum(),
                    b,
                )
            })
            .filter(|(d, _)| *d <= 5)
            .min_by_key(|(d, _)| *d)
            .map_or(y, |(_, b)| t.map.base(b) + 0.12);
        let end = plane(ray, y).xz();
        if mouse.just_pressed(left) {
            e.wall_start = Some(end)
        }
        let start = e.wall_start.unwrap_or(end);
        let deck = matches!(t.tool.as_str(), "Floor" | "Balcony");
        let mut row = Vec::new();
        if deck {
            let a = start.min(end).floor().as_ivec2();
            let b = start.max(end).floor().as_ivec2();
            if (b - a).max_element() < 64 {
                for x in a.x..=b.x {
                    for z in a.y..=b.y {
                        row.push(Object::at("Floor", x, z, 0));
                    }
                }
            }
        } else {
            let f = (start - start.floor() - Vec2::splat(0.5)).abs();
            row = wall_row(start, end, i32::from(f.x > f.y));
            if t.tool == "Open wall"
                && (start - end).length() < 0.08
                && let Some((i, at)) = pick(t, ray, true)
                && t.map.objects[i].level == level
                && !t.map.objects[i].diagonal
            {
                snap_cell(&mut row[0], &t.map.objects[i], at);
            }
        }
        for a in &row {
            let n = [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X][a.yaw as usize];
            let center = a.center() + Vec3::Y * y + if deck { Vec3::ZERO } else { n * 0.5 };
            let half = if deck {
                vec3(0.49, 0.02, 0.49)
            } else {
                vec3(0.5, if t.tool == "Railing" { 0.45 } else { 1.19 }, 0.5) - n.abs() * 0.45
            };
            let mid = center + Vec3::Y * half.y;
            outline(
                lines,
                mid - half,
                mid + half,
                if shift || t.tool == "Open wall" || !t.map.inside(a.pos()) {
                    Color::srgb(1., 0.3, 0.15)
                } else {
                    gold
                },
            );
        }
        if mouse.just_released(left) && (e.wall_start.take().is_some() || armed) {
            if t.game_only && !t.build_admin && !shift && t.tool != "Open wall" {
                building::start(t, e, t.tool.clone(), row, Some(level));
                return true;
            }
            let old = t.map.clone();
            crate::construction::apply(&mut t.map, &t.tool, level, &row, shift);
            if old != t.map {
                checkpoint(e, old);
                changed(t, e);
                t.selected = None;
                e.multi.clear();
                e.section = None;
                e.wall = None;
                e.corner = None;
            }
        }
        return true;
    }
    if let Some(start) = e.wall_start {
        let end = plane(ray, t.map.tile(p.x, p.y).height as f32 * 0.25).xz();
        let row = wall_row(start, end, t.rotation);
        for wall in &row {
            let (lo, hi) = bounds(&t.map, wall, 99);
            outline(
                lines,
                lo,
                hi,
                if t.map.allowed(wall) {
                    gold
                } else {
                    Color::srgb(1., 0.27, 0.17)
                },
            );
        }
        if mouse.just_released(left) {
            e.wall_start = None;
            if t.game_only && !t.build_admin {
                building::start(t, e, "Wall".into(), row, Some(0));
                return true;
            }
            let before = t.map.clone();
            for wall in row {
                t.map.place(wall);
            }
            if t.map != before {
                checkpoint(e, before);
                changed(t, e);
            }
        }
        return true;
    }
    if let Some(d) = e.drag.take() {
        if mouse.pressed(left) {
            if d.moving_buildings() {
                if !t.over_ui
                    && let Some((map, ids, allowed)) = d.building_destination(ray)
                {
                    let tint = if allowed {
                        Color::srgb(0.35, 1., 0.71)
                    } else {
                        Color::srgb(1., 0.27, 0.17)
                    };
                    for i in selection_outlines(&map, ids) {
                        let o = &map.objects[i];
                        if home(o) {
                            highlight_footprint(lines, &map, o, tint);
                        }
                    }
                }
            } else if !matches!(d.edge, Some(5 | 6)) {
                drag(t, e, &d, ray, alt);
            }
        }
        e.drag = Some(d);
        return true;
    }
    if t.tool.starts_with("Surface ") {
        if let Some((i, _)) = pick(t, ray, true) {
            let (lo, hi) = bounds(&t.map, &t.map.objects[i], t.cut);
            outline(lines, lo, hi, gold);
            if mouse.just_pressed(left) {
                let old = t.map.clone();
                texture(&mut t.map.objects[i], &t.tool);
                if old != t.map {
                    checkpoint(e, old);
                    changed(t, e)
                }
            }
        }
        return true;
    }
    false
}

fn select_at_pointer(
    t: &mut Town,
    e: &mut Edit,
    ray: Ray3d,
    p: IVec2,
    win: &Window,
    mouse: &ButtonInput<MouseButton>,
    lines: &mut Gizmos<SelectionLines>,
    shift: bool,
    alt: bool,
    ctrl: bool,
    gold: Color,
    at: f32,
    hit: Option<(usize, Vec3)>,
    support: Option<(usize, Vec3, Vec3)>,
) {
    let left = MouseButton::Left;
    let base = if mouse.just_pressed(left) {
        building_press(
            t,
            e,
            hit.map(|v| v.0),
            at,
            !alt && !ctrl && !shift,
            win.cursor_position().unwrap_or_default(),
        )
    } else {
        None
    };
    if let Some(column) = support
        && base.is_none()
    {
        select_support(t, e, column);
        return;
    }
    let corner = hit
        .filter(|_| base.is_none() && !alt && !shift)
        .and_then(|(i, v)| pick_corner(&t.map, i, v));
    if let Some(c) = corner {
        highlight_corner(lines, t, c, Color::srgb(0.35, 1., 0.71));
        if mouse.just_pressed(left) {
            t.selected = Some(c.0);
            e.corner = Some(c);
            e.wall = None;
            e.multi.clear();
            e.section = None;
            t.notice = "Corner  /  Y to cycle, X to reset".into();
        }
        return;
    }
    if let Some((i, point)) = hit {
        let o = &t.map.objects[i];
        let (mut lo, mut hi) = bounds(&t.map, o, t.cut);
        let flat = horizontal_hit(&t.map, o, t.cut, point.y);
        if home(o) && !alt {
            let base = &t.map.objects[building_base(&t.map, i)];
            highlight_footprint(lines, &t.map, base, gold);
        } else {
            if flat || home(o) {
                let tile = tile_at(o, point);
                let k = wall_side(o, tile, point);
                if flat {
                    let (_, a, b) = if alt {
                        roof_area(e, i, tile, &t.map, shift)
                    } else {
                        (i, tile, tile)
                    };
                    let low = a.min(b).max(o.pos());
                    let high = a.max(b).min(o.pos() + ivec2(o.w - 1, o.d - 1));
                    lo = vec3(low.x as f32, point.y + 0.018, low.y as f32);
                    hi = vec3(high.x as f32 + 1., lo.y + 0.04, high.y as f32 + 1.);
                } else {
                    (lo, hi) =
                        wall_bounds(&t.map, o, tile, k, if !alt || shift { 128 } else { e.span });
                }
            }
            highlight_object(lines, t, o, lo, hi, gold);
        }
    }
    if mouse.just_pressed(left) {
        e.corner = None;
        e.wall = None;
        let whole = base.is_some();
        let idx = base.or_else(|| hit.map(|(i, _)| i));
        if !idx.is_some_and(|i| e.multi.contains(&i)) {
            e.multi.clear();
        }
        t.selected = idx;
        t.notice.clear();
        if whole {
            t.notice = "Whole building  /  Drag any part to move".into();
        }
        let anchor = hit.map(|(i, v)| tile_at(&t.map.objects[i], v)).unwrap_or(p);
        let roof = idx.filter(|&i| {
            !whole && horizontal_hit(&t.map, &t.map.objects[i], t.cut, hit.unwrap().1.y)
        });
        if alt
            && shift
            && let Some(i) = roof
        {
            let o = &t.map.objects[i];
            if !top_floor(&t.map, o) && exposed_strip(&t.map, o, anchor).is_none() {
                e.section = None;
                t.notice = "Choose an exposed roof section".into();
                return;
            }
        }
        e.section = roof.filter(|_| alt || !shift).map(|i| {
            if alt {
                roof_area(e, i, anchor, &t.map, shift)
            } else {
                (i, anchor, anchor)
            }
        });
        if idx.is_none() {
            e.selection_origin = win.cursor_position();
            return;
        }
        if !whole
            && !alt
            && !shift
            && roof.is_none()
            && let Some(i) = idx
            && home(&t.map.objects[i])
        {
            let k = wall_side(&t.map.objects[i], anchor, hit.unwrap().1);
            e.wall = Some((i, anchor, k, 128));
            e.multi.clear();
            t.notice = "Drag up or down to change floors".into();
        }
        let edge = idx
            .filter(|&i| {
                !whole
                    && (alt && home(&t.map.objects[i]) || e.section.is_some() || e.wall.is_some())
            })
            .map(|i| {
                let o = &t.map.objects[i];
                let v = hit.unwrap().1;
                if e.wall.is_some() {
                    6
                } else if e.section.is_some() {
                    if alt && shift && top_floor(&t.map, o) {
                        6
                    } else if alt {
                        5
                    } else {
                        4
                    }
                } else {
                    wall_side(o, anchor, v)
                }
            });
        let span = if shift { 128 } else { e.span };
        if let (Some(i), Some(k @ 0..=3)) = (idx, edge) {
            e.wall = Some((i, anchor, k, span));
            e.multi.clear();
        }
        let height = hit.map(|v| v.1.y).unwrap_or(0.);
        let ray = if let Some(i) = idx
            && (edge.is_some() || !home(&t.map.objects[i]))
        {
            local_ray(ray, t.map.frame(&t.map.objects[i]))
        } else {
            ray
        };
        let start = plane(ray, height).xz().floor().as_ivec2();
        let indices = if edge.is_some() {
            vec![idx.unwrap()]
        } else {
            objs(t, e)
        };
        e.drag = Some(Drag {
            initial_cut: t.cut,
            steps: 0,
            cursor_y: win.cursor_position().map_or(0., |v| v.y),
            anchor,
            span,
            before: t.map.clone(),
            grab: plane(ray, height).xz(),
            start,
            indices,
            edge,
            height,
            copy: shift,
        });
    }
}

// Orthographic projection turns a box into a polygon with up to three edge directions.
// Check both shapes' edge normals so empty corners of tilted bounds stay unselected.
fn box_intersects(rect: Rect, center: Vec2, axes: [Vec2; 3]) -> bool {
    let offset = center - rect.center();
    let half = rect.size() * 0.5;
    [
        Vec2::X,
        Vec2::Y,
        axes[0].perp(),
        axes[1].perp(),
        axes[2].perp(),
    ]
    .into_iter()
    .all(|n| {
        let reach = axes.iter().map(|v| v.dot(n).abs()).sum::<f32>();
        offset.dot(n).abs() <= half.dot(n.abs()) + reach
    })
}

#[test]
fn free_selection_tracks_fractional_reverse_drag_and_rotated_edges() {
    let axes = [vec2(1., 1.), vec2(-1., 1.), Vec2::ZERO];
    let hit = Rect::from_corners(vec2(1.2, 1.2), vec2(0.95, 0.95));
    assert!(box_intersects(hit, Vec2::ZERO, axes));
    let miss = Rect::from_corners(vec2(1.05, 1.05), vec2(1.2, 1.2));
    assert!(!box_intersects(miss, Vec2::ZERO, axes));
    assert!(box_intersects(miss, Vec2::splat(0.2), axes));
}

fn mark_deconstruction(t: &mut Town, e: &mut Edit, picker: &hit::HitTest, ray: Option<Ray3d>) {
    let Some(ray) = ray else { return };
    let Some((index, point)) = pick(t, ray, false) else {
        return;
    };
    let object = &t.map.objects[index];
    let distance = ray
        .origin
        .distance(visual_frame(t, object).transform_point(point));
    if world_hit(t, Some(picker), ray, distance).is_some() {
        return;
    }
    t.notice = match crate::settlement::work::mark_deconstruction(&mut t.map, index) {
        Ok(true) => {
            e.dirty = true;
            format!("{} marked for deconstruction", t.map.objects[index].kind)
        }
        Ok(false) => "Already marked for deconstruction".into(),
        Err(message) => message.into(),
    };
}

fn pickup_hit(t:&Town,ray:Ray3d,pixel:f32)->Option<targets::Target>{
    let radius=(pixel*9.).clamp(0.14,0.46);
    let mut best=None;
    let mut closest=radius*radius;
    for (i,d) in t.map.drops.iter().enumerate(){
        let at=Vec3::from_array(d.at);
        if !d.valid() || t.map.view_floor.is_some_and(|h|(at.y-h as f32*0.25).abs()>1.25){continue;}
        let depth=(at-ray.origin).dot(*ray.direction);
        if depth<0. {continue;}
        let offset=ray.get_point(depth).distance_squared(at);
        if offset<closest {
            closest=offset;
            best=Some((i,depth));
        }
    }
    let (i,depth)=best?;
    if let Some((j,local))=pick(t,ray,false) {
        let o=&t.map.objects[j];
        let front=visual_frame(t,o).transform_point(local);
        if ray.origin.distance(front)+0.55<depth && !crate::settlement::is_crop(&o.kind) {return None;}
    }
    Some(targets::Target::Drop(i))
}

fn world_hit(
    t: &Town,
    picker: Option<&hit::HitTest>,
    ray: Ray3d,
    mut limit: f32,
) -> Option<(f32, targets::Target)> {
    let mut nearest = None;
    targets::visit_simulation(t, picker, |id, frame, lo, hi| {
        let r = local_ray(ray, frame);
        let bounds = Aabb3d {
            min: lo.into(),
            max: hi.into(),
        };
        if let Some(d) = RayCast3d::new(r.origin, r.direction, 4096.).aabb_intersection_at(&bounds)
            && d < limit
        {
            limit = d;
            nearest = Some((d, id));
        }
    });
    nearest
}

fn highlight_world(
    t: &Town,
    picker: &hit::HitTest,
    lines: &mut Gizmos<SelectionLines>,
    ids: &[targets::Target],
    color: Color,
) {
    if ids.is_empty() {
        return;
    }
    targets::visit_simulation(t, Some(picker), |id, frame, lo, hi| {
        if ids.contains(&id) {
            framed(lines, frame, lo, hi, color);
        }
    });
}


// Both modes resolve the same visible target. This path only changes inspection state.
fn inspect_pointer(
    t: &mut Town, e: &mut Edit, win: &Window, camera: &Camera, global: &GlobalTransform,
    tr: &Transform, mouse: &ButtonInput<MouseButton>, picker: &hit::HitTest,
    lines: &mut Gizmos<SelectionLines>, cursor: Option<Vec2>, ray: Option<Ray3d>, alt: bool,
) -> bool {
    use crate::settlement;
    let left = MouseButton::Left;
    let gold = Color::srgb(1., 0.81, 0.13);
    // Draw in the depth-biased selection pass so foliage and roofs cannot hide the locator.
    if t.tool == "Select" && !e.dragging() {
        let pixel = e.zoom / win.height().max(1.);
        let up = tr.rotation * Vec3::Y * pixel;
        let right = tr.rotation * Vec3::X * pixel;
        let mut nearest = None;
        let mut radius = 10.;
        for (i, o) in t.map.objects.iter().enumerate() {
            let Some(head) = villager_marker(t, o) else {
                continue;
            };
            let center = head + up * 12.;
            let distance = win
                .cursor_position()
                .and_then(|cursor| {
                    camera
                        .world_to_viewport(global, center)
                        .ok()
                        .map(|p| p.distance(cursor))
                })
                .unwrap_or(f32::INFINITY);
            let hovered = cursor.is_some() && distance < 10.;
            if hovered && distance < radius {
                nearest = Some(i);
                radius = distance;
            }
            let color = if hovered || t.selected == Some(i) {
                Color::WHITE
            } else {
                gold
            };
            let a = up * 6.;
            let b = right * 4.;
            lines.linestrip(
                [center + a, center + b, center - a, center - b, center + a],
                color,
            );
        }
        if let Some(i) = nearest {
            if mouse.just_pressed(left) {
                game_selection_press(t, e, Some(targets::Target::Object(i)), cursor.unwrap());
                t.notice.clear();
            }
            return true;
        }
    }
    // Alt labels are laid out above their items, often over a different tile.
    // Direct clicks also get a small screen-space target at the item's actual center.
    if t.game_only && t.tool=="Select" && !e.dragging() && mouse.just_pressed(left)
        && let (Some(r),Some(pos))=(ray,cursor) {
        let label=alt.then(||e.item_labels.iter().find(|(bounds,_)|bounds.contains(pos)).map(|(_,id)|*id)).flatten();
        if let Some(id)=label.or_else(||pickup_hit(t,r,e.zoom/win.height().max(1.))) {
            game_selection_press(t,e,Some(id),pos);
            return true;
        }
    }
    if t.game_only && !e.dragging() && mouse.just_pressed(left)
        && !t.map.plan.blueprints.is_empty() && let Some(r) = ray
        && (t.tool == "Select" || !t.build_admin && crate::town_pack::book::construction_cost(&t.tool).is_some())
    {
        let limit = pick(t, r, false).map_or(f32::MAX, |(i, point)| {
            r.origin.distance(visual_frame(t, &t.map.objects[i]).transform_point(point))
        });
        let limit = world_hit(t, Some(picker), r, limit).map_or(limit, |(d, _)| d);
        if let Some(site) = picker.blueprint(r, limit).filter(|key| key.index(t).is_some()) {
            command(t, e, "Deselect");
            t.dock = crate::settlement_ui::Dock::Closed;
            t.zone = None;
            t.filters_open = false;
            e.blueprint = Some(site.clone());
            t.notice.clear();
            return true;
        }
    }
    if !t.editor_only
        && matches!(
            t.dock,
            crate::settlement_ui::Dock::Closed | crate::settlement_ui::Dock::Zones
        )
        && t.tool == "Select"
        && mouse.just_pressed(left)
        && let Some(r) = ray
        && let Some(zone) = t.map.plan.area_at(ground(&t.map, r).to_array())
        && !world_hit(t, Some(picker), r, f32::MAX).is_some_and(|(_, target)| match target {
            targets::Target::Animal(_) | targets::Target::Object(_) | targets::Target::Catch(..) | targets::Target::Drop(_) | targets::Target::River(..) => true,
            targets::Target::Debris(_) => true,
            _ => false,
        })
        && pick(t, r, false).is_none_or(|(i, _)| settlement::is_crop(&t.map.objects[i].kind))
    {
        let id = zone.id;
        t.inspect_zone(Some(id));
        return true;
    }
    if t.game_only && t.tool == "Select" && !e.dragging() {
        if mouse.just_pressed(left)
            && let (Some(ray), Some(pos)) = (ray, cursor)
        {
            let object = pick(t, ray, false);
            let limit = object.map_or(f32::MAX, |(i, point)| {
                ray.origin
                    .distance(visual_frame(t, &t.map.objects[i]).transform_point(point))
            });
            let target = world_hit(t, Some(picker), ray, limit)
                .map(|(_, id)| id)
                .or_else(|| object.map(|(i, _)| targets::Target::Object(i)));
            game_selection_press(t, e, target, pos);
        }
        return true;
    }
    false
}

pub(super) fn game_selection_press(
    t: &mut Town,
    e: &mut Edit,
    target: Option<targets::Target>,
    pos: Vec2,
) {
    if target.is_none() {
        e.selection_origin = Some(pos);
        if t.selected
            .and_then(|i| t.map.objects.get(i))
            .is_some_and(|o| o.person.is_some())
        {
            return;
        }
    }
    command(t, e, "Deselect");
    t.dock = crate::settlement_ui::Dock::Closed;
    t.zone=None;
    t.filters_open=false;
    match target {
        Some(targets::Target::Object(i)) => t.selected = Some(i),
        Some(id) => return select_world(t, e, id),
        None => {}
    }
    t.filters_open = crate::settlement_ui::selected_storage(t).is_some();
}

fn begin_selection_box(t: &mut Town, e: &mut Edit, rect: Rect) -> bool {
    let dragging = rect.size().max_element() >= 3.;
    if dragging || !t.game_only || t.selected.is_none() {
        e.multi.clear();
        e.world_selection.clear();
        t.selected = None;
    }
    dragging
}

#[test]
fn selecting_crate_opens_storage_rules_and_close_deselects() {
    let mut t = Town {
        game_only: true,
        map: Map::blank(24),
        ..default()
    };
    let mut e = Edit::default();
    t.map.objects.push(Object::at("Crate", 1, 0, 0));
    game_selection_press(&mut t, &mut e, Some(targets::Target::Object(0)), Vec2::ZERO);
    assert!(t.filters_open && t.selected == Some(0) && t.zone.is_none());
    crate::settlement_ui::close_zone(&mut t);
    assert!(!t.filters_open && t.selected.is_none());
}

#[test]
fn empty_click_keeps_pawn_until_drag_or_new_target() {
    let mut t = Town {
        game_only: true,
        map: Map::blank(48),
        ..default()
    };
    let mut e = Edit::default();
    let mut pawn = Object::at("Villager", 0, 0, 0);
    pawn.person = Some(Box::new(crate::town_colony::Person::new(&t.map, &pawn, 1)));
    t.map.objects.push(pawn);
    t.map.objects.push(Object::at("Table", 2, 0, 0));
    t.selected = Some(0);
    game_selection_press(&mut t, &mut e, None, Vec2::ZERO);
    let origin = e.selection_origin.unwrap();
    for distance in [0., 2.] {
        assert!(!begin_selection_box(
            &mut t,
            &mut e,
            Rect::from_corners(origin, Vec2::splat(distance))
        ));
        assert_eq!(t.selected, Some(0));
    }
    assert!(begin_selection_box(
        &mut t,
        &mut e,
        Rect::from_corners(origin, Vec2::splat(3.))
    ));
    assert_eq!(t.selected, None);
    e.selection_origin = None;
    t.selected = Some(0);
    game_selection_press(&mut t, &mut e, Some(targets::Target::Object(1)), origin);
    assert_eq!(t.selected, Some(1));
    game_selection_press(&mut t, &mut e, None, origin);
    assert_eq!(t.selected, None);
}

// Gathering, germination and bird pickups compact the drops vector. Follow
// the original stack through index changes rather than inspecting its successor.
fn sync_drop_selection(t:&Town,e:&mut Edit){
    use targets::Target::Drop;
    let Some((item,at))=e.inspected_drop.take() else {return};
    let Some(Drop(i))=e.single_world() else {return};
    let matches=|d:&crate::town_pack::Drop| {
        d.loot.item==item && (d.at==at.to_array() || crate::ecology::windborne(item)
            && Vec3::from_array(d.at).distance_squared(at)<0.04)
    };
    let slot=if t.map.drops.get(i).is_some_and(matches){Some(i)}
        else {t.map.drops.iter().position(matches)};
    if let Some(k)=slot {
        e.world_selection[0]=Drop(k);
        e.inspected_drop=Some((item,Vec3::from_array(t.map.drops[k].at)));
    }else{
        e.world_selection.clear();
    }
}

fn select_world(t: &mut Town, e: &mut Edit, id: targets::Target) {
    e.inspected_drop=match id {
        targets::Target::Drop(i)=>t.map.drops.get(i).map(|d|(d.loot.item,Vec3::from_array(d.at))),
        _=>None,
    };
    t.selected = None;
    t.notice.clear();
    e.multi.clear();
    e.world_selection.clear();
    e.world_selection.push(id);
    e.herd_revision = t.map.colony.fauna.removal_revision;
    e.corner = None;
    e.section = None;
    e.wall = None;
    e.support = None;
    e.building_click = None;
}

#[test]
fn build_delete_world_and_mixed_selection_round_trip() {
    use targets::Target::{Animal, Cart, Catch, Debris, Drop, River, Trough};
    let mut t = Town {
        map: Map::blank(48),
        cut: 99,
        ..default()
    };
    let mut e = Edit::default();
    t.map.colony.fauna = crate::town_fauna::populate(&t.map);
    crate::town_harvest::fallen(&mut t.map, 2);
    crate::town_harvest::found_feather(&mut t.map, Vec3::ZERO);
    t.map.objects.push(Object::at("Table", 0, 0, 0));
    let before = t.map.clone();
    select_world(&mut t, &mut e, Cart(0));
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::Delete);
    editor_command(&mut t, &mut e, &keys, &default(), false, false, None);
    assert!(t.map.colony.fauna.carts == before.colony.fauna.carts[1..]);
    assert!(e.world_selection.is_empty() && e.dirty);
    command(&mut t, &mut e, "Undo");
    assert!(t.map == before);

    t.selected = Some(0);
    e.multi.push(0);
    e.world_selection = vec![
        Animal(0),
        Cart(0),
        Animal(2),
        Trough(0),
        Cart(0),
        Drop(0),
        Debris(0),
        Catch([1, 2, 3], 0),
        River(IVec2::X, 0),
    ];
    command(&mut t, &mut e, "Delete");
    let after = t.map.clone();
    assert!(after.objects.is_empty() && after.drops.is_empty() && after.debris.is_empty());
    assert!(after.colony.fauna.animals[0] == before.colony.fauna.animals[1]);
    assert!(after.colony.fauna.animals[1..] == before.colony.fauna.animals[3..]);
    assert!(after.colony.fauna.carts == before.colony.fauna.carts[1..]);
    assert!(after.colony.fauna.troughs.is_empty());
    assert!(after.caught.contains(&[1, 2, 3]) && after.gathered.contains(&[1, 0]));
    assert!(e.world_selection.is_empty() && e.multi.is_empty() && t.selected.is_none());
    command(&mut t, &mut e, "Undo");
    assert!(t.map == before);
    command(&mut t, &mut e, "Redo");
    assert!(t.map == after);
}

#[test]
fn build_cart_click_obeys_depth_and_clears_old_object_selection() {
    let mut t = Town {
        map: Map::blank(32),
        cut: 99,
        ..default()
    };
    t.map.colony.fauna = crate::town_fauna::populate(&t.map);
    let p = t.map.colony.fauna.carts[0].position;
    let ray = Ray3d::new(p + Vec3::Y * 10., Dir3::NEG_Y);
    let (distance, id) = world_hit(&t, None, ray, 100.).unwrap();
    assert_eq!(id, targets::Target::Cart(0));
    assert!(world_hit(&t, None, ray, distance - 0.01).is_none());
    let mut e = Edit::default();
    e.multi.push(0);
    t.selected = Some(0);
    let before = t.map.clone();
    select_world(&mut t, &mut e, id);
    assert!(t.selected.is_none() && e.multi.is_empty());
    assert_eq!(e.world_selection, vec![id]);
    assert!(t.map == before);
    command(&mut t, &mut e, "Deselect");
    assert!(e.world_selection.is_empty());
}

#[test]
fn small_seed_click_tracks_stack_when_other_items_disappear() {
    use targets::Target::Drop;
    let mut t=Town { game_only:true,map:Map::blank(16),..default() };
    let mut e=Edit::default();
    let at=vec3(0.5,0.,0.5);
    crate::town_harvest::product(&mut t.map,at+Vec3::X*0.32,crate::inventory::GRAIN,1,0);
    crate::town_harvest::product(&mut t.map,at,crate::inventory::WHEAT_SEED,1,0);
    let ray=Ray3d::new(at+Vec3::Y*10.,Dir3::NEG_Y);
    let hit=pickup_hit(&t,ray,0.04);
    assert_eq!(hit,Some(Drop(1)));
    game_selection_press(&mut t,&mut e,hit,Vec2::ZERO);
    t.map.drops.remove(0);
    sync_drop_selection(&t,&mut e);
    assert_eq!(e.single_world(),Some(Drop(0)));
    t.map.drops.clear();
    sync_drop_selection(&t,&mut e);
    assert_eq!(e.single_world(),None);
}
