use std::fs::File;
use std::io::ErrorKind;
use std::path::Path;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

/// Interleaved floating-point PCM audio buffer.
#[derive(Debug, Clone)]
pub struct AudioPcm {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: usize,
}

impl AudioPcm {
    /// Number of sample frames (samples per channel).
    pub fn frames(&self) -> usize {
        self.samples.len().checked_div(self.channels).unwrap_or(0)
    }

    /// Total duration in seconds.
    pub fn duration_sec(&self) -> f64 {
        if self.sample_rate == 0 || self.channels == 0 {
            0.0
        } else {
            self.frames() as f64 / self.sample_rate as f64
        }
    }

    /// Downmixes to a mono buffer by averaging all channels.
    pub fn to_mono(&self) -> Vec<f32> {
        let ch = self.channels.max(1);
        if ch == 1 {
            return self.samples.clone();
        }
        let frames = self.samples.len() / ch;
        let inv_ch = 1.0 / ch as f32;
        let mut mono = Vec::with_capacity(frames);
        for f in 0..frames {
            let base = f * ch;
            let mut sum = 0.0f32;
            for c in 0..ch {
                sum += self.samples[base + c];
            }
            mono.push(sum * inv_ch);
        }
        mono
    }

    /// Converts to interleaved stereo (2 channels).
    /// - Mono is duplicated to L and R.
    /// - Stereo is cloned as-is.
    /// - Multichannel (>2) takes L/R directly.
    pub fn to_stereo(&self) -> Vec<f32> {
        let ch = self.channels;
        if ch == 0 || self.samples.is_empty() {
            return Vec::new();
        }
        if ch == 2 {
            return self.samples.clone();
        }
        let frames = self.samples.len() / ch;
        let mut stereo = Vec::with_capacity(frames * 2);
        if ch == 1 {
            for &s in &self.samples {
                stereo.push(s);
                stereo.push(s);
            }
        } else {
            for f in 0..frames {
                let base = f * ch;
                stereo.push(self.samples[base]);
                stereo.push(self.samples[base + 1]);
            }
        }
        stereo
    }
}

/// Decodes an audio file (WAV, MP3, OGG/Vorbis, FLAC, AAC, MP4/M4A) into interleaved `f32` PCM.
pub fn decode_file(path: &Path) -> Result<AudioPcm, String> {
    let file = File::open(path).map_err(|e| format!("failed to open {}: {e}", path.display()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| format!("unsupported audio format in {}: {e}", path.display()))?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| format!("no supported audio track found in {}", path.display()))?;

    let track_id = track.id;
    let codec_params = track.codec_params.clone();
    let mut decoder = symphonia::default::get_codecs()
        .make(&codec_params, &DecoderOptions::default())
        .map_err(|e| format!("failed to create decoder for {}: {e}", path.display()))?;

    let mut sample_rate = codec_params.sample_rate.unwrap_or(0);
    let mut channels = codec_params.channels.map(|c| c.count()).unwrap_or(0);
    let mut samples: Vec<f32> = Vec::new();
    let mut sample_buf: Option<SampleBuffer<f32>> = None;
    let mut buf_capacity: u64 = 0;

    loop {
        let packet = match format.next_packet() {
            Ok(pkt) => pkt,
            Err(SymphoniaError::IoError(err)) if err.kind() == ErrorKind::UnexpectedEof => break,
            Err(SymphoniaError::ResetRequired) => break,
            Err(err) => return Err(format!("packet read error in {}: {err}", path.display())),
        };

        if packet.track_id() != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(decoded) => {
                let spec = *decoded.spec();
                let capacity = decoded.capacity() as u64;
                if sample_rate == 0 {
                    sample_rate = spec.rate;
                }
                if channels == 0 {
                    channels = spec.channels.count().max(1);
                }
                if sample_buf.is_none() || buf_capacity < capacity {
                    sample_buf = Some(SampleBuffer::<f32>::new(capacity, spec));
                    buf_capacity = capacity;
                }
                if let Some(buf) = sample_buf.as_mut() {
                    buf.copy_interleaved_ref(decoded);
                    samples.extend_from_slice(buf.samples());
                }
            }
            Err(SymphoniaError::IoError(_)) | Err(SymphoniaError::DecodeError(_)) => continue,
            Err(err) => return Err(format!("decode error in {}: {err}", path.display())),
        }
    }

    if sample_rate == 0 || channels == 0 || samples.is_empty() {
        return Err(format!("no audio samples decoded from {}", path.display()));
    }

    Ok(AudioPcm {
        samples,
        sample_rate,
        channels,
    })
}
