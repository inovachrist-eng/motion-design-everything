/** A video the person filmed, made ready for a film; and a video they like, read for its pace and colours. */
import { execFile } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';
import { take } from './atelier-tools.ts';
import { apiRequest, compactJson } from './client.ts';
import { checkSource, fileIn, folderOf, picture } from './project-files.ts';

const run = promisify(execFile);
const SCRIPTS = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../../scripts');
const VIDEO = /\.(mp4|mov|m4v|webm|mkv|avi)$/i;
/** A long recording is cut in several minutes on a small computer. */
const PATIENCE = 15 * 60_000;
/** More words than this and their seconds are read by the film itself, with $voice. */
const WORDS_SHOWN = 160;

const script = async (name: string, args: string[]) => {
  try {
    return (await run(process.execPath, [path.join(SCRIPTS, name), ...args], { timeout: PATIENCE, maxBuffer: 1 << 26 })).stdout;
  } catch (e) {
    const err = e as Error & { stderr?: string; killed?: boolean };
    if (err.killed) throw new Error('Stopped after 15 minutes. Prepare a shorter part with from and to.', { cause: e });
    throw new Error((err.stderr?.trim() || err.message).split(/\r?\n/).filter((l) => !/^(\s+at |Passage )/.test(l)).join('\n').slice(-800), { cause: e });
  }
};

/** A video of the project, or the full path of one on this computer. */
export function videoOf(root: string, given: string): string {
  const file = path.isAbsolute(given) ? given : fileIn(root, given);
  if (!VIDEO.test(file)) throw new Error(`Not a video: ${given}`);
  if (!fs.existsSync(file)) throw new Error(`File not found: ${given}`);
  return file;
}
/** Only what was given: the script has its own choices for the rest. */
export const argsOf = (given: Record<string, string | number | undefined>): string[] => Object.entries(given).flatMap(([k, v]) => (v === undefined ? [] : [`--${k}`, String(v)]));

const answer = async (work: () => Promise<ReturnType<typeof picture>[]>) => {
  try { return { content: await work() }; } catch (e) {
    const said = e instanceof Error ? e.message : String(e);
    return { content: [{ type: 'text' as const, text: compactJson({ ok: false, error: /fetch failed|aborted/i.test(said) ? 'Motion Studio is not running. Start it, then try again.' : said }) }], isError: true };
  }
};
const say = (x: unknown) => ({ type: 'text' as const, text: compactJson(x) });
const project = z.string().min(1).describe('Id of the project, or full path of its folder');
const moment = z.object({ from: z.number().min(0), to: z.number().positive() });
const range = (all?: { from: number; to: number }[]) => all?.map((r) => `${r.from}-${r.to}`).join(',');

const SPOT = z.tuple([z.number().min(0).max(1), z.number().min(0).max(1)]);
const AREA = z.tuple([z.number().min(0).max(1), z.number().min(0).max(1), z.number().min(0).max(1), z.number().min(0).max(1)]);

export function registerVideoTools(server: McpServer): void {
  server.tool('project_prepare_video', 'The person gives a video of themselves speaking and wants motion design around it: START HERE. Takes the silences out, keeps their real voice, cuts the picture in scenes, finds the second of each word, and writes a first film.mdsl that already plays (the person, live subtitles). The source file is never changed; run again with keep or remove to correct a cut. Answers with the passages (what is said, and when) and a picture ruled ten by ten, to read where the face is. Then get_skill mde/video-filmee, and draw what the person says.', {
    project, video: z.string().min(1).describe('Full path of the video on this computer, or its path in the project'),
    name: z.string().regex(/^[a-z0-9-]{1,40}$/).optional().describe('Short name of the files made; "moi" by default'),
    text: z.string().max(60_000).optional().describe('What is said, word for word, if the person has it: used for the spelling, and for the seconds when no listening program is there'),
    subtitles: z.string().optional().describe('In the project: a .srt or .vtt of the source, made elsewhere'),
    language: z.string().regex(/^[a-z]{2}$/).optional().describe('fr by default'),
    from: z.number().min(0).optional(), to: z.number().positive().optional().describe('Part of the source to use, in seconds. Ten minutes at most at once'),
    pause: z.number().min(0.15).max(3).optional().describe('A silence longer than this goes; 0.45 by default, 0.8 for a calm tone'),
    keep: z.array(moment).max(100).optional().describe('Moments of the source to keep whatever happens'), remove: z.array(moment).max(100).optional().describe('Moments of the source to take out: a mistake, a phone'),
    face: z.object({ x: z.number().min(0).max(1), y: z.number().min(0).max(1) }).optional().describe('Middle of the face, from 0 to 1, read on the ruled picture'),
    format: z.enum(['16:9', '9:16', '1:1']).optional(),
    install_hearing: z.boolean().optional().describe('Fetch the listening program (whisper.cpp and its model, 199 MB, from GitHub and Hugging Face), once. ONLY after the person said yes. It then works without Internet and the voice never leaves the computer'),
  }, (a) => answer(async () => {
    const root = await folderOf(a.project);
    const video = videoOf(root, a.video);
    const { data_folder } = await apiRequest<{ data_folder: string }>('/api/system');
    const hearing = path.join(data_folder, 'parole');
    if (a.install_hearing) await script('get-speech.mjs', ['--to', hearing]);
    let text: string | undefined;
    if (a.text) { text = path.join(root, 'voix', 'texte-dit.txt'); fs.mkdirSync(path.dirname(text), { recursive: true }); fs.writeFileSync(text, a.text); }
    const said = JSON.parse(await script('prepare-video.mjs', argsOf({
      video, project: root, nom: a.name, texte: text, mots: a.subtitles && fileIn(root, a.subtitles), langue: a.language, de: a.from, a: a.to, pause: a.pause,
      garder: range(a.keep), enlever: range(a.remove), visage: a.face && `${a.face.x},${a.face.y}`, format: a.format, parole: fs.existsSync(path.join(hearing, 'chemin.json')) ? hearing : undefined,
    }))) as { planche: string; mots: { par: string; nombre: number }; passages: { mots?: unknown }[] };
    for (const id of ['presentateur', ...(said.mots.nombre ? ['sous-titres'] : [])]) await take(id, a.project);
    if (said.mots.nombre > WORDS_SHOWN) for (const p of said.passages) delete p.mots;
    const { planche, ...rest } = said;
    const words = { aucun: 'No word is known: no subtitles, no $voice. Give text or subtitles, or ask the person if install_hearing may fetch the listening program (199 MB, once).', repartis: 'The words are spread over the moments of voice, near by a tenth of a second, sometimes half: fine for subtitles, look before an exact hit.', entendus: '$voice.word gives the second of any word.', donnes: '$voice.word gives the second of any word.' }[said.mots.par];
    return [picture(planche), say({ ...rest, words, check: await checkSource(root), next: 'get_skill mde/video-filmee. Read the face on the picture (each square is a tenth), then draw what is said.' })];
  }));

  server.tool('study_picture', 'Take a still picture apart WITHOUT drawing it again: the subject cut out, its silhouette, its outline, the lines inside, a triangle mesh, a pose skeleton with its angles, the dominant colours with their share and where each one is seen, enlarged details, and the emptiest places for a panel. First call with path alone, or with a rough subject box: the answer is a picture ruled ten by ten, the subject alone, and the mesh. Read the places on it, then call again with joints, features, face, and points in keep or leave if a part is wrong. All places go from 0 to 1 from the top left; an area is [x, y, width, height]. Writes medias/<name>/: sujet.png (the real pixels, clear around), silhouette.png and traits.png (white, to be tinted), fond.png (what is behind, the hole filled), detail-*.png, etude.json. Never use a script or another program for that.', {
    project, path: z.string().min(1).describe('In the project: medias/portrait.jpg'),
    name: z.string().regex(/^[a-z0-9-]{1,40}$/).optional().describe('Of the folder made in medias/; that of the picture by default'),
    subject: AREA.optional().describe('Holds the whole subject, close to it. What is outside is taken as the background'),
    keep: z.array(SPOT).max(60).optional().describe('Points on the subject, where the cut has lost a part'), leave: z.array(SPOT).max(60).optional().describe('Points of the background the cut has taken'),
    face: AREA.optional().describe('No panel will be proposed over it'),
    joints: z.record(z.string(), SPOT).optional().describe('For a person: head, neck, pelvis, and shoulder, elbow, wrist, hip, knee, ankle with _l or _r (their left and right in the picture as you name them). Other names with bones'),
    bones: z.array(z.tuple([z.string(), z.string()])).max(80).optional().describe('Only for a subject that is not a person: the joints that hold together'),
    features: z.array(z.object({ name: z.string().min(1).max(60), area: AREA })).max(12).optional().describe('Details worth showing: each one becomes a picture of its own'),
    colors: z.number().int().min(2).max(12).optional().describe('6 by default'), palette_of: z.enum(['image', 'subject']).optional(),
  }, ({ project: id, ...asked }) => answer(async () => {
    const root = await folderOf(id);
    const s = await apiRequest<{ folder: string; outlines: number[][][]; mesh: { points: number[][]; triangles: number[][] } }>(`/api/films/${encodeURIComponent(id)}/study`, { method: 'POST', body: JSON.stringify(asked) }, 60_000);
    const { outlines, mesh, ...rest } = s;
    return [picture(fileIn(root, `${s.folder}/reperes.jpg`)), say({ ...rest, outline_points: outlines.map((o) => o.length), mesh: { points: mesh.points.length, triangles: mesh.triangles.length },
      next: `Left: the picture, a line every tenth. Middle: the subject alone; a part missing or too much is corrected with keep and leave. Right: mesh, bones, details. In film.mdsl: data study ./${s.folder}/etude.json, then a component receives $data.study (outlines, mesh, skeleton, palette, features, quiet) and draws over ${s.folder}/sujet.png. The method: get_skill mde/image-etudiee.` })];
  }));

  server.tool('study_video', 'Read how a video is made, to work in the same spirit: its cuts, its pace, its colours, its movement, and one picture of its shots. Nothing is copied from it. Writes donnees/style.json in the project (colors, rhythm, texts). In film.mdsl, declare it once with data style ./donnees/style.json, then read $data.style.colors.accent and the like: the whole look changes in one file. To keep what it teaches for other films: atelier_save, kind skill, one method for each idea. A local file only: the person downloads or records it themselves.', {
    project, video: z.string().min(1).describe('Full path of the video on this computer, or its path in the project'),
    from: z.number().min(0).optional(), to: z.number().positive().optional(),
  }, (a) => answer(async () => {
    const root = await folderOf(a.project);
    const { planche, ...rest } = JSON.parse(await script('study-video.mjs', argsOf({ video: videoOf(root, a.video), project: root, de: a.from, a: a.to }))) as { planche: string };
    return [picture(planche), say({ ...rest, next: 'In film.mdsl, write data style ./donnees/style.json once, then $data.style.colors.accent, $data.style.texts.size and the like. The letters are read by eye on the picture: their size, their place, their weight go in texts. Take the pace and the colours; the ideas, the pictures and the words are those of the person. For the beat of its music, analyze_rhythm.' })];
  }));
}
