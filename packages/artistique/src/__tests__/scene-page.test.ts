import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import vm from 'node:vm';
import { execFileSync } from 'node:child_process';
import { afterAll, describe, expect, it } from 'vitest';
import { resolveMdeProject } from '../resolver.ts';
import { collectSceneSfxEvents } from '../sfx.ts';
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

  it('draws a clip second by second, waits for its picture, and refuses a second it does not have', async () => {
    execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'lavfi', '-i', 'color=red:s=64x36:r=30:d=1', path.join(dir, 'clip.mp4')]);
    const film = project('MDE.media.clip') as unknown as { imports: { assets: Record<string, unknown> } };
    film.imports.assets.clip = { type: 'video', src: './clip.mp4' };
    const { spec } = resolveMdeProject(film as never, { baseDir: dir });
    const script = spec.scenes[0]!.customHtml!.match(/<script>([\s\S]*?)<\/script>/)![1]!;
    const window: Record<string, any> = { addEventListener: () => {} };
    class Image { src = ''; naturalWidth = 64; naturalHeight = 36; decode() { return Promise.resolve(); } }
    vm.runInNewContext(script, { window, Image });
    const { MDE } = window;
    expect(MDE.media.clip).toMatchObject({ count: 30, fps: 30 });
    const drawn: string[] = [];
    const canvas = { width: 0, height: 0, getContext: () => ({ drawImage: (img: Image) => drawn.push(img.src.slice(-9)) }) };
    MDE.onTime((t: number) => MDE.play(canvas, MDE.media.clip, t));
    window.seekTo = () => {};
    await window.seekTo(0.5);
    expect(drawn).toEqual(['00016.jpg']);
    // The page draws second 0 by itself; the engine asks for it right after and must still wait for the picture.
    drawn.length = 0;
    window.seekTo(0);
    await window.seekTo(0);
    expect(drawn).toEqual(['00001.jpg']);
    // Seconds come with four decimals: no picture may be shown twice, none skipped.
    drawn.length = 0;
    for (let f = 0; f < 5; f++) await window.seekTo(Number((0.2 + f / 30).toFixed(4)));
    expect(drawn).toEqual(['00007.jpg', '00008.jpg', '00009.jpg', '00010.jpg', '00011.jpg']);
    expect(() => window.seekTo(1)).toThrow(/outside the clip/);
    fs.rmSync(new URL(MDE.media.clip.url), { recursive: true, force: true });
  }, 40_000);

  it('plays the sounds named by the cues, once each', () => {
    const scenes = [{ layout: 'custom-tailwind', cues: [{ atSec: 1 }] }, { layout: 'custom-tailwind', cues: [{ atSec: 0.5, sfx: 'pop-card' }], beats: [{ atSec: 0.5, sfx: 'pop-card' }, { atSec: 2, sfx: 'chime-ok' }] }];
    expect(collectSceneSfxEvents(scenes as never, [4, 4]).map((e) => [e.timeSec, e.sfx])).toEqual([[4.5, 'pop-card'], [6, 'chime-ok']]);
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
