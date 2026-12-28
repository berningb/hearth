use super::*;
use crate::town_storage as storage;

pub(crate) fn selected(t: &Town) -> Option<usize> {
    t.selected.filter(|&i| {
        t.game_only
            && t.dock == Dock::Closed
            && t.tool == "Select"
            && t.map.objects.get(i).is_some_and(|o| storage::capacity(o) > 0)
    })
}

pub(super) fn setup(p: &mut ChildSpawnerCommands) {
    p.spawn((
        rect(24., 54., 320., 25.),
        filters::copy("Transfer items in direct control", 14., MUTED),
    ));
}
