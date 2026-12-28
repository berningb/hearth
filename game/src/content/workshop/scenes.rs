//! Read-only snapshot of the unscaled Build studio, including procedural walls.
use super::*;
use serde_json::json;
pub(super) fn export(
    roots: impl Iterator<Item = (Entity, usize)>,
    children: &Query<&Children>,
    parts: &Query<(
        &GlobalTransform,
        &Mesh3d,
        Option<&MeshMaterial3d<StandardMaterial>>,
        Option<&MeshMaterial3d<Finish>>,
    )>,
    meshes: &Assets<Mesh>,
    mats: &Assets<StandardMaterial>,
    finishes: &Assets<Finish>,
) -> std::io::Result<()> {
    let Some(root) = crate::workshop::library_root() else {
        return Ok(());
    };
    let dir = root.join("HearthBuild");
    std::fs::create_dir_all(&dir)?;
    let mut models = json!({});
    let mut geometry = Vec::new();
    let mut ids = std::collections::HashMap::new();
    let names: Vec<_> = names().collect();
    for (id, i) in roots {
        if names.get(i).is_some_and(|s| s.starts_with("Workshop/")) {
            continue;
        }
        let mut list = Vec::new();
        for e in std::iter::once(id).chain(children.iter_descendants(id)) {
            let Ok((world, mesh, mat, finish)) = parts.get(e) else {
                continue;
            };
            let Some(m) = meshes.get(&mesh.0) else {
                continue;
            };
            let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(pos)) =
                m.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                continue;
            };
            let index = *ids.entry(mesh.0.id()).or_insert_with(|| {
                let indices = m.indices().map(|x| x.iter().collect::<Vec<_>>());
                let normals = match m.attribute(Mesh::ATTRIBUTE_NORMAL) {
                    Some(bevy::render::mesh::VertexAttributeValues::Float32x3(n)) => Some(n),
                    _ => None,
                };
                geometry.push(json!([pos, normals, indices]));
                geometry.len() - 1
            });
            let color = mat
                .and_then(|x| mats.get(&x.0))
                .or_else(|| finish.and_then(|x| finishes.get(&x.0)).map(|x| &x.base))
                .map_or(Color::WHITE, |x| x.base_color)
                .to_srgba()
                .to_u8_array();
            list.push(json!([
                index,
                world.compute_matrix().to_cols_array(),
                color
            ]));
        }
        models[i.to_string()] = json!(list);
    }
    let mut motion = crate::town_fauna_art::workshop_motion::clips();
    for (k, v) in crate::town_land::workshop_people::clips()
        .as_object()
        .unwrap()
    {
        motion[k] = v.clone();
    }
    let by_key = scene_keys();
    let data =
        json!({"byKey":by_key,"models":models,"geometry":geometry,"motion":motion,"columns":COLS});
    std::fs::write(dir.join("scenes.next"), serde_json::to_vec(&data)?)?;
    std::fs::rename(dir.join("scenes.next"), dir.join("scenes.json"))
}

// A library import can shift atlas coordinates before the next snapshot.
fn scene_keys() -> std::collections::BTreeMap<String, u64> {
    let data = browser_catalog::catalog(&Icons::default());
    data["cards"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|card| card["file"].is_null())
        .map(|card| {
            let i = card["y"].as_u64().unwrap() * COLS as u64 + card["x"].as_u64().unwrap();
            (card["key"].as_str().unwrap().to_owned(), i)
        })
        .collect()
}

#[test]
fn scene_keys_preserve_pickup_and_build_identity() {
    let keys = scene_keys();
    let icons = Icons::default();
    for key in [
        "Wall",
        "Lantern",
        "Pickup Whole koi",
        "Pickup Whole perch",
        "Pickup Bow",
    ] {
        let rect = icons.rect(key).unwrap();
        assert_eq!(
            keys[key],
            (rect.min.y as u64 / TILE as u64) * COLS as u64 + rect.min.x as u64 / TILE as u64
        );
    }
    assert_ne!(keys["Pickup Whole koi"], keys["Pickup Bow"]);
}
