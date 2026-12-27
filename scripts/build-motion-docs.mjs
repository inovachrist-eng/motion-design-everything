#!/usr/bin/env node
/**
 * Living Motion Docs Generator & Drift Checker (`npm run docs:sync`).
 * Compiles the single-source-of-truth ComponentManifests + LayoutRegistry into:
 *  - `packages/artistique/catalog.json` (structured catalog for Portail & MCP)
 *  - `.agents/skills/mde/catalog.llm.md` (compact LLM-ready reference < 2500 tokens)
 *  - `.agents/skills/mde/references/format.md` (the voiced film language, read from mde-core)
 * Supports `--check` for CI drift verification.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { getComponentManifest } from '../packages/artistique/src/component-manifest.ts';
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
        sampleScene: l.sampleScene || { key: `demo.${l.id}`, layout: l.id, title: l.id },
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
  return `# Le film à voix : \`mde/v9\`

> Page générée depuis le code par \`npm run docs:sync\`. Ne pas la modifier à la main. Exemple complet : [film.json](../exemples/voix/film.json).

## Structure

Projet \`{ $schema, title, transcriptRef, profile, fps, assets, acts }\` → acte \`{ key, sequences }\` → séquence \`{ key, scenes }\` → scène \`{ key, idea, beats, mood?, decor?, enter? }\` → temps \`{ key, say, function, show, camera }\`.

- \`transcriptRef\` : la transcription alignée. \`say\` la recopie mot pour mot ; vide, c'est une respiration.
- \`assets.<nom>\` : \`{ src, manifest, plans? }\`. \`manifest\` est la fiche de l'image, \`plans\` le dossier de ses plans découpés.
- \`profile\` : \`documentary.no-actor\`, sauf si un personnage validé existe.
- \`mood\` : ${list(MOODS)}. \`enter\` : ${list(TRANSITIONS)}. \`decor\` : une image de \`assets\`, teintée derrière la scène. Sans ces champs, le moteur choisit.
- \`function\` : ${list(FUNCTIONS)}.

## Objets (\`show\`)

Champs communs : ${shared.filter((k) => k !== 'kind').map((k) => `\`${k}${common[k].isOptional() ? '?' : ''}\``).join(', ')}.

- \`place\` : ${list(PLACES)}. \`size\` : ${enumOf(common.size)}. \`tone\` : ${list(TONES)}.
- \`lower\` ne tient qu'une ligne en \`body\`. Un titre sur une photo va en \`main\`, un seul grand mot ou chiffre en \`center\`.
- \`on\` : le mot de la voix qui fait entrer l'objet, ou un de ses morceaux.
- \`exitMotion\` : ${enumOf(common.exitMotion)}. \`until\` : ${enumOf(common.until)}. \`lifecycle\` : ${enumOf(common.lifecycle)}.
- \`sharedKey\` : le même nom sur deux objets de scènes voisines transforme l'un en l'autre.

| \`kind\` | Champs propres |
| --- | --- |
${kinds.join('\n')}

- \`data\` : \`{ id, label, value, tone?, on? }\`. \`nodes\` : \`{ id, label, detail?, icon?, on? }\`. \`links\` : paires d'\`id\`. \`rows\` : \`{ id, label, cells, on? }\`.
- \`art\` place un grand emblème à côté du texte ou du chiffre ; il lui faut un \`icon\`. \`mark\` souligne des mots.
- Icônes : ${list([...ICON_NAMES].sort())}.

## Caméra

\`mode\` : ${enumOf(camera.mode)}. \`framing\` : ${enumOf(camera.framing)}. \`transitionStyle\` : ${enumOf(camera.transitionStyle)}. \`continuity\` : ${enumOf(camera.continuity)}. \`subject\` est la clé d'un objet, ou d'un de ses morceaux : \`"ventes.paris"\`.

## Seuils contrôlés

| Règle | Valeur |
| --- | --- |
| Durée d'un temps | ${rules.beatSec.min} à ${rules.beatSec.max} s |
| Texte le plus petit accepté | ${rules.minTextPx} px ; viser bien plus grand |
| Même composition de suite | ${rules.maxSameCompositionInARow} au plus |
| Image immobile | ${rules.maxStaticSec} s au plus |
| Respiration | ${rules.breath.maxSec} s par tranche de ${rules.breath.perSec} s |
| Part minimale d'images réelles | ${Math.round(rules.minMediaShare * 100)} % |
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
