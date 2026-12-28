//! Live vault library. Never open paths from saves.
use crate::art::{self, Piece};
use bevy::prelude::*;
use std::collections::HashMap;

// Display metadata for discovered models. Keys never select a filesystem path.
type CardMap = HashMap<String, [String; 2]>;
fn parse_cards(bytes: &[u8]) -> CardMap {
    let mut rows: CardMap = serde_json::from_slice(bytes).unwrap_or_default();
    rows.retain(|key, [title, category]| {
        key.strip_prefix("Workshop/Game/assets/")
            .is_some_and(|stem| {
                !stem.is_empty()
                    && stem.len() <= 64
                    && stem.bytes().all(|c| {
                        c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_' || c == b'-'
                    })
            })
            && !title.trim().is_empty()
            && title.len() <= 70
            && title
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b" '().-".contains(&c))
            && !category.is_empty()
            && category.len() <= 64
    });
    rows
}
pub(crate) fn card_metadata(key: &str) -> Option<&'static [String; 2]> {
    CARDS.snapshot().get(key).copied()
}
pub(crate) static CARDS: crate::vault::Live<HashMap<String, &'static [String; 2]>> =
    crate::vault::Live::new(|| {
        let rows = library_root()
            .and_then(|root| read_local(&root.join("Game/cards.json"), 1024 * 1024))
            .map(|data| parse_cards(&data))
            .unwrap_or_default();
        rows.into_iter()
            .map(|(key, row)| (key, crate::vault::permanent(row)))
            .collect()
    });
#[test]
fn workshop_metadata_uses_stable_ids_and_valid_labels() {
    let rows = parse_cards(br#"{"Workshop/Game/assets/fixture":["Amber Cub","Animals"],"Workshop/Game/assets/../x":["No","Animals"],"Workshop/Game/assets/x":["<>","Animals"]}"#);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows["Workshop/Game/assets/fixture"][0], "Amber Cub");
    assert!(parse_cards(b"broken").is_empty());
}

pub const SLOTS: [(&str, &str); 4] = [
    ("Studio 1", "crate"),
    ("Studio 2", "vase"),
    ("Studio 3", "chair"),
    ("Studio 4", "rock"),
];

use std::{
    io::Read,
    path::{Path, PathBuf},
};

fn discover(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = dir.read_dir() else { return };
    for entry in entries.flatten() {
        let Ok(ty) = entry.file_type() else { continue };
        let path = entry.path();
        if ty.is_dir() {
            discover(root, &path, out);
        } else if ty.is_file()
            && path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("glb"))
        {
            out.push(path.strip_prefix(root).unwrap().to_owned());
        }
    }
}

const MODEL_BYTES: u64 = 16 * 1024 * 1024;

// Native kits require their original named nodes for joint and prop lookups.
pub(crate) fn native(name: &str, embedded: &'static [u8]) -> std::borrow::Cow<'static, [u8]> {
    let fallback = std::borrow::Cow::Borrowed(embedded);
    let Some(bytes) = vault_model(name) else {
        return fallback;
    };
    if bytes == embedded {
        return std::borrow::Cow::Owned(bytes);
    }
    let compatible = std::panic::catch_unwind(|| {
        let scene = valid(&bytes, false)?;
        let old = gltf::Gltf::from_slice(embedded).ok()?;
        Some(
            scene
                .nodes()
                .map(|n| n.name())
                .eq(old.nodes().map(|n| n.name())),
        )
    })
    .ok()
    .flatten()
    .unwrap_or(false);
    if compatible {
        std::borrow::Cow::Owned(bytes)
    } else {
        warn!("Incompatible vault rig {name}, retaining native kit");
        fallback
    }
}

fn model_bytes(path: &Path) -> Option<Vec<u8>> {
    read_local(path, MODEL_BYTES)
}

pub fn library_root() -> Option<PathBuf> {
    std::env::var_os("HEARTH_LIBRARY")
        .map(PathBuf::from)
        .or_else(|| {
            let source = Path::new(env!("CARGO_MANIFEST_DIR")).parent()?.canonicalize().ok()?;
            Some(source.join("Concept Vault/Library"))
        })
}

// Reject oversized and non-regular files. Limit the read even if a local file grows.
pub(crate) fn read_local(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let metadata = path.symlink_metadata().ok()?;
    if !metadata.is_file() || metadata.len() > limit {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(limit.checked_add(1)?)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= limit).then_some(bytes)
}

// Stable relative IDs survive reordering. Cards and editor actions share these strings.
pub static LIBRARY: crate::vault::Live<Vec<(String, PathBuf)>> =
    crate::vault::Live::new(|| scan(&Default::default()));

pub(crate) fn refresh(changed: &std::collections::HashSet<PathBuf>) {
    let old = LIBRARY.snapshot();
    let valid = old
        .iter()
        .filter(|(_, path)| !changed.contains(path))
        .map(|(_, path)| path.as_path())
        .collect();
    LIBRARY.replace(scan(&valid));
}
fn stable_ids(root: &Path) -> HashMap<String, String> {
    read_local(&root.join("stable-ids.json"), 1024 * 1024)
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub(crate) fn vault_model(name: &str) -> Option<Vec<u8>> {
    let stem = name.replace('\\', "/");
    let stem = stem.strip_suffix(".glb").unwrap_or(&stem);
    let key = if let Some(rest) = stem.strip_prefix("meadow/") {
        let family = if rest.starts_with("rock") {
            "rock"
        } else if rest.starts_with("sedge") {
            "Grass - Sedge"
        } else {
            "flowers"
        };
        format!("Workshop/Meadow/{family}/{rest}")
    } else {
        format!("Workshop/Game/assets/{stem}")
    };
    LIBRARY
        .snapshot()
        .iter()
        .find(|(id, _)| id == &key)
        .and_then(|(_, path)| model_bytes(path))
}

fn scan(unchanged: &std::collections::HashSet<&Path>) -> Vec<(String, PathBuf)> {
    let Some(root) = library_root() else {
        return vec![];
    };
    let ids = stable_ids(&root);
    let mut files = Vec::new();
    discover(&root, &root, &mut files);
    files.sort();
    files
        .into_iter()
        .filter_map(|rel| {
            let rel_fwd = rel.to_str()?.replace('\\', "/");
            let key = ids.get(&rel_fwd).cloned().unwrap_or_else(|| {
                format!(
                    "Workshop/{}",
                    rel.with_extension("").to_str().unwrap_or("").replace('\\', "/")
                )
            });
            if key == "Workshop/" {
                return None;
            }
            if !crate::vault::visible(&key) {
                return None;
            }
            let path = root.join(rel);
            if !unchanged.contains(path.as_path()) {
                let bytes = model_bytes(&path)?;
                std::panic::catch_unwind(|| valid(&bytes, false)).ok()??;
            }
            Some((key, path))
        })
        .take(1400)
        .collect()
}

fn file(name: &str) -> Option<Vec<u8>> {
    let path = std::env::current_exe()
        .ok()?
        .parent()?
        .join("HearthPack")
        .join(name);
    read_local(&path, MODEL_BYTES)
}

pub fn texture(name: &str) -> Option<Image> {
    let b = library_root()
        .and_then(|root| {
            ["Textures", "Icons", "Game/assets"]
                .into_iter()
                .find_map(|dir| read_local(&root.join(dir).join(name), MODEL_BYTES))
        })
        .or_else(|| file(name))?;
    if b.get(0..8)? != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    for i in [16, 20] {
        let size = u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?);
        if !(1..=2048).contains(&size) {
            return None;
        }
    }
    let image = Image::from_buffer(
        &b,
        bevy::image::ImageType::Extension("png"),
        bevy::image::CompressedImageFormats::NONE,
        true,
        bevy::image::ImageSampler::nearest(),
        bevy::render::render_asset::RenderAssetUsages::default(),
    )
    .ok()?;
    info!("Workshop loaded {name}");
    Some(image)
}

fn valid(data: &[u8], actor: bool) -> Option<gltf::Gltf> {
    let scene = gltf::Gltf::from_slice(data).ok()?;
    let blob = scene.blob.as_deref()?;
    if scene.buffers().count() != 1
        || scene.buffers().next()?.length() > blob.len()
        || !(1..=2048).contains(&scene.nodes().count())
    {
        return None;
    }
    let mut joints = [false; 6];
    let mut total = 0;
    for node in scene.nodes() {
        if node.children().next().is_some()
            || !node
                .transform()
                .matrix()
                .iter()
                .flatten()
                .all(|v| v.is_finite())
        {
            return None;
        }
        let name = node.name()?;
        if actor {
            let key = name.strip_prefix("villager_")?.split('_').next()?;
            let i = ["body", "head", "armL", "armR", "legL", "legR"]
                .iter()
                .position(|&s| s == key)?;
            joints[i] = true;
        }
        let mesh = node.mesh()?;
        let mut prims = mesh.primitives();
        let p = prims.next()?;
        if prims.next().is_some() || p.mode() != gltf::mesh::Mode::Triangles {
            return None;
        }
        let r = p.reader(|_| Some(blob));
        let pos = r.read_positions()?;
        let count = pos.len();
        total += count;
        if count == 0
            || total > 500_000
            || r.read_normals()?.len() != count
            || !pos.flatten().all(|v| v.is_finite() && v.abs() < 1000.)
            || !r.read_normals()?.flatten().all(f32::is_finite)
        {
            return None;
        }
        if let Some(ids) = r.read_indices() {
            let mut ids = ids.into_u32();
            if ids.len() == 0 || ids.len() % 3 != 0 || ids.any(|i| i as usize >= count) {
                return None;
            }
        } else if count % 3 != 0 {
            return None;
        }
    }
    if actor && !joints.into_iter().all(|j| j) {
        return None;
    }
    Some(scene)
}

pub fn load(
    models: &mut HashMap<String, Vec<Piece>>,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) {
    for (key, path) in LIBRARY.snapshot().iter() {
        if models.contains_key(&key.to_ascii_lowercase()) {
            continue;
        }
        let pieces = model_bytes(path)
            .and_then(|bytes| {
                let scene = std::panic::catch_unwind(|| valid(&bytes, false)).ok()??;
                let parts = art::read(&bytes, meshes, mats);
                for (part, node) in parts.iter().zip(scene.nodes()) {
                    let pbr = node
                        .mesh()?
                        .primitives()
                        .next()?
                        .material()
                        .pbr_metallic_roughness();
                    let [r, g, b, a] = pbr.base_color_factor();
                    let mat = mats.get_mut(&part.mat)?;
                    mat.base_color = Color::linear_rgba(r, g, b, a);
                    mat.perceptual_roughness = pbr.roughness_factor();
                    mat.metallic = pbr.metallic_factor();
                }
                Some(parts)
            })
            .unwrap_or_else(|| models["crate"].clone());
        models.insert(key.to_ascii_lowercase(), pieces);
    }
    info!("Workshop library: {} models", LIBRARY.snapshot().len());
    for (key, fallback) in SLOTS.into_iter().chain([("Villager", "villager")]) {
        let actor = key == "Villager";
        let name = format!("{}.glb", key.replace(' ', "").to_lowercase());
        let pieces = file(&name)
            .and_then(|bytes| {
                let Some(scene) = std::panic::catch_unwind(|| valid(&bytes, actor))
                    .ok()
                    .flatten()
                else {
                    warn!("Invalid Workshop model {name}, using built-in art");
                    return None;
                };
                let pieces = art::read(&bytes, meshes, mats);
                for (part, node) in pieces.iter().zip(scene.nodes()) {
                    let pbr = node
                        .mesh()?
                        .primitives()
                        .next()?
                        .material()
                        .pbr_metallic_roughness();
                    let [r, g, b, a] = pbr.base_color_factor();
                    let m = mats.get_mut(&part.mat)?;
                    m.base_color = Color::linear_rgba(r, g, b, a);
                    m.perceptual_roughness = pbr.roughness_factor();
                    m.metallic = pbr.metallic_factor();
                }
                info!("Workshop loaded {name} ({} parts)", pieces.len());
                Some(pieces)
            })
            .unwrap_or_else(|| models[fallback].clone());
        models.insert(key.to_ascii_lowercase(), pieces);
    }
}

#[test]
fn loose_workshop_files_load_without_receipts_within_size_limit() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/models/characters/villager/villager.glb");
    let bytes = include_bytes!("../../../assets/models/characters/villager/villager.glb");
    assert_eq!(
        read_local(&path, bytes.len() as u64).as_deref(),
        Some(&bytes[..])
    );
    assert!(read_local(&path, bytes.len() as u64 - 1).is_none());
    assert!(read_local(path.parent().unwrap(), MODEL_BYTES).is_none());
}

#[test]
fn workshop_validates_rig_and_rejects_broken_models() {
    let person = include_bytes!("../../../assets/models/characters/villager/villager.glb");
    assert!(valid(person, true).is_some());
    assert!(valid(include_bytes!("../../../assets/models/terrain/rocks/rocks.glb"), false).is_some());
    assert!(valid(include_bytes!("../../../assets/models/terrain/rocks/rocks.glb"), true).is_none());
    assert!(valid(&person[..128], false).is_none());
}

#[test]
fn library_cards_place_and_round_trip() {
    use crate::{
        items,
        town::{Map, Object},
        town_icons::Icons,
    };
    if let Ok(count) = std::env::var("HEARTH_EXPECT_MODELS") {
        assert_eq!(LIBRARY.snapshot().len(), count.parse::<usize>().unwrap());
    }
    let icons = Icons::default();
    let mut map = Map::blank(32);
    for (key, id) in items::CARDS.iter() {
        assert!(icons.rect(key).is_some(), "{key}");
        map.place(Object::at(key, 0, 0, 0));
        let d = map.drops.last().unwrap();
        assert!(d.valid() && d.loot.item == *id, "{key}");
    }
    assert!(map.objects.is_empty());
    assert_eq!(map.drops.len(), items::CARDS.len());
    for (key, _) in LIBRARY.snapshot().iter() {
        assert!(icons.rect(key).is_some());
        let index = map.place(Object::at(key, 1, 1, 0)).unwrap();
        assert_eq!(map.objects[index].kind, *key);
        let saved = serde_json::to_vec(&map).unwrap();
        assert_eq!(
            serde_json::from_slice::<Map>(&saved).unwrap().objects[index].kind,
            *key
        );
        map.objects.clear();
    }
    let saved = serde_json::to_vec(&map).unwrap();
    assert_eq!(
        serde_json::from_slice::<Map>(&saved).unwrap().drops,
        map.drops
    );
}
