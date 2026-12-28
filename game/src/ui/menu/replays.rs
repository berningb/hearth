use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader},
    path::PathBuf,
    process::{self, Child, Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

pub(super) struct Replay {
    pub(super) name: &'static str,
    args: &'static [&'static str],
    capture: Option<&'static str>,
    marker: Option<&'static str>,
}

impl Replay {
    const fn new(name: &'static str, args: &'static [&'static str]) -> Self {
        Self {
            name,
            args,
            capture: None,
            marker: None,
        }
    }

    const fn capture(mut self, env: &'static str) -> Self {
        self.capture = Some(env);
        self
    }

    const fn check(mut self, marker: &'static str) -> Self {
        self.marker = Some(marker);
        self
    }
}

pub(super) const REPLAYS: &[Replay] = &[
    Replay::new(
        "Floor controls",
        &[
            "--build",
            "--test-town",
            "--settlement-review",
            "--floor-review",
        ],
    )
    .check("Floor HUD REPLAY PASSED"),
    Replay::new(
        "Draft and undraft",
        &[
            "--build",
            "--test-town",
            "--settlement-review",
            "--draft-review",
        ],
    )
    .check("DRAFT GEAR REPLAY PASSED"),
    Replay::new("Building placement", &["--test-town", "--placement-review"])
        .check("PLACEMENT REPLAY PASSED"),
    Replay::new("Raised entrances", &["--test-town", "--entrance-review"])
        .check("ENTRANCE REPLAY PASSED"),
    Replay::new(
        "Mining and tunnels",
        &[
            "--build",
            "--test-town",
            "--settlement-review",
            "--mining-review",
        ],
    ),
    Replay::new(
        "Grain harvest",
        &[
            "--build",
            "--test-town",
            "--settlement-review",
            "--farm-review",
        ],
    ),
    Replay::new(
        "Settlement orders",
        &["--build", "--test-town", "--settlement-review"],
    ),
    Replay::new("Sight and cutaways", &["--test-town"])
        .capture("HEARTH_SIGHT_TEST")
        .check("SIGHT REPLAY PASSED"),
    Replay::new("Inventory and loot", &["--test-town"])
        .capture("HEARTH_LOOT_TEST")
        .check("HEARTH INVENTORY REPLAY PASSED"),
    Replay::new(
        "Resident control",
        &[
            "--build",
            "--test-town",
            "--eel-review",
            "--residents-review",
        ],
    )
    .check("RESIDENTS REPLAY PASSED"),
    Replay::new(
        "Villager movement",
        &["--build", "--test-town", "--stride-review"],
    )
    .capture("HEARTH_CAPTURE")
    .check("STRIDE REPLAY PASSED"),
    Replay::new("Horse riding", &["--test-town", "--horse-review"]).check("HORSE REPLAY PASSED"),
    Replay::new(
        "Fishing and catch",
        &["--build", "--test-town", "--fishing-review"],
    )
    .check("FISHING REPLAY PASSED"),
    Replay::new(
        "Fishing and release",
        &[
            "--build",
            "--test-town",
            "--fishing-review",
            "--bank-review",
        ],
    )
    .check("FISHING RELEASE PASSED"),
    Replay::new(
        "Eels and water",
        &["--build", "--test-town", "--eel-review"],
    )
    .check("EEL WATER REPLAY PASSED"),
    Replay::new("Zombie arena", &["--test-menu", "--arena-review"]).check(
        "Arena orbit, pitch, movement, waves, inventory, build and settlement return passed",
    ),
    Replay::new("Undead combat", &["--test-town"]).capture("HEARTH_UNDEAD_TEST"),
    Replay::new("Game and Editor", &["--test-menu", "--workspace-review"]),
    Replay::new("Full town replay", &["--test-town"]),
    Replay::new("Home menu", &["--test-menu", "--home-only"]),
    Replay::new("Training yard", &["--test-yard"]),
];

#[derive(Default)]
pub(super) struct Runner {
    active: Option<Run>,
}

struct Run {
    child: Child,
    replay: &'static Replay,
    log: PathBuf,
    ready: bool,
}

impl Runner {
    pub(super) fn running(&self) -> bool {
        self.active.is_some()
    }

    pub(super) fn start(&mut self, index: usize, verify_handoff: bool) -> io::Result<()> {
        if self.running() {
            return Err(io::Error::other("A replay is already running"));
        }
        let replay = REPLAYS
            .get(index)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Unknown replay"))?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let directory = std::env::temp_dir()
            .join("Hearth Replays")
            .join(format!("{}-{stamp}", process::id()));
        fs::create_dir_all(directory.join("target/hearth-checks"))?;
        let log = directory.join("replay.log");
        let output = File::create(&log)?;
        let mut command = Command::new(std::env::current_exe()?);
        command
            .args(replay.args)
            .arg("--watch-replay")
            .current_dir(&directory)
            .env("LOCALAPPDATA", &directory)
            .env_remove("HEARTH_SIGHT_TEST")
            .env_remove("HEARTH_LOOT_TEST")
            .env_remove("HEARTH_UNDEAD_TEST")
            .env_remove("HEARTH_CAPTURE")
            .stdin(Stdio::null())
            .stderr(output.try_clone()?)
            .stdout(output);
        if verify_handoff {
            command.arg("--replay-handoff-review");
        }
        if let Some(capture) = replay.capture {
            command.env(capture, &directory);
        }
        // Hide the console while leaving the replay's game window visible.
        #[cfg(windows)]
        command.creation_flags(0x0800_0000);
        self.active = Some(Run {
            child: command.spawn()?,
            replay,
            log,
            ready: false,
        });
        Ok(())
    }

    pub(super) fn poll(&mut self) -> Option<String> {
        let active = self.active.as_mut()?;
        let status = active.child.try_wait();
        if matches!(status, Ok(None)) {
            if !active.ready
                && active
                    .log
                    .with_file_name(crate::replay_playback::READY_FILE)
                    .is_file()
            {
                active.ready = true;
                return Some(format!(
                    "Ready to explore · {}\nClose the replay window when finished.",
                    active.replay.name
                ));
            }
            return None;
        }
        let mut run = self.active.take()?;
        let result = match status {
            Err(err) => {
                let _ = run.child.kill();
                let _ = run.child.wait();
                format!("Replay status unavailable · {err}")
            }
            Ok(Some(status)) if !status.success() => format!("Failed ({status})"),
            Ok(_) => match run.replay.marker {
                Some(marker)
                    if File::open(&run.log).is_ok_and(|file| {
                        BufReader::new(file)
                            .lines()
                            .map_while(Result::ok)
                            .any(|line| line.contains(marker))
                    }) =>
                {
                    "Passed".into()
                }
                Some(_) => "Ended before completion".into(),
                None => "Finished".into(),
            },
        };
        Some(format!(
            "{result} · {}\n{}",
            run.replay.name,
            run.log.display()
        ))
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        if let Some(run) = &mut self.active {
            let _ = run.child.kill();
            let _ = run.child.wait();
        }
    }
}
