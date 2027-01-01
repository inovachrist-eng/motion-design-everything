//! Ouvre une scène : sol, objets, nuées, lampes et images de travail.
use super::*;

impl Atelier {
    pub fn ouvre(
        c: &mut Carte,
        mut p: Prete,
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
        let studio = p.scene.reflets() > 0.;
        let nuees = p.scene.nuees.iter().flatten().count() > 0;
        // Des reflets demandés sont faits pour des plans soignés : couleurs fines et grand halo. D'office, la version légère suffit.
        let soigne = nuees || p.scene.reflets.is_some_and(|r| r > 0.);
        c.prepare(soigne, studio);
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
        let mut images = vec![c.groupe_image(&c.noyau().blanc)];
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
                    verre: false,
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
            if let Some(t) = teinte.filter(|_| {
                matches!(p.scene.lieu.as_deref(), None | Some("vide")) || sol == "studio"
            }) {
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
                if p.immobile(&p.objets[no]) {
                    lot.fixes = Some(places(&p, &p.objets[no], lot, forme, sur, 0.));
                }
            }
        }

        // Des points qui ne font qu'ajouter de la lumière se dessinent à part, sauf s'il faut les voir à travers un verre ou un voile.
        let apart = !lots.iter().any(|l| l.verre)
            && p.scene.nuees.iter().flatten().all(|n| match n.genre() {
                "points" => true,
                "plaque" => false,
                _ => n.plein() || n.opaque.unwrap_or(0.) <= 0.,
            });
        let cachee = !lots.is_empty()
            || p.scene
                .nuees
                .iter()
                .flatten()
                .any(|n| n.genre() != "points");
        if let Some(liste) = p.scene.nuees.as_mut() {
            for (k, n) in liste.iter_mut().enumerate() {
                if let Some(code) = &n.code {
                    if code.contains("@include") {
                        n.code = Some(
                            nuee::resoudre_includes(code, dossier)
                                .map_err(|e| format!("nuees[{k}] : {e}"))?,
                        );
                    }
                }
            }
        }
        let mut nuees = vec![];
        for (k, n) in p.scene.nuees.iter().flatten().enumerate() {
            let dit = |e: String| format!("nuees[{k}] : {e}");
            let lus = match &n.image {
                Some(f) => {
                    let i = modele::image(&dossier.join(f), niveau.image).map_err(dit)?;
                    nuee::points_d_image(&i, n.nombre()).map_err(dit)?
                }
                None => match n.donnees.as_deref() {
                    Some(data) if !data.is_empty() => data
                        .chunks(4)
                        .map(|chunk| {
                            let mut v = [0f32; 4];
                            for (dst, src) in v.iter_mut().zip(chunk) {
                                *dst = *src;
                            }
                            v
                        })
                        .collect(),
                    _ => vec![[0.; 4]],
                },
            };
            let en_points = n.genre() == "points";
            let prog = c.programme_nuee(
                n,
                match (apart && en_points, cachee) {
                    (false, _) => Place::Melee,
                    (_, true) => Place::Apres,
                    _ => Place::Seule,
                },
            );
            let regle = c.dev.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: size_of::<RegleNuee>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let points = c.dev.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&lus),
                usage: wgpu::BufferUsages::STORAGE,
            });
            let lies = |layout, entries: &[wgpu::BindGroupEntry]| {
                c.dev.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout,
                    entries,
                })
            };
            let r = lie(0, regle.as_entire_binding());
            let l = lie(1, points.as_entire_binding());
            let (groupe, calcul) = if en_points {
                let faits = c.dev.create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size: n.nombre() as u64 * 32,
                    usage: wgpu::BufferUsages::STORAGE,
                    mapped_at_creation: false,
                });
                (
                    lies(
                        &c.noyau().gp,
                        &[r.clone(), lie(3, faits.as_entire_binding())],
                    ),
                    Some(lies(
                        &c.noyau().gc,
                        &[r, l, lie(2, faits.as_entire_binding())],
                    )),
                )
            } else {
                (lies(&c.noyau().gn, &[r, l]), None)
            };
            nuees.push(NueeGpu {
                prog,
                calcul,
                regle,
                groupe,
                couleurs: n.couleurs().map_err(dit)?,
                lus: lus.len() as u32,
                motifs: n
                    .motifs()
                    .iter()
                    .map(|m| nuee::MOTIFS.iter().position(|x| x == m).unwrap_or(0) as f32)
                    .collect(),
            });
        }
        let (genre, grains) = atmosphere(&p);
        mats.resize(NB_MATIERES, bytemuck::Zeroable::zeroed());
        mats[NB_MATIERES - 1] = genre;
        let dev = &c.dev;
        let n = c.noyau();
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
            if k >= crate::scene::MAX_LIGHTS {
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
                l.suit.clone(),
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
        let prof_msaa = v(&texture(dev, l, h, PROF, niveau.lissage, CIBLE));
        let apart = (apart && nuees.iter().any(|n| n.calcul.is_some())).then(|| Apart {
            prof: cachee.then(|| {
                let seule = v(&texture(
                    dev,
                    l,
                    h,
                    PROF,
                    1,
                    wgpu::TextureUsages::RENDER_ATTACHMENT,
                ));
                let g = dev.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &n.gd,
                    entries: &[lie(0, wgpu::BindingResource::TextureView(&prof_msaa))],
                });
                (seule, g)
            }),
        });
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
        let halos: Vec<_> = (2..if soigne { 9 } else { 2 })
            .map(|k| v(&texture(dev, l >> k, h >> k, c.hdr, 1, CIBLE)))
            .collect();
        let photo = texture(dev, l, h, PHOTO, 1, CIBLE | wgpu::TextureUsages::COPY_SRC);
        let calque = texture(
            dev,
            l,
            h,
            PHOTO,
            1,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        );
        let (couleur_v, photo_vue, calque_v) = (v(&couleur_t), v(&photo), v(&calque));
        let octets = dev.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (l.next_multiple_of(4) * h * 3 / 2) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let octets_groupe = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &n.go_nv12,
            entries: &[
                lie(0, wgpu::BindingResource::TextureView(&photo_vue)),
                lie(1, octets.as_entire_binding()),
            ],
        });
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
        let halo_vu = halos.first().unwrap_or(&halo[0]);
        let passes = vec![
            etape(&fin[0], b, b, b, &prof),
            etape(&fin[0], &creux[0], b, b, &prof),
            etape(&fin[0], &couleur_v, b, b, pv),
            etape(&fin[0], &halo[0], b, b, pv),
            etape(&fin[0], &halo[1], b, b, pv),
            etape(&fin[1], &couleur_v, halo_vu, &calque_v, &prof),
        ];
        let somme = (p.scene.flou_mouvement.unwrap_or(0.) > 0.).then(|| {
            let s = v(&texture(dev, l, h, SOMME, 1, CIBLE));
            let g = [
                etape(&fin[0], &s, b, b, pv),
                etape(&fin[1], &s, halo_vu, &calque_v, &prof),
            ];
            (s, g)
        });
        let grand_halo = soigne.then(|| GrandHalo {
            lit: halos.iter().map(|t| etape(&fin[0], t, b, b, pv)).collect(),
            tailles: halos,
        });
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
        let ensembles = super::objets::groupes(&lots);
        Ok(Atelier {
            l,
            h,
            lots,
            groupes: ensembles,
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
            grand_halo,
            studio: Vec4::new(
                p.scene.reflets().clamp(0., 4.),
                (vise.ro - vise.ta).length().max(1.) * 2.2,
                vise.ta.x,
                vise.ta.z,
            ),
            photo,
            photo_vue,
            calque,
            calque_vide: true,
            octets,
            octets_groupe,
            passes,
            miroir,
            grains,
            attente: VecDeque::new(),
            libres: vec![],
            nuees,
            apart,
            somme,
            morceaux: 1.,
            porteur: wgpu::util::StagingBelt::new(dev.clone(), 1 << 20),
            prets: vec![],
            ips: 30.,
            p,
            copies: tampon(80 * 1024, wgpu::BufferUsages::VERTEX),
            ombres: couches(&ombres, 3),
            lampes: cube.as_ref().map(|t| couches(t, 6)).unwrap_or_default(),
        })
    }
}
