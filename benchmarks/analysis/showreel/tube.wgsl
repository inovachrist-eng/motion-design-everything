// Un tube rond qui s'enroule autour d'un mot, et avance avec la balle.
fn ligne(u: f32) -> vec3f { let w = TOUR * (5. * u + .1); return vec3f(mix(-DEMI, DEMI, u), Y0 + 1.12 * cos(w), .72 * sin(w)); }
fn forme(k: f32, s: f32, t: f32) -> vec3f {
  let u = s * S(-.25, 1.75, t); let c = ligne(u); let d = normalize(ligne(u + .002) - ligne(u - .002));
  let a = normalize(cross(d, vec3f(1., 0., 0.))); let b = cross(d, a); let q = k * TOUR; let r = .125 * smoothstep(0., .03, s);
  return c + (a * cos(q) + b * sin(q)) * r;
}
