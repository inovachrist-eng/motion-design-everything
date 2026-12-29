import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

// The Rust port of validate.ts is compared with what this checker finds, film by film
// (crates/ms-mde-lang/tests/artistique.rs). Here: that list is still what validate.ts finds today.
it('keeps the expected answers of the Rust port up to date with validate.ts', () => {
  const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
  const r = spawnSync(process.execPath, ['--experimental-strip-types', '--no-warnings', 'scripts/artistique-attendus.mjs', '--check'], {
    cwd: root,
    encoding: 'utf8',
    timeout: 60_000,
  });
  expect(`${r.stdout}${r.stderr}`.trim()).toMatch(/à jour/);
  expect(r.status, 'run: node --experimental-strip-types scripts/artistique-attendus.mjs').toBe(0);
});
