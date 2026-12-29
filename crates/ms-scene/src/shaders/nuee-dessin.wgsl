
fn place(id: u32, k: f32, s: f32, q: u32) -> vec3f {
  let e = U.e[q]; let t = e.b.w; let h = hasard3(id, u32(U.d.w) + 7u);
  var p = choisie(i32(e.c.x), id, k, s, t);
  // D'une forme à l'autre : chacun part à son heure, et s'écarte un peu en chemin.
  let m = S(0., 1., clamp(e.c.z * 1.5 - h.x * .5, 0., 1.));
  if (m > 0.) { p = mix(p, choisie(i32(e.c.y), id, k, s, t), m) + (h.yzx - .5) * .5 * sin(m * 3.14159) ; }
  if (e.b.x > 0.) { let g = hasard3(id, u32(U.d.w) + 31u) * 2. - 1.; let a = t * .25 * (h.y - .5); p += vec3f(g.x * cos(a) - g.z * sin(a), g.y, g.x * sin(a) + g.z * cos(a)) * e.b.x * (.25 + h.z); }
  if (e.b.y > 0.) { p += vec3f(sin(t * .7 + p.y * 2.1 + h.x * TOUR), sin(t * .6 + p.z * 1.9 + h.y * TOUR), sin(t * .5 + p.x * 2.3 + h.z * TOUR)) * e.b.y; }
  return (e.monde * vec4f(p, 1.)).xyz;
}
struct Vers {
  @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) taille: vec3f, @location(2) c: vec3f,
  @location(3) n: vec3f, @location(4) w: vec3f,
};
/// En pixels depuis le milieu, puis la profondeur et la distance.
fn ecran(p: vec3f, q: u32) -> vec4f { let c = U.e[q].vp * vec4f(p, 1.); let w = max(c.w, U.f.y); return vec4f(c.xy / w * U.n.yz * .5, c.z / w, c.w); }
fn cache() -> Vers { var v: Vers; v.clip = vec4f(2., 2., 2., 1.); return v; }
fn objectif(w: f32) -> f32 { return min(abs(w - U.n.w) / max(w, .05) * U.f.x, 2.) * 14. * U.n.z / 1080.; }
fn air(w: f32) -> f32 { return exp(-pow(max(w, 0.) * V.skyH.w, 1.4)) * S(U.f.y, U.f.y * 5., w); }

/// Un point prêt à dessiner. Il est calculé une fois, puis ses quatre coins le lisent.
struct Point { q: vec3f, r: f32, l: f32, demi: f32, dir: u32, reste: u32 };
@group(1) @binding(2) var<storage, read_write> ecrit: array<Point>;
@group(1) @binding(3) var<storage, read> pret: array<Point>;
@compute @workgroup_size(64) fn csPoint(@builtin(global_invocation_id) g: vec3u) {
  let id = g.x; if (id >= u32(U.a.x)) { return; }
  var o: Point; let k = (f32(id) + .5) / U.a.x; let s = f32(id * 2654435769u) / 4294967296.; let h = hasard3(id, 3u);
  let vu = S(h.x, h.x + .12, U.e[1].b.z * 1.12); let dit = eclaire(k, s, U.e[1].b.w); if (vu * dit.y <= 0.) { ecrit[id] = o; return; }
  let e = ecran(place(id, k, s, 1u), 1u); if (e.w < U.f.y) { ecrit[id] = o; return; }
  let r0 = U.a.z * (.45 + 1.1 * h.y * h.y) * U.n.x / e.w; let flou = objectif(e.w); var r = r0 + flou;
  var l = U.a.w * vu * dit.y * (r0 * r0) / (r * r) * air(e.w) * (.6 + .8 * h.z);
  let mini = .8 * U.n.z / 1080.; if (r < mini) { l *= (r / mini) * (r / mini); r = mini; }
  // Sans flou de mouvement, l'instant d'avant est le même : inutile de le recalculer.
  var v = vec2f(0.); if (U.e[0].b.w != U.e[1].b.w) { v = e.xy - ecran(place(id, k, s, 0u), 0u).xy; }
  let demi = min(length(v), U.n.z * .4) * .5; var dir = vec2f(1., 0.); if (length(v) > .01) { dir = normalize(v); }
  // La même lumière, étalée sur le chemin parcouru.
  // Its brightness is the one of a single piece of the path: `fsPoint` adds the pieces.
  o.l = l * 3.1416 * r / (3.1416 * r + 4. * demi / U.e[1].c.w);
  o.q = vec3f(e.xy - dir * demi, e.z); o.r = r; o.demi = demi; o.dir = pack2x16snorm(dir); o.reste = pack2x16unorm(vec2f(select(dit.x, h.z, dit.x < 0.), flou / r));
  // Hors de l'image : rien à dessiner.
  if (any(abs(o.q.xy) > U.n.yz * .5 + demi + r * 1.5)) { o.r = 0.; }
  ecrit[id] = o;
}
@vertex fn vsPoint(@builtin(vertex_index) i: u32, @builtin(instance_index) id: u32) -> Vers {
  let p = pret[id]; if (p.r <= 0.) { return cache(); }
  let dir = unpack2x16snorm(p.dir); let reste = unpack2x16unorm(p.reste);
  // Le dessin s'arrête à un rayon et demi quand il est net, à un rayon quand il est flou : pas un pixel de trop.
  let coin = vec2f(f32(i & 1u), f32(i >> 1u)) * 2. - 1.; let o = coin * (vec2f(p.demi, 0.) + p.r * select(1.5, 1.03, reste.y > .8));
  var z: Vers; z.uv = o; z.taille = vec3f(p.r, p.demi, reste.y); z.c = mix(U.c1.rgb, U.c2.rgb, reste.x) * p.l;
  z.clip = vec4f((p.q.xy + dir * o.x + vec2f(-dir.y, dir.x) * o.y) / (U.n.yz * .5), p.q.z, 1.);
  return z;
}
fn grain(p: vec2f, demi: f32, r: f32, flou: f32) -> f32 {
  let d = length(vec2f(max(abs(p.x) - demi, 0.), p.y)) / r;
  // Net : un grain doux. Flou : le disque d'un objectif, un peu plus clair au bord.
  return mix(exp(-3. * d * d) * S(1.5, 1.1, d), S(1.02, .86, d) * (.72 + .4 * S(.5, .95, d)), S(.3, .8, flou));
}
@fragment fn fsPoint(v: Vers) -> @location(0) vec4f {
  // The path in `m` pieces, each with round ends: they overlap, so a streak is bright in the middle and fades at both ends.
  let m = U.e[1].c.w; let bout = v.taille.y / m; let r = v.taille.x; var a = 0.;
  // Only the pieces that can reach this pixel.
  let ici = (v.uv.x + v.taille.y) / max(2. * bout, 1e-4) - .5; let loin = .5 + 1.5 * r / max(2. * bout, 1e-4);
  let der = i32(min(floor(ici + loin), m - 1.));
  for (var j = i32(max(ceil(ici - loin), 0.)); j <= der; j++) { a += grain(v.uv - vec2f((2. * f32(j) + 1.) * bout - v.taille.y, 0.), bout, r, v.taille.z); }
  a /= m;
  return vec4f(v.c * a, min(a, 1.) * U.d.z);
}

@vertex fn vsTrait(@builtin(vertex_index) i: u32, @builtin(instance_index) id: u32) -> Vers {
  let k = (f32(id) + .5) / U.a.x; let pas = 1. / U.a.y; let s = f32(i >> 1u) * pas; let h = hasard3(id, 3u);
  let e = ecran(place(id, k, s, 1u), 1u); let e0 = ecran(place(id, k, max(s - pas, 0.), 1u), 1u); let e1 = ecran(place(id, k, min(s + pas, 1.), 1u), 1u);
  if (min(e.w, min(e0.w, e1.w)) < U.f.y) { return cache(); }
  let da = e.xy - e0.xy; let db = e1.xy - e.xy; let ua = normalize(da + vec2f(1e-5, 0.)); let ub = normalize(db + vec2f(1e-5, 0.));
  let u1 = select(ua, ub, length(da) < .001); let u2 = select(ub, ua, length(db) < .001); let u = normalize(u1 + u2 + vec2f(1e-5, 0.));
  let n = vec2f(-u.y, u.x); let coude = 1. / max(dot(n, vec2f(-u2.y, u2.x)), .5);
  let r0 = U.a.z * .5 * mix(.6 + .8 * h.y, 1., U.f.w) * U.n.x / e.w; let flou = objectif(e.w);
  let bouge = min(abs(dot(e.xy - ecran(place(id, k, s, 0u), 0u).xy, n)), U.n.z * .4) * .5;
  let mini = .55 * U.n.z / 1080.; let r = max(r0 + flou + bouge, mini);
  var l = U.a.w * min(r0 / r, 1.) * air(e.w) * mix(.6 + .8 * h.z, 1., U.f.w);
  let t = U.e[1].b.w; let trace = U.e[1].b.z; let bout = trace * 1.35 - h.x * .35;
  // Il se trace : la tête est vive, ce qui reste est calme.
  if (trace < 1.) { l *= (1. - S(bout - .015, bout + .005, s)) * (1. + 5. * exp(-max(bout - s, 0.) * 28.)); }
  if (U.d.y != 0.) { let f = fract(s * sign(U.d.y) - t * abs(U.d.y) + h.x); l *= .45 + 7. * pow(f, 22.); }
  let dit = eclaire(k, s, t); l *= dit.y;
  let c = f32(i & 1u) * 2. - 1.; let large = r + 1.; let j = i >> 1u; let der = u32(U.a.y);
  // Un trait finit en douceur sur un pixel : deux morceaux bout à bout n'en font plus qu'un, sans couture.
  let hors = select(select(0., 1., j == der), -1., j == 0u);
  let deb = select(select(1e3, length(da), j == 1u), -1., j == 0u); let fin = select(select(1e3, length(db), j + 1u == der), -1., j == der);
  var z: Vers; z.uv = vec2f(0., c * large); z.taille = vec3f(r, select(deb, length(da) + 1., j == der && der == 1u), select(fin, length(db) + 1., j == 0u && der == 1u)); z.c = mix(U.c1.rgb, U.c2.rgb, select(dit.x, s, dit.x < 0.)) * l;
  z.clip = vec4f((e.xy + u * hors + n * c * large * coude) / (U.n.yz * .5), e.z, 1.);
  return z;
}
@fragment fn fsTrait(v: Vers) -> @location(0) vec4f { let a = S(v.taille.x + .7, max(v.taille.x - .9, 0.), abs(v.uv.y)) * clamp(v.taille.y + .5, 0., 1.) * clamp(v.taille.z + .5, 0., 1.); return vec4f(v.c * a, a * U.d.z); }

// Des plaques de verre gravées, l'une derrière l'autre, la plus loin dessinée d'abord.
@vertex fn vsPlaque(@builtin(vertex_index) i: u32, @builtin(instance_index) id: u32) -> Vers {
  let m = U.e[1].monde; let axe = normalize(m[2].xyz); let nb = u32(U.a.x);
  let j = select(id, nb - 1u - id, dot(V.ro.xyz - m[3].xyz, axe) > 0.);
  let q = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.1 - 1.05; let p = (m * vec4f(q, ((U.a.x - 1.) * .5 - f32(j)) * U.p.y, 1.)).xyz;
  var z: Vers; z.clip = U.e[1].vp * vec4f(p, 1.); z.uv = q; z.w = p; z.n = axe;
  z.taille = vec3f(f32(j), objectif(z.clip.w) * max(z.clip.w, .05) / U.n.x / length(m[0].xyz), 0.); z.c = vec3f(U.a.w * air(z.clip.w)); return z;
}
fn arrondi(p: vec2f, b: f32, r: f32) -> f32 { let q = abs(p) - b + r; return length(max(q, vec2f(0.))) + min(max(q.x, q.y), 0.) - r; }
/// Un trait gravé de demi-largeur w, à la distance d : net s'il est gros à l'écran, plus pâle s'il est plus fin qu'un pixel.
fn grave(d: f32, w: f32, f: f32) -> f32 { return (1. - smoothstep(w, w + f * 1.5, abs(d))) * min(1., w * 2. / max(f, 1e-4) + .25); }
@fragment fn fsPlaque(v: Vers) -> @location(0) vec4f {
  let p = v.uv; let r = length(p); let flou = v.taille.y; let j = u32(v.taille.x + .5);
  let fx = fwidth(p) + flou * 2.; let fr = fwidth(r) + flou * 2.; let d = arrondi(p, 1., U.p.x); let fd = fwidth(d) + flou;
  let rang = f32(j) / max(U.a.x - 1., 1.); let trace = clamp(U.e[1].b.z * 1.5 - rang * .5, 0., 1.);
  let a = (1. - smoothstep(-fd, fd, d)) * (1. - smoothstep(trace * 1.65 - .25, trace * 1.65, r)); if (a < .002) { discard; }
  let pas = select(4u, 3u, U.motifs.w < 0.); let motif = i32(U.motifs[j % pas]); let trou = U.trous[j % select(4u, 3u, U.trous.w < 0.)];
  var g = 0.;
  switch motif {
    case 0: { let q = abs(fract(p * 8. + .5) - .5) / 8.; g = max(grave(q.x, .0012, fx.x), grave(q.y, .0012, fx.y)) * .34; }
    case 1: { g = grave((fract(r * 9.) - .5) / 9., .0014, fr) * .48; }
    case 2: { let an = atan2(p.y, p.x); g = grave((fract(an * 15.279) - .5) / 15.279 * r, .0016, fr) * step(.70, r) * step(r, .86) * .62 + (grave(r - .70, .002, fr) + grave(r - .86, .002, fr)) * .55; }
    case 3: { g = (1. - smoothstep(.006, .006 + fx.x * 1.4, length((fract(p * 14.) - .5) / 14.))) * .55 * step(.64, r); }
    default: {}
  }
  let vers = normalize(V.ro.xyz - v.w); let ob = pow(1. - abs(dot(vers, v.n)), 2.);
  let b = (p.x * .5 + p.y - U.p.z + rang * 1.2) / .10; let balai = exp(-b * b);
  let c = U.c1.rgb * (.018 + .09 * ob * (.6 + .4 * p.y)) + U.c1.rgb * g * (.45 + 2.2 * balai) + U.c2.rgb * balai * .045;
  let vide = select(1., smoothstep(trou - fr, trou + fr, r), trou > 0.);
  return vec4f(c * v.c * a * vide, U.p.w * a * vide * min(v.c.x, 1.));
}

@vertex fn vsVoile(@builtin(vertex_index) i: u32, @builtin(instance_index) id: u32) -> Vers {
  let k = clamp(f32(id + (i & 1u)) / (U.a.x - 1.), .0005, .9995); let s = f32(i >> 1u) / U.a.y; let d = .002;
  let p = place(0u, k, s, 1u); let sg = select(1., -1., k > .5); let ss = select(1., -1., s > .5);
  let a = place(0u, k + d * sg, s, 1u) - p; let b = place(0u, k, s + d * ss, 1u) - p; let n = cross(a, b) * sg * ss;
  var z: Vers; z.w = p; z.n = n / max(length(n), 1e-9); z.uv = vec2f(k, s); z.clip = U.e[1].vp * vec4f(p, 1.);
  z.c = mix(U.c1.rgb, U.c2.rgb, s) * U.a.w * air(z.clip.w); z.taille = vec3f(select(1. - S(U.e[1].b.z - .1, U.e[1].b.z, k), 1., U.e[1].b.z >= 1.), 0., 0.);
  return z;
}
@fragment fn fsVoile(v: Vers) -> @location(0) vec4f {
  if (v.taille.x <= .002) { discard; }
  let rd = normalize(v.w - V.ro.xyz); var n = normalize(v.n); if (dot(n, rd) > 0.) { n = -n; }
  let rase = pow(1. - max(dot(n, -rd), 0.), 2.6);
  var lit = V.sunC.w * mix(V.skyH.rgb, V.skyZ.rgb, .5 + .5 * n.y) + V.sunC.rgb * max(dot(n, V.sun.xyz), 0.); var brille = vec3f(0.);
  brille += V.sunC.rgb * pow(max(dot(n, normalize(V.sun.xyz - rd)), 0.), 60.);
  for (var i = 0; i < i32(V.nombre.x); i++) { let q = V.lampP[i].xyz - v.w; let l = normalize(q); let f = V.lampC[i].rgb / (1. + dot(q, q)); lit += f * max(dot(n, l), 0.); brille += f * pow(max(dot(n, normalize(l - rd)), 0.), 60.); }
  if (STUDIO && U.d.z > .5) { let m = U.f.z; return vec4f((physique(n, rd, v.w, v.c, mix(.62, .14, m), m, 1., 1., 1., vec3f(0.)) + v.c * rase * .15) * v.taille.x, v.taille.x); }
  // Le métal ne vit que de ce qu'il reflète : chaque lampe est une grande boîte de lumière, et le noir reste entre elles.
  let r = reflect(rd, n); var boites = vec3f(.02 + .10 * S(-.2, .9, r.y));
  for (var i = 0; i < i32(V.nombre.x); i++) { let q = normalize(V.lampP[i].xyz - v.w); boites += V.lampC[i].rgb * .11 * (S(.80, .97, dot(r, q)) + .5 * S(.2, .95, dot(r, q))); }
  let m = U.f.z; let teinte = v.c / sqrt(max(max(v.c.r, max(v.c.g, v.c.b)), 1e-4)); // un métal sombre reflète moins
  let voile = v.c * (.05 + 1.5 * rase) + brille * .35;
  let plein = v.c * lit * (1. - .75 * m) + boites * (teinte * 1.3 + .5 * rase) * m + brille * mix(.15, .5, m) + v.c * rase * .4;
  return vec4f(mix(voile, plein, U.d.z) * v.taille.x, U.d.z * v.taille.x);
}
