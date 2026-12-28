import { expect, it } from 'vitest';
import { branchOut, breathe, filmKey, join } from './living-graph';

const thing = (id: string, links: string[] = [], films = ['f']) => ({ id, links, films, life: 0.5, uses: 0, given: false });
const films = [{ id: 'f' }, { id: 'g' }];

it('hangs each thing from what calls it, and joins two films by what they share', () => {
  const { cells, bonds } = branchOut(films, [thing('page', ['outil']), thing('outil', ['rythme']), thing('rythme', [], ['f', 'g']), thing('seul', [], [])], []);
  const branches = bonds.filter((b) => b.branch).map((b) => `${b.from}>${b.to}`);
  expect(branches.sort()).toEqual([`${filmKey('f')}>page`, `${filmKey('g')}>rythme`, 'outil>rythme', 'page>outil'].sort());
  expect(cells.find((c) => c.id === 'outil')?.depth).toBe(2);
  expect(cells).toHaveLength(6);
});

it('does not turn forever around things that call each other, nor repeat a bond', () => {
  const { bonds } = branchOut(films, [thing('a', ['b']), thing('b', ['a'])], [{ a: 'a', b: 'b', force: 0.5 }, { a: 'a', b: 'absent', force: 0.9 }]);
  expect(bonds).toHaveLength(2);
});

it('keeps what was there in place, gives birth to the rest beside its parent, and settles without overlap', () => {
  const things = Array.from({ length: 30 }, (_, i) => thing(`n${i}`, i % 3 ? [] : [`n${i + 1}`], [i % 2 ? 'f' : 'g']));
  const grown = branchOut(films, things, []);
  const all = join(new Map(), grown);
  const cells = [...all.values()].map((c) => Object.assign(c, { grown: 1 }));
  const bonds = grown.bonds.map((bond) => ({ bond, a: all.get(bond.from)!, b: all.get(bond.to)! }));
  for (let i = 0; i < 500; i++) breathe(cells, bonds, 1 - i / 500);
  for (const a of cells) for (const b of cells) if (a !== b) expect(Math.hypot(a.x - b.x, a.y - b.y)).toBeGreaterThan(a.r + b.r);
  const at = { ...all.get('n3')! };
  const more = join(all, branchOut(films, [...things, thing('neuf', [], ['f'])], []));
  expect(more.get('n3')).toMatchObject({ x: at.x, y: at.y, grown: 1 });
  const film = more.get(filmKey('f'))!;
  expect(Math.hypot(more.get('neuf')!.x - film.x, more.get('neuf')!.y - film.y)).toBeLessThan(30);
  expect(more.get('neuf')!.grown).toBe(0);
});
