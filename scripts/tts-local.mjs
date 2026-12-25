#!/usr/bin/env node
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

const text = arg('text');
const out = arg('out');
const lang = arg('lang', 'fr-FR');

if (!text || !out) {
  console.error('Missing --text or --out');
  process.exit(1);
}

fs.mkdirSync(path.dirname(out), { recursive: true });
const tmpWav = path.join(os.tmpdir(), `ms_tts_${Date.now()}.wav`);

// Local Windows SAPI offline synthesizer -> FFmpeg MP3 (zero API key, 100% local)
if (process.platform === 'win32') {
  const safeText = text.replace(/'/g, "''");
  const langPrefix = lang.split('-')[0].toLowerCase();
  const psScript = `
Add-Type -AssemblyName System.Speech
$synth = New-Object System.Speech.Synthesis.SpeechSynthesizer
$match = $synth.GetInstalledVoices() | Where-Object { $_.VoiceInfo.Culture.Name.ToLower().StartsWith('${langPrefix}') } | Select-Object -First 1
if ($match) { $synth.SelectVoice($match.VoiceInfo.Name) }
$synth.SetOutputToWaveFile('${tmpWav.replace(/\\/g, '\\\\')}')
$synth.Speak('${safeText}')
$synth.Dispose()
`;
  execFileSync('powershell.exe', ['-NoProfile', '-Command', psScript], { stdio: 'pipe' });
  execFileSync('ffmpeg', ['-y', '-i', tmpWav, '-c:a', 'libmp3lame', '-b:a', '192k', out], {
    stdio: 'pipe',
  });
  fs.rmSync(tmpWav, { force: true });
  console.log('TTS_LOCAL_OK:', out);
} else {
  console.error('Local Windows SAPI TTS is only available on Windows; use external API mode on Linux/macOS.');
  process.exit(1);
}
