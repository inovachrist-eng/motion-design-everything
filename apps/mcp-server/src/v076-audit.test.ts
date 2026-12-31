import { describe, expect, it } from 'vitest';
import { parseBand } from './sound.ts';
import { safeTruncateMarkdown } from './skills-loader.ts';
import { MdeProjectSchema } from '../../../packages/shared-schemas/src/index.ts';

describe('v0.7.6 MCP & sound audit', () => {
  it('parseBand keeps more than 16 hits and detects a transient at t = 0.0s', () => {
    const lines: string[] = [];
    // 25 spaced hits starting at t=0.0s
    for (let i = 0; i < 25; i++) {
      const tHit = i * 2.0;
      const tQuiet = tHit + 0.5;
      lines.push(`frame:${i * 2} pts:0 pts_time:${tHit.toFixed(3)}`);
      lines.push(`lavfi.astats.Overall.RMS_level=-12.0`);
      lines.push(`frame:${i * 2 + 1} pts:0 pts_time:${tQuiet.toFixed(3)}`);
      lines.push(`lavfi.astats.Overall.RMS_level=-55.0`);
    }
    const res = parseBand(lines.join('\n'));
    expect(res.hits[0]).toBe(0);
    expect(res.hits.length).toBeGreaterThan(16);
  });

  it('safeTruncateMarkdown never cuts mid-XML-tag or leaves </gotchas> broken', () => {
    const text = [
      '# Vision',
      '',
      'Intro paragraph with enough text to matter.',
      '',
      '<gotchas>',
      '- First rule about Motion Studio renders and safe audio.',
      '- Second rule about keeping previews fast and clean.',
      '</gotchas>',
      '',
      'Closing section after gotchas.',
    ].join('\n');

    const cutAt = text.indexOf('</gotchas>') + 4;
    const truncated = safeTruncateMarkdown(text, cutAt);
    expect(truncated).not.toMatch(/<\/got$/);
    const opens = (truncated.match(/<gotchas>/g) || []).length;
    const closes = (truncated.match(/<\/gotchas>/g) || []).length;
    expect(opens).toBe(closes);
  });

  it('MdeProjectSchema accepts mde/v6 silent films with cut transition and 7:8 format', () => {
    const spec = {
      $schema: 'mde/v6',
      format: '7:8',
      fps: 30,
      scenes: [
        {
          id: 'intro',
          durationSec: 3,
          transition: { type: 'cut', duration: 0 },
          layers: [{ use: 'scene-hdr', props: { lieu: 'studio' } }],
        },
      ],
    };
    const parsed = MdeProjectSchema.safeParse(spec);
    expect(parsed.success, parsed.success ? '' : JSON.stringify(parsed.error.issues)).toBe(true);
  });
});
