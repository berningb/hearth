use crate::art::Piece;
use bevy::prelude::*;
use std::collections::HashMap;

pub(crate) use hearth_fixtures::collider;

pub(super) fn load(
    models: &mut HashMap<String, Vec<Piece>>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    hearth_fixtures::load(models, meshes, materials, |meshes, materials| {
        crate::art::read(
            &crate::workshop::native("tanning_rack.glb", include_bytes!("../../../assets/models/furnishings/tanning_rack/tanning_rack.glb")),
            meshes, materials,
        )
    });
}
