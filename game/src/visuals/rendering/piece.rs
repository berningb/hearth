use bevy::prelude::*;

#[derive(Clone)]
pub struct Piece {
    pub name: String,
    pub m: Handle<Mesh>,
    pub mat: Handle<StandardMaterial>,
    pub t: Transform,
}

impl Piece {
    pub fn place(&self, commands: &mut Commands, parent: Entity, offset: Vec3) -> Entity {
        let mut transform = self.t;
        transform.translation -= offset;
        commands
            .spawn((
                Mesh3d(self.m.clone()),
                MeshMaterial3d(self.mat.clone()),
                transform,
                ChildOf(parent),
            ))
            .id()
    }
}
