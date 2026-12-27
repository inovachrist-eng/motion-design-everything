import { describe, expect, it } from 'vitest';
import {
  computeDofBlurPx,
  evaluateCameraSpline3D,
  formatFrenchTypography,
  mat4LookAtWithRoll,
  mat4Multiply,
  mat4Perspective,
  projectWorldToScreen,
  renderSpatialWorldHtml,
  validateMdeProjectMultilevel,
} from '../index.ts';

describe('MDE v7.1 True 3D Spatial World & Strict Motion Rules', () => {
  it('formats French typography with non-breaking spaces before ?, !, :, %, €, ¥, and thousands', () => {
    const out = formatFrenchTypography('Qui détient la dette ? 7 260 Md€ soit 207 % !');
    expect(out).toContain('dette&#8239;?');
    expect(out).toContain('7&#8239;260');
    expect(out).toContain('207&#8239;%');
    expect(out).toContain('&#8239;!');
  });

  it('projects 3D world points accurately with unified 4x4 perspective matrix and DOF blur', () => {
    const proj = mat4Perspective(50, 16 / 9, 10, 12000);
    const view = mat4LookAtWithRoll([0, 260, 920], [0, 260, 0], 0);
    const pv = mat4Multiply(proj, view);
    const center = projectWorldToScreen([0, 260, 0], pv, 1920, 1080);
    expect(center.visible).toBe(true);
    expect(Math.abs(center.x - 960)).toBeLessThan(1.5);
    expect(Math.abs(center.y - 540)).toBeLessThan(1.5);
    expect(computeDofBlurPx(920, 920, 0.004)).toBe(0);
    expect(computeDofBlurPx(1800, 920, 0.004)).toBeGreaterThan(2);
  });

  it('evaluates C1-continuous Catmull-Rom 6-DOF camera spline smoothly', () => {
    const wps = [
      { atSec: 0, eye: [0, 260, 1200] as [number, number, number], target: [0, 260, 0] as [number, number, number], fovDeg: 50, rollDeg: 0 },
      { atSec: 3, eye: [400, 300, 600] as [number, number, number], target: [200, 260, -800] as [number, number, number], fovDeg: 46, rollDeg: -3 },
      { atSec: 6, eye: [1000, 420, -400] as [number, number, number], target: [900, 300, -1600] as [number, number, number], fovDeg: 52, rollDeg: 2 },
    ];
    const a = evaluateCameraSpline3D(wps, 1.5);
    const b = evaluateCameraSpline3D(wps, 3.0);
    const c = evaluateCameraSpline3D(wps, 3.02);
    expect(a.eye[0]).toBeGreaterThan(0);
    expect(Math.abs(c.eye[0] - b.eye[0])).toBeLessThan(30);
    expect(Math.abs(c.fovDeg - b.fovDeg)).toBeLessThan(1);
  });

  it('renders spatial-world HTML with WebGL1 canvas, leader SVG, DOF plates, and kinetic callouts', () => {
    const html = renderSpatialWorldHtml(
      {
        id: 'test-sw',
        layout: 'spatial-world',
        title: 'Test World',
        content: {
          zones: [{ key: 'z1', kind: 'portal-chamber', startSec: 0, endSec: 6, fogHex: '#0E121B', zenithHex: '#080B12', horizonHex: '#1C2436' }],
          cameraWaypoints: [{ atSec: 0, eye: [0, 260, 920], target: [0, 260, 0] }],
          meshes: [{ key: 'm1', type: 'portal-arch', position: [0, 0, 0], enterSec: 0 }],
          plates: [{ key: 'p1', src: 'file:///tmp/test.jpg', position: [0, 260, -500], enterSec: 0, exitSec: 6, title: 'Banque du Japon ?' }],
          callouts: [{ key: 'c1', position: [0, 320, 0], enterSec: 0, exitSec: 6, headline: '207 %' }],
        },
      },
      { accentHex: '#C83E2B', darkBg: '#0E121B', canvasBg: '#0E121B', inkColor: '#FBF8F2', mutedColor: '#B8C0D0', durationSec: 6 },
    );
    expect(html).toContain('id="sw-webgl"');
    expect(html).toContain('id="sw-leaders"');
    expect(html).toContain('Banque du Japon&#8239;?');
    expect(html).toContain('207&#8239;%');
  });

  it('blocks dead holds > 3s, linear easing, stiff editorial-svg characters, and recycled templates under strictMotionRules', () => {
    const badSpec: any = {
      $schema: 'mde/v7',
      schemaVersion: '7.0.0',
      direction: {
        format: '16:9',
        strictMotionRules: {
          maxStaticHoldSec: 3.0,
          forbidLinearEasing: true,
          maxLayoutReuse: 2,
          forbidStiffSvgCharacters: true,
        },
      },
      characters: {
        elise: { id: 'elise', name: 'Élise', renderer: 'editorial-svg' },
      },
      scenes: [
        {
          key: 's1',
          layout: 'character-stage',
          durationSec: 8,
          title: 'Too long & stiff',
          content: { characterRef: 'elise' },
          cues: [{ key: 'c1', atSec: 0.5, target: 'character:elise', action: 'focus', easing: 'linear' }],
        },
        { key: 's2', layout: 'punchline', durationSec: 2, title: 'A', content: { left: 'A', right: 'B' }, cues: [] },
        { key: 's3', layout: 'punchline', durationSec: 2, title: 'B', content: { left: 'B', right: 'C' }, cues: [] },
        { key: 's4', layout: 'punchline', durationSec: 2, title: 'C', content: { left: 'C', right: 'D' }, cues: [] },
      ],
    };
    const rep = validateMdeProjectMultilevel(badSpec, { strictV7: true });
    const codes = new Set(rep.diagnostics.map((d) => d.code));
    expect(codes.has('MDE_MOTION_DEAD_HOLD_EXCEEDED')).toBe(true);
    expect(codes.has('MDE_MOTION_LINEAR_FORBIDDEN')).toBe(true);
    expect(codes.has('MDE_MOTION_STIFF_SVG_CHARACTER_BANNED')).toBe(true);
    expect(codes.has('MDE_MOTION_TEMPLATE_RECYCLED')).toBe(true);
  });

  it('supports all 5 extended 3D volumetric primitives (10 total) in spatial-world HTML and strict v7 validation', () => {
    const meshes = [
      { key: 'm.ring', type: 'torus-ring-3d' as const, position: [0, 0, -400] as [number, number, number], enterSec: 0, radius: 320, segments: [{ frac: 0.45, colorHex: '#C83E2B', extrudeY: 118 }, { frac: 0.42, colorHex: '#2C4A6E', extrudeY: 90 }, { frac: 0.13, colorHex: '#B88A44', extrudeY: 64 }] },
      { key: 'm.loop', type: 'circuit-loop-3d' as const, position: [800, 0, -1200] as [number, number, number], enterSec: 1.5, loopRadius: 340 },
      { key: 'm.pyr', type: 'pyramid-3d' as const, position: [1600, 0, -2000] as [number, number, number], enterSec: 3.0, cohorts: [{ left: 0.4, right: 0.45 }, { left: 0.85, right: 0.9 }] },
      { key: 'm.bridge', type: 'diverging-bridge-3d' as const, position: [2400, 0, -2800] as [number, number, number], enterSec: 4.5, posValue: 82, negValue: 28 },
      { key: 'm.corridor', type: 'chronicle-corridor-3d' as const, position: [3200, 0, -3400] as [number, number, number], enterSec: 6.0, stelaeCount: 6, spacingZ: 300 },
    ];
    const html = renderSpatialWorldHtml(
      {
        id: 'sw-10-prims',
        layout: 'spatial-world',
        title: '10 Primitives Test',
        content: {
          zones: [{ key: 'z1', kind: 'ring-chamber', startSec: 0, endSec: 8, fogHex: '#0E121B', zenithHex: '#080B12', horizonHex: '#1C2436' }],
          cameraWaypoints: [
            { atSec: 0, eye: [0, 260, 920], target: [0, 220, -400] },
            { atSec: 2.5, eye: [800, 320, -200], target: [800, 200, -1200] },
            { atSec: 5.0, eye: [2400, 360, -1600], target: [2400, 220, -2800] },
            { atSec: 8.0, eye: [3200, 380, -2400], target: [3200, 240, -3800] },
          ],
          meshes,
        },
      },
      { accentHex: '#C83E2B', darkBg: '#0E121B', canvasBg: '#0E121B', inkColor: '#FBF8F2', mutedColor: '#B8C0D0', durationSec: 8 },
    );
    expect(html).toContain('torus-ring-3d');
    expect(html).toContain('circuit-loop-3d');
    expect(html).toContain('pyramid-3d');
    expect(html).toContain('diverging-bridge-3d');
    expect(html).toContain('chronicle-corridor-3d');

    const rep = validateMdeProjectMultilevel(
      {
        $schema: 'mde/v7',
        schemaVersion: '7.0.0',
        direction: { format: '16:9', strictMotionRules: { maxStaticHoldSec: 3.0, forbidLinearEasing: true, maxLayoutReuse: 2, forbidStiffSvgCharacters: true } },
        chapters: [{
          key: 'ch.1',
          title: 'Test',
          sequences: [{
            key: 'seq.1',
            scenes: [{
              key: 'scene.sw.10',
              layout: 'spatial-world',
              durationSec: 8,
              title: '10 Primitives',
              content: {
                zones: [{ key: 'z1', kind: 'ring-chamber', startSec: 0, endSec: 8, fogHex: '#0E121B', zenithHex: '#080B12', horizonHex: '#1C2436' }],
                cameraWaypoints: [
                  { atSec: 0, eye: [0, 260, 920], target: [0, 220, -400] },
                  { atSec: 2.5, eye: [800, 320, -200], target: [800, 200, -1200] },
                  { atSec: 5.0, eye: [2400, 360, -1600], target: [2400, 220, -2800] },
                  { atSec: 8.0, eye: [3200, 380, -2400], target: [3200, 240, -3800] },
                ],
                meshes,
              },
              cues: [],
            }],
          }],
        }],
      } as any,
      { strictV7: true },
    );
    expect(rep.ok).toBe(true);
    expect(rep.errorCount).toBe(0);
  });
});
