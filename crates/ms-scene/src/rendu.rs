//! La carte graphique : ombres, reflet, creux, lumière, finition, puis les octets que l'encodeur attend.
use crate::formes::{self, FORMES};
use crate::maille::{Maille, Sommet};
use crate::matiere::{couleur, Matiere};
use crate::modele::{self, Image};
use crate::scene::{Objet, Oeil, Prete, UnOu};
use glam::{vec3, Mat4, Vec2, Vec3, Vec4};
use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::mpsc;
use wgpu::util::DeviceExt;

const PROF: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const PHOTO: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const PROCHE: f32 = 0.08;
const NB_MATIERES: usize = 128;

/// Ce que la machine peut faire. L'image garde la même composition à chaque niveau.
#[derive(Clone, Copy, Debug)]
pub struct Niveau {
    pub nom: &'static str,
    lissage: u32,
    ombre: u32,
    creux: bool,
    reflet: u32,
    image: u32,
}
const LEGER: Niveau = Niveau {
    nom: "leger",
    lissage: 1,
    ombre: 1024,
    creux: false,
    reflet: 3,
    image: 1024,
};
const NORMAL: Niveau = Niveau {
    nom: "normal",
    lissage: 4,
    ombre: 2048,
    creux: true,
    reflet: 2,
    image: 2048,
};
const LARGE: Niveau = Niveau {
    nom: "large",
    lissage: 4,
    ombre: 4096,
    creux: true,
    reflet: 1,
    image: 4096,
};

pub struct Carte {
    pub nom: String,
    pub niveau: Niveau,
    dev: wgpu::Device,
    queue: wgpu::Queue,
    hdr: wgpu::TextureFormat,
    noyau: Noyau,
    mailles: HashMap<String, std::rc::Rc<MailleGpu>>,
    /// Pour chercher ce qui est lent : la durée de chaque étape sur la carte.
    chrono: Option<wgpu::QuerySet>,
}
/// Les programmes de la carte, faits une fois pour toutes les scènes.
struct Noyau {
    g0: wgpu::BindGroupLayout,
    g1: wgpu::BindGroupLayout,
    gf: wgpu::BindGroupLayout,
    go: wgpu::BindGroupLayout,
    /// Une face, ou les deux pour ce qui est mince : feuilles, voiles, images.
    scene: [wgpu::RenderPipeline; 2],
    scene_reflet: wgpu::RenderPipeline,
    ciel: wgpu::RenderPipeline,
    ciel_reflet: wgpu::RenderPipeline,
    grain: wgpu::RenderPipeline,
    prof: wgpu::RenderPipeline,
    ombre: wgpu::RenderPipeline,
    creux: wgpu::RenderPipeline,
    lisse_creux: wgpu::RenderPipeline,
    vif: wgpu::RenderPipeline,
    flou_h: wgpu::RenderPipeline,
    flou_v: wgpu::RenderPipeline,
    fin: wgpu::RenderPipeline,
    y: wgpu::RenderPipeline,
    uv: wgpu::RenderPipeline,
    bruit: wgpu::TextureView,
    blanc: wgpu::TextureView,
    prof_vide: wgpu::TextureView,
    ombres_vides: wgpu::TextureView,
    cube_vide: wgpu::TextureView,
    repete: wgpu::Sampler,
    bord: wgpu::Sampler,
    compare: wgpu::Sampler,
}
struct MailleGpu {
    s: wgpu::Buffer,
    i: wgpu::Buffer,
    n: u32,
    centre: Vec3,
    rayon: f32,
    haut: Vec3,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vue {
    vp: Mat4,
    inverse: Mat4,
    soleil: [Mat4; 3],
    ro: Vec4,
    sun: Vec4,
    sun_c: Vec4,
    sky_h: Vec4,
    sky_z: Vec4,
    ecran: Vec4,
    coupes: Vec4,
    miroir: Vec4,
    lamp_p: [Vec4; 4],
    lamp_c: [Vec4; 4],
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Fin {
    ecran: Vec4,
    regle: Vec4,
    matrice: Mat4,
    net: Vec4,
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Exemplaire {
    m: [[f32; 4]; 3],
    mats: [u32; 4],
    ech: [f32; 4],
}

fn texture(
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
const CIBLE: wgpu::TextureUsages =
    wgpu::TextureUsages::RENDER_ATTACHMENT.union(wgpu::TextureUsages::TEXTURE_BINDING);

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
                count: 16,
            })
        });
        let noyau = Noyau::fait(&dev, &queue, hdr, niveau);
        Ok(Carte {
            nom: format!("{} ({:?})", info.name, info.backend),
            niveau,
            dev,
            queue,
            hdr,
            noyau,
            mailles: HashMap::new(),
            chrono,
        })
    }

    fn maille(&mut self, cle: &str, fait: impl FnOnce() -> Maille) -> std::rc::Rc<MailleGpu> {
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

    fn image(&self, i: &Image) -> wgpu::BindGroup {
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
    fn groupe_image(&self, v: &wgpu::TextureView) -> wgpu::BindGroup {
        self.dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.noyau.g1,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(v),
            }],
        })
    }
}

fn lie(n: u32, r: wgpu::BindingResource<'_>) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding: n,
        resource: r,
    }
}

impl Noyau {
    fn fait(
        dev: &wgpu::Device,
        queue: &wgpu::Queue,
        hdr: wgpu::TextureFormat,
        niveau: Niveau,
    ) -> Noyau {
        use wgpu::ShaderStages as E;
        let tex = |b, dim, sorte| wgpu::BindGroupLayoutEntry {
            binding: b,
            visibility: E::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: sorte,
                view_dimension: dim,
                multisampled: false,
            },
            count: None,
        };
        let uni = |b| wgpu::BindGroupLayoutEntry {
            binding: b,
            visibility: E::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let ech = |b, t| wgpu::BindGroupLayoutEntry {
            binding: b,
            visibility: E::VERTEX_FRAGMENT,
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
        let module = |s: String| {
            dev.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(s.into()),
            })
        };
        let ms = module(format!(
            "{}{}",
            include_str!("shaders/commun.wgsl"),
            include_str!("shaders/scene.wgsl")
        ));
        let mo = module(include_str!("shaders/ombre.wgsl").into());
        let mf = module(include_str!("shaders/fin.wgsl").into());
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
        let prog = |q: Quoi| {
            dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: q.fs.or(Some(q.vs)),
                layout: Some(q.chemin),
                vertex: wgpu::VertexState {
                    module: q.module,
                    entry_point: Some(q.vs),
                    compilation_options: Default::default(),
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
                    compilation_options: Default::default(),
                    targets: Box::leak(Box::new([Some(wgpu::ColorTargetState {
                        format: q.vers.expect("une couleur"),
                        blend: q.melange,
                        write_mask: wgpu::ColorWrites::ALL,
                    })])),
                }),
                multiview_mask: None,
                cache: None,
            })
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
            y: plein("y", r8),
            uv: plein("uv", r8),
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
        }
    }
}

/// Des exemplaires d'une même maille, dessinés en une fois.
struct Lot {
    maille: std::rc::Rc<MailleGpu>,
    image: usize,
    mats: [u32; 4],
    /// L'objet d'où vient le lot, et quels exemplaires lui reviennent quand il a plusieurs formes.
    objet: Option<(usize, usize, usize)>,
    grosseur: Vec3,
    fixes: Option<Vec<(Exemplaire, Vec3, f32)>>,
    porte_ombre: bool,
    eau: bool,
    mince: bool,
}
type Tranches = Vec<(usize, std::ops::Range<u32>)>;

struct Cadre {
    tampon: wgpu::Buffer,
    pret: mpsc::Receiver<bool>,
    ordre: wgpu::SubmissionIndex,
}

/// Une scène ouverte sur la carte, à une taille donnée.
pub struct Atelier {
    pub l: u32,
    pub h: u32,
    p: Prete,
    lots: Vec<Lot>,
    images: Vec<wgpu::BindGroup>,
    vue: [wgpu::Buffer; 2],
    fin: [wgpu::Buffer; 2],
    soleils: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    copies: wgpu::Buffer,
    /// Pour l'image, pour le reflet, et pour les profondeurs seules.
    groupe: [wgpu::BindGroup; 3],
    ombres: Vec<wgpu::TextureView>,
    lampes: Vec<wgpu::TextureView>,
    lampe_faite: bool,
    lampes_dites: Vec<(Vec3, Vec3, f32)>,
    prof_msaa: wgpu::TextureView,
    couleur_msaa: Option<wgpu::TextureView>,
    couleur: wgpu::TextureView,
    prof: wgpu::TextureView,
    reflet: Option<(wgpu::TextureView, wgpu::TextureView)>,
    creux: [wgpu::TextureView; 2],
    halo: [wgpu::TextureView; 2],
    photo: wgpu::Texture,
    photo_vue: wgpu::TextureView,
    calque: wgpu::Texture,
    calque_vide: bool,
    plans: wgpu::Texture,
    plans_vue: wgpu::TextureView,
    passes: Vec<wgpu::BindGroup>,
    miroir: Option<f32>,
    grains: u32,
    attente: VecDeque<Cadre>,
    libres: Vec<wgpu::Buffer>,
}

impl Atelier {
    pub fn ouvre(
        c: &mut Carte,
        p: Prete,
        dossier: &Path,
        l: u32,
        h: u32,
    ) -> Result<Atelier, String> {
        if !l.is_multiple_of(2)
            || !h.is_multiple_of(2)
            || !(16..=8192).contains(&l)
            || !(16..=8192).contains(&h)
        {
            return Err(format!(
                "taille {l}×{h} : il faut deux nombres pairs, 8192 au plus"
            ));
        }
        let niveau = c.niveau;
        let mut mats: Vec<Matiere> = vec![];
        let mut range = |m: Matiere| -> Result<u32, String> {
            if let Some(k) = mats.iter().position(|x| *x == m) {
                return Ok(k as u32);
            }
            if mats.len() >= NB_MATIERES - 1 {
                return Err("trop de matières différentes : 127 au plus".into());
            }
            mats.push(m);
            Ok(mats.len() as u32 - 1)
        };
        let mut images = vec![c.groupe_image(&c.noyau.blanc)];
        let mut lots = vec![];
        let nommee = |n: &str| Matiere::nommee(n).expect("matière connue");

        // Le sol, puis l'eau.
        let sol = p.scene.sol.clone().unwrap_or_default();
        let vise = p.oeil(p.duree / 2.);
        let centre = Vec2::new((vise.ro.x + vise.ta.x) / 2., (vise.ro.z + vise.ta.z) / 2.).round();
        let mut miroir = p.scene.eau;
        let mut plat =
            |c: &mut Carte, nom: &str, m: Matiere, y: f32, eau: bool| -> Result<Lot, String> {
                let maille = c.maille(&format!("sol {nom} {centre}"), || {
                    if nom == "studio" {
                        cyclo()
                    } else {
                        formes::sol(nom, centre, if nom == "montagnes" { 260. } else { 220. })
                    }
                });
                let e = exemplaire(
                    glam::Affine3A::from_translation(vec3(0., y, 0.)),
                    Vec3::ONE,
                    [range(m)?, 0, 0, 0],
                    0.,
                );
                Ok(Lot {
                    maille,
                    image: 0,
                    mats: [0; 4],
                    objet: None,
                    grosseur: Vec3::ONE,
                    fixes: Some(vec![(e, Vec3::ZERO, 1e4)]),
                    porte_ombre: matches!(nom, "dunes" | "collines" | "montagnes"),
                    eau,
                    mince: false,
                })
            };
        let teinte = p.scene.couleur.as_deref().map(couleur).transpose()?;
        if sol != "aucun" {
            let (forme, mat) = match sol.as_str() {
                "dunes" => ("dunes", "sable"),
                "collines" => ("collines", "sable"),
                "herbe" => ("plat", "prairie"),
                s @ ("montagnes" | "studio") => (s, if s == "studio" { "mat" } else { "montagne" }),
                s => ("plat", s),
            };
            let mut m = nommee(mat);
            if let Some(t) = teinte.filter(|_| p.scene.lieu.is_none() || sol == "studio") {
                m.teinte(t);
            }
            if matches!(sol.as_str(), "rue" | "poli") {
                miroir = Some(0.);
            }
            lots.push(plat(
                c,
                forme,
                m,
                0.,
                matches!(sol.as_str(), "rue" | "poli"),
            )?);
        }
        if let Some(y) = p.scene.eau {
            lots.push(plat(c, "plat", nommee("eau"), y, true)?);
        }

        for (no, o) in p.objets.iter().enumerate() {
            Self::objet(c, o, no, dossier, &mut range, &mut images, &mut lots)
                .map_err(|e| format!("objets[{no}] : {e}"))?;
        }

        // Ce qui ne bouge pas est placé une seule fois.
        for lot in &mut lots {
            if let Some((no, forme, sur)) = lot.objet {
                if Prete::immobile(&p.objets[no]) {
                    lot.fixes = Some(places(&p, &p.objets[no], lot, forme, sur, 0.));
                }
            }
        }

        let (genre, grains) = atmosphere(&p);
        mats.resize(NB_MATIERES, bytemuck::Zeroable::zeroed());
        mats[NB_MATIERES - 1] = genre;
        let dev = &c.dev;
        let n = &c.noyau;
        let tampon = |t: u64, u| {
            dev.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: t,
                usage: u | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let u = wgpu::BufferUsages::UNIFORM;
        let vue = [
            tampon(size_of::<Vue>() as u64, u),
            tampon(size_of::<Vue>() as u64, u),
        ];
        let fin = [
            tampon(size_of::<Fin>() as u64, u),
            tampon(size_of::<Fin>() as u64, u),
        ];
        let mat = dev.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&mats),
            usage: u,
        });
        let v = |t: &wgpu::Texture| t.create_view(&Default::default());
        let (rl, rh) = (l / 2, h / 2);
        let tableau = |cote, couches| {
            dev.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: cote,
                    height: cote,
                    depth_or_array_layers: couches,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: PROF,
                usage: CIBLE,
                view_formats: &[],
            })
        };
        let couches = |t: &wgpu::Texture, n: u32| -> Vec<wgpu::TextureView> {
            (0..n)
                .map(|k| {
                    t.create_view(&wgpu::TextureViewDescriptor {
                        dimension: Some(wgpu::TextureViewDimension::D2),
                        base_array_layer: k,
                        array_layer_count: Some(1),
                        ..Default::default()
                    })
                })
                .collect()
        };
        let ombres = tableau(niveau.ombre, 3);
        let mut lampes_dites = vec![];
        for (k, l) in p.scene.lumieres.iter().flatten().enumerate() {
            if k >= 4 {
                return Err("lumieres : quatre au plus".into());
            }
            let f = l.force.unwrap_or(1.)
                * if p.scene.lieu.is_some() && p.scene.lieu.as_deref() != Some("studio") {
                    0.25 + 0.75 * p.heure.nuit
                } else {
                    1.
                };
            lampes_dites.push((
                Vec3::from(l.position.unwrap_or([0., 3., 2.])),
                couleur(l.couleur.as_deref().unwrap_or("#ffd9a8"))? * 6. * f,
                l.vacille.unwrap_or(0.),
            ));
        }
        let cube = (!lampes_dites.is_empty()).then(|| tableau(niveau.ombre / 2, 6));
        let couleur_t = texture(dev, l, h, c.hdr, 1, CIBLE);
        let couleur_msaa = (niveau.lissage > 1).then(|| {
            v(&texture(
                dev,
                l,
                h,
                c.hdr,
                niveau.lissage,
                wgpu::TextureUsages::RENDER_ATTACHMENT,
            ))
        });
        let prof_msaa = v(&texture(
            dev,
            l,
            h,
            PROF,
            niveau.lissage,
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        ));
        let prof = v(&texture(dev, rl, rh, PROF, 1, CIBLE));
        let reflet = miroir.map(|_| {
            (
                v(&texture(
                    dev,
                    l / niveau.reflet,
                    h / niveau.reflet,
                    c.hdr,
                    1,
                    CIBLE,
                )),
                v(&texture(
                    dev,
                    l / niveau.reflet,
                    h / niveau.reflet,
                    PROF,
                    1,
                    wgpu::TextureUsages::RENDER_ATTACHMENT,
                )),
            )
        });
        let r8 = wgpu::TextureFormat::R8Unorm;
        let creux = [
            v(&texture(dev, rl, rh, r8, 1, CIBLE)),
            v(&texture(dev, rl, rh, r8, 1, CIBLE)),
        ];
        let halo = [
            v(&texture(dev, l / 6, h / 6, c.hdr, 1, CIBLE)),
            v(&texture(dev, l / 6, h / 6, c.hdr, 1, CIBLE)),
        ];
        let photo = texture(dev, l, h, PHOTO, 1, CIBLE | wgpu::TextureUsages::COPY_SRC);
        let calque = texture(
            dev,
            l,
            h,
            PHOTO,
            1,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        );
        let plans = texture(
            dev,
            l,
            h * 3 / 2,
            r8,
            1,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let (couleur_v, photo_vue, calque_v, plans_vue) =
            (v(&couleur_t), v(&photo), v(&calque), v(&plans));
        let ombres_v = ombres.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let cube_v = cube.as_ref().map(|t| {
            t.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::Cube),
                ..Default::default()
            })
        });
        let groupe = |k: usize| {
            use wgpu::BindingResource as R;
            dev.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &n.g0,
                entries: &[
                    lie(0, vue[k % 2].as_entire_binding()),
                    lie(1, mat.as_entire_binding()),
                    lie(2, R::TextureView(&n.bruit)),
                    lie(3, R::Sampler(&n.repete)),
                    lie(4, R::Sampler(&n.bord)),
                    lie(
                        5,
                        R::TextureView(if k == 2 { &n.ombres_vides } else { &ombres_v }),
                    ),
                    lie(6, R::Sampler(&n.compare)),
                    lie(7, R::TextureView(cube_v.as_ref().unwrap_or(&n.cube_vide))),
                    lie(
                        8,
                        R::TextureView(if k == 0 && niveau.creux {
                            &creux[1]
                        } else {
                            &n.blanc
                        }),
                    ),
                    lie(
                        9,
                        R::TextureView(
                            reflet
                                .as_ref()
                                .filter(|_| k == 0)
                                .map_or(&n.blanc, |r| &r.0),
                        ),
                    ),
                ],
            })
        };
        let groupes = [groupe(0), groupe(1), groupe(2)];
        let etape = |f: &wgpu::Buffer,
                     a: &wgpu::TextureView,
                     b: &wgpu::TextureView,
                     c2: &wgpu::TextureView,
                     p: &wgpu::TextureView| {
            use wgpu::BindingResource as R;
            dev.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &n.gf,
                entries: &[
                    lie(0, f.as_entire_binding()),
                    lie(1, R::TextureView(a)),
                    lie(2, R::TextureView(b)),
                    lie(3, R::TextureView(c2)),
                    lie(4, R::TextureView(p)),
                    lie(5, R::Sampler(&n.bord)),
                ],
            })
        };
        let (b, pv) = (&n.blanc, &n.prof_vide);
        let passes = vec![
            etape(&fin[0], b, b, b, &prof),
            etape(&fin[0], &creux[0], b, b, &prof),
            etape(&fin[0], &couleur_v, b, b, pv),
            etape(&fin[0], &halo[0], b, b, pv),
            etape(&fin[0], &halo[1], b, b, pv),
            etape(&fin[1], &couleur_v, &halo[0], &calque_v, &prof),
            etape(&fin[1], &photo_vue, b, b, pv),
        ];
        let soleils = (0..9)
            .map(|_| {
                let t = tampon(64, u);
                let g = dev.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &n.go,
                    entries: &[lie(0, t.as_entire_binding())],
                });
                (t, g)
            })
            .collect();
        Ok(Atelier {
            l,
            h,
            lots,
            images,
            vue,
            fin,
            soleils,
            groupe: groupes,
            lampe_faite: false,
            lampes_dites,
            prof_msaa,
            couleur_msaa,
            couleur: couleur_v,
            prof,
            reflet,
            creux,
            halo,
            photo,
            photo_vue,
            calque,
            calque_vide: true,
            plans,
            plans_vue,
            passes,
            miroir,
            grains,
            attente: VecDeque::new(),
            libres: vec![],
            p,
            copies: tampon(80 * 1024, wgpu::BufferUsages::VERTEX),
            ombres: couches(&ombres, 3),
            lampes: cube.as_ref().map(|t| couches(t, 6)).unwrap_or_default(),
        })
    }

    fn objet(
        c: &mut Carte,
        o: &Objet,
        no: usize,
        dossier: &Path,
        range: &mut dyn FnMut(Matiere) -> Result<u32, String>,
        images: &mut Vec<wgpu::BindGroup>,
        lots: &mut Vec<Lot>,
    ) -> Result<(), String> {
        let max = c.niveau.image;
        let dites = o.matiere.as_ref().map(|m| m.tous()).unwrap_or_default();
        let couleurs = o.couleur.as_ref().map(|m| m.tous()).unwrap_or_default();
        let regle = |k: usize, base: Matiere| -> Result<Matiere, String> {
            let mut m = dites.get(k).map(Matiere::dite).transpose()?.unwrap_or(base);
            if let Some(c) = couleurs.get(k) {
                m.teinte(couleur(c)?);
            }
            if let Some(l) = o.lueur {
                m.c[3] = l.clamp(0., 50.);
            }
            Ok(m)
        };
        if let Some(f) = &o.fichier {
            for (k, m) in modele::modele(&dossier.join(f))?.into_iter().enumerate() {
                let image = match &m.image {
                    Some(i) => {
                        images.push(c.image(i));
                        images.len() - 1
                    }
                    None => 0,
                };
                let mat = range(regle(k, m.matiere)?)?;
                let maille = c.maille(&format!("{} {k}", dossier.join(f).display()), || m.maille);
                lots.push(Lot {
                    grosseur: grosseur(o, Vec3::ONE, true),
                    maille,
                    image,
                    mats: [mat; 4],
                    objet: Some((no, 0, 1)),
                    fixes: None,
                    porte_ombre: true,
                    eau: false,
                    mince: true,
                });
            }
            return Ok(());
        }
        let formes = o.forme.as_ref().map(|f| f.tous()).unwrap_or_default();
        let (mut image, mut rapport) = (0, 1.);
        if let Some(f) = &o.image {
            let i = modele::image(&dossier.join(f), max)?;
            rapport = i.l as f32 / i.h as f32;
            images.push(c.image(&i));
            image = images.len() - 1;
        }
        for (k, nom) in formes.iter().enumerate() {
            let cotes = match &o.taille {
                Some(UnOu::Plusieurs(v)) => Some(Vec3::from(*v)),
                Some(UnOu::Un(h)) if nom == "ecran" => Some(vec3(h * rapport, *h, 0.045 * h)),
                _ => None,
            };
            if matches!(nom.as_str(), "photo" | "ecran") && image == 0 {
                return Err(format!("« {nom} » a besoin de « image »"));
            }
            // Une boîte garde des arêtes fines à toute taille : elle est faite à ses vraies mesures.
            let mesure = matches!(nom.as_str(), "boite" | "mur" | "ecran") && cotes.is_some();
            let cle = if mesure {
                format!("{nom} {:?}", cotes.unwrap())
            } else {
                nom.clone()
            };
            let maille = c.maille(&cle, || {
                formes::forme(nom, cotes.filter(|_| mesure)).expect("forme vérifiée")
            });
            let mut mats = [0; 4];
            let par_defaut = FORMES
                .iter()
                .find(|f| f.0 == nom)
                .expect("forme vérifiée")
                .2;
            for (j, base) in par_defaut.iter().enumerate() {
                mats[j] = range(regle(j, Matiere::nommee(base).expect("matière connue"))?)?;
            }
            let g = if mesure {
                Vec3::ONE
            } else if nom == "photo" {
                let h = match &o.taille {
                    Some(UnOu::Un(h)) => *h,
                    Some(UnOu::Plusieurs(v)) => v[1],
                    None => 1.,
                };
                vec3(h * rapport, h, 1.)
            } else {
                grosseur(o, maille.haut, false)
            };
            lots.push(Lot {
                maille,
                image,
                mats,
                objet: Some((no, k, formes.len())),
                grosseur: g,
                fixes: None,
                porte_ombre: nom != "herbe" && nom != "feu",
                eau: false,
                mince: matches!(
                    nom.as_str(),
                    "photo" | "palmier" | "sapin" | "herbe" | "bateau" | "feu" | "vase"
                ),
            });
        }
        Ok(())
    }

    /// Pose par-dessus l'image ce que la page a dessiné : les mots, les couches. `None` l'enlève.
    pub fn calque(&mut self, c: &Carte, png: Option<&[u8]>) -> Result<(), String> {
        let (l, h) = (self.l, self.h);
        let o = match png {
            Some(p) => {
                let i = image::load_from_memory(p).map_err(|e| format!("calque : {e}"))?;
                if (i.width(), i.height()) != (l, h) {
                    return Err(format!(
                        "calque : {}×{} au lieu de {l}×{h}",
                        i.width(),
                        i.height()
                    ));
                }
                i.into_rgba8().into_raw()
            }
            None if self.calque_vide => return Ok(()),
            None => vec![0; (l * h * 4) as usize],
        };
        self.calque_vide = png.is_none();
        c.queue.write_texture(
            self.calque.as_image_copy(),
            &o,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(l * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: l,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        Ok(())
    }

    /// Dessine l'instant `t`. L'image est lue plus tard, pendant que la suivante se dessine.
    pub fn dessine(&mut self, c: &Carte, t: f32) {
        let p = &self.p;
        let oeil = p.oeil(t);
        let rapport = self.l as f32 / self.h as f32;
        // Une image debout voit aussi large qu'une image couchée voit haut.
        let ouvert = 2.
            * (0.5 / oeil.foc
                * if rapport < 1. {
                    (1. / rapport).min(1.5)
                } else {
                    1.
                })
            .atan();
        let loin = 700.;
        let droit = Mat4::from_rotation_z(oeil.roll);
        let v = droit * Mat4::look_at_rh(oeil.ro, oeil.ta, Vec3::Y);
        let proj = Mat4::perspective_rh(ouvert, rapport, PROCHE, loin);
        let vp = proj * v;
        let portee = (oeil.ro - oeil.ta).length();
        let coupes = [
            (portee * 0.9).clamp(4., 22.),
            (portee * 2.8).clamp(14., 70.),
            (portee * 9.).clamp(45., 210.),
        ];
        let he = &p.heure;
        let mut soleils = vec![];
        let mut debut = PROCHE;
        for fin in coupes {
            soleils.push(cascade(
                &oeil,
                ouvert,
                rapport,
                debut,
                fin,
                he.soleil,
                c.niveau.ombre as f32,
            ));
            debut = fin * 0.9;
        }
        let mut lamp_p = [Vec4::ZERO; 4];
        let mut lamp_c = [Vec4::ZERO; 4];
        for (k, (q, f, vacille)) in self.lampes_dites.iter().enumerate() {
            let s = 1.
                + vacille
                    * ((t * 9.1).sin() * 0.5 + (t * 23.7).sin() * 0.3 + (t * 5.3).sin() * 0.4);
            lamp_p[k] = q.extend(1.);
            lamp_c[k] = (*f * s).extend(1.);
        }
        let m0 = self.miroir.unwrap_or(-1e4);
        let mut vue = Vue {
            vp,
            inverse: vp.inverse(),
            soleil: [soleils[0], soleils[1], soleils[2]],
            ro: oeil.ro.extend(t),
            sun: he.soleil.extend(he.lune as u32 as f32),
            sun_c: he.lumiere.extend(he.ambiance),
            sky_h: he.horizon.extend(p.brume),
            sky_z: he.zenith.extend(he.exposition),
            ecran: Vec4::new(
                self.l as f32,
                self.h as f32,
                p.scene.nuages.unwrap_or(0.4).clamp(0., 1.),
                he.nuit,
            ),
            coupes: Vec4::new(coupes[0], coupes[1], coupes[2], 1.),
            miroir: Vec4::new(
                m0,
                0.,
                self.miroir.is_some() as u32 as f32,
                !self.lampes.is_empty() as u32 as f32,
            ),
            lamp_p,
            lamp_c,
        };
        c.queue
            .write_buffer(&self.vue[0], 0, bytemuck::bytes_of(&vue));
        // Ce que voit l'eau : la scène à l'envers.
        let vp_reflet = vp
            * Mat4::from_translation(vec3(0., 2. * m0, 0.))
            * Mat4::from_scale(vec3(1., -1., 1.));
        if self.reflet.is_some() {
            vue.vp = vp_reflet;
            vue.inverse = vp_reflet.inverse();
            vue.ro.y = 2. * m0 - oeil.ro.y;
            vue.miroir.y = 1.;
            let r = c.niveau.reflet as f32;
            vue.ecran.x /= r;
            vue.ecran.y /= r;
            c.queue
                .write_buffer(&self.vue[1], 0, bytemuck::bytes_of(&vue));
        }

        // Qui est vu, par qui.
        let tous: Vec<Vec<(Exemplaire, Vec3, f32)>> = self
            .lots
            .iter()
            .map(|lot| match (&lot.fixes, lot.objet) {
                (Some(f), _) => f.clone(),
                (None, Some((no, k, sur))) => places(p, &p.objets[no], lot, k, sur, t),
                _ => vec![],
            })
            .collect();
        let mut copies: Vec<Exemplaire> = vec![];
        let mut choisit =
            |vp: Option<Mat4>, garde: &dyn Fn(&Lot) -> bool, petit: f32| -> Tranches {
                let plans = vp.map(plans_de);
                self.lots
                    .iter()
                    .enumerate()
                    .filter(|(_, l)| garde(l))
                    .filter_map(|(k, _)| {
                        let a = copies.len() as u32;
                        let mut vus: Vec<_> = tous[k]
                            .iter()
                            .filter(|(_, q, r)| {
                                plans
                                    .as_ref()
                                    .is_none_or(|p| p.iter().all(|f| f.dot(q.extend(1.)) > -*r))
                                    && *r > petit * (*q - oeil.ro).length()
                            })
                            .map(|e| (e.1.distance_squared(oeil.ro), e.0))
                            .collect();
                        // Le plus proche d'abord : ce qui est caché derrière n'est pas calculé.
                        vus.sort_by(|a, b| a.0.total_cmp(&b.0));
                        copies.extend(vus.into_iter().map(|e| e.1));
                        (copies.len() as u32 > a).then_some((k, a..copies.len() as u32))
                    })
                    .collect()
            };
        let pixel = 0.7 / (self.h as f32 * oeil.foc);
        let vus = choisit(Some(vp), &|_| true, pixel);
        // Les objets avant le sol, qui passe presque toujours dessous.
        let mut devant = vus.clone();
        devant.sort_by_key(|(k, _)| self.lots[*k].objet.is_none());
        let reflets = if self.reflet.is_some() {
            choisit(Some(vp_reflet), &|l| !l.eau, pixel * 4.)
        } else {
            vec![]
        };
        let ombres: Vec<Tranches> = soleils
            .iter()
            .map(|s| choisit(Some(*s), &|l| l.porte_ombre, pixel * 3.))
            .collect();
        let faces: Vec<(Mat4, Tranches)> = if self.lampes.is_empty() || self.lampe_faite {
            vec![]
        } else {
            let q = self.lampes_dites[0].0;
            use Vec3 as A;
            [
                (A::X, A::NEG_Y),
                (A::NEG_X, A::NEG_Y),
                (A::Y, A::Z),
                (A::NEG_Y, A::NEG_Z),
                (A::Z, A::NEG_Y),
                (A::NEG_Z, A::NEG_Y),
            ]
            .into_iter()
            .map(|(d, u)| {
                // Les faces d'un cube sont vues de dedans : gauche et droite s'échangent.
                let m = Mat4::from_scale(vec3(-1., 1., 1.))
                    * Mat4::perspective_rh(std::f32::consts::FRAC_PI_2, 1., 0.05, 40.)
                    * Mat4::look_at_rh(q, q + d, -u);
                (m, choisit(Some(m), &|l| l.porte_ombre, 0.))
            })
            .collect()
        };
        self.lampe_faite = self.lots.iter().all(|l| l.fixes.is_some());
        if copies.is_empty() {
            copies.push(bytemuck::Zeroable::zeroed());
        }
        let octets: &[u8] = bytemuck::cast_slice(&copies);
        if self.copies.size() < octets.len() as u64 {
            self.copies = c.dev.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: (octets.len() * 3 / 2) as u64 / 4 * 4,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        c.queue.write_buffer(&self.copies, 0, octets);
        for (k, m) in soleils.iter().chain(faces.iter().map(|f| &f.0)).enumerate() {
            c.queue
                .write_buffer(&self.soleils[k].0, 0, bytemuck::bytes_of(m));
        }
        let net = p.scene.nettete.as_ref();
        let sur = net.and_then(|n| n.sur).map_or(oeil.ta, Vec3::from);
        let mut fin = Fin {
            ecran: Vec4::new(
                self.l as f32,
                self.h as f32,
                t,
                net.map_or(0., |n| n.flou.unwrap_or(1.).clamp(0., 3.)),
            ),
            regle: Vec4::new(
                he.exposition,
                p.scene.eclat.unwrap_or(0.6).clamp(0., 3.),
                (sur - oeil.ro).length(),
                self.h as f32 / 2. * oeil.foc,
            ),
            matrice: vp.inverse(),
            net: oeil.ro.extend(PROCHE),
        };
        c.queue
            .write_buffer(&self.fin[1], 0, bytemuck::bytes_of(&fin));
        fin.ecran.w = 0.;
        c.queue
            .write_buffer(&self.fin[0], 0, bytemuck::bytes_of(&fin));

        let n = &c.noyau;
        let mut e = c.dev.create_command_encoder(&Default::default());
        let trace = |passe: &mut wgpu::RenderPass, tr: &Tranches, images: bool| {
            passe.set_vertex_buffer(1, self.copies.slice(..));
            for (k, r) in tr {
                let lot = &self.lots[*k];
                if images {
                    passe.set_bind_group(1, &self.images[lot.image], &[]);
                }
                passe.set_vertex_buffer(0, lot.maille.s.slice(..));
                passe.set_index_buffer(lot.maille.i.slice(..), wgpu::IndexFormat::Uint32);
                passe.draw_indexed(0..lot.maille.n, 0, r.clone());
            }
        };
        let mut etapes = vec![];
        let mut heure = |e: &mut wgpu::CommandEncoder, nom: &'static str| {
            if let Some(q) = &c.chrono {
                e.write_timestamp(q, etapes.len() as u32);
                etapes.push(nom);
            }
        };
        heure(&mut e, "");
        let cibles_ombre = self
            .ombres
            .iter()
            .zip(&ombres)
            .chain(self.lampes.iter().zip(faces.iter().map(|f| &f.1)));
        for (k, (cible, tr)) in cibles_ombre.enumerate() {
            let mut q = passe(&mut e, None, Some((cible, true)));
            q.set_pipeline(&n.ombre);
            q.set_bind_group(0, &self.soleils[k].1, &[]);
            trace(&mut q, tr, false);
        }
        heure(&mut e, "ombres");
        if let Some((coul, prof)) = &self.reflet {
            let mut q = passe(&mut e, Some((coul, None)), Some((prof, true)));
            q.set_bind_group(0, &self.groupe[1], &[]);
            q.set_pipeline(&n.scene_reflet);
            trace(&mut q, &reflets, true);
            q.set_bind_group(1, &self.images[0], &[]);
            q.set_pipeline(&n.ciel_reflet);
            q.draw(0..3, 0..1);
        }
        heure(&mut e, "reflet");
        if c.niveau.creux || net.is_some() {
            {
                let mut q = passe(&mut e, None, Some((&self.prof, true)));
                q.set_bind_group(0, &self.groupe[2], &[]);
                q.set_pipeline(&n.prof);
                q.set_bind_group(1, &self.images[0], &[]);
                trace(&mut q, &vus, false);
            }
            plein(&mut e, &n.creux, &self.passes[0], &self.creux[0]);
            plein(&mut e, &n.lisse_creux, &self.passes[1], &self.creux[1]);
        }
        heure(&mut e, "creux");
        {
            let (cible, vers) = match &self.couleur_msaa {
                Some(m) => (m, Some(&self.couleur)),
                None => (&self.couleur, None),
            };
            let mut q = passe(&mut e, Some((cible, vers)), Some((&self.prof_msaa, false)));
            q.set_bind_group(0, &self.groupe[0], &[]);
            for (k, prog) in n.scene.iter().enumerate() {
                q.set_pipeline(prog);
                let part: Tranches = devant
                    .iter()
                    .filter(|(l, _)| self.lots[*l].mince == (k == 1))
                    .cloned()
                    .collect();
                trace(&mut q, &part, true);
            }
            q.set_bind_group(1, &self.images[0], &[]);
            q.set_pipeline(&n.ciel);
            q.draw(0..3, 0..1);
            if self.grains > 0 {
                q.set_pipeline(&n.grain);
                q.draw(0..4, 0..self.grains);
            }
        }
        heure(&mut e, "image");
        plein(&mut e, &n.vif, &self.passes[2], &self.halo[0]);
        plein(&mut e, &n.flou_h, &self.passes[3], &self.halo[1]);
        plein(&mut e, &n.flou_v, &self.passes[4], &self.halo[0]);
        plein(&mut e, &n.fin, &self.passes[5], &self.photo_vue);
        heure(&mut e, "finition");
        c.queue.submit([e.finish()]);
        if let Some(q) = &c.chrono {
            dit_chrono(c, q, &etapes);
        }
    }

    /// Demande les octets de l'image dessinée, au format de l'encodeur (NV12).
    pub fn envoie(&mut self, c: &Carte) {
        let large = (self.l).next_multiple_of(256);
        let lignes = self.h * 3 / 2;
        let tampon = self.libres.pop().unwrap_or_else(|| {
            c.dev.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: (large * lignes) as u64,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        let mut e = c.dev.create_command_encoder(&Default::default());
        {
            let mut q = passe(&mut e, Some((&self.plans_vue, None)), None);
            q.set_bind_group(0, &self.passes[6], &[]);
            let (l, h) = (self.l as f32, self.h as f32);
            q.set_viewport(0., 0., l, h, 0., 1.);
            q.set_pipeline(&c.noyau.y);
            q.draw(0..3, 0..1);
            q.set_viewport(0., h, l, h / 2., 0., 1.);
            q.set_pipeline(&c.noyau.uv);
            q.draw(0..3, 0..1);
        }
        e.copy_texture_to_buffer(
            self.plans.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &tampon,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(large),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: self.l,
                height: lignes,
                depth_or_array_layers: 1,
            },
        );
        let ordre = c.queue.submit([e.finish()]);
        self.attente.push_back(attend(tampon, ordre));
    }
    pub fn en_attente(&self) -> usize {
        self.attente.len()
    }
    /// L'image la plus ancienne, dès qu'elle est prête.
    pub fn recoit(&mut self, c: &Carte, vers: &mut Vec<u8>) -> Result<(), String> {
        let cadre = self.attente.pop_front().ok_or("aucune image demandée")?;
        lit(c, &cadre, self.l as usize, (self.h * 3 / 2) as usize, vers)?;
        self.libres.push(cadre.tampon);
        Ok(())
    }

    /// L'image dessinée, dans un fichier PNG ou JPEG.
    pub fn photo(&self, c: &Carte, fichier: &Path, largeur: Option<u32>) -> Result<(), String> {
        let large = (self.l * 4).next_multiple_of(256);
        let tampon = c.dev.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (large * self.h) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut e = c.dev.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            self.photo.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &tampon,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(large),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: self.l,
                height: self.h,
                depth_or_array_layers: 1,
            },
        );
        let ordre = c.queue.submit([e.finish()]);
        let mut o = vec![];
        lit(
            c,
            &attend(tampon, ordre),
            self.l as usize * 4,
            self.h as usize,
            &mut o,
        )?;
        let i = image::DynamicImage::ImageRgba8(
            image::RgbaImage::from_raw(self.l, self.h, o).expect("taille connue"),
        )
        .into_rgb8();
        let i = match largeur.filter(|l| *l < self.l) {
            Some(l) => image::imageops::resize(
                &i,
                l,
                self.h * l / self.l,
                image::imageops::FilterType::Triangle,
            ),
            None => i,
        };
        // Écrite à part puis renommée : jamais une moitié d'image.
        let genre = if fichier
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        {
            image::ImageFormat::Png
        } else {
            image::ImageFormat::Jpeg
        };
        let part = fichier.with_extension("part");
        i.save_with_format(&part, genre)
            .map_err(|e| format!("{} : {e}", fichier.display()))?;
        std::fs::rename(&part, fichier).map_err(|e| format!("{} : {e}", fichier.display()))
    }
}

fn dit_chrono(c: &Carte, q: &wgpu::QuerySet, etapes: &[&str]) {
    let n = etapes.len();
    let tampon = |u| {
        c.dev.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: n as u64 * 8,
            usage: u,
            mapped_at_creation: false,
        })
    };
    let (a, b) = (
        tampon(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
        tampon(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST),
    );
    let mut e = c.dev.create_command_encoder(&Default::default());
    e.resolve_query_set(q, 0..n as u32, &a, 0);
    e.copy_buffer_to_buffer(&a, 0, &b, 0, n as u64 * 8);
    let ordre = c.queue.submit([e.finish()]);
    let mut o = vec![];
    if lit(c, &attend(b, ordre), n * 8, 1, &mut o).is_ok() {
        let t: Vec<u64> = o
            .as_chunks::<8>()
            .0
            .iter()
            .map(|x| u64::from_le_bytes(*x))
            .collect();
        let ms =
            |a: u64, b: u64| (b.saturating_sub(a)) as f32 * c.queue.get_timestamp_period() / 1e6;
        eprintln!(
            "{}",
            (1..n)
                .map(|k| format!("{} {:.1}", etapes[k], ms(t[k - 1], t[k])))
                .collect::<Vec<_>>()
                .join("  ")
        );
    }
}

fn attend(tampon: wgpu::Buffer, ordre: wgpu::SubmissionIndex) -> Cadre {
    let (dit, pret) = mpsc::channel();
    tampon.map_async(wgpu::MapMode::Read, .., move |r| {
        let _ = dit.send(r.is_ok());
    });
    Cadre {
        tampon,
        pret,
        ordre,
    }
}
fn lit(
    c: &Carte,
    cadre: &Cadre,
    utile: usize,
    lignes: usize,
    vers: &mut Vec<u8>,
) -> Result<(), String> {
    loop {
        if let Ok(ok) = cadre.pret.try_recv() {
            if ok {
                break;
            } else {
                return Err("la carte graphique n'a pas rendu l'image".into());
            }
        }
        c.dev
            .poll(wgpu::PollType::Wait {
                submission_index: Some(cadre.ordre.clone()),
                timeout: None,
            })
            .map_err(|e| format!("carte graphique : {e}"))?;
    }
    {
        let vue = cadre
            .tampon
            .get_mapped_range(..)
            .map_err(|e| format!("carte graphique : {e}"))?;
        let large = vue.len() / lignes;
        vers.clear();
        vers.reserve(utile * lignes);
        for y in 0..lignes {
            vers.extend_from_slice(&vue[y * large..y * large + utile]);
        }
    }
    cadre.tampon.unmap();
    Ok(())
}

fn passe<'a>(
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
fn plein(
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

fn exemplaire(m: glam::Affine3A, g: Vec3, mats: [u32; 4], hasard: f32) -> Exemplaire {
    let m = Mat4::from(m) * Mat4::from_scale(g);
    let e = vec3(
        m.x_axis.truncate().length(),
        m.y_axis.truncate().length(),
        m.z_axis.truncate().length(),
    );
    Exemplaire {
        m: [m.row(0).into(), m.row(1).into(), m.row(2).into()],
        mats,
        ech: e.extend(hasard).into(),
    }
}
fn places(
    p: &Prete,
    o: &Objet,
    lot: &Lot,
    forme: usize,
    sur: usize,
    t: f32,
) -> Vec<(Exemplaire, Vec3, f32)> {
    p.places(o, t)
        .into_iter()
        .filter(|q| sur < 2 || q.no * 7 % 11 % sur == forme)
        .map(|q| {
            let e = exemplaire(q.m, lot.grosseur, lot.mats, q.hasard);
            let m = Mat4::from(q.m) * Mat4::from_scale(lot.grosseur);
            (
                e,
                m.transform_point3(lot.maille.centre),
                lot.maille.rayon * e.ech[0].max(e.ech[1]).max(e.ech[2]),
            )
        })
        .collect()
}
/// De combien grossir une forme pour lui donner la taille demandée, en mètres.
fn grosseur(o: &Objet, haut: Vec3, un: bool) -> Vec3 {
    let haut = if un {
        Vec3::ONE
    } else {
        haut.max(Vec3::splat(1e-3))
    };
    match &o.taille {
        Some(UnOu::Un(h)) => Vec3::splat(h / haut.y),
        Some(UnOu::Plusieurs(v)) => Vec3::from(*v) / haut,
        None => Vec3::splat(1. / if haut.y > 1.3 { 1. } else { haut.y }),
    }
}

/// Le fond de studio : un sol qui remonte en arrondi, sans ligne d'horizon.
fn cyclo() -> Maille {
    let mut m = Maille::default();
    let (l, avant, arriere, r, haut) = (120., 60., -4., 5., 60.);
    let mut prof: Vec<(f32, f32, Vec3)> = vec![(avant, 0., Vec3::Y), (arriere, 0., Vec3::Y)];
    prof.extend(
        (1..=24)
            .map(|k| (k as f32 / 24. * std::f32::consts::FRAC_PI_2).sin_cos())
            .map(|(s, c)| (arriere - r * s, r - r * c, vec3(0., c, s))),
    );
    prof.push((arriere - r, haut, Vec3::Z));
    for (z, y, n) in &prof {
        for x in [-l, l] {
            m.sommet(vec3(x, *y, *z), *n, Vec2::ZERO, 0);
        }
    }
    for k in 0..prof.len() as u32 - 1 {
        let a = k * 2;
        m.i.extend([a, a + 1, a + 3, a, a + 3, a + 2]);
    }
    m
}

/// Neige, poussière, braises, pluie : combien de grains, et comment ils tombent.
fn atmosphere(p: &Prete) -> (Matiere, u32) {
    let (genre, force, boite, vit, erre, taille, n) = match p.scene.atmosphere.as_deref() {
        Some("neige") => (
            0.,
            0.9,
            [26., 14., 26.],
            [0.25, -1.1, 0.1],
            0.35,
            0.028,
            5000,
        ),
        Some("poussiere") => (
            1.,
            0.16,
            [16., 8., 16.],
            [0.12, 0.02, 0.05],
            0.4,
            0.010,
            900,
        ),
        Some("braises") => (2., 0.95, [14., 9., 14.], [0.15, 0.85, 0.], 0.5, 0.012, 700),
        Some("pluie") => (3., 0.16, [22., 14., 22.], [0.7, -11., 0.], 0., 0.006, 6000),
        _ => return (bytemuck::Zeroable::zeroed(), 0),
    };
    let o: Oeil = p.oeil(0.);
    let d = (o.ta - o.ro).normalize_or(Vec3::NEG_Z);
    (
        Matiere {
            a: [force, 0., 0., genre],
            b: [boite[0], boite[1], boite[2], 0.],
            c: [vit[0], vit[1], vit[2], erre],
            d: [d.x, 0., d.z, taille],
        },
        n,
    )
}

/// La boîte de lumière qui couvre une tranche de ce que voit la caméra, calée sur la grille pour ne pas scintiller.
fn cascade(o: &Oeil, ouvert: f32, rapport: f32, a: f32, b: f32, soleil: Vec3, cote: f32) -> Mat4 {
    let f = (o.ta - o.ro).normalize();
    let (th, tl) = ((ouvert / 2.).tan(), (ouvert / 2.).tan() * rapport);
    let k = 1. + th * th + tl * tl;
    // La plus petite boule qui contient la tranche.
    let z = ((a + b) / 2. * k).min(b);
    let r = ((b - z).powi(2) + (k - 1.) * b * b).sqrt().max(1.);
    let r = (r * 4.).ceil() / 4.;
    let c = o.ro + f * z;
    let v = Mat4::look_at_rh(
        Vec3::ZERO,
        -soleil,
        if soleil.y.abs() > 0.98 {
            Vec3::Z
        } else {
            Vec3::Y
        },
    );
    let pas = 2. * r / cote;
    let q = v.transform_point3(c);
    let q = vec3((q.x / pas).round() * pas, (q.y / pas).round() * pas, q.z);
    let recul = 160.;
    Mat4::orthographic_rh(
        q.x - r,
        q.x + r,
        q.y - r,
        q.y + r,
        -q.z - r - recul,
        -q.z + r + 20.,
    ) * v
}
fn plans_de(m: Mat4) -> [Vec4; 5] {
    let l = [m.row(0), m.row(1), m.row(2), m.row(3)];
    [l[3] + l[0], l[3] - l[0], l[3] + l[1], l[3] - l[1], l[2]]
        .map(|p| p / p.truncate().length().max(1e-6))
}
