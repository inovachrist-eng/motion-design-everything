struct Fin { ecran: vec4f, regle: vec4f, matrice: mat4x4f, net: vec4f, plus: vec4f, film: vec4f };
@group(0) @binding(0) var<uniform> F: Fin;
@group(0) @binding(1) var A: texture_2d<f32>;
@group(0) @binding(2) var B: texture_2d<f32>;
@group(0) @binding(3) var C: texture_2d<f32>;
@group(0) @binding(4) var P: texture_depth_2d;
@group(0) @binding(5) var lisse: sampler;
struct Plein { @builtin(position) clip: vec4f, @location(0) uv: vec2f };
@vertex fn vs(@builtin(vertex_index) i: u32) -> Plein { var s: Plein; let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)); s.clip = vec4f(p * vec2f(2., -2.) + vec2f(-1., 1.), 0., 1.); s.uv = p; return s; }
fn S(a: f32, b: f32, x: f32) -> f32 { let k = clamp((x - a) / (b - a), 0., 1.); return k * k * (3. - 2. * k); }

// Les creux : ce qui est entouré reçoit moins de jour.
fn monde(px: vec2i) -> vec3f { let t = vec2f(textureDimensions(P)); let q = F.matrice * vec4f((vec2f(px) + .5) / t * vec2f(2., -2.) + vec2f(-1., 1.), textureLoad(P, clamp(px, vec2i(0), vec2i(t) - 1), 0), 1.); return q.xyz / q.w; }
@fragment fn creux(v: Plein) -> @location(0) vec4f {
  let px = vec2i(v.clip.xy); if (textureLoad(P, px, 0) >= 1.) { return vec4f(1.); }
  let p = monde(px); let dx1 = monde(px + vec2i(1, 0)) - p; let dx2 = p - monde(px - vec2i(1, 0)); let dy1 = monde(px + vec2i(0, 1)) - p; let dy2 = p - monde(px - vec2i(0, 1));
  let n = normalize(cross(select(dy2, dy1, dot(dy1, dy1) < dot(dy2, dy2)), select(dx2, dx1, dot(dx1, dx1) < dot(dx2, dx2))));
  let dist = distance(p, F.net.xyz); let R = clamp(.45 + dist * .02, .3, 2.5);
  let r = min(R * F.regle.w / dist, 90.); if (r < 1.5) { return vec4f(1.); }
  let a0 = fract(52.9829189 * fract(dot(floor(v.clip.xy), vec2f(.06711056, .00583715)))) * 6.2832; var o = 0.;
  for (var i = 0; i < 10; i++) {
    let k = (f32(i) + .5) / 10.; let a = a0 + f32(i) * 2.399; let d = monde(px + vec2i(vec2f(cos(a), sin(a)) * r * sqrt(k))) - p;
    let l = dot(d, d); o += max(dot(d, n) - .02 * R - dist * .0012, 0.) / (l / R + .06 * R) * S(R * R * 2.2, 0., l);
  }
  return vec4f(clamp(1. - o * .20, .22, 1.));
}
@fragment fn lisseCreux(v: Plein) -> @location(0) vec4f {
  let px = vec2i(v.clip.xy); let z0 = F.net.w / (1.0001 - textureLoad(P, px, 0)); var s = 0.; var w = 0.;
  for (var y = -2; y < 2; y++) { for (var x = -2; x < 2; x++) { let q = px + vec2i(x, y); let z = F.net.w / (1.0001 - textureLoad(P, clamp(q, vec2i(0), vec2i(textureDimensions(P)) - 1), 0)); let k = 1. / (.02 + abs(z - z0) / z0); s += textureLoad(A, clamp(q, vec2i(0), vec2i(textureDimensions(A)) - 1), 0).r * k; w += k; } }
  return vec4f(s / w);
}
// Le halo des fortes lumières.
@fragment fn vif(v: Plein) -> @location(0) vec4f {
  let d = 1. / vec2f(textureDimensions(A)); var c = vec3f(0.);
  for (var i = 0; i < 4; i++) { let o = vec2f(f32(i & 1) * 2. - 1., f32(i >> 1) * 2. - 1.); c += min(textureSampleLevel(A, lisse, v.uv + o * d * 2., 0.).rgb, vec3f(12.)); }
  c = c * .25 * F.regle.x; let l = max(c.r, max(c.g, c.b)); return vec4f(c * max(S(.75, 2., l), F.plus.y), 1.);
}
fn flou(uv: vec2f, d: vec2f) -> vec4f { var c = textureSampleLevel(A, lisse, uv, 0.) * .2; var k = 1.; for (var i = 1; i < 7; i++) { let w = exp(-f32(i * i) * .07) * .2; c += (textureSampleLevel(A, lisse, uv + d * f32(i) * 1.5, 0.) + textureSampleLevel(A, lisse, uv - d * f32(i) * 1.5, 0.)) * w; k += 0.; } return c / 1.38; }
@fragment fn flouH(v: Plein) -> @location(0) vec4f { return flou(v.uv, vec2f(1. / f32(textureDimensions(A).x), 0.)); }
@fragment fn flouV(v: Plein) -> @location(0) vec4f { return flou(v.uv, vec2f(0., 1. / f32(textureDimensions(A).y))); }

fn hasard(p: vec2f) -> f32 { var q = fract(p * vec2f(.1031, .1130)); q += dot(q, q.yx + 33.33); return fract((q.x + q.y) * q.x * 7.31); }
fn loin(uv: vec2f) -> f32 { let t = vec2f(textureDimensions(P)); let z = textureLoad(P, vec2i(clamp(uv, vec2f(0.), vec2f(.9999)) * t), 0); if (F.plus.x > .5 && z >= 1.) { return F.regle.z; } let q = F.matrice * vec4f(uv * vec2f(2., -2.) + vec2f(-1., 1.), z, 1.); return distance(q.xyz / q.w, F.net.xyz); }
fn cercle(d: f32) -> f32 { return clamp(abs(d - F.regle.z) / max(d, .1) * F.ecran.w, 0., 1.) * 14.; }
@fragment fn final_(v: Plein) -> @location(0) vec4f {
  var c = textureSampleLevel(A, lisse, v.uv, 0.).rgb;
  if (F.ecran.w > 0.) {
    // Le flou d'un objectif : un disque, plus large loin du point net.
    let r0 = cercle(loin(v.uv));
    // Si rien n'est flou ici ni autour, l'image est déjà la bonne.
    var plus = r0; if (F.plus.x > .5) { for (var i = 0; i < 8 && plus < 1.; i++) { let a = f32(i) * 2.399; let r = select(14., 7., (i & 1) == 1); plus = max(plus, cercle(loin(v.uv + vec2f(cos(a), sin(a)) * r * vec2f(F.ecran.y / F.ecran.x, 1.) / 1080.))); } } else { plus = 14.; }
    if (plus >= 1.) {
    var s = c; var w = 1.; let d = vec2f(F.ecran.y / F.ecran.x, 1.) / 1080.; let a0 = hasard(v.clip.xy) * 6.28;
    for (var i = 1; i < 26; i++) { let a = f32(i) * 2.399 + a0 * .25; let r = sqrt(f32(i) / 26.) * 14.; let u = v.uv + vec2f(cos(a), sin(a)) * r * d; let cu = cercle(loin(u)); let ri = min(cu, max(r0, cu * .6)); let k = S(r - 1.5, r + 1., ri); s += min(textureSampleLevel(A, lisse, u, 0.).rgb, vec3f(8.)) * k; w += k; }
    c = s / w; }
  }
  c *= F.regle.x; c += textureSampleLevel(B, lisse, v.uv, 0.).rgb * F.regle.y;
  let q = (v.uv - .5) * vec2f(1., .8); c *= max(1. - .55 * F.film.y * dot(q, q), 0.);
  // Smooth shoulder roll-off above 4.0 preserves chromatic saturation for dense additive swarms.
  let pk = max(c.r, max(c.g, c.b));
  if (pk > 4.0) { c *= (4.0 + 4.0 * log2(1.0 + (pk - 4.0) * 0.25)) / pk; }
  c = (c * (2.51 * c + .03)) / (c * (2.43 * c + .59) + .14); c = pow(clamp(c, vec3f(0.), vec3f(1.)), vec3f(1. / 2.2));
  c += (hasard(v.clip.xy + fract(F.ecran.z * 7.13) * 217.) - .5) * .014 * F.film.x;
  // Les mots et les images de la page, posés par-dessus.
  let o = textureLoad(C, vec2i(v.uv * vec2f(textureDimensions(C))), 0);
  return vec4f(mix(clamp(c, vec3f(0.), vec3f(1.)), o.rgb, o.a), 1.);
}
// Une part de l'image, pour en faire la moyenne : le vrai flou de mouvement.
@fragment fn part(v: Plein) -> @location(0) vec4f { return textureLoad(A, vec2i(v.clip.xy), 0); }

// Le grand halo : l'image des lumières est réduite plusieurs fois, puis chaque taille s'ajoute à la plus fine. Rond et large, pour presque rien.
@fragment fn descend(v: Plein) -> @location(0) vec4f {
  let d = 1. / vec2f(textureDimensions(A)); var c = textureSampleLevel(A, lisse, v.uv, 0.) * 4.;
  for (var i = 0; i < 4; i++) { c += textureSampleLevel(A, lisse, v.uv + d * vec2f(f32(i & 1) * 2. - 1., f32(i >> 1) * 2. - 1.), 0.); }
  return c / 8.;
}
@fragment fn monte(v: Plein) -> @location(0) vec4f {
  let d = .5 / vec2f(textureDimensions(A)); var c = vec4f(0.);
  for (var i = 0; i < 4; i++) { let s = vec2f(f32(i & 1) * 2. - 1., f32(i >> 1) * 2. - 1.); c += textureSampleLevel(A, lisse, v.uv + d * s, 0.) * 2.; c += textureSampleLevel(A, lisse, v.uv + d * 2. * vec2f(select(0., s.x, i < 2), select(s.x, 0., i < 2)), 0.); }
  return c / 12.;
}
