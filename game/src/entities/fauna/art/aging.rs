//! Silver older animals without editing shared materials or the rig.
use super::*;
use crate::{
    town_fauna::{creatures, life},
    town_fish::Catch,
    town_land::CreatureRoot,
};
use std::collections::HashMap;

#[derive(Component)]
pub(super) struct Silvered(Vec<(Entity, Handle<StandardMaterial>)>);

pub(super) fn coats(
    mut commands: Commands,
    town: Res<Town>,
    roots: Query<
        (
            Entity,
            Option<&PickRoot>,
            Option<&CreatureRoot>,
            Option<&Catch>,
            Option<&crate::town_fish::FishStats>,
            Option<&Silvered>,
        ),
        Or<(With<PickRoot>, With<CreatureRoot>, With<Catch>)>,
    >,
    children: Query<&Children>,
    mut parts: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cache: Local<HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>>>,
) {
    let map = &town.map;
    for (root, herd, creature, catch, stats, silver) in &roots {
        let old = if let Some(id) = herd {
            map.colony.fauna.animals.get(id.0).is_some_and(life::old)
        } else if let Some(id) = creature {
            id.object(map)
                .and_then(|o| o.animal_life.as_deref())
                .is_some_and(creatures::Life::old)
        } else if let Some(c) = catch {
            if c.rod_target() {
                stats.copied().unwrap_or_else(|| c.stats_at(map)).stage() == "Old"
            } else {
                creatures::aquatic(map, c.key).is_some_and(creatures::Life::old)
            }
        } else {
            false
        };
        if let Some(originals) = silver {
            // A herd actor may be recycled when another animal leaves the map.
            if !old {
                for (id, original) in &originals.0 {
                    if let Ok(mut part) = parts.get_mut(*id) {
                        part.0 = original.clone();
                    }
                }
                commands.entity(root).remove::<Silvered>();
            }
        } else if old {
            let mut originals = Vec::new();
            for id in std::iter::once(root).chain(children.iter_descendants(root)) {
                let Ok(mut part) = parts.get_mut(id) else {
                    continue;
                };
                let key = part.0.id();
                if !cache.contains_key(&key) {
                    let Some(mut mat) = materials.get(key).cloned() else {
                        continue;
                    };
                    mat.base_color = mat.base_color.mix(&Color::srgb(0.78, 0.76, 0.70), 0.27);
                    cache.insert(key, materials.add(mat));
                }
                originals.push((id, part.0.clone()));
                part.0 = cache[&key].clone();
            }
            commands.entity(root).insert(Silvered(originals));
        }
    }
}
