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
