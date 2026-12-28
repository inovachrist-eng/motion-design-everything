// 520 morceaux de circuit deviennent sept étages. Tout est écrit pour un quart ; les trois autres sont le même, tourné.
fn tourne(p: vec3f, q: u32) -> vec3f { switch q { case 0u: { return p; } case 1u: { return vec3f(-p.y, p.x, p.z); } case 2u: { return vec3f(-p.x, -p.y, p.z); } default: { return vec3f(p.y, -p.x, p.z); } } }
fn etage(e: u32) -> f32 { return 1.26 - f32(e) * .42; }
// Le contour d'un étage, de -45 à 45 degrés : un demi-coin, un côté, un demi-coin.
fn contour(x: f32) -> vec2f {
  let R = .34; let c = 1. - R; let m = 3.; if (x < m) { let a = -.785398 * (1. - x / m); return vec2f(c + cos(a) * R, -c + sin(a) * R); }
  if (x < m + 1.) { return vec2f(1., mix(-c, c, x - m)); }
  let a = .785398 * (x - m - 1.) / m; return vec2f(c + cos(a) * R, c + sin(a) * R);
}
fn place3(j: u32, s: f32) -> vec3f {
  if (j < 49u) { return vec3f(contour(f32(j / 7u) + s), etage(j % 7u)); }
  if (j < 89u) { let i = j - 49u; let a = -.785398 + (f32(i / 4u) + s) / 10. * 1.570796; return vec3f(cos(a) * .64, sin(a) * .64, etage((i % 4u) * 2u)); }
  if (j < 95u) { let i = j - 89u; return vec3f(.6, (f32(i / 3u) + s) * .6 - .6, etage((i % 3u) * 2u + 1u)); }
  if (j < 102u) { let l = mix(.02, .9, s); return vec3f(l, l, etage(j - 95u)); }
  if (j < 120u) { let i = j - 102u; let z = mix(etage(i / 3u), etage(i / 3u + 1u), s); switch i % 3u { case 0u: { return vec3f(.9, .9, z); } case 1u: { return vec3f(1., .5, z); } default: { return vec3f(1., -.5, z); } } }
  return vec3f(0.);
}
fn depart(j: u32) -> f32 { return hasard3(j, 21u).x * .34; }
fn forme(k: f32, s: f32, t: f32) -> vec3f {
  let id = u32(k * 520.); let q = id / 130u; let j = id % 130u;
  // D'où il vient : une moitié d'une piste du circuit de la scène d'avant.
  let piste = (f32(q * 75u + (j / 2u) * 75u / 65u) + .5) / 300.;
  let u = f32(j % 2u) * .5; let courbe = f_circuit(piste, u + s * .5, 0.) * 1.5;
  let m = S(0., .74, t - depart(id)); let b = tourne(place3(j, s), q);
  // Dès qu'il part, il se détache : un éclat droit, plus court, qui reprend sa longueur en se posant.
  let e0 = f_circuit(piste, u + .06, 0.) * 1.5; let e1 = f_circuit(piste, u + .44, 0.) * 1.5; let court = mix(.55, 1., S(.7, 1., m));
  let droit = mix(e0, e1, .5 + (s - .5) * court); let bs = tourne(place3(j, .5 + (s - .5) * court), q);
  let a = mix(courbe, droit, S(0., .12, m)); var p = mix(a, select(bs, b, m > .999), m); p.z += sin(m * 3.14159) * (hasard3(id, 5u).y - .5) * 1.1;
  p.z *= mix(1., 1. + .62 * S(1.15, 2.15, t), m); return p;
}
fn eclaire(k: f32, s: f32, t: f32) -> vec2f { // de l'acier au bleu ; l'éclat
  let id = u32(k * 520.); let j = id % 130u; let m = S(0., .74, t - depart(id));
  if (j >= 120u) { return vec2f(.3, 1. - m); }
  let z = place3(j, .5).z; let b = (z - 1.62 + max(t - 1.12, 0.) * 2.5) / .24; let balai = exp(-b * b) * S(1.15, 1.3, t);
  let loin = mix(1., .3 + .7 * (z + 1.26) / 2.52, S(1., 1.8, t));
  return vec2f(min(mix(.7, .1, S(0., .3, m)) + balai, 1.), mix(.75, .85 * loin, m) + sin(m * 3.14159) * .25 + balai * 1.6);
}
