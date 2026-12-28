//! Hearth status tiles, drawn at 2x in the settlement HUD.
use bevy::{
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
const N: usize = 22;
const INK: u32 = 0x273e37;
const PAPER: u32 = 0xfffef8;
// A fill, highlight, shadow and ink. The shared outline is added after layout.
const GLYPHS: [&[&str]; 11] = [
    // Loaf
    &[
        "...aaaaaa",
        "..ahhaahhaa",
        ".ahhsahhsaaa",
        "ahhsahhsaaaa",
        "ahasahasaaas",
        "aaaaaaasaass",
        "saaaaaaaasss",
        ".ssaaaaasss",
        "..ssssssss",
    ],
    // Water
    &[
        ".....aa",
        ".....aa",
        "....ahaa",
        "...ahhaaa",
        "..ahhaaaaa",
        ".ahhaaaaaas",
        "ahhaaaaaaaas",
        "ahaaaaaaaass",
        "aaaaaaaaasss",
        ".aaaaaassss",
        "..ssssssss",
    ],
    // Moon
    &[
        "....aaa",
        "..aaha...h",
        ".aaha...hhh",
        ".aha.....h",
        "aaha",
        "aaaa",
        "aaaaa",
        "saaaaa....aa",
        ".saaaaaaaaa",
        ".ssaaaaaas",
        "..sssssss",
    ],
    // Chamber-pot
    &[
        "aaaaaaaaaa",
        "shhhhhhhhs",
        "..ssssss.aa",
        ".ahaaaaasa.a",
        "ahaaaaaaas.a",
        "ahaaaaaaassa",
        "aaaaaaaass",
        "saaaaaasss",
        ".ssssssss",
        "..aaaaaa",
    ],
    // Armchair
    &[
        "...aaaaaa",
        "..ahhaaaaa",
        "..ahaaaaas",
        "..aaaaaaas",
        "a.aaassaas.a",
        "aaaaaaaaaaaa",
        "sshhhhhhhhss",
        ".saaaaaaas.",
        ".sssssssss.",
        ".ss.....ss.",
    ],
    // Die
    &[
        ".aaaaaaaaaa",
        "ahhhhhhaaaas",
        "ahkkaaaaaaas",
        "ahkkaaaaaaas",
        "ahaaaaaaaass",
        "ahaaakkaaass",
        "ahaaakkaaass",
        "ahaaaaaaaass",
        "ahaaaaaakkss",
        "aaaaaaaakkss",
        ".ssssssssss",
    ],
    // Conversation
    &[
        ".aaaaaaa",
        "ahhhhhhaa",
        "aaaaaaaaa",
        "akakakaaa",
        "aaaaaaaaa",
        ".aasssssshh",
        ".as.hhhhhhhh",
        "....hkhkhkhh",
        "....hhhhhhhh",
        ".....sssshhs",
        "..........h",
    ],
    // Soap
    &[
        "..hh....aa",
        "..ha...aha",
        "........aa",
        ".....h",
        "..aaaaaaa",
        ".ahhhhhhhaa",
        "ahhhhhhaaaas",
        "aaaaaaaaaass",
        "saaaaaaassss",
        ".ssssssssss",
    ],
    // Energy
    &[
        ".....aaaaaa",
        "....ahhaaa",
        "...ahhaaa",
        "..ahhaaa",
        ".ahhaaaaaaa",
        "aaaaaaaass",
        "ssssaaass",
        "...aaass",
        "..aaass",
        "..aas",
        ".as",
    ],
    // Health
    &[
        ".aaaa..aaaa",
        "ahhaaaaaaaas",
        "ahaaahhaaaas",
        "aaaaahhaaaas",
        "aaahhhhhhaas",
        ".aaaahhaaas",
        "..aaahhaas",
        "...aaaaas",
        "....aaas",
        ".....ss",
    ],
    // Blood
    &[
        ".....aa",
        "....aaa",
        "....ahaa",
        "...ahaaa",
        "..ahhaaaa",
        "..ahaaaaaa",
        ".ahaaaaaaas",
        ".ahaaaaaaas",
        ".aaaaaaaass",
        "..aaaaasss",
        "...ssssss",
    ],
];

fn tile(k: usize, stage: usize) -> [u32; N * N] {
    let mut pixels = [0; N * N];
    let (fill, shade) = [
        (0xe9a545, 0xa2592d),
        (0x61bfd1, 0x31758c),
        (0xf6c661, 0xc47d36),
        (0x9cbfb9, 0x557e79),
        (0xdb7952, 0x984539),
        (0xf7d28c, 0xb47d4b),
        (0x6eb79c, 0x39725b),
        (0x95dcd5, 0x4a999c),
        (0xf5bb45, 0xcd6a29),
        (0xe46754, 0xab3935),
        (0xc6443b, 0x882e39),
    ][k];
    for y in 0..N {
        for x in 0..N {
            let d = x.min(N - 1 - x).min(y.min(N - 1 - y));
            let corner = x.min(N - 1 - x) + y.min(N - 1 - y);
            pixels[y * N + x] = match (d, corner) {
                (_, 0..=2) => 0,
                (0, _) | (_, 3) => INK,
                (_, _) if y >= 20 => 0xbac5ae,
                (_, _) if y >= 16 => 0xe5e6d7,
                _ => PAPER,
            };
        }
    }
    let glyph = GLYPHS[k];
    let left = (N - glyph.iter().map(|row| row.len()).max().unwrap()) / 2;
    let top = (17 - glyph.len()) / 2;
    for (y, row) in glyph.iter().enumerate() {
        for (x, pixel) in row.bytes().enumerate() {
            let i = (top + y) * N + left + x;
            let color = match pixel {
                b'a' => fill,
                b'h' => 0xfff9da,
                b's' => shade,
                b'k' => INK,
                _ => continue,
            };
            for j in [i - 1, i + 1, i - N, i + N] {
                if pixels[j] == PAPER {
                    pixels[j] = INK;
                }
            }
            pixels[i] = color;
        }
    }
    if stage == 5 {
        for y in 0..N {
            for x in 0..N {
                let pixel = &mut pixels[y * N + x];
                if x == 0 || x == N - 1 || y == 0 || y >= 16 || *pixel == PAPER {
                    *pixel = 0;
                }
            }
        }
        return pixels;
    }
    if stage == 4 {
        return pixels;
    }
    let accent = [0x36705b, 0xb47423, 0xc05529, 0xac3035][stage];
    for j in 0..4 {
        for y in 17..19 {
            let i = y * N + 3 + j * 4;
            pixels[i..i + 3].fill(if j <= stage { accent } else { 0xbac5ae });
        }
    }
    pixels
}

pub fn symbol(k: usize) -> Image {
    icon(k, 5)
}
pub fn icon(k: usize, stage: usize) -> Image {
    let data = tile(k, stage)
        .into_iter()
        .flat_map(|c| {
            [
                (c >> 16) as u8,
                (c >> 8) as u8,
                c as u8,
                if c == 0 { 0 } else { 255 },
            ]
        })
        .collect();
    let mut img = Image::new(
        Extent3d {
            width: N as u32,
            height: N as u32,
            ..default()
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    );
    img.sampler = bevy::image::ImageSampler::nearest();
    img
}
