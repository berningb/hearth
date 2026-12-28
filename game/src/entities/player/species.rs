use crate::town::Object;

pub(crate) const GOBLIN: &str = "Workshop/Game/assets/goblin";
pub(crate) const GOBLIN_MODEL: &str = "workshop/game/assets/goblin";

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Species {
    #[default]
    Human,
    Goblin,
}

#[derive(Clone, Copy)]
pub(crate) struct Capabilities {
    pub outfits: bool,
    pub armor: bool,
    pub held_items: bool,
    pub horse_riding: bool,
}

const HUMANOID: Capabilities = Capabilities {
    outfits: true,
    armor: true,
    held_items: true,
    horse_riding: true,
};

pub(crate) struct Profile {
    pub species: Species,
    pub label: &'static str,
    pub placement_key: &'static str,
    pub model: &'static str,
    pub embedded_model: Option<&'static [u8]>,
    pub capabilities: Capabilities,
    pub sight_multiplier: f32,
    pub armor_scale: f32,
    pub built_in_staff: bool,
}

impl Profile {
    pub(crate) fn wear_outfit(&self) -> bool {
        crate::capabilities::resident_flag(self.placement_key, "wear_outfit", self.capabilities.outfits)
    }

    pub(crate) fn can_ride(&self) -> bool {
        crate::capabilities::resident_flag(self.placement_key, "ride", self.capabilities.horse_riding)
    }

    pub(crate) fn sight_multiplier(&self) -> f32 {
        crate::templates::number(self.placement_key, "sight_multiplier", self.sight_multiplier)
    }

    pub(crate) fn armor_scale(&self) -> f32 {
        crate::templates::number(self.placement_key, "armor_scale", self.armor_scale)
    }
}

const HUMAN: Profile = Profile {
    species: Species::Human,
    label: "Villager",
    placement_key: "Villager",
    model: "villager",
    embedded_model: None,
    capabilities: HUMANOID,
    sight_multiplier: 1.,
    armor_scale: 1.,
    built_in_staff: false,
};

const GOBLIN_PROFILE: Profile = Profile {
    species: Species::Goblin,
    label: "Goblin",
    placement_key: GOBLIN,
    model: GOBLIN_MODEL,
    embedded_model: Some(include_bytes!("../../../assets/models/characters/goblin/goblin.glb")),
    capabilities: Capabilities {
        outfits: false,
        ..HUMANOID
    },
    sight_multiplier: 1.15,
    armor_scale: 0.76,
    built_in_staff: true,
};

pub(crate) const PROFILES: &[Profile] = &[HUMAN, GOBLIN_PROFILE];

pub(crate) fn profile(species: Species) -> &'static Profile {
    PROFILES
        .iter()
        .find(|profile| profile.species == species)
        .expect("saved species must have a registered profile")
}

// Use the same resolved category as the build menu, including Workshop metadata.
pub(crate) static PEOPLE: crate::vault::Live<std::collections::HashMap<&'static str, Profile>> =
    crate::vault::Live::new(|| {
        crate::town_ui::categories::GROUPS.snapshot().iter()
            .filter(|(name, _)| *name == "People")
            .flat_map(|(_, keys)| keys.iter().copied())
            .filter(|&key| key != "Villager" && key != GOBLIN)
            .map(|key| (key, Profile {
                placement_key: key,
                model: crate::vault::intern(&key.to_ascii_lowercase()),
                label: key.rsplit('/').next().unwrap_or(key),
                ..HUMAN
            })).collect()
    });

fn person(key: &str) -> Option<&'static Profile> {
    // Only Workshop cards extend the native roster. Still resolve candidates
    // through PEOPLE so visibility, validation and category overrides apply.
    if !key.starts_with("Workshop/") {
        return None;
    }
    let requested = crate::workshop::card_metadata(key);
    if !requested.is_some_and(|card| card[1] == "People")
        && crate::town_ui::categories::category(key) != "People"
    {
        return None;
    }
    static KNOWN: std::sync::Mutex<Vec<&'static Profile>> = std::sync::Mutex::new(Vec::new());
    let profiles = PEOPLE.snapshot();
    let profile = profiles.get(key)?;
    let mut known = KNOWN.lock().unwrap();
    if let Some(old) = known.iter().find(|p| p.placement_key == key) { return Some(*old); }
    let p = Box::leak(Box::new(Profile { ..*profile }));
    known.push(p);
    Some(p)
}

pub(crate) fn for_placement(key: &str) -> Option<&'static Profile> {
    PROFILES.iter().find(|profile| profile.placement_key == key).or_else(|| person(key))
}

pub(crate) fn of(object: &Object) -> &'static Profile {
    if object.kind == "Villager" {
        if let Some(p) = object.resident_card.as_deref().and_then(|key| person(key)) {
            return p;
        }
    } else if let Some(species) = for_placement(&object.kind) {
        return species;
    }
    profile(object.species.unwrap_or(if object.goblin {
        Species::Goblin
    } else {
        Species::Human
    }))
}

pub(crate) fn town_joint(label: &str) -> &str {
    match label {
        "hood" => "head",
        "skull" => "body",
        "staff" => "armR",
        joint => joint,
    }
}

pub(crate) fn load_model(
    bytes: &[u8],
    meshes: &mut bevy::prelude::Assets<bevy::prelude::Mesh>,
    materials: &mut bevy::prelude::Assets<bevy::prelude::StandardMaterial>,
) -> Vec<crate::art::Piece> {
    let parts = crate::art::read(bytes, meshes, materials);
    let scene = gltf::Gltf::from_slice(bytes).unwrap();
    for (part, node) in parts.iter().zip(scene.nodes()) {
        let material = node.mesh().unwrap().primitives().next().unwrap().material();
        let pbr = material.pbr_metallic_roughness();
        let [r, g, b, a] = pbr.base_color_factor();
        let surface = materials.get_mut(&part.mat).unwrap();
        surface.base_color = bevy::prelude::Color::linear_rgba(r, g, b, a);
        surface.perceptual_roughness = pbr.roughness_factor();
        surface.metallic = pbr.metallic_factor();
    }
    parts
}

#[test]
fn npc_profiles_cover_model_gear_riding_and_legacy_saves() {
    let mut legacy = serde_json::to_value(Object::at("Villager", 0, 0, 0)).unwrap();
    legacy["goblin"] = true.into();
    let legacy: Object = serde_json::from_value(legacy).unwrap();
    assert_eq!(of(&legacy).model, GOBLIN_MODEL);
    let mut species = std::collections::HashSet::new();
    let mut models = std::collections::HashSet::new();
    let mut keys = std::collections::HashSet::new();
    for profile in PROFILES {
        assert!(species.insert(profile.species));
        assert!(models.insert(profile.model));
        assert!(keys.insert(profile.placement_key));
        assert_eq!(
            of(&Object::at(profile.placement_key, 0, 0, 0)).species,
            profile.species
        );
        assert!(profile.sight_multiplier.is_finite() && profile.sight_multiplier > 0.);
        if profile.capabilities.outfits || profile.built_in_staff {
            assert!(profile.capabilities.held_items && profile.capabilities.armor);
        }
    }
    assert!(of(&legacy).capabilities.horse_riding);
    assert!(!of(&legacy).capabilities.outfits);
    let parts = load_model(
        of(&legacy).embedded_model.unwrap(),
        &mut Default::default(),
        &mut Default::default(),
    );
    for joint in ["body", "head", "armL", "armR", "legL", "legR", "staff"] {
        assert!(
            parts
                .iter()
                .any(|part| part.name.split('_').nth(1) == Some(joint)),
            "{joint}"
        );
    }
}
