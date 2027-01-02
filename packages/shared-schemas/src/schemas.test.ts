import { describe, expect, it } from 'vitest';
import { normalizeMdeSpec, validateMdeSpec } from './index.ts';

describe('@motion-studio/shared-schemas MDE v4/v5', () => {
  it('validates legacy MDE v4 spec and normalizes it', () => {
    const raw = {
      $schema: 'mde/v4',
      title: 'Legacy Tailwind Doc',
      scenes: Array.from({ length: 4 }, (_, i) => ({
        id: `s${i + 1}`,
        layout: i === 0 ? 'cinema-title' : 'features',
        title: `Scene ${i + 1}`,
        voiceover: `Narration unique numéro ${i + 1}.`,
      })),
    };
    const res = validateMdeSpec(raw);
    expect(res.ok).toBe(true);
    if (res.ok) {
      const norm = normalizeMdeSpec(res.data);
      expect(norm.schemaVersion).toBe('4.0');
      expect(norm.scenes.length).toBe(4);
    }
  });

  it('validates MDE v5 spec with voice syncMode', () => {
    const raw = {
      $schema: 'mde/v5',
      schemaVersion: '5.0',
      title: 'Modern Tailwind Doc',
      direction: {
        format: '16:9',
        theme: 'light-editorial',
        syncMode: 'voice',
        captions: true,
      },
      scenes: [
        {
          id: 's1',
          layout: 'hero',
          title: 'Intro',
          voiceover: 'Bienvenue dans cette présentation.',
        },
      ],
    };
    const res = validateMdeSpec(raw);
    expect(res.ok).toBe(true);
    if (res.ok) {
      const norm = normalizeMdeSpec(res.data);
      expect(norm.schemaVersion).toBe('5.0');
      expect(norm.direction?.syncMode).toBe('voice');
      expect(norm.direction?.captions).toBe(true);
    }
  });

  it('returns actionable LLM suggestions for invalid MDE specs', () => {
    const res = validateMdeSpec({
      $schema: 'mde/v5',
      scenes: [{ id: 's1', layout: 'invalid-layout', title: 'Test', voiceover: '' }],
    });
    expect(res.ok).toBe(false);
    if (!res.ok) {
      expect(res.errors.some((e) => e.path.includes('layout') && e.suggestion.includes('hero'))).toBe(true);
      expect(res.errors.some((e) => e.path.includes('voiceover'))).toBe(true);
    }
  });
});
