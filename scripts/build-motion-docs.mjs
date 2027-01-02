#!/usr/bin/env node
/**
 * Living Motion Docs Generator & Drift Checker (`npm run docs:sync`).
 * Compiles the single-source-of-truth ComponentManifests + LayoutRegistry into:
 *  - `packages/artistique/catalog.json` (structured catalog for the window & MCP)
 *  - `.agents/skills/mde/catalog.llm.md` (compact LLM-ready reference < 2500 tokens)
 *  - `.agents/skills/mde/references/format.md` (the voiced film language, read from mde-core)
 * Supports `--check` for CI drift verification.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { getComponentManifest } from '../packages/artistique/src/component-manifest.ts';
import { sceneToMdsl } from '../packages/artistique/src/mdsl.ts';
import { listLayouts } from '../packages/artistique/src/layout-registry.ts';
import '../packages/artistique/src/vector-story.ts';
import '../packages/artistique/src/metaphor-diagram.ts';
import { ICON_NAMES } from '../packages/mde-core/src/icons.ts';
import { cameraSchema, FUNCTIONS, objectSchema, PLACES, TONES } from '../packages/mde-core/src/schema.ts';
import { MOODS, TRANSITIONS } from '../packages/mde-core/src/staging.ts';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '..');
const CHECK = process.argv.includes('--check');

function buildCatalog() {
  // A real scene for each layout, drawn once: its picture is in exemples/apercus.
  const film = fs.readFileSync(path.join(ROOT, 'packages', 'artistique', 'exemples', 'film.mdsl'), 'utf8').replace(/\r\n/g, '\n');
  const examples = new Map([...film.matchAll(/^scene [\s\S]*?^\}$/gm)].map(([scene]) => [/^  layout (\S+)$/m.exec(scene)?.[1], scene]));
  const layouts = listLayouts()
    .map((l) => {
      const m = getComponentManifest(l.id);
      return {
        id: l.id,
        version: m?.version || '7.0.0',
        status: m?.status || 'stable',
        family: l.family,
        intentTags: l.intentTags,
        description: l.description,
        requiredContentFields: m?.requiredContentFields || [],
        targetableSlots: m?.slotKindsHint || ['title', 'subtitle?', 'stage'],
        compatibleBackends: m?.compatibleBackends || ['html-tailwind-gsap'],
        durationSec: m?.durationBounds || l.durationSec || { min: 3, ideal: 8, max: 18 },
        tokensUsed: l.tokensUsed || ['canvas', 'surface', 'ink', 'inkMuted', 'accent'],
        whenToUse: l.whenToUse || l.description,
        avoidWhen: l.avoidWhen || 'Avoid repeating the same layout more than twice consecutively.',
        sampleScene: examples.get(l.id) || sceneToMdsl({ layout: l.id, title: l.id, ...l.sampleScene }, l.id),
      };
    })
    .sort((a, b) => a.family.localeCompare(b.family) || a.id.localeCompare(b.id));

  const jsonPayload = {
    schema: 'mde/catalog/2',
    payloadContract: 'unified scene.content (mde/v7)',
    layoutCount: layouts.length,
    families: [...new Set(layouts.map((l) => l.family))],
    layouts,
  };

  const mdLines = [
    '# MDE v7 Layout & Component Catalog (Auto-Generated)',
    '',
    '> Do not edit manually. Run `npm run docs:sync` after modifying `LayoutRegistry` or `component-manifest.ts`.',
    '> All MDE v7 scenes use canonical `key` and unified `content` payload.',
    '',
    `Total registered layouts: **${layouts.length}**`,
    '',
    '| Layout ID | Family | Dur (min–max) | Required `content.*` | Targetable Slots |',
    '|---|---|---|---|---|',
    ...layouts.map(
      (l) =>
        `| \`${l.id}\` | \`${l.family}\` | ${l.durationSec.min}–${l.durationSec.max}s | ${l.requiredContentFields.length ? l.requiredContentFields.map((f) => `\`content.${f}\``).join(', ') : '—'} | ${l.targetableSlots.slice(0, 4).map((s) => `\`${s}\``).join(', ')} |`,
    ),
    '',
  ];

  return {
    jsonText: JSON.stringify(jsonPayload, null, 2) + '\n',
    mdText: mdLines.join('\n'),
  };
}

/** The film language as it is in the code: this page cannot describe a field that does not exist. */
function buildFormat() {
  const rules = JSON.parse(fs.readFileSync(path.join(ROOT, 'packages/mde-core/rules/documentary.rules.json'), 'utf8'));
  const list = (values) => values.map((v) => `\`${v}\``).join(', ');
  const [common, camera] = [objectSchema.options[0].shape, cameraSchema.shape];
  const enumOf = (field) => { let f = field; while (!f.options) f = f.unwrap ? f.unwrap() : f.removeDefault(); return list(f.options); };
  const shared = Object.keys(objectSchema.options[1].shape).filter((k) => objectSchema.options.every((o) => k in o.shape));
  const kinds = objectSchema.options.map((o) => {
    const own = Object.entries(o.shape).filter(([k]) => !shared.includes(k));
    return `| \`${o.shape.kind.value}\` | ${own.map(([k, f]) => `\`${k}${f.isOptional() ? '?' : ''}\``).join(', ')} |`;
  });
  return `# The voiced film: \`mde/v9\`

> Page generated from the code by \`npm run docs:sync\`. Do not edit it by hand. Complete example: [film.mdsl](../exemples/voix/film.mdsl).

## Structure

Project \`{ $schema, title, transcriptRef, profile, fps, assets, acts }\` → act \`{ key, sequences }\` → sequence \`{ key, scenes }\` → scene \`{ key, idea, beats, mood?, decor?, enter? }\` → beat \`{ key, say, function, show, camera }\`.

- \`transcriptRef\`: the aligned transcription. \`say\` copies it word for word; empty, it is a breath.
- \`assets.<name>\`: \`{ src, manifest, plans? }\`. \`manifest\` is the card of the image, \`plans\` the folder of its cut-out layers.
- \`profile\`: \`documentary.no-actor\`, unless an approved character exists.
- \`mood\`: ${list(MOODS)}. \`enter\`: ${list(TRANSITIONS)}. \`decor\`: an image of \`assets\`, tinted behind the scene. Without these fields, the engine chooses.
- \`function\`: ${list(FUNCTIONS)}.

## Objects (\`show\`)

Common fields: ${shared.filter((k) => k !== 'kind').map((k) => `\`${k}${common[k].isOptional() ? '?' : ''}\``).join(', ')}.

- \`place\`: ${list(PLACES)}. \`size\`: ${enumOf(common.size)}. \`tone\`: ${list(TONES)}.
- \`lower\` holds only one line in \`body\`. A title on a photo goes in \`main\`, a single large word or number in \`center\`.
- \`on\`: the word of the voice that brings in the object, or one of its pieces.
- \`exitMotion\`: ${enumOf(common.exitMotion)}. \`until\`: ${enumOf(common.until)}. \`lifecycle\`: ${enumOf(common.lifecycle)}.
- \`sharedKey\`: the same name on two objects of neighbouring scenes turns one into the other.

| \`kind\` | Own fields |
| --- | --- |
${kinds.join('\n')}

- \`data\`: \`{ id, label, value, tone?, on? }\`. \`nodes\`: \`{ id, label, detail?, icon?, on? }\`. \`links\`: pairs of \`id\`. \`rows\`: \`{ id, label, cells, on? }\`.
- \`art\` places a large emblem beside the text or the number; it needs an \`icon\`. \`mark\` underlines words.
- Icons: ${list([...ICON_NAMES].sort())}.

## Camera

\`mode\`: ${enumOf(camera.mode)}. \`framing\`: ${enumOf(camera.framing)}. \`transitionStyle\`: ${enumOf(camera.transitionStyle)}. \`continuity\`: ${enumOf(camera.continuity)}. \`subject\` is the key of an object, or of one of its pieces: \`"ventes.paris"\`.

## Checked limits

| Rule | Value |
| --- | --- |
| Duration of a beat | ${rules.beatSec.min} to ${rules.beatSec.max} s |
| Smallest text accepted | ${rules.minTextPx} px; aim much larger |
| Same composition in a row | ${rules.maxSameCompositionInARow} at most |
| Still picture | ${rules.maxStaticSec} s at most |
| Breath | ${rules.breath.maxSec} s per stretch of ${rules.breath.perSec} s |
| Minimum share of real images | ${Math.round(rules.minMediaShare * 100)}% |
`;
}

function main() {
  const jsonOut = path.join(ROOT, 'packages', 'artistique', 'catalog.json');
  const mdOut = path.join(ROOT, '.agents', 'skills', 'mde', 'catalog.llm.md');
  const formatOut = path.join(ROOT, '.agents', 'skills', 'mde', 'references', 'format.md');
  const { jsonText, mdText } = buildCatalog();
  const formatText = buildFormat();

  if (CHECK) {
    // Git may write Windows line ends: only the words count.
    const current = (file) => (fs.existsSync(file) ? fs.readFileSync(file, 'utf8').replaceAll('\r\n', '\n') : '');
    const curJson = current(jsonOut);
    const curMd = current(mdOut);
    const curFormat = current(formatOut);
    if (curJson !== jsonText || curMd !== mdText || curFormat !== formatText) {
      console.error('DRIFT DETECTED: Run `npm run docs:sync` to update catalog.json, catalog.llm.md and format.md.');
      process.exit(1);
    }
    console.log(JSON.stringify({ ok: true, check: 'clean', jsonOut, mdOut }));
    return;
  }

  fs.mkdirSync(path.dirname(jsonOut), { recursive: true });
  fs.mkdirSync(path.dirname(mdOut), { recursive: true });
  fs.writeFileSync(jsonOut, jsonText, 'utf8');
  fs.writeFileSync(mdOut, mdText, 'utf8');
  fs.writeFileSync(formatOut, formatText, 'utf8');
  console.log(
    JSON.stringify({
      ok: true,
      layoutCount: JSON.parse(jsonText).layoutCount,
      jsonOut,
      mdOut,
    }),
  );
}

main();
