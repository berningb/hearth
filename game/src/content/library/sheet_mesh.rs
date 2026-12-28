//! Opt-in export of the unscaled native preview geometry for reference sheets.
use super::*;
use bevy::render::{mesh::VertexAttributeValues, render_resource::PrimitiveTopology};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::Path,
};

/// Triangle records contain 9 world-space f32 values (little-endian) and 3 sRGB bytes.
fn triangles(
    out: &mut impl Write,
    mesh: &Mesh,
    world: Mat4,
    material: Option<&StandardMaterial>,
) -> io::Result<usize> {
    if mesh.primitive_topology() != PrimitiveTopology::TriangleList {
        return Ok(0);
    }
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return Ok(0);
    };
    let positions: Vec<_> = positions
        .iter()
        .map(|p| world.transform_point3(Vec3::from_array(*p)))
        .collect();
    let color = material
        .map_or(Color::WHITE, |m| m.base_color)
        .to_srgba()
        .to_u8_array();
    let reversed = world.determinant() < 0.;
    let mut emit = |a: usize, b: usize, c: usize| -> io::Result<usize> {
        let Some((&a, &b, &c)) = positions
            .get(a)
            .zip(positions.get(b))
            .zip(positions.get(c))
            .map(|((a, b), c)| (a, b, c))
        else {
            return Ok(0);
        };
        if !a.is_finite() || !b.is_finite() || !c.is_finite() || (b - a).cross(c - a) == Vec3::ZERO
        {
            return Ok(0);
        }
        let (b, c) = if reversed { (c, b) } else { (b, c) };
        let mut record = [0; 39];
        for (dst, v) in record[..36].chunks_exact_mut(4).zip(
            a.to_array()
                .into_iter()
                .chain(b.to_array())
                .chain(c.to_array()),
        ) {
            dst.copy_from_slice(&v.to_le_bytes());
        }
        record[36..].copy_from_slice(&color[..3]);
        out.write_all(&record)?;
        Ok(1)
    };
    let mut n = 0;
    let mut indices: Box<dyn Iterator<Item = usize>> = match mesh.indices() {
        Some(indices) => Box::new(indices.iter()),
        None => Box::new(0..positions.len()),
    };
    while let (Some(a), Some(b), Some(c)) = (indices.next(), indices.next(), indices.next()) {
        n += emit(a, b, c)?;
    }
    Ok(n)
}

pub(super) fn export(
    dir: &Path,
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
) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let mut geometry = BTreeMap::new();
    let names: Vec<_> = names().collect();
    for (root, id) in roots {
        let mut file = BufWriter::new(File::create(dir.join(format!("{id}.bin")))?);
        let mut n = 0;
        let mut textured = false;
        if let Some(key) = names.get(id).filter(|k| {
            matches!(
                k.rsplit('/').next().unwrap_or(k),
                "courser"
                    | "stag"
                    | "hen"
                    | "gobbler"
                    | "cat"
                    | "hare"
                    | "Hare"
                    | "bird"
                    | "pond_frog"
                    | "pond_turtle"
                    | "pond_perch"
                    | "pond_koi"
                    | "eel"
            )
        }) {
            let mut meshes = Assets::<Mesh>::default();
            let mut mats = Assets::<StandardMaterial>::default();
            for p in crate::town_fauna_art::library_animals::build(key, "", &mut meshes, &mut mats)
            {
                if let Some(mesh) = meshes.get(&p.m) {
                    n += triangles(&mut file, mesh, p.t.compute_matrix(), mats.get(&p.mat))?;
                }
            }
        }
        if n == 0 {
            for e in std::iter::once(root).chain(children.iter_descendants(root)) {
                let Ok((world, mesh, mat, finish)) = parts.get(e) else {
                    continue;
                };
                let Some(mesh) = meshes.get(&mesh.0) else {
                    continue;
                };
                let mat = mat
                    .and_then(|m| mats.get(&m.0))
                    .or_else(|| finish.and_then(|f| finishes.get(&f.0)).map(|f| &f.base));
                textured |= mat.is_some_and(|m| m.base_color_texture.is_some());
                n += triangles(&mut file, mesh, world.compute_matrix(), mat)?;
            }
        }
        file.flush()?;
        geometry.insert(
            id,
            serde_json::json!({"triangles": n, "textured": textured}),
        );
    }
    let tmp = dir.join("geometry.next.json");
    fs::write(&tmp, serde_json::to_vec(&geometry)?)?;
    fs::rename(tmp, dir.join("geometry.json"))
}

#[test]
fn encodes_world_triangles_and_base_color() {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
    );
    let mut bytes = Vec::new();
    let mat = StandardMaterial::from(Color::srgb_u8(20, 100, 180));
    let transform = Mat4::from_translation(Vec3::new(2., 3., 4.));
    assert_eq!(
        triangles(&mut bytes, &mesh, transform, Some(&mat)).unwrap(),
        1
    );
    assert_eq!(bytes.len(), 39);
    assert_eq!(&bytes[0..4], &2f32.to_le_bytes());
    assert_eq!(&bytes[24..28], &2f32.to_le_bytes());
    assert_eq!(&bytes[36..], &[20, 100, 180]);
}
