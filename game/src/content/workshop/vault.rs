use crate::{town_icons, town_land, town_ui, workshop};
use bevy::prelude::*;
use std::{
    collections::HashSet,
    sync::{
        Arc, Mutex, OnceLock, RwLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

// The exclusive PreUpdate system swaps immutable snapshots between frames.
pub(crate) struct Live<T> {
    init: fn() -> T,
    data: OnceLock<RwLock<Arc<T>>>,
}
impl<T> Live<T> {
    pub const fn new(init: fn() -> T) -> Self {
        Self {
            init,
            data: OnceLock::new(),
        }
    }
    pub fn snapshot(&self) -> Arc<T> {
        self.data
            .get_or_init(|| RwLock::new(Arc::new((self.init)())))
            .read()
            .unwrap()
            .clone()
    }
    pub fn replace(&self, next: T) {
        *self
            .data
            .get_or_init(|| RwLock::new(Arc::new((self.init)())))
            .write()
            .unwrap() = Arc::new(next);
    }
    pub fn reload(&self) {
        if let Some(data) = self.data.get() {
            let next = Arc::new((self.init)());
            *data.write().unwrap() = next;
        }
    }
}

// Build actions and save lookups retain static IDs. Intern only distinct labels.
pub fn intern(key: &str) -> &'static str {
    static IDS: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut ids = IDS.get_or_init(Default::default).lock().unwrap();
    if let Some(s) = ids.get(key) {
        return s;
    }
    let s: &'static str = Box::leak(key.into());
    ids.insert(s);
    s
}
pub fn permanent(row: [String; 2]) -> &'static [String; 2] {
    static ROWS: OnceLock<Mutex<HashSet<&'static [String; 2]>>> = OnceLock::new();
    let mut rows = ROWS.get_or_init(Default::default).lock().unwrap();
    if let Some(s) = rows.get(&row) {
        return s;
    }
    let s = Box::leak(Box::new(row));
    rows.insert(s);
    s
}

static MODEL_GENERATION: AtomicU64 = AtomicU64::new(0);
pub fn models() -> u64 {
    MODEL_GENERATION.load(Ordering::Relaxed)
}
static GENERATION: AtomicU64 = AtomicU64::new(0);
pub fn generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

#[cfg(windows)]
mod watch {
    use std::{os::windows::ffi::OsStrExt, path::Path};
    use windows_sys::Win32::{
        Foundation::{INVALID_HANDLE_VALUE, WAIT_OBJECT_0},
        Storage::FileSystem::*,
        System::Threading::WaitForSingleObject,
    };
    pub struct Watch(usize);
    impl Watch {
        pub fn open(path: &Path) -> Option<Self> {
            let name: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
            // Kernel copies the terminated path. Watch owns the returned handle.
            let h = unsafe {
                FindFirstChangeNotificationW(
                    name.as_ptr(),
                    1,
                    FILE_NOTIFY_CHANGE_FILE_NAME
                        | FILE_NOTIFY_CHANGE_DIR_NAME
                        | FILE_NOTIFY_CHANGE_SIZE
                        | FILE_NOTIFY_CHANGE_LAST_WRITE,
                )
            };
            (h != INVALID_HANDLE_VALUE).then(|| Self(h as usize))
        }
        pub fn changed(&mut self) -> bool {
            // Never block the game loop. Rearm before reading the changed tree.
            unsafe {
                let h = self.0 as _;
                if WaitForSingleObject(h, 0) != WAIT_OBJECT_0 {
                    return false;
                }
                FindNextChangeNotification(h);
                true
            }
        }
    }
    impl Drop for Watch {
        fn drop(&mut self) {
            unsafe {
                FindCloseChangeNotification(self.0 as _);
            }
        }
    }
}

// Windows directory enumeration supplies timestamps and sizes without opening
// each file. Ignore duplicate notifications and editor temp files.
pub type Stamp = (std::time::SystemTime, std::time::SystemTime, u64);
type Files = std::collections::BTreeMap<std::path::PathBuf, Stamp>;
fn scan(dir: &std::path::Path, files: &mut Files) {
    let Ok(entries) = dir.read_dir() else { return };
    for e in entries.flatten() {
        let Ok(meta) = e.metadata() else { continue };
        let path = e.path();
        if meta.is_dir() {
            scan(&path, files);
        } else if meta.is_file()
            && path.extension().and_then(|s| s.to_str()).is_some_and(|s| {
                ["glb", "json", "md", "png"]
                    .iter()
                    .any(|ext| s.eq_ignore_ascii_case(ext))
            })
            && let (Ok(modified), Ok(created)) = (meta.modified(), meta.created())
        {
            files.insert(path, (modified, created, meta.len()));
        }
    }
}
#[cfg(windows)]
#[derive(Resource)]
struct Monitor {
    handles: Vec<watch::Watch>,
    last: Option<Instant>,
    dirs: [std::path::PathBuf; 2],
    files: Files,
}

pub fn install(app: &mut App) {
    #[cfg(windows)]
    if let Some(root) = workshop::library_root() {
        let mut handles = Vec::new();
        let dirs = [root.clone(), root.parent().unwrap_or(&root).join("Catalog")];
        let mut files = Files::new();
        for dir in &dirs {
            if let Some(w) = watch::Watch::open(dir) {
                handles.push(w);
            } else {
                warn!("Cannot watch {}", dir.display());
            }
            scan(dir, &mut files);
        }
        app.insert_resource(Monitor {
            handles,
            last: None,
            dirs,
            files,
        })
        .add_systems(PreUpdate, poll);
    }
}

#[cfg(windows)]
fn poll(world: &mut World) {
    let mut monitor = world.resource_mut::<Monitor>();
    for i in 0..monitor.handles.len() {
        if monitor.handles[i].changed() {
            monitor.last = Some(Instant::now());
        }
    }
    if !monitor
        .last
        .is_some_and(|t| t.elapsed() >= Duration::from_millis(55))
    {
        return;
    }
    monitor.last = None;
    let start = Instant::now();
    let mut files = Files::new();
    for dir in &monitor.dirs {
        scan(dir, &mut files);
    }
    if monitor.files == files {
        return;
    }
    let changed: HashSet<_> = monitor
        .files
        .keys()
        .chain(files.keys())
        .filter(|k| monitor.files.get(*k) != files.get(*k))
        .cloned()
        .collect();
    let catalog = changed.iter().any(|p| p.starts_with(&monitor.dirs[1]));
    let models = changed
        .iter()
        .any(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("glb")));
    let motion = changed
        .iter()
        .any(|p| p.starts_with(monitor.dirs[0].join("Game/motion")));
    let textures = changed
        .iter()
        .any(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")));
    let cards = changed.iter().any(|p| p.ends_with("cards.json"));
    monitor.files = files;
    if models {
        let mut loaded = world.resource_mut::<crate::town_land::Landscape>();
        for path in &changed {
            loaded.forget(path);
        }
    }
    let old = workshop::LIBRARY.snapshot();
    if catalog {
        NOTES.reload();
    }
    if models || catalog {
        workshop::refresh(&changed);
    }
    let rebuild =
        models || textures || cards || old.as_ref() != workshop::LIBRARY.snapshot().as_ref();
    workshop::CARDS.reload();
    crate::templates::LIVE.reload();
    if rebuild || motion {
        crate::town_fauna::wildlife::BODIES.reload();
        crate::town_fauna_art::library_animals::reload();
    }
    town_ui::reload_catalog(world);
    crate::town_species::PEOPLE.reload();
    if rebuild || motion {
        town_land::reload(world);
        use bevy::ecs::system::RunSystemOnce;
        world
            .run_system_once(crate::town_fauna_art::load)
            .expect("reload animals");
        town_icons::reload(world);
    }
    if rebuild || motion {
        MODEL_GENERATION.fetch_add(1, Ordering::Relaxed);
    }
    GENERATION.fetch_add(1, Ordering::Relaxed);
    info!(
        "Vault refreshed in {:?}, {} changed files, {} models",
        start.elapsed(),
        changed.len(),
        workshop::LIBRARY.snapshot().len()
    );
}
#[derive(Default)]
pub(crate) struct Notes {
    hidden: HashSet<String>,
    labels: std::collections::HashMap<String, String>,
    pub text: std::collections::HashMap<String, String>,
}
impl Notes {
    fn read(root: &std::path::Path) -> Self {
        let mut notes = Self::default();
        let mut seen = HashSet::new();
        let mut disabled = HashSet::new();
        let Ok(entries) = root.join("Assets").read_dir() else {
            return notes;
        };
        for file in entries.flatten() {
            let path = file.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let Some(bytes) = workshop::read_local(&path, 262144) else {
                continue;
            };
            let Ok(body) = std::str::from_utf8(&bytes) else {
                continue;
            };
            let Some(id) = body.lines().find_map(|l| {
                l.strip_prefix("**Game ID** `")
                    .and_then(|s| s.split('`').next())
            }) else {
                continue;
            };
            seen.insert(id.to_owned());
            let tail = body
                .split_once("<!-- hearth:editable -->")
                .map_or(body, |(_, v)| v)
                .trim();
            for line in tail.lines().map(str::trim) {
                if let Some(title) = line.strip_prefix("Hearth name:: ").map(str::trim)
                    && !title.is_empty()
                    && title.chars().count() <= 48
                    && !title.chars().any(char::is_control)
                {
                    notes.labels.insert(id.to_owned(), title.to_owned());
                }
                if line == "Hearth enabled:: false" {
                    disabled.insert(id.to_owned());
                }
            }
            if !tail.is_empty() {
                notes.text.insert(id.to_owned(), tail.to_lowercase());
            }
        }
        let doc = workshop::read_local(&root.join("Asset states.json"), 8 * 1024 * 1024)
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
            .unwrap_or_default();
        if let Some(rows) = doc["assets"].as_object() {
            for (id, row) in rows {
                if !seen.contains(id) || disabled.contains(id) {
                    notes.hidden.insert(id.clone());
                    notes.hidden.extend(
                        row["aliases"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|v| v.as_str().map(str::to_owned)),
                    );
                }
            }
        }
        notes.hidden.extend(disabled);
        notes
    }
}
pub(crate) static NOTES: Live<Notes> = Live::new(|| {
    workshop::library_root()
        .and_then(|r| r.parent().map(|p| Notes::read(&p.join("Catalog"))))
        .unwrap_or_default()
});
pub(crate) fn visible(key: &str) -> bool {
    !NOTES.snapshot().hidden.contains(key)
}
pub(crate) fn label(key: &str) -> Option<&'static str> {
    NOTES.snapshot().labels.get(key).map(|s| intern(s))
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn vault_events_and_note_lifecycle() {
        let dir = std::env::temp_dir().join(format!(
            "hearth-monitor-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let notes = dir.join("Assets");
        fs::create_dir_all(&notes).unwrap();
        fs::write(
            dir.join("Asset states.json"),
            r#"{"assets":{"Test":{"aliases":["Other"]}}}"#,
        )
        .unwrap();
        let mut w = watch::Watch::open(&dir).unwrap();
        let mut changed = || {
            let deadline = Instant::now() + Duration::from_secs(2);
            while !w.changed() {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        let p = notes.join("fixture.md");
        let body = "**Game ID** `Test`\n<!-- hearth:editable -->\nHearth name:: Copper";
        fs::write(&p, body).unwrap();
        changed();
        assert_eq!(Notes::read(&dir).labels["Test"], "Copper");
        fs::write(&p, format!("{body}\nHearth enabled:: false")).unwrap();
        changed();
        assert!(Notes::read(&dir).hidden.contains("Other"));
        fs::remove_file(&p).unwrap();
        changed();
        assert!(Notes::read(&dir).hidden.contains("Test"));
        fs::write(&p, body).unwrap();
        changed();
        assert!(Notes::read(&dir).hidden.is_empty());
        drop(w);
        fs::remove_dir_all(dir).unwrap();
    }
}
