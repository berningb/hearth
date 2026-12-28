//! Convert each GLB node directly to render assets without staging a second scene.
use super::Piece;
use bevy::prelude::*;
use bevy::render::{
    mesh::Indices, render_asset::RenderAssetUsages, render_resource::PrimitiveTopology,
};

pub fn read(
    data: &[u8],
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) -> Vec<Piece> {
    let scene = gltf::Gltf::from_slice(data).unwrap();
    let mut out = Vec::with_capacity(scene.nodes().len());
    for node in scene.nodes() {
        let name = node.name().unwrap().to_owned();
        let model = node.mesh().unwrap();
        let primitive = model.primitives().next().unwrap();
        let reader = primitive.reader(|_| scene.blob.as_deref());
        let positions = reader.read_positions().unwrap().collect::<Vec<_>>();
        let normals = reader.read_normals().unwrap().collect::<Vec<_>>();
        let indices = reader.read_indices().map(|i| i.into_u32().collect());
        let transform = node.transform().matrix();
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        if name == "earthblock" {
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_UV_0,
                positions
                    .iter()
                    .map(|p| [p[0] + 0.5, p[2] + 0.5])
                    .collect::<Vec<_>>(),
            );
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        if let Some(indices) = indices {
            mesh.insert_indices(Indices::U32(indices));
        }
        let color = name
            .split('_')
            .find_map(|s| {
                if s.len() == 6 {
                    Srgba::hex(s).ok()
                } else {
                    None
                }
            })
            .unwrap_or(Srgba::WHITE);
        let mat = mats.add(StandardMaterial {
            base_color: color.into(),
            perceptual_roughness: 0.85,
            ..default()
        });
        let t = Transform::from_matrix(Mat4::from_cols_array_2d(&transform));
        out.push(Piece {
            name,
            m: meshes.add(mesh),
            mat,
            t,
        });
    }
    out
}
