import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import vm from 'node:vm';
import { afterAll, describe, expect, it } from 'vitest';
import { resolveMdeProject } from '../resolver.ts';
import { validateMdeStrict } from '../validate.ts';
import { validateMdeProjectMultilevel } from '../validator-v7.ts';

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-page-'));
afterAll(() => fs.rmSync(dir, { recursive: true, force: true }));
const put = (name: string, text: string) => fs.writeFileSync(path.join(dir, name), text);
put('ventes.json', '{"total":1240,"note":"</script>"}');
put('voix.json', JSON.stringify({ sampleRate: 100, words: [{ w: 'Un', start: 0, end: 20 }, { w: 'budget,', start: 150, end: 190 }] }));
put('photo.png', 'png');
const project = (page: string) => {
  put('scene.html', page);
  return {
    $schema: 'mde/v5', schemaVersion: '5.0.0', title: 'Essai', direction: { format: '16:9' },
    imports: { data: { ventes: './ventes.json', voix: './voix.json' }, assets: { photo: { type: 'image', src: './photo.png' } } },
    scenes: [{ id: 's', layout: 'custom-tailwind', title: 'Essai', durationSec: 4, customHtmlRef: './scene.html' }],
  } as never;
};
const orphans = (page: string) => validateMdeProjectMultilevel(project(page), { baseDir: dir, checkFilesOnDisk: true } as never)
  .diagnostics.filter((d) => d.code === 'MDE_SEMANTIC_ORPHAN_IMPORT').map((d) => d.elementKey);

describe('scene page kept in its own file', () => {
  it('receives the data, the pictures it uses and the time of the words, and draws after the engine', () => {
    const { spec } = resolveMdeProject(project('MDE.media.photo'), { baseDir: dir });
    const script = spec.scenes[0]!.customHtml!.match(/<script>([\s\S]*?)<\/script>/)![1]!;
    let fail = (_: { error: Error }) => {};
    const window: Record<string, any> = { addEventListener: (_: string, f: typeof fail) => { fail = f; } };
    vm.runInNewContext(script, { window });
    const { MDE } = window;
    expect(MDE.data).toEqual({ ventes: { total: 1240, note: '</script>' } });
    expect(MDE.media.photo).toMatch(/^data:image\/png;base64,/);
    expect(MDE.at('budget')).toBe(1.5);
    expect(() => MDE.at('absent')).toThrow(/absent/);
    const later = project('MDE.at') as unknown as { scenes: Record<string, unknown>[] };
    later.scenes.unshift({ id: 'avant', layout: 'cinema-title', title: 'Avant', durationSec: 1 });
    expect(resolveMdeProject(later as never, { baseDir: dir }).spec.scenes[1]!.customHtml).toContain('"w":"budget,","start":0.5');
    const order: string[] = [];
    MDE.onTime((t: number) => order.push(`page ${t}`));
    window.seekTo = (t: number) => order.push(`moteur ${t}`);
    window.seekTo(2);
    expect(order).toEqual(['moteur 2', 'page 2']);
    fail({ error: new Error('page cassée') });
    expect(() => window.seekTo(3)).toThrow('page cassée');
  });

  it('still reports an import nobody reads, and a missing page', () => {
    expect(orphans('MDE.data.ventes MDE.media["photo"] MDE.at("budget")')).toEqual([]);
    expect(orphans('MDE.data.ventesTotales')).toEqual(['assets.photo', 'data.ventes', 'data.voix']);
    const strict = (page: string) => validateMdeStrict(project(page), { baseDir: dir }).issues.filter((i) => i.code === 'ORPHAN_IMPORT').length;
    expect(strict('const { data, media } = MDE; data.ventes; media.photo; MDE.at("budget")')).toBe(0);
    expect(strict('MDE.data.ventes')).toBe(2);
    const lost = project('') as { scenes: { customHtmlRef: string }[] };
    lost.scenes[0]!.customHtmlRef = './rien.html';
    const report = validateMdeProjectMultilevel(lost as never, { baseDir: dir } as never);
    expect(report.diagnostics.some((d) => d.code === 'MDE_RESOURCE_FILE_NOT_FOUND' && d.message.includes('rien.html'))).toBe(true);
  });
});
