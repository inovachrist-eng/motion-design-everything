import { describe, it, expect } from 'vitest';
import {
  compileSceneHtml,
  validateMdeStrict,
  TOKENS,
} from './index.ts';
import type { ArtistiqueSceneSpec } from './types.ts';

describe('MDE v5 → v4 Recovery: Strict Tokens, Blocking Validator & Visual Fixes', () => {
  it('blocks duplicate titles, duplicate voiceovers, meta-prompt leaks, off-token blues, and long scenes without cues', () => {
    const report = validateMdeStrict({
      title: 'Bad Spec',
      direction: { theme: 'light-editorial' },
      scenes: [
        {
          id: 's1',
          layout: 'chapter-card',
          title: 'Same Title',
          subtitle: 'Rythme éditorial 3-6s par beat.',
          voiceover: 'Same voiceover',
          durationSec: 4,
        },
        {
          id: 's2',
          layout: 'flow-diagram',
          title: 'Same Title',
          voiceover: 'Same voiceover',
          durationSec: 15,
          background: { type: 'solid', color: '#2563EB' },
        },
      ],
    });
    expect(report.ok).toBe(false);
    const codes = new Set(report.issues.map((i) => i.code));
    expect(codes.has('DUPLICATE_SCENE_TITLE')).toBe(true);
    expect(codes.has('DUPLICATE_VOICEOVER')).toBe(true);
    expect(codes.has('META_PROMPT_LEAK')).toBe(true);
    expect(codes.has('OFF_TOKEN_COLOR')).toBe(true);
    expect(codes.has('LONG_SCENE_MISSING_CUES')).toBe(true);
    expect(codes.has('MISSING_LAYOUT_PAYLOAD')).toBe(true);
  });

  it('uses strict #E85D22 editorial palette (zero #2563EB), hides counter when hideFooter=true, renders light-vs-dark code, high-contrast matrix checks, real SVG cubes, and progressive cues', () => {
    const baseOpts = {
      theme: 'light-editorial' as const,
      format: '16:9' as const,
      durationSec: 14,
      sceneIndex: 4,
      totalScenes: 24,
      tailwindCss: '',
      gsapPath: 'gsap.min.js',
      hideFooter: true,
    };

    const sCode: ArtistiqueSceneSpec = {
      id: 'c-code',
      layout: 'code-evolution',
      title: 'Laravel PHP vers Rust',
      voiceover: 'Comparaison',
      codeDiff: {
        beforeLabel: 'routes/web.php',
        beforeLines: ['Route::get("/users", fn () => User::all());'],
        afterLabel: 'src/routes.rs',
        afterLines: ['Router::new().route("/users", get(list_users))'],
      },
      cues: [
        { atSec: 0.2, reveal: 'before' },
        { atSec: 2.5, reveal: 'after' },
      ],
    };
    const htmlCode = compileSceneHtml(sCode, baseOpts);
    expect(htmlCode).toContain(TOKENS.accent);
    expect(htmlCode).not.toContain('#2563EB');
    expect(htmlCode).not.toContain('05 / 24');
    expect(htmlCode).toContain('bg-[#FFFFFF]');
    expect(htmlCode).toContain('LEGACY');
    expect(htmlCode).toContain('CIBLE');
    expect(htmlCode).toContain('const sceneCues = [{"atSec":0.2');

    const sMatrix: ArtistiqueSceneSpec = {
      id: 'c-mat',
      layout: 'comparison-matrix',
      title: 'Garanties',
      voiceover: 'Matrice',
      archetypeData: {
        columns: ['Mémoire'],
        rows: [{ name: 'Rust', icon: 'rust', dark: true, cells: ['ok'] }],
      },
    };
    const htmlMatrix = compileSceneHtml(sMatrix, baseOpts);
    expect(htmlMatrix).toContain('#4ADE80');

    const sVoxel: ArtistiqueSceneSpec = {
      id: 'c-vox',
      layout: 'isometric-voxel',
      title: 'Horizon Minecraft',
      voiceover: 'Voxel 3D',
      archetypeData: {
        layers: [
          { label: 'Noyau Rust', color: '#E85D22' },
          { label: 'Serveurs', color: '#1A1918' },
        ],
      },
    };
    const htmlVoxel = compileSceneHtml(sVoxel, baseOpts);
    expect(htmlVoxel).toContain('<polygon points=');
    expect(htmlVoxel).toContain('art-voxel');

    // Guard: emitted <script> MUST be valid JavaScript (catches unescaped newlines in GLSL/templates)
    const scriptMatch = htmlVoxel.match(/<script>([\s\S]*?)<\/script>/);
    expect(scriptMatch).not.toBeNull();
    expect(() => new Function(scriptMatch![1])).not.toThrow();
  });

  it('supports official mapper-editorial theme (#F5F5F6, #0A0A0B, #2563EB, Bricolage Grotesque) and passes strict validation', () => {
    const spec = {
      title: 'Tailwind Doc v5 (Mapper Edition)',
      direction: { theme: 'mapper-editorial' as const },
      scenes: [
        {
          id: 'm1',
          layout: 'chapter-card' as const,
          title: 'ET SI TOUT SUR LE CSS ÉTAIT FAUX',
          highlight: 'FAUX',
          voiceover: 'Un soir d’Halloween 2017, Tailwind brise le dogme CSS.',
          archetypeData: { chapter: 'CHAPITRE 01' },
          durationSec: 5,
        },
      ],
    };
    const report = validateMdeStrict(spec);
    expect(report.ok).toBe(true);

    const html = compileSceneHtml(spec.scenes[0], {
      theme: 'mapper-editorial',
      format: '16:9',
      durationSec: 5,
      sceneIndex: 0,
      totalScenes: 1,
      tailwindCss: '',
      gsapPath: 'gsap.min.js',
      hideFooter: true,
    });
    expect(html).toContain('#F5F5F6');
    expect(html).toContain('#0A0A0B');
    expect(html).toContain('#2563EB');
    expect(html).toContain('Bricolage Grotesque');
    const scriptMatch = html.match(/<script>([\s\S]*?)<\/script>/);
    expect(scriptMatch).not.toBeNull();
    expect(() => new Function(scriptMatch![1])).not.toThrow();
  });

  it('supports 100% declarative direction.palette overrides with zero TS edits', () => {
    const customPalette = { canvas: '#F8FAFC', accent: '#7C3AED', cardDark: '#1E1B4B' };
    const spec = {
      title: 'Custom Brand Video',
      direction: { theme: 'light-editorial' as const, palette: customPalette },
      scenes: [
        {
          id: 'p1',
          layout: 'chapter-card' as const,
          title: 'BRAND LAUNCH',
          highlight: 'LAUNCH',
          voiceover: 'Lancement de la nouvelle marque sans toucher au TypeScript.',
          archetypeData: { chapter: 'CHAPITRE 01' },
          durationSec: 5,
        },
      ],
    };
    expect(validateMdeStrict(spec).ok).toBe(true);
    const html = compileSceneHtml(spec.scenes[0], {
      theme: 'light-editorial',
      format: '16:9',
      durationSec: 5,
      sceneIndex: 0,
      totalScenes: 1,
      tailwindCss: '',
      gsapPath: 'gsap.min.js',
      hideFooter: true,
      palette: customPalette,
    });
    expect(html).toContain('--art-accent:#7C3AED');
    expect(html).toContain('--art-canvas:#F8FAFC');
    expect(html).toContain('--art-dark:#1E1B4B');
  });
});
