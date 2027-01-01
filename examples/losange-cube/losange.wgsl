// Un losange en 3D tombe, touche le sol, puis devient un cube.
fn shape(k: f32, s: f32, t: f32) -> vec3f {
  // Un point sur un cube : s fait le tour, k monte du dessous vers le dessus.
  let cote = floor(min(s, .9999) * 4.); let u = s * 8. - cote * 2. - 1.;
  var bord = vec2f(1., u); if (cote == 1.) { bord = vec2f(-u, 1.); } if (cote == 2.) { bord = vec2f(-1., -u); } if (cote == 3.) { bord = vec2f(u, -1.); }
  let large = min(min(k, 1. - k) * 4., 1.); let cube = vec3f(bord.x * large, clamp(k * 4. - 2., -1., 1.), bord.y * large);
  // Le même point, ramené sur un losange.
  let losange = cube / (abs(cube.x) + abs(cube.y) + abs(cube.z));
  // La chute dure 0,7 s, puis la forme change en 0,5 s.
  let chute = min(t / .7, 1.); let m = S(.7, 1.2, t);
  let p = mix(losange * 1.35, cube * .8, m);
  let haut = 5. * (1. - chute * chute) + mix(1.35, .8, m) + .5 * sin(m * 3.14159);
  let a = .5 + 2.6 * (1. - S(0., 1.2, t));
  return vec3f(p.x * cos(a) - p.z * sin(a), p.y + haut, p.x * sin(a) + p.z * cos(a));
}
