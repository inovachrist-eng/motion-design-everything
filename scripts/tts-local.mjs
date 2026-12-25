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
const voice = arg('voice', 'fr-FR-HenriNeural');
const rate = arg('rate', '+4%');
const provider = arg('provider', 'edge-neural');

if (!text || !out) {
  console.error('Missing --text or --out');
  process.exit(1);
}

fs.mkdirSync(path.dirname(out), { recursive: true });

async function synthesizeEdgeNeural() {
  const { MsEdgeTTS, OUTPUT_FORMAT } = await import('msedge-tts');
  const tts = new MsEdgeTTS();
  await tts.setMetadata(voice, OUTPUT_FORMAT.AUDIO_24KHZ_96KBITRATE_MONO_MP3);
  const { audioStream } = tts.toStream(text, { rate });
  const chunks = [];
  await new Promise((resolve, reject) => {
    audioStream.on('data', (c) => chunks.push(c));
    audioStream.on('end', resolve);
    audioStream.on('error', reject);
  });
  const buf = Buffer.concat(chunks);
  if (buf.length < 512) throw new Error('Empty Edge Neural audio stream');
  fs.writeFileSync(out, buf);
  console.log('TTS_EDGE_NEURAL_OK:', out, buf.length, 'bytes');
}

function synthesizeWindowsOffline() {
  if (process.platform !== 'win32') {
    throw new Error('Offline SAPI fallback only available on Windows');
  }
  const tmpWav = path.join(os.tmpdir(), `ms_tts_${Date.now()}.wav`);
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
  console.log('TTS_LOCAL_OFFLINE_OK:', out);
}

if (provider === 'local-offline') {
  synthesizeWindowsOffline();
} else {
  try {
    await synthesizeEdgeNeural();
  } catch (err) {
    console.error('Edge Neural failed, falling back to offline SAPI:', err?.message || err);
    synthesizeWindowsOffline();
  }
}
