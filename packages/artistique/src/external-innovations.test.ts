import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { mixOklabHex, seededNoise, solveSpring } from './physics.ts';
import { validateMdeStrict } from './validate.ts';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '..', '..', '..');

describe('external innovations — physics, perceptual color & seeded noise', () => {
  it('solveSpring starts at 0, settles near 1, and handles critical/overdamped regimes', () => {
    expect(solveSpring(0)).toBe(0);
    expect(solveSpring(-0.5)).toBe(0);

    // Underdamped settles near 1
    expect(solveSpring(2.0, { stiffness: 180, damping: 18, mass: 1 })).toBeCloseTo(1, 3);
    // Critically damped: zeta = 1 => c = 2*sqrt(k*m)
    const crit = solveSpring(0.5, { stiffness: 100, damping: 20, mass: 1 });
    expect(crit).toBeGreaterThan(0.9);
    expect(crit).toBeLessThanOrEqual(1.0);
    // Overdamped stays monotonic below 1
    const overA = solveSpring(0.1, { stiffness: 100, damping: 40, mass: 1 });
    const overB = solveSpring(0.3, { stiffness: 100, damping: 40, mass: 1 });
    expect(overB).toBeGreaterThan(overA);
    expect(overB).toBeLessThan(1.0);
  });

  it('mixOklabHex returns endpoints and a valid perceptual midpoint hex', () => {
    expect(mixOklabHex('#ff0000', '#0000ff', 0)).toBe('#ff0000');
    expect(mixOklabHex('#ff0000', '#0000ff', 1)).toBe('#0000ff');
    const mid = mixOklabHex('#2563EB', '#E85D22', 0.5);
    expect(mid).toMatch(/^#[0-9a-f]{6}$/);
    expect(mid).not.toBe('#2563eb');
    expect(mid).not.toBe('#e85d22');
  });

  it('seededNoise is pure, deterministic, and bounded to [0, 1)', () => {
    const a = seededNoise(42, 3.14);
    const b = seededNoise(42, 3.14);
    const c = seededNoise(42, 3.15);
    expect(a).toBe(b);
    expect(a).not.toBe(c);
    expect(a).toBeGreaterThanOrEqual(0);
    expect(a).toBeLessThan(1);
  });
});

describe('validateMdeStrict — TEXT_DENSITY_HIGH non-blocking warning', () => {
  it('warns on > 4.5 words/sec without failing ok status', () => {
    const report = validateMdeStrict({
      $schema: 'mde/v5',
      title: 'Density Check',
      direction: { theme: 'light-editorial', captions: false },
      scenes: [
        {
          id: 's1',
          layout: 'cinema-title',
          title: 'Fast Narration',
          durationSec: 2,
          // 12 words in 2s = 6.0 words/s (> 4.5)
          voiceover: 'Un deux trois quatre cinq six sept huit neuf dix onze douze',
        },
      ],
    });
    expect(report.ok).toBe(true);
    expect(report.issues.some((i) => i.code === 'TEXT_DENSITY_HIGH' && i.severity === 'warn')).toBe(true);
  });
});

describe('.agents/skills/registry.json — modular MDE ecosystem integrity', () => {
  it('lists the single MDE skill, and every SKILL.md exists', () => {
    const regPath = path.join(REPO_ROOT, '.agents', 'skills', 'registry.json');
    const reg = JSON.parse(fs.readFileSync(regPath, 'utf8'));
    const names = new Set(reg.skills.map((s: { name: string }) => s.name));

    const required = [
      'project-analysis',
      'component-intelligence',
      'performance-optimization',
      'token-efficiency',
      'documentation-maintenance',
      'artistique-sdk',
      'mde',
    ];
    for (const name of required) {
      expect(names.has(name), `Missing skill in registry: ${name}`).toBe(true);
    }
    // One skill makes films: its former parts must not come back beside it.
    expect([...names].filter((n) => (n as string).startsWith('mde'))).toEqual(['mde']);

    for (const s of reg.skills) {
      expect(fs.existsSync(path.join(REPO_ROOT, s.path)), `Missing file: ${s.path}`).toBe(true);
    }
    expect(fs.existsSync(path.join(REPO_ROOT, 'llms.txt'))).toBe(true);
  });
});
