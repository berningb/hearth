//! GPU materials and their Bevy registrations. Gameplay owns the update systems.
use bevy::{
    asset::{load_internal_asset, weak_handle},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderRef, ShaderType},
};

const WATER_SHADER: Handle<Shader> = weak_handle!("cc6539e3-1dee-4fba-bd28-314e97087d58");
#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
pub struct Ripples {
    #[uniform(100)]
    pub depth: f32,
    #[uniform(101)]
    pub wakes: [Vec4; 4],
    #[uniform(102)]
    pub float_wave: Vec4,
    #[uniform(103)]
    pub travel: Vec2,
}
impl MaterialExtension for Ripples {
    fn fragment_shader() -> ShaderRef {
        WATER_SHADER.into()
    }
}
const BED_SHADER: Handle<Shader> = weak_handle!("03d2df5f-4ab6-4c01-9ff5-0768a6e69db7");
#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
pub struct Sediment {
    #[texture(100)]
    #[sampler(101)]
    pub gravel: Handle<Image>,
    #[uniform(102)]
    pub depth: f32,
}
impl MaterialExtension for Sediment {
    fn fragment_shader() -> ShaderRef {
        BED_SHADER.into()
    }
}
pub type Bed = ExtendedMaterial<StandardMaterial, Sediment>;
pub type Lake = ExtendedMaterial<StandardMaterial, Ripples>;

pub fn install_water(app: &mut App) {
    load_internal_asset!(app, WATER_SHADER, "../shaders/town_water.wgsl", Shader::from_wgsl);
    load_internal_asset!(app, BED_SHADER, "../shaders/town_bed.wgsl", Shader::from_wgsl);
    app.add_plugins(MaterialPlugin::<Bed>::default());
    app.add_plugins(MaterialPlugin::<Lake>::default());
}

const SHADER: Handle<Shader> = weak_handle!("5ba1deef-19ec-4c58-aba9-947f951905dc");
#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
pub struct Pattern {
    #[texture(100)]
    #[sampler(101)]
    pub texture: Handle<Image>,
    #[uniform(102)]
    pub scale: Vec4,
    #[texture(103)]
    pub roof_colors: Option<Handle<Image>>,
    #[uniform(104)]
    pub roof_frame: Vec4,
}
pub fn luminous(texture: Handle<Image>, kind: u8) -> Finish {
    let scale = match kind {
        0 => vec4(1., 0.22, 0.035, -1.20),
        1 => vec4(1., 0.61, 0.13, -1.),
        _ => vec4(1., 0.78, 0.33, -1.),
    };
    Finish {
        base: default(),
        extension: Pattern {
            texture,
            scale,
            roof_colors: None,
            roof_frame: Vec4::ZERO,
        },
    }
}
pub type Finish = ExtendedMaterial<StandardMaterial, Pattern>;
impl MaterialExtension for Pattern {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

pub fn load_finish(app: &mut App) {
    load_internal_asset!(app, SHADER, "../shaders/town_finish.wgsl", Shader::from_wgsl);
}
pub fn install_finish(app: &mut App) {
    app.add_plugins(MaterialPlugin::<Finish>::default());
}

const CLOTH: Handle<Shader> = weak_handle!("379ad074-5915-4c68-b77e-98c272ab48f1");
pub type Surface = ExtendedMaterial<StandardMaterial, Linen>;

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug, Default)]
pub struct Linen {
    #[uniform(100)]
    pub band: Vec4,
}

impl MaterialExtension for Linen {
    fn fragment_shader() -> ShaderRef {
        CLOTH.into()
    }
}

pub fn install_cloth(app: &mut App) {
    load_internal_asset!(app, CLOTH, "../shaders/linen.wgsl", Shader::from_wgsl);
    app.add_plugins(MaterialPlugin::<Surface>::default());
}

pub const BASE_SIGHT: f32 = 48.;
const MASK: Handle<Shader> = weak_handle!("96384a8b-1623-4a78-84fc-245ff158e421");
#[derive(Clone, Debug, Reflect, ShaderType)]
pub struct Sight {
    pub pose: Vec4,
    pub rays: [Vec4; 128],
    pub arena: u32,
    pub start: IVec2,
    pub explored: [UVec4; 96],
}
impl Default for Sight {
    fn default() -> Self {
        Self {
            pose: Vec4::ZERO,
            rays: [Vec4::splat(BASE_SIGHT); 128],
            arena: 0,
            start: IVec2::ZERO,
            explored: [UVec4::ZERO; 96],
        }
    }
}
impl Sight {
    pub fn range(&self, a: f32) -> f32 {
        let i = (a * (512. / std::f32::consts::TAU)).round() as i32 & 511;
        self.rays[i as usize / 4][i as usize % 4]
    }
}
#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
pub struct Veil {
    #[uniform(0)]
    pub sight: Sight,
    #[texture(1)]
    pub settlement: Option<Handle<Image>>,
}
impl Material for Veil {
    fn fragment_shader() -> ShaderRef {
        MASK.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}
pub fn install_vision(app: &mut App) {
    load_internal_asset!(app, MASK, "../shaders/sight.wgsl", Shader::from_wgsl);
    app.add_plugins(MaterialPlugin::<Veil>::default());
}
