import type { Diagnostics } from './diagnostics.ts';
import type { Transcript } from './schema.ts';
import { ticksPerSample, type Tick } from './ticks.ts';

export interface Token { t: string; start: Tick; end: Tick; confidence: number; reviewed: boolean }

/** Case, punctuation, apostrophes and thousands separators do not count; letters, digits and % do. */
export function tokenize(text: string): string[] {
  const clean = text
    .normalize('NFC').toLowerCase()
    .replace(/(\d)[\s\u00a0\u202f](?=\d{3}(?!\d))/g, '$1')
    .replace(/%/g, ' pour cent ')
    .replace(/€/g, ' euros ');
  return clean.match(/\p{N}+(?:[.,]\p{N}+)*|[\p{L}\p{M}]+/gu) ?? [];
}

export function transcriptTokens(tr: Transcript, out: Diagnostics): { tokens: Token[]; total: Tick } | null {
  const perSample = ticksPerSample(tr.sampleRate);
  if (perSample === null) {
    out.add('MDE8_TRANSCRIPT_INVALID', {
      propertyPath: 'transcript.sampleRate', measured: { sampleRate: tr.sampleRate },
      rootCause: `Une fréquence de ${tr.sampleRate} Hz ne tombe pas juste dans la base de temps.`,
      suggestedFix: 'Convertir la narration en 48 000 Hz, puis refaire l’alignement.',
    });
    return null;
  }
  const tokens: Token[] = [];
  let previousEnd = 0;
  for (const [i, w] of tr.words.entries()) {
    if (w.end <= w.start || w.start < previousEnd || w.end > tr.durationSamples) {
      out.add('MDE8_TRANSCRIPT_INVALID', {
        propertyPath: `transcript.words[${i}]`, measured: { start: w.start, end: w.end, previousEnd },
        rootCause: `Le mot « ${w.w} » chevauche le précédent, dure zéro ou dépasse la fin de l’audio.`,
        suggestedFix: 'Refaire l’alignement ou corriger les bornes de ce mot.',
      });
      return null;
    }
    previousEnd = w.end;
    const parts = tokenize(w.w);
    parts.forEach((t, k) => {
      const at = (f: number) => Math.round(w.start + ((w.end - w.start) * f) / parts.length) * perSample;
      tokens.push({ t, start: at(k), end: at(k + 1), confidence: w.confidence, reviewed: w.reviewed ?? false });
    });
  }
  return { tokens, total: tr.durationSamples * perSample };
}

/** Start index of every place where `needle` appears in tokens[from, to). */
export function findPhrase(tokens: Token[], needle: string[], from: number, to: number): number[] {
  const hits: number[] = [];
  if (!needle.length) return hits;
  for (let i = from; i + needle.length <= to; i++) {
    if (needle.every((n, k) => tokens[i + k]!.t === n)) hits.push(i);
  }
  return hits;
}
