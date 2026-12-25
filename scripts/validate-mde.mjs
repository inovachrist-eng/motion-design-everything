#!/usr/bin/env node
/**
 * Blocking CLI validator for `.mde.json` specs.
 * Exits with code 1 on any error (duplicate titles/voiceovers, meta-prompt leaks,
 * off-token electric blues, missing cues on >8s scenes, missing layout payloads).
 */
import fs from 'node:fs';
import { validateMdeStrict } from '../packages/artistique/src/validate.ts';

const specIdx = process.argv.indexOf('--spec');
const specPath = specIdx >= 0 ? process.argv[specIdx + 1] : process.argv[2];
if (!specPath || !fs.existsSync(specPath)) {
  console.error('Usage: node --experimental-strip-types scripts/validate-mde.mjs --spec <file.mde.json>');
  process.exit(2);
}

const spec = JSON.parse(fs.readFileSync(specPath, 'utf8'));
const report = validateMdeStrict(spec);
console.log(JSON.stringify(report, null, 2));
if (!report.ok) {
  process.exit(1);
}
