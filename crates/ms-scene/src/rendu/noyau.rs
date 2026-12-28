//! Les programmes de la carte, préparés une fois pour toutes les scènes.
use super::*;

impl Noyau {
    pub(super) fn fait(
        dev: &wgpu::Device,
        queue: &wgpu::Queue,
        hdr: wgpu::TextureFormat,
        niveau: Niveau,
        studio: bool,
    ) -> Noyau {
        use wgpu::ShaderStages as E;
        let tex = |b, dim, sorte| wgpu::BindGroupLayoutEntry {
            binding: b,
            visibility: E::VERTEX_FRAGMENT | E::COMPUTE,
            ty: wgpu::BindingType::Texture {
                sample_type: sorte,
                view_dimension: dim,
                multisampled: false,
            },
            count: None,
        };
        let uni = |b| wgpu::BindGroupLayoutEntry {
            binding: b,
            visibility: E::VERTEX_FRAGMENT | E::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let ech = |b, t| wgpu::BindGroupLayoutEntry {
            binding: b,
            visibility: E::VERTEX_FRAGMENT | E::COMPUTE,
            ty: wgpu::BindingType::Sampler(t),
            count: None,
        };
        let coul = wgpu::TextureSampleType::Float { filterable: true };
        let p = wgpu::TextureSampleType::Depth;
        use wgpu::{SamplerBindingType as B, TextureViewDimension as D};
        let plan = |e: &[wgpu::BindGroupLayoutEntry]| {
            dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: e,
            })
        };
        let g0 = plan(&[
            uni(0),
            uni(1),
            tex(2, D::D2, coul),
            ech(3, B::Filtering),
            ech(4, B::Filtering),
            tex(5, D::D2Array, p),
            ech(6, B::Comparison),
            tex(7, D::Cube, p),
            tex(8, D::D2, coul),
            tex(9, D::D2, coul),
        ]);
        let g1 = plan(&[tex(0, D::D2, coul)]);
        let gf = plan(&[
            uni(0),
            tex(1, D::D2, coul),
            tex(2, D::D2, coul),
            tex(3, D::D2, coul),
            tex(4, D::D2, p),
            ech(5, B::Filtering),
        ]);
        let go = plan(&[uni(0)]);
        let gn = plan(&[
            uni(0),
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: E::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ]);
        let points = |binding, visibility, read_only| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let gp = plan(&[uni(0), points(3, E::VERTEX, true)]);
        let gc = plan(&[
            uni(0),
            points(1, E::COMPUTE, true),
            points(2, E::COMPUTE, false),
        ]);
        let gd = plan(&[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: E::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: p,
                view_dimension: D::D2,
                multisampled: true,
            },
            count: None,
        }]);
        let module = |s: String| {
            // Nos programmes à nous, relus et essayés : pas besoin des gardes que la carte ajoute à chaque lecture et à chaque boucle.
            // SAFETY : les boucles finissent toutes et les tableaux sont lus dans leurs bornes. Le code écrit dans un film, lui, garde ses gardes.
            unsafe {
                dev.create_shader_module_trusted(
                    wgpu::ShaderModuleDescriptor {
                        label: None,
                        source: wgpu::ShaderSource::Wgsl(s.into()),
                    },
                    wgpu::ShaderRuntimeChecks::unchecked(),
                )
            }
        };
        let ms = module(format!(
            "{}{}",
            include_str!("../shaders/commun.wgsl"),
            include_str!("../shaders/scene.wgsl")
        ));
        let mo = module(include_str!("../shaders/ombre.wgsl").into());
        let mf = module(include_str!("../shaders/fin.wgsl").into());
        let chemin = |g: &[Option<&wgpu::BindGroupLayout>]| {
            dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: g,
                immediate_size: 0,
            })
        };
        let (cs, co, cf) = (
            chemin(&[Some(&g0), Some(&g1)]),
            chemin(&[Some(&go)]),
            chemin(&[Some(&gf)]),
        );
        let cn = chemin(&[Some(&g0), Some(&gn)]);
        let cp = chemin(&[Some(&g0), Some(&gp)]);
        let cc = chemin(&[Some(&g0), Some(&gc)]);
        let cd = chemin(&[Some(&gd)]);
        let md = module(include_str!("../shaders/profondeur.wgsl").into());
        let go_nv12 = plan(&[tex(0, D::D2, coul), points(1, E::COMPUTE, false)]);
        let nv12 = dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("nv12"),
            layout: Some(&chemin(&[Some(&go_nv12)])),
            module: &module(include_str!("../shaders/nv12.wgsl").into()),
            entry_point: Some("cs"),
            compilation_options: Default::default(),
            cache: None,
        });
        let vide_couleur = [None::<wgpu::ColorTargetState>; 0];
        let une_profondeur = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("profondeur"),
            layout: Some(&cd),
            vertex: wgpu::VertexState {
                module: &md,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: PROF,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &md,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &vide_couleur,
            }),
            multiview_mask: None,
            cache: None,
        });
        let sommets = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32, 4 => Uint32];
        let copies = wgpu::vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Uint32x4, 9 => Float32x4];
        let entree = [
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Sommet>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &sommets,
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Exemplaire>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &copies,
            }),
        ];
        struct Quoi<'a> {
            chemin: &'a wgpu::PipelineLayout,
            module: &'a wgpu::ShaderModule,
            vs: &'a str,
            fs: Option<&'a str>,
            vers: Option<wgpu::TextureFormat>,
            mailles: bool,
            lissage: u32,
            /// Compare à la profondeur, et l'écrit.
            prof: Option<(wgpu::CompareFunction, bool)>,
            decale: bool,
            melange: Option<wgpu::BlendState>,
            bande: bool,
            une_face: bool,
        }
        let regle = |q: &Quoi| {
            if std::ptr::eq(q.module, &ms) {
                eclairage(studio)
            } else {
                Default::default()
            }
        };
        let prog = |q: Quoi| {
            let deb = std::time::Instant::now();
            let nom = q.fs.unwrap_or(q.vs);
            let r = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: q.fs.or(Some(q.vs)),
                layout: Some(q.chemin),
                vertex: wgpu::VertexState {
                    module: q.module,
                    entry_point: Some(q.vs),
                    compilation_options: regle(&q),
                    buffers: if q.mailles { &entree } else { &[] },
                },
                primitive: wgpu::PrimitiveState {
                    topology: if q.bande {
                        wgpu::PrimitiveTopology::TriangleStrip
                    } else {
                        wgpu::PrimitiveTopology::TriangleList
                    },
                    cull_mode: q.une_face.then_some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: q.prof.map(|(c, e)| wgpu::DepthStencilState {
                    format: PROF,
                    depth_write_enabled: Some(e),
                    depth_compare: Some(c),
                    stencil: Default::default(),
                    bias: if q.decale {
                        wgpu::DepthBiasState {
                            constant: 2,
                            slope_scale: 2.2,
                            clamp: 0.,
                        }
                    } else {
                        Default::default()
                    },
                }),
                multisample: wgpu::MultisampleState {
                    count: q.lissage,
                    ..Default::default()
                },
                fragment: q.fs.map(|f| wgpu::FragmentState {
                    module: q.module,
                    entry_point: Some(f),
                    compilation_options: regle(&q),
                    targets: Box::leak(Box::new([Some(wgpu::ColorTargetState {
                        format: q.vers.expect("une couleur"),
                        blend: q.melange,
                        write_mask: wgpu::ColorWrites::ALL,
                    })])),
                }),
                multiview_mask: None,
                cache: None,
            });
            if std::env::var("MDE_3D_CHRONO").is_ok() {
                eprintln!("{nom} {} ms", deb.elapsed().as_millis());
            }
            r
        };
        use wgpu::CompareFunction as C;
        let dessin = |vs, fs, mailles, lissage, prof, melange, bande, une_face| {
            prog(Quoi {
                chemin: &cs,
                module: &ms,
                vs,
                fs: Some(fs),
                vers: Some(hdr),
                mailles,
                lissage,
                prof: Some(prof),
                decale: false,
                melange,
                bande,
                une_face,
            })
        };
        let plein = |fs, vers| {
            prog(Quoi {
                chemin: &cf,
                module: &mf,
                vs: "vs",
                fs: Some(fs),
                vers: Some(vers),
                mailles: false,
                lissage: 1,
                prof: None,
                decale: false,
                melange: None,
                bande: false,
                une_face: false,
            })
        };
        let n = niveau.lissage;
        let ajoute = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent::OVER,
        };
        let r8 = wgpu::TextureFormat::R8Unorm;

        // Un bruit de 256 sur 256, quatre hasards par point : le même sur toutes les machines.
        let mut g = 0x2545_f491_4f6c_dd1du64;
        let octets: Vec<u8> = (0..256 * 256 * 4)
            .map(|_| {
                g ^= g << 13;
                g ^= g >> 7;
                g ^= g << 17;
                (g >> 32) as u8
            })
            .collect();
        let fixe = |l, h, o: &[u8]| {
            dev.create_texture_with_data(
                queue,
                &wgpu::TextureDescriptor {
                    label: None,
                    size: wgpu::Extent3d {
                        width: l,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: PHOTO,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                wgpu::util::TextureDataOrder::LayerMajor,
                o,
            )
            .create_view(&Default::default())
        };
        let vide = |couches, dim| {
            dev.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: couches,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: PROF,
                usage: CIBLE,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(dim),
                ..Default::default()
            })
        };
        let echantillon = |mode, compare| {
            dev.create_sampler(&wgpu::SamplerDescriptor {
                address_mode_u: mode,
                address_mode_v: mode,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: if compare {
                    wgpu::MipmapFilterMode::Nearest
                } else {
                    wgpu::MipmapFilterMode::Linear
                },
                compare: compare.then_some(C::LessEqual),
                ..Default::default()
            })
        };
        Noyau {
            scene: [true, false]
                .map(|une| dessin("vs", "fs", true, n, (C::Less, true), None, false, une)),
            scene_reflet: dessin("vs", "fs", true, 1, (C::Less, true), None, false, false),
            verre: dessin(
                "vs",
                "fs",
                true,
                n,
                (C::Less, false),
                Some(ajoute),
                false,
                true,
            ),
            ciel: dessin(
                "vsCiel",
                "fsCiel",
                false,
                n,
                (C::LessEqual, false),
                None,
                false,
                false,
            ),
            ciel_reflet: dessin(
                "vsCiel",
                "fsCiel",
                false,
                1,
                (C::LessEqual, false),
                None,
                false,
                false,
            ),
            grain: dessin(
                "vsGrain",
                "fsGrain",
                false,
                n,
                (C::Less, false),
                Some(ajoute),
                true,
                false,
            ),
            prof: prog(Quoi {
                chemin: &cs,
                module: &ms,
                vs: "vsProfondeur",
                fs: None,
                vers: None,
                mailles: true,
                lissage: 1,
                prof: Some((C::Less, true)),
                decale: false,
                melange: None,
                bande: false,
                une_face: false,
            }),
            ombre: prog(Quoi {
                chemin: &co,
                module: &mo,
                vs: "vs",
                fs: None,
                vers: None,
                mailles: true,
                lissage: 1,
                prof: Some((C::Less, true)),
                decale: true,
                melange: None,
                bande: false,
                une_face: false,
            }),
            creux: plein("creux", r8),
            lisse_creux: plein("lisseCreux", r8),
            vif: plein("vif", hdr),
            flou_h: plein("flouH", hdr),
            flou_v: plein("flouV", hdr),
            fin: plein("final_", PHOTO),
            nv12,
            go_nv12,
            part: prog(Quoi {
                chemin: &cf,
                module: &mf,
                vs: "vs",
                fs: Some("part"),
                vers: Some(SOMME),
                mailles: false,
                lissage: 1,
                prof: None,
                decale: false,
                melange: Some(wgpu::BlendState {
                    color: MOYENNE,
                    alpha: MOYENNE,
                }),
                bande: false,
                une_face: false,
            }),
            descend: plein("descend", hdr),
            monte: prog(Quoi {
                chemin: &cf,
                module: &mf,
                vs: "vs",
                fs: Some("monte"),
                vers: Some(hdr),
                mailles: false,
                lissage: 1,
                prof: None,
                decale: false,
                melange: Some(wgpu::BlendState {
                    color: MOYENNE,
                    alpha: MOYENNE,
                }),
                bande: false,
                une_face: false,
            }),
            bruit: fixe(256, 256, &octets),
            blanc: fixe(1, 1, &[255, 255, 255, 255]),
            prof_vide: vide(1, D::D2),
            ombres_vides: vide(3, D::D2Array),
            cube_vide: vide(6, D::Cube),
            repete: echantillon(wgpu::AddressMode::Repeat, false),
            bord: echantillon(wgpu::AddressMode::ClampToEdge, false),
            compare: echantillon(wgpu::AddressMode::ClampToEdge, true),
            g0,
            g1,
            gf,
            go,
            gn,
            cn,
            gp,
            cp,
            gc,
            cc,
            gd,
            une_profondeur,
        }
    }
}
