const LANDING_REACH: f32 = 1.38;
const CAST_REACH: f32 = 8.;
const BITE_WINDOW: f32 = 1.35;
const STRAIN_WARNING: f32 = 0.60;
const STRAIN_DANGER: f32 = 0.82;
type Swimmer = crate::town_fish::Catch;

struct Angling {
    origin: Vec3,
    float: Vec3,
    fish: Option<Swimmer>,
    live: Vec3,
    desired: Vec3,
    elapsed: f32,
    next_scan: f32,
    contact: f32,
    nibbles: u32,
    interval: f32,
    hooked: bool,
    fight: f32,
    tension: f32,
    farthest: f32,
    reach: f32,
    side: f32,
    cursor_pull: f32,
    lean: f32,
    reeling: bool,
    phase: f32,
    cycle: u32,
    strain: f32,
    power: f32,
    run_heading: f32,
    reel_audio: bool,
}

// Logical window coordinates keep left/right consistent across zoom, orbit and DPI.
fn rod_pull(cursor: Option<Vec2>, width: f32) -> f32 {
    let Some(at) = cursor.filter(|_| width > 0.) else { return 0. };
    let x = at.x / width - 0.5;
    x.signum() * ((x.abs() - 0.03) / 0.15).clamp(0.,1.)
}

impl Angling {
    fn new(origin: Vec3, float: Vec3) -> Self {
        Self { origin, float, fish: None, live: float, desired: float, elapsed: 0.,
            next_scan: 0.8, contact: 0., nibbles: 2, interval: 0.9, hooked: false,
            fight: 0., tension: 0.14, farthest: 0., reach: LANDING_REACH, side: 0., cursor_pull: 0., lean: 0., reeling: false, phase: 0.,
            cycle: 0, strain: 0., power: 0., run_heading: 0., reel_audio: false }
    }
    fn sound(&mut self, on: bool) {
        if self.reel_audio != on {
            self.reel_audio = on;
            reel_sound(on);
        }
    }
    fn retrieve(&mut self, dt: f32) -> bool {
        let toward = (self.origin - self.float).with_y(0.);
        let step = 1.22 * dt;
        if toward.length() <= 0.45 + step { return true; }
        self.float += toward.normalize_or_zero() * step;
        self.desired = self.float;
        false
    }
    fn bite(&self) -> f32 { self.contact - 0.55 - self.nibbles as f32 * self.interval }
    fn dip(&self) -> f32 {
        if self.hooked { return 0.; }
        if self.bite() >= 0. { return 0.21; }
        let u = self.contact - 0.55;
        if u < 0. { return 0.; }
        ((u % self.interval / 0.31).min(1.) * std::f32::consts::PI).sin().max(0.) * 0.096
    }
    fn distance(&self) -> f32 {
        self.live.xz().distance(self.origin.xz())
    }

    fn progress(&self) -> f32 {
        // Show real line recovered. A run can give that distance back.
        let span = (self.farthest - self.reach).max(0.01);
        (1. - (self.distance() - self.reach) / span).clamp(0., 1.)
    }

    fn counter(&self) -> f32 { -self.lean * self.side }

    fn line_load(&self) -> usize {
        if !self.hooked || self.tension < STRAIN_WARNING { 0 }
        else if self.tension < STRAIN_DANGER { 1 }
        else { 2 }
    }

    fn label(&self, offset: i32) -> &'static str {
        match (self.hooked, offset) {
            (true, 0) if self.side > 0. => "Move mouse left",
            (true, 0) if self.side < 0. => "Move mouse right",
            (true, 0) if self.tension >= STRAIN_DANGER => "Let the line rest",
            (true, 0) => "Hold LMB to reel",
            (true, 1) if self.tension >= STRAIN_DANGER => "Release LMB · Line may snap",
            (true, 1) if self.counter() > 0.65 && self.reeling => "Fish turning · Gaining ground",
            (true, 1) if self.counter() > 0.65 => "Fish slowed · LMB to pull it closer",
            (true, 1) if self.side != 0. && self.reeling => "Pull against the run",
            (true, 1) if self.side != 0. => "Pull opposite the fish to slow it",
            (true, 1) => "Fish resting · Reel in",
            (false, 0) if self.bite() >= 0. => "Bite!   LMB to hook",
            (false, 0) if self.elapsed < 0.8 => "Casting...",
            (false, 0) if self.reeling => "Reeling in",
            (false, 0) if self.dip() > 0.01 => "Nibble...",
            (false, 0) if self.fish.is_some() => "Watch the float",
            (false, 0) => "Waiting for fish",
            (false, 1) if self.bite() < 0. => "LMB reel   RMB stop",
            _ => "",
        }
    }
    fn fight_tick(&mut self, dt: f32, steer: f32, reel: bool, yaw: f32) -> Option<&'static str> {
        let power = self.power;
        self.fight += dt;
        self.reeling = reel;
        self.phase -= dt;
        self.lean += (steer - self.lean) * (dt * 9.).min(1.);
        if self.phase <= 0. {
            if self.side == 0. {
                self.strain = 0.;
                let fish = self.fish.unwrap();
                let seed = self.nibbles + fish.key[2] as u32 + self.cycle;
                self.side = if seed % 2 == 0 { 1. } else { -1. };
                self.phase = 1.15 + 1.04 * power + (seed % 3) as f32 * 0.18;
                self.cycle += 1;
            } else {
                self.side = 0.;
                self.phase = 1.80 - 0.74 * power;
            }
        }
        let mut pull = Vec3::ZERO;
        if self.side != 0. {
            let counter = self.counter();
            self.tension += dt * if reel { 0.26 + 0.20 * power - (0.17 + 0.10 * power) * counter } else { -0.52 };
            self.strain += dt * counter.max(0.);
            let right = Quat::from_rotation_y(yaw) * Vec3::X;
            let away = (self.live - self.origin).with_y(0.).normalize_or_zero();
            // The swimmer controller multiplies target error by 5.5 and caps speed.
            // Keep every run below that cap so extra rod pressure really slows it.
            let drag = (1. - (0.78 - 0.04 * power) * counter.max(0.)) * if reel { 0.62 } else { 1. };
            let run = (right * self.side + away * (0.28 + 0.29 * power) * (1. - 0.85 * counter.max(0.))).normalize_or_zero();
            pull = run * ((2.12 + 0.90 * power - 0.22 * counter.min(0.)) * drag / 5.5);
            if reel {
                // A strong opposite pull turns the run toward shore. The weaker
                // pull still slows the fish and makes the next reel window more productive.
                let leverage = ((counter - 0.45) / 0.55).clamp(0., 1.);
                pull = pull.lerp(-away * ((0.36 - 0.15 * power) / 5.5), leverage);
            }
        } else {
            self.tension += dt * if reel { 0.15 + 0.13 * power } else { -0.52 };
            if reel {
                // A resisted run creates a useful reeling window. Ignored runs gain no ground.
                let gain = (self.strain / (0.50 + 1.08 * power)).clamp(0., 1.);
                pull = (self.origin - self.live).with_y(0.).normalize_or_zero() * ((3.2 - 1.35 * power) * gain / 5.5);
            }

        }
        self.tension = self.tension.max(0.075);
        self.desired = self.live + pull;
        if self.tension >= 1. { return Some("Line snapped"); }
        self.farthest = self.farthest.max(self.distance());
        if self.distance() <= self.reach { return Some("Landed"); }
        if self.fight > 19. + 15. * power { return Some("Fish got away"); }
        None
    }
}
#[derive(Default)]
struct RodButtons { tap: bool, reel: bool, cancel: bool }

impl std::ops::Drop for Angling {
    fn drop(&mut self) { self.sound(false); }
}

impl Player {
    pub(crate) fn landing(&self) -> Option<(Swimmer, Vec3, f32, f32)> { self.cursor.landing.map(|(fish,at,stats,age)| (fish,at,fish.scale_for(stats),age)) }

    pub(crate) fn release_toss(&self) -> Option<(Vec3,f32)> { self.cursor.toss }
    pub(in crate::editor) fn rod_buttons(&mut self, mouse: &ButtonInput<MouseButton>, enabled: bool) {
        let right = mouse.pressed(MouseButton::Right);
        let cancel = enabled && mouse.just_pressed(MouseButton::Right) && (self.cursor.line.is_some() || self.cursor.landing.is_some());
        self.rod_cancelled = cancel || (right && self.rod_cancelled);
        self.cursor.buttons = RodButtons {
            tap: enabled && !right && mouse.just_pressed(MouseButton::Left),
            reel: enabled && !right && mouse.pressed(MouseButton::Left),
            cancel,
        };
    }
    pub(in crate::editor) fn steer_rod(&mut self, cursor: Option<Vec2>, width: f32) {
        if let Some(line) = self.cursor.line.as_mut() {
            line.cursor_pull = rod_pull(cursor, width);
        }
    }
    pub(crate) fn float_wave(&self) -> Vec4 {
        if let Some((_, at, _, age)) = self.landing() {
            return vec4(at.x, at.z, (age / 0.65).min(1.), if age < 0.65 { 1.65 } else { 0. });
        }
        let Some(l) = &self.cursor.line else { return Vec4::ZERO };
        if l.elapsed < 0.8 { return Vec4::ZERO; }
        if l.hooked {
            if l.side != 0. { return vec4(l.live.x,l.live.z,l.run_heading,-1.); }
            return vec4(l.live.x,l.live.z,(l.fight*1.85).fract(),0.32);
        }
        let age = if l.contact < 0.55 { l.elapsed - 0.8 } else if l.bite() >= 0. { l.bite() }
            else { (l.contact - 0.55) % l.interval };
        vec4(l.float.x,l.float.z,(age*1.55).min(1.),if l.bite() >= 0. {1.25} else {0.62})
    }
    pub(crate) fn cast_marker(&self) -> Option<(Vec3,bool)> {
        if self.cursor.line.is_some() { return None; }
        let Cast(at) = self.cursor.target? else { return None };
        Some((at, self.cursor.labels.first().is_some_and(|s| s.starts_with("Cast"))))
    }
    pub(crate) fn lure_motion(&self) -> Option<(Swimmer, Vec3, bool)> {
        let line = self.cursor.line.as_ref()?;
        let mut at = line.desired;
        if !line.hooked && line.contact > 0. && line.bite() < 0. {
            // Nose the bait, back off briefly, then approach again.
            let u = ((line.contact - 0.55) / line.interval).max(0.).fract();
            let back = (line.origin-line.float).with_y(0.).normalize_or_zero();
            at -= back * (0.31 * (u * std::f32::consts::PI).sin());
        }
        Some((line.fish?, at, line.hooked))
    }
    pub(crate) fn fishing_pose(&self) -> Option<(Vec3, f32, bool)> {
        let l = self.cursor.line.as_ref()?;
        let at = if l.hooked { l.live.with_y(l.float.y) } else { l.float };
        Some((at - Vec3::Y * (0.25 + l.dip()), l.elapsed, l.reeling))
    }
    pub(crate) fn fishing_meter(&self) -> Option<(f32, f32)> {
        self.cursor.line.as_ref().filter(|l| l.hooked).map(|l| (l.tension, l.progress()))
    }
    pub(crate) fn fishing_line_load(&self) -> usize {
        self.cursor.line.as_ref().map_or(0, Angling::line_load)
    }
    pub(crate) fn fishing_lean(&self) -> f32 {
        self.cursor.line.as_ref().map_or(0., |l| l.lean)
    }
    fn update_line(&mut self, l: &mut Angling, t: &Town, buttons: RodButtons,
        picker: &hit::HitTest, dt: f32) -> Option<&'static str> {
        let m = &t.map;
        if buttons.cancel { return Some("Fishing stopped"); }
        let tap = buttons.tap;
        if self.position.distance_squared(l.origin) > 0.25 || self.swim >= 0.1
            || self.air != 0. || self.climb.is_some() || fauna::mounted(m,self.index)
            || !m.objects[self.index].person.as_ref().is_some_and(|p| p.equipment.holds_rod())
            || !self.scene.loot_path(m,self.position,l.float,Some(self)) {
            return Some("Line lost");
        }
        if l.elapsed < 0.8 && l.elapsed + dt >= 0.8 { fishing_sound(include_bytes!("../../../assets/audio/fishing/fish_cast.wav")); }
        l.elapsed += dt;
        if !l.hooked && l.elapsed >= 0.8 {
            l.reeling = buttons.reel && l.bite() < 0.;
            if l.reeling && l.retrieve(dt.min(l.elapsed - 0.8)) { return Some("Line reeled in"); }
            l.sound(l.reeling);
        }
        if l.fish.is_none() && l.elapsed >= l.next_scan {
            l.next_scan = l.elapsed + 0.35;
            let candidate = picker.catches.iter().filter_map(|(&fish,tr,_)| {
                let pos = tr.translation();
                let d = pos.xz().distance_squared(l.float.xz());
                (matches!(fish.item,inventory::FISH|inventory::PERCH|inventory::KOI)
                    && d <= 4.5 * 4.5 && !m.caught.contains(&fish.key)
                    && fish.water_lane(m,pos,l.float)).then_some((fish,d))
            }).min_by(|a,b| a.1.total_cmp(&b.1).then(a.0.key.cmp(&b.0.key)));
            if let Some((fish,d)) = candidate {
                l.fish = Some(fish);
                let seed = (d * 137.) as u32 ^ fish.key[0].unsigned_abs() ^ fish.key[2].unsigned_abs();
                l.nibbles = 2 + seed % 3;
                l.interval = 0.75 + (seed / 3 % 5) as f32 * 0.085;
            }
        }
        if let Some(fish) = l.fish {
            let pos = picker.catches.iter().find(|(c,_,_)| **c == fish && !m.caught.contains(&fish.key))
                .map(|(_,tr,_)| tr.translation());
            if let Some(pos) = pos {
                let motion = pos - l.live;
                l.power = fish.stats_at(m).power();
                l.live = pos;
                l.origin = self.position;
                if l.hooked {
                    if pos.xz().distance(self.position.xz()) > CAST_REACH + 3.
                        || !self.scene.loot_path(m,self.position,pos,Some(self)) { return Some("Line lost"); }
                    let delta = pos - self.position;
                    self.heading = delta.x.atan2(delta.z);
                    l.sound(buttons.reel);
                    l.reach = LANDING_REACH.max(fish.bank_reach(m, self.position.xz(), pos.xz()));
                    let result = l.fight_tick(dt,l.cursor_pull,buttons.reel,t.yaw);
                    let run = if motion.xz().length_squared() > 0.000001 { motion } else { l.desired - pos };
                    l.run_heading = run.x.atan2(run.z);
                    return result;
                }
                if pos.xz().distance(l.float.xz()) <= fish.bite_radius() {
                    let previous = l.contact;
                    l.contact += dt;
                    if l.bite() >= 0. && l.bite() < dt {
                        l.sound(false);
                        fishing_sound(include_bytes!("../../../assets/audio/fishing/fish_plunge.wav"));
                    } else if l.bite() < 0. && l.contact >= 0.55
                        && ((l.contact-0.55)/l.interval).floor() > ((previous-0.55)/l.interval).floor() {
                        if !l.reeling { fishing_sound(include_bytes!("../../../assets/audio/fishing/fish_nibble.wav")); }
                    }
                } else { l.contact = 0.; }
            } else if l.hooked { return Some("Fish escaped"); }
            else { l.fish = None; l.contact = 0.; }
        }
        if l.bite() >= BITE_WINDOW { return Some("Missed bite"); }
        if tap && l.bite() >= 0. {
            l.hooked = true;
            l.phase = 0.01;
            l.desired = l.live;
        }

        None
    }
}

#[cfg(test)]
mod angling_tests {
    use super::*;
    #[test]
    fn mouse_pull_has_a_neutral_center_and_scales_with_window_width() {
        for w in [800.,1280.,2560.] {
            let pull = |x| rod_pull(Some(vec2(w*x,80.)),w);
            assert_eq!(pull(0.25),-1.);
            assert_eq!(pull(0.75),1.);
            assert_eq!(pull(0.52),0.);
            assert!((pull(0.605)-0.5).abs()<0.001);
            assert_eq!(rod_pull(None,w),0.);
        }
    }
    fn hooked() -> Angling {
        let mut l = Angling::new(Vec3::ZERO, Vec3::Z*4.);
        l.fish = Some(Swimmer { key:[0,0,0], item:inventory::PERCH });
        l.hooked = true;
        l.power = l.fish.unwrap().stats().power();
        l
    }
    fn play_step(l: &mut Angling, dt: f32, reel: bool) -> Option<&'static str> {
        let result = l.fight_tick(dt, -l.side, reel, 0.);
        let v = crate::town_fish::lure_velocity(l.live.xz(), l.desired.xz(), true);
        l.live += vec3(v.x, 0., v.y) * dt;
        result
    }

    #[test]
    fn reel_time_cannot_land_a_fish_still_in_the_pond() {
        let mut l = hooked();
        for _ in 0..600 {
            assert_eq!(l.fight_tick(1./60., -l.side, l.side == 0., 0.), None);
            assert_eq!(l.progress(), 0.);
        }
        l.live.z = 2.;
        let near = l.progress();
        l.live.z = 3.;
        assert!(l.progress() < near);
        l.live.z = LANDING_REACH + 0.01;
        assert_eq!(l.fight_tick(1./60., 0., false, 0.), None);
        l.live.z = LANDING_REACH;
        assert_eq!(l.fight_tick(1./60., 0., false, 0.), Some("Landed"));
    }

    #[test]
    fn opposing_rod_and_reel_each_slow_actual_swimmer() {
        let speed = |steer, reel| {
            let mut l = hooked();
            for _ in 0..30 { l.fight_tick(1./60., steer, reel, 0.); }
            crate::town_fish::lure_velocity(l.live.xz(), l.desired.xz(), true).length()
        };
        assert!(speed(-1., true) < speed(-1., false));
        assert!(speed(-1., false) < speed(0., false) * 0.4);
        assert!(speed(0., true) < speed(0., false));
        assert!(speed(1., false) > speed(0., false));
    }
    #[test]
    fn counterpull_and_reel_turn_a_running_fish_toward_shore() {
        for yaw in [0., 1.57, 3.14] {
            let mut l = hooked();
            for _ in 0..30 {
                l.fight_tick(1./60., -1., true, yaw);
                let v = crate::town_fish::lure_velocity(l.live.xz(), l.desired.xz(), true);
                l.live += vec3(v.x,0.,v.y)/60.;
            }
            let toward_shore = (l.origin - l.live).normalize();
            assert!((l.desired - l.live).dot(toward_shore) > 0.);
            assert!(l.progress() > 0.);
            assert!(l.tension < 0.25);
        }
    }

    #[test]
    fn strain_turns_line_red_and_release_restores_its_color() {
        let mut l = hooked();
        for _ in 0..300 {
            assert_eq!(l.fight_tick(1./60., 0., true, 0.), None);
            if l.line_load() == 2 { break; }
        }
        assert_eq!(l.line_load(), 2);
        assert_eq!(l.label(1), "Release LMB · Line may snap");
        for _ in 0..60 { l.fight_tick(1./60., 0., false, 0.); }
        assert_eq!(l.line_load(), 0);
    }

    #[test]
    fn loose_line_retrieves_gradually_and_release_cools_every_run() {
        let mut l = hooked();
        assert!(!l.retrieve(0.5));
        assert!((l.float.z - 3.39).abs() < 0.001);
        l.tension = 0.92;
        for _ in 0..60 {
            let old = l.tension;
            assert_eq!(l.fight_tick(1./60.,1.,false,0.),None);
            assert!(l.tension < old);
        }
        assert!(l.tension < 0.45);
        l.live = Vec3::Z * 1.3;
        assert_eq!(l.fight_tick(1./60.,0.,false,0.),Some("Landed"));
    }
    #[test]
    fn large_koi_run_longer_pull_harder_and_need_more_reel_windows() {
        let simulate = |slot| {
            let mut l = hooked();
            l.fish = Some(Swimmer { key: [1,3,slot], item: inventory::KOI });
            l.power = l.fish.unwrap().stats().power();
            l.fight_tick(1./60.,0.,true,0.);
            let first = (l.phase, (l.desired - l.live).length(), l.tension);
            let result = (0..60*35).find_map(|_| { let reel = l.side == 0.; play_step(&mut l, 1./60., reel) });
            assert_eq!(result, Some("Landed"));
            (first, l.fight)
        };
        let ((a,b,c), short) = simulate(0);
        let ((x,y,z), long) = simulate(2);
        assert!(x > a && y > b && z > c);
        assert!(long > 2. * short);
    }
    #[test]
    fn running_fish_snaps_overreeled_line_and_countering_lands_it() {
        for fps in [30,60,120] {
            let mut l = hooked();
            assert_eq!((0..fps*5).find_map(|_| l.fight_tick(1./fps as f32,0.,true,0.)),Some("Line snapped"));
            let mut l = hooked();
            l.live.z = 8.;
            let mut both = [false;2];
            let end = (0..fps*14).find_map(|_| {
                if l.side != 0. { both[(l.side > 0.) as usize] = true; }
                let reel = l.side == 0.;
                play_step(&mut l, 1./fps as f32, reel)
            });
            assert_eq!(both,[true,true]);
            assert_eq!(end,Some("Landed"));
        }
    }
}


fn reel_sound(on: bool) {
    if on { play_cue(Some(include_bytes!("../../../assets/audio/fishing/fish_reel.wav")), true); }
    else { play_cue(None, false); }
}

fn fishing_sound(wav: &'static [u8]) { play_cue(Some(wav), false); }

static FISHING_AUDIO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
pub(crate) fn fishing_audio(enabled:bool) {
    if FISHING_AUDIO.swap(enabled,std::sync::atomic::Ordering::Relaxed) && !enabled {
        play_cue(None,false);
    }
}
pub(crate) fn play_cue(_wav: Option<&'static [u8]>, _repeat: bool) {
    if _wav.is_some() && !FISHING_AUDIO.load(std::sync::atomic::Ordering::Relaxed) {return;}
    #[cfg(all(windows, not(test)))]
    {
        #[link(name = "winmm")]
        unsafe extern "system" {
            fn PlaySoundW(sound: *const u8, module: *mut std::ffi::c_void, flags: u32) -> i32;
        }
        if std::env::args().any(|arg| arg.starts_with("--test-")) { return; }
        // SND_MEMORY | SND_NODEFAULT | SND_ASYNC. Embedded PCM outlives asynchronous playback.
        let ptr = _wav.map_or(std::ptr::null(), |data| data.as_ptr());
        let flags = if ptr.is_null() { 0 } else if _repeat { 0x000f } else { 0x0007 };
        unsafe { PlaySoundW(ptr, std::ptr::null_mut(), flags); }
    }
}
