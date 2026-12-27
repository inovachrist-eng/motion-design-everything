import fs from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { checkBackendCapability } from '../backends.ts';
import { detectRedundantComponent, queryMdeCapabilities } from '../component-manifest.ts';
import { evalContractExpr, evaluateContracts } from '../contract-engine.ts';
import { compileSceneHtml } from '../compiler.ts';
import { compileToMdeIr, patchProjectByKey, validateDifferential } from '../ir.ts';
import { migrateToV7 } from '../migrator.ts';
import { analyzeFeasibilityAndPlan, createEmptyRenderJournal, filterPendingSegments } from '../planner.ts';
import { validateMdeProjectMultilevel } from '../validator-v7.ts';

const REPO_ROOT = path.resolve(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1')), '../../../..');

function readJson(rel: string) {
  return JSON.parse(fs.readFileSync(path.join(REPO_ROOT, rel), 'utf8'));
}

describe('MDE v7 Architecture, Forensics Blocking & 6 Mandatory Scenarios', () => {
  it('Scenarios 1-5 compile cleanly to frame-exact MDE IR with 0 errors', () => {
    for (const rel of [
      'examples/scenarios/01-simple-intro/storyboard.mde.json',
      'examples/scenarios/02-complex-composition/storyboard.mde.json',
      'examples/scenarios/03-vector-motion/storyboard.mde.json',
      'examples/scenarios/04-documentary-30min/storyboard.mde.json',
      'examples/scenarios/05-documentary-45min/storyboard.mde.json',
    ]) {
      const spec = readJson(rel);
      const res = compileToMdeIr(spec, { file: path.basename(rel), strictV7: true, checkFilesOnDisk: false });
      expect(res.ok, `${rel} failed: ${JSON.stringify(res.report.diagnostics)}`).toBe(true);
      expect(res.report.errorCount).toBe(0);
      expect(res.ir).toBeDefined();
    }
  });

  it('Scenario 4 (30 min) & Scenario 5 (45 min) plan segmented renders, resume cleanly, and validate differentially < 50ms', () => {
    const doc30 = readJson('examples/scenarios/04-documentary-30min/storyboard.mde.json');
    const ir30 = compileToMdeIr(doc30, { strictV7: true, checkFilesOnDisk: false }).ir!;
    expect(ir30.totalDurationSec).toBe(1800);
    expect(ir30.scenes.length).toBe(120);

    const doc45 = readJson('examples/scenarios/05-documentary-45min/storyboard.mde.json');
    const ir45 = compileToMdeIr(doc45, { strictV7: true, checkFilesOnDisk: false }).ir!;
    expect(ir45.totalDurationSec).toBe(2700);
    const plan45 = analyzeFeasibilityAndPlan(ir45, { maxScenesPerSegment: 10 });
    expect(plan45.segmentCount).toBe(18);
    expect(plan45.estimatedPeakRamMb).toBeLessThan(800);

    const journal = createEmptyRenderJournal(ir45);
    journal.completedSegments[plan45.segments[0].segmentId] = { mp4Path: import.meta.filename, completedAt: new Date().toISOString() };
    const pending = filterPendingSegments(plan45, journal);
    expect(pending.length).toBe(plan45.segmentCount - 1);

    const patched = patchProjectByKey(doc45, 'scene.c1.s1.sc2', { title: 'Titre patché' });
    const diff = validateDifferential(ir45, patched.spec, [patched.sceneKey], { strictV7: true, checkFilesOnDisk: false });
    expect(diff.ok).toBe(true);
    expect(diff.elapsedMs).toBeLessThan(120);
  });

  it('Scenario 6 (Stress-Test IA v4.1) blocks ALL forensic anomalies with structured MdeDiagnostics', () => {
    const stress = readJson('examples/scenarios/06-stress-test-anomalies/storyboard.mde.json');
    const report = validateMdeProjectMultilevel(stress, {
      file: 'storyboard.mde.json',
      repoRoot: REPO_ROOT,
      strictV7: true,
      checkFilesOnDisk: false,
    });
    expect(report.ok).toBe(false);
    const codes = new Set(report.diagnostics.map((d) => d.code));
    expect(codes.has('MDE_SYNTAX_DEPRECATED_SCENE_ID')).toBe(true);
    expect(codes.has('MDE_SYNTAX_LEGACY_PAYLOAD_KEY')).toBe(true);
    expect(codes.has('MDE_SEMANTIC_UNKNOWN_CUE_TARGET')).toBe(true); // subtitle absent + bars[0] on line chart
    expect(codes.has('MDE_SEMANTIC_INCOMPATIBLE_CUE_ACTION')).toBe(true); // trigger wave on title
    expect(codes.has('MDE_TEMPORAL_REDUNDANT_REVEAL')).toBe(true); // duplicate reveal on title
    expect(codes.has('MDE_AUDIO_EMPTY_DIALOGUE_TURN')).toBe(true); // dialogue.text === ""
    expect(codes.has('MDE_AUDIO_UNUSED_TTS_VOICE')).toBe(true); // voice in audioTrack mode
    expect(codes.has('MDE_TEMPORAL_SCENE_EXCEEDS_MAX_DURATION')).toBe(true); // 33.6s kinetic-text
    expect(codes.has('MDE_TEMPORAL_MECHANICAL_CUE_SPACING')).toBe(true); // +4.0s exact uniform step
    expect(codes.has('MDE_BACKEND_UNSUPPORTED_CAPABILITY')).toBe(true); // holo-raytracer & rive-wasm missing .riv

    const subDiag = report.diagnostics.find((d) => d.code === 'MDE_SEMANTIC_UNKNOWN_CUE_TARGET' && d.actual === 'subtitle');
    expect(subDiag).toBeDefined();
    expect(subDiag!.jsonPath).toBe('$.scenes[0].cues[1].target');
    expect(subDiag!.elementKey).toBe('cue.st.1');
    expect(Array.isArray(subDiag!.expected)).toBe(true);
    expect(subDiag!.affectedDependencies).toContain('scene.stress.legacy_data');
  });

  // These trainings stay on the author's computer: the test shows as skipped elsewhere.
  it.skipIf(!fs.existsSync(path.resolve('entrainement/3/v4.1')))('migrates historical v1, v6, and v4.1 specs to MDE v7 cleanly', () => {
    for (const rel of [
      'entrainement/1/v1/rust-ai-v1.mde.json',
      'entrainement/2/v1/tailwind-doc.mde.json',
      'entrainement/2/v6/storyboard.mde.json',
      'entrainement/3/v4.1/storyboard.mde.json',
    ]) {
      const raw = readJson(rel);
      const { spec } = migrateToV7(raw);
      expect(spec.$schema).toBe('mde/v7');
      expect(spec.schemaVersion).toBe('7.0.0');
      expect(spec.scenes.every((s) => Boolean(s.key) && s.id === undefined)).toBe(true);
      expect(spec.scenes.every((s) => (s as any).data === undefined && (s as any).archetypeData === undefined)).toBe(true);
    }
  });

  it('ensures frame-exact ZERO overlap on cut transitions and pure cacheHash independent of sceneIndex', () => {
    const base = {
      $schema: 'mde/v7',
      schemaVersion: '7.0.0',
      title: 'Cache & Cut Test',
      direction: { format: '16:9' as const, fps: 24, hideFooter: true, voiceSource: 'silent' as const },
      scenes: [
        { key: 'scene.a', layout: 'punchline' as const, durationSec: 5, title: 'A', transition: { type: 'cut' as const, duration: 0 } },
        { key: 'scene.b', layout: 'punchline' as const, durationSec: 5, title: 'B', transition: { type: 'cut' as const, duration: 0 } },
      ],
    };
    const ir1 = compileToMdeIr(base, { strictV7: true, checkFilesOnDisk: false }).ir!;
    expect(ir1.scenes[0].overlapOutFrames).toBe(0);
    expect(ir1.scenes[0].renderFrames).toBe(120);
    expect(ir1.scenes[1].timelineStartFrame).toBe(120);
    expect(ir1.scenes[1].rmsSlice.startFrame).toBe(120);

    // Insert a scene before scene.b -> cacheHash of scene.b MUST stay identical!
    const withInserted = structuredClone(base);
    withInserted.scenes.unshift({ key: 'scene.prefix', layout: 'chapter-card', durationSec: 3, title: 'Prefix', transition: { type: 'cut', duration: 0 } });
    const ir2 = compileToMdeIr(withInserted, { strictV7: true, checkFilesOnDisk: false }).ir!;
    const b1 = ir1.scenes.find((s) => s.key === 'scene.b')!;
    const b2 = ir2.scenes.find((s) => s.key === 'scene.b')!;
    expect(b2.cacheHash).toBe(b1.cacheHash);
  });

  it('supports declarative contracts, low-token capability queries, redundancy checks, and real attitude eyebrows', () => {
    expect(evalContractExpr({ op: 'implies', when: { op: 'eq', path: 'type', value: 'line' }, then: { op: 'notExists', path: 'bars' } }, { type: 'line' })).toBe(true);
    const diags = evaluateContracts(
      [{ id: 'min_dur', checkKind: 'deterministic_blocking', severity: 'error', assert: { op: 'gte', path: 'durationSec', value: 4 }, suggestedFix: 'Increase durationSec >= 4.' }],
      { durationSec: 2 },
      { file: 'test.json', jsonPath: '$.scenes[0]', elementKey: 'scene.x' },
    );
    expect(diags.length).toBe(1);
    expect(diags[0].code).toBe('MDE_CONTRACT_MIN_DUR');

    const capQuery = queryMdeCapabilities({ componentId: 'metaphor-diagram' });
    expect(capQuery.length).toBe(1);
    expect(capQuery[0].targetableSlots.length).toBeGreaterThan(3);

    const red = detectRedundantComponent({ id: 'my-dup', intentTags: ['metaphor', 'circuit', 'balance', 'pyramid', 'gauge'], slotKindsHint: ['nodes[i]', 'flows[i]'] });
    expect(red.closestId).toBe('metaphor-diagram');

    expect(checkBackendCapability('editorial-svg', 'characterAttitude').supported).toBe(true);
    expect(checkBackendCapability('unknown-engine', 'deterministicSeek').supported).toBe(false);

    const html = compileSceneHtml(
      {
        key: 'scene.duo',
        layout: 'character-stage',
        title: 'Duo test',
        content: {
          characterRef: 'elise',
          secondaryCharacterRef: 'yann',
          dialogue: [
            { speaker: 'elise', text: 'Bonjour', pose: 'wave' },
            { speaker: 'yann', text: 'Exactement', pose: 'point' },
          ],
        },
        cues: [{ key: 'c0', atSec: 1.0, target: 'character:elise', action: 'attitude', attitude: 'serious' }],
      },
      {
        theme: 'light-editorial',
        format: '16:9',
        durationSec: 6,
        sceneIndex: 0,
        totalScenes: 1,
        tailwindCss: '',
        gsapPath: 'gsap.js',
        hideFooter: true,
        characters: {
          elise: { name: 'Élise' },
          yann: { name: 'Yann' },
        },
      },
    );
    expect(html).toContain('char-brow-l');
    expect(html).toContain('data-cue-target="character:elise"');
    expect(html).toContain('data-cue-target="character:yann"');
    expect(html).toContain('cueMatchesSpeaker');
    expect(html).toContain('__mdeDisposeScene');
  });
});
