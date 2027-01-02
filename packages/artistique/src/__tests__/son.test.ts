import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, describe, expect, it } from 'vitest';
import { collectSceneSfxEvents, resolveCueSound } from '../sfx.ts';
import { attackOf, creditFor, cueSecond, genreOf, GENRES, needsCredit, soundCredits, soundNotes, transcriptWords, writeCredits, xfadeStarts, filmLengthSec } from '../son.ts';
import { validateMdeStrict } from '../validate.ts';

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-son-'));
afterAll(() => fs.rmSync(dir, { recursive: true, force: true }));
const tone = (file: string, sec: number, volume: number) => execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'lavfi', '-i', `sine=frequency=440:duration=${sec}`, '-af', `volume=${volume}`, file]);

fs.mkdirSync(path.join(dir, 'atelier', 'porte-bois'), { recursive: true });
tone(path.join(dir, 'atelier', 'porte-bois', 'porte-en-bois.wav'), 0.4, 0.5);
fs.writeFileSync(path.join(dir, 'atelier', 'porte-bois', 'porte-en-bois.media.json'), JSON.stringify({ title: 'Wooden door', license: 'CC BY 4.0', attribution: 'Son : Ana, freesound.org, CC BY 4.0' }));
fs.mkdirSync(path.join(dir, 'atelier', 'vent'), { recursive: true });
tone(path.join(dir, 'atelier', 'vent', 'vent.wav'), 0.4, 0.1);
fs.writeFileSync(path.join(dir, 'atelier', 'vent', 'vent.md'), '---\nnom: Vent\ntype: son\nlicence: CC0\n---\nDu vent.');
fs.mkdirSync(path.join(dir, 'sons'));
tone(path.join(dir, 'sons', 'clic.wav'), 0.1, 0.5);

describe('the sounds a film names', () => {
  it('finds a sound kept by sound_keep, whatever the name of its file', () => {
    expect(resolveCueSound('porte-bois', { specDir: dir })).toBe(path.join(dir, 'atelier', 'porte-bois', 'porte-en-bois.wav'));
  });

  it('credits CC BY and what an AI made, never CC0 nor the public domain', () => {
    expect([needsCredit('CC BY 4.0'), needsCredit('CC0'), needsCredit('Public domain'), needsCredit(undefined), needsCredit('Généré par IA (ElevenLabs)')]).toEqual([true, false, false, false, true]);
    expect(creditFor(path.join(dir, 'atelier', 'porte-bois', 'porte-en-bois.wav'))).toBe('"Wooden door", Son : Ana, freesound.org, CC BY 4.0');
    expect(creditFor(path.join(dir, 'atelier', 'vent', 'vent.wav'))).toBeUndefined();
    expect(creditFor(path.join(dir, 'sons', 'clic.wav'))).toBeUndefined();
    const credits = soundCredits([{ credit: 'a' }, { credit: 'a' }, {}]);
    expect(credits).toEqual(['a']);
    const mp4 = path.join(dir, 'film.mp4');
    expect(fs.readFileSync(writeCredits(mp4, credits)!, 'utf8')).toBe('Sons\n- a\n');
    expect(writeCredits(mp4, [])).toBeUndefined();
    expect(fs.existsSync(path.join(dir, 'film.credits.txt'))).toBe(false);
  });

  it('places a cue on a second, a word of the voice or a beat', () => {
    const ctx = { sceneStart: 10, words: [{ w: 'Un', start: 1 }, { w: 'budget,', start: 3.2 }, { w: 'Budget', start: 8 }], bpm: 120 };
    expect(cueSecond(1.5, ctx)).toBe(11.5);
    expect(cueSecond('$voice.budget', ctx)).toBe(3.2);
    expect(cueSecond('$voice.budget#2', ctx)).toBe(8);
    expect(cueSecond('$beat.5', ctx)).toBe(2);
    expect(cueSecond('$voice.budget#3', ctx)).toEqual({ problem: expect.stringContaining('never says') });
    expect(cueSecond('$beat.2', { ...ctx, bpm: null })).toEqual({ problem: expect.stringContaining('direction.bpm') });
  });

  it('plays the cues where the scenes really begin, on words and beats, and says what cannot be placed', () => {
    const problems: string[] = [];
    const scenes = [{ id: 'a', cues: [{ atSec: 1, sfx: 'pop-card' }] }, { id: 'b', cues: [{ atSec: '$voice.budget', sfx: 'pop-card' }, { atSec: '$beat.3', sfx: 'chime-ok' }, { atSec: '$voice.rien', sfx: 'pop-card' }] }];
    const events = collectSceneSfxEvents(scenes as never, [3, 3], { includeAuto: false, starts: [0, 2.6], words: [{ w: 'budget', start: 4 }], bpm: 60, problems });
    expect(events.map((e) => [e.timeSec, e.sfx])).toEqual([[1, 'pop-card'], [4, 'pop-card'], [2, 'chime-ok']]);
    expect(problems).toEqual([expect.stringContaining('$voice.rien')]);
  });

  it('reads the words of a transcript in seconds of the film', () => {
    fs.writeFileSync(path.join(dir, 'voix.json'), JSON.stringify({ sampleRate: 100, words: [{ w: 'Un', start: 50, end: 80 }] }));
    expect(transcriptWords({ voix: './voix.json', autre: './absent.json' }, dir)).toEqual([{ w: 'Un', start: 0.5 }]);
  });

  it('finds the second where a sound hits', () => {
    const late = path.join(dir, 'tard.wav');
    execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'lavfi', '-i', 'sine=frequency=300:duration=1', '-af', 'volume=0.05,volume=enable=gte(t\\,0.6):volume=20', late]);
    expect(attackOf(late)).toBeCloseTo(0.6, 1);
    expect(attackOf(path.join(dir, 'sons', 'clic.wav'))).toBeLessThan(0.02);
  });

  it('starts each scene where the render joins it, dissolves and groups of four included', () => {
    const scene = (durationSec: number, type = 'dissolve', duration = 0.4) => ({ durationSec, transition: { type, duration } });
    expect(xfadeStarts([scene(3), scene(3), scene(3, 'cut', 0), scene(3), scene(2)]).map((x) => Number(x.toFixed(3)))).toEqual([0, 2.6, 5.6, 8.2, 11.2]);
  });
});

describe('the notes before the render', () => {
  const base = { problems: [], cuts: [0, 4, 8], durationSec: 12, fps: 30, hasVoice: true, hasMusic: true, voiceMusicGapDb: 16 };
  const at = (timeSec: number, name = 'porte-bois') => ({ timeSec, name, file: '/x', origin: 'atelier' as const, scene: 's' });
  it('judges a sound by its hit: on the cut or just after it, not a few frames off', () => {
    expect(soundNotes({ ...base, events: [at(4), at(4.08), at(8.5)] })).toEqual([]);
    expect(soundNotes({ ...base, events: [at(3.9)] }).map((n) => n.code)).toEqual(['son-pres-coupe']);
    expect(soundNotes({ ...base, events: [at(4.2)] })[0]!.say).toContain('6 frames after the cut at 4 s');
    expect(soundNotes({ ...base, events: [{ ...at(3.87), hitSec: 4 }] })).toEqual([]);
  });
  it('says when there is no sound, too many, or a music over the voice', () => {
    expect(soundNotes({ ...base, events: [] }).map((n) => n.code)).toEqual(['aucun-son']);
    expect(soundNotes({ ...base, events: [1, 2, 3, 5, 6, 7, 9].map((t) => at(t)) }).map((n) => n.code)).toEqual(['trop-de-sons']);
    expect(soundNotes({ ...base, events: [at(1)], voiceMusicGapDb: 11 }).map((n) => n.code)).toEqual(['musique-sur-voix']);
    expect(soundNotes({ ...base, events: [{ ...at(1, 'pop-card'), origin: 'calcul' }] }).map((n) => n.code)).toEqual(['son-calcule']);
  });
  it('follows the kind of film', () => {
    const seven = [1, 2, 3, 5, 6, 7, 9].map((t) => at(t));
    expect(soundNotes({ ...base, events: seven, genre: 'ad' })).toEqual([]);
    expect(soundNotes({ ...base, events: [at(1), at(2), at(3)], voiceMusicGapDb: 24, genre: 'lesson' }).map((n) => n.code)).toEqual(['trop-de-sons']);
    expect(soundNotes({ ...base, events: [at(1)], voiceMusicGapDb: 16, genre: 'tutorial' }).map((n) => n.code)).toEqual(['musique-sur-voix']);
    expect(soundNotes({ ...base, events: [], hasVoice: false, genre: 'ambient' })).toEqual([]);
    expect(genreOf('tuto')).toBeUndefined();
    expect(Object.keys(GENRES).length).toBeGreaterThanOrEqual(10);
    // The page of the guide says the same numbers as the check.
    const page = fs.readFileSync(path.resolve(import.meta.dirname, '../../../../.agents/skills/mde/references/son-genres.md'), 'utf8');
    for (const [name, g] of Object.entries(GENRES)) expect(page, name).toMatch(new RegExp(`\\| \`${name}\` \\| −${Math.abs(g.loudness)}( LUFS)? \\| ${g.strongPer30s} \\| ${g.musicUnderVoiceDb} dB \\|`));
  });
});

describe('the length of a film', () => {
  it('is the length of the video: dissolves overlap inside a group of four, groups follow each other', () => {
    const six = Array.from({ length: 6 }, () => ({ durationSec: 10 }));
    expect(filmLengthSec(six)).toBeCloseTo(60 - 4 * 0.4, 4);
    expect(filmLengthSec(six.map((s, i) => (i ? { ...s, transition: { type: 'cut' } } : s)))).toBe(60);
    expect(filmLengthSec(six, { type: 'cut' })).toBe(60);
    expect(filmLengthSec([{ durationSec: 3 }])).toBe(3);
    expect(filmLengthSec([])).toBe(0);
  });

  it('is what validate says, as the render will make it', () => {
    const scenes = [0, 1, 2].map((i) => ({ id: `s${i}`, durationSec: 4, narrationMode: 'silent', layers: [] }));
    const r = validateMdeStrict({ $schema: 'mde/v5', schemaVersion: '5.0.0', title: 'T', direction: { format: '16:9', fps: 30, syncMode: 'fixed', voiceSource: 'silent', defaultTransition: { type: 'dissolve', duration: 0.5 } }, scenes } as never);
    expect(r.totalDurationSec).toBe(11);
  });
});
