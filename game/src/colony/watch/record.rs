//! Watch-only event stream. Sample after each simulation step, independent of UI frames.
use super::*;
use serde_json::{Value, json};
use std::{
    fs::File,
    io::{BufWriter, Write},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

struct Span {
    name: String,
    job: Option<Job>,
    activity: &'static str,
    goal: &'static str,
    since: u64,
    job_since: u64,
    timed_out: bool,
    idle: u64,
    wandering: u64,
    off_duty: u64,
    hp: i32,
    position: Vec3,
    hunger: f32,
    water: f32,
    energy: f32,
}

pub(crate) struct Recorder {
    out: Option<BufWriter<File>>,
    real: Instant,
    flushed: Instant,
    now: u64,
    speed: u8,
    states: Vec<Span>,
    recent: VecDeque<String>,
    last: Option<([u32; 3], usize, usize, usize)>,
    hour: u64,
}

fn stamp(s: u64) -> String {
    let t = s + 8 * 3600;
    format!(
        "D{} {:02}:{:02}:{:02}",
        1 + t / 86400,
        t / 3600 % 24,
        t / 60 % 60,
        t % 60
    )
}
fn duration(s: u64) -> String {
    format!("{}h {:02}m {:02}s", s / 3600, s / 60 % 60, s % 60)
}

impl Recorder {
    pub(crate) fn start(t: &Town) -> Self {
        Self::start_scenario(t, if t.map.colony.solo_start == Some(true) { "solo" } else { "standard" })
    }

    pub(super) fn start_scenario(t: &Town, scenario: &str) -> Self {
        let epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let folder = crate::stash::folder().join("Watch Runs");
        let path = folder.join(format!("watch-{epoch}-seed-{}.jsonl", t.seed));
        let out = std::fs::create_dir_all(&folder)
            .and_then(|_| File::create_new(&path))
            .map_err(|e| warn!("Watch log {}: {e}", path.display()))
            .ok()
            .map(BufWriter::new);
        let mut run = Self {
            out,
            real: Instant::now(),
            flushed: Instant::now(),
            now: 0,
            speed: t.map.colony.speed,
            states: vec![],
            recent: default(),
            last: None,
            hour: 0,
        };
        run.write(
            "run_start",
            json!({"seed":t.seed,"unix_ms":epoch,"format":1,"map_size":t.map.size,
            "arrival_rule":"spare sheltered regular bed, two prepared portions per current resident plus two for arrival, four people per outhouse",
            "scenario":scenario,
            "population":t.map.objects.iter().filter_map(beds::eligible).count(),
            "planner":"forage, craft, till, plant, fell, split, deliver, build, recruit"}),
        );
        run.observe(t);
        run.flush();
        run
    }
    pub(crate) fn saving(&self) -> bool {
        self.out.is_some()
    }
    fn write(&mut self, event: &str, mut data: Value) {
        if let Some(out) = &mut self.out {
            data["event"] = json!(event);
            data["time"] = json!(stamp(self.now));
            data["game_s"] = json!(self.now);
            data["real_ms"] = json!(self.real.elapsed().as_millis() as u64);
            data["speed"] = json!(self.speed);
            if let Err(e) = writeln!(out, "{data}") {
                warn!("Watch log write failed: {e}");
                self.out = None;
            }
        }
    }
    fn flush(&mut self) {
        if let Some(out) = &mut self.out
            && let Err(e) = out.flush()
        {
            warn!("Watch log flush failed: {e}");
            self.out = None;
        }
        self.flushed = Instant::now();
    }
    pub(crate) fn speed(&mut self, speed: u8) {
        if self.speed != speed {
            self.speed = speed;
            self.write("speed", json!({}));
            self.flush();
        }
    }
    fn note(&mut self, text: String) {
        self.recent
            .push_front(format!("{}  {text}", stamp(self.now)));
        self.recent.truncate(4);
    }
    // A finished timer can still fail its arrival/material check. Record the
    // timer separately from confirmed construction and resource changes.
    pub(in crate::town_colony) fn elapsed(&mut self, m: &Map, p: &Person, j: Job) {
        self.now = (m.colony.fish_growth_days * 86400.).round() as u64;
        if let Some(s) = self
            .states
            .iter_mut()
            .find(|s| s.name == p.name && s.job == Some(j))
        {
            s.timed_out = true;
        }
        let tool = match j.action {
            Camp(Task::Stalk) => Some(crate::inventory::SPEAR),
            Camp(Task::Butcher) => Some(crate::inventory::KNIFE),
            Camp(Task::Make(7 | 8 | crate::items::LEATHER_VEST | crate::items::LINEN_SHIRT)) => Some(crate::inventory::NEEDLE),
            Camp(Task::SetUp("Table" | "Outhouse" | "Tanning Rack") | Task::SetUpFloor) => Some(crate::inventory::HAMMER),
            Camp(Task::Make(crate::inventory::PLANK)) => {
                Some(if p.equipment.has_loose(crate::inventory::SAW) {
                    crate::inventory::SAW
                } else {
                    crate::inventory::AXE
                })
            }
            Camp(Task::Gather(_) | Task::WildGrain)
                if p.equipment.has_loose(crate::inventory::BASKET) =>
            {
                Some(crate::inventory::BASKET)
            }
            _ => tools::required(j.action, p),
        };
        self.write(
            "action_timer_finished",
            json!({"pawn":p.name,"job":j.action.label(),
            "tool":tool.map(|id|crate::items::NAMES[id]),"uses_before":tool.and_then(|id|p.equipment.work_uses(id)),
            "target":j.at.to_array(),"cargo_before":p.bag,"gear":p.equipment.gear,
            "item":match j.action {Camp(task)=>task.item().map(|id|crate::items::NAMES[id]),_=>None},
            "weapon":p.equipment.weapon}),
        );
    }
    pub(in crate::town_colony) fn livelihood(&mut self, p: &Person, task: Task, qty: usize) {
        let event = match task {
            Task::Stalk => "deer_killed",
            Task::Butcher => "deer_butchered",
            Task::Wear(_) => "clothing_equipped",
            _ => "meat_delivered",
        };
        self.write(if qty==0{"uncompleted"}else{event},json!({"pawn":p.name,"job":task.label(),"qty":qty,"gear":p.equipment.gear,"item_id":task.item()}));
    }
    pub(in crate::town_colony) fn result(
        &mut self,
        p: &Person,
        task: Task,
        before: u32,
        after: u32,
    ) {
        let (item, qty) = match task {
            Task::Make(7) => ("Chest armor", after.saturating_sub(before)),
            Task::Make(8) => ("Leg armor", after.saturating_sub(before)),
            Task::Make(id) => (crate::items::NAMES[id], after.saturating_sub(before)),
            Task::SetUp(kind) => (kind, after.saturating_sub(before)),
            Task::SetUpFloor => ("Upstairs room", u32::from(after > before)),
            _ => return,
        };
        self.write(if qty>0{"produced"}else{"blocked"},json!({"pawn":p.name,"item":item,"qty":qty,"reason":if qty>0{"completed"}else{"materials, tool or site no longer available"}}));
        if qty == 0 {
            self.note(format!("{} could not finish {item}", p.name));
        } else if !matches!(
            task,
            Task::Make(
                crate::inventory::PLANK | crate::inventory::STRING | crate::inventory::WHEAT_SEED
            )
        ) {
            self.note(format!("{} made {item}", p.name));
        }
    }
    pub(in crate::town_colony) fn build(&mut self, m: &Map, at: IVec2, ok: bool, detail: &str) {
        self.now = (m.colony.fish_growth_days * 86400.).round() as u64;
        let pawn = self
            .states
            .iter()
            .find(|s| s.job.is_some_and(|j| j.action == BuildAt && j.at == at))
            .map(|s| s.name.clone());
        self.write(
            if ok { "built" } else { "build_failed" },
            json!({"target":at.to_array(),"pawn":pawn,"detail":detail}),
        );
    }
    fn event(&mut self, i: usize, kind: &str, reason: &str) {
        let s = &self.states[i];
        let elapsed = self.now - s.since;
        let data = json!({"pawn":s.name,"activity":s.activity,"goal":s.goal,
            "job":s.job.map(|j|j.action.label()),"target":s.job.map(|j|j.at.to_array()),
            "position":s.position.to_array(),"hp":s.hp,"hunger":s.hunger,"water":s.water,
            "energy":s.energy,"from":stamp(s.since),"duration_s":elapsed,"reason":reason,
            "job_from":stamp(s.job_since),"job_duration_s":self.now-s.job_since});
        self.write(kind, data);
    }
    fn stop(&mut self, i: usize, reason: &str) {
        let s = &mut self.states[i];
        let elapsed = self.now - s.since;
        if s.goal == "Off duty until morning" {
            s.off_duty += elapsed;
        } else if s.activity == "Idle" {
            s.idle += elapsed;
        } else if s.job.is_some_and(|j| j.action == Walk) {
            s.wandering += elapsed;
        }
        let msg = format!("{}  {} ended  {}", s.name, s.activity, duration(elapsed));
        self.note(msg);
        self.event(i, "stop", reason);
    }
    pub(super) fn final_sample(&mut self, t: &Town) {
        let end = (t.map.colony.fish_growth_days * 86400.).round() as u64;
        if end % 3600 != 0 {
            self.hour = u64::MAX;
            self.observe(t);
        }
        self.flush();
    }

    pub(crate) fn observe(&mut self, t: &Town) {
        let m = &t.map;
        self.now = (m.colony.fish_growth_days * 86400.).round() as u64;
        let hourly = self.now / 3600 != self.hour;
        self.hour = self.now / 3600;
        let mut rooms = 0;
        let mut grain = 0;
        let (mut beds_count, mut assigned, mut toilets, mut dressed) = (0, 0, 0, 0);
        let mut chest_grain=0;
        for (index,o) in m.objects.iter().enumerate() {
            match o.kind.as_str() {
                "Chest" => {
                    chest_grain+=storage::goods(m,storage::Place::Furn(index))[1];
                    continue;
                }
                "Bed" if !o.medical => {
                    beds_count += 1;
                    assigned += usize::from(o.bed_owner.is_some());
                    continue;
                }
                "Outhouse" => {
                    toilets += 1;
                    continue;
                }
                "Room" => {
                    rooms += 1;
                    continue;
                }
                "Grain" => {
                    if o.work_order.is_some() {
                        grain += 1;
                    }
                    continue;
                }
                "Villager" if !o.undead() => {}
                _ => continue,
            }
            let Some(p) = o.person.as_ref() else { continue };
            if p.equipment.gear & 6 == 6 {
                dressed += 1;
            }
            let (activity, goal) = describe(m, o, p);
            let job = if o.dead() { None } else { p.job() };
            let i = self
                .states
                .iter()
                .position(|s| s.name == p.name)
                .unwrap_or(self.states.len());
            let new = i == self.states.len();
            if new {
                self.states.push(Span {
                    name: p.name.clone(),
                    job,
                    activity,
                    goal,
                    since: self.now,
                    job_since: self.now,
                    timed_out: false,
                    idle: 0,
                    wandering: 0,
                    off_duty: 0,
                    hp: o.hp(),
                    position: p.position,
                    hunger: p.hunger,
                    water: p.needs.water,
                    energy: p.energy,
                });
                self.write(if i<3 {"founder"} else {"arrival"},json!({"pawn":p.name,"origin":p.origin,
                    "population":i+1,"grain_after":storage::totals(m)[1],"grain_spent":0}));
                self.note(format!("{} joined", p.name));
            }
            let s = &mut self.states[i];
            let changed = s.job != job || s.activity != activity || s.goal != goal;
            let health = s.hp != o.hp();
            s.hp = o.hp();
            s.position = p.position;
            s.hunger = p.hunger;
            s.water = p.needs.water;
            s.energy = p.energy;
            if changed {
                self.stop(
                    i,
                    if o.dead() {
                        "death"
                    } else if self.states[i].job == job {
                        "phase change"
                    } else if self.states[i].timed_out {
                        "timer finished"
                    } else if self.states[i].job.is_some() {
                        "job changed before timer finished"
                    } else {
                        "job changed"
                    },
                );
                let s = &mut self.states[i];
                if s.job != job {
                    s.job_since = self.now;
                    s.timed_out = false;
                }
                s.job = job;
                s.activity = activity;
                s.goal = goal;
                s.since = self.now;
            }
            if new || changed {
                self.event(i, "start", "activity");
                if let Some(Job {
                    action: Camp(task), ..
                }) = job
                    && let Some(item) = task.item()
                {
                    self.write("supply_job",json!({"pawn":p.name,"task":task.label(),"item":crate::items::NAMES[item],"goal":goal}));
                }
            }
            if health {
                self.event(i, if o.dead() { "death" } else { "health" }, "hp changed");
            }
            if hourly || new {
                self.write("pawn_snapshot",json!({"pawn":p.name,"position":p.position.to_array(),"hp":o.hp(),
                    "care":p.care,"health":o.injuries,"meal_policy":p.meals,"work_rate":p.work_efficiency(),"clothing_wet":p.equipment.clothing_wetness(),"patient":p.care.resting,"bed":p.sleeping_bed(),
                    "resident":p.bed_resident,"assigned_bed":beds::assigned_bed(m,p.bed_resident).map(|i|m.objects[i].pos().to_array()),
                    "hunger":p.hunger,"water":p.needs.water,"energy":p.energy,"bladder":p.needs.bladder,
                    "stamina":p.needs.stamina,"comfort":p.needs.comfort,"hygiene":p.needs.hygiene,
                    "fun":p.needs.fun,"company":p.needs.company,"efficiency":p.efficiency(),
                    "skills":p.skills,"cargo":p.bag,"equipment":p.equipment,"activity":activity,"goal":goal}));
            }
        }
        let mut stock=m.colony.stock;
        stock[1]+=chest_grain;
        let status = (stock, rooms, m.plan.blueprints.len(), grain);
        if hourly || Some(status) != self.last {
            if self.last.is_some_and(|l| l.1 < rooms) {
                if let Some(room)=m.objects.iter().rev().find(|o|o.kind=="Room"){self.note(format!("{} finished (room {rooms})",camp::rooms::role(m,room)));}
            }
            self.last = Some(status);
            let inside=|kind:&str|m.objects.iter().filter(|o|o.kind==kind&&o.group!=0).count();
            self.write(
                "colony",
                json!({"planks":status.0[0],"grain":status.0[1],"meat":status.0[2],
                "chest_grain":chest_grain,"camp_grain":m.colony.stock[1],
                "stockpile_tiles":m.plan.zones.iter().filter(|z|z.stockpile()).map(|z|z.cells.len()).sum::<usize>(),
                "medicine":pile(m,crate::inventory::MEDICINE),"herbs":pile(m,crate::inventory::HERB),"cooked":pile(m,crate::inventory::COOKED_MEAT),"hospital_beds":m.objects.iter().filter(|o|o.medical).count(),"lit_fires":m.objects.iter().filter(|o|crate::town_fire::lit(o)).count(),"weather":t.weather,
                "living":m.objects.iter().filter_map(beds::eligible).count(),"beds":beds_count,"assigned_beds":assigned,"outhouses":toilets,"fully_dressed":dressed,
                "bread":pile(m,crate::inventory::BREAD),"flour":pile(m,crate::inventory::FLOUR),"sticks":pile(m,crate::inventory::STICK),"rock":pile(m,crate::inventory::ROCK),
                "grinders":m.objects.iter().filter(|o|o.kind=="Grain Grinder").count(),"indoor_beds":super::indoor_beds(m).count(),
                "recruitment":super::admission(m,m.objects.iter().filter_map(beds::eligible).count()).err().unwrap_or("Ready"),
                "private_homes":camp::rooms::homes(m).count(),
                "tamed_deer":m.colony.fauna.animals.iter().filter(|a|a.kind==crate::town_fauna::Kind::Deer && a.tamed).count(),
                "benches":m.objects.iter().filter(|o|o.kind=="Bench").count(),"chests":m.objects.iter().filter(|o|o.kind=="Chest").count(),
                "indoor_grinders":inside("Grain Grinder"),"indoor_stoves":inside("Stove"),"indoor_tables":inside("Table"),
                "indoor_benches":inside("Crafting Bench"),"indoor_chests":inside("Chest"),"indoor_hospital":inside("Hospital bed"),
                "rooms":rooms,"plots":grain,"blueprints":status.2,"population":self.states.len()}),
            );
        }
        if self.flushed.elapsed().as_secs() >= 1 {
            self.flush();
        }
    }
    pub(crate) fn text(&self, m: &Map) -> String {
        let pop = m.objects.iter().filter_map(beds::eligible).count();
        let reason = super::admission(m, pop).err().unwrap_or("Ready");
        let mut lines = vec![format!("Next settler  Â·  {reason}")];
        for s in &self.states {
            lines.push(format!(
                "{}   {}   Â·   {}   Â·   {}\n{}   Â·   Food {:.0}   Water {:.0}   Energy {:.0}",
                s.name,
                s.activity,
                stamp(s.since),
                duration(self.now - s.since),
                s.goal,
                s.hunger,
                s.water,
                s.energy
            ));
        }
        lines.push("RECENT EVENTS".into());
        lines.push(self.recent.iter().cloned().collect::<Vec<_>>().join("\n"));
        lines.join("\n\n")
    }
}
impl Drop for Recorder {
    fn drop(&mut self) {
        for i in 0..self.states.len() {
            self.stop(i, "run ended");
            let s = &self.states[i];
            self.write("summary",json!({"pawn":s.name,"idle_s":s.idle,"wandering_s":s.wandering,"off_duty_s":s.off_duty}));
        }
        self.write("run_end", json!({}));
        self.flush();
    }
}
