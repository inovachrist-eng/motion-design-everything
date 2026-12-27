#!/usr/bin/env node
/**
 * Living Motion Docs Generator & Drift Checker (`npm run docs:sync`).
 * Compiles the single-source-of-truth ComponentManifests + LayoutRegistry into:
 *  - `packages/artistique/catalog.json` (structured catalog for Portail & MCP)
 *  - `skills/mde/catalog.llm.md` (compact LLM-ready reference < 2500 tokens)
 * Supports `--check` for CI drift verification.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { getComponentManifest } from '../packages/artistique/src/component-manifest.ts';
import { listLayouts } from '../packages/artistique/src/layout-registry.ts';
import '../packages/artistique/src/vector-story.ts';
import '../packages/artistique/src/metaphor-diagram.ts';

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

function main() {
  const jsonOut = path.join(ROOT, 'packages', 'artistique', 'catalog.json');
  const mdOut = path.join(ROOT, 'skills', 'mde', 'catalog.llm.md');
  const { jsonText, mdText } = buildCatalog();

  if (CHECK) {
    const curJson = fs.existsSync(jsonOut) ? fs.readFileSync(jsonOut, 'utf8') : '';
    const curMd = fs.existsSync(mdOut) ? fs.readFileSync(mdOut, 'utf8') : '';
    if (curJson !== jsonText || curMd !== mdText) {
      console.error('DRIFT DETECTED: Run `npm run docs:sync` to update catalog.json and catalog.llm.md.');
      process.exit(1);
    }
    console.log(JSON.stringify({ ok: true, check: 'clean', jsonOut, mdOut }));
    return;
  }

  fs.mkdirSync(path.dirname(jsonOut), { recursive: true });
  fs.mkdirSync(path.dirname(mdOut), { recursive: true });
  fs.writeFileSync(jsonOut, jsonText, 'utf8');
  fs.writeFileSync(mdOut, mdText, 'utf8');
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
