//! Rend l'image dessinée : les octets de l'encodeur, une photo, le calque posé dessus.
use super::*;

impl Atelier {
    /// Quatre octets par point, rouge d'abord, transparence non multipliée : rien à déballer.
    pub fn calque_brut(&mut self, c: &Carte, octets: &[u8]) -> Result<(), String> {
        let attendu = (self.l * self.h * 4) as usize;
        if octets.len() != attendu {
            return Err(format!(
                "calque : {} octets au lieu de {attendu}",
                octets.len()
            ));
        }
        self.calque_vide = false;
        self.pose_calque(c, octets);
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
        self.pose_calque(c, &o);
        Ok(())
    }

    fn pose_calque(&self, c: &Carte, octets: &[u8]) {
        let (l, h) = (self.l, self.h);
        c.queue.write_texture(
            self.calque.as_image_copy(),
            octets,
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
    }

    /// Demande les octets de l'image dessinée, au format de l'encodeur (NV12).
    pub fn envoie(&mut self, c: &Carte) {
        let tampon = self.libres.pop().unwrap_or_else(|| {
            c.dev.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: self.octets.size(),
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        let mut e = c.dev.create_command_encoder(&Default::default());
        {
            let mut q = e.begin_compute_pass(&Default::default());
            q.set_bind_group(0, &self.octets_groupe, &[]);
            q.set_pipeline(&c.noyau().nv12);
            q.dispatch_workgroups(self.l.div_ceil(32), self.h.div_ceil(16), 1);
        }
        e.copy_buffer_to_buffer(&self.octets, 0, &tampon, 0, self.octets.size());
        let ordre = c.queue.submit(self.prets.drain(..).chain([e.finish()]));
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
    /// Une seconde en grand, ou plusieurs côte à côte, dans l'ordre de lecture.
    pub fn planche(&mut self, c: &Carte, instants: &[f32], fichier: &Path) -> Result<(), String> {
        if let [t] = instants {
            self.dessine(c, *t);
            return self.photo(c, fichier, None);
        }
        let colonnes = (instants.len() as f32).sqrt().ceil() as u32;
        let rangs = (instants.len() as u32).div_ceil(colonnes);
        let l = 1920.min(self.l * colonnes) / colonnes;
        let h = self.h * l / self.l;
        let mut tout = image::RgbImage::new(l * colonnes, h * rangs);
        for (k, t) in (0..).zip(instants) {
            self.dessine(c, *t);
            let (i, _) = self.lue(c, Some(l))?;
            image::imageops::replace(
                &mut tout,
                &i,
                (k % colonnes * l) as i64,
                (k / colonnes * h) as i64,
            );
        }
        range(&tout, fichier)
    }
    pub fn photo(&mut self, c: &Carte, fichier: &Path, largeur: Option<u32>) -> Result<(), String> {
        let (img, _) = self.lue(c, largeur)?;
        range(&img, fichier)
    }
    /// Saves the last rendered image and returns the fraction of blown-out white pixels (`r,g,b >= 252`).
    pub fn photo_avec_stats(
        &mut self,
        c: &Carte,
        fichier: &Path,
        largeur: Option<u32>,
    ) -> Result<f32, String> {
        let (img, blown) = self.lue(c, largeur)?;
        range(&img, fichier)?;
        Ok(blown)
    }
    /// La dernière image dessinée, à la largeur demandée, et la fraction de pixels blancs saturés.
    fn lue(&mut self, c: &Carte, largeur: Option<u32>) -> Result<(image::RgbImage, f32), String> {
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
        let ordre = c.queue.submit(self.prets.drain(..).chain([e.finish()]));
        let mut o = vec![];
        lit(
            c,
            &attend(tampon, ordre),
            self.l as usize * 4,
            self.h as usize,
            &mut o,
        )?;
        let total = (self.l as u64 * self.h as u64).max(1);
        let blown_count = o
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px| px[0] >= 252 && px[1] >= 252 && px[2] >= 252)
            .count() as u64;
        let blown = blown_count as f32 / total as f32;
        let i = image::DynamicImage::ImageRgba8(
            image::RgbaImage::from_raw(self.l, self.h, o).expect("taille connue"),
        )
        .into_rgb8();
        let img = match largeur.filter(|l| *l < self.l) {
            Some(l) => image::imageops::resize(
                &i,
                l,
                self.h * l / self.l,
                image::imageops::FilterType::Triangle,
            ),
            None => i,
        };
        Ok((img, blown))
    }
}
/// Écrite à part puis renommée : jamais une moitié d'image.
fn range(i: &image::RgbImage, fichier: &Path) -> Result<(), String> {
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

pub(super) fn dit_chrono(c: &Carte, q: &wgpu::QuerySet, etapes: &[&str]) {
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
        // A picture made of several instants: the total of each step.
        let mut somme: Vec<(&str, f32)> = vec![];
        for k in 1..n {
            let d = ms(t[k - 1], t[k]);
            match somme.iter_mut().find(|s| s.0 == etapes[k]) {
                Some(s) => s.1 += d,
                None => somme.push((etapes[k], d)),
            }
        }
        somme.push(("total", ms(t[0], t[n - 1])));
        eprintln!(
            "{}",
            somme
                .iter()
                .map(|(n, d)| format!("{n} {d:.1}"))
                .collect::<Vec<_>>()
                .join("  ")
        );
    }
}

pub(super) fn attend(tampon: wgpu::Buffer, ordre: wgpu::SubmissionIndex) -> Cadre {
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
pub(super) fn lit(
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
