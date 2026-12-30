import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { loadFilmSpec } from '../../../mde-native/src/index.ts';
import { filmToMdsl, mdslWords } from '../mdsl.ts';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../../..');

/** A film as the engines read it: their own names, in film.json. */
const ENGINE_FILM = {
  $schema: 'mde/v5',
  schemaVersion: '5.0.0',
  title: 'Round trip',
  imports: { assets: { vase: { type: 'modele', src: './medias/vase.glb' } } },
  scenes: [
    {
      id: 'hall',
      title: 'The hall',
      durationSec: 6,
      layers: [
        {
          use: 'scene-3d',
          props: {
            lieu: 'temple',
            moment: 'soir',
            camera: 'avance',
            cadre: 'proche',
            sol: 'dalles',
            vue: { position: [0, 2, 12], regard: [0, 2, 0], focale: 1.6 },
            soleil: { cote: -40, hauteur: 15, couleur: '#ffb070', force: 1 },
            nettete: { sur: [0, 1, 0], flou: 1 },
            objets: [
              { forme: 'boite', taille: 1, matiere: { nom: 'laque', couleur: '#ff4d12', rugosite: 0.2 }, cles: [{ a: 0, position: [0, 5, 0] }, { a: 0.6, position: [0, 0, 0], elan: 'lance' }] },
              { forme: ['personne', 'femme'], repete: { nombre: 12, zone: [9, 5] }, marche: [0.8, 0] },
              { fichier: '$assets.vase', taille: 0.6 },
            ],
            nuees: [{ genre: 'traits', forme: ['nuage', 'meduse'], motif: ['grille', 'uni'], nombre: 400, cles: [{ a: 2, trace: 1, elan: 'doux' }] }],
            lumieres: [{ position: [1, 2, 3], couleur: '#fff', force: 2, vacille: 0.1 }],
            trajet: [{ a: 0, position: [0, 1, 5], regard: [0, 1, 0] }, { a: 6, position: [0, 1, 3] }],
          },
        },
        { use: 'fond', props: { couleur: '#000000', vers: '#111111', angle: 90 } },
        { use: './title.tsx', de: 0.8, a: 5, marge: 0.04, place: 'bas-gauche', props: { text: 'Hello' } },
      ],
    },
  ],
};

it('writes film.mdsl in English, and the compiler gives back the film of the engine', () => {
  const text = filmToMdsl(ENGINE_FILM);
  // Every word of the engine that is not also the English word stays out of the text.
  const words = mdslWords();
  const engineOnly = new Set<string>();
  for (const settings of words.blocks.values()) for (const s of settings) if (s.engine !== s.english) engineOnly.add(s.engine);
  for (const pairs of words.values.values()) for (const [en, engine] of pairs) if (engine !== en) engineOnly.add(engine);
  const said = text.match(/[\p{L}_][\p{L}\p{N}_-]*/gu) ?? [];
  const french = said.filter((w) => engineOnly.has(w) && !['Hello', 'hall'].includes(w));
  expect(french, text).toEqual([]);
  expect(text).toContain('object box');
  expect(text).toContain('keyframe 0.6s');
  expect(text).toContain('waypoint 0s');
  expect(text).toContain('layer background');
  expect(text).toContain('place bottom-left');
  expect(text).toContain('asset vase model');

  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mdsl-english-'));
  const file = path.join(dir, 'film.mdsl');
  fs.writeFileSync(file, text);
  try {
    expect(loadFilmSpec(file, ROOT)).toEqual(ENGINE_FILM);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
