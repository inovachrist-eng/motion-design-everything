/** What an item is made of, ready to be drawn: its code, its sound, its acts. No page here, so that it can be tested alone. */

export type Ink = 'word' | 'text' | 'note' | 'plain';
const WORDS = /^(as|async|await|const|default|else|export|for|from|function|if|import|interface|let|new|return|type|typeof|while)$/;

/** A line of code in pieces: words of the language, texts and remarks are told apart, the rest is plain. */
export function inks(line: string): [Ink, string][] {
  return [...line.matchAll(/(\/\/.*|\/?\*\*?.*)|('(?:\\.|[^'\\])*'|"(?:\\.|[^"\\])*"|`[^`]*`)|([A-Za-z_$][\w$]*)|([^\w'"`/$]+|.)/g)]
    .map((m) => [m[1] ? 'note' : m[2] ? 'text' : m[3] && WORDS.test(m[3]) ? 'word' : 'plain', m[0]]);
}

/** The part of a file worth showing: what it offers, not what it imports. */
export function heart(code: string, lines: number): string[] {
  const all = code.replace(/\r/g, '').split('\n');
  const first = all.findIndex((l) => /^export /.test(l));
  // The remark that explains it, just above.
  const from = first > 0 && /\*\/\s*$|^\/\//.test(all[first - 1] ?? '') ? all.slice(0, first).findLastIndex((l) => /^\/\*\*|^\/\//.test(l)) : first;
  return all.slice(Math.max(0, from), Math.max(0, from) + lines);
}

/** Heights of a sound from 0 to 1, the loudest being 1. */
export function heights(sound: Float32Array, count: number): number[] {
  const step = Math.max(1, Math.floor(sound.length / count));
  const all = Array.from({ length: count }, (_, i) => {
    let sum = 0;
    for (let j = i * step; j < Math.min(sound.length, (i + 1) * step); j++) sum += sound[j]! ** 2;
    return Math.sqrt(sum / step);
  });
  const top = Math.max(...all, 1e-6);
  return all.map((h) => h / top);
}

export interface Act { from: number; to?: number; words: string }
/** The acts of a model of film, read in its note: `**0 à 6 s.** An image…`. The last one may only say where it ends. */
export function acts(note: string): Act[] {
  const found: Act[] = [];
  for (const m of note.matchAll(/^\s*\d+\.\s*\*\*(?:(\d+)\s*(?:à|to|-)\s*(\d+)\s*s|([^*]+?))\.?\*\*\s*(.+)$/gm)) {
    const words = m[4]!.replace(/\[\[([^\]|]+)(?:\|([^\]]+))?\]\]/g, (_, id: string, said?: string) => said ?? id.replaceAll('-', ' ')).split(/[.:]/)[0]!.trim();
    found.push(m[1] ? { from: Number(m[1]), to: Number(m[2]), words } : { from: found.at(-1)?.to ?? 0, words });
  }
  return found;
}
