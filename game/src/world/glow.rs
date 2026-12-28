use bevy::{
    asset::{load_internal_asset, weak_handle},
    core_pipeline::{
        core_3d::graph::{Core3d, Node3d},
        fullscreen_vertex_shader::fullscreen_shader_vertex_state,
    },
    ecs::query::QueryItem,
    prelude::*,
    render::{
        RenderApp,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_graph::{
            NodeRunError, RenderGraphApp, RenderGraphContext, RenderLabel, ViewNode, ViewNodeRunner,
        },
        render_resource::{
            binding_types::{sampler, texture_2d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice, RenderQueue},
        view::{ExtractedView, ViewTarget},
    },
};
use std::sync::Mutex;
const SHADER: Handle<Shader> = weak_handle!("aca57160-a97f-4a96-bad2-913a33b30c5f");

#[derive(Component, Clone, ExtractComponent)]
pub struct Halo;
#[derive(Debug, Hash, PartialEq, Eq, Clone, RenderLabel)]
struct GlowPass;
pub struct GlowPlugin;
impl Plugin for GlowPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(app, SHADER, "../visuals/shaders/town_glow.wgsl", Shader::from_wgsl);
        app.add_plugins(ExtractComponentPlugin::<Halo>::default());
        app.sub_app_mut(RenderApp)
            .add_render_graph_node::<ViewNodeRunner<GlowNode>>(Core3d, GlowPass)
            .add_render_graph_edges(
                Core3d,
                (
                    Node3d::Tonemapping,
                    GlowPass,
                    Node3d::EndMainPassPostProcessing,
                ),
            );
    }
    fn finish(&self, app: &mut App) {
        app.sub_app_mut(RenderApp).init_resource::<Pipelines>();
    }
}
#[derive(Resource)]
struct Pipelines {
    input: BindGroupLayout,
    mask: BindGroupLayout,
    linear: Sampler,
    extract: CachedRenderPipelineId,
    reduce: CachedRenderPipelineId,
    combine: CachedRenderPipelineId,
}
impl FromWorld for Pipelines {
    fn from_world(world: &mut World) -> Self {
        let device = world.resource::<RenderDevice>();
        let tex = || texture_2d(TextureSampleType::Float { filterable: true });
        let input = device.create_bind_group_layout(
            "Hearth glow source",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (tex(), sampler(SamplerBindingType::Filtering)),
            ),
        );
        let mask = device.create_bind_group_layout(
            "Hearth veil",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (tex(), uniform_buffer::<Vec4>(false)),
            ),
        );
        let linear = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            ..default()
        });
        let cache = world.resource::<PipelineCache>();
        let pipe = |entry: &'static str, final_pass: bool| {
            cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some(entry.into()),
                layout: if final_pass {
                    vec![input.clone(), mask.clone()]
                } else {
                    vec![input.clone()]
                },
                vertex: fullscreen_shader_vertex_state(),
                fragment: Some(FragmentState {
                    shader: SHADER,
                    shader_defs: vec![],
                    entry_point: entry.into(),
                    targets: vec![Some(ColorTargetState {
                        format: if final_pass {
                            TextureFormat::bevy_default()
                        } else {
                            TextureFormat::Rgba8Unorm
                        },
                        blend: None,
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                primitive: default(),
                depth_stencil: None,
                multisample: default(),
                push_constant_ranges: vec![],
                zero_initialize_workgroup_memory: false,
            })
        };
        Self {
            extract: pipe("extract", false),
            reduce: pipe("reduce", false),
            combine: pipe("combine", true),
            input,
            mask,
            linear,
        }
    }
}
struct Pyramid {
    size: UVec2,
    levels: Vec<TextureView>,
    whole: TextureView,
    radius: UniformBuffer<Vec4>,
}
impl Pyramid {
    fn new(d: &RenderDevice, size: UVec2) -> Self {
        let half = (size + UVec2::ONE) / 2;
        let count = (1 + half.max_element().ilog2()).min(8);
        let texture = d.create_texture(&TextureDescriptor {
            label: Some("Hearth luminous pixels"),
            size: Extent3d {
                width: half.x,
                height: half.y,
                depth_or_array_layers: 1,
            },
            mip_level_count: count,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let levels = (0..count)
            .map(|i| {
                texture.create_view(&TextureViewDescriptor {
                    base_mip_level: i,
                    mip_level_count: Some(1),
                    ..default()
                })
            })
            .collect();
        Self {
            size,
            levels,
            whole: texture.create_view(&default()),
            radius: default(),
        }
    }
}
#[derive(Default)]
struct GlowNode(Mutex<Option<Pyramid>>);
impl ViewNode for GlowNode {
    type ViewQuery = (&'static ViewTarget, &'static ExtractedView, &'static Halo);
    fn run(
        &self,
        _: &mut RenderGraphContext,
        ctx: &mut RenderContext,
        (target, view, _): QueryItem<Self::ViewQuery>,
        world: &World,
    ) -> Result<(), NodeRunError> {
        let p = world.resource::<Pipelines>();
        let cache = world.resource::<PipelineCache>();
        let (Some(extract), Some(reduce), Some(combine)) = (
            cache.get_render_pipeline(p.extract),
            cache.get_render_pipeline(p.reduce),
            cache.get_render_pipeline(p.combine),
        ) else {
            return Ok(());
        };
        let size = target.main_texture().size();
        let size = uvec2(size.width, size.height);
        let mut storage = self.0.lock().unwrap();
        let device = world.resource::<RenderDevice>();
        if storage.as_ref().is_none_or(|m| m.size != size) {
            *storage = Some(Pyramid::new(device, size));
        }
        let m = storage.as_mut().unwrap();
        let radius = (size.y as f32 * view.clip_from_view.y_axis.y.abs() * 0.32).clamp(4., 74.);
        m.radius.set(Vec4::splat(radius));
        m.radius
            .write_buffer(device, world.resource::<RenderQueue>());
        let output = target.post_process_write();
        let veil = device.create_bind_group(
            "veil",
            &p.mask,
            &BindGroupEntries::sequential((&m.whole, m.radius.binding().unwrap())),
        );
        let mut draw =
            |src: &TextureView, dst: &TextureView, pipeline: &RenderPipeline, final_pass: bool| {
                let input = device.create_bind_group(
                    "glow source",
                    &p.input,
                    &BindGroupEntries::sequential((src, &p.linear)),
                );
                let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
                    label: Some("Hearth glow"),
                    color_attachments: &[Some(RenderPassColorAttachment {
                        view: dst,
                        resolve_target: None,
                        ops: Operations::default(),
                    })],
                    ..default()
                });
                pass.set_render_pipeline(pipeline);
                pass.set_bind_group(0, &input, &[]);
                if final_pass {
                    pass.set_bind_group(1, &veil, &[]);
                }
                pass.draw(0..3, 0..1);
            };
        draw(output.source, &m.levels[0], extract, false);
        for level in m.levels.windows(2) {
            draw(&level[0], &level[1], reduce, false);
        }
        draw(output.source, output.destination, combine, true);
        Ok(())
    }
}
