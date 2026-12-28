use super::*;

// Find the first plank in the approach corridor, not one behind the victim.
// Use normal navigation to reach the neighboring cell, including slope and door checks.
pub(super) fn obstruction(m: &Map, from: Vec3, target: Vec3) -> Option<(usize, Vec3)> {
    let segment = target.xz() - from.xz();
    let len = segment.length();
    if len < 0.8 { return None; }
    let dir = segment / len;
    m.objects.iter().enumerate()
        .filter(|(_, o)| o.level == 0 && o.group == 0 && !o.decor && o.mine_floor.is_none()
            && o.build_step.is_none() && o.breach_hits < 3
            && matches!(o.kind.as_str(), "Palisade" | "Fence" | "Fence Gate" | "Gate"))
        .flat_map(|(index, o)| o.tiles().map(move |tile| {
            let at = tile.as_vec2() + Vec2::splat(0.5);
            let pos = at + o.offset().xz();
            (index, vec3(pos.x, m.base(o), pos.y))
        }))
        .filter(|(_, at)| {
            let offset = at.xz() - from.xz();
            let along = offset.dot(dir);
            along > 0. && along < len && offset.perp_dot(dir).abs() <= 0.62
        })
        .min_by(|a,b| a.1.distance_squared(from).total_cmp(&b.1.distance_squared(from)))
}

pub(super) fn chop(m: &mut Map, p: &mut Person, index: usize, at: Vec3, dt: f32) {
    let delta = at - p.position;
    p.heading = delta.x.atan2(delta.z);
    p.path.clear();
    p.delay = 0.;
    if p.progress <= 0. { p.progress = 1.; }
    let before = p.progress;
    p.progress = (before - dt / 2.25).max(0.);
    if before > crate::pose::MELEE_CONTACT && p.progress <= crate::pose::MELEE_CONTACT {
        m.objects[index].breach_hits += 1;
    }
}
