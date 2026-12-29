import { describe, expect, it } from 'vitest';
import { acts, heart, heights, inks } from './shows';

describe('what an item of the atelier shows', () => {
  it('tells the words of a line of code apart, and loses no sign', () => {
    const line = "export const a = `x`; // the 'end'";
    expect(inks(line).map(([, s]) => s).join('')).toBe(line);
    expect(inks(line)[0]).toEqual(['word', 'export']);
    expect(inks(line).at(-1)).toEqual(['note', "// the 'end'"]);
  });
  it('shows what a file offers, with its remark, not its imports', () => {
    expect(heart("import a from 'a';\n\nconst x = 1;\n/** Goes up. */\nexport const up = 1;\nexport const down = 2;", 2)).toEqual(['/** Goes up. */', 'export const up = 1;']);
    expect(heart('const x = 1;', 3)).toEqual(['const x = 1;']);
  });
  it('draws a sound by its real strength', () => {
    const sound = Float32Array.from({ length: 1000 }, (_, i) => (i < 500 ? 0.1 : 0.4) * (i % 2 ? 1 : -1));
    expect(heights(sound, 4).map((h) => Number(h.toFixed(2)))).toEqual([0.25, 0.25, 1, 1]);
    expect(heights(new Float32Array(10), 2)).toEqual([0, 0]);
  });
  it('reads the acts of a model in its note', () => {
    expect(acts('1. **0 à 6 s.** Une image étrange. La voix.\n2. **6 à 15 s.** La question : [[mots-portes]].\n4. **Fin.** Le début revient, et change.')).toEqual([
      { from: 0, to: 6, words: 'Une image étrange' }, { from: 6, to: 15, words: 'La question' }, { from: 15, words: 'Le début revient, et change' },
    ]);
  });
});
