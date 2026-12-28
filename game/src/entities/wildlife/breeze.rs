use bevy::prelude::*;

// Hold a heading between fronts. Interpolate angles so a reversal never
// collapses the wind vector or rotates the entire water texture.
pub(crate) fn velocity(t: f32) -> Vec2 {
    let front = (t / 26.).floor() as i32;
    let heading =
        |i| crate::town_land::scatter(i, 7183) as f32 * (std::f32::consts::TAU / u32::MAX as f32);
    let a = heading(front);
    let delta = heading(front + 1) - a;
    let u = ((t.rem_euclid(26.) - 18.) / 8.).clamp(0., 1.);
    let angle =
        a + delta.sin().atan2(delta.cos()) * u * u * (3. - 2. * u) + 0.12 * (t * 0.53).sin();
    Vec2::from_angle(angle) * (0.93 + 0.34 * (t * 0.87).sin() + 0.19 * (t * 2.1).sin())
}

#[derive(Default, Clone)]
pub(crate) struct Drift {
    pub waves: Vec2,
    pub stick: Vec2,
    pub log: Vec2,
}

// Weather is transient. It must not create editor undo records or make
// the saved map compare unequal to the live settlement.
impl PartialEq for Drift {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Drift {
    pub fn advance(&mut self, t: f32, strength: f32, dt: f32) {
        let flow = velocity(t) * strength.sqrt();
        self.waves += flow * dt * 0.74;
        self.stick = self.stick.lerp(flow * 0.21, 1. - (-dt * 1.35).exp());
        self.log = self.log.lerp(flow * 0.083, 1. - (-dt * 0.48).exp());
    }
}
