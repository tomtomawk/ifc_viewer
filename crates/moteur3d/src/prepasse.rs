//! Pré-passe de profondeur de la vue : les triangles opaques sans découpe écrivent leur
//! profondeur seule, puis le ciel, l'herbe et les faces ne calculent la lumière (ombres
//! en cascade, occultation, apparences) que des fragments vus. Même `vs_main` que les
//! faces (position `@invariant`), comparaison ≥ : les faces vues passent à profondeur
//! égale.

use crate::profondeur::COMPARAISON_INVERSEE;
use eframe::wgpu;

pub fn pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    module: &wgpu::ShaderModule,
    tampons: &[Option<wgpu::VertexBufferLayout>],
    profondeur: wgpu::TextureFormat,
    couleur: wgpu::TextureFormat,
    echantillons: u32,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("pré-passe de profondeur"),
        layout: Some(layout),
        vertex: wgpu::VertexState { module, entry_point: Some("vs_main"), compilation_options: Default::default(), buffers: tampons },
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: profondeur,
            depth_write_enabled: Some(true),
            depth_compare: Some(COMPARAISON_INVERSEE),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState { count: echantillons, ..Default::default() },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some("fs_prepasse"),
            compilation_options: Default::default(),
            // couleur de la passe non touchée
            targets: &[Some(wgpu::ColorTargetState { format: couleur, blend: None, write_mask: wgpu::ColorWrites::empty() })],
        }),
        multiview_mask: None,
        cache: None,
    })
}
