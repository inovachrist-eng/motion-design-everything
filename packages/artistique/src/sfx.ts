import fs from 'node:fs';
import path from 'node:path';
import type { ArtistiqueSceneSpec } from './types.ts';

export type SfxKind =
  | 'whoosh-pan'
  | 'pop-card'
  | 'tick-packet'
  | 'strike-red'
  | 'stamp-thud'
  | 'chime-ok'
  | 'type-key';

export interface SfxEvent {
  timeSec: number;
  sfx: SfxKind;
  volumeDb: number;
}

function writeMonoWav(filePath: string, samples: Float32Array, sampleRate = 48000): void {
  const numSamples = samples.length;
  const dataSize = numSamples * 2;
  const buf = Buffer.alloc(44 + dataSize);
  buf.write('RIFF', 0);
  buf.writeUInt32LE(36 + dataSize, 4);
  buf.write('WAVE', 8);
  buf.write('fmt ', 12);
  buf.writeUInt32LE(16, 16);
  buf.writeUInt16LE(1, 20); // PCM
  buf.writeUInt16LE(1, 22); // mono
  buf.writeUInt32LE(sampleRate, 24);
  buf.writeUInt32LE(sampleRate * 2, 28);
  buf.writeUInt16LE(2, 32);
  buf.writeUInt16LE(16, 34);
  buf.write('data', 36);
  buf.writeUInt32LE(dataSize, 40);
  for (let i = 0; i < numSamples; i++) {
    const v = Math.max(-1, Math.min(1, samples[i]));
    buf.writeInt16LE(Math.round(v * 32767), 44 + i * 2);
  }
  fs.writeFileSync(filePath, buf);
}

function synthSfx(kind: SfxKind, sr = 48000): Float32Array {
  const dur = kind === 'whoosh-pan' ? 0.24 : kind === 'chime-ok' ? 0.28 : kind === 'stamp-thud' ? 0.16 : 0.12;
  const n = Math.floor(sr * dur);
  const out = new Float32Array(n);
  let seed = 1337;
  const rand = () => {
    seed = (seed * 16807) % 2147483647;
    return (seed / 2147483647) * 2 - 1;
  };
  let lp = 0;
  for (let i = 0; i < n; i++) {
    const t = i / sr;
    const p = i / n;
    if (kind === 'whoosh-pan') {
      const env = Math.sin(Math.PI * p) * Math.pow(1 - p, 0.5);
      lp = lp * 0.88 + rand() * 0.12;
      out[i] = lp * env * 0.55;
    } else if (kind === 'pop-card') {
      const freq = 220 + 320 * Math.exp(-t * 32);
      out[i] = Math.sin(2 * Math.PI * freq * t) * Math.exp(-t * 35) * 0.45;
    } else if (kind === 'tick-packet' || kind === 'type-key') {
      const freq = kind === 'type-key' ? 1400 : 980;
      out[i] = (Math.sin(2 * Math.PI * freq * t) * 0.5 + rand() * 0.2) * Math.exp(-t * 65) * 0.35;
    } else if (kind === 'strike-red') {
      const freq = 520 - 260 * p;
      out[i] = Math.sin(2 * Math.PI * freq * t) * Math.exp(-t * 28) * 0.42;
    } else if (kind === 'stamp-thud') {
      const freq = 135 * Math.exp(-t * 18) + 48;
      out[i] = Math.sin(2 * Math.PI * freq * t) * Math.exp(-t * 24) * 0.7;
    } else if (kind === 'chime-ok') {
      const s1 = Math.sin(2 * Math.PI * 587.33 * t);
      const s2 = Math.sin(2 * Math.PI * 880 * t) * 0.6;
      out[i] = (s1 + s2) * Math.exp(-t * 12) * 0.35;
    }
  }
  return out;
}

export function ensureSfxLibrary(cacheDir = path.resolve(process.env.MDE_CACHE_DIR ?? '.media-cache', 'sfx')): Record<SfxKind, string> {
  fs.mkdirSync(cacheDir, { recursive: true });
  const kinds: SfxKind[] = ['whoosh-pan', 'pop-card', 'tick-packet', 'strike-red', 'stamp-thud', 'chime-ok', 'type-key'];
  const map = {} as Record<SfxKind, string>;
  for (const k of kinds) {
    const fp = path.join(cacheDir, `${k}.wav`);
    if (!fs.existsSync(fp)) {
      writeMonoWav(fp, synthSfx(k));
    }
    map[k] = fp;
  }
  return map;
}

export function collectSceneSfxEvents(
  scenes: ArtistiqueSceneSpec[],
  sceneDurations: number[],
): SfxEvent[] {
  const events: SfxEvent[] = [];
  let cursor = 0;
  for (let i = 0; i < scenes.length; i++) {
    const sc = scenes[i];
    const dur = sceneDurations[i] ?? sc.minDuration ?? 5;
    if (sc.layout === 'chapter-card' || sc.cameraMove) {
      events.push({ timeSec: cursor + 0.05, sfx: 'whoosh-pan', volumeDb: -21 });
    }
    if (sc.layout === 'strikethrough-stamp') {
      events.push({ timeSec: cursor + 0.55, sfx: 'strike-red', volumeDb: -19 });
      events.push({ timeSec: cursor + 0.90, sfx: 'stamp-thud', volumeDb: -17 });
    } else if (sc.layout === 'punchline') {
      events.push({ timeSec: cursor + 0.15, sfx: 'pop-card', volumeDb: -20 });
    } else if (sc.layout === 'migration-grid' || sc.layout === 'comparison-matrix') {
      events.push({ timeSec: cursor + 0.25, sfx: 'chime-ok', volumeDb: -22 });
    }
    // The same moment can be kept under both names: it sounds once.
    const heard = new Set<string>();
    for (const beat of [...(sc.beats || []), ...(sc.cues || [])]) {
      const key = `${beat.atSec}|${beat.sfx}`;
      if (beat.sfx && !heard.has(key)) {
        heard.add(key);
        // Asked for by name: it must be heard under a voice.
        events.push({ timeSec: cursor + beat.atSec, sfx: beat.sfx as SfxKind, volumeDb: beat.sfx === 'whoosh-pan' ? -8 : -13 });
      }
    }
    cursor += dur;
  }
  return events;
}
