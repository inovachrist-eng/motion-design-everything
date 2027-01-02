import fs from 'node:fs';
import path from 'node:path';
import { AUDIO_FILE, cueSecond, type Word } from './son.ts';
import type { ArtistiqueSceneSpec } from './types.ts';

export type SfxKind =
  | 'whoosh-pan'
  | 'pop-card'
  | 'tick-packet'
  | 'strike-red'
  | 'stamp-thud'
  | 'chime-ok'
  | 'type-key'
  | 'impact-sub'
  | 'metal-thud'
  | 'servo-lock'
  | 'pop'
  | 'tic'
  | 'boum'
  | 'souffle'
  | 'basse'
  | 'impact'
  | 'ding'
  | 'declic';

export const AQUI_SFX_ADVANCE_SEC: Record<string, number> = {
  pop: 0,
  tic: 0,
  ding: 0,
  declic: 0,
  souffle: 0.24,
  boum: 0.045,
  basse: 0.01,
  impact: 0.02,
};

export const AQUI_SFX_FAMILIES: Record<string, string[]> = {
  pop: ['k-pop-medium-in', 'k-pop-large-bubble', 'k-pop-large-in', 'k-pop-medium-bubble', 'k-pop-large-out', 'k-pop-medium-out'],
  tic: ['k-click-tap-firm', 'k-data-tick', 'k-click-hover-firm', 'k-click-tap-medium', 'k-click-snap-soft'],
  ding: ['k-tone-ding-mid', 'k-tone-ding-high', 'k-notification-success-bubble', 'k-tone-ding-low'],
  declic: ['k-mechanical-shutter-light', 'k-click-mouse-firm', 'k-foley-card-slide', 'k-click-button-firm'],
  souffle: ['k-whoosh-fast-medium', 'k-swish-medium', 'k-whoosh-medium-medium', 'k-swish-hard', 'k-whoosh-fast-hard'],
  boum: ['k-boom-hit-strong', 'k-impact-heavy-firm', 'k-boom-hit-medium', 'k-impact-deep-firm'],
  basse: ['k-bass-808-short', 'k-bass-sub-drop-short', 'k-bass-808-medium', 'k-boom-drop-medium'],
  impact: ['k-cinematic-slam-big', 'k-cinematic-drum-big', 'k-cinematic-metal-big', 'k-cinematic-thunder-big'],
};

export function pickSfxVariant(name: string, index: number): string {
  const family = AQUI_SFX_FAMILIES[name];
  if (!family || !family.length) return name;
  return family[Math.abs(index) % family.length]!;
}

export function applySfxPitch(samples: Float32Array, pitch = 1): Float32Array {
  const tone = Number.isFinite(pitch) && pitch > 0 ? pitch : 1;
  if (Math.abs(tone - 1) < 1e-6 || samples.length < 2) return samples;
  const len = Math.floor((samples.length - 1) / tone);
  const out = new Float32Array(len);
  for (let i = 0; i < len; i++) {
    const pos = i * tone;
    const idx = Math.floor(pos);
    const frac = pos - idx;
    out[i] = samples[idx]! + ((samples[idx + 1] ?? 0) - samples[idx]!) * frac;
  }
  return out;
}

export interface SfxEvent {
  timeSec: number;
  sfx: string;
  volumeDb: number;
  /** Raw cue volume (< 0 means dB, >= 0 means linear gain). */
  volume?: number;
  /** Playback pitch multiplier in 0.4..2.5. */
  pitch?: number;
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
  const lcg = (g: number) => () => {
    g = (Math.imul(g, 1664525) + 1013904223) >>> 0;
    return g / 2147483648 - 1;
  };
  const arrive = (t: number, d: number) => (t < d ? Math.sin((Math.PI / 2) * (t / d)) ** 2 : 1);
  const drop = (t: number, a: number, tau: number) => (t < a ? 1 : Math.exp(-(t - a) / tau));
  const sine = () => {
    let p = 0;
    return (f: number) => Math.sin((p += (2 * Math.PI * f) / sr));
  };
  const band = (g: number) => {
    const r = lcg(g);
    let b = 0;
    let l = 0;
    return (f: number, q = 0.7) => {
      const k = 2 * Math.sin((Math.PI * Math.min(f, sr / 6.5)) / sr);
      const h = r() - l - q * b;
      b += k * h;
      l += k * b;
      return b;
    };
  };
  const buildAqui = (durSec: number, peak: number, fn: (t: number) => number): Float32Array => {
    const n = Math.round(durSec * sr);
    const x = new Float32Array(n);
    for (let i = 0; i < n; i++) x[i] = fn(i / sr);
    const fin = Math.min(n, Math.round(0.02 * sr));
    for (let i = 0; i < fin; i++) x[n - 1 - i] *= i / fin;
    let m = 1e-9;
    for (let i = 0; i < n; i++) m = Math.max(m, Math.abs(x[i]!));
    for (let i = 0; i < n; i++) x[i] *= peak / m;
    return x;
  };
  if (kind === 'pop') {
    const s = sine();
    const n = band(3);
    return buildAqui(0.11, 0.5, (t) => s(520 + 1500 * Math.exp(-t / 0.011)) * arrive(t, 0.001) * Math.exp(-t / 0.02) + n(3200, 0.8) * 0.35 * Math.exp(-t / 0.004));
  }
  if (kind === 'tic') {
    const n = band(5);
    const a = sine();
    const b = sine();
    const c = (t: number) => (t < 0 ? 0 : Math.min(1, t / 0.0004) * Math.exp(-t / 0.0035));
    return buildAqui(0.13, 0.4, (t) => (n(5600, 0.6) * 1.4 + a(4700) + 0.4 * b(1900)) * (c(t) + 0.8 * c(t - 0.068)));
  }
  if (kind === 'boum') {
    const s = sine();
    const c = sine();
    const g = band(7);
    const a = band(9);
    return buildAqui(0.6, 0.85, (t) => {
      const e = arrive(t, 0.04);
      return Math.tanh(1.6 * s(48 + 80 * Math.exp(-t / 0.03)) * e * drop(t, 0.045, 0.09) + 0.7 * c(96 + 40 * Math.exp(-t / 0.02)) * e * drop(t, 0.045, 0.06) + g(420) * 0.6 * e * drop(t, 0.045, 0.03)) + a(7000, 1.1) * 0.32 * e * (0.7 * drop(t, 0.045, 0.05) + 0.3 * drop(t, 0.045, 0.16));
    });
  }
  if (kind === 'souffle') {
    const n = band(11);
    return buildAqui(0.55, 0.42, (t) => {
      const k = t / 0.55;
      const f = 500 + 4200 * Math.sin(Math.PI * Math.min(1, k * 1.15)) ** 2;
      return n(f, 0.5) * Math.sin(Math.PI * k) ** 2.4;
    });
  }
  if (kind === 'basse') {
    const s = sine();
    return buildAqui(0.55, 0.75, (t) => Math.tanh(2.4 * s(46 + 38 * Math.exp(-t / 0.05))) * arrive(t, 0.004) * Math.exp(-t / 0.15));
  }
  if (kind === 'impact') {
    const s = sine();
    const g = band(13);
    const a = band(17);
    return buildAqui(1.9, 0.9, (t) => Math.tanh(2 * s(38 + 60 * Math.exp(-t / 0.06))) * arrive(t, 0.01) * Math.exp(-t / 0.42) + g(180) * 0.5 * Math.exp(-t / 0.2) + a(600 + 3400 * Math.exp(-t / 0.35), 0.6) * 0.5 * arrive(t, 0.05) * Math.exp(-t / 0.3));
  }
  if (kind === 'ding') {
    const a = sine();
    const b = sine();
    const c = sine();
    return buildAqui(0.9, 0.34, (t) => (a(1568) + 0.55 * b(2349) + 0.2 * c(4698)) * arrive(t, 0.002) * Math.exp(-t / 0.2));
  }
  if (kind === 'declic') {
    const n = band(19);
    const c = (t: number) => (t < 0 ? 0 : Math.exp(-t / 0.008));
    return buildAqui(0.17, 0.42, (t) => n(3000, 1) * (c(t) + 0.75 * c(t - 0.075)) + n(900, 1) * 0.6 * c(t - 0.075));
  }

  const dur =
    kind === 'impact-sub' ? 0.65
      : kind === 'metal-thud' ? 0.32
        : kind === 'servo-lock' ? 0.26
          : kind === 'whoosh-pan' ? 0.24
            : kind === 'chime-ok' ? 0.28
              : kind === 'stamp-thud' ? 0.16
                : 0.12;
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
    } else if (kind === 'impact-sub') {
      const freq = 95 * Math.exp(-t * 9) + 32;
      lp = lp * 0.94 + rand() * 0.06;
      out[i] = (Math.sin(2 * Math.PI * freq * t) * Math.exp(-t * 4.5) * 0.85) + lp * Math.exp(-t * 14) * 0.35;
    } else if (kind === 'metal-thud') {
      const body = Math.sin(2 * Math.PI * (140 * Math.exp(-t * 16) + 52) * t) * Math.exp(-t * 14) * 0.65;
      const ring = (Math.sin(2 * Math.PI * 320 * t) * 0.35 + Math.sin(2 * Math.PI * 515 * t) * 0.25 + Math.sin(2 * Math.PI * 790 * t) * 0.15) * Math.exp(-t * 18);
      const transient = rand() * Math.exp(-t * 85) * 0.35;
      out[i] = body + ring + transient;
    } else if (kind === 'servo-lock') {
      if (t < 0.17) {
        const k = t / 0.17;
        const f = 240 + 480 * k;
        out[i] = (Math.sin(2 * Math.PI * f * t) * 0.28 + Math.sin(2 * Math.PI * f * 2 * t) * 0.1) * Math.sin(Math.PI * k);
      } else {
        const dt = t - 0.17;
        out[i] = (Math.sin(2 * Math.PI * 820 * dt) * 0.45 + rand() * 0.35) * Math.exp(-dt * 70);
      }
    }
  }
  return out;
}

export function ensureSfxLibrary(cacheDir = path.resolve(process.env.MDE_CACHE_DIR ?? '.media-cache', 'sfx')): Record<SfxKind, string> {
  fs.mkdirSync(cacheDir, { recursive: true });
  const kinds: SfxKind[] = [
    'whoosh-pan', 'pop-card', 'tick-packet', 'strike-red', 'stamp-thud', 'chime-ok', 'type-key',
    'impact-sub', 'metal-thud', 'servo-lock',
    'pop', 'tic', 'boum', 'souffle', 'basse', 'impact', 'ding', 'declic',
  ];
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

/** Peak, length and character of the sounds computed here when a recorded one is not in this copy of the program. */
const OWN: [RegExp, { sec: number; peak: number; at: (t: number, p: number, noise: number, low: number) => number }][] = [
  [/^impact/, { sec: 1.8, peak: 0.9, at: (t, _p, noise, low) => Math.sin(2 * Math.PI * (46 * t - 2.6 * Math.exp(-t * 22))) * Math.exp(-t * 3.2) + low * Math.exp(-t * 14) * 0.9 + noise * Math.exp(-t * 120) * 0.25 }],
  [/^whoosh-short/, { sec: 0.55, peak: 0.6, at: (_t, p, noise, low) => (low * (1 - p) + noise * 0.06 * p) * Math.sin(Math.PI * p ** 0.8) ** 2 }],
  [/^whoosh/, { sec: 1.6, peak: 0.6, at: (t, p, noise, low) => (low + noise * 0.05 * Math.sin(Math.PI * p)) * Math.sin(Math.PI * p ** 0.7) ** 2.4 + Math.sin(2 * Math.PI * 55 * t) * 0.12 * Math.sin(Math.PI * p) ** 3 }],
  [/^riser/, { sec: 2.4, peak: 0.6, at: (t, p, noise, low) => (low + Math.sin(2 * Math.PI * (120 * t + 90 * t * t)) * 0.3 + noise * 0.05) * p ** 2.2 * Math.min(1, (1 - p) * 25) }],
  [/^glitch/, { sec: 0.7, peak: 0.5, at: (t, p, noise) => (Math.sin(t * 61) * Math.sin(t * 97) > 0.1 ? Math.sign(Math.sin(2 * Math.PI * 190 * t)) * 0.5 + noise * 0.5 : 0) * (1 - p) }],
  [/^error/, { sec: 0.6, peak: 0.5, at: (t, p) => (Math.sin(2 * Math.PI * (p < 0.4 ? 233 : 175) * t) + Math.sin(2 * Math.PI * (p < 0.4 ? 466 : 350) * t) * 0.3) * Math.exp(-((p < 0.4 ? t : t - 0.24) * 7)) }],
  [/^(chime|sparkle|ping|notification)/, { sec: 1.6, peak: 0.5, at: (t) => [587.33, 880, 1174.66, 1760].reduce((a, f, i) => a + (t > i * 0.05 ? Math.sin(2 * Math.PI * f * (t - i * 0.05)) * Math.exp(-(t - i * 0.05) * (3.5 + i)) / (i + 1.4) : 0), 0) }],
  [/^(click|key|typing)/, { sec: 0.09, peak: 0.4, at: (t, _p, noise, low) => (noise * 0.35 + low + Math.sin(2 * Math.PI * 1150 * t) * 0.5) * Math.exp(-t * 95) }],
  [/^pop/, { sec: 0.18, peak: 0.6, at: (t) => Math.sin(2 * Math.PI * (330 * t - 7 * Math.exp(-t * 38))) * Math.exp(-t * 28) * Math.min(1, t * 900) }],
];

/**
 * The file of a sound: the recorded one of `dir`, else one computed here. The downloaded program carries no recorded
 * sound: their licence forbids handing them out as files. Undefined when the name is unknown.
 */
export function soundFile(name: string, dir: string, cacheDir = path.resolve(process.env.MDE_CACHE_DIR ?? '.media-cache', 'sfx')): string | undefined {
  const recorded = path.join(dir, name);
  if (!name) return undefined;
  if (fs.existsSync(recorded)) return recorded;
  const key = path.basename(name).replace(/\.\w+$/, '');
  const own = OWN.find(([re]) => re.test(key))?.[1];
  if (!own) return undefined;
  const file = path.join(cacheDir, `calcul-1-${key}.wav`);
  if (fs.existsSync(file)) return file;
  const rate = 48000;
  const out = new Float32Array(Math.floor(rate * own.sec));
  let [seed, low, top] = [7919, 0, 0];
  for (let i = 0; i < out.length; i++) {
    seed = (seed * 16807) % 2147483647;
    const noise = (seed / 2147483647) * 2 - 1;
    low += (noise - low) * 0.09;
    const p = i / out.length;
    out[i] = own.at(i / rate, p, noise, low) * Math.min(1, (1 - p) * 40);
    top = Math.max(top, Math.abs(out[i]!));
  }
  for (let i = 0; i < out.length; i++) out[i] = (out[i]! / top) * own.peak;
  fs.mkdirSync(cacheDir, { recursive: true });
  // Two scenes may ask for it at once: written aside, then named.
  const aside = `${file}.${process.pid}`;
  writeMonoWav(aside, out, rate);
  fs.renameSync(aside, file);
  return file;
}


/**
 * Resolves a cue sound in order:
 * 1. Project relative file (`./...`),
 * 2. Copied atelier sound (`<specDir>/atelier/<id>/<id>.mp3|.wav`),
 * 3. Built-in starting atelier sound (`<repoRoot>/packages/atelier-depart/sons/<id>/<id>.mp3|.wav`),
 * 4. Synthesized SFX (`ensureSfxLibrary` / `soundFile`).
 */
export function resolveCueSound(
  cueSfx: string,
  opts: { specDir?: string; repoRoot?: string; sfxDir?: string; cacheDir?: string } = {},
): string | undefined {
  if (!cueSfx || typeof cueSfx !== 'string') return undefined;
  const specDir = opts.specDir ? path.resolve(opts.specDir) : undefined;
  if (cueSfx.startsWith('./') && specDir) {
    const resolved = path.resolve(specDir, cueSfx);
    const rel = path.relative(specDir, resolved);
    if (!rel.startsWith('..') && !path.isAbsolute(rel) && fs.existsSync(resolved)) {
      return resolved;
    }
    return undefined;
  }
  const safeId = /^[a-z0-9][a-z0-9_-]*$/i.test(cueSfx) ? cueSfx : undefined;
  if (safeId) {
    // The sounds of the atelier are named in English only: a French name is an unknown sound.
    const candidateIds = [safeId];
    for (const id of candidateIds) {
      if (specDir) {
        for (const ext of ['.mp3', '.wav']) {
          const candidate = path.join(specDir, 'atelier', id, `${id}${ext}`);
          if (fs.existsSync(candidate)) return candidate;
        }
        // A sound kept by sound_keep is named after its file: the item holds one sound, whatever its name.
        const dir = path.join(specDir, 'atelier', id);
        const any = fs.existsSync(dir) ? fs.readdirSync(dir).find((f) => AUDIO_FILE.test(f)) : undefined;
        if (any) return path.join(dir, any);
      }
      if (opts.repoRoot) {
        for (const ext of ['.mp3', '.wav']) {
          const candidate = path.join(opts.repoRoot, 'packages', 'atelier-depart', 'sons', id, `${id}${ext}`);
          if (fs.existsSync(candidate)) return candidate;
        }
      }
    }
  }
  const cacheDir = opts.cacheDir ?? path.resolve(process.env.MDE_CACHE_DIR ?? '.media-cache', 'sfx');
  const lib = ensureSfxLibrary(cacheDir);
  if (Object.hasOwn(lib, cueSfx)) return lib[cueSfx as SfxKind];
  if (opts.sfxDir) return soundFile(cueSfx, opts.sfxDir, cacheDir);
  return undefined;
}

export function collectSceneSfxEvents(
  scenes: ArtistiqueSceneSpec[],
  sceneDurations: number[],
  opts: { includeAuto?: boolean; starts?: number[]; words?: Word[]; bpm?: number | null; problems?: string[] } = {},
): SfxEvent[] {
  const includeAuto = opts.includeAuto !== false;
  const events: SfxEvent[] = [];
  let cursor = 0;
  for (let i = 0; i < scenes.length; i++) {
    const sc = scenes[i];
    const dur = sceneDurations[i] ?? sc.minDuration ?? 5;
    // Where the scene really begins in the video (dissolves overlap), when the render knows it.
    if (opts.starts?.[i] !== undefined) cursor = opts.starts[i]!;
    if (includeAuto) {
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
    }
    // The same moment can be kept under both names: it sounds once.
    const heard = new Set<string>();
    for (const beat of [...(sc.beats || []), ...(sc.cues || [])] as Array<{ atSec: number | string; sfx?: string; volume?: number; pitch?: number }>) {
      const key = `${beat.atSec}|${beat.sfx}`;
      if (beat.sfx && !heard.has(key)) {
        heard.add(key);
        const pitch = typeof beat.pitch === 'number' && Number.isFinite(beat.pitch)
          ? Math.max(0.4, Math.min(2.5, beat.pitch))
          : undefined;
        const volume = typeof beat.volume === 'number' && Number.isFinite(beat.volume)
          ? beat.volume
          : undefined;
        const volumeDb = volume !== undefined
          ? (volume < 0 ? volume : (volume > 0 ? 20 * Math.log10(volume) : -60))
          : (beat.sfx === 'whoosh-pan' ? -8 : -13);
        // A second of the scene, a word of the voice ($voice.budget) or a beat of the music ($beat.9).
        const at = cueSecond(beat.atSec, { sceneStart: cursor, words: opts.words ?? [], bpm: opts.bpm ?? null });
        if (typeof at !== 'number') { opts.problems?.push(`${sc.id ?? `scene ${i + 1}`}: ${at.problem}`); continue; }
        // Asked for by name: it must be heard under a voice.
        events.push({
          timeSec: at,
          sfx: beat.sfx,
          volumeDb,
          ...(volume !== undefined ? { volume } : {}),
          ...(pitch !== undefined ? { pitch } : {}),
        });
      }
    }
    cursor += dur;
  }
  return events;
}
