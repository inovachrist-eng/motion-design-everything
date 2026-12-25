use ms_core::{new_id, CoreError, SynthesizeTtsInput, SynthesizeTtsOutput, TtsMode, TtsVoice};
use std::path::Path;
use tokio::process::Command;

pub fn list_voices(mode_filter: Option<&str>, lang_filter: Option<&str>) -> Vec<TtsVoice> {
    let all = vec![
        v(
            "fr-FR-HenriNeural",
            "Henri — Français (Neural Humain)",
            "fr-FR",
            "male",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "fr-FR-DeniseNeural",
            "Denise — Français (Neural Humain)",
            "fr-FR",
            "female",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "fr-CA-SylvieNeural",
            "Sylvie — Français CA (Neural)",
            "fr-CA",
            "female",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "en-US-AndrewNeural",
            "Andrew — English US (Neural)",
            "en-US",
            "male",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "en-US-EmmaNeural",
            "Emma — English US (Neural)",
            "en-US",
            "female",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "es-ES-AlvaroNeural",
            "Alvaro — Español (Neural)",
            "es-ES",
            "male",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "de-DE-ConradNeural",
            "Conrad — Deutsch (Neural)",
            "de-DE",
            "male",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "it-IT-DiegoNeural",
            "Diego — Italiano (Neural)",
            "it-IT",
            "male",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "pt-BR-AntonioNeural",
            "Antonio — Português (Neural)",
            "pt-BR",
            "male",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "ar-SA-HamedNeural",
            "Hamed — العربية (Neural)",
            "ar-SA",
            "male",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "ja-JP-KeitaNeural",
            "Keita — 日本語 (Neural)",
            "ja-JP",
            "male",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "zh-CN-YunxiNeural",
            "Yunxi — 中文 (Neural)",
            "zh-CN",
            "male",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "nl-NL-MaartenNeural",
            "Maarten — Nederlands (Neural)",
            "nl-NL",
            "male",
            "edge-neural",
            TtsMode::Local,
        ),
        v(
            "sapi-offline",
            "Voix Système Offline (100% Hors-ligne)",
            "fr-FR",
            "neutral",
            "local-offline",
            TtsMode::Local,
        ),
        v(
            "alloy",
            "OpenAI Alloy (Multilingue)",
            "multi",
            "neutral",
            "openai",
            TtsMode::External,
        ),
        v(
            "onyx",
            "OpenAI Onyx (Multilingue)",
            "multi",
            "male",
            "openai",
            TtsMode::External,
        ),
        v(
            "nova",
            "OpenAI Nova (Multilingue)",
            "multi",
            "female",
            "openai",
            TtsMode::External,
        ),
        v(
            "21m00Tcm4TlvDq8ikWAM",
            "ElevenLabs Rachel (Multilingue)",
            "multi",
            "female",
            "elevenlabs",
            TtsMode::External,
        ),
    ];

    all.into_iter()
        .filter(|voice| {
            let ok_mode = mode_filter.is_none_or(|m| voice.mode.as_str() == m);
            let ok_lang = lang_filter.is_none_or(|l| {
                let needle = l.to_ascii_lowercase();
                voice.lang == "multi" || voice.lang.to_ascii_lowercase().starts_with(&needle)
            });
            ok_mode && ok_lang
        })
        .collect()
}

fn v(id: &str, name: &str, lang: &str, gender: &str, provider: &str, mode: TtsMode) -> TtsVoice {
    TtsVoice {
        id: id.into(),
        name: name.into(),
        lang: lang.into(),
        gender: gender.into(),
        provider: provider.into(),
        mode,
    }
}

pub async fn synthesize_tts(
    data_dir: &Path,
    input: SynthesizeTtsInput,
) -> Result<SynthesizeTtsOutput, CoreError> {
    let text = input.text.trim();
    if text.is_empty() {
        return Err(CoreError::Validation("TTS text cannot be empty".into()));
    }

    let mode = input.mode.unwrap_or(TtsMode::Local);
    let lang = input.lang.unwrap_or_else(|| "fr-FR".into());
    let voice = input.voice.unwrap_or_else(|| match mode {
        TtsMode::Local => "fr-FR-HenriNeural".into(),
        TtsMode::External => "alloy".into(),
    });
    let provider = input.provider.unwrap_or_else(|| match mode {
        TtsMode::Local => "edge-neural".into(),
        TtsMode::External => "openai".into(),
    });
    let rate = input.rate.unwrap_or_else(|| "+4%".into());

    let audio_dir = data_dir.join("audio");
    std::fs::create_dir_all(&audio_dir)
        .map_err(|e| CoreError::Internal(format!("create audio dir: {e}")))?;

    let id = new_id();
    let filename = format!("tts_{}.mp3", id[..10].to_lowercase());
    let output_path = audio_dir.join(&filename);

    let script = match mode {
        TtsMode::Local => "scripts/tts-local.mjs",
        TtsMode::External => "scripts/tts-external.mjs",
    };

    let mut cmd = Command::new("node");
    cmd.arg(script)
        .arg("--text")
        .arg(text)
        .arg("--lang")
        .arg(&lang)
        .arg("--voice")
        .arg(&voice)
        .arg("--rate")
        .arg(&rate)
        .arg("--provider")
        .arg(&provider)
        .arg("--out")
        .arg(&output_path);

    if let Some(key) = input.api_key {
        if !key.trim().is_empty() {
            cmd.env("MOTION_STUDIO_TTS_API_KEY", key.trim());
        }
    }

    let out = cmd
        .output()
        .await
        .map_err(|e| CoreError::Internal(format!("spawn TTS script: {e}")))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(CoreError::Validation(if err.is_empty() {
            "TTS synthesis failed".into()
        } else {
            err
        }));
    }

    let meta = std::fs::metadata(&output_path)
        .map_err(|e| CoreError::Internal(format!("read TTS output: {e}")))?;

    Ok(SynthesizeTtsOutput {
        id,
        filename: filename.clone(),
        output_path: output_path.to_string_lossy().to_string(),
        url: format!("/api/audio/{filename}"),
        size_bytes: meta.len() as i64,
        mode: mode.as_str().into(),
        provider,
        voice,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_multilingual_local_and_external_voices() {
        let all = list_voices(None, None);
        assert!(all.len() >= 16);
        let fr = list_voices(Some("local"), Some("fr"));
        assert!(fr.len() >= 3);
        let ext = list_voices(Some("external"), None);
        assert!(ext.len() >= 4);
    }
}
