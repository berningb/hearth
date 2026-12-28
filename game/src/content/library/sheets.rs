use super::*;

fn filename(key: &str) -> String {
    let slug: String = key
        .rsplit('/')
        .next()
        .unwrap_or("")
        .chars()
        .take(48)
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    format!(
        "{}-{}.png",
        slug,
        &blake3::hash(key.as_bytes()).to_hex()[..16]
    )
}

#[derive(Default)]
pub(super) struct Viewer {
    zoom: f32,
    center: Vec2,
    drag: Option<Vec2>,
}
impl Viewer {
    pub fn pan(&mut self, pos: Option<Vec2>, pressed: bool, w: f32, h: f32) -> bool {
        let Some(point) = pos.filter(|p| pressed && self.zoom > 1. && p.y > 52.) else {
            self.drag = None;
            return false;
        };
        let Some(last) = self.drag.replace(point) else {
            return false;
        };
        let margin = Vec2::splat(0.5 / self.zoom);
        let old = self.center;
        self.center =
            (old + (last - point) / Self::size(w, h) / self.zoom).clamp(margin, Vec2::ONE - margin);
        old != self.center
    }
    fn size(w: f32, h: f32) -> Vec2 {
        vec2(16., 11.) * ((w - 16.) / 16.).min((h - 62.) / 11.).max(1.)
    }
    pub fn zoom(&mut self, delta: f32, mouse: Option<Vec2>, w: f32, h: f32) {
        let extent = Self::size(w, h);
        let pos = mouse.map_or(Vec2::ZERO, |m| {
            ((m - vec2(w / 2., (h + 50.) / 2.)) / extent).clamp(Vec2::splat(-0.5), Vec2::splat(0.5))
        });
        let next = if delta == 0. {
            1.
        } else {
            (self.zoom * 1.5f32.powf(delta.signum())).clamp(1., 5.)
        };
        let margin = Vec2::splat(0.5 / next);
        self.center =
            (self.center + pos * (1. / self.zoom - 1. / next)).clamp(margin, Vec2::ONE - margin);
        self.zoom = next;
    }
}

#[test]
fn stable_sheet_paths_and_zoom() {
    assert_ne!(filename("Workshop/A/Hen"), filename("Workshop/B/Hen"));
    assert!(!filename("../A:B").contains(['/', ':']));
    let mut v = Viewer {
        zoom: 1.,
        center: Vec2::splat(0.5),
        ..default()
    };
    v.zoom(1., Some(Vec2::ZERO), 800., 600.);
    assert!(v.center.x < 0.5 && v.center.x >= 0.5 / v.zoom);
    assert!(!v.pan(Some(vec2(300., 300.)), true, 800., 600.));
    assert!(v.pan(Some(vec2(120., 300.)), true, 800., 600.));
    assert!(v.center.x > 0.45);
    v.zoom(0., None, 800., 600.);
    assert_eq!(v.center, Vec2::splat(0.5));
}
