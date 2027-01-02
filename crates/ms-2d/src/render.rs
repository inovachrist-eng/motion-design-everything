//! Reusable CPU 2D renderer built on `vello_cpu` and `harfrust`.
use crate::fonts;
use crate::spec::{parse_hex_color, Layer2D, Scene2D};
use harfrust::{shape, Buffer, Font as HarfFont, ShapeOptions, ShaperFont};
use kurbo::{Affine, BezPath, Circle, Line, Point, Rect, RoundedRect, Shape, Stroke};
use peniko::color::AlphaColor;
use peniko::{Blob, FontData};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::sync::Arc;
use vello_cpu::{Glyph, Image, ImageSource, Pixmap, RenderContext, Resources};

const INSTRUMENT_TTF: &[u8] = include_bytes!("../../ms-style/polices/instrument.ttf");
const MONO_TTF: &[u8] = include_bytes!("../../ms-style/polices/mono.ttf");

struct LoadedFont {
    shaper_source: HarfFont,
    font_data: FontData,
}

impl LoadedFont {
    fn from_static(bytes: &'static [u8]) -> Self {
        let arc: Arc<dyn AsRef<[u8]> + Send + Sync> = Arc::new(bytes);
        let blob = Blob::new(arc);
        let font_data = FontData::new(blob, 0);
        let shaper_source = HarfFont::new(bytes, 0).expect("embedded TTF font must be valid");
        Self {
            shaper_source,
            font_data,
        }
    }

    fn from_owned(bytes: Vec<u8>) -> Option<Self> {
        let shaper_source = HarfFont::new(bytes.clone(), 0)?;
        let arc: Arc<dyn AsRef<[u8]> + Send + Sync> = Arc::new(bytes);
        let blob = Blob::new(arc);
        let font_data = FontData::new(blob, 0);
        Some(Self {
            shaper_source,
            font_data,
        })
    }
}

/// Reusable 2D renderer that keeps its `vello_cpu` context, pixmap, resources,
/// embedded fonts, and lazily fetched Google Fonts alive across frames.
pub struct Renderer2D {
    width: u16,
    height: u16,
    ctx: RenderContext,
    resources: Resources,
    pixmap: Pixmap,
    sans: LoadedFont,
    mono: LoadedFont,
    font_cache: HashMap<(String, u16), Option<LoadedFont>>,
    image_cache: HashMap<String, Option<Arc<Pixmap>>>,
}

impl Renderer2D {
    /// Creates a new reusable renderer for the given dimensions (clamped to `1..=u16::MAX`).
    pub fn new(width: u32, height: u32) -> Self {
        let w = width.clamp(1, u16::MAX as u32) as u16;
        let h = height.clamp(1, u16::MAX as u32) as u16;
        Self {
            width: w,
            height: h,
            ctx: RenderContext::new(w, h),
            resources: Resources::new(),
            pixmap: Pixmap::new(w, h),
            sans: LoadedFont::from_static(INSTRUMENT_TTF),
            mono: LoadedFont::from_static(MONO_TTF),
            font_cache: HashMap::new(),
            image_cache: HashMap::new(),
        }
    }

    /// Renders a `Scene2D` at time `t` (seconds) and returns straight RGBA8 bytes.
    pub fn render_scene(&mut self, scene: &Scene2D, t: f32) -> Vec<u8> {
        let target_w = scene.width.clamp(1, u16::MAX as u32) as u16;
        let target_h = scene.height.clamp(1, u16::MAX as u32) as u16;
        if target_w != self.width || target_h != self.height {
            self.width = target_w;
            self.height = target_h;
            self.ctx.reset_and_resize(target_w, target_h);
            self.pixmap = Pixmap::new(target_w, target_h);
        } else {
            self.ctx.reset();
        }

        if let Some(bg) = scene.background.as_deref() {
            let [r, g, b, a] = parse_hex_color(bg);
            self.ctx.set_transform(Affine::IDENTITY);
            self.ctx.set_paint(AlphaColor::from_rgba8(r, g, b, a));
            self.ctx
                .fill_rect(&Rect::new(0.0, 0.0, self.width as f64, self.height as f64));
        }

        for layer in &scene.layers {
            self.draw_layer(layer, t, Affine::IDENTITY, 1.0);
        }

        self.ctx.flush();
        self.ctx.render(&mut self.pixmap, &mut self.resources);

        // Convert premultiplied RGBA8 (vello_cpu) to straight RGBA8.
        let mut out = Vec::with_capacity(usize::from(self.width) * usize::from(self.height) * 4);
        for px in self.pixmap.data() {
            if px.a == 0 {
                out.extend_from_slice(&[0, 0, 0, 0]);
            } else if px.a == 255 {
                out.extend_from_slice(&[px.r, px.g, px.b, 255]);
            } else {
                let a = px.a as u16;
                let r = ((px.r as u16 * 255 + a / 2) / a).min(255) as u8;
                let g = ((px.g as u16 * 255 + a / 2) / a).min(255) as u8;
                let b = ((px.b as u16 * 255 + a / 2) / a).min(255) as u8;
                out.extend_from_slice(&[r, g, b, px.a]);
            }
        }
        out
    }

    fn draw_layer(&mut self, layer: &Layer2D, t: f32, parent_xform: Affine, parent_opacity: f32) {
        match layer {
            Layer2D::Group {
                x,
                y,
                scale,
                rotate,
                opacity,
                from,
                to,
                stagger_sec,
                anim,
                children,
            } => {
                if !is_active(*from, *to, t) {
                    return;
                }
                let tr = match anim {
                    Some(a) => a.eval(*x, *y, *scale, *rotate, *opacity, t),
                    None => crate::spec::EvaluatedTransform {
                        x: *x,
                        y: *y,
                        scale: *scale,
                        rotate: *rotate,
                        opacity: *opacity,
                    },
                };
                let eff_opacity = (parent_opacity * tr.opacity).clamp(0.0, 1.0);
                if eff_opacity <= 0.0 {
                    return;
                }
                let local_xform = Affine::translate((tr.x as f64, tr.y as f64))
                    * Affine::rotate((tr.rotate as f64).to_radians())
                    * Affine::scale(tr.scale as f64);
                let composed_xform = parent_xform * local_xform;
                for (idx, child) in children.iter().enumerate() {
                    let child_t = t - idx as f32 * *stagger_sec;
                    self.draw_layer(child, child_t, composed_xform, eff_opacity);
                }
            }
            Layer2D::Mask {
                shape,
                x,
                y,
                width,
                height,
                radius,
                from,
                to,
                children,
            } => {
                if !is_active(*from, *to, t) {
                    return;
                }
                let clip_path = build_mask_path(shape, *x, *y, *width, *height, *radius);
                self.ctx.set_transform(parent_xform);
                self.ctx.push_clip_layer(&clip_path);
                for child in children {
                    self.draw_layer(child, t, parent_xform, parent_opacity);
                }
                self.ctx.pop_layer();
            }
            Layer2D::Shape {
                shape,
                x,
                y,
                width,
                height,
                radius,
                corner_radius,
                d,
                fill,
                stroke,
                stroke_width,
                opacity,
                from,
                to,
                rotate,
                scale,
                points,
                anim,
            } => {
                if !is_active(*from, *to, t) {
                    return;
                }
                let tr = match anim {
                    Some(a) => a.eval(*x, *y, *scale, *rotate, *opacity, t),
                    None => crate::spec::EvaluatedTransform {
                        x: *x,
                        y: *y,
                        scale: *scale,
                        rotate: *rotate,
                        opacity: *opacity,
                    },
                };
                let alpha = (parent_opacity * tr.opacity).clamp(0.0, 1.0);
                if alpha <= 0.0 {
                    return;
                }
                let xform = parent_xform
                    * Affine::translate((tr.x as f64, tr.y as f64))
                    * Affine::rotate((tr.rotate as f64).to_radians())
                    * Affine::scale(tr.scale as f64);
                self.ctx.set_transform(xform);

                let effective_radius = if *corner_radius > 0.0 {
                    *corner_radius
                } else {
                    *radius
                };
                let path = build_shape_path(
                    shape,
                    *width,
                    *height,
                    effective_radius,
                    points,
                    d.as_deref(),
                );
                if let Some(fill_hex) = fill.as_deref() {
                    let [r, g, b, a] = parse_hex_color(fill_hex);
                    let a_eff = (a as f32 * alpha).round().clamp(0.0, 255.0) as u8;
                    self.ctx.set_paint(AlphaColor::from_rgba8(r, g, b, a_eff));
                    self.ctx.fill_path(&path);
                }
                if let Some(stroke_hex) = stroke.as_deref() {
                    let [r, g, b, a] = parse_hex_color(stroke_hex);
                    let a_eff = (a as f32 * alpha).round().clamp(0.0, 255.0) as u8;
                    self.ctx.set_paint(AlphaColor::from_rgba8(r, g, b, a_eff));
                    self.ctx
                        .set_stroke(Stroke::new((*stroke_width).max(0.0) as f64));
                    self.ctx.stroke_path(&path);
                }
            }
            Layer2D::Text {
                content,
                x,
                y,
                size,
                color,
                weight,
                font,
                align,
                opacity,
                from,
                to,
                scale,
                rotate,
                max_width,
                split,
                stagger_sec,
                anim,
            } => {
                if !is_active(*from, *to, t) || content.is_empty() {
                    return;
                }
                let base_alpha = (parent_opacity * *opacity).clamp(0.0, 1.0);
                if base_alpha <= 0.0 || *size <= 0.0 {
                    return;
                }
                let norm_weight = fonts::normalize_weight(*weight);
                let requested = font.as_deref().unwrap_or("").trim();
                let use_mono = requested.to_ascii_lowercase().contains("mono");
                if !requested.is_empty()
                    && !matches!(
                        requested.to_ascii_lowercase().as_str(),
                        "sans" | "default" | "instrument" | "mono" | "monospace"
                    )
                {
                    let key = (requested.to_ascii_lowercase(), norm_weight);
                    if !self.font_cache.contains_key(&key) {
                        let fetched = fonts::resolve_font_bytes(requested, norm_weight)
                            .and_then(LoadedFont::from_owned);
                        self.font_cache.insert(key.clone(), fetched);
                    }
                }
                let loaded = if !requested.is_empty() {
                    let key = (requested.to_ascii_lowercase(), norm_weight);
                    self.font_cache
                        .get(&key)
                        .and_then(|o| o.as_ref())
                        .unwrap_or(if use_mono { &self.mono } else { &self.sans })
                } else {
                    &self.sans
                };
                let upem = loaded.shaper_source.units_per_em().max(1) as f32;
                let px_scale = *size / upem;
                let line_height = *size * 1.25;
                let lines = wrap_lines(loaded, content, px_scale, *max_width);

                let [r, g, b, a] = parse_hex_color(color);

                let split_mode = split.as_deref().map(|s| s.trim().to_ascii_lowercase());
                let is_split = matches!(split_mode.as_deref(), Some("word") | Some("char"));

                let base_xform = parent_xform
                    * Affine::translate((*x as f64, *y as f64))
                    * Affine::rotate((*rotate as f64).to_radians())
                    * Affine::scale(*scale as f64);

                let shaper = ShaperFont::new(&loaded.shaper_source);

                if !is_split {
                    let tr = match anim {
                        Some(an) => an.eval(*x, *y, *scale, *rotate, base_alpha, t),
                        None => crate::spec::EvaluatedTransform {
                            x: *x,
                            y: *y,
                            scale: *scale,
                            rotate: *rotate,
                            opacity: base_alpha,
                        },
                    };
                    let eff_alpha = tr.opacity.clamp(0.0, 1.0);
                    if eff_alpha <= 0.0 {
                        return;
                    }
                    let a_eff = (a as f32 * eff_alpha).round().clamp(0.0, 255.0) as u8;
                    let text_xform = parent_xform
                        * Affine::translate((tr.x as f64, tr.y as f64))
                        * Affine::rotate((tr.rotate as f64).to_radians())
                        * Affine::scale(tr.scale as f64);

                    self.ctx.set_paint(AlphaColor::from_rgba8(r, g, b, a_eff));
                    for (line_idx, line) in lines.iter().enumerate() {
                        let shaped = shape_line(&shaper, line, px_scale);
                        let align_dx = match align.as_deref().unwrap_or("left") {
                            "center" | "centre" => -shaped.width * 0.5,
                            "right" => -shaped.width,
                            _ => 0.0,
                        };
                        let baseline_y = *size + line_idx as f32 * line_height;
                        let line_xform =
                            text_xform * Affine::translate((align_dx as f64, baseline_y as f64));
                        self.ctx.set_transform(line_xform);

                        let _ = self
                            .ctx
                            .glyph_run(&mut self.resources, &loaded.font_data)
                            .font_size(*size)
                            .fill_glyphs(shaped.glyphs.into_iter());
                    }
                } else {
                    let by_char = matches!(split_mode.as_deref(), Some("char"));
                    let mut token_idx = 0usize;
                    for (line_idx, line) in lines.iter().enumerate() {
                        let full_width = measure_width(&shaper, line, px_scale);
                        let align_dx = match align.as_deref().unwrap_or("left") {
                            "center" | "centre" => -full_width * 0.5,
                            "right" => -full_width,
                            _ => 0.0,
                        };
                        let baseline_y = *size + line_idx as f32 * line_height;
                        let tokens = split_tokens(line, by_char);
                        let mut pen_x = 0.0f32;
                        for (tok_text, is_whitespace) in tokens {
                            let shaped = shape_line(&shaper, &tok_text, px_scale);
                            if !is_whitespace {
                                let local_t = t - token_idx as f32 * *stagger_sec;
                                let tok_tr = match anim {
                                    Some(an) => an.eval(0.0, 0.0, 1.0, 0.0, base_alpha, local_t),
                                    None => {
                                        let fade = if *stagger_sec > 0.0 {
                                            if local_t < 0.0 {
                                                0.0
                                            } else {
                                                (local_t / 0.15).min(1.0)
                                            }
                                        } else {
                                            1.0
                                        };
                                        crate::spec::EvaluatedTransform {
                                            x: 0.0,
                                            y: 0.0,
                                            scale: 1.0,
                                            rotate: 0.0,
                                            opacity: base_alpha * fade,
                                        }
                                    }
                                };
                                let eff_alpha = tok_tr.opacity.clamp(0.0, 1.0);
                                if eff_alpha > 0.0 {
                                    let a_eff =
                                        (a as f32 * eff_alpha).round().clamp(0.0, 255.0) as u8;
                                    self.ctx.set_paint(AlphaColor::from_rgba8(r, g, b, a_eff));
                                    let tok_xform = base_xform
                                        * Affine::translate((
                                            (align_dx + pen_x + tok_tr.x) as f64,
                                            (baseline_y + tok_tr.y) as f64,
                                        ))
                                        * Affine::rotate((tok_tr.rotate as f64).to_radians())
                                        * Affine::scale(tok_tr.scale as f64);
                                    self.ctx.set_transform(tok_xform);
                                    let _ = self
                                        .ctx
                                        .glyph_run(&mut self.resources, &loaded.font_data)
                                        .font_size(*size)
                                        .fill_glyphs(shaped.glyphs.into_iter());
                                }
                                token_idx += 1;
                            }
                            pen_x += shaped.width;
                        }
                    }
                }
            }
            Layer2D::Image {
                path,
                x,
                y,
                width,
                height,
                opacity,
                rotate,
                scale,
                flip_x,
                from,
                to,
                anim,
            } => {
                if !is_active(*from, *to, t) {
                    return;
                }
                let tr = match anim {
                    Some(a) => a.eval(*x, *y, *scale, *rotate, *opacity, t),
                    None => crate::spec::EvaluatedTransform {
                        x: *x,
                        y: *y,
                        scale: *scale,
                        rotate: *rotate,
                        opacity: *opacity,
                    },
                };
                let alpha = (parent_opacity * tr.opacity).clamp(0.0, 1.0);
                if alpha <= 0.0 || *width <= 0.0 || *height <= 0.0 {
                    return;
                }
                let cached = self.image_cache.entry(path.clone()).or_insert_with(|| {
                    let f = File::open(path).ok()?;
                    let pix = Pixmap::from_png(BufReader::new(f)).ok()?;
                    Some(Arc::new(pix))
                });
                let Some(pix) = cached.clone() else {
                    return;
                };
                let pw = pix.width().max(1) as f64;
                let ph = pix.height().max(1) as f64;
                let sx = (*width as f64 * tr.scale as f64) / pw;
                let sy = (*height as f64 * tr.scale as f64) / ph;
                let local_xform = if *flip_x {
                    Affine::translate((tr.x as f64 + *width as f64 * tr.scale as f64, tr.y as f64))
                        * Affine::rotate((tr.rotate as f64).to_radians())
                        * Affine::scale_non_uniform(-sx, sy)
                } else {
                    Affine::translate((tr.x as f64, tr.y as f64))
                        * Affine::rotate((tr.rotate as f64).to_radians())
                        * Affine::scale_non_uniform(sx, sy)
                };
                let img = Image {
                    image: ImageSource::Pixmap(pix),
                    sampler: peniko::ImageSampler {
                        x_extend: peniko::Extend::Pad,
                        y_extend: peniko::Extend::Pad,
                        quality: peniko::ImageQuality::Medium,
                        alpha,
                    },
                };
                self.ctx.set_transform(parent_xform * local_xform);
                self.ctx.set_paint_transform(Affine::IDENTITY);
                self.ctx.set_paint(img);
                self.ctx.fill_rect(&Rect::new(0.0, 0.0, pw, ph));
            }
        }
    }
}

/// Convenience helper for rendering a slice of layers into straight RGBA8 bytes.
pub fn render_frame(layers: &[Layer2D], width: u32, height: u32, t: f32) -> Vec<u8> {
    let scene = Scene2D {
        width,
        height,
        background: None,
        layers: layers.to_vec(),
    };
    let mut renderer = Renderer2D::new(width, height);
    renderer.render_scene(&scene, t)
}

fn is_active(from: Option<f32>, to: Option<f32>, t: f32) -> bool {
    if let Some(f) = from {
        if t < f {
            return false;
        }
    }
    if let Some(end) = to {
        if t > end {
            return false;
        }
    }
    true
}

fn split_tokens(line: &str, by_char: bool) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    if by_char {
        for ch in line.chars() {
            out.push((ch.to_string(), ch.is_whitespace()));
        }
        return out;
    }
    let mut buf = String::new();
    let mut in_ws = None;
    for ch in line.chars() {
        let ws = ch.is_whitespace();
        match in_ws {
            None => {
                in_ws = Some(ws);
                buf.push(ch);
            }
            Some(prev) if prev == ws => buf.push(ch),
            Some(prev) => {
                out.push((std::mem::take(&mut buf), prev));
                in_ws = Some(ws);
                buf.push(ch);
            }
        }
    }
    if let Some(prev) = in_ws {
        if !buf.is_empty() {
            out.push((buf, prev));
        }
    }
    out
}

fn build_mask_path(shape: &str, x: f32, y: f32, width: f32, height: f32, radius: f32) -> BezPath {
    match shape {
        "circle" => {
            let r = if radius > 0.0 {
                radius
            } else {
                width.min(height) * 0.5
            };
            Circle::new((x as f64, y as f64), r as f64).to_path(0.1)
        }
        _ => {
            if radius > 0.0 {
                RoundedRect::new(
                    x as f64,
                    y as f64,
                    (x + width) as f64,
                    (y + height) as f64,
                    radius as f64,
                )
                .to_path(0.1)
            } else {
                Rect::new(x as f64, y as f64, (x + width) as f64, (y + height) as f64).to_path(0.1)
            }
        }
    }
}

fn build_shape_path(
    shape: &str,
    width: f32,
    height: f32,
    radius: f32,
    points: &[[f32; 2]],
    svg_d: Option<&str>,
) -> BezPath {
    if let Some(d) = svg_d.map(str::trim).filter(|s| !s.is_empty()) {
        return BezPath::from_svg(d).unwrap_or_default();
    }
    match shape {
        "circle" => {
            let r = if radius > 0.0 {
                radius
            } else {
                width.min(height) * 0.5
            };
            Circle::new((0.0, 0.0), r as f64).to_path(0.1)
        }
        "line" => {
            if points.len() >= 2 {
                Line::new(
                    (points[0][0] as f64, points[0][1] as f64),
                    (points[1][0] as f64, points[1][1] as f64),
                )
                .to_path(0.1)
            } else {
                Line::new((0.0, 0.0), (width as f64, height as f64)).to_path(0.1)
            }
        }
        "path" => {
            let mut p = BezPath::new();
            if let Some(first) = points.first() {
                p.move_to(Point::new(first[0] as f64, first[1] as f64));
                for pt in &points[1..] {
                    p.line_to(Point::new(pt[0] as f64, pt[1] as f64));
                }
            }
            p
        }
        _ => {
            if radius > 0.0 {
                RoundedRect::new(0.0, 0.0, width as f64, height as f64, radius as f64).to_path(0.1)
            } else {
                Rect::new(0.0, 0.0, width as f64, height as f64).to_path(0.1)
            }
        }
    }
}

struct ShapedLine {
    glyphs: Vec<Glyph>,
    width: f32,
}

fn shape_line(shaper: &ShaperFont<'_, '_>, text: &str, px_scale: f32) -> ShapedLine {
    let mut buf = Buffer::new();
    buf.push_str(text);
    buf.guess_segment_properties();
    let _ = shape(shaper, &mut buf, ShapeOptions::default());

    let infos = buf.glyph_infos();
    let positions = buf.glyph_positions();
    let mut glyphs = Vec::with_capacity(infos.len());
    let mut pen_x = 0.0f32;
    for (info, pos) in infos.iter().zip(positions.iter()) {
        glyphs.push(Glyph {
            id: info.glyph_id,
            x: pen_x + pos.x_offset as f32 * px_scale,
            y: -pos.y_offset as f32 * px_scale,
        });
        pen_x += pos.x_advance as f32 * px_scale;
    }
    ShapedLine {
        glyphs,
        width: pen_x,
    }
}

fn measure_width(shaper: &ShaperFont<'_, '_>, text: &str, px_scale: f32) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let mut buf = Buffer::new();
    buf.push_str(text);
    buf.guess_segment_properties();
    let _ = shape(shaper, &mut buf, ShapeOptions::default());
    buf.glyph_positions()
        .iter()
        .map(|p| p.x_advance as f32 * px_scale)
        .sum()
}

fn wrap_lines(
    loaded: &LoadedFont,
    content: &str,
    px_scale: f32,
    max_width: Option<f32>,
) -> Vec<String> {
    let Some(max_w) = max_width.filter(|w| *w > 0.0) else {
        return content.split('\n').map(|s| s.to_string()).collect();
    };
    let shaper = ShaperFont::new(&loaded.shaper_source);
    let mut out = Vec::new();
    for para in content.split('\n') {
        let mut current = String::new();
        for word in para.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            if !current.is_empty() && measure_width(&shaper, &candidate, px_scale) > max_w {
                out.push(current);
                current = word.to_string();
            } else {
                current = candidate;
            }
        }
        out.push(current);
    }
    out
}
