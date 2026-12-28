fn forme(k: f32, s: f32, t: f32) -> vec3f { let a = (floor(k * 4.) + .5) * TOUR / 4.; return vec3f(vec2f(cos(a), sin(a)) * mix(.66, 1.2, s), .215); }
