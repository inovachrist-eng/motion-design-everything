@group(1) @binding(0) var image: texture_2d<f32>;

struct Entree {
  @location(0) p: vec3f, @location(1) n: vec3f, @location(2) uv: vec2f, @location(3) ao: f32, @location(4) m: u32,
  @location(5) m0: vec4f, @location(6) m1: vec4f, @location(7) m2: vec4f, @location(8) mats: vec4u, @location(9) ech: vec4f,
};
struct Sortie {
  @builtin(position) clip: vec4f,
  @location(0) wp: vec3f, @location(1) n: vec3f, @location(2) lp: vec3f, @location(3) ln: vec3f, @location(4) uva: vec3f,
  @location(7) sens: vec3f, @location(5) @interpolate(flat, either) mat: u32, @location(6) @interpolate(flat, either) hasard: f32,
};
fn pose(e: Entree) -> vec3f { let p = vec4f(e.p, 1.); return vec3f(dot(e.m0, p), dot(e.m1, p), dot(e.m2, p)); }
fn vent(w: vec3f, mat: u32, v: f32, h: f32) -> vec3f {
  let s = M[mat].d.y; if (s <= 0.) { return w; }
  let t = V.ro.w; let k = s * v * v;
  return w + vec3f(sin(t * 1.7 + w.x * .35 + h * 6.) + .4 * sin(t * 4.1 + w.z * 1.3), 0., .5 * cos(t * 1.3 + w.z * .4 + h * 4.)) * k;
}
@vertex fn vs(e: Entree) -> Sortie {
  var s: Sortie;
  s.mat = e.mats[e.m]; s.hasard = e.ech.w;
  s.wp = vent(pose(e), s.mat, e.uv.y, e.ech.w);
  s.n = normalize(vec3f(dot(e.m0.xyz, e.n / (e.ech.xyz * e.ech.xyz)), dot(e.m1.xyz, e.n / (e.ech.xyz * e.ech.xyz)), dot(e.m2.xyz, e.n / (e.ech.xyz * e.ech.xyz))));
  let tl = vec3f(e.p.z, 0., -e.p.x) + vec3f(1e-5, 0., 0.); s.sens = vec3f(dot(e.m0.xyz, tl), dot(e.m1.xyz, tl), dot(e.m2.xyz, tl));
  s.lp = e.p * e.ech.xyz; s.ln = e.n; s.uva = vec3f(e.uv, e.ao);
  s.clip = V.vp * vec4f(s.wp, 1.);
  return s;
}
@vertex fn vsProfondeur(e: Entree) -> @builtin(position) vec4f { return V.vp * vec4f(vent(pose(e), e.mats[e.m], e.uv.y, e.ech.w), 1.); }

fn ombreSoleil(wp: vec3f, n: vec3f, dist: f32) -> f32 {
  var c = 2; if (dist < V.coupes.x) { c = 0; } else if (dist < V.coupes.y) { c = 1; }
  if (dist > V.coupes.z) { return 1.; }
  let e = V.coupes.w * select(select(9., 3., c == 1), 1., c == 0);
  let q = V.soleil[c] * vec4f(wp + n * (.02 + dist * .0009), 1.);
  let uv = q.xy * vec2f(.5, -.5) + .5;
  let d = 1. / vec2f(textureDimensions(ombres));
  var s = 0.;
  s += textureSampleCompareLevel(ombres, compare, uv + d * vec2f(-.9, -.4), c, q.z) + textureSampleCompareLevel(ombres, compare, uv + d * vec2f(.4, -.9), c, q.z);
  s += textureSampleCompareLevel(ombres, compare, uv + d * vec2f(.9, .4), c, q.z) + textureSampleCompareLevel(ombres, compare, uv + d * vec2f(-.4, .9), c, q.z);
  return mix(s * .25, 1., S(V.coupes.z * .85, V.coupes.z, dist));
}
fn ombreLamp(wp: vec3f, n: vec3f) -> f32 {
  if (V.miroir.w < .5) { return 1.; }
  let d = wp + n * .03 - V.lampP[0].xyz; let a = abs(d); let z = max(a.x, max(a.y, a.z));
  let f = 40.; let e = .05;
  return textureSampleCompareLevel(ombreLampe, compare, d, f / (f - e) - f * e / ((f - e) * z) - .0004);
}
fn fenetres(w: vec2f, g0: f32) -> vec3f {
  let g = w * vec2f(.62, .36); let c = floor(g); let f = fract(g);
  let h = h2(c + g0 * 173.);
  let on = step(.52, h) * step(1.4, w.y);
  let s = S(.16, .22, f.x) * S(.86, .80, f.x) * S(.20, .26, f.y) * S(.84, .78, f.y);
  return mix(vec3f(1., .58, .24), vec3f(.62, .80, 1.), step(.86, h2(c * 3. + g0 * 90. + 40.))) * s * on * (.5 + .9 * h2(c + 91.));
}

@fragment fn fs(v: Sortie, @builtin(front_facing) avant: bool) -> @location(0) vec4f {
  let ux = dpdx(v.uva.xy); let uy = dpdy(v.uva.xy);
  if (V.miroir.y > .5 && v.wp.y < V.miroir.x - .03) { discard; }
  let m = M[v.mat];
  let rd0 = v.wp - V.ro.xyz; let dist = length(rd0); let rd = rd0 / dist; let t = V.ro.w;
  // Un sol poli s'éteint au loin : là-bas, il n'y a plus que le fond.
  if (STUDIO && M[v.mat].a.w == 14. && V.fond[0].w > .5 && length(v.wp.xz - V.studio.zw) >= V.studio.y) { return vec4f(fond(v.clip.xy / V.ecran.xy), 1.); }
  let lp = v.lp + v.hasard * 37.; let fin = m.b.w;
  var n = normalize(v.n); let genre = m.a.w;
  if (dot(n, rd) > .0 && (genre == 9. || genre == 11. || genre == 13. || genre == 10.)) { n = -n; }
  let n0 = n;
  // La face, pour dessiner des assises ou des fenêtres dans le bon sens.
  let cote = abs(v.ln.x) > abs(v.ln.z);
  let plan2 = vec2f(select(lp.x, lp.z, cote), v.lp.y);
  var a = mix(m.a.rgb, m.b.rgb, .5); var sp = m.c.x; let gl = m.c.y; let re = m.c.z; var em = m.a.rgb * 0.; var miroite = m.d.x; var ao = v.uva.z;
  var k = 0.; // place entre la couleur sombre et la claire

  if (genre == 0.) { a = m.b.rgb; em = a * m.c.w; }
  else if (genre == 1.) {
    let w = v.wp.xz; let f = exp(-dist * .05) * re;
    let r = sin((w.x * .8 + w.y * .5 + n2(w * .3) * 1.7) * 9.) * (.35 + .65 * n2(w * .8 + 5.));
    let g = n4(w * 31.).xy - .5;
    n = normalize(n + vec3f(.8, 0., .5) * r * .10 * f * S(.6, .95, n0.y) + vec3f(g.x, 0., g.y) * .14 * f);
    k = n2(w * .6) * .7 + n2(w * 5.) * .3; a = mix(m.a.rgb, m.b.rgb, k) * (1. - .10 * r * f);
    sp += step(.985, h2(w * 90.)) * .5 * exp(-dist * .25);
  } else if (genre == 2.) {
    let f = exp(-dist * .018); let y = lp.y / .42; let ligne = floor(y);
    let x = plan2.x / .86 + ligne * .5 + h2(vec2f(ligne, 3.)) * .3; let bloc = h2(vec2f(floor(x), ligne));
    var j = S(.0, .10, fract(y)) * S(1., .9, fract(y)) * S(.0, .05, fract(x)) * S(1., .95, fract(x));
    if (abs(v.ln.y) > .7) { j = 1.; }
    let g = n3(lp * 1.7); let g2 = n3(lp * 9.);
    a = mix(m.a.rgb, m.b.rgb, g * .55 + .35 * bloc + .15 * g2) * mix(1., .42 + .58 * j, f);
    let usure = S(.58, .8, n3(lp * .8 + 4.)); a = mix(a, m.b.rgb * 1.08, usure * .35);
    n = normalize(n + (vec3f(n4(lp.xy * 9. + lp.z * 5.).xyz) - .5) * .30 * f * re);
  } else if (genre == 3.) {
    let g = n3(lp * 70. * fin); let g2 = n3(lp * 24. * fin); let f = exp(-dist * .12);
    a = mix(m.a.rgb, m.b.rgb, S(.25, .8, g * .7 + g2 * .4)) + .07 * step(.90, h2(lp.xy * 260. * fin + floor(lp.z * 130.) * 7.)) * f * re;
    n = normalize(n + (n4(lp.xy * 24. * fin + lp.z * 9.).xyz - .5) * .24 * re * f);
  } else if (genre == 4. || genre == 19.) {
    a = mix(m.a.rgb, m.b.rgb, n3(lp * 6.)); n = normalize(n + (n4(lp.xy * 34. + lp.z * 11.).xyz - .5) * .22 * re * select(1., .12, STUDIO));
  } else if (genre == 5.) {
    let f = exp(-dist * .008); let g = n3(lp * 2.2 * fin); let c = n3(lp * vec3f(1.2, 6., 1.2) * fin);
    a = mix(m.a.rgb, m.b.rgb, g * .7 + c * .35);
    n = normalize(n + ((n4(lp.xy * 5. * fin + lp.z * 3.).xyz - .5) * .55 + (n4(lp.zy * 17. * fin + lp.x * 5.).xyz - .5) * .4) * f * re);
  } else if (genre == 6.) {
    let w = v.wp.xz; let f = 1. / (1. + dist * .015);
    let o = n4(w * vec2f(.32, .7) + t * .35).xy + n4(w * vec2f(1.1, 2.6) - vec2f(t * .5, t * .4)).yz * .6 + n4(w * vec2f(4.2, 7.) + t * .9).zx * .28 * f;
    n = normalize(vec3f((o.x - .94) * .20 * re, 1., (o.y - .94) * .26 * re)); a = m.a.rgb;
  } else if (genre == 7.) {
    a = mix(m.a.rgb, m.b.rgb, v.hasard);
    if (abs(v.ln.y) < .5) {
      let w = vec2f(plan2.x, v.lp.y); let g = fract(w * vec2f(.62, .36));
      let vitre = S(.14, .18, g.x) * S(.88, .84, g.x) * S(.17, .22, g.y) * S(.87, .82, g.y);
      em = fenetres(w, v.hasard) * V.ecran.w * .62 * (.55 + .45 * n2(w * 3.1)); miroite = vitre * .35; sp = .1 + vitre * .8;
      a *= mix(1., .35, vitre); a *= .85 + .3 * n3(lp * .7);
    }
  } else if (genre == 8.) {
    let p = v.wp; let f = exp(-dist * .010);
    // La roche en pente est dessinée de côté : son grain ne s'étire pas.
    let q = select(select(p.xy, p.zy, abs(n0.x) > abs(n0.z)), p.xz, n0.y > .72);
    let g = n4(q * 1.1).xyz - .5; let g2 = n4(q * 4.3).xyz - .5; let g3 = n4(q * 14.).xyz - .5;
    n = normalize(n + g * .6 + g2 * .55 * f + g3 * .45 * f * f);
    let ne = S(.50, .72, n0.y + (n2(p.xz * .6) - .5) * .35) * S(5.5, 11., p.y + n2(p.xz * .2) * 4.);
    let he = S(.62, .85, n0.y) * S(9., 3., p.y);
    a = mix(m.a.rgb, m.b.rgb, n2(q * .8) * .6 + (g2.z + .5) * .4) * (.75 + .5 * n2(vec2f(p.y * 1.6, (p.x + p.z) * .15))) * (1. + g3.y * .5 * f);
    a = mix(a, vec3f(.07, .11, .045), he); a = mix(a, vec3f(.86, .90, .97), ne); sp = mix(.04, .25, ne);
  } else if (genre == 9. || genre == 10.) {
    let c = textureSampleGrad(image, bord, vec2f(v.uva.x, 1. - v.uva.y), ux, uy);
    if (c.a < .45) { discard; }
    let l = pow(c.rgb, vec3f(2.2)) * m.b.rgb;
    if (genre == 9.) { a = l; em = l * m.c.w; } else { a = l * .35; em = l * m.c.w; }
  } else if (genre == 11.) {
    let f = exp(-dist * .15) * re; let w = lp.xy * 130. + lp.z * 60.;
    k = n3(lp * 3.) * .7 + .3 * n3(lp * 11.); a = mix(m.a.rgb, m.b.rgb, k) * (1. - .12 * f * (sin(w.x) * sin(w.y)));
    n = normalize(n + (n4(lp.xy * 7. + lp.z * 5.).xyz - .5) * .28 * re);
  } else if (genre == 12.) {
    let q = lp * vec3f(9., 1.3, 9.) * fin; let g = n3(q); let g2 = n3(q * vec3f(4., 2., 4.));
    a = mix(m.a.rgb, m.b.rgb, S(.2, .8, g * .7 + g2 * .4)); n = normalize(n + (vec3f(g2, 0., g) - .5) * vec3f(1., 0., 1.) * .5 * re);
  } else if (genre == 13.) {
    k = n3(v.wp * 1.3) * .5 + v.uva.y * .5; a = mix(m.a.rgb, m.b.rgb, clamp(k + (v.hasard - .5) * .35, 0., 1.));
    n = normalize(n + (n4(lp.xy * 13. + lp.z * 7.).xyz - .5) * re);
  } else if (genre == 14.) {
    let w = v.wp.xz; let fl = S(.40, .62, n2(w * .55) * .6 + n2(w * 2.1) * .4);
    let g = n4(w * 5. + t * .4).xy - .5;
    let gr = n4(w * 38.).xyz - .5; let f = exp(-dist * .05);
    n = normalize(n + (vec3f(g.x, 0., g.y) * mix(.035, .008, fl) + vec3f(gr.x, 0., gr.y) * .10 * (1. - fl) * f) * re); a = mix(m.a.rgb, m.b.rgb, n2(w * 9.) * .6 + n2(w * 60.) * .4) * mix(1., mix(1.35, .55, fl), fin); miroite *= mix(1., mix(.16, 1., fl), fin);
  } else if (genre == 15.) {
    let h = v.uva.y; let g = n3(vec3f(lp.x * 5., lp.y * 3. - t * 3.2, lp.z * 5.));
    if (g + (1. - h) * .75 < .62) { discard; }
    em = mix(m.a.rgb, m.b.rgb, S(.9, .1, h) * (.4 + g)) * m.c.w * (.7 + .5 * g); a = vec3f(0.);
  } else if (genre == 16.) {
    let u = vec2f(select(lp.x, lp.z, cote) * 5., lp.y * 9.); let r = floor(u.y); let x = fract(u.x + r * .5) - .5; let y = fract(u.y);
    a = mix(m.a.rgb, m.b.rgb, h2(vec2f(floor(u.x + r * .5), r))) * (.55 + .45 * S(.0, .35, y)) * (.7 + .3 * S(.5, .3, abs(x)));
    n = normalize(n + vec3f(x * .8, .2 * y, 0.) * re);
  } else if (genre == 17.) {
    let w = v.wp.xz / 1.3; let r = floor(w.y); let q = vec2f(w.x + h2(vec2f(r, 7.)) * .6, w.y); let f = fract(q); let f2 = exp(-dist * .03);
    let j = S(0., .025, f.x) * S(1., .975, f.x) * S(0., .025, f.y) * S(1., .975, f.y);
    let g = n3(v.wp * 3.1); let sab = S(.45, .72, n2(v.wp.xz * .45) * .75 + g * .3);
    a = mix(m.a.rgb, m.b.rgb, h2(floor(q)) * .55 + g * .45) * mix(1., .45 + .55 * j, f2); a = mix(a, vec3f(.60, .36, .20), sab * .8);
    n = normalize(n + (n4(v.wp.xz * 8.).xyz - .5) * .28 * f2 * re); sp *= 1. - sab;
  }
  if (genre != 0. && genre < 14. && genre != 9. && genre != 10.) { em += a * m.c.w; }

  let e2 = v.clip.xy / V.ecran.xy;
  if (V.miroir.y < .5) { ao *= textureSampleLevel(creux, bord, e2, 0.).r; }
  if (genre == 18.) {
    // Glass: physical Fresnel from IOR (default 1.5, clamped 1.0..=2.5) with refraction tint cue.
    if (!avant) { n = -n; }
    let ior = clamp(select(1.5, m.d.z, m.d.z >= 1.0), 1.0, 2.5);
    let r0 = (ior - 1.0) / (ior + 1.0);
    let f0 = r0 * r0;
    let rough = select(.04, clamp(m.d.w, .02, 1.), m.d.w > 0.);
    let ndv = max(dot(n, -rd), .02);
    let f = miroitement(vec3f(f0), rough, ndv);
    let r = reflect(rd, n);
    var env = ciel(vec3f(r.x, abs(r.y), r.z));
    if (STUDIO) { env = studio(r, rough, v.wp); }
    else if (V.fond[0].w > .5) { env = fond(clamp(vec2f(r.x * .35 + .5, .5 - r.y * .35), vec2f(0.), vec2f(1.))); }
    let refr = refract(rd, n, 1.0 / ior);
    let bord2 = pow(1. - max(dot(n, -rd), 0.), 3.);
    var spec = vec3f(0.);
    let L = V.sun.xyz;
    if (dot(n, L) > 0.) { spec += V.sunC.rgb * pow(max(dot(n, normalize(L - rd)), 0.), 180.) * .8; }
    for (var i = 0; i < i32(V.nombre.x); i++) {
      let d = V.lampP[i].xyz - v.wp; let d2 = dot(d, d); let l = d / sqrt(max(d2, 1e-4));
      if (dot(n, l) > 0.) { spec += V.lampC[i].rgb / (1. + d2) * pow(max(dot(n, normalize(l - rd)), 0.), 120.) * .9; }
    }
    var tint = mix(vec3f(1.), a * 1.4, .65);
    if (length(refr) > 0.001) {
      let refrDir = normalize(mix(rd, refr, clamp((ior - 1.0) * .65, 0., 1.)));
      let disp = (ior - 1.0) * .25;
      tint *= mix(vec3f(1.), vec3f(1. - disp * .12, 1. + disp * .04, 1. + disp * .18), .5 * (1. - max(dot(n, -rd), 0.)));
      if (STUDIO) { tint += studio(refrDir, min(rough * 1.5, 1.), v.wp) * .06 * (ior - 1.0); }
    }
    let glow = a * m.c.w;
    let alpha = clamp(f.g + .10 + .5 * bord2 + min(m.c.w * .15, .4), 0., .92);
    return vec4f(env * f * tint * (1. + m.d.x) + a * (.08 + .18 * bord2) + spec + glow, alpha);
  }
  if (STUDIO) {
    if (!avant) { n = -n; }
    let metal = select(0., 1., genre == 4. || genre == 19.); var rugueux = m.d.w;
    if (rugueux <= 0.) { rugueux = mix(.92, clamp(pow(2. / (gl + 2.), .3), .08, .7), S(0., .35, sp)); }
    if (genre == 6.) { rugueux = .06; }
    // Un métal teinte ce qu'il reflète : sa couleur est plus franche que celle d'une peinture. Un gris reste gris.
    if (metal > 0.) { a *= pow(a / max(a.r, max(a.g, a.b)), vec3f(.8)); }
    var brosse = vec3f(0.);
    if (genre == 19.) { brosse = normalize(cross(n, normalize(v.sens))); let rayon = length(v.lp.xz); rugueux *= .85 + .3 * h2(vec2f(rayon * 900., 3.)); a *= .93 + .14 * h2(vec2f(rayon * 1500., 9.)); }
    var c = physique(n, rd, v.wp, a, clamp(rugueux, .02, 1.), metal, ao, ombreSoleil(v.wp, n0, dist), ombreLamp(v.wp, n0), brosse);
    var loin = 1. - exp(-pow(dist * V.skyH.w, 1.4));
    if (genre == 14. || genre == 6.) {
      if (V.miroir.z > .5) { let u = e2 + vec2f(n.x - n0.x, n.z - n0.z) * .5; c = mix(c * .6, textureSampleLevel(reflet, bord, clamp(u, vec2f(.002), vec2f(.998)), 0.).rgb, (.10 + .90 * pow(1. - max(dot(n, -rd), 0.), 4.)) * miroite); }
      loin = max(loin, S(.25, 1., length(v.wp.xz - V.studio.zw) / V.studio.y));
    }
    let derriere = select(min(ciel(normalize(vec3f(rd.x, max(rd.y, 0.) * .3 + .01, rd.z))), vec3f(1.1)), fond(e2), V.fond[0].w > .5);
    return vec4f(max(mix(c + em, derriere, loin), vec3f(0.)), 1.);
  }
  var c = a * V.sunC.w * mix(V.skyH.rgb, V.skyZ.rgb, .5 + .5 * n.y) * ao;
  // La lumière qui rebondit du sol.
  c += a * V.sunC.rgb * (.10 * max(dot(n, normalize(vec3f(-V.sun.x, .2, -V.sun.z))), 0.) + .05 * max(-n.y, 0.)) * ao;
  let tg = select(vec3f(.6), a, genre == 4. || genre == 19.);
  let L = V.sun.xyz; let dl = dot(n, L); let bas = dot(n0, L);
  if (dl > 0. || m.d.z > 0.) {
    let s = ombreSoleil(v.wp, n0, dist);
    if (dl > 0.) { c += V.sunC.rgb * s * S(-.12, .06, bas) * (a * dl + sp * pow(max(dot(n, normalize(L - rd)), 0.), gl) * dl * tg); }
    // La feuille et le voile laissent passer un peu de jour.
    c += V.sunC.rgb * s * a * m.d.z * max(-dl, 0.) * .8 + V.sunC.rgb * s * a * m.d.z * pow(max(dot(rd, L), 0.), 6.) * .7;
  }
  for (var i = 0; i < i32(V.nombre.x); i++) {
    let lc = V.lampC[i].rgb;
    let d = V.lampP[i].xyz - v.wp; let d2 = dot(d, d); let l = d / sqrt(d2); let nl = dot(n, l); if (nl <= 0.) { continue; }
    var s = 1.; if (i == 0) { s = ombreLamp(v.wp, n0); }
    c += lc / (1. + d2) * s * (a * nl + sp * pow(max(dot(n, normalize(l - rd)), 0.), gl) * nl * tg);
  }
  if (miroite > .004) {
    var r = reflect(rd, n); var f = .04 + .96 * pow(1. - max(dot(n, -rd), 0.), 5.); var env = ciel(vec3f(r.x, abs(r.y), r.z));
    if ((genre == 6. || genre == 14.) && V.miroir.z > .5) {
      let u = e2 + vec2f(n.x - n0.x, n.z - n0.z) * vec2f(.9, .55) * min(1., 9. / dist) * vec2f(V.ecran.y / V.ecran.x, 1.);
      env = textureSampleLevel(reflet, bord, clamp(u, vec2f(.002), vec2f(.998)), 0.).rgb;
      if (genre == 6.) { c += V.sunC.rgb * pow(max(dot(normalize(L - rd), n), 0.), 380.) * 7. * ombreSoleil(v.wp, n0, dist); } else { f = .05 + .95 * pow(1. - max(dot(n, -rd), 0.), 4.); }
    }
    if (genre == 4. || genre == 19.) { env = mix(env * mix(.55, 1.15, S(-.1, .9, r.y + n.x * .3)), V.skyH.rgb * .16, S(.12, -.3, r.y)); c = c * .30 + env * a * a * miroite * ao * 1.2; }
    else if (genre == 6.) { c = mix(c, env, f * .94); }
    else { c = mix(c, env, clamp(f * miroite * 1.0, 0., 1.) * ao); }
  }
  c += em;
  let g = 1. - exp(-pow(dist * V.skyH.w, 1.4));
  var fc = min(ciel(normalize(vec3f(rd.x, max(rd.y, 0.) * .3 + .01, rd.z))), vec3f(1.1));
  if (V.fond[0].w > .5) { fc = fond(e2); }
  c = mix(c, fc, g);
  return vec4f(max(c, vec3f(0.)), 1.);
}

struct Plein { @builtin(position) clip: vec4f, @location(0) uv: vec2f };
@vertex fn vsCiel(@builtin(vertex_index) i: u32) -> Plein { var s: Plein; let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2. - 1.; s.clip = vec4f(p, 1., 1.); s.uv = p; return s; }
@fragment fn fsCiel(v: Plein) -> @location(0) vec4f {
  if (V.fond[0].w > .5) { return vec4f(fond(vec2f(v.uv.x, -v.uv.y) * .5 + .5), 1.); }
  let q = V.inverse * vec4f(v.uv, 1., 1.); var d = normalize(q.xyz / q.w - V.ro.xyz);
  if (V.miroir.y > .5) { return vec4f(cielEntier(d), 1.); }
  // Sous l'horizon : la même brume que le sol lointain.
  if (d.y < 0.) { return vec4f(min(ciel(normalize(vec3f(d.x, .01, d.z))), vec3f(1.1)), 1.); }
  return vec4f(cielEntier(d), 1.);
}

// Ce qui flotte dans l'air : chaque grain est une fonction du temps, sans mémoire.
struct Grain { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) c: vec4f };
@vertex fn vsGrain(@builtin(vertex_index) i: u32, @builtin(instance_index) k: u32) -> Grain {
  let genre = u32(M[127].a.w); let t = V.ro.w;
  let h = textureLoad(bruit, vec2i(i32(k % 256u), i32(k / 256u)), 0); let h3 = textureLoad(bruit, vec2i(i32((k * 7u) % 256u), i32(k / 256u + 90u)), 0);
  let boite = M[127].b.xyz; var vit = M[127].c.xyz;
  var p = h.xyz * boite + vit * t * (.6 + .8 * h3.x) + vec3f(sin(t * (.4 + h3.y) + h.x * 40.), .4 * sin(t * (.5 + h3.z) + h.y * 40.), cos(t * (.3 + h3.x) + h.z * 40.)) * M[127].c.w;
  let c = V.ro.xyz + M[127].d.xyz * boite.z * .45;
  p = c + (fract((p - c) / boite) - .5) * boite;
  let coin = vec2f(f32(i & 1u), f32((i >> 1u) & 1u)) * 2. - 1.;
  let r = M[127].d.w * (.4 + h3.w); let d = normalize(p - V.ro.xyz); let u = normalize(cross(d, vec3f(0., 1., 0.))); let v2 = cross(u, d);
  let haut = select(1., 16., genre == 3u); let w2 = select(v2, vec3f(0., 1., 0.), genre == 3u);
  var s: Grain; s.uv = coin; let wp = p + (u * coin.x + w2 * coin.y * haut) * r; s.clip = V.vp * vec4f(wp, 1.);
  let loin = distance(p, V.ro.xyz); let k2 = S(.4, 2.2, loin) * S(boite.z * .5, boite.z * .3, loin);
  let l = V.sunC.rgb * (.35 + 1.6 * pow(max(dot(d, V.sun.xyz), 0.), 4.)) + V.skyH.rgb * .5;
  s.c = vec4f(select(l, vec3f(1., .38, .08) * 6. * (.5 + .5 * sin(t * 7. + h.x * 60.)), genre == 2u), M[127].a.x * k2);
  return s;
}
@fragment fn fsGrain(v: Grain) -> @location(0) vec4f { let a = v.c.a * S(1., .1, length(v.uv)); return vec4f(v.c.rgb * a, a); }
