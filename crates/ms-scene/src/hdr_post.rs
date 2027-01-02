//! Linear HDR buffer with camera exposure, multi-level bloom, and filmic tone mapping.

use std::f64::consts::{LN_2, LOG2_E};
use std::io::{self, ErrorKind};

use glam::Vec3;

fn invalid(msg: &'static str) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, msg)
}

/// Camera exposure expressed as EV100 (each +1 EV halves image brightness).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExposureSettings {
    pub ev100: f32,
}

impl Default for ExposureSettings {
    fn default() -> Self {
        Self::NEUTRAL
    }
}

impl ExposureSettings {
    /// Leaves linear scene radiance unchanged (`1 / (1.2 * 2^ev100) ≈ 1.0`).
    pub const NEUTRAL: Self = Self {
        ev100: -0.263_034_4,
    };

    /// Computes EV100 from aperture f-number, shutter time in seconds, and ISO sensitivity.
    pub fn from_camera(f_number: f32, seconds: f32, iso: f32) -> Self {
        let ratio = (f64::from(f_number) * f64::from(f_number)) / f64::from(seconds) * 100.0
            / f64::from(iso);
        let ev100 = if ratio >= f64::MIN_POSITIVE && ratio.is_finite() {
            (ratio.ln() * LOG2_E) as f32
        } else {
            f32::NAN
        };
        Self { ev100 }
    }

    pub fn validate(&self) -> io::Result<()> {
        if self.ev100.is_finite() && self.ev100.abs() <= 64.0 {
            Ok(())
        } else {
            Err(invalid("ev100 must be finite and between -64 and 64"))
        }
    }

    /// Linear gain multiplier derived from EV100.
    pub fn multiplier(&self) -> f32 {
        ((-f64::from(self.ev100) * LN_2).exp() / 1.2) as f32
    }
}

/// Multi-level energy-conserving bloom settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BloomConfig {
    pub intensity: f32,
    pub scatter: f32,
    pub levels: u8,
}

impl Default for BloomConfig {
    fn default() -> Self {
        Self {
            intensity: 0.05,
            scatter: 0.7,
            levels: 4,
        }
    }
}

impl BloomConfig {
    pub fn validate(&self) -> io::Result<()> {
        if !(0.0..=1.0).contains(&self.intensity) || !(0.0..=1.0).contains(&self.scatter) {
            return Err(invalid("bloom intensity and scatter must be in 0..=1"));
        }
        if !(1..=12).contains(&self.levels) {
            return Err(invalid("bloom levels must be in 1..=12"));
        }
        Ok(())
    }
}

/// Tone-mapping operator converting linear scene-referred RGB to display `[0, 1]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToneMapper {
    #[default]
    Aces,
    Agx,
    Reinhard,
    Linear,
}

impl ToneMapper {
    /// Parses a tone-mapper name case-insensitively.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "aces" => Some(Self::Aces),
            "agx" => Some(Self::Agx),
            "reinhard" => Some(Self::Reinhard),
            "linear" => Some(Self::Linear),
            _ => None,
        }
    }

    /// Maps linear scene RGB into linear display RGB in `[0, 1]`.
    pub fn apply(self, color: Vec3) -> Vec3 {
        let c = color.max(Vec3::ZERO).min(Vec3::splat(1e12));
        match self {
            Self::Linear => c.min(Vec3::ONE),
            Self::Reinhard => c / (c + Vec3::ONE),
            Self::Aces => {
                let num = c * (c * 2.51 + Vec3::splat(0.03));
                let den = c * (c * 2.43 + Vec3::splat(0.59)) + Vec3::splat(0.14);
                (num / den).clamp(Vec3::ZERO, Vec3::ONE)
            }
            Self::Agx => {
                const MIN_EV: f64 = -12.47393;
                const MAX_EV: f64 = 4.026069;
                let inset = [
                    0.842_479_05 * c.x + 0.078_433_6 * c.y + 0.079_223_745 * c.z,
                    0.042_328_242 * c.x + 0.878_468_63 * c.y + 0.079_166_13 * c.z,
                    0.042_375_655 * c.x + 0.078_433_6 * c.y + 0.879_143 * c.z,
                ];
                let curve = |x: f32| {
                    let ev = f64::from(x.max(1e-10)).ln() * LOG2_E;
                    let t = ((ev - MIN_EV) / (MAX_EV - MIN_EV)).clamp(0.0, 1.0);
                    let high = ((15.5 * t - 40.14) * t + 31.96) * t - 6.868;
                    ((((high * t + 0.4298) * t + 0.1191) * t) - 0.00232) as f32
                };
                let v = Vec3::from_array(inset.map(curve));
                let outset = [
                    1.196_879 * v.x - 0.098_020_88 * v.y - 0.099_029_74 * v.z,
                    -0.052_896_85 * v.x + 1.151_903_1 * v.y - 0.098_961_18 * v.z,
                    -0.052_971_636 * v.x - 0.098_043_45 * v.y + 1.151_073_7 * v.z,
                ];
                Vec3::from_array(outset.map(|x| x.clamp(0.0, 1.0).powf(2.2)))
            }
        }
    }
}

/// Linear floating-point RGB image buffer.
#[derive(Debug, Clone, PartialEq)]
pub struct HdrBuffer {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Vec3>,
}

impl HdrBuffer {
    pub fn new(width: u32, height: u32, pixels: Vec<Vec3>) -> io::Result<Self> {
        let expected = (width as usize)
            .checked_mul(height as usize)
            .ok_or_else(|| invalid("HDR buffer dimensions overflow"))?;
        if pixels.len() != expected {
            return Err(invalid("HDR buffer pixel count does not match dimensions"));
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn filled(width: u32, height: u32, color: Vec3) -> io::Result<Self> {
        let count = (width as usize)
            .checked_mul(height as usize)
            .ok_or_else(|| invalid("HDR buffer dimensions overflow"))?;
        Ok(Self {
            width,
            height,
            pixels: vec![color; count],
        })
    }

    /// Scales all pixels by the camera exposure multiplier.
    pub fn expose(&mut self, settings: ExposureSettings) -> io::Result<()> {
        settings.validate()?;
        let gain = settings.multiplier();
        for c in &mut self.pixels {
            *c = Vec3::new(
                clamp_finite(c.x * gain, c.x),
                clamp_finite(c.y * gain, c.y),
                clamp_finite(c.z * gain, c.z),
            );
        }
        Ok(())
    }

    /// Applies multi-level separable downsample/upsample bloom in place.
    pub fn apply_bloom(&mut self, config: &BloomConfig) -> io::Result<()> {
        config.validate()?;
        if self.width == 0 || self.height == 0 || config.intensity == 0.0 {
            return Ok(());
        }

        let mut levels: Vec<(usize, usize, Vec<Vec3>)> = Vec::new();
        let clamped_base = self
            .pixels
            .iter()
            .map(|c| c.max(Vec3::ZERO).min(Vec3::splat(1e12)))
            .collect();
        levels.push((self.width as usize, self.height as usize, clamped_base));

        for _ in 0..config.levels {
            let (w, h, ref src) = levels[levels.len() - 1];
            if w.min(h) <= 1 {
                break;
            }
            let nw = w.div_ceil(2);
            let nh = h.div_ceil(2);
            let mut dst = vec![Vec3::ZERO; nw * nh];
            for y in 0..nh {
                for x in 0..nw {
                    dst[y * nw + x] = sample_downsample(src, w, h, x * 2, y * 2);
                }
            }
            levels.push((nw, nh, dst));
        }

        let mut wide = levels.pop().expect("at least base level exists");
        while let Some((w, h, mut own)) = levels.pop() {
            let blend = if levels.is_empty() {
                config.intensity
            } else {
                config.scatter
            };
            let (ww, wh, ref wbuf) = wide;
            for y in 0..h {
                for x in 0..w {
                    let up = sample_upsample(wbuf, ww, wh, x, y, w, h);
                    let idx = y * w + x;
                    own[idx] = own[idx] * (1.0 - blend) + up * blend;
                }
            }
            wide = (w, h, own);
        }

        self.pixels = wide.2;
        Ok(())
    }

    /// Tone-maps the HDR buffer and encodes each channel to 8-bit sRGB (`width * height * 3` bytes).
    pub fn tone_map_u8(&self, tone_mapper: ToneMapper) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.pixels.len().saturating_mul(3));
        for &c in &self.pixels {
            let mapped = tone_mapper.apply(c);
            out.push(linear_to_srgb_u8(mapped.x));
            out.push(linear_to_srgb_u8(mapped.y));
            out.push(linear_to_srgb_u8(mapped.z));
        }
        out
    }
}

#[inline]
fn clamp_finite(scaled: f32, original: f32) -> f32 {
    if scaled.is_infinite() && original.is_finite() {
        f32::MAX.copysign(scaled)
    } else {
        scaled
    }
}

#[inline]
fn linear_to_srgb_u8(x: f32) -> u8 {
    let v = if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) };
    let srgb = if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0 + 0.5).clamp(0.0, 255.0) as u8
}

#[inline]
fn mirror_coord(coord: isize, size: usize) -> usize {
    if size <= 1 {
        return 0;
    }
    let period = (size as isize) * 2 - 2;
    let m = coord.rem_euclid(period);
    if m < size as isize {
        m as usize
    } else {
        (period - m) as usize
    }
}

#[inline]
fn sample_downsample(src: &[Vec3], w: usize, h: usize, cx: usize, cy: usize) -> Vec3 {
    let mut sum = Vec3::ZERO;
    let mut weight = 0.0_f32;
    for dy in -1_isize..=1 {
        let wy = if dy == 0 { 2.0 } else { 1.0 };
        let sy = mirror_coord(cy as isize + dy, h);
        for dx in -1_isize..=1 {
            let wx = if dx == 0 { 2.0 } else { 1.0 };
            let sx = mirror_coord(cx as isize + dx, w);
            let tap_w = wx * wy;
            sum += src[sy * w + sx] * tap_w;
            weight += tap_w;
        }
    }
    sum / weight
}

#[inline]
fn sample_upsample(
    src: &[Vec3],
    sw: usize,
    sh: usize,
    x: usize,
    y: usize,
    dw: usize,
    dh: usize,
) -> Vec3 {
    let fx = (x as f32 + 0.5) * (sw as f32 / dw as f32) - 0.5;
    let fy = (y as f32 + 0.5) * (sh as f32 / dh as f32) - 0.5;
    let x0 = fx.floor() as isize;
    let y0 = fy.floor() as isize;
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;

    let sx0 = mirror_coord(x0, sw);
    let sx1 = mirror_coord(x0 + 1, sw);
    let sy0 = mirror_coord(y0, sh);
    let sy1 = mirror_coord(y0 + 1, sh);

    let top = src[sy0 * sw + sx0].lerp(src[sy0 * sw + sx1], tx);
    let bot = src[sy1 * sw + sx0].lerp(src[sy1 * sw + sx1], tx);
    top.lerp(bot, ty)
}
