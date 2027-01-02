import fs from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { parseFfprobeAudit } from '../../../scripts/audit-mp4.mjs';
import { buildVideoEncoderArgs, computeAdaptiveConfig } from '../../../scripts/render-artistique.mjs';
import {
  assertRolePermission,
  createAuditEntry,
  generateSrt,
  generateVtt,
  hasRolePermission,
} from './index.ts';

describe('Motion Studio Master Plan — Steps 7, 9 & 10', () => {
  it('Step 7: audits MP4 streams and detects A/V drift or missing audio', () => {
    const okAudit = parseFfprobeAudit({
      streams: [
        { codec_type: 'video', codec_name: 'h264', width: 1920, height: 1080, avg_frame_rate: '30/1', duration: '12.00' },
        { codec_type: 'audio', codec_name: 'aac', duration: '12.05' },
      ],
    });
    expect(okAudit.ok).toBe(true);
    expect(okAudit.fps).toBe(30);
    expect(okAudit.avDriftSec).toBe(0.05);

    const badAudit = parseFfprobeAudit({
      streams: [
        { codec_type: 'video', codec_name: 'h264', width: 1920, height: 1080, avg_frame_rate: '30/1', duration: '12.00' },
        { codec_type: 'audio', codec_name: 'aac', duration: '10.50' },
      ],
    });
    expect(badAudit.ok).toBe(false);
    expect(badAudit.issues.some((i) => i.code === 'AV_DURATION_DRIFT')).toBe(true);
  });

  it('Step 9: generates valid SRT and WebVTT subtitles from timed cues', () => {
    const cues = [
      { text: 'Bonjour le monde.', startSec: 0.35, endSec: 2.8 },
      { text: 'Voici Tailwind v4.', startSec: 3.0, endSec: 5.25 },
    ];
    const srt = generateSrt(cues);
    expect(srt).toContain('00:00:00,350 --> 00:00:02,800');
    expect(srt).toContain('Bonjour le monde.');

    const vtt = generateVtt(cues);
    expect(vtt.startsWith('WEBVTT')).toBe(true);
    expect(vtt).toContain('00:00:03.000 --> 00:00:05.250');
  });

  it('Step 10: enforces RBAC role permissions, creates audit entries, and validates benchmark suite', () => {
    expect(hasRolePermission('viewer', 'read')).toBe(true);
    expect(hasRolePermission('viewer', 'render')).toBe(false);
    expect(() => assertRolePermission('viewer', 'patch')).toThrow(/PERMISSION_DENIED/);
    expect(hasRolePermission('editor', 'patch')).toBe(true);
    expect(hasRolePermission('renderer', 'render')).toBe(true);
    expect(hasRolePermission('admin', 'delete_project')).toBe(true);

    const entry = createAuditEntry({
      agentId: 'agent-design',
      role: 'editor',
      projectId: 'proj-1',
      sceneId: 's1',
      action: 'apply_patch',
      revisionBefore: 0,
      revisionAfter: 1,
    });
    expect(entry.operationId.startsWith('op-')).toBe(true);

    const benchPath = path.resolve(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1')), '../../../benchmarks/agent-benchmark.json');
    const bench = JSON.parse(fs.readFileSync(benchPath, 'utf8'));
    expect(bench.tasks.length).toBeGreaterThanOrEqual(10);
  });

  it('Hardware optimization: builds valid FFmpeg args for QSV, NVENC, AMF, and libx264', () => {
    const prof = { preset: 'fast', crf: '18' };
    expect(buildVideoEncoderArgs('h264_qsv', prof, 2)).toContain('h264_qsv');
    expect(buildVideoEncoderArgs('h264_nvenc', prof, 2)).toContain('h264_nvenc');
    expect(buildVideoEncoderArgs('h264_amf', prof, 2)).toContain('h264_amf');
    // A finished film is two steps finer on Intel's encoder than on libx264; a draft is not.
    expect(buildVideoEncoderArgs('h264_qsv', prof, 2).at(-1)).toBe('16');
    expect(buildVideoEncoderArgs('h264_qsv', { ...prof, preferHw: true }, 2).at(-1)).toBe('18');
    expect(computeAdaptiveConfig(0.6).defaultConcurrency).toBeLessThanOrEqual(computeAdaptiveConfig(3.8).defaultConcurrency);
    const x264 = buildVideoEncoderArgs('libx264', prof, 2);
    expect(x264).toContain('libx264');
    expect(x264).toContain('-threads');
  });
});
