//! La carte graphique ouverte, et ce qu'elle garde d'une scène à l'autre : mailles, images, programmes.
use super::*;

/// Le compilateur récent de Microsoft (dxcompiler.dll) : à côté du programme, celui du kit Windows, celui d'Edge, que tout Windows 11 a, ou celui de Chrome.
/// Il prépare une scène quatre à six fois plus vite que l'ancien, qui reste là quand il manque. `MDE_3D_DXC` en donne un autre ; vide, aucun n'est pris.
fn compilateur_recent() -> Option<String> {
    const DLL: &str = "dxcompiler.dll";
    if !cfg!(windows) {
        return None;
    }
    if let Ok(f) = std::env::var("MDE_3D_DXC") {
        return Some(f).filter(|f| Path::new(f).is_file());
    }
    let voisin = std::env::current_exe().ok()?.with_file_name(DLL);
    // Un dossier par version : la plus récente.
    let dans = |dossier: &str, suite: &str| {
        let versions = std::fs::read_dir(dossier).ok()?.flatten();
        versions
            .map(|d| d.path().join(suite).join(DLL))
            .filter(|f| f.is_file())
            .max()
    };
    Some(voisin)
        .filter(|f| f.is_file())
        .or_else(|| dans(r"C:\Program Files (x86)\Windows Kits\10\bin", "x64"))
        .or_else(|| {
            dans(
                r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application",
                "",
            )
        })
        .or_else(|| dans(r"C:\Program Files\Google\Chrome\Application", ""))
        .map(|f| f.to_string_lossy().into_owned())
}

impl Carte {
    /// La meilleure carte de la machine, ou le calcul par le processeur quand il n'y en a pas.
    pub fn ouvre() -> Result<Carte, String> {
        let mut d = wgpu::InstanceDescriptor::new_without_display_handle();
        // Sous Windows, certains pilotes Vulkan d'Intel arrêtent le programme : Direct3D 12 est toujours là.
        d.backends = wgpu::Backends::from_env().unwrap_or(if cfg!(windows) {
            wgpu::Backends::DX12
        } else {
            wgpu::Backends::PRIMARY
        });
        if let Some(dxc_path) = compilateur_recent() {
            d.backend_options.dx12.shader_compiler = wgpu::Dx12Compiler::DynamicDxc { dxc_path };
        }
        let inst = wgpu::Instance::new(d);
        let demande = |repli| {
            pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: repli,
                ..Default::default()
            }))
        };
        let a = if std::env::var("MDE_3D_SANS_CARTE").is_ok() {
            demande(true)
        } else {
            demande(false).or_else(|_| demande(true))
        }
        .map_err(|e| format!("aucune carte graphique utilisable, même simulée : {e}"))?;
        let info = a.get_info();
        let niveau = match std::env::var("MDE_3D_NIVEAU").as_deref() {
            Ok("leger") => LEGER,
            Ok("normal") => NORMAL,
            Ok("large") => LARGE,
            _ => match info.device_type {
                wgpu::DeviceType::DiscreteGpu => LARGE,
                wgpu::DeviceType::IntegratedGpu | wgpu::DeviceType::VirtualGpu => NORMAL,
                _ => LEGER,
            },
        };
        let fin = a.features() & wgpu::Features::RG11B10UFLOAT_RENDERABLE;
        let heures =
            wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
        let heures = if std::env::var("MDE_3D_CHRONO").is_ok() && a.features().contains(heures) {
            heures
        } else {
            wgpu::Features::empty()
        };
        let (dev, queue) = pollster::block_on(a.request_device(&wgpu::DeviceDescriptor {
            required_features: fin | heures,
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(a.limits()),
            ..Default::default()
        }))
        .map_err(|e| format!("carte graphique : {e}"))?;
        dev.on_uncaptured_error(std::sync::Arc::new(|e| {
            eprintln!("carte graphique : {e}");
            std::process::exit(3);
        }));
        let hdr = if fin.is_empty() {
            wgpu::TextureFormat::Rgba16Float
        } else {
            wgpu::TextureFormat::Rg11b10Ufloat
        };
        let chrono = (!heures.is_empty()).then(|| {
            dev.create_query_set(&wgpu::QuerySetDescriptor {
                label: None,
                ty: wgpu::QueryType::Timestamp,
                count: 128,
            })
        });
        Ok(Carte {
            nom: format!("{} ({:?})", info.name, info.backend),
            niveau,
            dev,
            queue,
            hdr,
            noyaux: HashMap::new(),
            noyau: None,
            studio: false,
            mailles: HashMap::new(),
            nuees: HashMap::new(),
            chrono,
        })
    }

    pub(super) fn maille(
        &mut self,
        cle: &str,
        fait: impl FnOnce() -> Maille,
    ) -> std::rc::Rc<MailleGpu> {
        if let Some(m) = self.mailles.get(cle) {
            return m.clone();
        }
        let m = fait();
        let (a, b) = m.bornes();
        let tampon = |c: &[u8], u| {
            self.dev
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: None,
                    contents: c,
                    usage: u,
                })
        };
        let g = std::rc::Rc::new(MailleGpu {
            s: tampon(bytemuck::cast_slice(&m.s), wgpu::BufferUsages::VERTEX),
            i: tampon(bytemuck::cast_slice(&m.i), wgpu::BufferUsages::INDEX),
            n: m.i.len() as u32,
            centre: (a + b) / 2.,
            rayon: (b - a).length() / 2.,
            haut: b - vec3(0., a.y.max(0.), 0.) - vec3(a.x, 0., a.z),
        });
        self.mailles.insert(cle.into(), g.clone());
        g
    }

    pub(super) fn image(&self, i: &Image) -> wgpu::BindGroup {
        let niveaux = 32 - i.l.max(i.h).leading_zeros();
        let t = self.dev.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: i.l,
                height: i.h,
                depth_or_array_layers: 1,
            },
            mip_level_count: niveaux,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: PHOTO,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        // Chaque niveau est la moitié du précédent : une image loin de la caméra ne scintille pas.
        let mut p = image::RgbaImage::from_raw(i.l, i.h, i.rgba.clone()).expect("taille connue");
        for n in 0..niveaux {
            if n > 0 {
                p = image::imageops::resize(
                    &p,
                    (i.l >> n).max(1),
                    (i.h >> n).max(1),
                    image::imageops::FilterType::Triangle,
                );
            }
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &t,
                    mip_level: n,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &p,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(p.width() * 4),
                    rows_per_image: None,
                },
                wgpu::Extent3d {
                    width: p.width(),
                    height: p.height(),
                    depth_or_array_layers: 1,
                },
            );
        }
        self.groupe_image(&t.create_view(&Default::default()))
    }
    pub(super) fn groupe_image(&self, v: &wgpu::TextureView) -> wgpu::BindGroup {
        self.dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.noyau().g1,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(v),
            }],
        })
    }
}

impl Carte {
    /// Des milliers de lumières qui s'ajoutent demandent des couleurs fines : l'image compacte arrondit le bleu, et le blanc verdit.
    pub(super) fn prepare(&mut self, fine: bool, studio: bool) {
        let compacte = self
            .dev
            .features()
            .contains(wgpu::Features::RG11B10UFLOAT_RENDERABLE);
        let veut = if fine || !compacte {
            wgpu::TextureFormat::Rgba16Float
        } else {
            wgpu::TextureFormat::Rg11b10Ufloat
        };
        self.hdr = veut;
        self.studio = studio;
        let (dev, queue, niveau) = (&self.dev, &self.queue, self.niveau);
        let noyau = self
            .noyaux
            .entry((veut, studio))
            .or_insert_with(|| std::rc::Rc::new(Noyau::fait(dev, queue, veut, niveau, studio)));
        self.noyau = Some(noyau.clone());
    }
    pub(super) fn noyau(&self) -> &Noyau {
        self.noyau
            .as_ref()
            .expect("préparé à l'ouverture d'une scène")
    }

    /// Le programme d'une nuée : préparé une fois, retrouvé ensuite.
    pub(super) fn programme_nuee(&mut self, n: &Nuee, place: Place) -> ProgrammeNuee {
        let texte = n.programme();
        let cle = format!(
            "{} {place:?} {} {:?} {}\n{texte}",
            n.genre(),
            n.plein(),
            self.hdr,
            self.studio
        );
        if let Some(p) = self.nuees.get(&cle) {
            return p.clone();
        }
        let module = self.dev.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("nuee"),
            source: wgpu::ShaderSource::Wgsl(texte.into()),
        });
        let points = n.genre() == "points";
        let calcul = points.then(|| {
            std::rc::Rc::new(
                self.dev
                    .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                        label: Some("csPoint"),
                        layout: Some(&self.noyau().cc),
                        module: &module,
                        entry_point: Some("csPoint"),
                        compilation_options: eclairage(self.studio),
                        cache: None,
                    }),
            )
        });
        let (vs, fs) = match n.genre() {
            "points" => ("vsPoint", "fsPoint"),
            "traits" => ("vsTrait", "fsTrait"),
            "plaque" => ("vsPlaque", "fsPlaque"),
            _ => ("vsVoile", "fsVoile"),
        };
        let p = self
            .dev
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fs),
                layout: Some(if points {
                    &self.noyau().cp
                } else {
                    &self.noyau().cn
                }),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(vs),
                    compilation_options: eclairage(self.studio),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: (place != Place::Seule).then(|| wgpu::DepthStencilState {
                    format: PROF,
                    depth_write_enabled: Some(n.plein()),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: if place == Place::Melee {
                        self.niveau.lissage
                    } else {
                        1
                    },
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fs),
                    compilation_options: eclairage(self.studio),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: self.hdr,
                        blend: Some(wgpu::BlendState {
                            color: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::One,
                                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                                operation: wgpu::BlendOperation::Add,
                            },
                            alpha: wgpu::BlendComponent::OVER,
                        }),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });
        let p = ProgrammeNuee {
            dessin: std::rc::Rc::new(p),
            calcul,
        };
        self.nuees.insert(cle, p.clone());
        p
    }
}
