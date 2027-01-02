import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { InMemoryTransport } from '@modelcontextprotocol/sdk/inMemory.js';
import { describe, expect, it } from 'vitest';
import { familyOf, FOR_A_FILM } from './families.ts';
import { createMotionStudioMcpServer } from './index.ts';
import { verifyAiEditPlan } from './workspace-tools.ts';

describe('verifyAiEditPlan', () => {
  it('flags plans exceeding 70% cut ratio as errors', () => {
    const res = verifyAiEditPlan({
      plan: { cuts: [{ start: 0, end: 8 }] },
      total_duration: 10,
      max_cut_ratio: 0.7,
    });
    expect(res.ok).toBe(false);
    expect(res.errors.some((e) => e.code === 'OVER_CUT_RATIO')).toBe(true);
    expect(res.cut_ratio).toBe(0.8);
    expect(res.kept_duration).toBe(2);
  });

  it('snaps cuts to silences, merges overlaps, validates assets and redacts secrets', () => {
    const res = verifyAiEditPlan({
      plan: {
        cuts: [
          { start: 1.08, end: 2.0, reason: 'mail user@example.com' },
          { start: 1.9, end: 3.0 },
        ],
        shots: [
          { id: 's1', start: 0, end: 4, label: 'key sk-1234567890abcdef', icon: 'bad', effect: 'blur' },
          { id: 's2', start: 3, end: 6, icon: 'play', effect: 'nope' },
        ],
        animations: [
          { id: 'a1', kind: 'fade', start: 0.5, end: 2.5 },
          { id: 'a2', kind: 'fade', start: 2.0, end: 3.5 },
          { id: 'a3', kind: 'unknown', start: 4.0, end: 5.0 },
        ],
        sound_effects: [{ at: 15, name: 'whoosh', gain_db: 18 }],
        notes: 'contact dev@studio.org',
      },
      total_duration: 10,
      silences: [[1.0, 2.05]],
      silence_snap_tolerance: 0.15,
      known_icons: ['play'],
      known_effects: ['blur'],
      known_animations: ['fade'],
    });
    expect(res.ok).toBe(true);
    expect(res.plan.cuts).toHaveLength(1);
    expect(res.plan.cuts[0]?.start).toBe(1.0);
    expect(res.plan.cuts[0]?.reason).toBe('mail •••');
    expect(res.plan.shots[0]?.label).toBe('key •••');
    expect(res.plan.shots[0]?.icon).toBeUndefined();
    expect(res.plan.shots[0]?.effect).toBe('blur');
    expect(res.plan.shots[1]?.start).toBe(4.0);
    expect(res.plan.shots[1]?.effect).toBeUndefined();
    expect(res.plan.animations).toHaveLength(2);
    expect(res.plan.animations[1]?.start).toBe(2.5);
    expect(res.plan.sound_effects[0]?.at).toBe(10);
    expect(res.plan.sound_effects[0]?.gain_db).toBe(6);
    expect(res.plan.notes).toBe('contact •••');
  });

  it('serves verify_ai_edit and detect_silences over MCP', async () => {
    const server = createMotionStudioMcpServer();
    const client = new Client({ name: 'test', version: '1.0.0' });
    const [a, b] = InMemoryTransport.createLinkedPair();
    await Promise.all([server.connect(a), client.connect(b)]);
    const names = (await client.listTools()).tools.map((t) => t.name);
    expect(names).toContain('verify_ai_edit');
    expect(names).toContain('detect_silences');
    expect(names).toContain('project_media');
    expect(names).toContain('project_apply_cuts');
    expect(names).toContain('sound_synth');
    expect(names).toContain('studio_state');

    const expectedFamilies: Record<string, string> = {
      verify_ai_edit: 'Check',
      detect_silences: 'Sound',
      project_media: 'Film',
      project_apply_cuts: 'Film',
      sound_synth: 'Sound',
      studio_state: 'Film',
      session_hotspots: 'Diagnostics',
    };
    expect(names).toContain('session_hotspots');
    for (const [tool, fam] of Object.entries(expectedFamilies)) {
      expect(familyOf(tool), `expected ${tool} in family ${fam}`).toBe(fam);
      expect(FOR_A_FILM.test(tool), `expected ${tool} outside light mode FOR_A_FILM`).toBe(false);
    }

    const tmpDataDir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-mcp-078-'));
    const projId = 'test-proj-078';
    const projDir = path.join(tmpDataDir, 'films', projId);
    fs.mkdirSync(projDir, { recursive: true });
    const prevDataDir = process.env.MOTION_STUDIO_DATA_DIR;
    const prevFetch = globalThis.fetch;
    process.env.MOTION_STUDIO_DATA_DIR = tmpDataDir;
    globalThis.fetch = (async (input: RequestInfo | URL) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url;
      if (url.endsWith('/api/system')) {
        return new Response(JSON.stringify({ portable: false, data_folder: tmpDataDir, tools: [] }), { status: 200, headers: { 'Content-Type': 'application/json' } });
      }
      if (url.endsWith(`/api/films/${projId}`)) {
        return new Response(JSON.stringify({ id: projId, path: projDir }), { status: 200, headers: { 'Content-Type': 'application/json' } });
      }
      return new Response(JSON.stringify({ error: 'offline test stub' }), { status: 404, headers: { 'Content-Type': 'application/json' } });
    }) as typeof fetch;
    try {
      const synthCall = await client.callTool({
        name: 'sound_synth',
        arguments: { project: projId, name: 'pop', pitch: 1.1, filename: 'pop-test' },
      });
      const synthText = (synthCall.content as { type: string; text: string }[])[0]?.text ?? '{}';
      const synth = JSON.parse(synthText) as { ok: boolean; out: string; cue: string };
      expect(synth.ok).toBe(true);
      expect(fs.statSync(synth.out).size).toBeGreaterThan(44);
      expect(synth.cue).toContain('./sons/pop-test.wav');

      const cutsCall = await client.callTool({
        name: 'project_apply_cuts',
        arguments: { id: projId, duration_sec: 10, silences: [[1, 2.5]] },
      });
      const cutsText = (cutsCall.content as { type: string; text: string }[])[0]?.text ?? '{}';
      const cuts = JSON.parse(cutsText) as { ok: boolean; kept_duration: number; saved_path: string };
      expect(cuts.ok).toBe(true);
      expect(cuts.kept_duration).toBeCloseTo(8.5, 2);
      expect(fs.existsSync(cuts.saved_path)).toBe(true);
    } finally {
      globalThis.fetch = prevFetch;
      if (prevDataDir === undefined) delete process.env.MOTION_STUDIO_DATA_DIR;
      else process.env.MOTION_STUDIO_DATA_DIR = prevDataDir;
      fs.rmSync(tmpDataDir, { recursive: true, force: true });
    }

    const call = await client.callTool({
      name: 'verify_ai_edit',
      arguments: {
        total_duration: 10,
        plan: { cuts: [{ start: 0, end: 2 }], shots: [{ id: 's1', start: 0, end: 5 }] },
      },
    });
    const text = (call.content as { type: string; text: string }[])[0]?.text ?? '{}';
    const payload = JSON.parse(text) as { ok: boolean; cut_ratio: number };
    expect(payload.ok).toBe(true);
    expect(payload.cut_ratio).toBe(0.2);
    await client.close();
  });
});
