import { describe, expect, it } from 'vitest';
import { CODES, compileProject, type DiagnosticCode } from '../index.ts';
import { beat, box3d, film, manifest, saysOf, textObj, transcriptOf, validInput, type Json } from './fixtures.ts';

type Input = { project: Json; transcript: Json; assets: Json };
const edit = (fn: (x: Input, seq: Json) => void) => (): Input => {
  const x = validInput();
  fn(x, x.project.acts[0].sequences[0]);
  return x;
};
const retime = (x: Input) => { x.transcript = transcriptOf(saysOf(x.project)); };
const num = (s: Json) => s.scenes[0].beats[0].show[0];
const chart = (s: Json) => s.scenes[1].beats[0].show[0];
const clip = (s: Json) => s.scenes[1].beats[1].show[0];
const replaceChart = (s: Json, o: Json) => {
  delete num(s).sharedKey;
  Object.assign(num(s), { lifecycle: 'ephemeral', exitMotion: 'recede' });
  s.scenes[1].beats[0].show = [{ key: 'chart', place: 'main', exitMotion: 'recede', ...o }];
  s.scenes[1].beats[0].camera.subject = 'chart';
};

/** One wrong project per code. The compiler must answer with that code. */
const INVALID: Record<DiagnosticCode, () => Input> = {
  MDE8_INVALID_FIELD: edit((_, s) => { num(s).place = 'somewhere'; }),
  MDE8_UNKNOWN_FIELD: edit((_, s) => { s.scenes[0].durationSec = 12; }),
  MDE8_RAW_COLOR: edit((_, s) => { num(s).tone = '#C83E2B'; }),
  MDE8_PLACEHOLDER: edit((_, s) => { chart(s).source = 'À renseigner'; }),
  MDE8_DUPLICATE_KEY: edit((_, s) => { clip(s).key = 'chart'; }),
  MDE8_CHART_MISSING_SOURCE: edit((_, s) => { delete chart(s).source; }),
  MDE8_CHART_TOO_FEW_VALUES: edit((_, s) => { chart(s).data.pop(); s.scenes[1].beats[0].camera.subject = 'chart.jp'; }),
  MDE8_BALANCE_NEEDS_TWO: edit((_, s) => { chart(s).kind = 'balance'; chart(s).data.push({ id: 'us', label: 'États-Unis', value: 123 }); }),
  MDE8_DONUT_OVER_100: edit((_, s) => { chart(s).kind = 'donut'; }),
  MDE8_QUOTE_MISSING_SOURCE: edit((_, s) => replaceChart(s, { kind: 'quote', text: 'Une phrase', author: 'Une économiste', size: 'body' })),
  MDE8_NUMBER_WITHOUT_SOURCE: edit((_, s) => { delete num(s).source; }),
  MDE8_LINK_UNKNOWN_NODE: edit((_, s) => replaceChart(s, { kind: 'flow', nodes: [{ id: 'a', label: 'A' }, { id: 'b', label: 'B' }], links: [['a', 'z']] })),
  MDE8_SUBJECT_UNKNOWN: edit((_, s) => { s.scenes[0].beats[0].camera.subject = 'ghost'; }),
  MDE8_SUBJECT_NOT_VISIBLE: edit((_, s) => { s.scenes[1].beats[1].camera.subject = 'debt-jp'; }),
  MDE8_SHAREDKEY_UNPAIRED: edit((_, s) => { delete chart(s).data[0].sharedKey; }),
  MDE8_SHAREDKEY_PAIR_UNSUPPORTED: edit((_, s) => { s.scenes[0].beats[0].show = [{ key: 'debt-jp', kind: 'text', text: 'Dette', place: 'center', lifecycle: 'morph-carrier', sharedKey: 'jp-debt' }]; }),
  MDE8_CARRIER_WITHOUT_SHAREDKEY: edit((_, s) => { delete num(s).sharedKey; }),
  MDE8_EXIT_MOTION_MISSING: edit((_, s) => { delete chart(s).exitMotion; }),
  MDE8_ANCHOR_OVERLAP: edit((_, s) => { for (const k of ['a', 'b']) s.scenes[0].beats[0].show.push({ key: `anchor-${k}`, kind: 'text', text: 'Acte 1', size: 'label', place: 'inset', lifecycle: 'act-anchor' }); }),
  MDE8_ANCHOR_PLACE: edit((_, s) => { s.scenes[0].beats[0].show.push({ key: 'anchor', kind: 'text', text: 'Acte 1', size: 'label', place: 'lower', lifecycle: 'act-anchor' }); }),
  MDE8_ACTOR_UNAVAILABLE: edit((_, s) => { s.scenes[1].beats[1].show = [{ key: 'tokyo', kind: 'actor', pose: 'explain', emotion: 'neutral', place: 'left', exitMotion: 'dissolve' }]; }),
  MDE8_ASSET_UNKNOWN: edit((_, s) => { clip(s).asset = 'ghost'; }),
  MDE8_ASSET_FILE_MISSING: edit((x) => { x.assets.tokyoStreet = { exists: false }; }),
  MDE8_ASSET_UNUSED: edit((x) => { x.project.assets.extra = { src: './a.jpg', manifest: './a.json' }; }),
  MDE8_MEDIA_LICENSE_MISSING: edit((x) => { x.assets.tokyoStreet.manifest = { ...manifest(), license: ' ' }; }),
  MDE8_MEDIA_CHANGED: edit((x) => { x.assets.tokyoStreet.sha256 = 'another file'; }),
  MDE8_MEDIA_SUBJECT_MISMATCH: edit((_, s) => { clip(s).must = ['banque']; }),
  MDE8_MEDIA_LOGO: edit((x) => { x.assets.tokyoStreet.manifest.logo = true; }),
  MDE8_MEDIA_UNVERIFIED: edit((x) => { x.assets.tokyoStreet.manifest.checkedBy = 'vision-model'; }),
  MDE8_MEDIA_TOO_SHORT: edit((x) => { x.assets.tokyoStreet.durationSec = 1; }),
  MDE8_GENERATED_AS_REAL: edit((x) => { x.assets.tokyoStreet.manifest.generated = true; }),
  MDE8_TRANSCRIPT_INVALID: edit((x) => { x.transcript.sampleRate = 44_100; }),
  MDE8_SAY_MISMATCH: edit((_, s) => { s.scenes[1].beats[0].say = 'En Italie, on est à 112 %.'; }),
  MDE8_NARRATION_NOT_COVERED: edit((_, s) => { s.scenes[1].beats.pop(); }),
  MDE8_WORD_NOT_FOUND: edit((_, s) => { num(s).on = 'pilotage'; }),
  MDE8_WORD_AMBIGUOUS: edit((x, s) => { s.scenes[1].beats[0].say = 'En France, oui en France, on est à 112 %.'; retime(x); }),
  MDE8_ANCHOR_LOW_CONFIDENCE: edit((x) => { x.transcript.words.find((w: Json) => w.w === '207').confidence = 0.3; }),
  MDE8_BEAT_DURATION: () => film([beat(0, [textObj(0)]), beat(1, [textObj(1)])], { secPerWord: 1 }) as Input,
  MDE8_RESOURCE_PEAK: () => film([beat(0, [box3d(0, { place: 'left' }), box3d(9, { place: 'right' })])]) as Input,
  MDE8_TEXT_OUT_OF_SAFE_AREA: () => film([beat(0, [textObj(0, { text: 'Désinstitutionnalisation', size: 'hero', place: 'left' })])]) as Input,
  MDE8_TITLE_WIDOW: () => film([beat(0, [textObj(0, { text: 'La dette publique augmentait', place: 'left' })])]) as Input,
  MDE8_COLLISION: () => film([beat(0, [textObj(0), textObj(1)])]) as Input,
  MDE8_FRAMING_IMPOSSIBLE: () => film([beat(0, [textObj(0, { text: 'Oui', size: 'label' })], { camera: { mode: 'push', subject: 't0', framing: 'close' } })]) as Input,
  MDE8_TEXT_CUT_BY_CAMERA: () => film([beat(0, [textObj(0, { place: 'left', text: 'Le prix monte' }), textObj(1, { place: 'right', text: 'La dette publique' })], { camera: { mode: 'push', subject: 't0', framing: 'medium' } })]) as Input,
  MDE8_LINT_3D_SHARE: () => film([beat(0, [box3d(0)]), beat(1, [textObj(1)])]) as Input,
  MDE8_LINT_3D_SHOT_TOO_LONG: () => film([beat(0, [box3d(0)]), beat(1, [textObj(1)]), beat(2, [textObj(2)])], { perScene: false }) as Input,
  MDE8_LINT_3D_NO_PURPOSE: () => film([beat(0, [box3d(0, { purpose: undefined })])]) as Input,
  MDE8_LINT_3D_DATA_WITHOUT_2D: () => film([beat(0, [box3d(0, { purpose: 'data-to-world', value: 207 })])]) as Input,
  MDE8_LINT_EDITORIAL_SHARE: () => film([beat(0, [textObj(0)])]) as Input,
  MDE8_LINT_MEDIA_SHARE: edit((x, s) => { s.scenes = [s.scenes[1]]; delete chart(({ scenes: [0, s.scenes[0]] }) as never).data[0].sharedKey; s.scenes[0].beats.shift(); retime(x); }),
  MDE8_LINT_MEDIA_TOO_LOW: () => film([beat(0, [textObj(0)])]) as Input,
  MDE8_LINT_ACTOR_SHARE: () => film([beat(0, [textObj(0)])], { profile: 'documentary' }) as Input,
  MDE8_LINT_REPEATED_COMPOSITION: () => film([0, 1, 2].map((i) => beat(i, [textObj(i, { exitMotion: 'cut-with-scene' })]))) as Input,
  MDE8_LINT_DOMINANT_KIND: () => film(Array.from({ length: 8 }, (_, i) => beat(i, [textObj(i, { exitMotion: 'cut-with-scene' })]))) as Input,
  MDE8_LINT_STATIC_SHOT: () => film([beat(0, [textObj(0, { exitMotion: 'cut-with-scene' })], { function: 'mechanism' })], { secPerWord: 0.5 }) as Input,
  MDE8_LINT_BREATH_TOO_FREQUENT: () => film([0, 1].map((i) => beat(i, [textObj(i, { exitMotion: 'cut-with-scene' })])), { secPerWord: 0.4 }) as Input,
  MDE8_LINT_UNMOTIVATED_CAMERA: () => film([
    beat(0, [textObj(0, { exitMotion: 'cut-with-scene' })], { camera: { mode: 'hold', subject: 't0', framing: 'wide' } }),
    beat(1, [], { camera: { mode: 'push', subject: 't0', framing: 'close' } }),
  ], { perScene: false }) as Input,
  MDE8_LINT_CAMERA_OSCILLATION: () => film([
    beat(0, [textObj(0, { place: 'left', text: 'Le prix monte', exitMotion: 'cut-with-scene' }), textObj(9, { place: 'right', text: 'La dette monte', exitMotion: 'cut-with-scene' })], { camera: { mode: 'hold', subject: 't0', framing: 'wide' } }),
    ...['t9', 't0', 't9'].map((subject, i) => beat(i + 1, [], { camera: { mode: 'track', subject, framing: 'medium' } })),
  ], { perScene: false }) as Input,
  MDE8_LINT_UNLINKED_SCENES: () => film([beat(0, [textObj(0)]), beat(1, [textObj(1)])]) as Input,
  MDE9_STAGING_IN_V8: edit((_, s) => { s.scenes[0].mood = 'night'; }),
  MDE9_DECOR_UNKNOWN: edit((x, s) => { x.project.$schema = 'mde/v9'; s.scenes[0].decor = 'nowhere'; }),
  MDE9_PLANS_OUTDATED: edit((x) => {
    const id = Object.keys(x.project.assets)[0]!;
    x.project.$schema = 'mde/v9';
    x.project.assets[id].plans = './plans';
    x.assets[id].plansOf = 'another picture';
  }),
  MDE9_LINT_REPEATED_TRANSITION: () => {
    const x = film([0, 1, 2, 3].map((i) => beat(i, [textObj(i)], i ? { camera: { mode: 'track', subject: `t${i}`, framing: 'wide' } } : {}))) as Input;
    x.project.$schema = 'mde/v9';
    for (const sc of x.project.acts[0].sequences[0].scenes.slice(1)) sc.enter = 'slide';
    return x;
  },
};

describe('mde-core: one invalid example per diagnostic code', () => {
  it('covers every code', () => {
    expect(Object.keys(INVALID).sort()).toEqual(Object.keys(CODES).sort());
  });
  for (const [code, make] of Object.entries(INVALID) as [DiagnosticCode, () => Input][]) {
    it(code, () => {
      const res = compileProject(make());
      const hit = res.diagnostics.find((d) => d.code === code);
      expect(hit, res.diagnostics.map((d) => `${d.code}: ${d.rootCause}`).join('\n')).toBeDefined();
      expect(hit!.rootCause.length).toBeGreaterThan(10);
      expect(hit!.suggestedFix.length).toBeGreaterThan(10);
      if (CODES[code][1] === 'error') expect(res.ok).toBe(false);
      if (['time', 'spatial'].includes(hit!.category) && hit!.severity === 'error' && !['MDE8_SAY_MISMATCH', 'MDE8_WORD_NOT_FOUND', 'MDE8_COLLISION'].includes(code)) expect(hit!.measured).toBeDefined();
    });
  }
  it('no fix ever proposes to switch to 3D', () => {
    for (const make of Object.values(INVALID)) for (const d of compileProject(make()).diagnostics) {
      if (!d.code.startsWith('MDE8_LINT_3D')) expect(d.suggestedFix).not.toMatch(/3D|spatial|scene3d/i);
    }
  });
});
