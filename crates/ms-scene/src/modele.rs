//! Ce qui vient de fichiers : images et modèles glTF (Blender, Sketchfab…).
use crate::maille::Maille;
use crate::matiere::Matiere;
use glam::{vec2, vec3, Mat4, Vec3};
use std::path::Path;

pub struct Image {
    pub l: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

pub fn image(chemin: &Path, max: u32) -> Result<Image, String> {
    let i = image::ImageReader::open(chemin)
        .and_then(|r| r.with_guessed_format())
        .map_err(|e| format!("image {} : {e}", chemin.display()))?;
    let i = i
        .decode()
        .map_err(|e| format!("image {} : {e}", chemin.display()))?;
    let i = if i.width().max(i.height()) > max {
        i.resize(max, max, image::imageops::FilterType::Triangle)
    } else {
        i
    };
    Ok(Image {
        l: i.width(),
        h: i.height(),
        rgba: i.into_rgba8().into_raw(),
    })
}

/// Un morceau de modèle : ses triangles, sa matière, son image.
pub struct Morceau {
    pub maille: Maille,
    pub matiere: Matiere,
    pub image: Option<Image>,
}

/// Un modèle posé au sol, centré, haut de 1 : « taille » le remet à l'échelle.
pub fn modele(chemin: &Path) -> Result<Vec<Morceau>, String> {
    let (doc, tampons, images) =
        gltf::import(chemin).map_err(|e| format!("modèle {} : {e}", chemin.display()))?;
    let mut out: Vec<Morceau> = vec![];
    fn suit(
        n: gltf::Node,
        m: Mat4,
        tampons: &[gltf::buffer::Data],
        images: &[gltf::image::Data],
        out: &mut Vec<Morceau>,
    ) {
        let m = m * Mat4::from_cols_array_2d(&n.transform().matrix());
        for p in n
            .mesh()
            .into_iter()
            .flat_map(|x| x.primitives().collect::<Vec<_>>())
        {
            if p.mode() != gltf::mesh::Mode::Triangles {
                continue;
            }
            let l = p.reader(|b| tampons.get(b.index()).map(|d| &d.0[..]));
            let Some(points) = l.read_positions() else {
                continue;
            };
            let points: Vec<Vec3> = points.map(|p| m.transform_point3(p.into())).collect();
            let i: Vec<u32> = l.read_indices().map_or_else(
                || (0..points.len() as u32).collect(),
                |i| i.into_u32().collect(),
            );
            let nm = m.inverse().transpose();
            let normales: Vec<Vec3> = match l.read_normals() {
                Some(n) => n
                    .map(|n| nm.transform_vector3(n.into()).normalize_or(Vec3::Y))
                    .collect(),
                None => {
                    let mut n = vec![Vec3::ZERO; points.len()];
                    for t in i.as_chunks::<3>().0 {
                        let f = (points[t[1] as usize] - points[t[0] as usize])
                            .cross(points[t[2] as usize] - points[t[0] as usize]);
                        t.iter().for_each(|k| n[*k as usize] += f);
                    }
                    n.into_iter().map(|n| n.normalize_or(Vec3::Y)).collect()
                }
            };
            let uv: Vec<[f32; 2]> = l
                .read_tex_coords(0)
                .map(|u| u.into_f32().collect())
                .unwrap_or_default();
            let mut maille = Maille {
                i,
                ..Default::default()
            };
            for (k, p) in points.iter().enumerate() {
                let u = uv.get(k).copied().unwrap_or_default();
                maille.sommet(*p, normales[k], vec2(u[0], 1. - u[1]), 0);
            }
            let mat = p.material();
            let pbr = mat.pbr_metallic_roughness();
            let c = pbr.base_color_factor();
            let (metal, rugueux) = (pbr.metallic_factor(), pbr.roughness_factor());
            let image = pbr
                .base_color_texture()
                .and_then(|t| images.get(t.texture().source().index()))
                .and_then(rgba);
            let genre = if image.is_some() {
                9.
            } else if metal > 0.6 {
                4.
            } else {
                0.
            };
            let lueur = mat.emissive_factor().iter().copied().fold(0., f32::max);
            let matiere = Matiere {
                a: [c[0], c[1], c[2], genre],
                b: [c[0], c[1], c[2], 1.],
                c: [
                    (1. - rugueux) * 0.8,
                    10. + (1. - rugueux) * 120.,
                    0.05,
                    lueur,
                ],
                d: [
                    if metal > 0.6 {
                        0.85
                    } else {
                        (1. - rugueux) * 0.12
                    },
                    0.,
                    0.,
                    0.,
                ],
            };
            out.push(Morceau {
                maille,
                matiere,
                image,
            });
        }
        for e in n.children() {
            suit(e, m, tampons, images, out);
        }
    }
    let scene = doc
        .default_scene()
        .or_else(|| doc.scenes().next())
        .ok_or_else(|| format!("modèle {} : aucune scène dedans", chemin.display()))?;
    for n in scene.nodes() {
        suit(n, Mat4::IDENTITY, &tampons, &images, &mut out);
    }
    if out.is_empty() {
        return Err(format!(
            "modèle {} : aucun triangle dedans",
            chemin.display()
        ));
    }
    let (bas, haut) = out
        .iter()
        .map(|m| m.maille.bornes())
        .fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, b| {
            (a.0.min(b.0), a.1.max(b.1))
        });
    let k = 1. / (haut.y - bas.y).max(1e-4);
    let pied = vec3((bas.x + haut.x) / 2., bas.y, (bas.z + haut.z) / 2.);
    out.iter_mut()
        .flat_map(|m| &mut m.maille.s)
        .for_each(|s| s.p = ((Vec3::from(s.p) - pied) * k).into());
    Ok(out)
}

fn rgba(d: &gltf::image::Data) -> Option<Image> {
    use gltf::image::Format::*;
    let n = match d.format {
        R8 => 1,
        R8G8 => 2,
        R8G8B8 => 3,
        R8G8B8A8 => 4,
        _ => return None,
    };
    let rgba = d
        .pixels
        .chunks_exact(n)
        .flat_map(|p| match n {
            1 | 2 => [p[0], p[0], p[0], 255],
            3 => [p[0], p[1], p[2], 255],
            _ => [p[0], p[1], p[2], p[3]],
        })
        .collect();
    Some(Image {
        l: d.width,
        h: d.height,
        rgba,
    })
}
