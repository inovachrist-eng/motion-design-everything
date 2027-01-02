import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, describe, expect, it } from 'vitest';
import { importsReadByPages } from '../scene-page.ts';
import { readPage } from '../scene-react.ts';

const root = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-react-'));
const dir = path.join(root, 'film');
afterAll(() => fs.rmSync(root, { recursive: true, force: true }));
const put = (name: string, text: string) => { const f = path.join(dir, name); fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f, text); return f; };

describe('a scene written in React', () => {
  it('takes a component of the atelier, and its imports are seen by the checks', () => {
    put('atelier/carte/carte.tsx', `export function Carte({ x }: { x: number }) { return <b title="</script>">{MDE.data.ventes.total * x}</b>; }`);
    const file = put('scene.tsx', `import { useMemo } from 'react';\nimport { Carte } from './atelier/carte/carte.tsx';\nexport default function Scene({ t }: { t: number }) { const n = useMemo(() => 2, []); return <Carte x={t * n} />; }`);
    const page = readPage(file, dir);
    expect(page.match(/<\/script>/g)).toHaveLength(1);
    expect(page).toContain('MDE.data.ventes');
    put('ventes.json', '{"total":2}');
    expect([...importsReadByPages({ scenes: [{ customHtmlRef: './scene.tsx' }], imports: { data: { ventes: './ventes.json' } } }, dir)]).toEqual(['data.ventes']);
  }, 40_000);
  it('says where it is wrong, and never reads outside the project', () => {
    expect(() => readPage(put('faux.tsx', 'export default () => <b>;'), dir)).toThrow(/faux\.tsx.*:1/);
    expect(() => readPage(put('perdu.tsx', `import x from 'inconnu'; export default () => x;`), dir)).toThrow(/inconnu/);
    fs.writeFileSync(path.join(root, 'secret.json'), '{"cle":1}');
    expect(() => readPage(put('dehors.tsx', `import s from '../secret.json'; export default () => s.cle;`), dir)).toThrow(/outside the project/);
  }, 40_000);
});
