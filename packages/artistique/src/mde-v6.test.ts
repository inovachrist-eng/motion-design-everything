import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { getDimensions } from './compiler.ts';
import { resolveRelativeAnchors } from './constraints.ts';
import { expandVariants, hydrateV6ToRuntime, migrateV5ToV6 } from './mde-v6.ts';
import { validateMdeStrict } from './validate.ts';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '..', '..', '..');

describe('MDE v6 Format (unified content, triggers, macros, variants/i18n, anchors, schema)', () => {
  it('migrates v5 layouts to unified scene.content and validates cleanly after hydration', () => {
    const v5 = {
      $schema: 'mde/v5',
      title: 'V5 Source',
      direction: { theme: 'mapper-editorial' as const, format: '16:9' as const },
      scenes: [
        {
          id: 's-flow',
          layout: 'flow-diagram' as const,
          title: 'Pipeline',
          voiceover: 'Flux complet du moteur.',
          flowDiagram: {
            sources: [{ id: 'a', label: 'In' }],
            target: { id: 'b', label: 'Out' },
          },
        },
        {
          id: 's-code',
          layout: 'code' as const,
          title: 'Code',
          voiceover: 'Exemple de code.',
          code: { filename: 'app.ts', lines: ['export const ok = true;'] },
        },
        {
          id: 's-stats',
          layout: 'stats' as const,
          title: 'Stats',
          voiceover: 'Résultats clés.',
          stats: [{ icon: 'zap', value: '5x', label: 'Vitesse' }],
        },
      ],
    };

    const v6 = migrateV5ToV6(v5);
    expect(v6.$schema).toBe('mde/v6');
    expect(v6.schemaVersion).toBe('6.0.0');
    expect(v6.scenes[0].content).toBeDefined();
    expect(v6.scenes[0].flowDiagram).toBeUndefined();
    expect(v6.scenes[1].content).toBeDefined();
    expect(v6.scenes[1].code).toBeUndefined();
    expect(v6.scenes[2].content).toEqual({ items: [{ icon: 'zap', value: '5x', label: 'Vitesse' }] });
    expect(v6.scenes[2].stats).toBeUndefined();

    // validateMdeStrict auto-hydrates v6
    expect(validateMdeStrict(v6).ok).toBe(true);

    const hydrated = hydrateV6ToRuntime(v6);
    expect(hydrated.scenes[0].flowDiagram?.sources.length).toBe(1);
    expect(hydrated.scenes[1].code?.lines[0]).toBe('export const ok = true;');
    expect(hydrated.scenes[2].stats?.[0]?.value).toBe('5x');
  });

  it('compiles macros and triggers (onWord + onBeat @ 120 BPM) into cues[]', () => {
    const raw = {
      $schema: 'mde/v6',
      title: 'Macros & Triggers',
      direction: { bpm: 120, theme: 'light-editorial' as const },
      macros: {
        'speaker-badge': {
          defaults: { icon: 'award' },
          template: {
            sourceTag: '{{name}} — {{role}}',
            badge: { icon: '{{icon}}', text: '{{name}}' },
          },
        },
      },
      scenes: [
        {
          id: 't1',
          layout: 'cinema-title' as const,
          title: 'Oxide Core',
          voiceover: 'Oxide accélère chaque build.',
          macros: [{ use: 'speaker-badge', name: 'Adam', role: 'Creator' }],
          triggers: [
            { onWord: 'Oxide', action: 'focus' as const, target: 'card-1' },
            { onBeat: 5, action: 'camera-punch' as const },
          ],
        },
      ],
    };

    const hydrated = hydrateV6ToRuntime(raw);
    expect(hydrated.scenes[0].sourceTag).toBe('Adam — Creator');
    expect(hydrated.scenes[0].badge?.text).toBe('Adam');
    expect(hydrated.scenes[0].cues?.length).toBe(2);
    expect(hydrated.scenes[0].cues?.[0].atWord).toBe('Oxide');
    // Beat 5 at 120 BPM = (5 - 1) * 0.5s = 2.0s
    expect(hydrated.scenes[0].cues?.[1].atSec).toBe(2);
    expect(hydrated.scenes[0].cues?.[1].action).toBe('pan');
  });

  it('expands multi-format (16:9, 9:16, 1:1) and i18n variants from one file', () => {
    expect(getDimensions('1:1')).toEqual({ width: 1080, height: 1080 });
    const raw = {
      $schema: 'mde/v6',
      title: 'Multi Variant',
      variants: [
        { id: 'yt-fr', format: '16:9' as const, lang: 'fr', voice: 'fr-FR-HenriNeural' },
        { id: 'short-en', format: '9:16' as const, lang: 'en', voice: 'en-US-AndrewNeural', stylePack: 'dark-studio-3d' },
        { id: 'sq-fr', format: '1:1' as const, lang: 'fr' },
      ],
      i18n: {
        en: {
          s1: { title: 'Hello World', voiceover: 'Welcome to MDE version six.' },
        },
      },
      scenes: [
        { id: 's1', layout: 'cinema-title' as const, title: 'Bonjour', voiceover: 'Bienvenue dans MDE v6.' },
      ],
    };

    const expanded = expandVariants(raw);
    expect(expanded.length).toBe(3);
    expect(expanded[0].format).toBe('16:9');
    expect(expanded[0].spec.scenes[0].title).toBe('Bonjour');
    expect(expanded[1].format).toBe('9:16');
    expect(expanded[1].spec.scenes[0].title).toBe('Hello World');
    expect(expanded[1].spec.direction?.theme).toBe('dark-studio');
    expect(expanded[2].format).toBe('1:1');
  });

  it('resolveRelativeAnchors clamps elements cleanly inside safeZone across 16:9, 9:16, and 1:1', () => {
    const safe = { top: 64, right: 96, bottom: 64, left: 96 };
    for (const [w, h] of [
      [1920, 1080],
      [1080, 1920],
      [1080, 1080],
    ]) {
      const comp = resolveRelativeAnchors(
        {
          width: w,
          height: h,
          elements: [
            { id: 'title', type: 'text', transform: { x: 96, y: 120, width: 600, height: 100 } },
            { id: 'badge', type: 'badge', transform: { width: 240, height: 48 }, anchor: { relation: 'above', target: 'title', gap: 24, safeZone: true } },
            { id: 'corner', type: 'badge', transform: { width: 180, height: 48 }, anchor: { relation: 'pin', position: 'bottom-right', safeZone: true } },
          ],
        },
        safe,
      );
      const badge = comp.elements.find((e) => e.id === 'badge')!;
      const corner = comp.elements.find((e) => e.id === 'corner')!;
      expect(badge.transform!.y).toBeGreaterThanOrEqual(safe.top);
      expect(corner.transform!.x).toBe(w - safe.right - 180);
      expect(corner.transform!.y).toBe(h - safe.bottom - 48);
    }
  });

  it('ships a valid JSON Schema file for MDE v6', () => {
    const schemaPath = path.join(REPO_ROOT, 'schemas', 'mde-v6.schema.json');
    expect(fs.existsSync(schemaPath)).toBe(true);
    const schema = JSON.parse(fs.readFileSync(schemaPath, 'utf8'));
    expect(schema.$schema).toContain('json-schema.org');
    expect(schema.properties.scenes).toBeDefined();
    expect(schema.properties.variants).toBeDefined();
    expect(schema.properties.macros).toBeDefined();
  });
});
