//! The look shared by the windows of Motion Studio: colours, letters, icons, movement, and the glass folder.

pub mod essai;
pub mod mouvement;
pub mod presets;
pub mod style;
pub mod verre;

pub use presets::{
    builtin_video_styles, find_video_style, sanitize_video_style, CutTransition, FontChoice,
    HighlightStyle, MomentKind, StyleColors, StyleImageGrade, StyleSounds, TextMode, TextPosition,
    VideoStylePreset, DEFAULT_VIDEO_STYLE_ID,
};

/// How every window asks for the graphics card.
pub fn reglages(vues: eframe::egui::ViewportBuilder) -> eframe::NativeOptions {
    let mut options = eframe::NativeOptions {
        viewport: vues,
        ..Default::default()
    };
    // As in the 3D engine: Vulkan stops the program at once on the graphics driver of small Intel PCs (seen on an HD 620).
    if let (true, eframe::egui_wgpu::WgpuSetup::CreateNew(neuf)) =
        (cfg!(windows), &mut options.wgpu_options.wgpu_setup)
    {
        neuf.instance_descriptor.backends = eframe::wgpu::Backends::from_env()
            .unwrap_or(eframe::wgpu::Backends::GL | eframe::wgpu::Backends::DX12);
        // OpenGL first: the same window takes less memory with it than with DirectX 12, which stays for a card without it.
        neuf.native_adapter_selector = Some(std::sync::Arc::new(|cartes, surface| {
            let va = |c: &&eframe::wgpu::Adapter| surface.is_none_or(|s| c.is_surface_supported(s));
            let ordre =
                |c: &&eframe::wgpu::Adapter| c.get_info().backend != eframe::wgpu::Backend::Gl;
            cartes
                .iter()
                .filter(va)
                .min_by_key(ordre)
                .cloned()
                .ok_or_else(|| "Aucune carte graphique ne peut ouvrir la fenêtre.".into())
        }));
        let usuel = neuf.device_descriptor.clone();
        // Blocks as large as those of a game would be kept for a few pictures.
        neuf.device_descriptor = std::sync::Arc::new(move |carte| eframe::wgpu::DeviceDescriptor {
            memory_hints: eframe::wgpu::MemoryHints::MemoryUsage,
            ..usuel(carte)
        });
    }
    options
}
