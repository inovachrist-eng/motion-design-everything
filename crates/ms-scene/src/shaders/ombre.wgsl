@group(0) @binding(0) var<uniform> vp: mat4x4f;
@vertex fn vs(@location(0) p: vec3f, @location(5) m0: vec4f, @location(6) m1: vec4f, @location(7) m2: vec4f) -> @builtin(position) vec4f {
  let q = vec4f(p, 1.); return vp * vec4f(dot(m0, q), dot(m1, q), dot(m2, q), 1.);
}
