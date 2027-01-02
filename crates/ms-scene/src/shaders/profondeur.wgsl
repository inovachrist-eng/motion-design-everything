// La profondeur de l'image lissée, un seul échantillon par pixel : les points passent derrière les objets sans payer le lissage.
@group(0) @binding(0) var P: texture_depth_multisampled_2d;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * vec2f(2., -2.) + vec2f(-1., 1.), 0., 1.); }
@fragment fn fs(@builtin(position) p: vec4f) -> @builtin(frag_depth) f32 { return textureLoad(P, vec2i(p.xy), 0); }
