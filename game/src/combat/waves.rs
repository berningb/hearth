use super::*;

#[derive(Default)]
pub struct Waves {
    pub number: usize,
    intermission: f32,
}
pub fn roster() -> [Fighter; COUNT] {
    std::array::from_fn(|i| {
        let mut f = Fighter::new(if i == 0 { -1.15 } else { 1.55 });
        f.active = i < 2;
        if i==1 {
            f.receive(inventory::STICK, 2, None);
        }
        f
    })
}
impl Fighter {
    fn equip_undead(&mut self, wave: usize, index: usize) {
        // Introduce a breastplate first, then helmets and limb protection.
        let loadout = match wave {
            1 => 0,
            2 => 2,
            3 => {
                if index % 2 == 0 {
                    1
                } else {
                    2
                }
            }
            4 => 3,
            5 => 7,
            _ => 31,
        };
        self.gear = if index < wave.saturating_sub(1).min(COUNT - 3) {
            loadout
        } else {
            0
        };
        self.durability = std::array::from_fn(|k| if self.gear & (1 << k) != 0 { 3 } else { 0 });
    }
    pub fn wear_message(&self, owner: usize, joint: usize) -> String {
        let slot = Self::armor_slot(joint);
        let name = ["Helmet", "Chest", "Legs", "Boots", "Gloves"][slot];
        let left = self.durability[slot];
        let who = match owner {
            0 => "Your",
            1 => "Rival",
            _ => "Zombie",
        };
        if left == 0 {
            format!("{who} {name} broken")
        } else {
            format!("{who} {name}  {left}/3")
        }
    }
    pub fn absorb_arrow(&mut self, joint: usize) -> bool {
        let slot = Self::armor_slot(joint);
        // Soft clothing reduces wounds and wears down on impact, without
        // completely stopping the hit like rigid armor.
        if matches!(self.bag[20 + slot], Some(items::LEATHER_VEST | items::LINEN_SHIRT))
            || !self.protected(joint) || self.durability[slot] == 0 {
            return false;
        }
        self.durability[slot] -= 1;
        if self.durability[slot] == 0 {
            self.gear &= !(1 << slot);
            self.bag[20 + slot] = None;
        }
        true
    }
    pub fn zombie_hit(&mut self, joint: usize, power: f32) {
        match joint {
            1 => {
                self.wound(1, 100.);
            }
            0 => {
                self.wound(0, 26.);
            }
            8..=13 => {
                if self.crawl == 0. {
                    self.crawl = 0.001;
                    self.swing = 0.;
                    self.wait = 1.;
                }
                self.wound(joint, 5. + 6. * power);
            }
            _ => {
                self.wound(joint, 7. + 10. * power);
            }
        }
    }
}
impl Yard {
    pub fn over(&self) -> bool {
        self.f[0].hp == 0 || (self.f[1].active && self.f[1].hp == 0)
    }
    pub fn nearest(&self) -> usize {
        if self.waves.number == 0 {
            return 1;
        }
        (2..COUNT)
            .filter(|&i| self.f[i].active && self.f[i].hp > 0)
            .min_by(|&i, &j| {
                self.f[i]
                    .p
                    .distance_squared(self.f[0].p)
                    .total_cmp(&self.f[j].p.distance_squared(self.f[0].p))
            })
            .unwrap_or(1)
    }
    pub fn start_waves(&mut self) {
        self.f[1].active = false;
        self.waves = default();
        self.next_wave();
    }
    fn next_wave(&mut self) {
        self.waves.number += 1;
        self.waves.intermission = 0.;
        let n = self.waves.number;
        let size = (n + 2).min(COUNT - 2);
        let player = self.f[0].p;
        for k in 0..size {
            let mut z = Fighter::new(1.);
            z.variant = k + 3 * n;
            z.weapon = 3;
            z.equip_undead(n, k);
            z.hp = 52;
            let angle = TAU * k as f32 / size as f32 + n as f32 * 0.72;
            z.p = vec3(angle.sin() * (fortify::LIMIT.x - 0.15), 0., angle.cos() * (fortify::LIMIT.z - 0.15));
            if z.p.distance(player) < 3. {
                z.p = (z.p + vec3(-angle.cos(), 0., angle.sin()) * 3.5)
                    .clamp(-fortify::LIMIT, fortify::LIMIT);
            }
            if z.p.distance(player) < 2. {
                z.p *= -1.;
            }
            // A displacement away from the player can land inside a barricade.
            if !self.fort.clear_spawn(z.p) {
                for step in 1..=32 {
                    let a = angle + step as f32 * TAU / 32.;
                    let candidate = vec3(a.sin() * (fortify::LIMIT.x - 0.15), 0.,
                                         a.cos() * (fortify::LIMIT.z - 0.15));
                    if candidate.distance(player) >= 2. && self.fort.clear_spawn(candidate)
                        && self.f[2..2+k].iter().all(|f| candidate.distance(f.p) > 0.87)
                    {
                        z.p = candidate;
                        break;
                    }
                }
            }
            z.face(player - z.p, 1.);
            self.f[2 + k] = z;
        }
    }
    pub fn wave_status(&self) -> String {
        let count = self.f[2..].iter().filter(|z| z.active && z.hp > 0).count();
        let status = if self.over() {
            String::from("Fallen   /   Restarting")
        } else if count == 0 {
            format!("Next wave in {:.0}s", self.waves.intermission.ceil())
        } else {
            format!("{count} remaining")
        };
        format!(
            "WAVE {}   /   {status}\nZ  Return to practice",
            self.waves.number
        )
    }
}
pub fn tick(
    kit: Res<art::LootKit>,
    mut yard: ResMut<Yard>,
    time: Res<Time>,
    mut c: Commands,
    joints: Query<(Entity, &art::Part)>,
    wounds: Query<(Entity, &health::Bleed)>,
    arrows: Query<&GlobalTransform, With<archery::Embedded>>,
) {
    let y = &mut *yard;
    if y.waves.number == 0 || y.over() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let player = y.f[0].clone();
    let mut alive = false;
    for i in 2..COUNT {
        if !y.f[i].active {
            continue;
        }
        if y.f[i].hp == 0 {
            y.f[i].fall = (y.f[i].fall + dt).min(2.);
            y.f[i].v = Vec3::ZERO;
            continue;
        }
        alive = true;
        let origin = y.f[i].p;
        let d = player.p - origin;
        let dir = d.normalize_or_zero();
        let mut push = Vec3::ZERO;
        for (j, o) in y.f.iter().enumerate().skip(2) {
            if j != i && o.active && o.hp > 0 {
                let gap = origin - o.p;
                push += gap.normalize_or_zero() * (0.87 - gap.length()).max(0.) * 6.;
            }
        }
        let player_alive = y.f[0].hp > 0;
        let z = &mut y.f[i];
        z.face(dir, dt);
        z.wait -= dt;
        z.hurt = (z.hurt - dt * 4.).max(0.);
        let speed = (0.73 + 0.09 * (z.variant % 4) as f32 + 0.045 * y.waves.number.min(10) as f32)
            * z.walk_factor();
        let crawling = z.crawl > 0.;
        let falling = crawling && z.crawl < 0.78;
        if crawling {
            z.crawl = (z.crawl + dt).min(2.);
        }
        let pace = if falling {
            0.
        } else if z.swing > 0. || z.hurt > 0.4 {
            0.1
        } else {
            if crawling { 0.35 } else { speed }
        };
        let target =
            dir * ((d.length() - if crawling { 1.0 } else { 0.85 }) * 4.).clamp(-2., pace) + push;
        z.v = z.v.lerp(target, 1. - (-dt * 10.).exp());
        z.p = (origin + z.v * dt).clamp(-fortify::LIMIT, fortify::LIMIT);
        z.phase += z.p.distance(origin) * 9.;
        let obstruction = y.fort.obstacle(z.p, player.p);
        if !falling
            && z.swing <= 0.
            && z.wait <= 0.
            && (obstruction.is_some() || d.length() < 1.15)
            && z.hurt <= 0.1
        {
            z.swing = 1.;
            z.wait = 1.55 + (z.variant % 4) as f32 * 0.14;
            z.attacks += 1;
        }
        let before = z.swing;
        z.swing = (before - dt / 0.72).max(0.);
        if before > 0.45 && z.swing <= 0.45 && z.hurt < 0.6 && player_alive {
            if let Some(index) = obstruction {
                y.fort.strike(index);
                continue;
            }
            if d.length() >= 1.34 {
                continue;
            }
            y.flash = 0.19;
            y.to = player.p + Vec3::Y;
            y.blocked = player.guard > 0.5 && player.dir().dot(-dir) > 0.25;
            if !y.blocked {
                let joint = if crawling {
                    [9, 12][z.attacks % 2]
                } else {
                    [0, 3, 6, 8, 11, 2, 5][(z.attacks + i) % 7]
                };
                if y.f[0].absorb_arrow(joint) {
                    y.blocked = true;
                    y.armor_timer = 1.6;
                    y.armor_notice = y.f[0].wear_message(0, joint);
                    continue;
                }
                let damage = y.f[0].wound(joint, 11.);
                if let Some((bone, _)) = joints.iter().find(|(_, p)| p.0 == 0 && p.1 == joint) {
                    c.spawn(health::Bleed {
                        bone,
                        at: vec3(0., if joint == 0 { 0.22 } else { -0.08 }, 0.07),
                        owner: 0,
                        joint,
                        arrow: None,
                        treated: false,
                        normal: Vec3::Z,
                        timer: 0.,
                        intensity: damage as f32 / 32.,
                        kind: town_health::Injury::Bite,
                        stitched: false,
                        recovery: 0.,
                    });
                }
            }
        }
    }
    if alive {
        return;
    }
    if y.waves.intermission == 0. {
        y.waves.intermission = 5.;
    }
    y.waves.intermission -= dt;
    if y.waves.intermission <= 0. {
        // Release lodged shafts in world space before recycling the rigs.
        for (id, w) in &wounds {
            if w.owner < 2 {
                continue;
            }
            if let Some(e) = w.arrow
                && let Ok(t) = arrows.get(e)
            {
                c.entity(e)
                    .remove::<ChildOf>()
                    .insert(t.compute_transform());
            }
            c.entity(id).despawn();
        }
        for z in &y.f[2..] {
            if z.active {
                inventory::salvage(&mut c, &kit, z);
            }
        }
        y.next_wave();
    }
}

#[test]
fn waves_preserve_player_and_ignore_dead_targets() {
    let mut y = Yard::default();
    y.start_waves();
    assert_eq!(y.f.iter().filter(|f| f.active).count(), 4);
    y.f[0].hp = 72;
    y.f[0].arrows = 4;
    let i = y.nearest();
    y.f[i].hp = 0;
    assert_ne!(y.nearest(), i);
    assert!(!y.over());
    for _ in 0..12 {
        y.next_wave();
        assert!(y.f[2..].iter().filter(|f| f.active).all(|f| y.fort.clear_spawn(f.p)));
    }
    assert_eq!(y.f[0].hp, 72);
    assert_eq!(y.f[0].arrows, 4);
    assert!(y.f[2..].iter().all(|f| f.hp > 0 && f.active));
}

#[test]
fn undead_arrow_rules() {
    let mut y = Yard::default();
    y.start_waves();
    let mut z = y.f[2].clone();
    z.zombie_hit(1, 0.2);
    assert_eq!(z.hp, 0);
    for j in 8..=13 {
        let mut leg = y.f[2].clone();
        leg.zombie_hit(j, 1.);
        assert!(leg.crawl > 0. && leg.hp > 0);
    }
    let mut z = y.f[2].clone();
    z.equip_undead(6, 0);
    for hp in [2, 1, 0] {
        assert!(z.absorb_arrow(0));
        assert_eq!(z.durability[1], hp);
        assert_eq!(z.durability[0], 3);
        assert_eq!(z.hp, 52);
    }
    assert!(!z.absorb_arrow(0));
    assert!(!z.protected(0));
    z.zombie_hit(0, 1.);
    assert_eq!(z.hp, 26);
    z.zombie_hit(0, 0.4);
    assert_eq!(z.hp, 0);
}
