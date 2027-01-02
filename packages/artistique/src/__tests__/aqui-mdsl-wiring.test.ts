import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { compileSceneHtml } from '../compiler.ts';
import { resolveCueSound } from '../sfx.ts';
import { listStylePacks } from '../style-packs.ts';
import { validateMdeStrict } from '../validate.ts';
import { validateMdeProjectMultilevel } from '../validator-v7.ts';

describe('0.7.8 MDSL & artistique wiring', () => {
  it('exposes all 6 aqui-studio style presets in listStylePacks', () => {
    const ids = listStylePacks().map((p) => p.id);
    expect(ids.length).toBe(13);
    for (const id of ['mots_cles', 'editorial', 'podcast', 'annonce', 'cinetique', 'karaoke']) {
      expect(ids).toContain(id);
    }
  });

  it('resolves all 8 procedural SFX cues through resolveCueSound', () => {
    const cacheDir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-sfx-wire-'));
    try {
      for (const name of ['pop', 'tic', 'boum', 'souffle', 'basse', 'impact', 'ding', 'declic']) {
        const resolved = resolveCueSound(name, { cacheDir });
        expect(resolved, `missing SFX ${name}`).toBeTruthy();
        expect(fs.statSync(resolved!).size).toBeGreaterThan(44);
      }
    } finally {
      fs.rmSync(cacheDir, { recursive: true, force: true });
    }
  });

  it('validates and compiles stylePreset, textOverlays, layer text-overlay, and cutFlash', () => {
    const spec = {
      title: 'Aqui MDSL Test',
      direction: {
        format: '16:9' as const,
        theme: 'dark-studio' as const,
        stylePreset: 'editorial',
      },
      scenes: [
        {
          id: 's1',
          title: 'Intro',
          narration: 'Hello world',
          durationSec: 4,
          layout: 'custom-tailwind',
          stylePreset: 'karaoke',
          cutFlash: { accentColor: '#f8700e', startSec: 0, durationSec: 0.3 },
          textOverlays: [{ type: 'keyword_card', text: 'Key idea', startSec: 0.5, endSec: 2 }],
          layers: [
            {
              use: 'text-overlay',
              from: 1,
              to: 3,
              props: { kind: 'keyword_card', text: 'From layer' },
            },
          ],
        },
      ],
    };

    const strict = validateMdeStrict(spec as never);
    expect(strict.issues.filter((i) => i.code === 'INVALID_TEXT_OVERLAY_TYPE')).toEqual([]);

    const multi = validateMdeProjectMultilevel(spec as never);
    expect(multi.diagnostics.filter((d) => d.code === 'MDE_SYNTAX_INVALID_TEXT_OVERLAY')).toEqual([]);

    const html = compileSceneHtml(spec.scenes[0] as never, {
      theme: 'dark-studio',
      format: '16:9',
      durationSec: 4,
      sceneIndex: 0,
      totalScenes: 1,
      tailwindCss: '',
      gsapPath: '/gsap.min.js',
      stylePreset: spec.direction.stylePreset,
    });
    expect(html).toContain('Key idea');
    expect(html).toContain('From layer');
    expect(html).toContain('updateAquiOverlays');
  });
});
