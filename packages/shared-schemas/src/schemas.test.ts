import fs from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { normalizeMdeSpec, validateMdeSpec } from './index.ts';

describe('@motion-studio/shared-schemas MDE v4/v5', () => {
  it('validates existing MDE v4 tailwind-doc.mde.json and normalizes it', () => {
    const p = path.resolve(process.cwd(), 'productions/tailwind-documentary/tailwind-doc.mde.json');
    const raw = JSON.parse(fs.readFileSync(p, 'utf8'));
    const res = validateMdeSpec(raw);
    expect(res.ok).toBe(true);
    if (res.ok) {
      const norm = normalizeMdeSpec(res.data);
      expect(norm.schemaVersion).toBe('4.0');
      expect(norm.scenes.length).toBe(24);
    }
  });

  it('validates MDE v5 tailwind-doc-v2.mde.json with voice syncMode', () => {
    const p = path.resolve(process.cwd(), 'productions/tailwind-documentary/tailwind-doc-v2.mde.json');
    const raw = JSON.parse(fs.readFileSync(p, 'utf8'));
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
