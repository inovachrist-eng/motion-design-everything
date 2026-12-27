import { expect, it } from 'vitest';
import { ago, clock, errorText, size } from './format';
import { ApiError } from '@services/api/client';

it('writes times, sizes and dates for a person', () => {
  expect([clock(7), clock(187.4), clock(3725)]).toEqual(['0:07', '3:07', '1:02:05']);
  expect(size(1_240_000)).toBe('1,2 Mo');
  const now = Date.parse('2026-12-27T12:00:00Z');
  expect(ago('2026-12-27T11:59:50Z', now)).toBe("à l'instant");
  expect(ago('2026-12-27T11:55:00Z', now)).toContain('5');
});
it('gives a way out for each error', () => {
  expect(errorText(new ApiError('OFFLINE', ''))).toContain('Lance Motion Studio');
  expect(errorText(new Error('x'))).toBe('Quelque chose a échoué.');
});
