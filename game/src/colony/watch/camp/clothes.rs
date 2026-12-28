use super::*;
use crate::town_pack::book::garment_cost;

fn needs(p: &Person, id: usize) -> bool {
    p.equipment.gear & (1 << crate::items::armor_slot(id).unwrap()) == 0
}
fn unmet(m: &Map, p: &Person, id: usize) -> bool {
    let missing = m
        .objects
        .iter()
        .filter_map(beds::eligible)
        .filter(|q| needs(q, id))
        .count()
        + usize::from(needs(p, id));
    let available = if id == 7 {
        pile(m, 7) + pile(m, LEATHER_VEST) + pile(m, LINEN_SHIRT)
    } else { pile(m, id) };
    missing > available as usize
}
pub(super) fn assign(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>) -> bool {
    for id in [7, LEATHER_VEST, LINEN_SHIRT, 8] {
        if (id != 8 || !needs(p, 7)) && needs(p, id) && pile(m, id) > 0 && !busy(m, Wear(id)) {
            return local(m, p, r, Wear(id));
        }
    }
    if p.craft_priority == 0 || p.crafting == 0 { return false; }
    // Finish outfits before issuing another torso piece.
    let partial = (!needs(p, 7) && needs(p, 8))
        || m.objects
            .iter()
            .filter_map(beds::eligible)
            .any(|q| !needs(q, 7) && needs(q, 8));
    let priority = if partial { [8, 7] } else { [7, 8] };
    let leather = pile(m, LEATHER);
    let Some(slot) = priority.into_iter().find(|&id| unmet(m, p, id)
        && (id != 8 || leather >= 2 && pile(m, BONE) >= 2)) else { return false };
    let id = match slot {
        7 if leather >= 3 && pile(m, BONE) >= 3 => 7,
        7 if leather >= 2 => LEATHER_VEST,
        7 => LINEN_SHIRT,
        _ => slot,
    };
    if !m.objects.iter().any(|o| o.kind == "Table") {
        return setup(m, p, r, taken, "Table");
    }
    if !held(p, NEEDLE) {
        return request(m, p, r, taken, NEEDLE);
    }
    for &(material, count) in garment_cost(id).unwrap() {
        if matches!(material, CLOTH | STRING) && pile(m, material) < u32::from(count) {
            return make(m, p, r, taken, material);
        }
    }
    if busy(m, Make(id)) || !ready(m, id) {
        return false;
    }
    if !Make(id).permitted(p) || !tools::equip_tool(p, NEEDLE) {
        return false;
    }
    for o in m
        .objects
        .iter()
        .filter(|o| o.kind == "Table" && o.relocate_to.is_none())
    {
        if let Some(path) = r.cooking_path(m, p.position, o) {
            p.assign(Job {
                at: o.pos(),
                action: Camp(Make(id)),
            });
            p.path = path;
            return true;
        }
    }
    false
}
fn ready(m: &Map, id: usize) -> bool {
    m.objects
        .iter()
        .any(|o| o.kind == "Table" && o.relocate_to.is_none())
        && garment_cost(id).is_some_and(|c| c.iter().all(|&(k, n)| pile(m, k) >= u32::from(n)))
}
pub(super) fn sew(m: &mut Map, p: &mut Person, id: usize, at: IVec2) {
    if !m.objects.iter().any(|o| {
        o.kind == "Table"
            && o.pos() == at
            && o.relocate_to.is_none()
            && cooking::within_reach(cooking::position(m, o), p.position)
    }) {
        return;
    }
    if !ready(m, id) || !p.equipment.work_use(NEEDLE) {
        return;
    }
    for &(k, n) in garment_cost(id).unwrap() {
        spend(m, k, n);
    }
    put(m, id, 1, 3);
    p.crafting = (p.crafting + 1).min(20);
}
pub(super) fn wear(m: &mut Map, p: &mut Person, id: usize) {
    if !needs(p, id) {
        return;
    }
    let Some(i) = ground(m, id, base(m)) else {
        return;
    };
    let mut f = crate::Fighter::new(0.);
    p.equipment.apply(&mut f);
    if f.wear_looted_armor(
        m.drops[i].loot.clone(),
        crate::town_pack::TownLoot::Ground(i),
    )
    .is_some()
    {
        p.equipment.sync(&f);
        m.drops.remove(i);
    }
}
