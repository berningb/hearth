use bevy::{
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

// Warm, toy-like heraldic pictograms. Each silhouette is painted onto a dark
// outline, then receives a small cream highlight for legibility at 36px.
pub fn icon(images: &mut Assets<Image>, key: &str) -> Handle<Image> {
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    // Keep the supplied silhouettes local to the action bar. Other panels share the painted icons.
    let bar: &[u8] = match key {
        "BarBuild" => include_bytes!("../../../assets/icons/action-bar/build.png"),
        "BarCrafting" => include_bytes!("../../../assets/icons/action-bar/crafting.png"),
        "BarOrders" => include_bytes!("../../../assets/icons/action-bar/orders.png"),
        "BarZones" => include_bytes!("../../../assets/icons/action-bar/zones.png"),
        "BarWork" => include_bytes!("../../../assets/icons/action-bar/work.png"),
        "BarPeople" => include_bytes!("../../../assets/icons/action-bar/people.png"),
        "BarAnimals" => include_bytes!("../../../assets/icons/action-bar/animals.png"),
        "BarStorage" => include_bytes!("../../../assets/icons/action-bar/storage.png"),
        "BarBuilding" => include_bytes!("../../../assets/icons/action-bar/building.png"),
        _ => return painted_icon(images, key),
    };
    images.add(
        Image::from_buffer(
            bar,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::linear(),
            default(),
        )
        .expect("embedded action bar icon"),
    )
}

fn painted_icon(images: &mut Assets<Image>, key: &str) -> Handle<Image> {
    const N: usize = 64;
    let px = vec![std::cell::Cell::new([0u8; 4]); N * N];
    let gold = [235, 184, 91, 255];
    let cream = [249, 226, 174, 255];
    let green = [133, 194, 103, 255];
    let teal = [86, 166, 147, 255];
    let red = [206, 101, 72, 255];

    let wood = [176, 120, 69, 255];
    let stone = [174, 166, 143, 255];
    let outline = [49, 52, 42, 255];
    let line = |a: (i32, i32), b: (i32, i32), color: [u8; 4], th: i32| {
        let (mut x, mut y) = a;
        let dx = (b.0 - x).abs();
        let sx = if x < b.0 { 1 } else { -1 };
        let dy = -(b.1 - y).abs();
        let sy = if y < b.1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            for oy in -th..=th {
                for ox in -th..=th {
                    let (u, v) = (x + ox, y + oy);
                    if (0..64).contains(&u)
                        && (0..64).contains(&v)
                        && ox * ox + oy * oy <= th * th + 1
                    {
                        px[(v * 64 + u) as usize].set(color);
                    }
                }
            }
            if (x, y) == b {
                break;
            }
            let e = 2 * err;
            if e >= dy {
                err += dy;
                x += sx
            }
            if e <= dx {
                err += dx;
                y += sy
            }
        }
    };
    let polygon = |pts: &[(i32, i32)], fill: [u8; 4]| {
        let miny = pts.iter().map(|p| p.1).min().unwrap_or(0);
        let maxy = pts.iter().map(|p| p.1).max().unwrap_or(-1);
        for y in miny..=maxy {
            let mut xs = Vec::new();
            for i in 0..pts.len() {
                let (x1, y1) = pts[i];
                let (x2, y2) = pts[(i + 1) % pts.len()];
                if (y1 <= y && y < y2) || (y2 <= y && y < y1) {
                    xs.push(x1 + (y - y1) * (x2 - x1) / (y2 - y1));
                }
            }
            xs.sort();
            for pair in xs.chunks(2) {
                if pair.len() == 2 {
                    for x in pair[0]..=pair[1] {
                        if (0..64).contains(&x) && (0..64).contains(&y) {
                            px[(y * 64 + x) as usize].set(fill);
                        }
                    }
                }
            }
        }
        for i in 0..pts.len() {
            line(pts[i], pts[(i + 1) % pts.len()], outline, 3);
        }
        for i in 0..pts.len() {
            line(pts[i], pts[(i + 1) % pts.len()], fill, 1);
        }
    };
    let stroke = |pts: &[(i32, i32)], fill: [u8; 4], th: i32| {
        for pair in pts.windows(2) {
            line(pair[0], pair[1], outline, th + 2);
            line(pair[0], pair[1], fill, th);
        }
    };
    match key {
        "PauseTime" => {
            for x in [14, 37] {
                polygon(
                    &[(x, 9), (x + 12, 9), (x + 12, 55), (x, 55)],
                    [194, 225, 242, 255],
                );
            }
        }
        "PlayTime" | "FastTime" | "FastestTime" => {
            let (count, step, start) = match key {
                "PlayTime" => (1, 40, 15),
                "FastTime" => (2, 26, 7),
                _ => (3, 19, 4),
            };
            for i in 0..count {
                let x = start + i * step;
                polygon(
                    &[(x, 10), (x + step - 3, 32), (x, 54)],
                    [194, 225, 242, 255],
                );
            }
        }
        "ToggleOn" => {
            stroke(&[(7, 32), (24, 49), (56, 11)], [71, 244, 104, 255], 7);
        }
        "ToggleOff" => {
            for (a, b) in [(12, 52), (52, 12)] {
                stroke(&[(a, 12), (b, 52)], [255, 83, 74, 255], 7);
            }
        }
        "Rooms" => {
            stroke(
                &[(39, 55), (8, 55), (8, 9), (56, 9), (56, 55), (52, 55)],
                cream,
                4,
            );
            stroke(&[(29, 9), (29, 31), (9, 31)], teal, 4);
            stroke(&[(29, 31), (40, 31)], teal, 4);
        }
        "Temperature" => {
            stroke(&[(25, 12), (25, 44)], cream, 10);
            line((25, 45), (25, 45), outline, 14);
            line((25, 45), (25, 45), cream, 12);
            line((25, 24), (25, 45), red, 4);
            line((25, 45), (25, 45), red, 8);
            for y in [11, 22, 33] {
                line((43, y), (53, y), gold, 2);
            }
        }
        "RoofView" => {
            polygon(&[(39, 9), (48, 9), (48, 29), (39, 29)], wood);
            polygon(
                &[(4, 36), (31, 10), (60, 36), (52, 43), (31, 24), (12, 43)],
                red,
            );
            stroke(&[(16, 51), (48, 51)], cream, 3);
            line((7, 34), (31, 12), gold, 2);
        }
        "Autopilot" => {
            for i in 0..4 {
                let turn = |(mut x, mut y)| {
                    for _ in 0..i {
                        (x, y) = (64 - y, x);
                    }
                    (x, y)
                };
                stroke(&[turn((32, 6)), turn((32, 58))], wood, 3);
                stroke(&[turn((13, 32)), turn((18, 18)), turn((32, 13))], gold, 4);
            }
            polygon(&[(25, 19), (45, 32), (25, 45)], cream);
        }
        "Reports" => {
            for (x, y, c) in [(7, 37, cream), (25, 23, gold), (43, 9, green)] {
                polygon(&[(x, y), (x + 12, y), (x + 12, 54), (x, 54)], c);
            }
        }
        "Book" => {
            polygon(
                &[(5, 11), (21, 11), (31, 17), (31, 55), (20, 49), (5, 49)],
                cream,
            );
            polygon(
                &[(59, 11), (43, 11), (33, 17), (33, 55), (44, 49), (59, 49)],
                gold,
            );
            for y in [21, 29, 37] {
                line((11, y), (24, y + 2), wood, 1);
                line((40, y + 2), (53, y), wood, 1);
            }
        }
        "Growing" => {
            polygon(&[(8, 48), (30, 39), (56, 47), (33, 57)], wood);
            stroke(&[(32, 46), (32, 28), (39, 20)], green, 3);
            polygon(
                &[(32, 32), (17, 32), (10, 24), (8, 16), (21, 17), (29, 23)],
                green,
            );
            polygon(
                &[(33, 26), (36, 16), (44, 10), (56, 9), (53, 20), (45, 26)],
                green,
            );
            stroke(&[(33, 31), (21, 24)], cream, 1);
            stroke(&[(35, 25), (46, 17)], cream, 1);
        }
        "Storage" => {
            polygon(&[(9, 22), (32, 10), (55, 22), (32, 35)], wood);
            polygon(&[(9, 24), (30, 36), (30, 56), (9, 44)], gold);
            polygon(&[(34, 36), (55, 24), (55, 44), (34, 56)], wood);
            stroke(&[(15, 26), (30, 34), (30, 50)], cream, 2);
            stroke(&[(49, 27), (49, 42)], cream, 2);
            stroke(&[(35, 40), (43, 36)], cream, 2);
        }
        "Inspect" => {
            polygon(&[(40, 37), (56, 53), (52, 58), (36, 42)], wood);
            stroke(
                &[
                    (14, 29),
                    (16, 20),
                    (23, 14),
                    (32, 12),
                    (41, 16),
                    (47, 24),
                    (48, 33),
                    (44, 41),
                    (37, 46),
                    (28, 47),
                    (20, 43),
                    (15, 37),
                    (14, 29),
                ],
                cream,
                4,
            );
            stroke(&[(22, 34), (25, 38), (31, 40)], gold, 2);
        }
        "Add" => {
            polygon(
                &[
                    (9, 27),
                    (26, 27),
                    (26, 9),
                    (38, 9),
                    (38, 27),
                    (55, 27),
                    (55, 38),
                    (38, 38),
                    (38, 55),
                    (26, 55),
                    (26, 38),
                    (9, 38),
                ],
                green,
            );
            stroke(&[(15, 31), (22, 31)], cream, 2);
        }
        "Subtract" => {
            polygon(&[(8, 25), (56, 25), (56, 39), (8, 39)], red);
            stroke(&[(15, 32), (24, 32)], cream, 2);
        }
        "Cancel" | "Delete" => {
            polygon(
                &[(18, 8), (46, 8), (53, 14), (51, 20), (13, 20), (11, 14)],
                red,
            );
            polygon(
                &[(16, 23), (48, 23), (45, 52), (40, 57), (23, 57), (19, 52)],
                red,
            );
            stroke(&[(25, 29), (26, 48)], cream, 2);
            stroke(&[(38, 29), (37, 48)], cream, 2);
            if key == "Cancel" {
                stroke(&[(18, 18), (46, 46)], cream, 3);
                stroke(&[(46, 18), (18, 46)], cream, 3);
            }
        }
        "Rectangle" => {
            polygon(&[(8, 12), (56, 12), (56, 52), (8, 52)], teal);
            stroke(
                &[(15, 18), (49, 18), (49, 46), (15, 46), (15, 18)],
                cream,
                2,
            );
        }
        "Freehand" => {
            stroke(
                &[
                    (7, 47),
                    (14, 38),
                    (20, 43),
                    (26, 23),
                    (32, 33),
                    (39, 16),
                    (45, 25),
                    (55, 13),
                ],
                gold,
                5,
            );
        }
        "Chop" => {
            stroke(&[(13, 53), (45, 19)], wood, 5);
            polygon(
                &[
                    (38, 11),
                    (50, 8),
                    (57, 17),
                    (55, 28),
                    (47, 35),
                    (40, 27),
                    (34, 22),
                ],
                gold,
            );
            stroke(&[(42, 16), (50, 13)], cream, 2);
        }
        "Harvest" => {
            stroke(&[(32, 57), (32, 15)], green, 4);
            stroke(&[(31, 33), (20, 24), (17, 16), (26, 20), (33, 29)], gold, 4);
            stroke(&[(33, 40), (44, 31), (49, 22), (39, 26), (32, 35)], gold, 4);
            stroke(&[(31, 24), (25, 14), (26, 8)], cream, 2);
            stroke(&[(34, 22), (40, 12), (39, 7)], cream, 2);
        }
        "Gather" => {
            polygon(&[(13, 36), (51, 36), (47, 54), (18, 54)], wood);
            stroke(&[(12, 37), (52, 37)], cream, 3);
            stroke(
                &[(20, 34), (24, 25), (31, 21), (39, 24), (45, 34)],
                green,
                4,
            );
            stroke(&[(10, 30), (7, 24)], cream, 2);
            stroke(&[(53, 30), (57, 23)], cream, 2);
        }
        "Haul" => {
            polygon(&[(10, 13), (47, 13), (47, 39), (10, 39)], wood);
            stroke(&[(7, 10), (7, 43), (49, 43), (49, 12)], cream, 3);
            stroke(&[(49, 31), (57, 38)], gold, 4);
            polygon(&[(12, 44), (23, 44), (23, 55), (12, 55)], stone);
            polygon(&[(37, 44), (48, 44), (48, 55), (37, 55)], stone);
        }
        "People" => {
            polygon(
                &[
                    (24, 9),
                    (38, 9),
                    (43, 14),
                    (43, 28),
                    (37, 34),
                    (25, 34),
                    (19, 28),
                    (19, 14),
                ],
                gold,
            );
            polygon(
                &[
                    (10, 55),
                    (10, 47),
                    (16, 39),
                    (24, 36),
                    (39, 36),
                    (48, 41),
                    (54, 48),
                    (54, 55),
                ],
                teal,
            );
            stroke(&[(26, 17), (27, 18)], outline, 2);
            stroke(&[(35, 17), (36, 18)], outline, 2);
        }
        "Stairs" => {
            for i in 0..4 {
                let x = 8 + 12 * i;
                let y = 44 - 10 * i;
                polygon(&[(x, y), (x + 11, y), (x + 11, 54), (x, 54)], stone);
                stroke(&[(x, y), (x + 11, y)], cream, 2);
            }
        }
        "Tunnel" => {
            polygon(
                &[
                    (6, 52),
                    (6, 26),
                    (16, 12),
                    (32, 7),
                    (48, 12),
                    (58, 26),
                    (58, 52),
                    (44, 52),
                    (44, 28),
                    (38, 22),
                    (26, 22),
                    (20, 28),
                    (20, 52),
                ],
                stone,
            );
            stroke(
                &[(18, 52), (18, 25), (24, 19), (40, 19), (46, 25), (46, 52)],
                cream,
                2,
            );
            stroke(&[(9, 56), (55, 56)], wood, 3);
        }
        "Mine" => {
            polygon(
                &[
                    (9, 36),
                    (18, 16),
                    (34, 12),
                    (52, 22),
                    (55, 42),
                    (41, 54),
                    (20, 51),
                ],
                stone,
            );
            stroke(&[(20, 42), (34, 28), (44, 32)], cream, 2);
            stroke(&[(37, 34), (50, 47)], wood, 3);
        }
        "Deconstruct" => {
            polygon(&[(11, 14), (30, 14), (30, 49), (11, 49)], stone);
            stroke(&[(31, 19), (50, 38), (40, 49), (21, 30)], gold, 4);
            stroke(&[(38, 40), (48, 50)], red, 4);
        }
        "CutPlants" => {
            stroke(&[(12, 49), (50, 17)], wood, 4);
            stroke(&[(14, 30), (7, 20)], green, 4);
            stroke(&[(16, 34), (7, 37)], green, 4);
            stroke(&[(43, 26), (54, 17)], gold, 4);
            stroke(&[(40, 29), (52, 31)], gold, 4);
        }
        "Fish" => {
            polygon(&[(8, 20), (24, 31), (8, 44), (11, 32)], gold);
            polygon(&[(23, 29), (26, 14), (41, 24)], teal);
            polygon(
                &[
                    (18, 32),
                    (29, 22),
                    (42, 22),
                    (56, 31),
                    (52, 37),
                    (41, 43),
                    (29, 42),
                ],
                teal,
            );
            stroke(&[(25, 37), (36, 41), (46, 39)], cream, 2);
            stroke(&[(44, 29), (45, 29)], cream, 3);
            stroke(&[(9, 51), (19, 49), (31, 52), (43, 49), (54, 51)], teal, 2);
        }
        "Hunt" => {
            stroke(&[(17, 55), (47, 10)], gold, 2);
            stroke(&[(47, 10), (48, 32), (42, 46)], cream, 2);
            stroke(&[(10, 49), (53, 17)], wood, 3);
            stroke(&[(21, 40), (45, 22)], red, 2);
        }
        "Slaughter" => {
            stroke(&[(12, 51), (51, 14)], wood, 5);
            polygon(&[(41, 10), (54, 10), (57, 18), (50, 29), (42, 23)], red);
            stroke(&[(18, 18), (35, 35), (18, 35), (18, 18)], cream, 2);
        }
        "Tame" => {
            polygon(&[(12, 13), (24, 13), (24, 29), (12, 29)], teal);
            polygon(&[(24, 18), (34, 18), (34, 30), (24, 30)], teal);
            stroke(
                &[(18, 31), (18, 48), (29, 55), (40, 49), (48, 40)],
                cream,
                4,
            );
            stroke(&[(35, 18), (45, 11), (53, 17)], gold, 3);
        }
        "Allow" => {
            polygon(&[(13, 14), (51, 14), (51, 51), (13, 51)], green);
            stroke(&[(20, 33), (29, 42), (45, 22)], cream, 5);
        }
        "Forbid" => {
            polygon(
                &[
                    (32, 9),
                    (41, 11),
                    (50, 18),
                    (54, 27),
                    (54, 36),
                    (49, 46),
                    (42, 52),
                    (32, 55),
                    (22, 52),
                    (15, 46),
                    (10, 36),
                    (10, 27),
                    (15, 18),
                    (22, 11),
                    (32, 9),
                ],
                red,
            );
            stroke(&[(17, 47), (47, 17)], cream, 5);
        }
        "Claim" => {
            polygon(
                &[
                    (10, 30),
                    (32, 12),
                    (54, 30),
                    (48, 30),
                    (48, 51),
                    (16, 51),
                    (16, 30),
                ],
                gold,
            );
            stroke(&[(24, 35), (28, 39), (40, 26)], cream, 3);
        }
        "Smooth" => {
            stroke(&[(10, 43), (50, 43)], stone, 4);
            stroke(&[(17, 34), (42, 34)], cream, 4);
            stroke(&[(23, 25), (36, 25)], teal, 4);
            stroke(&[(29, 15), (30, 18)], gold, 4);
        }
        "PaintBuilding" => {
            polygon(
                &[
                    (10, 30),
                    (32, 11),
                    (54, 30),
                    (49, 30),
                    (49, 51),
                    (15, 51),
                    (15, 30),
                ],
                wood,
            );
            stroke(&[(19, 45), (42, 27)], cream, 3);
            polygon(&[(39, 12), (45, 8), (54, 17), (50, 23)], gold);
        }
        "PaintFloor" => {
            polygon(&[(9, 18), (31, 10), (55, 18), (33, 27)], gold);
            polygon(&[(9, 29), (31, 37), (31, 55), (9, 47)], wood);
            polygon(&[(34, 37), (55, 29), (55, 47), (34, 55)], teal);
            stroke(&[(16, 31), (28, 35)], cream, 2);
        }
        "RemovePaint" => {
            stroke(&[(13, 48), (45, 16)], wood, 5);
            polygon(&[(35, 11), (50, 11), (55, 17), (51, 25), (39, 25)], stone);
            stroke(&[(11, 52), (54, 9)], red, 4);
        }
        "Plan" => {
            polygon(&[(11, 16), (52, 16), (52, 49), (11, 49)], teal);
            stroke(&[(21, 27), (42, 27)], cream, 2);
            stroke(&[(21, 37), (38, 37)], cream, 2);
            stroke(&[(32, 11), (32, 54)], gold, 1);
        }
        "RemovePlan" => {
            polygon(&[(11, 16), (52, 16), (52, 49), (11, 49)], stone);
            stroke(&[(20, 25), (43, 40)], cream, 2);
            stroke(&[(43, 25), (20, 40)], red, 4);
        }
        "Handcraft" => {
            stroke(&[(11, 54), (45, 16)], gold, 5);
            polygon(&[(31, 11), (38, 5), (57, 23), (50, 31)], cream);
            stroke(&[(52, 53), (16, 16)], gold, 5);
            polygon(&[(7, 22), (22, 6), (31, 12), (14, 30)], gold);
            stroke(&[(10, 21), (22, 9)], cream, 2);
        }
        "Build" => {
            stroke(&[(12, 52), (48, 16)], wood, 6);
            polygon(
                &[(37, 9), (44, 6), (55, 17), (52, 24), (45, 26), (35, 16)],
                gold,
            );
            stroke(&[(15, 46), (22, 53)], cream, 2);
        }
        "Zones" => {
            polygon(&[(8, 13), (56, 13), (56, 52), (8, 52)], teal);
            stroke(&[(16, 20), (16, 45), (22, 45)], cream, 3);
            stroke(&[(32, 20), (32, 29), (41, 29), (41, 45)], cream, 3);
            stroke(&[(48, 20), (48, 45)], cream, 3);
        }
        "Tasks" => {
            for y in [15, 29, 43] {
                polygon(&[(8, y), (18, y), (18, y + 10), (8, y + 10)], green);
                stroke(&[(25, y + 5), (53, y + 5)], cream, 3);
            }
        }
        "Home" => {
            polygon(
                &[
                    (7, 31),
                    (32, 9),
                    (57, 31),
                    (50, 31),
                    (50, 54),
                    (14, 54),
                    (14, 31),
                ],
                gold,
            );
            polygon(&[(27, 38), (39, 38), (39, 54), (27, 54)], wood);
        }
        "Wood" => {
            polygon(&[(11, 20), (32, 10), (53, 20), (32, 31)], wood);
            polygon(&[(11, 24), (32, 35), (32, 55), (11, 44)], gold);
            polygon(&[(34, 35), (53, 24), (53, 44), (34, 55)], wood);
        }
        "Stone" => {
            polygon(
                &[
                    (10, 28),
                    (19, 16),
                    (41, 13),
                    (54, 27),
                    (49, 45),
                    (36, 53),
                    (17, 48),
                    (9, 39),
                ],
                stone,
            );
            stroke(&[(18, 28), (28, 22), (40, 24)], cream, 2);
        }
        "Food" => {
            polygon(
                &[
                    (31, 25),
                    (43, 18),
                    (51, 21),
                    (54, 31),
                    (49, 42),
                    (39, 47),
                    (29, 43),
                    (24, 34),
                    (25, 27),
                ],
                red,
            );
            stroke(&[(35, 24), (32, 17), (27, 16)], green, 3);
            stroke(&[(40, 18), (45, 12), (51, 14)], green, 3);
        }
        _ => {
            polygon(&[(14, 14), (50, 14), (50, 50), (14, 50)], teal);
        }
    }
    let data: Vec<u8> = px
        .into_iter()
        .flat_map(std::cell::Cell::into_inner)
        .collect();
    let mut image = Image::new(
        Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    );
    image.sampler = bevy::image::ImageSampler::linear();
    images.add(image)
}
