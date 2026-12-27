import type { Diagnostic, Severity } from '../../mde-core/src/diagnostics.ts';
import type { IrBeat, IrObject, IrProject } from '../../mde-core/src/ir.ts';
import { RULES } from '../../mde-core/src/rules.ts';
import { frameToTick, nearestFrame, secToTick, tickToSec } from '../../mde-core/src/ticks.ts';
import type { Stage } from '../../mde-stage/src/node/render.ts';
import { contrasts, look, picture, sheet, type SeenText } from './page.ts';

/** What the pictures can reveal and the plan cannot. None of these says whether a film is beautiful. */
export const QA_CODES = {
  MDE8_QA_TEXT_CUT: 'error',
  MDE8_QA_TEXT_TOO_SMALL: 'error',
  MDE8_QA_TEXT_COLLISION: 'error',
  MDE8_QA_TEXT_HIDDEN: 'error',
  MDE8_QA_CONTRAST: 'error',
  MDE8_QA_EMPTY_PICTURE: 'error',
  MDE8_QA_SUBJECT_OUT_OF_FRAME: 'error',
  MDE8_QA_OBJECT_MISSING: 'error',
  MDE8_QA_OBJECT_LEFTOVER: 'error',
  MDE8_QA_MEDIA_BLANK: 'error',
  MDE8_QA_CLIP_FROZEN: 'error',
  MDE8_QA_MEDIA_BLURRY: 'warn',
} as const satisfies Record<string, Severity>;
export type QaCode = keyof typeof QA_CODES;

const MIN_PX = 26;
const MAX_UPSCALE = 1.5;
/** While a sheet closes or opens a chapter, nothing can be judged. */
const CURTAIN = secToTick(0.4);
const W = 1920;
const H = 1080;

export interface QaReport { diagnostics: Diagnostic[]; pictures: number; sheets: Buffer[] }

/** Looks at the start, middle and end of every beat. */
export async function inspectFilm(stage: Stage, ir: IrProject): Promise<QaReport> {
  const found = new Map<string, Diagnostic>();
  let pictures = 0;
  let thumbs = 0;
  const shot = async () => (await stage.page.screenshot({ type: 'png' })).toString('base64');
  const without = async (css: string) => {
    const style = await stage.page.addStyleTag({ content: css });
    try { return await shot(); } finally { await style.evaluate((e) => (e as Element).remove()); }
  };

  for (const seq of ir.sequences) {
    await stage.load(ir, seq);
    const clips = new Map<string, { frame: number; thumb: number[] }>();
    for (const scene of seq.scenes) for (const beat of scene.beats) {
      const [first, last] = [nearestFrame(beat.start, ir.fps), nearestFrame(beat.end, ir.fps) - 1];
      const middle = Math.floor((first + last) / 2);
      for (const frame of [...new Set([first, middle, last])]) {
        const t = frameToTick(frame, ir.fps);
        await stage.seek(frame);
        if (pictures === 0) await stage.page.evaluate(picture, { png: await without('[data-world],[data-world]+*{visibility:hidden!important}[data-world] *,[data-world]+* *{visibility:hidden!important}'), label: null, reference: true });
        pictures += 1;
        const add = (code: QaCode, objectKey: string | undefined, rootCause: string, suggestedFix: string, measured: Record<string, number | string> = {}, severity: Severity = QA_CODES[code]) => {
          const id = `${code}|${seq.key}|${objectKey ?? beat.key}|${severity}`;
          if (!found.has(id)) found.set(id, { code, severity, category: 'visual', sceneKey: scene.key, ...(objectKey ? { objectKey } : {}), rootCause, suggestedFix, measured: { sec: round(tickToSec(t)), ...measured } });
        };
        const seen = await stage.page.evaluate(look);
        const calm = !seen.travelling && !(seq.curtain.in && t < seq.start + CURTAIN) && !(seq.curtain.out && t > seq.end - CURTAIN) && !seq.cameraMoves.some((m) => m.start <= t && m.end > t);
        const resting = (o: IrObject) => t >= o.life.settled && t < o.life.exitStart;

        // Objects: the plan and the picture must tell the same story.
        for (const s of seen.objects) {
          const o = seq.objects.find((x) => x.key === s.key);
          const alive = o !== undefined && t >= o.life.enter && t < o.life.exit;
          if (s.shown && !alive) add('MDE8_QA_OBJECT_LEFTOVER', s.key, 'Un objet reste affiché alors qu’il devait être parti.', 'Défaut du plateau : à signaler, le projet n’y peut rien.');
          if (!alive || !resting(o)) continue;
          const carried = seq.moves.some((m) => m.from === o.key && t >= m.start);
          if (!carried && (!s.shown || s.opacity < 0.5)) add('MDE8_QA_OBJECT_MISSING', o.key, 'Un objet prévu ne se voit pas.', 'Vérifier son entrée, ou le retirer du projet.', { opacity: round(s.opacity) });
          if (s.mediaSpread !== null) {
            if (s.mediaSpread < 2) add('MDE8_QA_MEDIA_BLANK', o.key, 'Le média est une image unie, noire ou vide.', 'Remplacer le fichier, ou choisir un autre passage du clip.', { spread: round(s.mediaSpread) });
            if (s.upscale > MAX_UPSCALE) add('MDE8_QA_MEDIA_BLURRY', o.key, `Le média est agrandi ${s.upscale.toFixed(1)} fois : il sera flou.`, 'Trouver une version plus grande, ou l’afficher en plus petit.', { upscale: round(s.upscale) });
          }
          if (o.kind === 'clip' && s.thumb) {
            const before = clips.get(o.key);
            if (before && frame - before.frame >= ir.fps.num / ir.fps.den / 2 && s.mediaSpread! >= 2 && s.thumb.every((v, i) => Math.abs(v - before.thumb[i]!) < 0.5)) add('MDE8_QA_CLIP_FROZEN', o.key, 'Le clip n’avance pas.', 'Choisir un passage où quelque chose bouge, ou utiliser une photo.');
            clips.set(o.key, { frame, thumb: s.thumb });
          }
        }
        for (const what of seen.strays) add('MDE8_QA_OBJECT_LEFTOVER', undefined, `Un élément inconnu du projet est affiché : « ${what} ».`, 'Défaut du plateau : à signaler, le projet n’y peut rien.');

        // The subject of the camera must be on screen once it has arrived.
        const [subject, part] = beat.subject.split('.');
        const target = seq.objects.find((o) => o.key === subject);
        if (calm && target && resting(target)) {
          const box = seen.objects.find((s) => s.key === subject)?.box;
          const partTexts = seen.texts.filter((x) => x.obj === subject && x.part === part);
          const r = part && partTexts.length ? partTexts[0]! : box;
          const inside = r ? (overlap(r.x, r.w, 0, W) * overlap(r.y, r.h, 0, H)) / Math.min(r.w * r.h, W * H) : 0;
          if (inside < 0.6) add('MDE8_QA_SUBJECT_OUT_OF_FRAME', subject, 'La caméra ne montre pas son sujet.', 'Revoir le cadrage, ou changer de sujet.', { visible: `${Math.round(inside * 100)} %` });
        }

        // Texts, once nothing moves any more.
        const steady = (x: SeenText) => { const o = seq.objects.find((y) => y.key === x.obj); return x.opacity > 0.9 && (x.obj === null || (o !== undefined && resting(o))); };
        const onScreen = (x: SeenText) => overlap(x.x, x.w, 0, W) > 1 && overlap(x.y, x.h, 0, H) > 1;
        const texts = calm ? seen.texts.filter((x) => steady(x) && onScreen(x)) : [];
        const nameOf = (x: SeenText) => x.obj ?? 'crédit';
        for (const x of texts) {
          const cut = Math.max(-x.x, -x.y, x.x + x.w - W, x.y + x.h - H);
          if (cut > 1) add('MDE8_QA_TEXT_CUT', nameOf(x), 'Un texte sort de l’image.', 'Élargir le cadrage, ou raccourcir le texte.', { px: round(cut) }, x.obj === subject && (!part || x.part === part) ? 'error' : 'warn');
          if (x.id !== 'credit' && x.px < MIN_PX) add('MDE8_QA_TEXT_TOO_SMALL', nameOf(x), `Un texte fait ${Math.round(x.px)} px à l’écran, ${MIN_PX} au minimum.`, 'Rapprocher la caméra, ou réduire le nombre d’éléments.', { px: round(x.px) });
          if (x.hiddenBy) add('MDE8_QA_TEXT_HIDDEN', nameOf(x), `Un texte est masqué par « ${x.hiddenBy} ».`, 'Déplacer l’un des deux, ou les montrer l’un après l’autre.', { by: x.hiddenBy });
        }
        texts.forEach((a, i) => { for (const b of texts.slice(i + 1)) {
          const [ox, oy] = [overlap(a.x, a.w, b.x, b.w), overlap(a.y, a.h, b.y, b.h)];
          if (ox > 6 && oy > 0.25 * Math.min(a.h, b.h)) add('MDE8_QA_TEXT_COLLISION', nameOf(a), `Deux textes se chevauchent (« ${nameOf(a)} » et « ${nameOf(b)} »).`, 'Les séparer, ou les montrer l’un après l’autre.', { px: round(ox) });
        } });
        if (texts.length && frame !== first) {
          const png = await without('[data-text],[data-credit]{color:transparent!important;text-shadow:none!important}');
          const ratios = await stage.page.evaluate(contrasts, { png, items: texts });
          texts.forEach((x, i) => {
            const need = x.px >= 24 ? 3 : 4.5;
            if (ratios[i]! < need) add('MDE8_QA_CONTRAST', nameOf(x), `Un texte se lit mal sur son fond (contraste ${ratios[i]!.toFixed(1)}, ${need} au minimum).`, 'Assombrir ou éclaircir le fond, ou déplacer le texte.', { ratio: round(ratios[i]!), need }, x.id === 'credit' ? 'warn' : 'error');
          });
        }

        if (frame === middle) {
          // A dressed set is not a subject: only what the project shows counts.
          if (seq.stations.length) await stage.page.evaluate(picture, { png: await without('[data-obj],[data-obj] *{visibility:hidden!important}'), label: null, reference: true });
          const share = await stage.page.evaluate(picture, { png: await shot(), label: `${clock(tickToSec(t))}  ${beat.key}`, reference: false });
          thumbs += 1;
          if (share < 0.0015 && !isBreath(beat)) add('MDE8_QA_EMPTY_PICTURE', undefined, `Le milieu du beat « ${beat.key} » est vide.`, 'Montrer quelque chose, ou rattacher cette phrase au beat voisin.', { filled: `${(share * 100).toFixed(2)} %` });
        }
      }
    }
  }
  const sheets: Buffer[] = [];
  for (let i = 0; i < thumbs; i += 40) sheets.push(Buffer.from((await stage.page.evaluate(sheet, i))!, 'base64'));
  const rank = (d: Diagnostic) => (d.severity === 'error' ? 0 : 1);
  return { diagnostics: [...found.values()].sort((a, b) => rank(a) - rank(b)), pictures, sheets };
}

const round = (n: number) => Math.round(n * 100) / 100;
const overlap = (a: number, al: number, b: number, bl: number) => Math.max(0, Math.min(a + al, b + bl) - Math.max(a, b));
const isBreath = (b: IrBeat) => b.end - b.start <= secToTick(RULES.breath.maxSec) && RULES.breath.functions.includes(b.function);
const clock = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
