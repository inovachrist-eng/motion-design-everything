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
const timingOut = arg('timing-out', out ? `${out}.timing.json` : '');
const lang = arg('lang', 'fr-FR');
const voice = arg('voice', 'fr-FR-HenriNeural');
const rate = arg('rate', '+4%');
const provider = arg('provider', 'edge-neural');

if (!text || !out) {
  console.error('Missing --text or --out');
  process.exit(1);
}

fs.mkdirSync(path.dirname(out), { recursive: true });

function probeDurationSec(filePath) {
  try {
    const raw = execFileSync(
      'ffprobe',
      ['-v', 'error', '-show_entries', 'format=duration', '-of', 'default=noprint_wrappers=1:nokey=1', filePath],
      { encoding: 'utf8', windowsHide: true },
    );
    const val = parseFloat(raw.trim());
    return Number.isFinite(val) && val > 0 ? val : 0;
  } catch {
    return 0;
  }
}

function buildProportionalSentences(inputText, totalDur) {
  const parts = inputText
    .split(/(?<=[.!?])\s+/)
    .map((s) => s.trim())
    .filter(Boolean);
  if (!parts.length) return [];
  const totalChars = Math.max(1, parts.reduce((acc, s) => acc + s.length, 0));
  let cursor = 0;
  return parts.map((s) => {
    const dur = (s.length / totalChars) * totalDur;
    const item = {
      text: s,
      startSec: Number(cursor.toFixed(3)),
      endSec: Number((cursor + dur).toFixed(3)),
    };
    cursor += dur;
    return item;
  });
}

function writeTiming(sentences, words) {
  if (!timingOut) return;
  const durationSec = probeDurationSec(out);
  const timingSource = sentences.length > 0 || words.length > 0 ? 'measured' : 'estimated';
  const finalSentences = sentences.length > 0 ? sentences : buildProportionalSentences(text, durationSec || 4);
  fs.writeFileSync(
    timingOut,
    JSON.stringify({ durationSec, timingSource, sentences: finalSentences, words }, null, 2),
    'utf8',
  );
}

async function synthesizeEdgeNeural() {
  const { MsEdgeTTS, OUTPUT_FORMAT } = await import('msedge-tts');
  const tts = new MsEdgeTTS();
  await tts.setMetadata(voice, OUTPUT_FORMAT.AUDIO_24KHZ_96KBITRATE_MONO_MP3, {
    wordBoundaryEnabled: true,
    sentenceBoundaryEnabled: true,
  });
  const { audioStream, metadataStream } = tts.toStream(text, { rate });
  const audioChunks = [];
  const sentences = [];
  const words = [];

  const audioDone = new Promise((resolve, reject) => {
    audioStream.on('data', (c) => audioChunks.push(c));
    audioStream.on('end', resolve);
    audioStream.on('error', reject);
  });

  if (metadataStream) {
    metadataStream.on('data', (chunk) => {
      try {
        const parsed = JSON.parse(chunk.toString('utf8'));
        for (const entry of parsed.Metadata || []) {
          const offsetSec = Number(((entry.Data?.Offset || 0) / 10_000_000).toFixed(3));
          const durSec = Number(((entry.Data?.Duration || 0) / 10_000_000).toFixed(3));
          const txt = entry.Data?.text?.Text || '';
          if (!txt) continue;
          const item = { text: txt, startSec: offsetSec, endSec: Number((offsetSec + durSec).toFixed(3)) };
          if (entry.Type === 'SentenceBoundary') sentences.push(item);
          else if (entry.Type === 'WordBoundary') words.push(item);
        }
      } catch {
        // ignore malformed metadata chunk
      }
    });
    metadataStream.on('error', () => {});
  }

  await audioDone;
  await new Promise((r) => setTimeout(r, 80));
  tts.close();

  const buf = Buffer.concat(audioChunks);
  if (buf.length < 512) throw new Error('Empty Edge Neural audio stream');
  fs.writeFileSync(out, buf);
  writeTiming(sentences, words);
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
$synth.Rate = ${Math.max(-10, Math.min(10, Math.round((Number.parseInt(rate, 10) || 0) / 6)))}
$synth.SetOutputToWaveFile('${tmpWav.replace(/\\/g, '\\\\')}')
$synth.Speak('${safeText}')
$synth.Dispose()
`;
  execFileSync('powershell.exe', ['-NoProfile', '-Command', psScript], { stdio: 'pipe', windowsHide: true });
  execFileSync('ffmpeg', ['-y', '-i', tmpWav, '-c:a', 'libmp3lame', '-b:a', '192k', out], {
    stdio: 'pipe',
    windowsHide: true,
  });
  fs.rmSync(tmpWav, { force: true });
  writeTiming([], []);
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
