// Les mêmes 980 grains, d'un bout à l'autre : un nuage sans ordre tombe en tournant dans l'objectif, une trame de 7 par 7 en ressort.
struct Grain { p: vec3f, i: f32, range: bool, v: f32 };
fn grain(n: u32, t: f32) -> Grain {
  let a = hasard3(n, 77u); let b = hasard3(n, 78u); let couche = f32(n / 49u); let j = n % 49u;
  let zc = .95 + couche * .378 - 3. * t; let z = zc + (a.z - .5) * 1.5 * S(.2, 2.6, zc);
  var g: Grain; g.v = b.x;
  if (z > 0.) {
    let r = .25 + 2.15 * sqrt(a.y); let ph = b.y * TOUR; let c = S(.22, 2.7, z); let f = t + 9.;
    let x = cos(a.x * TOUR) * r + .12 * sin(f * 2.1 + ph * 3.); let y = sin(a.x * TOUR) * r * .92 + .12 * cos(f * 1.8 + ph * 2.);
    let w = (1. - c) * 2.2 + .1 * sin(f * 1.7 + ph); let rr = .05 + .95 * c;
    g.p = vec3f((x * cos(w) - y * sin(w)) * rr, (x * sin(w) + y * cos(w)) * rr, z);
    g.i = S(-.05, .6, t) * S(.3, .6, z) * (.35 + .65 * g.v) * (1. - .7 * S(3.6, 5.2, z));
  } else {
    let e = .36 * (.12 + .88 * (1. - pow(1. - S(.2, 1.9, -z), 1.6)));
    g.p = vec3f((f32(j % 7u) - 3.) * e, (f32(j / 7u) - 3.) * e, z); g.range = true;
    g.i = S(.3, .7, -z) * exp((z + .5) * .16) * (1. - S(2.35, 2.8, t));
  }
  return g;
}
// Trois liens par grain : le voisin de droite, celui du dessus, celui de la couche suivante.
fn voisin(k: f32) -> vec2u {
  let l = u32(k * 2940.); let n = l / 3u; let x = n % 7u; let y = (n / 7u) % 7u; let c = n / 49u;
  if (l % 3u == 0u) { return vec2u(n, select(n, n + 1u, x < 6u)); }
  if (l % 3u == 1u) { return vec2u(n, select(n, n + 7u, y < 6u)); }
  return vec2u(n, select(n, n + 49u, c < 19u));
}
fn forme(k: f32, s: f32, t: f32) -> vec3f { let q = voisin(k); return mix(grain(q.x, t).p, grain(q.y, t).p, s); }
fn eclaire(k: f32, s: f32, t: f32) -> vec2f {
  let q = voisin(k); if (q.x == q.y) { return vec2f(0.); }
  let a = grain(q.x, t); let b = grain(q.y, t); if (a.range != b.range) { return vec2f(0.); }
  let i = min(a.i, b.i); let fond = q.y - q.x == 49u; let x = q.x % 7u; let y = (q.x / 7u) % 7u;
  if (a.range) { let garde = !fond || (x % 6u == 0u && y % 6u == 0u) || (x == 3u && y == 3u); return vec2f(1., select(0., i * select(1., .5, fond), garde)); }
  let l = distance(a.p, b.p); if (l > 1.25 || (fond && (x + y * 3u + q.x / 49u) % 3u != 0u)) { return vec2f(0.); }
  return vec2f(0., i * .24 * pow(1. - l / 1.25, .6));
}
