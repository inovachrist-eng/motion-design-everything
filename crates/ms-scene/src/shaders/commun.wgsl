/// L'éclairage de studio, ou celui de plein air : chacun a son programme, préparé seulement s'il sert.
override STUDIO: bool = false;
struct Vue {
  vp: mat4x4f, inverse: mat4x4f, soleil: array<mat4x4f, 3>,
  ro: vec4f,        // position, temps
  sun: vec4f,       // direction, lune
  sunC: vec4f,      // couleur, ambiance
  skyH: vec4f,      // horizon, brume
  skyZ: vec4f,      // zenith, exposition
  ecran: vec4f,     // largeur, hauteur, nuages, nuit
  coupes: vec4f,    // fin de chaque cascade, taille d'un point d'ombre
  miroir: vec4f,    // hauteur de l'eau, dessine-t-on le reflet, y a-t-il un reflet, ombres de lampe
  lampP: array<vec4f, 4>,
  lampC: array<vec4f, 4>,
  fond: array<vec4f, 3>, // une couleur unie ou un dégradé, à la place du ciel, et une lueur au milieu
  studio: vec4f,    // force des reflets de studio, rayon du sol poli, son centre
  nombre: vec4f,    // de lampes. Une boucle dont la fin n'est pas connue d'avance se prépare dix fois plus vite
};
struct Matiere { a: vec4f, b: vec4f, c: vec4f, d: vec4f };
@group(0) @binding(0) var<uniform> V: Vue;
@group(0) @binding(1) var<uniform> M: array<Matiere, 128>;
@group(0) @binding(2) var bruit: texture_2d<f32>;
@group(0) @binding(3) var repete: sampler;
@group(0) @binding(4) var bord: sampler;
@group(0) @binding(5) var ombres: texture_depth_2d_array;
@group(0) @binding(6) var compare: sampler_comparison;
@group(0) @binding(7) var ombreLampe: texture_depth_cube;
@group(0) @binding(8) var creux: texture_2d<f32>;
@group(0) @binding(9) var reflet: texture_2d<f32>;

fn n4(p: vec2f) -> vec4f {
  let i = floor(p); let f = p - i;
  return textureSampleLevel(bruit, repete, (i + f * f * (3. - 2. * f) + .5) / 256., 0.);
}
fn n2(p: vec2f) -> f32 { return n4(p).x; }
fn n3(p: vec3f) -> f32 { return (n4(p.xy + p.z * 3.1).x + n4(p.yz * 1.03 + 7. + p.x * 2.7).y + n4(p.zx * .97 + 13. + p.y * 2.3).z) / 3.; }
fn h2(p: vec2f) -> f32 { return textureLoad(bruit, vec2i(floor(p)) & vec2i(255), 0).w; }
fn S(a: f32, b: f32, x: f32) -> f32 { let k = clamp((x - a) / (b - a), 0., 1.); return k * k * (3. - 2. * k); }

fn ciel(d: vec3f) -> vec3f {
  let y = max(d.y, 0.);
  var c = mix(V.skyH.rgb, V.skyZ.rgb, pow(1. - exp(-y * 3.2), .8));
  let s = max(dot(d, V.sun.xyz), 0.);
  if (V.sun.w > .5) { c += V.sunC.rgb * (pow(s, 10.) * .05 + pow(s, 150.) * .16); }
  else { c += V.sunC.rgb * (pow(s, 6.) * .10 + pow(s, 60.) * .22); }
  return c;
}
fn cielEntier(d: vec3f) -> vec3f {
  var c = ciel(d);
  let s = max(dot(d, V.sun.xyz), 0.);
  let lune = V.sun.w > .5;
  if (lune) {
    let g = vec2f(atan2(d.x, d.z), d.y) * 140.; let i = floor(g); let h = textureLoad(bruit, vec2i(i) & vec2i(255), 0);
    let o = fract(g) - .5 - (h.yz - .5) * .6;
    c += vec3f(.75, .85, 1.) * S(.955, 1., h.w) * S(.14, .0, length(o)) * S(.02, .2, d.y) * (.7 + .3 * sin(V.ro.w * 2. + h.x * 90.));
    c += V.sunC.rgb * S(.99972, .99980, s) * 1.5 * (.75 + .5 * n2(d.xy * 260.));
  } else { c += V.sunC.rgb * S(.99945, .9998, s) * 2.2; }
  // Des nuages fins, étirés, éclairés par le soleil.
  let k = V.ecran.z * S(.015, .16, d.y);
  if (k > .01) {
    let q = d.xz / (d.y + .16) * vec2f(1.1, 2.3) + V.ro.w * .006;
    let w = n4(q * 1.4 + n4(q * .7).xy * 1.3).x * .5 + n4(q * 3.7 + 5.).y * .27 + n4(q * 9.1).z * .15 + n4(q * 21.).x * .08;
    let e = S(.68 - k * .34, .98 - k * .2, w);
    let lum = mix(V.skyH.rgb * .85 + V.skyZ.rgb * .35, V.sunC.rgb * (.28 + .9 * pow(s, 5.)) + V.skyH.rgb * .55, .35 + .65 * S(.5, .95, w));
    c = mix(c, lum, e * .62 * S(.0, .1, d.y));
  }
  return c;
}

/// Le fond à un endroit de l'image, de haut en bas.
fn fond(e: vec2f) -> vec3f {
  let c = mix(V.fond[0].rgb, V.fond[1].rgb, clamp(e.y, 0., 1.)); if (V.fond[2].w < .5) { return c; }
  let q = (e - vec2f(.5, .48)) * vec2f(V.ecran.x / V.ecran.y, 1.); return mix(c, V.fond[2].rgb, exp(-dot(q, q) * 3.));
}

// Un studio de photographe : de grandes boîtes de lumière dans le noir. C'est ce qu'un produit reflète.
/// Une boîte dans la direction `c`, large de `a`, haute de `b`. `e` : ses bords fondent quand la surface est rugueuse.
fn boite(d: vec3f, c: vec3f, a: f32, b: f32, e: f32) -> f32 {
  let z = dot(d, c); if (z <= .03) { return 0.; }
  let u = normalize(cross(select(vec3f(0., 1., 0.), vec3f(0., 0., 1.), abs(c.y) > .9), c)); let q = abs(vec2f(dot(d, u), dot(d, cross(c, u))) / z);
  return S(a + e, max(a - e, -e * .5), q.x) * S(b + e, max(b - e, -e * .5), q.y) * a * b / ((a + e * .6) * (b + e * .6)) * S(.03, .25, z);
}
/// De jour, les murs clairs d'un studio éclairent aussi : un métal les reflète.
fn murs() -> f32 { return mix(.45, .35, V.ecran.w); }
fn studio(d: vec3f, rugueux: f32, w: vec3f) -> vec3f {
  let e = .05 + 1.5 * rugueux * rugueux; let k = V.studio.x;
  var c = mix(V.skyH.rgb, V.skyZ.rgb, S(-.5 - rugueux, .9 + rugueux, d.y)) * murs();
  c += k * vec3f(1., .97, .93) * 2.6 * boite(d, vec3f(.100, .980, .172), .80, .42, e);
  c += k * vec3f(.90, .95, 1.) * 3.4 * boite(d, normalize(vec3f(-.88, .22, .42)), .13, 1.0, e);
  c += k * vec3f(.90, .95, 1.) * 2.6 * boite(d, normalize(vec3f(.93, .15, -.20)), .10, 1.2, e);
  c += k * vec3f(.94, .97, 1.) * 1.15 * boite(d, normalize(vec3f(-.42, .42, .80)), .55, .34, e + .42);
  for (var i = 0; i < i32(V.nombre.x); i++) { c += V.lampC[i].rgb * .22 * boite(d, normalize(V.lampP[i].xyz - w), .30, .30, e); }
  return c;
}
/// Le même studio, vu par une surface mate : seule sa moyenne compte.
fn studioDoux(n: vec3f) -> vec3f {
  let k = V.studio.x; var c = mix(V.skyH.rgb, V.skyZ.rgb, .5 + .5 * n.y) * .35;
  c += k * (vec3f(1., .97, .93) * .55 * max(.25 + .75 * n.y, 0.) + vec3f(.90, .95, 1.) * (.30 * max(dot(n, vec3f(-.88, .22, .42)), 0.) + .20 * max(dot(n, vec3f(.93, .15, -.20)), 0.) + .22 * max(dot(n, vec3f(-.42, .42, .80)), 0.)));
  return c;
}
/// La part de lumière rendue par un reflet, selon l'angle et la rugosité.
fn miroitement(f0: vec3f, rugueux: f32, nv: f32) -> vec3f {
  let r = rugueux * vec4f(-1., -.0275, -.572, .022) + vec4f(1., .0425, 1.04, -.04); let a = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
  return f0 * (-1.04 * a + r.z) + 1.04 * a + r.w;
}
/// La lumière d'une surface : ce qu'elle diffuse, ce qu'elle reflète, le soleil. `brosse` : le sens où un métal brossé étale ses reflets.
fn physique(n: vec3f, rd: vec3f, w: vec3f, couleur: vec3f, rugueux: f32, metal: f32, creuse: f32, ombre: f32, ombreLampe0: f32, brosse: vec3f) -> vec3f {
  let nv = max(dot(n, -rd), .02); let f0 = mix(vec3f(.04), couleur, metal); let mat = couleur * (1. - metal);
  var lit = studioDoux(n) * .55 * creuse;
  for (var i = 0; i < i32(V.nombre.x); i++) { let q = V.lampP[i].xyz - w; let d2 = dot(q, q); lit += V.lampC[i].rgb / (1. + d2) * max(dot(n, q / sqrt(d2)), 0.) * select(1., ombreLampe0, i == 0); }
  let l = V.sun.xyz; let nl = max(dot(n, l), 0.); lit += V.sunC.rgb * nl * ombre;
  // Une surface mate ne reflète que la moyenne du studio : inutile d'en chercher les lampes.
  var env = vec3f(0.); let nb = select(1, 5, dot(brosse, brosse) > .1);
  if (rugueux > .75) { env = studioDoux(reflect(rd, n)); } else { for (var i = 0; i < nb; i++) { env += studio(reflect(rd, normalize(n + brosse * (f32(i) - 2.) * .16)), rugueux, w); }
  env /= f32(nb); }
  // Le soleil se reflète en une tache, plus large sur une surface rugueuse.
  let h = normalize(l - rd); let a2 = pow(max(rugueux, .08), 4.); let nh = max(dot(n, h), 0.); let d = nh * nh * (a2 - 1.) + 1.;
  let tache = V.sunC.rgb * ombre * nl * min(a2 / (d * d) * .08, 20.);
  return mat * lit + (env * mix(creuse, 1., .35) + tache) * miroitement(f0, rugueux, nv);
}
