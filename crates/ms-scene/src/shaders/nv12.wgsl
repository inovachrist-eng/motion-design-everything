// Les octets que l'encodeur attend (NV12) : la clarté de chaque pixel, puis deux écarts de couleur moitié moins fins.
// Chaque calcul lit quatre pixels sur deux lignes, une seule fois, et écrit les trois mots qui en sortent.
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> octets: array<u32>;
fn clair(c: vec3f) -> f32 { return dot(c, vec3f(.299, .587, .114)); }
fn ecart(c: vec3f) -> vec2f { let l = clair(c); return vec2f((c.b - l) / 1.772, (c.r - l) / 1.402) * 224. / 255. + 128. / 255.; }
@compute @workgroup_size(8, 8) fn cs(@builtin(global_invocation_id) g: vec3u) {
  let t = textureDimensions(image); let large = (t.x + 3u) / 4u; if (g.x >= large || g.y >= t.y / 2u) { return; }
  var haut = vec4f(0.); var bas = vec4f(0.); var paire = array<vec3f, 2>();
  for (var i = 0u; i < 4u; i++) {
    let x = min(g.x * 4u + i, t.x - 1u);
    let a = textureLoad(image, vec2u(x, g.y * 2u), 0).rgb; let b = textureLoad(image, vec2u(x, g.y * 2u + 1u), 0).rgb;
    haut[i] = clair(a); bas[i] = clair(b); paire[i / 2u] += (a + b) * .25;
  }
  let k = vec2f(219., 16.) / 255.; let rang = g.y * 2u * large + g.x;
  octets[rang] = pack4x8unorm(haut * k.x + k.y); octets[rang + large] = pack4x8unorm(bas * k.x + k.y);
  octets[(t.y + g.y) * large + g.x] = pack4x8unorm(vec4f(ecart(paire[0]), ecart(paire[1])));
}
