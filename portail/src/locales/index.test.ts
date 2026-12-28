import { expect, it } from 'vitest';
import { en } from './en';
import { fr } from './fr';

const shape = (x: unknown): unknown => (x && typeof x === 'object' ? Object.fromEntries(Object.entries(x).map(([k, v]) => [k, shape(v)])) : typeof x);

it('says the same things in both languages', () => {
  expect(shape(en)).toEqual(shape(fr));
});
