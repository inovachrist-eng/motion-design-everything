// Les nuées : des points, des traits, un voile. Chaque chose est une fonction de (k, s, t), sans mémoire :
// k dit laquelle, s dit où sur elle, t est la seconde. Tout se calcule deux fois, au début et à la fin de la pose : l'écart est le flou de mouvement.
struct Etat { monde: mat4x4f, vp: mat4x4f, b: vec4f, c: vec4f };
struct Nuee {
  e: array<Etat, 2>, // b : désordre, souffle, tracé, seconde ; c : première forme, seconde, passage, en combien de bouts
  c1: vec4f, c2: vec4f,
  a: vec4f,          // nombre, fil, taille, éclat
  d: vec4f,          // points lus d'une image, coule, opaque, graine
  n: vec4f,          // un mètre à un mètre en pixels, largeur, hauteur, distance nette
  f: vec4f,          // flou de l'objectif, plus près que ça rien, brillance, traits tous pareils
  motifs: vec4f, trous: vec4f,
  p: vec4f,          // des plaques : coins, écart, balai, verre
  params: array<vec4f, 4>,
};
@group(1) @binding(0) var<uniform> U: Nuee;
@group(1) @binding(1) var<storage, read> lus: array<vec4f>;
const TOUR: f32 = 6.2831853;
const TAU: f32 = TOUR;

fn param(i: u32) -> f32 { return U.params[(i >> 2u) & 3u][i & 3u]; }
fn audio_fft(bin: u32) -> f32 { let n = arrayLength(&lus); if (n == 0u) { return 0.; } return lus[min(bin, n - 1u)].x; }

fn hasard3(a: u32, b: u32) -> vec3f {
  var v = vec3u(a, b, a ^ 0x9e3779b9u) * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y; v ^= v >> vec3u(16u);
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  return vec3f(v) / 4294967295.;
}
fn hash3(a: u32, b: u32) -> vec3f { return hasard3(a, b); }

fn f_sphere(k: f32, s: f32, t: f32) -> vec3f { let y = 1. - 2. * k; let r = sqrt(max(1. - y * y, 0.)); return vec3f(cos(s * TOUR) * r, y, sin(s * TOUR) * r); }
fn f_anneau(k: f32, s: f32, t: f32) -> vec3f { let r = 1. + .32 * cos(k * TOUR); return vec3f(cos(s * TOUR) * r, .32 * sin(k * TOUR), sin(s * TOUR) * r); }
fn f_helice(k: f32, s: f32, t: f32) -> vec3f { let a = s * TOUR * 2. + k * TOUR; return vec3f(cos(a) * .45, 2. * s - 1., sin(a) * .45); }
fn f_plan(k: f32, s: f32, t: f32) -> vec3f { return vec3f(2. * s - 1., 0., 2. * k - 1.); }
fn f_vague(k: f32, s: f32, t: f32) -> vec3f {
  let x = 4. * s - 2.; let z = 4. * k - 2.;
  return vec3f(x, .18 * sin(x * 2.1 + t * 1.1) + .12 * sin(z * 3.1 - t * .8 + x) + .05 * sin(x * 5.3 - z * 4.1 + t * 1.7), z);
}
fn f_galaxie(k: f32, s: f32, t: f32) -> vec3f {
  let r = pow(s, .6); let bras = k * 3.; let w = fract(bras) - .5;
  let a = floor(bras) / 3. * TOUR + r * 4.5 + w * w * w * 9. * (1.1 - r * .5) - t * .15;
  return vec3f(cos(a) * r, (fract(k * 97.) - .5) * .16 * (1.1 - r), sin(a) * r);
}
fn f_tunnel(k: f32, s: f32, t: f32) -> vec3f { let a = k * TOUR; let z = 12. * s - 6.; let r = 1. + .08 * sin(z * 1.3 + a * 3. + t * .6); return vec3f(cos(a) * r, sin(a) * r, z); }
fn f_nuage(k: f32, s: f32, t: f32) -> vec3f { return f_sphere(k, s, t) * pow(hasard3(u32(k * 1e6), u32(s * 1e6)).y, .3333); }
fn f_cube(k: f32, s: f32, t: f32) -> vec3f {
  let f = i32(k * 6.); let u = fract(k * 6.) * 2. - 1.; let v = 2. * s - 1.; let c = select(-1., 1., (f & 1) == 1);
  switch f / 2 { case 0: { return vec3f(c, u, v); } case 1: { return vec3f(v, c, u); } default: { return vec3f(v, u, c); } }
}
fn f_meduse(k: f32, s: f32, t: f32) -> vec3f {
  let bat = sin(t * 1.9); let bord = .9 + .07 * bat;
  if (k < .6) {
    let q = k / .6; let phi = sqrt(q) * 1.75; let a = s * TOUR;
    let r = sin(phi) * (1. - .1 * q * q + .07 * bat * q * q) + .03 * sin(a * 16.) * q * q * q;
    return vec3f(cos(a) * r, cos(phi) * .8 + .95 - .05 * cos(a * 16.) * q * q * q, sin(a) * r) * .58;
  }
  // Des filaments, chacun à sa place : au bord, et un bouquet au coeur.
  let q = floor((k - .6) / .4 * 90.); let coeur = q < 30.; let a = q * 2.39996 + (k - .5) * .2; let l = select(2.5, 1.7, coeur) * (.6 + .5 * fract(q * .618));
  let r = select(bord, .22, coeur) * (1. - .25 * s) + select(0., .07 * sin(s * 22. + a), coeur);
  let va = .22 * s * vec2f(sin(t * 1.1 - s * 4. + a), cos(t * .9 - s * 3.4 + a * 1.7));
  return vec3f(cos(a) * r + va.x, .82 - s * l, sin(a) * r + va.y) * .58;
}
fn f_flux(k: f32, s: f32, t: f32) -> vec3f {
  let h = hasard3(u32(k * 65536.), 5u); let x = 6. * s - 3.;
  let y = (h.x - .5) * 1.8; let z = (h.y - .5) * 1.8;
  return vec3f(x, y * (.55 + .3 * sin(x * .8 + t * .3)) + .25 * sin(x * 1.3 + t * .55 + z * 2.), z * (.6 + .3 * cos(x * .7)) + .25 * cos(x * 1.1 - t * .45 + y * 2.));
}
// Des pistes de circuit : tout droit, un coude à 45 degrés, tout droit.
fn f_circuit(k: f32, s: f32, t: f32) -> vec3f {
  let h = hasard3(u32(k * 65536.), 9u); let d = i32(k * 4.); let o = fract(k * 4.) * 2. - 1.;
  let x = .015 + s * (.7 + h.x * .75); let d1 = .12 + h.y * .4; let y = o * .34 + sign(o) * (clamp(x - d1, 0., abs(o) * .5) + clamp(x - d1 - .45, 0., h.z * .16));
  let p = vec3f(x, y, (floor(h.z * 3.) - 1.) * .1);
  switch d { case 0: { return p; } case 1: { return vec3f(-p.y, p.x, p.z); } case 2: { return vec3f(-p.x, -p.y, p.z); } default: { return vec3f(p.y, -p.x, p.z); } }
}
fn f_ruban(k: f32, s: f32, t: f32) -> vec3f {
  let a = s * TOUR; let w = (k - .5) * .6; let q = a * 1.5 + t * .35; let r = 1. + w * cos(q);
  return vec3f(cos(a) * r, w * sin(q) + .12 * sin(a * 2. + t * .4), sin(a) * r);
}
fn f_image(id: u32) -> vec3f { return lus[id % max(u32(U.d.x), 1u)].xyz; }
