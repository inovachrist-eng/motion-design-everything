import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import type { IrProject } from '../../mde-core/src/ir.ts';
import type { Transcript } from '../../mde-core/src/schema.ts';
import { secToTick, type Tick } from '../../mde-core/src/ticks.ts';
import { soundFile } from '../../artistique/src/sfx.ts';
import { generateSrt } from '../../artistique/src/subtitles.ts';

/** Recorded sounds of the repository (Pixabay Content License, see CREDITS.md next to them). The downloaded program computes its own. */
const SFX_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../sfx');
export type Sfx = 'whoosh-short' | 'pop' | 'click-soft';
export interface SfxEvent { at: Tick; sfx: Sfx; gainDb: number }

/**
 * Sounds follow what moves: a travel, a figure that lands, a part named by the voice.
 * They stay well under the voice, and close events do not pile up.
 */
export function sfxEvents(ir: IrProject): SfxEvent[] {
  const all: (SfxEvent & { rank: number })[] = [];
  for (const s of ir.sequences) {
    const origin = new Map(s.objects.map((o) => [o.key, o.originX]));
    let from: number | undefined;
    for (const m of s.cameraMoves) {
      const x = origin.get(m.subject.split('.')[0]!);
      if (from !== undefined && x !== from && m.end > m.start) all.push({ at: m.start + Math.round((m.end - m.start) * 0.2), sfx: 'whoosh-short', gainDb: -20, rank: 0 });
      from = x;
    }
    for (const m of s.moves) all.push({ at: m.end, sfx: 'pop', gainDb: -22, rank: 1 });
    for (const o of s.objects) for (const [part, at] of Object.entries(o.slotEnter)) {
      if (at > o.life.enter && !s.moves.some((m) => m.to === `${o.key}.${part}`)) all.push({ at, sfx: 'click-soft', gainDb: -24, rank: 2 });
    }
  }
  const kept: typeof all = [];
  for (const e of all.sort((a, b) => a.rank - b.rank || a.at - b.at)) if (kept.every((k) => Math.abs(k.at - e.at) >= secToTick(0.4))) kept.push(e);
  return kept.sort((a, b) => a.at - b.at).map(({ at, sfx, gainDb }) => ({ at, sfx, gainDb }));
}

const loaded = new Map<Sfx, Float32Array>();
function samplesOf(sfx: Sfx): Float32Array {
  let s = loaded.get(sfx);
  if (!s) {
    const raw = execFileSync('ffmpeg', ['-v', 'error', '-i', soundFile(`${sfx}.mp3`, SFX_DIR)!, '-f', 'f32le', '-ac', '1', '-ar', '48000', '-'], { maxBuffer: 64 << 20 });
    loaded.set(sfx, (s = new Float32Array(raw.buffer.slice(raw.byteOffset, raw.byteOffset + raw.byteLength))));
  }
  return s;
}

export interface WavInfo { channels: number; rate: number; dataAt: number; frames: number }
export function wavInfo(file: string): WavInfo {
  const fd = fs.openSync(file, 'r');
  try {
    const size = fs.fstatSync(fd).size;
    const head = Buffer.alloc(12);
    fs.readSync(fd, head, 0, 12, 0);
    if (head.toString('latin1', 0, 4) !== 'RIFF' || head.toString('latin1', 8, 12) !== 'WAVE') throw new Error(`${file} n’est pas un WAV.`);
    let at = 12;
    let fmt: Buffer | null = null;
    while (at + 8 <= size) {
      const h = Buffer.alloc(8);
      fs.readSync(fd, h, 0, 8, at);
      const [id, len] = [h.toString('latin1', 0, 4), h.readUInt32LE(4)];
      if (id === 'fmt ') { fmt = Buffer.alloc(16); fs.readSync(fd, fmt, 0, 16, at + 8); }
      if (id === 'data') {
        if (!fmt || ![1, 0xfffe].includes(fmt.readUInt16LE(0)) || fmt.readUInt16LE(14) !== 16) break;
        const channels = fmt.readUInt16LE(2);
        return { channels, rate: fmt.readUInt32LE(4), dataAt: at + 8, frames: Math.floor(Math.min(len, size - at - 8) / (2 * channels)) };
      }
      at += 8 + len + (len % 2);
    }
    throw new Error(`${file} : WAV 16 bits PCM attendu.`);
  } finally { fs.closeSync(fd); }
}

/** Adds the sounds to the narration, ten seconds at a time: an hour of audio never sits in memory. */
export function mixSfx(narration: string, events: SfxEvent[], out: string): { clipped: number } {
  const info = wavInfo(narration);
  if (info.rate !== 48_000) throw new Error('Narration attendue en 48 000 Hz.');
  const placed = events.map((e) => ({ start: e.at / 5, s: samplesOf(e.sfx), gain: 10 ** (e.gainDb / 20) }));
  const [src, dst] = [fs.openSync(narration, 'r'), fs.openSync(out, 'w')];
  let clipped = 0;
  try {
    const bytes = info.frames * info.channels * 2;
    const head = Buffer.alloc(44);
    head.write('RIFF', 0); head.writeUInt32LE(36 + bytes, 4); head.write('WAVEfmt ', 8);
    head.writeUInt32LE(16, 16); head.writeUInt16LE(1, 20); head.writeUInt16LE(info.channels, 22); head.writeUInt32LE(info.rate, 24);
    head.writeUInt32LE(info.rate * info.channels * 2, 28); head.writeUInt16LE(info.channels * 2, 32); head.writeUInt16LE(16, 34);
    head.write('data', 36); head.writeUInt32LE(bytes, 40);
    fs.writeSync(dst, head);
    const block = 480_000;
    for (let f = 0; f < info.frames; f += block) {
      const n = Math.min(block, info.frames - f);
      const buf = Buffer.alloc(n * info.channels * 2);
      fs.readSync(src, buf, 0, buf.length, info.dataAt + f * info.channels * 2);
      for (const p of placed) {
        const [a, b] = [Math.max(f, p.start), Math.min(f + n, p.start + p.s.length)];
        for (let i = a; i < b; i++) for (let c = 0; c < info.channels; c++) {
          const at = ((i - f) * info.channels + c) * 2;
          const v = buf.readInt16LE(at) + p.s[i - p.start]! * p.gain * 32767;
          if (v > 32767 || v < -32768) clipped += 1;
          buf.writeInt16LE(Math.max(-32768, Math.min(32767, Math.round(v))), at);
        }
      }
      fs.writeSync(dst, buf);
    }
  } finally { fs.closeSync(src); fs.closeSync(dst); }
  return { clipped };
}

/** Subtitles from the aligned words: two lines at most, cut on pauses, sentences, then commas. */
export function subtitlesOf(tr: Transcript): string {
  const sec = (s: number) => s / tr.sampleRate;
  interface Piece { text: string; startSec: number; endSec: number }
  // Whisper gives "l" then "'ai", "207" then "%": they are one written word.
  const pieces: Piece[] = [];
  for (const raw of tr.words) {
    const w = { ...raw, w: raw.w.replaceAll(' ', '\u00a0') };
    const last = pieces.at(-1);
    // "7" then "260" is one number too.
    const thousands = /(^|\u00a0)\d{1,3}$/.test(last?.text ?? '') && /^\d{3}(\D|$)/.test(w.w);
    const glue = thousands ? '\u00a0' : /^['’-]/.test(w.w) ? '' : /^[^\p{L}\p{N}]+$/u.test(w.w) ? (/^[.,…]/.test(w.w) ? '' : '\u00a0') : null;
    if (last && glue !== null) { last.text += glue + w.w; last.endSec = sec(w.end); } else pieces.push({ text: w.w, startSec: sec(w.start), endSec: sec(w.end) });
  }
  const sentences: Piece[][] = [];
  for (const p of pieces) {
    const before = sentences.at(-1)?.at(-1);
    if (!before || p.startSec - before.endSec > 0.5 || /[.?!…]$/.test(before.text)) sentences.push([p]);
    else sentences.at(-1)!.push(p);
  }
  const textOf = (list: Piece[]) => list.map((p) => p.text).join(' ');
  /** Halves a group near its middle, on a comma when there is one close by, until it fits. */
  const split = (list: Piece[]): Piece[][] => {
    const total = textOf(list).length;
    if (list.length < 2 || (total <= 76 && list.at(-1)!.endSec - list[0]!.startSec <= 6)) return [list];
    let [best, cost] = [1, Infinity];
    for (let i = 1; i < list.length; i++) {
      const off = Math.abs(textOf(list.slice(0, i)).length - total / 2) - (/[,;:]$/.test(list[i - 1]!.text) ? 18 : 0);
      if (off < cost) [best, cost] = [i, off];
    }
    return [...split(list.slice(0, best)), ...split(list.slice(best))];
  };
  return generateSrt(sentences.flatMap(split).map((list) => {
    let text = textOf(list);
    if (text.length > 42) {
      const spaces = [...text.matchAll(/ /g)].map((m) => m.index);
      const cut = spaces.reduce((a, b) => (Math.abs(b - text.length / 2) < Math.abs(a - text.length / 2) ? b : a), spaces[0] ?? 0);
      if (cut) text = `${text.slice(0, cut)}\n${text.slice(cut + 1)}`;
    }
    return { text, startSec: list[0]!.startSec, endSec: list.at(-1)!.endSec };
  }));
}
