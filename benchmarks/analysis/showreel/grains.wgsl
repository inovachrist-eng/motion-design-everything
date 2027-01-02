// La balle éclate : chaque grain part de sa surface, puis tourne dans un courant qui se resserre.
fn forme(k: f32, s: f32, t: f32) -> vec3f {
  let id = u32(k * 240000.); let h = hasard3(id, 41u); let g = hasard3(id, 57u);
  let z = h.x * 2. - 1.; let a = h.y * TOUR; let r = sqrt(max(1. - z * z, 0.)); let d = vec3f(cos(a) * r, z, sin(a) * r);
  let e = 1. - exp(-3.4 * t); let loin = .42 + e * (.5 + 2.1 * pow(h.z, 1.6));
  var p = d * loin; let w = 2.6 * t / (.35 + length(p.xz)) + g.x * .5 * e;
  p = vec3f(p.x * cos(w) - p.z * sin(w), p.y * (1. - .62 * e), p.x * sin(w) + p.z * cos(w));
  p += e * .34 * vec3f(sin(p.y * 4.1 + t * 2.2), sin(p.x * 3.3 + p.z * 2.7 + t * 1.7), cos(p.x * 3.9 - t * 2.));
  return p;
}
