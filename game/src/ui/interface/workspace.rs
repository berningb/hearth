use super::*;
use std::collections::{HashMap, HashSet};

const PANES: &[(&str, &str)] = &[
    ("assets", "Asset library   Tab"), ("tools", "Build tools"),
    ("home", "Maps"), ("options", "Weather button"),
    ("floor", "Floor controls"), ("zoom", "View controls"),
    ("layers", "Layers"), ("weather", "Weather"),
    ("building", "Building"), ("context", "Selection"),
    ("actions", "Actions and hints"), ("terrain", "Terrain"), ("paint", "Paint"),
];

#[derive(Component)]
pub(crate) struct Chooser;
#[derive(Component)]
pub(crate) struct CloseCorner(&'static str);

pub(super) fn chooser(root: &mut ChildSpawnerCommands, atlas: &Handle<Image>) {
    // Keep recovery available even with every movable panel hidden.
    root.spawn((Node {right: Val::Px(EDGE), left: Val::Auto,
        ..rect(0., EDGE, 54., 54.)}, panel(), ZIndex(5)))
        .with_children(|bar| tool(bar, atlas, rect(8.,8.,38.,38.), Action::Panels, 18, ""));
    root.spawn((Chooser, Node {right: Val::Px(EDGE), left: Val::Auto, display: Display::None,
        ..rect(0., TOP, 216., 540.)}, panel(), ZIndex(6), FocusPolicy::Block))
        .with_children(|p| {
            p.spawn((text("Panels", 19., INK), rect(16., 12., 178., 26.)));
            for (i, &(id, label)) in PANES.iter().enumerate() {
                let y = 46. + 35. * i as f32 + if i >= 8 { 24. } else { 0. };
                button(p, rect(12., y, 192., 31.), Action::TogglePane(id), label);
            }
            p.spawn((text("When relevant", 13., MUTED), rect(16.,328.,184.,22.)));
        });
}

impl Library {
    pub(super) fn pane_enabled(&self, id: &str) -> bool {
        match id {
            "layers" => self.layers_open,
            "weather" => self.weather_open,
            _ => !self.desk.hidden.contains(id),
        }
    }
    pub(super) fn toggle_pane(&mut self, id: &'static str) {
        match id {
            "layers" => self.layers_open = !self.layers_open,
            "weather" => self.weather_open = !self.weather_open,
            _ => if !self.desk.hidden.remove(id) { self.desk.hidden.insert(id); },
        }
    }
    pub(crate) fn toggle_assets(&mut self) {
        if self.collapsed {
            self.collapsed = false;
            self.desk.hidden.remove("assets");
        } else {
            self.toggle_pane("assets");
        }
    }
}

#[derive(Component)]
pub(crate) struct Pane {
    id: &'static str,
    original: Option<(Node, i32)>,
}
impl Pane {
    pub(super) fn new(id: &'static str) -> Self {
        Self { id, original: None }
    }
}
#[derive(Component)]
pub(crate) struct Card {
    tab:usize, index:usize, key:&'static str, terms:String, pickup:bool, variant:bool, badge:bool, back:bool
}
impl Card {
    pub(super) fn new(tab:usize,index:usize,key:&'static str,page:&categories::MenuPage)->Self {
        let label=crate::vault::label(key).or_else(||crate::templates::title(key))
            .or_else(||crate::capabilities::display(key)).unwrap_or_else(||card_label(key));
        Self {tab,index,key, terms:format!("{} {} {} {}",label,key,page.title,SECTIONS[page.section])
            .replace(['_', '/','-']," ").to_lowercase(),
            pickup:items::pickup(key).is_some(),
            badge:matches!(page.cards[index], MenuCard::Variants(..)),
            variant:matches!(page.cards[index], MenuCard::Variants(..)) ||
                matches!(page.cards.get(index+1),Some(MenuCard::Variants(parent,_)) if *parent==key) ||
                crate::capabilities::variant_of(key).is_some(),
            back:matches!(page.cards[index],MenuCard::Back(..))}
    }
    fn matches(&self,tab:usize,query:&str,filter:usize)->bool {
        if query.is_empty() && filter==0 {return self.tab==tab}
        !self.back && query.split_whitespace().all(|word| self.terms.contains(word))
            && match filter {1=>self.pickup,2=>self.key.starts_with("Workshop/") && !self.pickup,3=>self.variant,_=>true}
    }
}

#[derive(Clone, Copy)]
struct Drag {
    id: &'static str,
    start: Vec2,
    bounds: Rect,
    minimum: f32,
    edge: i8,
}
impl Drag {
    fn geometry(self, point: Vec2, screen: Vec2) -> [f32; 3] {
        let delta = point - self.start;
        let mut pos = self.bounds.min;
        let mut width = self.bounds.width();
        match self.edge {
            -1 => {
                pos.x = (pos.x + delta.x).clamp(0., (self.bounds.max.x - self.minimum).max(0.));
                width = self.bounds.max.x - pos.x;
            }
            1 => {
                width = (width + delta.x).clamp(self.minimum, (screen.x - pos.x).max(self.minimum))
            }
            _ => pos += delta,
        }
        pos = pos.clamp(
            Vec2::ZERO,
            (screen - vec2(width, self.bounds.height())).max(Vec2::ZERO),
        );
        [pos.x, pos.y, width]
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Layout {
    positions: HashMap<String, [f32; 3]>,
    hidden: Vec<String>,
    collapsed: bool,
    front: Option<String>,
    window: [f32; 2],
    maximized: bool,
}

impl Layout {
    fn decode(bytes: &[u8]) -> serde_json::Result<Self> {
        if let Ok(layout) = serde_json::from_slice::<Self>(bytes) {
            return Ok(layout);
        }
        // Original layouts contained only absolute positions and widths.
        let mut positions: HashMap<String, [f32; 3]> = serde_json::from_slice(bytes)?;
        if positions.get("options").is_some_and(|v| v[2] > 54.) {
            positions.remove("options");
        }
        let maximized = positions.values().any(|[x, y, w]| x + w > 1281. || *y >= 780.);
        Ok(Self { positions, maximized, ..default() })
    }
}

fn pane_id(name: &str) -> Option<&'static str> {
    PANES.iter().find(|(id, _)| *id == name).map(|&(id, _)| id)
}

impl Library {
    fn restore_layout(&mut self, layout: Layout) {
        self.desk.saved = layout.positions;
        self.desk.hidden = layout.hidden.iter().filter_map(|id| pane_id(id)).collect();
        self.desk.front = layout.front.as_deref().and_then(pane_id);
        self.collapsed = layout.collapsed;
        self.desk.previous_hidden.clone_from(&self.desk.hidden);
        self.desk.previous_collapsed = self.collapsed;
    }

    fn snapshot(&self, window: [f32; 2], maximized: bool) -> Layout {
        Layout {
            positions: self.desk.saved.clone(),
            hidden: self.desk.hidden.iter().map(|id| id.to_string()).collect(),
            front: self.desk.front.map(str::to_owned),
            collapsed: self.clearing_restore.unwrap_or(self.collapsed),
            window,
            maximized,
        }
    }
}

#[derive(Default)]
pub(super) struct Desk {
    pub(super) hidden: HashSet<&'static str>,
    corner: Option<&'static str>,
    saved: HashMap<String, [f32; 3]>,
    loaded: bool,
    previous_hidden: HashSet<&'static str>,
    previous_collapsed: bool,
    dirty: bool,
    drag: Option<Drag>,
    front: Option<&'static str>,
    pub(super) hover: Option<&'static str>,
    pub(super) assets: Rect,
    pub(super) weather: Rect,
    pub(super) count:usize,
}
pub(super) fn stride(zoom:i8)->f32 { 122. + 20.*zoom as f32 }
pub(super) fn row(screen:f32,zoom:i8)->f32 {
    let available=(screen*0.35).round()-87.;
    if zoom==0 {
        let rows=(available/116.).round().max(1.);
        (available/rows).clamp(88.,132.)
    } else if zoom<0 { (available/(available/85.).ceil()).max(76.) }
    else {stride(zoom)}
}
fn grid(space:f32,zoom:i8)->(usize,f32) {
    let cols=((space/(stride(zoom)-8.)).floor() as usize).max(1);
    (cols,space/cols as f32)
}
impl Desk {
    pub(super) fn height(&self, l:&Library, screen:f32)->f32 {
        if l.collapsed {55.} else if l.wallpaper {438.} else { (screen*0.35).round() }
    }
    pub(super) fn span(&self, id: &str, min: f32, screen: f32) -> f32 {
        self.saved
            .get(id)
            .map_or(min, |v| v[2].clamp(min, screen.max(min)))
    }
}

// Run after all input paths, including Tab, the panel picker and interrupted drags.
pub(crate) fn persist(
    mut library: ResMut<Library>,
    win: Single<(Entity, &Window)>,
    windows: NonSend<bevy::winit::WinitWindows>,
) {
    let l = &mut *library;
    let d = &l.desk;
    if !d.loaded || d.drag.is_some() || (!d.dirty && d.previous_hidden == d.hidden
        && d.previous_collapsed == l.collapsed) {
        return;
    }
    let (entity, window) = *win;
    let maximized = windows.get_window(entity).is_some_and(|w| w.is_maximized());
    let layout = l.snapshot(window.size().to_array(), maximized);
    let dir = crate::stash::folder();
    let tmp = dir.join("build-layout.json.tmp");
    let result = std::fs::create_dir_all(&dir)
        .and_then(|_| std::fs::write(&tmp, serde_json::to_vec(&layout)?))
        .and_then(|_| std::fs::rename(tmp, dir.join("build-layout.json")));
    if let Err(err) = result {
        warn!("Cannot save Build layout: {err}");
    }
    let d = &mut l.desk;
    d.previous_hidden.clone_from(&d.hidden);
    d.previous_collapsed = l.collapsed;
    d.dirty = false;
}

pub(crate) fn pointer(
    mut library: ResMut<Library>,
    mut win: Single<&mut Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    edit: Res<crate::editor::Edit>,
    town: Res<Town>,
    panes: Query<(&Pane, &ComputedNode, &GlobalTransform, &InheritedVisibility)>,
) {
    let l = &mut *library;
    if !l.desk.loaded && !edit.testing {
        l.desk.loaded = true;
        if let Ok(bytes) = std::fs::read(crate::stash::folder().join("build-layout.json")) {
            match Layout::decode(&bytes) {
                Ok(layout) => {
                    let [w, h] = layout.window;
                    if layout.maximized {
                        win.set_maximized(true);
                    } else if w > 0. && h > 0. && win.size() == vec2(1280., 780.) {
                        win.resolution.set(w, h);
                    }
                    l.restore_layout(layout);
                }
                Err(err) => warn!("Cannot read Build layout: {err}"),
            }
        }
    }
    let d = &mut l.desk;
    l.moving_panel = false;
    d.hover = None;
    d.corner = None;
    if l.panels_open { d.drag = None; return; }
    if l.maps_open || l.help_open || edit.player.is_some() || town.items_open || !win.focused {
        d.drag = None;
        return;
    }
    if keys.just_pressed(KeyCode::F8) {
        d.saved.clear();
        d.hidden.clear();
        d.front = None;
        d.drag = None;
        l.collapsed = false;
        d.dirty = true;
        return;
    }
    let factor = scale(&win);
    let point = win.cursor_position().map(|p| p / factor);
    let picker = Rect::from_corners(vec2(win.width() / factor - EDGE - 54., EDGE),
        vec2(win.width() / factor - EDGE, EDGE + 54.));
    if d.drag.is_none() && point.is_some_and(|p| picker.contains(p)) { return; }
    let mut top = None;
    for (pane, node, transform, visible) in &panes {
        if !visible.get() || node.size().min_element() <= 0. {
            continue;
        }
        let units = win.scale_factor() * factor;
        let bounds = Rect::from_center_size(
            transform.translation().truncate() / units,
            node.size() / units,
        );
        if pane.id == "assets" {
            d.assets = bounds;
        }
        if pane.id == "weather" {
            d.weather = bounds;
        }
        if point.is_some_and(|p| bounds.contains(p))
            && top.is_none_or(|(z, _, _)| node.stack_index() > z)
        {
            top = Some((node.stack_index(), pane, bounds));
        }
    }
    if let Some((_, pane, bounds)) = top {
        d.hover = Some(pane.id);
        if d.drag.is_none() && !l.weather_capture && point.is_some_and(|p| bounds.max.x - p.x <= 20. && p.y - bounds.min.y <= 20.) {
            d.corner = Some(pane.id);
            l.moving_panel = true;
            if mouse.just_pressed(MouseButton::Left) {
                l.toggle_pane(pane.id);
                l.weather_capture = true;
            }
            return;
        }
        if mouse.just_pressed(MouseButton::Left)
            && let Some(start) = point
            && let Some((original, _)) = &pane.original
            && let Val::Px(minimum) = original.width
        {
            let p = start - bounds.min;
            let edge = if matches!(pane.id, "home" | "options") { 0 } else if p.x < 5.5 {
                -1
            } else if p.x > bounds.width() - 5.5 {
                1
            } else {
                0
            };
            if edge != 0
                || p.y < 7.
                || (p.y < 12. && (p.x - bounds.width() / 2.).abs() < 35.)
                || (matches!(pane.id, "assets" | "terrain" | "paint" | "weather")
                    && p.y < 44.
                    && p.x < 190.)
            {
                d.drag = Some(Drag {
                    id: pane.id,
                    start,
                    bounds,
                    minimum,
                    edge,
                });
                d.front = Some(pane.id);
                d.dirty = true;
            }
        }
    }
    if let Some(drag) = d.drag {
        l.moving_panel = true;
        if let Some(p) = point {
            let geometry = drag.geometry(p, vec2(win.width(), win.height()) / factor);
            d.saved.insert(drag.id.into(), geometry);
        }
        if !mouse.pressed(MouseButton::Left) {
            d.drag = None;
        }
    }
}

pub(crate) fn layout(
    mut commands: Commands,
    win: Single<&Window>,
    mut library: ResMut<Library>,
    mut panes: Query<(Entity, &mut Pane, Option<&ZIndex>, &Children)>,
    mut nodes: Query<&mut Node>,
    mut pages: Query<(Entity, &Page, &mut ScrollPosition)>,
    cards: Query<(Entity, &Card, &Children)>,

    surfaces: Query<(Entity, &SurfacePage)>,
    actions: Query<&Action>,
    rows: Query<(), With<FloatingPanel>>,
    mut last: Local<Option<(Vec2,u64,usize,String,usize,i8,bool)>>,
    weather: Query<&WeatherPart>,
    chrome: Query<(Entity, Option<&CloseCorner>), Or<(With<CloseCorner>, With<Chooser>)>>,
) {
    let screen = vec2(win.width(), win.height()) / scale(&win);
    let l = &mut *library;
    for (e, corner) in &chrome {
        let show = corner.map_or(l.panels_open, |c| l.desk.corner == Some(c.0));
        let display = if show { Display::Flex } else { Display::None };
        let mut node = nodes.get_mut(e).unwrap();
        if node.display != display { node.display = display; }
    }
    let width = l
        .desk
        .saved
        .get("assets")
        .map_or(screen.x-2.*EDGE, |v| v[2].clamp(860., screen.x));
    let height = l.desk.height(l, screen.y);
    for (entity, mut pane, z, children) in &mut panes {
        let mut n = nodes.get_mut(entity).unwrap();
        let fresh = pane.original.is_none();
        if fresh {
            pane.original = Some((n.clone(), z.map_or(0, |z| z.0)));
            commands.entity(entity).with_children(|p| {
                p.spawn((CloseCorner(pane.id), Node {
                    display: Display::None, left: Val::Auto, right: Val::Px(0.),
                    align_items: AlignItems::Center, justify_content: JustifyContent::Center,
                    ..rect(0.,0.,20.,20.)
                }, BackgroundColor(rgb(0x9c4039)), BorderRadius::all(Val::Px(10.)),
                    ZIndex(8), FocusPolicy::Block)).with_child(text("×", 17., 0xffffff));
                for (x, y, w, h) in [(50., 0., 42., 3.), (0., 50., 3., 20.), (100., 50., 3., 20.)] {
                    if matches!(pane.id, "home" | "options") && y != 0. { continue; }
                    let mut grip = rect(0., 0., w, h);
                    grip.left = Val::Percent(x);
                    grip.top = Val::Percent(y);
                    grip.margin.left = Val::Px(if x == 50. {
                        -21.
                    } else if x == 0. {
                        1.
                    } else {
                        -4.
                    });
                    grip.margin.top = Val::Px(if y == 0. { 2. } else { -10. });
                    p.spawn((
                        grip,
                        BackgroundColor(rgb(GOLD)),
                        BorderRadius::all(Val::Px(2.)),
                        FocusPolicy::Pass,
                        ZIndex(2),
                    ));
                }
            });
        }
        let (base, level) = pane.original.as_ref().unwrap();
        let target = if l.desk.front == Some(pane.id) {
            if *level == 0 && l.desk.drag.is_none() {
                1
            } else {
                4
            }
        } else {
            *level
        };
        if z.map_or(0, |v| v.0) != target {
            commands.entity(entity).insert(ZIndex(target));
        }
        let Val::Px(min) = base.width else { continue };
        let mut next = n.clone();
        if l.desk.hidden.contains(pane.id) {
            next.display = Display::None;
        } else if matches!(pane.id, "home" | "tools" | "options" | "assets" | "floor" | "zoom") {
            next.display = Display::Flex;
        }
        let mut w = min;
        if let Some(&[x, y, size]) = l.desk.saved.get(pane.id) {
            w = if matches!(pane.id, "home" | "options") { min } else { size.clamp(min, screen.x) };
            let h = if pane.id == "assets" {
                height
            } else if let Val::Px(h) = base.height {
                h
            } else {
                0.
            };
            next.left = Val::Px(x.clamp(0., (screen.x - w).max(0.)));
            next.top = Val::Px(y.clamp(0., (screen.y - h).max(0.)));
            next.margin = default();
            next.right = Val::Auto;
            next.bottom = Val::Auto;
        } else {
            next.left = base.left;
            next.top = base.top;
            next.margin = base.margin;
            next.right = base.right;
            next.bottom = base.bottom;
        }
        // Leave the bottom command bar clear without modifying persisted positions.
        if let Val::Px(y)=next.bottom { next.bottom=Val::Px(y+44.); }
        else if l.desk.saved.contains_key(pane.id) && let (Val::Px(top),Val::Px(h))=(next.top,next.height) {
            next.top=Val::Px(top.min((screen.y-h-44.).max(0.)));
        }
        next.width = Val::Px(w);
        if pane.id == "assets" {
            w=width;
            next.width=Val::Px(width);
            next.bottom=Val::Auto;
            next.height = Val::Px(height);
        }
        if *n != next {
            *n = next;
        }
        drop(n);
        for child in children.iter() {
            if matches!(actions.get(child), Ok(Action::Collapse)) {
                let mut node = nodes.get_mut(child).unwrap();
                if node.left != Val::Px(w - 50.) {
                    node.left = Val::Px(w - 50.);
                }
            } else if rows.contains(child) {
                let mut node = nodes.get_mut(child).unwrap();
                if node.left == Val::Px(0.) && node.width != Val::Px(w) {
                    node.width = Val::Px(w);
                }
            } else if fresh
                && !matches!(pane.id, "assets" | "building" | "context" | "actions")
                && !weather.contains(child)
            {
                // Keep button gaps proportional without scaling fonts or icons.
                let mut node = nodes.get_mut(child).unwrap();
                if let (Val::Px(x), Val::Px(size)) = (node.left, node.width) {
                    let slider = matches!(actions.get(child), Ok(Action::HeightSlider(_)));
                    if slider || (pane.id == "weather" && size == TRACK) {
                        node.right = Val::Px(x);
                        node.width = Val::Auto;
                    } else {
                        node.left = Val::Percent(100. * x / min);
                        if size > 1. {
                            node.width = Val::Percent(100. * size / min);
                        }
                    }
                }
            }
        }
    }
    let extent=(vec2(width,screen.y),l.catalog_revision,l.tab,l.query.clone(),l.filter,l.zoom,l.narrow);
    if last.as_ref()==Some(&extent){return}
    *last=Some(extent);
    let left=if l.narrow {14.} else {194.};
    let space=width-left-10.;
    for (entity,page) in &surfaces {
        if page.0.is_none() {
            let mut n=nodes.get_mut(entity).unwrap();
            n.top=Val::Px(58.);
            n.left=Val::Px(left+(space-236.)/2.);
        }
    }
    let query=l.query.to_lowercase().replace(['_', '/', '-']," ");
    let (cols,step)=grid(space,l.zoom);
    let row=row(screen.y,l.zoom);
    let mut shown=Vec::new();
    for (e,card,children) in &cards {
        if card.matches(l.tab,query.trim(),l.filter) {
            shown.push((card.tab,card.index,e,card.badge,children));
        } else {
            nodes.get_mut(e).unwrap().display=Display::None;
        }
    }
    shown.sort_unstable_by_key(|entry|(entry.0,entry.1));
    let mut count:usize=0;
    for (_,_,e,badge,children) in shown {
        let mut n=nodes.get_mut(e).unwrap();
        n.display=Display::Flex;
        // The catalog emits each family link immediately after its parent.
        if badge {
            let i=count.saturating_sub(1);
            n.left=Val::Px(step*((i%cols)+1) as f32-44.);
            n.top=Val::Px(row*(i/cols) as f32+4.);
            continue;
        }
        let i=count;
        count+=1;
        n.left=Val::Px(step*(i%cols) as f32);
        n.top=Val::Px(row*(i/cols) as f32);
        n.width=Val::Px(step-6.);
        n.height=Val::Px(row-6.);
        let compact=row<100.;
        if children.len()>2 {
            nodes.get_mut(children[2]).unwrap().display=if compact {Display::None} else {Display::Flex};
        }
        let size=(row-if children.len()>2 && !compact {44.} else {28.}).min(step-12.);
        let mut preview=nodes.get_mut(children[0]).unwrap();
        preview.width=Val::Px(size);
        preview.height=Val::Px(size);
    }
    l.desk.count=count;
    for (e,page,mut scroll) in &mut pages {
        if matches!(page,Page::Results) {
            let mut n=nodes.get_mut(e).unwrap();
            n.left=Val::Px(left);
            n.width=Val::Px(space);
            scroll.offset_y=0.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restart_preserves_legacy_docks_hidden_panels_and_collapse() {
        let old = Layout::decode(br#"{"tools":[934,1298,962],"options":[1206,84,54]}"#).unwrap();
        assert!(old.maximized);
        let mut l = Library::default();
        l.restore_layout(old);
        l.toggle_pane("tools");
        l.toggle_pane("terrain");
        l.collapsed = true;
        l.desk.front = Some("options");
        let bytes = serde_json::to_vec(&l.snapshot([2560., 1369.], true)).unwrap();
        let saved = Layout::decode(&bytes).unwrap();
        assert_eq!(saved.window, [2560., 1369.]);
        assert!(saved.maximized);
        let mut next = Library::default();
        next.restore_layout(saved);
        assert!(next.collapsed);
        assert_eq!(next.desk.front, Some("options"));
        assert!(!next.pane_enabled("tools") && !next.pane_enabled("terrain"));
        next.toggle_pane("tools");
        assert!(next.pane_enabled("tools"));
        assert_eq!(next.desk.saved["tools"], [934., 1298., 962.]);
        assert_eq!(next.desk.saved["options"], [1206., 84., 54.]);
    }

    #[test]
    fn hide_restore_preserves_build_selection() {
        let mut l = Library::default();
        l.tab = 3;
        l.wallpaper = true;
        l.surface_choice = Some((1, 2));
        l.toggle_assets();
        assert!(!l.pane_enabled("assets"));
        l.toggle_assets();
        assert!(l.pane_enabled("assets"));
        assert_eq!((l.tab,l.wallpaper,l.surface_choice),(3,true,Some((1,2))));
        for &(id, _) in PANES {
            let enabled = l.pane_enabled(id);
            l.toggle_pane(id);
            assert_ne!(l.pane_enabled(id), enabled);
            l.toggle_pane(id);
            assert_eq!(l.pane_enabled(id), enabled);
        }
    }
    #[test]
    fn panel_bounds_and_asset_columns() {
        let d = Drag {
            id: "assets",
            start: Vec2::ZERO,
            bounds: Rect::new(100., 90., 364., 590.),
            minimum: 264.,
            edge: 0,
        };
        let screen = vec2(1200., 700.);
        assert_eq!(d.geometry(vec2(2000., 300.), screen), [936., 200., 264.]);
        assert_eq!(
            Drag { edge: -1, ..d }.geometry(vec2(-200., 0.), screen),
            [0., 90., 364.]
        );
        assert_eq!(
            Drag { edge: 1, ..d }.geometry(vec2(2000., 0.), screen),
            [100., 90., 1100.]
        );
        for screen in [780.,1080.,1369.] {
            assert!(row(screen,-1)<row(screen,0));
            assert!(row(screen,0)<row(screen,1));
        }
        let l=Library::default();
        assert_eq!(l.desk.height(&l,1080.),378.);
        for width in 860..=2560 {
            for zoom in -1..=2 {
                let space=width as f32-204.;
                let (cols,step)=grid(space,zoom);
                assert!(cols>=4 && step-6.>stride(zoom)-30.);
                assert!((step*cols as f32-space).abs()<0.01);
            }
        }
    }

    #[test]
    fn global_search_uses_display_name_and_filter() {
        let page=categories::MenuPage{section:0,title:"Animals",cards:vec![MenuCard::Asset("Hare")],visible:true};
        let card=Card::new(7,0,"Hare",&page);
        assert!(!card.matches(1,"",0));
        assert!(card.matches(1,"rabbit animals",0));
        assert!(!card.matches(1,"rabbit",3));
        assert!(!card.matches(1,"tree",0));
    }
}
