// La trame du plan : les lignes de construction dépassent l'objet. Chacune se tire depuis le milieu.
fn forme(k: f32, s: f32, t: f32) -> vec3f { let i = u32(k * 68.); let c = f32((i / 2u) % 17u) * .42 - 3.36; let l = select(-1., 1., i % 2u == 1u) * s * 3.36 * S(0., .9, t - f32((i / 2u) % 17u % 5u) * .06 + .1); return select(vec3f(c, l, -2.5), vec3f(l, c, -2.5), i / 34u == 1u); }
