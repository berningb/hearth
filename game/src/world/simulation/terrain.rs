use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Tile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roof_top: Option<i32>, // legacy single tunnel
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub underground: Vec<i32>,
    // Half-open quarter-metre intervals. Short cavities are not walkable floors.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hollows: Vec<[i32; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stairs: Vec<i32>,
    #[serde(default)]
    pub tint: usize,
    pub height: i32,
    #[serde(default)]
    pub depth: i32,
    pub kind: String,
} // quarter steps, empty grass, Water, Path, Sand

impl Tile {
    pub fn floors(&self) -> impl Iterator<Item = i32> + '_ {
        self.underground.iter().copied()
    }
    pub fn has_floor(&self, h: i32) -> bool {
        self.height == h || self.underground.contains(&h)
    }
    pub fn stairs_from(&self, h: i32) -> bool {
        self.stairs.contains(&h)
    }
    pub fn add_floor(&mut self, h: i32) {
        if !self.has_floor(h) {
            self.underground.push(h);
            self.underground.sort_unstable_by(|a, b| b.cmp(a));
        }
    }
    pub fn cavity(&self, h: i32) -> Option<[i32; 2]> {
        self.hollows
            .iter()
            .copied()
            .find(|&[a, b]| a <= h && h < b)
            .or_else(|| {
                self.floors()
                    .find(|&a| a <= h && h < a + 9)
                    .map(|a| [a, a + 9])
            })
    }
    pub fn can_slice(&self, lo: i32, hi: i32) -> bool {
        (-120..=31).contains(&lo)
            && hi > lo
            && hi <= lo + 12
            && hi <= self.height
            && (lo..hi).any(|v| self.cavity(v).is_none())
            && self
                .floors()
                .all(|h| !(lo < h && hi >= h && (self.stairs_from(h) || self.stairs_from(h + 12))))
            && (hi < self.height || self.open_cut_floor(lo).is_some())
    }
    pub fn open_cut_floor(&self, lo: i32) -> Option<i32> {
        let mut floor = lo;
        while let Some([bottom, _]) = self.cavity(floor - 1) {
            floor = bottom;
        }
        (floor >= -120 && self.stairs.iter().all(|&h| h < floor)).then_some(floor)
    }
    pub fn carve(&mut self, lo: i32, hi: i32) -> u16 {
        if !self.can_slice(lo, hi) {
            return 0;
        }
        let count = (lo..hi).filter(|&v| self.cavity(v).is_none()).count() as u16;
        if hi == self.height {
            let floor = self.open_cut_floor(lo).unwrap();
            self.hollows.retain(|&[_, top]| top < floor);
            self.underground.retain(|&h| h < floor);
            self.height = floor;
            self.kind = "Path".into();
            self.tint = 0;
            return count;
        }
        let mut a = lo;
        let mut b = hi;
        for h in self.floors() {
            if h <= a && h + 9 >= a {
                a = h;
                b = b.max(h + 9);
            }
        }
        for h in self.floors() {
            if a < h && b >= h {
                b = b.max(h + 9);
            }
        }
        self.hollows.retain(|&[x, y]| {
            if y < a || x > b {
                return true;
            }
            a = a.min(x);
            b = b.max(y);
            false
        });
        self.hollows.push([a, b]);
        self.hollows.sort_unstable();
        self.underground.retain(|&h| h <= a || h >= b);
        if b - a >= 9 {
            self.add_floor(a);
        }
        count
    }
    pub fn can_excavate(&self, h: i32) -> bool {
        (-120..=22).contains(&h)
            && self.height >= h + 10
            && self.floors().all(|other| other.abs_diff(h) >= 10)
            && self.hollows.iter().all(|&[a, b]| b < h || a > h + 9)
    }
    pub fn migrate_mine(&mut self) -> bool {
        if let Some(top) = self.roof_top.take() {
            let floor = self.height;
            self.height = top;
            self.kind.clear();
            self.add_floor(floor);
        }
        (-120..=32).contains(&self.height)
            // Flooded cuts can span the entire terrain range, from -120 to +32.
            && (0..=152).contains(&self.depth) && self.bed() >= -120
            && self.floors().all(|h| (-120..=22).contains(&h) && h+10<=self.height)
            && self.hollows.iter().all(|&[a,b]| a>=-120 && a<b && b<self.height && (b-a<9 || self.has_floor(a)))
            && self.underground.windows(2).all(|w| w[0]>=w[1]+10)
            && self.stairs.iter().all(|&h| (self.has_floor(h) || h == self.bed()) && self.has_floor(h-12))
    }

    pub fn bed(&self) -> i32 {
        self.height - if self.kind == "Water" { self.depth } else { 0 }
    }
    pub fn dry(&mut self) {
        self.height = self.bed();
        self.depth = 0;
        self.kind.clear();
    }
}
