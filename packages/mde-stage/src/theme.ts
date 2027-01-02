import type { Face } from '../../mde-core/src/layout.ts';

/** Default look. Authors name roles; only the theme knows colours. */
export const THEME = {
  paper: '#F4EFE6', surface: '#FBF8F2', dot: '#D9D1C3', night: '#11151E',
  tones: { ink: '#181A20', muted: '#5B564C', accent: '#C83E2B', secondary: '#2C4A6E', positive: '#3D6B59', warning: '#96692A' } as Record<string, string>,
  fonts: {
    display: { family: 'MDE Display', weight: 700 },
    text: { family: 'MDE Text', weight: 500 },
  } satisfies Record<Face, { family: string; weight: number }>,
};

export const FONT_FACES = [
  { family: 'MDE Display', file: 'EBGaramond-700.woff2', weight: '700' },
  { family: 'MDE Text', file: 'Inter-400.woff2', weight: '400 500' },
  { family: 'MDE Text', file: 'Inter-700.woff2', weight: '700' },
];
