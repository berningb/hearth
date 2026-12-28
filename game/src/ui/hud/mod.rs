mod build;
mod inventory_panel;

pub use build::setup;
pub use inventory_panel::update_slots;

#[cfg(test)]
mod tests;

use super::*;
use bevy::ui::FocusPolicy;

#[derive(Component)]
pub struct LabelId(usize);
#[derive(Component)]
pub struct Slot(pub usize);
#[derive(Component)]
pub struct LootIndex(usize);
use inventory::LOOT_START;
const LOOT_ROWS: usize = 7;
const LOOT_WIDTH: f32 = 244.;
use inventory::CRATE_SLOT;
#[derive(Component)]
pub struct HealthTab(pub u8);
#[derive(Component)]
pub struct Viewer;
#[derive(Component)]
pub struct PanelArea;
#[derive(Resource)]
pub struct Icons([Handle<Image>; 16]);
const POCKET_ICON: usize = 13;
const CRATE_ICON: usize = 14;
const CART_ICON: usize = 15;

#[derive(Component)]
pub struct EquipSlot(pub usize);
#[derive(Component)]
pub struct DropOne;
#[derive(Component)]
pub struct Close;
#[derive(Component)]
pub struct Quick;
#[derive(Component)]
pub struct PackUi;
#[derive(Component)]
pub struct Dressing;
#[derive(Component)]
pub struct Limb(pub usize);
const CREAM: Color = Color::srgb(240./255.,232./255.,215./255.);
fn rgb(n: u32) -> Color {
    Color::srgb_u8((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
pub(crate) fn frame(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border: UiRect::all(Val::Px(1.)),
        ..rect(x, y, w, h)
    }
}
#[derive(Component)]
pub enum LayoutPart {
    YardLabel(usize),
    Panel,
    LootPanel,
    CrateTarget,
    LootRow(usize),
    LootIcon(usize),
    Branch(usize, bool),
    Outfit,
    BagView,
    Straps,
    Socket(usize),
    HeaderBand,
    LoadBar,
    LoadTrack,
    SelectedArt,
    Pane(bool, f32),
    Slide(f32, f32),
    BackButton,
    EmptyNearby,
    GridPane(bool),
    ParentPane,
    ParentCell(usize),
    ParentSocket(usize),
    BagCell(usize),
    PocketCell(usize),
    BagTab(usize),
    BagIcon(usize),
    Page(bool),
    Details(bool),
    BioTab, Bio, TraitBar(usize),
    TownTabs,
    YardClose,
    SheetHeader,
    NeedBar(usize),
    Pickup,
    Icon(usize),
    PackTip,
    Ghost,
    HandOverflow,
    Badge(usize),
    Meter(usize, f32),
    Equipped(usize),
    Viewer,
    Row(usize),
}
#[derive(Component)]
pub enum Caption {
    Bio(usize),
    Owner,
    DetailsTitle,
    SheetOwner,
    Need(usize),
    Wants,
    Pickup,
    Count(usize),
    Feedback,
    Dressings,
    Inspect,

    Limb(usize),
    Injury(usize),
    Selection,
    Condition(usize),
    LootName(usize),
    LootSource(usize),
    PocketHint,
    BagHint,
    SocketLabel(usize),
    ParentLabel(usize),
    PocketTitle,
    BagTitle,
    BagPage,
    PackTip,
    BagHover,
    Carry,
    LootHint,
    CrateTarget,
}

const GOLD: Color = Color::srgb(212./255.,174./255.,104./255.);
const MUTED: Color = Color::srgb(157./255.,168./255.,162./255.);
const INK: Color = Color::srgb(23./255.,29./255.,27./255.);
const GREEN: Color = Color::srgb(0.55, 0.89, 0.72);

pub(crate) fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x),
        top: Val::Px(y),
        width: Val::Px(w),
        height: Val::Px(h),
        ..default()
    }
}
pub(crate) fn label(s: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(s),
        bevy::ui::TextShadow {
            offset: Vec2::new(1., 1.),
            color: Color::BLACK,
        },
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(color),
        FocusPolicy::Pass,
    )
}
pub fn update(
    y: Res<Yard>,
    win: Single<&Window>,
    mut labels: Query<(&LabelId, &mut Text, &mut TextFont)>,
) {
    let [a, b, ..] = &y.f;
    for (id, mut text, mut font) in &mut labels {
        let size = (if id.0 == 3 { 15. } else { 18. }) * (win.width() / 1180.).min(1.);
        if font.font_size != size {
            font.font_size = size;
        }
        let val=match id.0{
 0=>format!("HEARTH   /   {} HP   |   Armor {}/5",a.hp,a.gear.count_ones()),
 1=>format!("{}   |   {} HP",if !win.focused{"Click yard to focus"}else if b.hp==0{"Victory   Resetting"}else if a.hp==0{"Defeat   Resetting"}else if y.live{"Duel    T  practice"}else{"Z  Waves    T  Duel"},b.hp),
 _ if a.weapon==1=>if y.aiming{if a.swing<=0.601{"Full draw   |   Release to shoot     RMB Cancel"}else{"Drawing...     RMB Cancel"}}else{"WASD Move   Shift Sprint   Hold LMB to draw   Release to fire   MMB Orbit   Tab Inventory   F Build   R Reset   Esc Menu"}.to_string(),
 _=>"WASD Move   Shift Sprint   Space Dash   LMB Strike   RMB Guard   MMB Orbit   Tab Inventory   F Build   Wheel Zoom   R Reset   Esc Menu".to_string()
 };
        let val = match id.0 {
            1 if y.waves.number > 0 => y.wave_status(),
            0 | 1 => {
                let f = &y.f[id.0];
                let mut details = f.summary();
                if let Some(action) = y.care.actions[id.0] {
                    details = format!("{}\n{}", action.status(), details);
                } else if y.care.interrupted[id.0] > 0. {
                    details = format!("Interrupted\n{}", details);
                } else if id.0 == 1 && y.care.retreat > 0. {
                    details = format!("Seeking safety\n{}", details);
                } else if y.care.mending[id.0] > 0. && f.loss == 0. {
                    details = format!("Recovering  +1 HP/s\n{}", details);
                }

                let suffix = if id.0 == 1 {
                    if f.weapon == 1 {
                        "   Bow [B]"
                    } else {
                        "   Axe [B]"
                    }
                } else {
                    ""
                };
                let val = format!(
                    "{val}{suffix}\nBlood {:.1}%   Loss {:.1}/s   |   Bandages {}",
                    f.blood, f.loss, f.bandages
                );
                if details.is_empty() {
                    val
                } else {
                    format!("{val}\n{details}")
                }
            }
            3 if y.inventory && y.health_tab => {
                "Drag a bandage to a limb    |    Click arrow to pull    |    Drag Rowan to turn"
                    .into()
            }
            3 if y.inventory => {
                "Tab  Close    |    Click Rowan to check health    |    Drag items to rearrange"
                    .into()
            }
            3 if y.fort.active => format!(
                "{}   |   Drag to build    C  Cycle    R  Rotate    X  Erase    F  Finish",
                y.fort.label()
            ),
            3 if y.armor_timer > 0. => y.armor_notice.clone(),
            3 if y.care.actions[0].is_some() => {
                if y.care.actions[0].is_some_and(care::Action::allows_walking) {
                    "Walk while bandaging   |   RMB to interrupt".into()
                } else {
                    "Stay still   |   Move or press H to interrupt".into()
                }
            }
            3 if a.weapon == 1 && a.arrows == 0 && !y.aiming => {
                "Out of arrows    |    Move near a loose arrow and press E    |    Tab  Inventory"
                    .into()
            }
            3 if a.weapon == care::BANDAGE => {
                if a.bandages == 0 {
                    "Out of bandages".into()
                } else if a.loss == 0. && !a.fractures.iter().any(|&severity| severity > 0.15) {
                    "No open wounds    |    Alt+wheel  Switch item".into()
                } else {
                    "LMB  Treat worst wound    |    H  Health".into()
                }
            }
            3 if a.weapon == 1 && y.aiming => {
                let charge = (a.charge * 20.).floor() as usize;
                format!(
                    "{}  [{}{}]  {:>3.0}% power   Release to fire   RMB cancel",
                    if a.charge >= 1. {
                        "FULL DRAW"
                    } else {
                        "Drawing  "
                    },
                    "=".repeat(charge),
                    "-".repeat(20 - charge),
                    a.charge * a.draw_strength() * 100.
                )
            }
            _ => val,
        };
        if text.0 != val {
            text.0 = val;
        }
    }
}
pub(crate) use crate::items::NAMES;
#[derive(Default)]
pub(crate) struct PanelDrag {
    pos: Option<Vec2>,
    grab: Option<Vec2>,
}
#[derive(Component)]
pub(crate) struct ActionPanel;
#[derive(Component)]
pub(crate) struct ActionLine(usize);
#[derive(Component)]
pub(crate) struct ActionText(usize);
pub fn actions(
    s: Res<town_pack::Session>,
    win: Single<&Window>,
    scale: Res<UiScale>,
    mut panel: Single<(&mut Node, &mut Visibility), With<ActionPanel>>,
    mut lines: Query<(&ActionLine, &mut BackgroundColor)>,
    mut texts: Query<(&ActionText, &mut Text)>,
) {
    let Some(menu) = s
        .menu
        .filter(|_| s.active && s.yard.inventory && !s.yard.health_tab)
    else {
        *panel.1 = Visibility::Hidden;
        return;
    };
    *panel.1 = Visibility::Visible;
    panel.0.height = Val::Px(menu.height());
    panel.0.left = Val::Px(menu.pos.x);
    panel.0.top = Val::Px(menu.pos.y);
    let p = win.cursor_position().unwrap_or_default() / scale.0 - menu.pos;
    for (i, mut bg) in &mut lines {
        bg.0 = if i.0 < 2 || menu.rows()[i.0 - 2].is_empty() {
            Color::NONE
        } else if (0.0..248.).contains(&p.x)
            && p.y >= 58.
            && ((p.y - 58.) / 34.) as usize == i.0 - 2
        {
            rgb(0x493e27)
        } else {
            rgb(0x202825)
        };
    }
    let item = &items::CATALOG[menu.item];
    for (i, mut value) in &mut texts {
        value.0 = match i.0 {
            0 => {
                let state = if menu.slot < LOOT_START {
                    s.yard.f[0].wear_at(menu.slot)
                } else {
                    s.yard.source_entry(menu.slot - LOOT_START).map_or(0, |n| n.wear)
                };
                value.0 = format!("{}  {}", item.name, items::status(menu.item, state));
                continue;
            }
            1 => item.inspect,
            k => menu.rows()[k - 2],
        }
        .into();
    }
}

