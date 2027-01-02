//! Les petits gestes répétés de la carte.

pub(super) fn texture(
    dev: &wgpu::Device,
    l: u32,
    h: u32,
    f: wgpu::TextureFormat,
    n: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    dev.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: l.max(1),
            height: h.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: n,
        dimension: wgpu::TextureDimension::D2,
        format: f,
        usage,
        view_formats: &[],
    })
}
pub(super) const CIBLE: wgpu::TextureUsages =
    wgpu::TextureUsages::RENDER_ATTACHMENT.union(wgpu::TextureUsages::TEXTURE_BINDING);

pub(super) fn lie(n: u32, r: wgpu::BindingResource<'_>) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding: n,
        resource: r,
    }
}

pub(super) fn passe<'a>(
    e: &'a mut wgpu::CommandEncoder,
    coul: Option<(&wgpu::TextureView, Option<&wgpu::TextureView>)>,
    prof: Option<(&wgpu::TextureView, bool)>,
) -> wgpu::RenderPass<'a> {
    let c = [
        coul.map(|(view, resolve_target)| wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: if resolve_target.is_some() {
                    wgpu::StoreOp::Discard
                } else {
                    wgpu::StoreOp::Store
                },
            },
        }),
    ];
    e.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: if coul.is_some() { &c } else { &[] },
        depth_stencil_attachment: prof.map(|(view, garde)| {
            wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.),
                    store: if garde {
                        wgpu::StoreOp::Store
                    } else {
                        wgpu::StoreOp::Discard
                    },
                }),
                stencil_ops: None,
            }
        }),
        ..Default::default()
    })
}
/// Dessine en plus de ce qui y est déjà ; `vide` commence à neuf.
pub(super) fn passe_sur<'a>(
    e: &'a mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    prof: Option<&wgpu::TextureView>,
    vide: bool,
) -> wgpu::RenderPass<'a> {
    e.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: if vide {
                    wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)
                } else {
                    wgpu::LoadOp::Load
                },
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: prof.map(|view| wgpu::RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Discard,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    })
}
pub(super) fn plein(
    e: &mut wgpu::CommandEncoder,
    p: &wgpu::RenderPipeline,
    g: &wgpu::BindGroup,
    vers: &wgpu::TextureView,
) {
    let mut q = passe(e, Some((vers, None)), None);
    q.set_pipeline(p);
    q.set_bind_group(0, g, &[]);
    q.draw(0..3, 0..1);
}
pub(super) fn gris(k: f64) -> wgpu::Color {
    wgpu::Color {
        r: k,
        g: k,
        b: k,
        a: k,
    }
}
/// Dit aux programmes d'une scène quel éclairage ils préparent.
pub(super) fn eclairage(studio: bool) -> wgpu::PipelineCompilationOptions<'static> {
    wgpu::PipelineCompilationOptions {
        constants: if studio {
            &[("STUDIO", 1.)]
        } else {
            &[("STUDIO", 0.)]
        },
        ..Default::default()
    }
}
