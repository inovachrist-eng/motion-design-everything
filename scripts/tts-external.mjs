#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

const text = arg('text');
const out = arg('out');
const voice = arg('voice', 'alloy');
const provider = arg('provider', 'openai');

if (!text || !out) {
  console.error('Missing --text or --out');
  process.exit(1);
}

fs.mkdirSync(path.dirname(out), { recursive: true });

if (provider === 'openai') {
  const key = process.env.MOTION_STUDIO_TTS_API_KEY || process.env.OPENAI_API_KEY;
  if (!key) {
    console.error('Clé API OpenAI manquante (renseignez-la dans le Portail ou via OPENAI_API_KEY).');
    process.exit(1);
  }
  const res = await fetch('https://api.openai.com/v1/audio/speech', {
    method: 'POST',
    headers: {
      Authorization: `Bearer ${key}`,
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({ model: 'gpt-4o-mini-tts', voice, input: text, response_format: 'mp3' }),
  });
  if (!res.ok) {
    console.error(`OpenAI TTS error ${res.status}: ${await res.text()}`);
    process.exit(1);
  }
  const buf = Buffer.from(await res.arrayBuffer());
  fs.writeFileSync(out, buf);
  console.log('TTS_EXTERNAL_OK:', out);
} else if (provider === 'elevenlabs') {
  const key = process.env.MOTION_STUDIO_TTS_API_KEY || process.env.ELEVENLABS_API_KEY;
  if (!key) {
    console.error('Clé API ElevenLabs manquante (renseignez-la dans le Portail ou via ELEVENLABS_API_KEY).');
    process.exit(1);
  }
  const res = await fetch(`https://api.elevenlabs.io/v1/text-to-speech/${encodeURIComponent(voice)}`, {
    method: 'POST',
    headers: {
      'xi-api-key': key,
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({ text, model_id: 'eleven_multilingual_v2' }),
  });
  if (!res.ok) {
    console.error(`ElevenLabs TTS error ${res.status}: ${await res.text()}`);
    process.exit(1);
  }
  const buf = Buffer.from(await res.arrayBuffer());
  fs.writeFileSync(out, buf);
  console.log('TTS_EXTERNAL_OK:', out);
} else {
  console.error(`Unsupported external TTS provider: ${provider}`);
  process.exit(1);
}
