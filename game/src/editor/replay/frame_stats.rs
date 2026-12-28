use crate::{menu::Menu, town::Town};
use bevy::prelude::*;
use std::{
    io::Write,
    sync::mpsc::{SyncSender, sync_channel},
};

// The frame sampler cannot write a final row if Windows closes a stalled game.
// Let its existing log thread record the last active phase without waiting on ECS.
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering::Relaxed};
static FRAME: AtomicU64 = AtomicU64::new(0);
static PHASE: AtomicU8 = AtomicU8::new(0);

pub(crate) struct Phase(u8);
impl Drop for Phase {
    fn drop(&mut self) {
        PHASE.store(self.0, Relaxed);
    }
}
pub(crate) fn phase(id: u8) -> Phase {
    Phase(PHASE.swap(id, Relaxed))
}

// One counter per system. Last reads and clears the sum after all update
// schedules, including any repeated simulation steps in a fast-forward frame.
#[derive(Clone, Copy)]
pub(crate) enum Work { Weather, Buildings, Terrain, Colony, Routes, Planning, Jobs, Rooms, Record, Housing, Supplies, Paths, Autosave }
const COUNT: usize = 13;
static PATH_CALLS: AtomicU64 = AtomicU64::new(0);
static WORK: [AtomicU64; COUNT] = [const { AtomicU64::new(0) }; COUNT];

/// The headless checkpoint exits before the rendered frame logger runs.
/// Report overlapping phase totals once, without touching the normal sampler.
pub(crate) fn checkpoint_metrics() {
    let ms = |id: Work| WORK[id as usize].load(Relaxed) as f64 / 1_000_000.;
    println!("Watch phase ms routes={:.2} planning={:.2} rooms={:.2} housing={:.2} jobs={:.2} supplies={:.2} paths={:.2} record={:.2} path_calls={}",
        ms(Work::Routes), ms(Work::Planning), ms(Work::Rooms), ms(Work::Housing),
        ms(Work::Jobs), ms(Work::Supplies), ms(Work::Paths), ms(Work::Record), PATH_CALLS.load(Relaxed));
}

pub(crate) struct Timer(Work, std::time::Instant);
pub(crate) fn measure(work: Work) -> Timer {
    if matches!(work, Work::Paths) {
        PATH_CALLS.fetch_add(1, Relaxed);
    }
    Timer(work, std::time::Instant::now())
}
impl Drop for Timer {
    fn drop(&mut self) {
        WORK[self.0 as usize].fetch_add(self.1.elapsed().as_nanos() as u64, Relaxed);
    }
}

#[derive(Default)]
pub(super) struct Frames {
    active: bool,
    elapsed: f64,
    samples: Vec<f64>,
    log: Option<SyncSender<(String, String, String)>>,
    peak: [u64; COUNT],
    last_speed: u8,
    last_day: f64,
    game_seconds: f64,
    path_calls: u64,
    peak_calls: u64,
    last_yaw: f32,
    orbit: usize,
    rain: usize,
    snow: usize,
}

#[cfg(windows)]
fn memory_mib() -> Option<(usize, usize)> {
    use windows_sys::Win32::System::{
        ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX},
        Threading::GetCurrentProcess,
    };
    let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
    counters.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    // SAFETY: EX has the standard counter prefix. The supplied size covers
    // the full writable struct, and the process pseudo-handle is borrowed.
    let ok = unsafe {
        K32GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut counters).cast(), counters.cb)
    };
    (ok != 0).then_some((counters.PrivateUsage >> 20, counters.WorkingSetSize >> 20))
}

#[cfg(not(windows))]
fn memory_mib() -> Option<(usize, usize)> { None }

// Keep bounded logs locally. A slow disk can skip a sample window,
// but must never block the game or build up a queue.
fn logger() -> SyncSender<(String, String, String)> {
    let (tx, rx) = sync_channel::<(String, String, String)>(2);
    let _ = std::thread::Builder::new().name("frame-log".into()).spawn(move || {
        let dir = crate::stash::folder();
        let path = dir.join("frame-times.csv");
        let _ = std::fs::create_dir_all(&dir);
        // Keep rows from the previous schema readable in their own file.
        let mut simulation_path = dir.join("frame-simulation.csv");
        if std::fs::read_to_string(&simulation_path).is_ok_and(|data|
            data.lines().next().is_some_and(|header| !header.contains("effective_speed")))
        {
            let previous = dir.join("frame-simulation.v2.csv");
            if previous.exists() || std::fs::rename(&simulation_path, previous).is_err() {
                // A locked log or existing archive must not mix incompatible CSV rows.
                simulation_path = dir.join("frame-simulation.v3.csv");
            }
        }
        let mut last = 0;
        let mut reported = false;
        loop {
            let (row, detail, simulation) = match rx.recv_timeout(std::time::Duration::from_secs(2)) {
                Ok(row) => row,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                Err(_) => {
                    let frame = FRAME.load(Relaxed);
                    if frame != last { reported = false; }
                    else if frame != 0 && !reported {
                        let phase = match PHASE.load(Relaxed) {
                            1 => "colony simulation",
                            2 => "pickup planning",
                            3 => "navigation",
                            4 => "item action",
                            5 => "autosave wait or snapshot",
                            _ => "outside colony and item actions",
                        };
                        let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default().as_secs();
                        let _ = std::fs::write(dir.join("last-stall.txt"),
                            format!("{when} frame {frame}, last phase: {phase}"));
                        reported = true;
                    }
                    last = frame;
                    continue;
                }
            };
            if path.metadata().is_ok_and(|meta| meta.len() >= 512 * 1024) {
                if std::fs::rename(&path, dir.join("frame-times.previous.csv")).is_err() { continue; }
            }
            if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                if file.metadata().is_ok_and(|meta| meta.len() == 0) {
                    let _ = writeln!(file, "unix_seconds,frames,avg_fps,p95_ms,p99_ms,max_ms,over_50ms,drops,objects,speed");
                }
                let _ = writeln!(file, "{row}");
            }
            let costs = dir.join("frame-costs.csv");
            if costs.metadata().is_ok_and(|m| m.len() >= 512 * 1024)
                && std::fs::rename(&costs, dir.join("frame-costs.previous.csv")).is_err() {
                continue;
            }
            if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(costs) {
                if file.metadata().is_ok_and(|meta| meta.len() == 0) {
                    let _ = writeln!(file, "unix_seconds,frames,orbit_frames,rain_frames,snow_frames,weather_peak_ms,buildings_peak_ms,terrain_peak_ms,colony_peak_ms,routes_peak_ms,planning_peak_ms");
                }
                let _ = writeln!(file, "{detail}");
            }
            let path = &simulation_path;
            if path.metadata().is_ok_and(|m| m.len() >= 512 * 1024)
                && std::fs::rename(path, dir.join("frame-simulation.previous.csv")).is_err() {
                continue;
            }
            if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                if file.metadata().is_ok_and(|meta| meta.len() == 0) {
                    let _ = writeln!(file, "unix_seconds,pid,elapsed_days,residents,entities,jobs_peak_ms,room_index_peak_ms,record_peak_ms,housing_peak_ms,supplies_peak_ms,paths_peak_ms,autosave_peak_ms,path_calls,peak_path_calls,effective_speed,private_mib,working_set_mib");
                }
                let memory = memory_mib().map_or_else(|| ",".to_owned(), |(p, w)| format!("{p},{w}"));
                let _ = writeln!(file, "{simulation},{memory}");
            }
        }
    });
    tx
}

pub(super) fn sample(
    time: Res<Time<Real>>,
    window: Single<&Window>,
    town: Res<Town>,
    entities: Query<Entity>,
    menu: Res<Menu>,
    mut stats: Local<Frames>,
) {
    let active = window.focused && town.active && !menu.open;
    if active {
        FRAME.fetch_add(1, Relaxed);
        stats.log.get_or_insert_with(logger);
    } else {
        FRAME.store(0, Relaxed);
    }
    let times = WORK.each_ref().map(|n| n.swap(0, Relaxed));
    let old_yaw = std::mem::replace(&mut stats.last_yaw, town.yaw);
    let calls = PATH_CALLS.swap(0, Relaxed);
    let speed = town.map.colony.speed;
    let days = town.map.colony.fish_growth_days;
    let was_active = std::mem::replace(&mut stats.active, active);
    let old_speed = std::mem::replace(&mut stats.last_speed, speed);
    let day_delta = days - std::mem::replace(&mut stats.last_day, days);
    // A mixed 1x/20x window would attribute the old peaks to the new speed.
    // Discard partial windows across focus changes, pauses and save rewinds.
    if !was_active || !active || old_speed != speed || day_delta < 0. {
        stats.reset_window();
        return;
    }
    let dt = time.delta_secs_f64();
    if dt <= 0. {
        return;
    }
    stats.game_seconds += day_delta * f64::from(crate::town_colony::DAY_SECONDS);
    stats.path_calls += calls;
    stats.peak_calls = stats.peak_calls.max(calls);
    for (peak, ns) in stats.peak.iter_mut().zip(times) {
        *peak = (*peak).max(ns);
    }
    let (rain, snow) = crate::town_weather::precipitation(town.weather);
    stats.orbit += usize::from(town.yaw != old_yaw);
    stats.rain += usize::from(rain > 0.);
    stats.snow += usize::from(snow > 0.);
    stats.elapsed += dt;
    stats.samples.push(dt * 1000.);
    if stats.elapsed < 10. {
        return;
    }
    stats.samples.sort_unstable_by(f64::total_cmp);
    let n = stats.samples.len();
    let percentile = |p: usize| stats.samples[(n * p).div_ceil(100) - 1];
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let row = format!(
        "{},{n},{:.1},{:.2},{:.2},{:.2},{},{},{},{}",
        now.as_secs(),
        n as f64 / stats.elapsed,
        percentile(95),
        percentile(99),
        stats.samples[n - 1],
        stats.samples.iter().filter(|&&ms| ms > 50.).count(),
        town.map.drops.len(),
        town.map.objects.len(),
        town.map.colony.speed
    );
    let [weather, buildings, terrain, colony, routes, planning, jobs, rooms, record, housing, supplies, paths, autosave] =
        stats.peak.map(|ns| ns as f64 / 1_000_000.);
    let detail = format!(
        "{},{n},{},{},{},{weather:.3},{buildings:.3},{terrain:.3},{colony:.3},{routes:.3},{planning:.3}",
        now.as_secs(), stats.orbit, stats.rain, stats.snow
    );
    let residents = town.map.objects.iter().filter(|o| o.kind == "Villager" && !o.dead()).count();
    let simulation = format!(
        "{},{},{days:.4},{residents},{},{jobs:.3},{rooms:.3},{record:.3},{housing:.3},{supplies:.3},{paths:.3},{autosave:.3},{},{},{:.3}",
        now.as_secs(), std::process::id(), entities.iter().len(),
        stats.path_calls, stats.peak_calls, stats.game_seconds / stats.elapsed
    );
    let _ = stats.log.get_or_insert_with(logger).try_send((row, detail, simulation));
    stats.reset_window();
}

impl Frames {
    fn reset_window(&mut self) {
        self.peak = [0; COUNT];
        self.orbit = 0;
        self.rain = 0;
        self.snow = 0;
        self.samples.clear();
        self.elapsed = 0.;
        self.game_seconds = 0.;
        self.path_calls = 0;
        self.peak_calls = 0;
    }
}
