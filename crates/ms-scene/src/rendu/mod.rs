//! La carte graphique : ombres, reflet, creux, lumière, finition, puis les octets que l'encodeur attend.
use crate::formes::{self, FORMES};
use crate::maille::{Maille, Sommet};
use crate::matiere::{couleur, Matiere};
use crate::modele::{self, Image};
use crate::nuee;
use crate::scene::{Nuee, Objet, Oeil, Prete, UnOu};
use glam::{vec2, vec3, Mat4, Vec2, Vec3, Vec4};
use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::mpsc;
use wgpu::util::DeviceExt;

mod carte;
mod lecture;
mod noyau;
mod objets;
mod outils;
mod ouverture;
mod passes;
mod vue;
use lecture::*;
use objets::*;
use outils::*;
use vue::*;

const PROF: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const PHOTO: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const SOMME: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const MOYENNE: wgpu::BlendComponent = wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::Constant,
    dst_factor: wgpu::BlendFactor::One,
    operation: wgpu::BlendOperation::Add,
};
/// Au plus tant d'images pour en faire une floue, et tant de pixels entre deux.
const PARTS: u32 = 10;
/// Pixels drawn at most in one submission, one full HD picture with all its instants: Windows stops a card that works two seconds without a break.
const POINTS_ENVOI: u32 = PARTS * 1920 * 1080;
const PAS_FLOU: f32 = 7.;
const PROCHE: f32 = 0.08;
const NB_MATIERES: usize = crate::scene::MAX_MATERIALS + 1;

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
    /// Les programmes de la carte, un jeu par finesse de couleur et par éclairage : préparés quand une scène les demande.
    noyaux: HashMap<(wgpu::TextureFormat, bool), std::rc::Rc<Noyau>>,
    noyau: Option<std::rc::Rc<Noyau>>,
    studio: bool,
    mailles: HashMap<String, std::rc::Rc<MailleGpu>>,
    nuees: HashMap<String, ProgrammeNuee>,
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
    verre: wgpu::RenderPipeline,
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
    /// Les octets de l'encodeur.
    nv12: wgpu::ComputePipeline,
    go_nv12: wgpu::BindGroupLayout,
    part: wgpu::RenderPipeline,
    descend: wgpu::RenderPipeline,
    monte: wgpu::RenderPipeline,
    gn: wgpu::BindGroupLayout,
    cn: wgpu::PipelineLayout,
    /// Des points : ce que lit leur dessin, puis ce qu'écrit leur calcul.
    gp: wgpu::BindGroupLayout,
    cp: wgpu::PipelineLayout,
    gc: wgpu::BindGroupLayout,
    cc: wgpu::PipelineLayout,
    gd: wgpu::BindGroupLayout,
    une_profondeur: wgpu::RenderPipeline,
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
    fond: [Vec4; 3],
    studio: Vec4,
    nombre: Vec4,
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Fin {
    ecran: Vec4,
    regle: Vec4,
    matrice: Mat4,
    net: Vec4,
    plus: Vec4,
    /// Le grain et l'ombre des bords, 1 pour ce que le moteur fait d'office.
    film: Vec4,
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Exemplaire {
    m: [[f32; 4]; 3],
    mats: [u32; 4],
    ech: [f32; 4],
}

/// Où une nuée se dessine : dans l'image lissée, après elle, ou seule quand aucun objet ne peut la cacher.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    Melee,
    Apres,
    Seule,
}
/// Le dessin d'une nuée, et le calcul de ses points quand elle en a.
#[derive(Clone)]
struct ProgrammeNuee {
    dessin: std::rc::Rc<wgpu::RenderPipeline>,
    calcul: Option<std::rc::Rc<wgpu::ComputePipeline>>,
}
/// Les points dessinés après l'image lissée, un échantillon par pixel. La profondeur, seulement s'il y a des objets devant lesquels passer.
struct Apart {
    prof: Option<(wgpu::TextureView, wgpu::BindGroup)>,
}

/// Une nuée sur la carte.
struct NueeGpu {
    prog: ProgrammeNuee,
    /// Où le calcul range les points.
    calcul: Option<wgpu::BindGroup>,
    regle: wgpu::Buffer,
    groupe: wgpu::BindGroup,
    couleurs: [Vec3; 2],
    lus: u32,
    /// Le rang de chaque motif dans `MOTIFS`.
    motifs: Vec<f32>,
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct EtatGpu {
    monde: Mat4,
    vp: Mat4,
    b: Vec4,
    c: Vec4,
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct RegleNuee {
    e: [EtatGpu; 2],
    c1: Vec4,
    c2: Vec4,
    a: Vec4,
    d: Vec4,
    n: Vec4,
    f: Vec4,
    motifs: Vec4,
    trous: Vec4,
    p: Vec4,
    params: [[f32; 4]; 4],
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
    verre: bool,
}
type Tranches = Vec<(usize, std::ops::Range<u32>)>;

struct Cadre {
    tampon: wgpu::Buffer,
    pret: mpsc::Receiver<bool>,
    ordre: wgpu::SubmissionIndex,
}

/// Les lumières de l'image, de plus en plus petites : leur somme fait un halo rond et large.
struct GrandHalo {
    tailles: Vec<wgpu::TextureView>,
    lit: Vec<wgpu::BindGroup>,
}

/// Une scène ouverte sur la carte, à une taille donnée.
pub struct Atelier {
    pub l: u32,
    pub h: u32,
    p: Prete,
    lots: Vec<Lot>,
    /// Lots with the same mesh and picture, drawn in one order. The material travels with each copy.
    groupes: Vec<Vec<usize>>,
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
    lampes_dites: Vec<(Vec3, Vec3, f32, Option<String>)>,
    prof_msaa: wgpu::TextureView,
    couleur_msaa: Option<wgpu::TextureView>,
    couleur: wgpu::TextureView,
    prof: wgpu::TextureView,
    reflet: Option<(wgpu::TextureView, wgpu::TextureView)>,
    creux: [wgpu::TextureView; 2],
    halo: [wgpu::TextureView; 2],
    grand_halo: Option<GrandHalo>,
    /// Force des reflets de studio, rayon du sol poli, son centre.
    studio: Vec4,
    photo: wgpu::Texture,
    photo_vue: wgpu::TextureView,
    calque: wgpu::Texture,
    calque_vide: bool,
    /// Ce qui part à l'encodeur, et de quoi le calculer.
    octets: wgpu::Buffer,
    octets_groupe: wgpu::BindGroup,
    passes: Vec<wgpu::BindGroup>,
    miroir: Option<f32>,
    grains: u32,
    attente: VecDeque<Cadre>,
    libres: Vec<wgpu::Buffer>,
    nuees: Vec<NueeGpu>,
    apart: Option<Apart>,
    /// Où s'ajoutent les images d'une même pose, et de quoi finir l'image depuis là.
    somme: Option<(wgpu::TextureView, [wgpu::BindGroup; 2])>,
    /// In how many pieces the path of a point would be cut if hidden objects still counted: its brightness follows them.
    morceaux: f32,
    /// Carries the values of each instant inside the orders, so that one submission holds the whole picture.
    porteur: wgpu::util::StagingBelt,
    /// Orders written, not sent yet.
    prets: Vec<wgpu::CommandBuffer>,
    /// Images par seconde du film : la durée d'une pose en dépend.
    pub ips: f32,
}
